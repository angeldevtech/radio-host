mod audio;
mod cache;
mod chunks;
mod failure;
mod moss;
mod qc;
mod retouch;
mod selection;
mod short_turn;
mod silence;

use std::collections::BTreeMap;
use std::error::Error;
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use radio_core::{
    model::{Segment, Status},
    render_cache,
    validate::Content,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub use moss::MossOptions;
pub use qc::{AsrOptions, QcOptions, QcReport, quality_check};
pub use radio_core::render_cache::RenderCacheEntry as Entry;
pub use retouch::{RetouchClip, RetouchOptions, RetouchReport, Totals, retouch};
pub use selection::Selection;
pub use silence::{SilenceOptions, SilenceStats};

use selection::{Turn, Voice, VoiceConfig, normalize};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;
const MODEL_ENGINE: &str = "moss-tts-8b-v1.5-q8_0-openmoss-v0.3.0";
/// Version of the post-processing. Bump it when the audio it produces changes.
pub const PIPELINE_VERSION: u32 = 3;
const MODEL_REVISION: &str = "56eb386ffa40eff94265c1e00f4eabc80f9ca9bd";
const SCRIPT_CHARS_PER_SECOND: f64 = 15.0;
const PAUSE_MS: usize = 300;
const CHUNK_EDGE_MS: usize = 30;
const CHUNK_GAP_MS: usize = 250;
const TURN_GAP_MS: usize = 320;
const ELLIPSIS_EDGE_GAP_MS: usize = 250;
const MIN_DURATION_FACTOR: f64 = 0.35;
const MAX_DURATION_FACTOR: f64 = 2.5;
// Some MOSS pauses have an audible noise floor that trim v2 normally preserves.
const RUNAWAY_SILENCE_DB: i32 = -30;

#[derive(Debug)]
struct ScriptTooLong(String);

impl std::fmt::Display for ScriptTooLong {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for ScriptTooLong {}

#[derive(Debug)]
struct TruncatedTake(String);

impl std::fmt::Display for TruncatedTake {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for TruncatedTake {}

pub struct Options {
    pub content: PathBuf,
    pub selection: Selection,
    pub cache: PathBuf,
    pub voices: PathBuf,
    pub ffmpeg: PathBuf,
    pub moss: MossOptions,
    pub clip_timeout: Duration,
    pub legacy_takes: Option<PathBuf>,
    pub silence: SilenceOptions,
    pub budget: Option<Duration>,
    pub priority: bool,
    pub retakes: usize,
    pub retry_failed: bool,
    pub repair_asr: Option<AsrOptions>,
}

#[derive(Serialize)]
pub struct Report {
    pub ok: bool,
    pub elapsed_s: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stopped: Option<&'static str>,
    pub clips: Vec<ClipReport>,
}

#[derive(Serialize)]
pub struct ClipReport {
    pub id: String,
    pub station: String,
    pub kind: radio_core::model::Kind,
    pub personas: Vec<String>,
    pub tier: u8,
    pub attempts: usize,
    pub source: &'static str,
    pub elapsed_s: f64,
    /// Rough script duration at 15 characters/s, including planned gaps.
    pub expected_duration_s: f64,
    pub rtf: Option<f64>,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub entry: Option<Entry>,
    /// Silence before and after post-processing, for clips processed in this run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub silence: Option<SilenceChange>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

#[derive(Clone, Copy, Serialize)]
pub struct SilenceChange {
    pub before: SilenceStats,
    pub after: SilenceStats,
}

/// The engine ID of finished clips: the model, the pipeline version, and the
/// silence settings when they are not the defaults.
fn engine_id(silence: SilenceOptions) -> String {
    let mut id = format!("{MODEL_ENGINE}-p{PIPELINE_VERSION}");
    if silence != SilenceOptions::default() {
        id.push_str(&format!(
            "-s{}.{}.{}.{}",
            silence.relative_db, silence.edge_ms, silence.pause_limit_ms, silence.pause_keep_ms
        ));
    }
    id
}

fn post_process(
    samples: &[f32],
    silence: SilenceOptions,
    ffmpeg: &Path,
    scratch: &Path,
    qc_turns: Option<&[Turn<'_>]>,
) -> Result<(audio::Encoded, SilenceChange)> {
    let trimmed = silence::trim(samples, silence);
    let mut clip = audio::encode(&trimmed, ffmpeg, scratch)?;
    let after = if let Some(turns) = qc_turns {
        let path = scratch.join("clip.ogg");
        let decoded = audio::decode(ffmpeg, &path)?;
        let measured = silence::stats(&decoded, silence);
        // Encoding and normalization can change quiet windows enough to join
        // separate gaps or move an edge. Use the decoded timing for one more
        // cut on the PCM and measure the new encoded clip before accepting it.
        if qc::can_trim_failure(measured, turns, silence)
            && let Some(repaired) = silence::trim_measured(&trimmed, &decoded, silence)
        {
            clip = audio::encode(&repaired, ffmpeg, scratch)?;
            silence::stats(&audio::decode(ffmpeg, &path)?, silence)
        } else {
            measured
        }
    } else {
        silence::stats(&trimmed, silence)
    };
    Ok((
        clip,
        SilenceChange {
            before: silence::stats(samples, silence),
            after,
        },
    ))
}

pub fn run(options: &Options, content: &Content) -> Result<Report> {
    let started = Instant::now();
    options.silence.validate()?;
    let engine = engine_id(options.silence);
    // Synthesized audio keeps the ID of the first pipeline, so that changes to
    // the post-processing never invalidate it.
    let source_engine = format!("{MODEL_ENGINE}-p1");
    let mut segments = options.selection.select(&options.content, content)?;
    if options.priority {
        selection::prioritize(&mut segments);
    }
    if segments.is_empty() {
        return Ok(Report {
            ok: true,
            elapsed_s: started.elapsed().as_secs_f64(),
            clips: Vec::new(),
            stopped: None,
        });
    }
    let prepared: Vec<_> = segments
        .into_iter()
        .map(|segment| (segment, selection::station_turns(segment, content)))
        .collect();
    audio::verify_ffmpeg(&options.ffmpeg)?;
    let base = options.voices.parent().unwrap_or(Path::new("."));
    let configs: BTreeMap<String, VoiceConfig> = serde_json::from_slice(
        &fs::read(&options.voices)
            .map_err(|error| format!("{}: {error}", options.voices.display()))?,
    )
    .map_err(|error| format!("{}: {error}", options.voices.display()))?;
    let mut voices = BTreeMap::new();
    for (_, turns) in &prepared {
        for turn in turns.iter().flatten() {
            if let std::collections::btree_map::Entry::Vacant(entry) = voices.entry(turn.persona) {
                let config = configs
                    .get(turn.persona)
                    .ok_or_else(|| format!("missing voice config for {}", turn.persona))?;
                entry.insert(config.load(base)?);
            }
        }
    }
    let legacy = options
        .legacy_takes
        .as_deref()
        .map(Legacy::open)
        .transpose()?;
    let mut cache = cache::Cache::open(&options.cache)?;
    let mut moss = moss::Moss::new(&options.moss, options.cache.join("moss.log"));
    let work = tempfile::tempdir_in(&options.cache)?;
    let mut failures = failure::Ledger::open(&options.cache)?;
    let quarantines = qc::QuarantineHistory::open(&options.cache)?;
    let mut stopped = None;
    let mut clips = Vec::with_capacity(prepared.len());
    for (segment, turns) in prepared {
        let mut report = ClipReport {
            id: segment.id.clone(),
            station: segment.station.clone(),
            kind: segment.kind,
            personas: Vec::new(),
            tier: selection::priority(segment),
            attempts: 0,
            source: "failed",
            elapsed_s: 0.0,
            expected_duration_s: turns
                .as_ref()
                .map_or(0.0, |turns| expected_clip_seconds(turns)),
            rtf: None,
            entry: None,
            silence: None,
            notes: Vec::new(),
        };
        if !options.retry_failed && failures.contains(&segment.id) {
            report.source = "skipped_failed";
            clips.push(report);
            continue;
        }
        let start = Instant::now();
        let budget_reached = options
            .budget
            .is_some_and(|budget| start.duration_since(started) >= budget);
        let draft = segment.status == Status::Draft;
        if let Ok(turns) = turns {
            report.personas = turns.iter().map(|turn| turn.persona.to_owned()).collect();
            let dialogue = segment.turns.is_some();
            // Chunking is a synthesis strategy for the same script and voice.
            // Prefer a passing cached take regardless of how it was generated.
            let keys = cache::Keys {
                render: render_key(&turns, &voices, dialogue, &engine)?,
                source: render_key(&turns, &voices, dialogue, &source_engine)?,
                engine: engine.clone(),
            };
            let existing = cache
                .find(&segment.id, &keys.source, &engine)
                .filter(|entry| !quarantines.contains(&entry.sha256));
            if let Some(mut entry) = existing
                .clone()
                .filter(|entry| entry.engine == engine && entry.qc_passed)
            {
                entry.source_key = Some(keys.source);
                entry.render_key = keys.render;
                entry.draft = draft;
                cache.associate(&segment.id, &entry)?;
                report.source = "cache";
                report.entry = Some(entry);
            } else if budget_reached {
                stopped = Some("budget");
                report.source = "pending";
                cache.invalidate(&segment.id)?;
            } else {
                let source_path = cache.source_path(&keys.source);
                cache.invalidate(&segment.id)?;
                let candidates = [
                    (
                        "source",
                        (quarantines.count(&segment.id) == 0 && source_path.exists())
                            .then_some(source_path),
                    ),
                    (
                        "retouch",
                        existing
                            .as_ref()
                            .and_then(|entry| cache.clip_path(entry).ok()),
                    ),
                    (
                        "legacy",
                        legacy
                            .as_ref()
                            .and_then(|legacy| legacy.find(segment, &turns, &voices)),
                    ),
                ];
                let assess = |samples: &[f32]| {
                    let (mut clip, change) = post_process(
                        samples,
                        options.silence,
                        &options.ffmpeg,
                        work.path(),
                        Some(&turns),
                    )?;
                    if quarantines.contains(&sha256(&clip.bytes)) {
                        return Err("QC: audio digest was previously quarantined".into());
                    }
                    qc::check_encoded(&clip, change.after, &turns, options.silence).map_err(
                        |error| {
                            let evidence = cache.save_rejected(&clip);
                            match evidence {
                                Ok(path) => format!("{error} ({})", path.display()),
                                Err(save_error) => {
                                    format!("{error} (could not save rejected audio: {save_error})")
                                }
                            }
                        },
                    )?;
                    clip.duration_ms = change.after.duration_ms as u64;
                    Ok::<_, Box<dyn Error>>((clip, change))
                };
                let mut accepted = None;
                for (source, path) in candidates {
                    let Some(path) = path else { continue };
                    let candidate = if source == "retouch" {
                        audio::decode(&options.ffmpeg, &path)
                    } else {
                        read_source(&path)
                    };
                    match candidate.and_then(|samples| {
                        let (clip, change) = assess(&samples)?;
                        Ok((samples, clip, change))
                    }) {
                        Ok(result) => {
                            report.source = source;
                            accepted = Some(result);
                            break;
                        }
                        Err(error) => report.notes.push(format!("{source}: {error}")),
                    }
                }
                if accepted.is_none() {
                    let previous_attempts = failures.attempts_for(&segment.id)
                        + moss::Take::ALL.len() * quarantines.count(&segment.id);
                    let takes = options.retakes.saturating_add(1).min(moss::Take::ALL.len());
                    for attempt in moss::Take::ALL.into_iter().take(takes) {
                        moss.ready()?;
                        report.attempts += 1;
                        let synthesis = Instant::now();
                        let result = synthesize(
                            &mut moss,
                            &turns,
                            &voices,
                            segment,
                            attempt,
                            previous_attempts as u64,
                            options,
                        )
                        .inspect_err(|_| {
                            if report.attempts == takes && !moss.last_wav().is_empty() {
                                match cache.save_rejected_wav(moss.last_wav()) {
                                    Ok(path) => report.notes.push(format!(
                                        "Last rejected MOSS response: {}",
                                        path.display()
                                    )),
                                    Err(error) => report.notes.push(format!(
                                        "Could not save rejected MOSS response: {error}"
                                    )),
                                }
                            }
                        })
                        .and_then(|samples| {
                            let synthesis_s = synthesis.elapsed().as_secs_f64();
                            let (clip, change) = assess(&samples)?;
                            Ok((samples, clip, change, synthesis_s))
                        });
                        match result {
                            Ok((samples, clip, change, synthesis_s)) => {
                                report.source = "moss";
                                report.rtf = Some(synthesis_s * 1_000.0 / clip.duration_ms as f64);
                                accepted = Some((samples, clip, change));
                                break;
                            }
                            Err(error) => {
                                let note = format!("{} take: {error}", attempt.label());
                                eprintln!("{}: {note}", segment.id);
                                report.notes.push(note);
                                if error.is::<ureq::Error>() {
                                    moss.reset();
                                }
                            }
                        }
                    }
                }
                if let Some((samples, clip, change)) = accepted {
                    if matches!(report.source, "moss" | "legacy") {
                        cache.save_source(&keys.source, &samples)?;
                    }
                    report.silence = Some(change);
                    report.entry = Some(cache.store(&segment.id, keys, clip, draft)?);
                }
            }
        } else if budget_reached {
            stopped = Some("budget");
            report.source = "pending";
            cache.invalidate(&segment.id)?;
        } else if let Err(error) = turns {
            cache.invalidate(&segment.id)?;
            report.notes.push(error.to_string());
        }
        if report.source == "failed" {
            failures.record(segment, &report)?;
            eprintln!("{}: failed", segment.id);
        } else if let Some(entry) = &report.entry {
            failures.clear(&segment.id)?;
            if report.source != "cache" {
                eprintln!(
                    "{}: {} completed ({} ms)",
                    segment.id, report.source, entry.duration_ms
                );
            }
        }
        report.elapsed_s = start.elapsed().as_secs_f64();
        clips.push(report);
    }
    Ok(Report {
        ok: clips.iter().all(|clip| clip.source != "failed"),
        stopped,
        elapsed_s: started.elapsed().as_secs_f64(),
        clips,
    })
}

fn render_key(
    turns: &[Turn<'_>],
    voices: &BTreeMap<&str, Voice>,
    dialogue: bool,
    engine: &str,
) -> Result<String> {
    let refs: Vec<_> = turns
        .iter()
        .map(|turn| -> Result<String> {
            let voice = &voices[turn.persona];
            if voice.continuation {
                Ok(sha256(&serde_json::to_vec(&(
                    &voice.wav_hash,
                    &voice.text,
                ))?))
            } else {
                Ok(voice.wav_hash.clone())
            }
        })
        .collect::<Result<_>>()?;
    if dialogue {
        let ref_hash = sha256(&serde_json::to_vec(&refs)?);
        let turns: Vec<_> = turns
            .iter()
            .map(|turn| radio_core::model::Turn {
                persona: turn.persona.to_owned(),
                text: turn.text.clone(),
            })
            .collect();
        Ok(render_cache::render_key(
            "",
            Some(&turns),
            None,
            engine,
            &ref_hash,
        ))
    } else {
        let turn = &turns[0];
        Ok(render_cache::render_key(
            &turn.text,
            None,
            Some(turn.persona),
            engine,
            &refs[0],
        ))
    }
}

fn read_source(path: &Path) -> Result<Vec<f32>> {
    let file = File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
    audio::read_wav(BufReader::new(file))
}

fn synthesize(
    moss: &mut moss::Moss<'_>,
    turns: &[Turn<'_>],
    voices: &BTreeMap<&str, Voice>,
    segment: &Segment,
    attempt: moss::Take,
    previous_attempts: u64,
    options: &Options,
) -> Result<Vec<f32>> {
    let deadline = Instant::now() + options.clip_timeout;
    let dialogue = segment.turns.is_some();
    let lang = qc::base_language(&segment.lang);
    let mut samples = Vec::new();
    let mut previous_pause = false;
    for (i, turn) in turns.iter().enumerate() {
        let pause = dialogue && short_turn::is_pause(&turn.parts);
        if i > 0 {
            let gap = if pause || previous_pause {
                ELLIPSIS_EDGE_GAP_MS
            } else {
                TURN_GAP_MS
            };
            append_gap(&mut samples, gap);
        }
        previous_pause = pause;
        if pause {
            continue;
        }
        for (j, line) in turn.parts.iter().enumerate() {
            if j > 0 {
                append_gap(&mut samples, PAUSE_MS);
            }
            if !line.is_empty() {
                let mut generate = |part: &str, take, minimum| {
                    let limits = moss::FrameLimits {
                        minimum,
                        maximum: moss::audio_frame_limit(part),
                    };
                    let mut request = |limits| {
                        let remaining = deadline
                            .checked_duration_since(Instant::now())
                            .ok_or("clip synthesis timed out")?;
                        moss.generate(
                            part,
                            &voices[turn.persona],
                            take,
                            previous_attempts,
                            remaining,
                            limits,
                        )
                    };
                    if dialogue {
                        moss::with_larger_caps(limits, request)
                    } else {
                        request(limits)
                    }
                };
                let result = if dialogue && short_turn::is_short(line) {
                    let verify = options.repair_asr.as_ref().map(|asr| {
                        |samples: &[f32]| {
                            qc::verify_short_read(asr, samples, line, lang, &options.cache)
                        }
                    });
                    short_turn::synthesize(line, lang, attempt, options.silence, generate, verify)
                } else {
                    synthesize_chunks(line, options.silence, |part| {
                        check_take(generate(part, attempt, 0)?, part, options.silence, false)
                    })
                };
                let speech = result.map_err(|error| {
                    if error.is::<ureq::Error>() {
                        return error;
                    }
                    let excerpt: String = line.chars().take(48).collect();
                    format!("turn {} ({}), {excerpt:?}: {error}", i + 1, turn.persona).into()
                })?;
                samples.extend(speech);
            }
        }
    }
    Ok(samples)
}

// A smaller request can recover a frame-limited part within the same take and
// deadline. The outer retake loop still handles a failed chunk or clip QC.
fn synthesize_chunks(
    line: &str,
    settings: SilenceOptions,
    mut generate: impl FnMut(&str) -> Result<Vec<f32>>,
) -> Result<Vec<f32>> {
    let budget = moss::chunk_char_budget();
    let plan = if moss::exceeds_frame_budget(line) {
        chunks::split(line, budget)
    } else {
        vec![line]
    };
    let mut samples = Vec::new();
    for part in &plan {
        match generate(part) {
            Ok(speech) if plan.len() == 1 => return Ok(speech),
            Ok(speech) => append_chunk(&mut samples, &speech, settings),
            Err(error) if error.is::<ScriptTooLong>() || error.is::<moss::FrameLimit>() => {
                let smaller = chunks::split(part, budget.min(part.chars().count().div_ceil(2)));
                if smaller.len() == 1 {
                    return Err(error);
                }
                for piece in smaller {
                    append_chunk(&mut samples, &generate(piece)?, settings);
                }
            }
            Err(error) => return Err(error),
        }
    }
    Ok(samples)
}

fn append_chunk(samples: &mut Vec<f32>, speech: &[f32], settings: SilenceOptions) {
    if !samples.is_empty() {
        append_gap(samples, CHUNK_GAP_MS);
    }
    samples.extend(silence::trim_edges(
        speech,
        SilenceOptions {
            edge_ms: settings.edge_ms.min(CHUNK_EDGE_MS),
            ..settings
        },
    ));
}

fn append_gap(samples: &mut Vec<f32>, ms: usize) {
    samples.resize(samples.len() + ms * audio::SOURCE_RATE / 1_000, 0.0);
}

fn expected_clip_seconds(turns: &[Turn<'_>]) -> f64 {
    let pauses = turns.iter().map(|turn| turn.parts.len() - 1).sum::<usize>();
    let gap_ms = pauses * PAUSE_MS + (turns.len() - 1) * TURN_GAP_MS;
    let speech_s = turns
        .iter()
        .flat_map(|turn| &turn.parts)
        .filter(|line| !line.is_empty())
        .map(|line| expected_seconds(line))
        .sum::<f64>();
    speech_s + gap_ms as f64 / 1_000.0
}

fn expected_seconds(text: &str) -> f64 {
    (text.chars().count() as f64 / SCRIPT_CHARS_PER_SECOND).max(1.0)
}

fn check_take(
    samples: Vec<f32>,
    text: &str,
    settings: SilenceOptions,
    short: bool,
) -> Result<Vec<f32>> {
    let expected = expected_seconds(text);
    let (minimum, maximum) = if short {
        (short_turn::MIN_SECONDS, short_turn::MAX_SECONDS)
    } else {
        (
            MIN_DURATION_FACTOR * expected,
            MAX_DURATION_FACTOR * expected,
        )
    };
    let duration = |audio: &[f32]| audio.len() as f64 / audio::SOURCE_RATE as f64;
    let raw = duration(&samples);
    // Apply the same silence cuts used for the output when assessing duration.
    // Keep the original samples for assembly and a single post-processing pass.
    let seconds = duration(&silence::trim(&samples, settings));
    if short {
        let stats = silence::stats(&samples, settings);
        if stats.leading_ms == stats.duration_ms {
            return Err(audio::InaudibleWav.into());
        }
    }
    if seconds > maximum {
        if !short && settings.relative_db < RUNAWAY_SILENCE_DB {
            let rescued = silence::trim(
                &samples,
                SilenceOptions {
                    relative_db: RUNAWAY_SILENCE_DB,
                    ..settings
                },
            );
            // Keep both bounds when rescuing a noisy take. This can remove
            // quiet gaps, but cannot hide sustained off-script speech.
            if (minimum..=maximum).contains(&duration(&rescued)) {
                return Ok(rescued);
            }
        }
        return Err(ScriptTooLong(format!(
            "runaway duration {seconds:.2}s after silence trim ({raw:.2}s raw, expected ~{expected:.2}s)"
        ))
        .into());
    }
    if seconds < minimum {
        return Err(TruncatedTake(format!(
            "possible truncation at {seconds:.2}s after silence trim ({raw:.2}s raw, expected ~{expected:.2}s)"
        ))
        .into());
    }
    Ok(samples)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::silence::tests::{silence as quiet, tone};

    #[test]
    fn preserves_the_existing_key_for_a_short_cached_script() {
        let script = "Yeah. Got the next pick right here. Tap in.".to_owned();
        let turns = [Turn {
            persona: "en_h2",
            text: script.clone(),
            parts: vec![script],
        }];
        let voices = BTreeMap::from([(
            "en_h2",
            Voice {
                wav_b64: String::new(),
                wav_hash: "500a34df7f86b3440f5944123dad680fdb4605aac2f3ab92ada51ddb9e9fcd2f".into(),
                text: "Yeah. I'm in the booth getting the next record ready. Put the windows down a little. Let that bass come through. We got time. Keep it right there. Let it ride.".into(),
                continuation: true,
            },
        )]);
        let engine = engine_id(SilenceOptions::default());
        assert_eq!(
            render_key(&turns, &voices, false, &engine).unwrap(),
            "d966b27a31304f6ecd55b1211bd8e26ca51cc278f65a945414d403f0ce91c7ad"
        );
    }

    #[test]
    fn splits_a_script_over_the_frame_budget_before_synthesis() {
        let line = "Ranked. Three, wedding dress. Not hers. Two, a pole. ".repeat(5);
        let mut calls = Vec::new();
        synthesize_chunks(&line, SilenceOptions::default(), |piece| {
            calls.push(piece.to_owned());
            Ok(tone(400, 0.4))
        })
        .unwrap();
        assert!(calls.len() > 1);
        assert!(
            calls
                .iter()
                .all(|piece| piece.chars().count() <= moss::chunk_char_budget())
        );
        assert_eq!(calls.join(" "), line.trim());
    }

    #[test]
    fn retries_a_length_failure_in_smaller_requests_and_leaves_a_short_join() {
        let line = "First fragment. Next fragment.";
        let mut calls = Vec::new();
        let settings = SilenceOptions::default();
        let joined = synthesize_chunks(line, settings, |piece| {
            calls.push(piece.to_owned());
            if piece == line {
                return Err(ScriptTooLong("MOSS reached the frame limit".into()).into());
            }
            Ok([quiet(180), tone(400, 0.4), quiet(650)].concat())
        })
        .unwrap();

        assert_eq!(calls, [line, "First fragment.", "Next fragment."]);
        let measured = silence::stats(&joined, settings);
        assert_eq!(measured.leading_ms, 30);
        assert_eq!(measured.trailing_ms, 30);
        assert_eq!(measured.max_internal_ms, 310);
        assert_eq!(measured.duration_ms, 1_170);
    }

    #[test]
    fn measures_duration_after_silence_cuts() {
        let settings = SilenceOptions::default();
        let text = "Back to it. Lock in. Already.";
        let padded = [
            quiet(1_200),
            tone(950, 0.3),
            quiet(4_000),
            tone(950, 0.3),
            quiet(800),
        ]
        .concat();
        assert_eq!(
            check_take(padded.clone(), text, settings, false).unwrap(),
            padded
        );
        let noisy = [tone(950, 0.3), tone(5_000, 0.0045), tone(950, 0.3)].concat();
        assert_eq!(silence::trim(&noisy, settings).len(), noisy.len());
        let rescued = check_take(noisy, text, settings, false).unwrap();
        assert_eq!(rescued.len(), 2_250 * audio::SOURCE_RATE / 1_000);
        let runaway = [tone(4_000, 0.3), quiet(1_500), tone(4_000, 0.3)].concat();
        assert!(
            check_take(runaway, text, settings, false)
                .unwrap_err()
                .to_string()
                .contains("runaway")
        );
        let truncated = [tone(300, 0.3), quiet(3_000)].concat();
        assert!(
            check_take(truncated, text, settings, false)
                .unwrap_err()
                .to_string()
                .contains("truncation")
        );
    }
}

#[derive(Deserialize)]
struct Take {
    host: String,
    segment_id: String,
    take: String,
    text: String,
}

struct Legacy<'a> {
    root: &'a Path,
    ref_hash: String,
    takes: BTreeMap<String, Take>,
}

impl<'a> Legacy<'a> {
    fn open(root: &'a Path) -> Result<Self> {
        #[derive(Deserialize)]
        struct Metrics {
            revision: String,
            references: BTreeMap<String, Vec<Reference>>,
        }
        #[derive(Deserialize)]
        struct Reference {
            sha256: String,
        }
        let metrics_path = root.join("moss/metrics.json");
        let metrics: Metrics = serde_json::from_slice(
            &fs::read(&metrics_path)
                .map_err(|error| format!("{}: {error}", metrics_path.display()))?,
        )
        .map_err(|error| format!("{}: {error}", metrics_path.display()))?;
        let Some([reference]) = metrics.references.get("es_h1").map(Vec::as_slice) else {
            return Err(format!(
                "{}: expected a single es_h1 reference",
                metrics_path.display()
            )
            .into());
        };
        if metrics.revision != MODEL_REVISION {
            return Err(format!(
                "{}: unsupported legacy model revision",
                metrics_path.display()
            )
            .into());
        }

        let manifest = root.join("takes.json");
        let takes: Vec<Take> = serde_json::from_slice(
            &fs::read(&manifest).map_err(|error| format!("{}: {error}", manifest.display()))?,
        )
        .map_err(|error| format!("{}: {error}", manifest.display()))?;
        Ok(Self {
            root,
            ref_hash: reference.sha256.clone(),
            takes: takes
                .into_iter()
                .map(|take| (take.segment_id.clone(), take))
                .collect(),
        })
    }

    fn find(
        &self,
        segment: &Segment,
        turns: &[Turn<'_>],
        voices: &BTreeMap<&str, Voice>,
    ) -> Option<PathBuf> {
        let [turn] = turns else { return None };
        let [_] = turn.parts.as_slice() else {
            return None;
        };
        let take = self.takes.get(&segment.id)?;
        let spoken = &turn.text;
        if turn.persona != "es_h1"
            || take.host != turn.persona
            || voices[turn.persona].continuation
            || voices[turn.persona].wav_hash != self.ref_hash
            || normalize(spoken) != normalize(&take.text)
        {
            return None;
        }
        let id = segment.id.strip_prefix("seg_")?.to_ascii_lowercase();
        if id != take.take || id.len() != 26 || !id.bytes().all(|byte| byte.is_ascii_alphanumeric())
        {
            return None;
        }
        Some(
            self.root
                .join("moss")
                .join("es_h1")
                .join(format!("{id}.wav")),
        )
    }
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
