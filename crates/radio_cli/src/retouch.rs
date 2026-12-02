use std::path::PathBuf;

use clap::Args;
use radio_render::{RetouchOptions, SilenceStats};

use crate::app::Result;
use crate::render::{SilenceArgs, default_gpu_lock};

#[derive(Args)]
pub struct RetouchArgs {
    #[arg(long, default_value = "out/cache")]
    cache: PathBuf,
    #[arg(long, default_value = "ffmpeg")]
    ffmpeg: PathBuf,
    #[arg(long)]
    gpu_lock: Option<PathBuf>,
    /// Run even while a render holds the GPU lock. A cache that is being
    /// rendered stays locked either way.
    #[arg(long)]
    force: bool,
    #[command(flatten)]
    silence: SilenceArgs,
}

pub fn run(args: RetouchArgs, json: bool) -> Result<u8> {
    let report = radio_render::retouch(&RetouchOptions {
        cache: args.cache,
        ffmpeg: args.ffmpeg,
        silence: args.silence.into(),
        gpu_lock: match args.gpu_lock {
            Some(path) => path,
            None => default_gpu_lock()?,
        },
        force: args.force,
    })?;
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("segments\tstatus\tlead/trail/max pause ms\tduration ms\tLUFS\tdBTP");
        let silence = |stats: Option<SilenceStats>| {
            stats.map_or_else(
                || "-".to_owned(),
                |s| format!("{}/{}/{}", s.leading_ms, s.trailing_ms, s.max_internal_ms),
            )
        };
        let duration = |stats: Option<SilenceStats>| {
            stats.map_or_else(|| "-".to_owned(), |s| s.duration_ms.to_string())
        };
        for clip in &report.clips {
            println!(
                "{}\t{}\t{} -> {}\t{} -> {}\t{:.2}\t{:.2}",
                clip.ids.join(","),
                clip.status,
                silence(clip.before),
                silence(clip.after),
                duration(clip.before),
                duration(clip.after),
                clip.loudness_lufs,
                clip.true_peak_dbtp,
            );
        }
        for (label, totals) in [("before", &report.before), ("after", &report.after)] {
            println!(
                "{label}: {} clips, {} with > 1 s leading silence, {} with a pause > 1.5 s, {:.1} s",
                totals.clips,
                totals.leading_over_1s,
                totals.internal_over_1500ms,
                totals.duration_ms as f64 / 1_000.0,
            );
        }
    }
    Ok(u8::from(!report.ok))
}
