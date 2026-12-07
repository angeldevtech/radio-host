use std::path::PathBuf;

use radio_render::{AsrOptions, QcOptions};

use crate::app::{Result, has_errors, report_diagnostics};
use crate::{input, render::SilenceArgs};

#[derive(clap::Args)]
pub struct Options {
    #[arg(long, default_value = "content")]
    content: PathBuf,
    #[arg(long, default_value = "out/cache")]
    cache: PathBuf,
    #[arg(long, default_value = "ffmpeg")]
    ffmpeg: PathBuf,
    #[arg(long, value_delimiter = ',')]
    segments: Vec<String>,
    /// Read one segment ID per line.
    #[arg(long, conflicts_with = "segments")]
    segments_file: Option<PathBuf>,
    /// Reuse a pass for matching audio, script and QC settings.
    #[arg(long, conflicts_with = "asr")]
    previous_report: Option<PathBuf>,
    #[arg(long)]
    quarantine: bool,
    /// Check script word recall with faster-whisper on CPU.
    #[arg(long)]
    asr: bool,
    #[arg(long, default_value = "python", requires = "asr")]
    asr_python: PathBuf,
    #[arg(long, default_value = "workers/qc_asr.py", requires = "asr")]
    asr_worker: PathBuf,
    #[arg(long, default_value = "small", requires = "asr")]
    asr_model: String,
    #[arg(long, default_value_t = 0.70, requires = "asr")]
    asr_min_recall: f64,
    /// Stop starting new transcriptions after this many seconds, or 0 for no limit.
    #[arg(long, default_value_t = 0, requires = "asr")]
    asr_max_seconds: u64,
    #[command(flatten)]
    silence: SilenceArgs,
}

pub fn run(args: Options, json: bool) -> Result<u8> {
    if !(0.0..=1.0).contains(&args.asr_min_recall) {
        return Err("--asr-min-recall must be between 0 and 1".into());
    }
    let (content, mut diagnostics) = input::read_content(&args.content)?;
    if has_errors(&diagnostics) {
        return report_diagnostics(&mut diagnostics, json, None);
    }
    let segments = if let Some(path) = &args.segments_file {
        let ids: Vec<_> = std::fs::read_to_string(path)?
            .lines()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
            .collect();
        if ids.is_empty() {
            return Err("the segment list is empty".into());
        }
        ids
    } else {
        args.segments
    };
    let report = radio_render::quality_check(
        &QcOptions {
            cache: args.cache,
            ffmpeg: args.ffmpeg,
            segments,
            silence: args.silence.into(),
            quarantine: args.quarantine,
            previous_report: args.previous_report,
            asr: args.asr.then_some(AsrOptions {
                python: args.asr_python,
                worker: args.asr_worker,
                model: args.asr_model,
                min_recall: args.asr_min_recall,
                max_seconds: args.asr_max_seconds,
            }),
        },
        &content,
    )?;
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        for clip in &report.clips {
            if !clip.reasons.is_empty() {
                println!("{}  {}", clip.id, clip.reasons.join(", "));
            }
        }
        println!(
            "Checked {} clips, {} failed, {} quarantined, {} transcribed, {} ASR pending",
            report.clips.len(),
            report
                .clips
                .iter()
                .filter(|clip| !clip.reasons.is_empty())
                .count(),
            report.quarantined.len(),
            report.asr_checked,
            report.asr_pending
        );
    }
    Ok(u8::from(!report.ok))
}
