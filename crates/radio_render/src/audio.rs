use std::io::Read;
use std::path::Path;
use std::process::{Command, Output};

use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use rubato::{FftFixedInOut, Resampler};
use serde::Deserialize;

use crate::Result;

pub(crate) const SOURCE_RATE: usize = 24_000;
const OUTPUT_RATE: usize = 48_000;
const TARGET: &str = "loudnorm=I=-16:TP=-1.3:LRA=11";
const PEAK_CEILING: f64 = -1.0;

pub(crate) fn verify_ffmpeg(ffmpeg: &Path) -> Result<()> {
    let output = Command::new(ffmpeg)
        .arg("-version")
        .output()
        .map_err(|error| format!("{}: {error}", ffmpeg.display()))?;
    if !output.status.success() {
        return Err(format!(
            "{} exited {} during preflight",
            ffmpeg.display(),
            output.status
        )
        .into());
    }
    Ok(())
}

pub(crate) fn read_wav(reader: impl Read) -> Result<Vec<f32>> {
    let mut wav = WavReader::new(reader)?;
    let spec = wav.spec();
    if spec.sample_rate != SOURCE_RATE as u32 || spec.channels != 1 {
        return Err(format!(
            "expected 24 kHz mono WAV, got {} Hz and {} channels",
            spec.sample_rate, spec.channels
        )
        .into());
    }
    let samples = match spec.sample_format {
        SampleFormat::Float => wav.samples::<f32>().collect::<hound::Result<Vec<_>>>()?,
        SampleFormat::Int => {
            let scale = 2_f32.powi(i32::from(spec.bits_per_sample) - 1);
            wav.samples::<i32>()
                .map(|sample| sample.map(|value| value as f32 / scale))
                .collect::<hound::Result<Vec<_>>>()?
        }
    };
    if samples.iter().any(|s| !s.is_finite()) || samples.iter().all(|s| s.abs() < 0.006) {
        return Err(InaudibleWav.into());
    }
    Ok(samples)
}

#[derive(Debug)]
pub(crate) struct InaudibleWav;

impl std::fmt::Display for InaudibleWav {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("WAV has invalid samples or no audible speech")
    }
}

impl std::error::Error for InaudibleWav {}

pub(crate) fn write_source(
    writer: impl std::io::Write + std::io::Seek,
    samples: &[f32],
) -> Result<()> {
    write_wav(writer, SOURCE_RATE, samples)
}

pub(crate) fn decode(ffmpeg: &Path, clip: &Path) -> Result<Vec<f32>> {
    let output = run_ffmpeg(ffmpeg, clip, |cmd| {
        cmd.args([
            "-ac",
            "1",
            "-ar",
            "24000",
            "-f",
            "f32le",
            "-c:a",
            "pcm_f32le",
            "-",
        ]);
    })?;
    let (frames, _) = output.stdout.as_chunks::<4>();
    Ok(frames.iter().copied().map(f32::from_le_bytes).collect())
}

fn resample(samples: &[f32]) -> Result<Vec<f32>> {
    let mut resampler = FftFixedInOut::<f32>::new(SOURCE_RATE, OUTPUT_RATE, 480, 1)?;
    let chunk_len = resampler.input_frames_next();
    let target_len = samples.len() * OUTPUT_RATE / SOURCE_RATE;
    let delay = resampler.output_delay();
    let mut output = Vec::with_capacity(target_len + delay + resampler.output_frames_next());
    let mut tail = vec![0.0; chunk_len];
    for chunk in samples.chunks(chunk_len) {
        let input = if chunk.len() == chunk_len {
            chunk
        } else {
            tail[..chunk.len()].copy_from_slice(chunk);
            &tail
        };
        output.extend(&resampler.process(&[input], None)?[0]);
    }
    if output.len() < target_len + delay {
        tail.fill(0.0);
        output.extend(&resampler.process(&[&tail], None)?[0]);
    }
    Ok(output[delay..delay + target_len].to_vec())
}

pub(crate) struct Encoded {
    pub bytes: Vec<u8>,
    pub duration_ms: u64,
    pub loudness_lufs: f64,
    pub true_peak_dbtp: f64,
}

#[derive(Deserialize)]
struct Loudness {
    input_i: String,
    input_tp: String,
    input_lra: String,
    input_thresh: String,
    target_offset: String,
}

pub(crate) fn encode(samples: &[f32], ffmpeg: &Path, scratch: &Path) -> Result<Encoded> {
    let resampled = resample(samples)?;
    let input = scratch.join("input.wav");
    let normalized = scratch.join("normalized.wav");
    let clip = scratch.join("clip.ogg");
    write_wav(std::fs::File::create(&input)?, OUTPUT_RATE, &resampled)?;

    encode_wav(&input, &normalized, &clip, resampled.len(), ffmpeg)
}

fn write_wav(
    writer: impl std::io::Write + std::io::Seek,
    rate: usize,
    samples: &[f32],
) -> Result<()> {
    let mut wav = WavWriter::new(
        writer,
        WavSpec {
            channels: 1,
            sample_rate: rate as u32,
            bits_per_sample: 32,
            sample_format: SampleFormat::Float,
        },
    )?;
    for sample in samples {
        wav.write_sample(*sample)?;
    }
    wav.finalize()?;

    Ok(())
}

fn encode_wav(
    input: &Path,
    normalized: &Path,
    clip: &Path,
    frames: usize,
    ffmpeg: &Path,
) -> Result<Encoded> {
    let stats = measure(ffmpeg, input)?;
    if !stats.input_i.parse::<f64>()?.is_finite() {
        return Err("audio is too short or quiet to measure integrated loudness".into());
    }
    let filter = format!(
        "{TARGET}:measured_I={}:measured_TP={}:measured_LRA={}:measured_thresh={}:offset={}:linear=true",
        stats.input_i, stats.input_tp, stats.input_lra, stats.input_thresh, stats.target_offset
    );
    run_ffmpeg(ffmpeg, input, |cmd| {
        cmd.args(["-af", &filter, "-ar", "48000", "-c:a", "pcm_f32le"])
            .arg(normalized);
    })?;

    // Opus can overshoot the input peak. Measure the decoded signal and add
    // attenuation before re-encoding if the headroom was insufficient.
    let mut gain_db = 0.0;
    for _ in 0..4 {
        run_ffmpeg(ffmpeg, normalized, |cmd| {
            cmd.args([
                "-af",
                &format!("volume={gain_db}dB"),
                "-ar",
                "48000",
                "-ac",
                "1",
                "-c:a",
                "libopus",
                "-b:a",
                "32k",
                "-vbr",
                "on",
                "-application",
                "audio",
                "-map_metadata",
                "-1",
                "-fflags",
                "+bitexact",
                "-f",
                "ogg",
            ])
            .arg(clip);
        })?;
        let stats = measure(ffmpeg, clip)?;
        let (loudness_lufs, true_peak_dbtp) = stats.decoded_levels()?;
        if !loudness_lufs.is_finite() || !true_peak_dbtp.is_finite() {
            return Err("decoded Opus has no measurable loudness or true peak".into());
        }
        if true_peak_dbtp <= PEAK_CEILING {
            return Ok(Encoded {
                bytes: std::fs::read(clip)?,
                duration_ms: (frames as u64 * 1_000).div_ceil(OUTPUT_RATE as u64),
                loudness_lufs,
                true_peak_dbtp,
            });
        }
        gain_db -= true_peak_dbtp - PEAK_CEILING + 0.2;
    }
    Err("decoded Opus exceeded the true-peak ceiling after re-encoding".into())
}

impl Loudness {
    fn decoded_levels(&self) -> Result<(f64, f64)> {
        Ok((self.input_i.parse()?, self.input_tp.parse()?))
    }
}

pub(crate) fn measure_levels(ffmpeg: &Path, clip: &Path) -> Result<(f64, f64)> {
    measure(ffmpeg, clip)?.decoded_levels()
}

fn measure(ffmpeg: &Path, input: &Path) -> Result<Loudness> {
    let output = run_ffmpeg(ffmpeg, input, |cmd| {
        cmd.args([
            "-af",
            &format!("{TARGET}:print_format=json"),
            "-f",
            "null",
            "-",
        ]);
    })?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let start = stderr
        .rfind('{')
        .ok_or("FFmpeg loudnorm did not report measurements")?;
    let end = stderr[start..]
        .find('}')
        .ok_or("incomplete FFmpeg loudnorm measurements")?;
    Ok(serde_json::from_str(&stderr[start..=start + end])?)
}

fn run_ffmpeg(ffmpeg: &Path, input: &Path, options: impl FnOnce(&mut Command)) -> Result<Output> {
    let mut command = Command::new(ffmpeg);
    command
        .args(["-hide_banner", "-nostats", "-nostdin", "-y", "-i"])
        .arg(input);
    options(&mut command);
    let output = command
        .output()
        .map_err(|error| format!("{}: {error}", ffmpeg.display()))?;
    if !output.status.success() {
        return Err(format!(
            "FFmpeg {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resample_has_no_padded_duration_or_delay() {
        for len in [12, 480, 481, 7680] {
            let mut signal = vec![0.0; len];
            signal[len / 2] = 1.0;
            let resampled = resample(&signal).unwrap();
            let peak = resampled
                .iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| a.total_cmp(b))
                .unwrap()
                .0;
            assert_eq!(resampled.len(), len * 2);
            assert_eq!(peak, len / 2 * 2);
        }
    }
}
