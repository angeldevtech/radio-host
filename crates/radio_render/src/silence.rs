//! Removes dead air from speech before loudness normalization and encoding.

use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::{Result, audio::SOURCE_RATE};

const WINDOW_MS: usize = 10;
const FADE_MS: usize = 10;
/// Windows below this level never count towards the speech level.
const FLOOR_DBFS: f32 = -60.0;
const SPEECH_PERCENTILE: usize = 95;
/// A burst shorter than this, this far from any other sound, is a stray click.
const CLICK_MS: usize = 30;
const CLICK_ISOLATION_MS: usize = 150;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct SilenceOptions {
    /// A 10 ms window is silent when its RMS is this far from the speech level
    /// (the 95th percentile of the windows above -60 dBFS).
    pub relative_db: i32,
    /// Audio kept before the first and after the last sound.
    pub edge_ms: usize,
    /// Internal silences longer than this are compressed.
    pub pause_limit_ms: usize,
    /// Length of a compressed silence. Half stays on each side of the cut.
    pub pause_keep_ms: usize,
}

impl Default for SilenceOptions {
    fn default() -> Self {
        Self {
            relative_db: -40,
            edge_ms: 60,
            pause_limit_ms: 600,
            pause_keep_ms: 350,
        }
    }
}

impl SilenceOptions {
    pub(crate) fn validate(self) -> Result<()> {
        if !(-80..=-20).contains(&self.relative_db)
            || !(FADE_MS..=80).contains(&self.edge_ms)
            || !(320..=self.pause_limit_ms).contains(&self.pause_keep_ms)
            || self.pause_limit_ms > 60_000
        {
            return Err("silence settings require a threshold of -80..=-20 dB, edges of 10..=80 ms, and 320 ms <= kept pause <= pause limit <= 60000 ms".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
pub struct SilenceStats {
    pub duration_ms: usize,
    pub leading_ms: usize,
    pub trailing_ms: usize,
    pub max_internal_ms: usize,
}

/// Where the sound is: its first and last sample and the gaps between.
struct Activity {
    start: usize,
    end: usize,
    gaps: Vec<Range<usize>>,
}

const fn frames(ms: usize) -> usize {
    ms * (SOURCE_RATE / 1_000)
}

fn milliseconds(frames: usize) -> usize {
    frames / (SOURCE_RATE / 1_000)
}

fn activity(samples: &[f32], options: SilenceOptions) -> Option<Activity> {
    let window = frames(WINDOW_MS);
    // Mean square, so levels compare without square roots.
    let power: Vec<f32> = samples
        .chunks(window)
        .map(|chunk| chunk.iter().map(|s| s * s).sum::<f32>() / chunk.len() as f32)
        .collect();
    let floor = 10.0_f32.powf(FLOOR_DBFS / 10.0);
    let mut audible: Vec<f32> = power.iter().copied().filter(|p| *p > floor).collect();
    if audible.is_empty() {
        return None;
    }
    let rank = (audible.len() - 1) * SPEECH_PERCENTILE / 100;
    let speech = *audible.select_nth_unstable_by(rank, f32::total_cmp).1;
    let threshold = speech * 10.0_f32.powf(options.relative_db as f32 / 10.0);

    let mut runs: Vec<Range<usize>> = Vec::new();
    for (i, _) in power.iter().enumerate().filter(|(_, p)| **p >= threshold) {
        let start = i * window;
        let end = (start + window).min(samples.len());
        match runs.last_mut() {
            Some(run) if run.end == start => run.end = end,
            _ => runs.push(start..end),
        }
    }
    let isolation = frames(CLICK_ISOLATION_MS);
    let is_click = |i: usize| {
        runs[i].len() < frames(CLICK_MS)
            && (i == 0 || runs[i].start - runs[i - 1].end >= isolation)
            && runs
                .get(i + 1)
                .is_none_or(|next| next.start - runs[i].end >= isolation)
    };
    let mut sound = (0..runs.len()).filter(|&i| !is_click(i)).map(|i| &runs[i]);
    let first = sound.next()?;
    let (start, mut end) = (first.start, first.end);
    let mut gaps = Vec::new();
    for run in sound {
        gaps.push(end..run.start);
        end = run.end;
    }
    Some(Activity { start, end, gaps })
}

pub(crate) fn stats(samples: &[f32], options: SilenceOptions) -> SilenceStats {
    let duration_ms = milliseconds(samples.len());
    let Some(found) = activity(samples, options) else {
        return SilenceStats {
            duration_ms,
            leading_ms: duration_ms,
            ..SilenceStats::default()
        };
    };
    SilenceStats {
        duration_ms,
        leading_ms: milliseconds(found.start),
        trailing_ms: milliseconds(samples.len() - found.end),
        max_internal_ms: found
            .gaps
            .iter()
            .map(|gap| milliseconds(gap.len()))
            .max()
            .unwrap_or(0),
    }
}

/// Trim both ends and compress long pauses. The margins kept around every cut
/// are the hangover that protects soft consonants and breaths.
pub(crate) fn trim(samples: &[f32], options: SilenceOptions) -> Vec<f32> {
    let Some(found) = activity(samples, options) else {
        return samples.to_vec();
    };
    cut(samples, found, options)
}

pub(crate) fn trim_edges(samples: &[f32], options: SilenceOptions) -> Vec<f32> {
    let Some(mut found) = activity(samples, options) else {
        return samples.to_vec();
    };
    found.gaps.clear();
    cut(samples, found, options)
}

/// A short read must be near the start and separated from later sound by a
/// clear gap. The caller verifies the returned block against the script.
pub(crate) fn first_block(samples: &[f32], options: SilenceOptions) -> Option<Vec<f32>> {
    let mut found = activity(samples, options)?;
    if found.start > frames(700) {
        return None;
    }
    found.end = found
        .gaps
        .iter()
        .find(|gap| gap.len() >= frames(220))?
        .start;
    found.gaps.clear();
    Some(cut(samples, found, options))
}

/// Detect gaps in the decoded Opus and cut the corresponding lossless PCM.
pub(crate) fn trim_measured(
    samples: &[f32],
    decoded: &[f32],
    options: SilenceOptions,
) -> Option<Vec<f32>> {
    if samples.len() != decoded.len() {
        return None;
    }
    let found = activity(decoded, options)?;
    let trimmed = cut(samples, found, options);
    (trimmed.len() < samples.len()).then_some(trimmed)
}

fn cut(samples: &[f32], found: Activity, options: SilenceOptions) -> Vec<f32> {
    let edge = frames(options.edge_ms);
    let fade = frames(FADE_MS);
    let start = found.start.saturating_sub(edge);
    let end = (found.end + edge).min(samples.len());
    let keep = frames(options.pause_keep_ms);
    let mut output = Vec::with_capacity(end - start);
    let mut cursor = start;
    for gap in found.gaps {
        if gap.len() <= frames(options.pause_limit_ms) || gap.len() <= keep + fade {
            continue;
        }
        // Overlap the two kept sides by `fade`, leaving exactly `keep`.
        let left = (keep + fade) / 2;
        let left_end = gap.start + left;
        let right_start = gap.end - (keep + fade - left);
        output.extend_from_slice(&samples[cursor..left_end]);
        let tail = output.len() - fade;
        for (i, (out, next)) in output[tail..]
            .iter_mut()
            .zip(&samples[right_start..right_start + fade])
            .enumerate()
        {
            let mix = i as f32 / (fade - 1) as f32;
            *out = *out * (1.0 - mix) + *next * mix;
        }
        cursor = right_start + fade;
    }
    output.extend_from_slice(&samples[cursor..end]);
    if start > 0 {
        fade_edge(output.iter_mut().take(fade), fade);
    }
    if end < samples.len() {
        fade_edge(output.iter_mut().rev().take(fade), fade);
    }
    output
}

fn fade_edge<'a>(samples: impl Iterator<Item = &'a mut f32>, frames: usize) {
    for (i, sample) in samples.enumerate() {
        *sample *= i as f32 / (frames - 1) as f32;
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn tone(ms: usize, amplitude: f32) -> Vec<f32> {
        (0..frames(ms))
            .map(|i| {
                amplitude * (std::f32::consts::TAU * 440.0 * i as f32 / SOURCE_RATE as f32).sin()
            })
            .collect()
    }

    pub(crate) fn silence(ms: usize) -> Vec<f32> {
        vec![0.0; frames(ms)]
    }

    #[test]
    fn trims_edges_and_long_pauses_at_different_speech_levels() {
        for level in [0.03, 0.6] {
            let signal = [
                silence(1_200),
                tone(400, level),
                // Room noise 52 dB below the speech counts as silence.
                tone(1_800, level * 0.0025),
                tone(400, level),
                silence(900),
            ]
            .concat();
            let trimmed = trim(&signal, SilenceOptions::default());
            let measured = stats(&trimmed, SilenceOptions::default());
            assert_eq!(measured.leading_ms, 60);
            assert_eq!(measured.trailing_ms, 60);
            assert_eq!(measured.max_internal_ms, 350);
            assert_eq!(measured.duration_ms, 60 + 400 + 350 + 400 + 60);
            assert_eq!(trim(&trimmed, SilenceOptions::default()), trimmed);
        }
    }

    #[test]
    fn compresses_every_long_pause_and_cuts_without_clicks() {
        let mut signal = tone(300, 0.5);
        for gap in [1_400, 3_100, 700] {
            signal.extend(silence(gap));
            signal.extend(tone(300, 0.5));
        }
        let trimmed = trim(&signal, SilenceOptions::default());
        assert_eq!(trimmed.len(), frames(4 * 300 + 3 * 350));
        // A 440 Hz tone at this level moves less than 0.06 per sample.
        assert!(
            trimmed
                .windows(2)
                .all(|pair| (pair[0] - pair[1]).abs() < 0.06)
        );
    }

    #[test]
    fn leaves_authored_gaps_and_the_limit_intact() {
        for gap in [300, 320, 600] {
            let signal = [tone(400, 0.5), silence(gap), tone(400, 0.5)].concat();
            assert_eq!(trim(&signal, SilenceOptions::default()), signal);
        }
    }

    #[test]
    fn keeps_soft_sounds_and_ignores_stray_clicks() {
        // A consonant 30 dB below the vowels is sound, not silence.
        let soft = [tone(400, 0.5), tone(100, 0.016), silence(500)].concat();
        let trimmed = trim(&soft, SilenceOptions::default());
        assert_eq!(trimmed.len(), frames(560));
        let click = [silence(700), tone(10, 0.5), silence(700), tone(400, 0.5)].concat();
        assert_eq!(stats(&click, SilenceOptions::default()).leading_ms, 1_410);
    }

    #[test]
    fn cuts_source_pcm_where_decoded_audio_exposes_a_pause() {
        let speech = tone(400, 0.5);
        let source = [speech.clone(), tone(1_400, 0.008), speech.clone()].concat();
        let decoded = [speech.clone(), silence(1_400), speech.clone()].concat();
        let settings = SilenceOptions::default();
        assert_eq!(trim(&source, settings), source);
        let repaired = trim_measured(&source, &decoded, settings).unwrap();
        assert_eq!(repaired.len(), frames(400 + 350 + 400));
        assert!(repaired.starts_with(&speech) && repaired.ends_with(&speech));
        assert!(trim_measured(&source[..source.len() - 1], &decoded, settings).is_none());
    }

    #[test]
    fn silent_audio_is_left_alone() {
        let signal = silence(2_000);
        assert_eq!(trim(&signal, SilenceOptions::default()), signal);
    }
}
