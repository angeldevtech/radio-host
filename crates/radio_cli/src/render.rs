use std::path::PathBuf;
use std::time::Duration;

use clap::Args;
use radio_core::validate::Severity;
use radio_render::{AsrOptions, MossOptions, Options, Selection, SilenceOptions};

use crate::{app::Result, input};

#[derive(clap::ValueEnum, Clone, Copy)]
enum Order {
    Id,
    Priority,
}

#[derive(Args)]
pub struct RenderArgs {
    #[arg(long, default_value = "content")]
    content: PathBuf,
    #[arg(long)]
    station: Option<String>,
    /// Track keys or library manifest paths, comma-separated or repeated.
    #[arg(long, value_delimiter = ',')]
    tracks: Vec<String>,
    /// Restrict the manifests in --tracks to this playlist.
    #[arg(long, requires = "tracks")]
    playlist: Option<String>,
    /// Only render these segment IDs from the selection.
    #[arg(long, value_delimiter = ',')]
    segments: Vec<String>,
    /// Include non-low-confidence drafts, including song drafts for demo bundles.
    #[arg(long)]
    include_drafts: bool,
    /// Include generic drafts while keeping the approved-only filter for songs.
    #[arg(long)]
    include_generic_drafts: bool,
    #[arg(long, default_value = "out/cache")]
    cache: PathBuf,
    #[arg(long, default_value = "out/voices.json")]
    voices: PathBuf,
    #[arg(long, default_value = "ffmpeg")]
    ffmpeg: PathBuf,
    #[arg(long, default_value = "moss-tts-server.exe")]
    server: PathBuf,
    #[arg(long, default_value = "out/models/moss-tts-v1.5-q8_0.gguf")]
    weights: PathBuf,
    #[arg(long)]
    gpu_lock: Option<PathBuf>,
    /// The invoking batch script already holds --gpu-lock.
    #[arg(long, requires = "gpu_lock", hide = true)]
    external_gpu_lock: bool,
    /// Stop starting new clips after this many minutes.
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..=1440))]
    budget_minutes: Option<u64>,
    #[arg(long, value_enum, default_value = "id")]
    order: Order,
    /// Number of additional takes after a synthesis or QC failure.
    #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u8).range(0..=2))]
    retakes: u8,
    /// Attempt segments already recorded in the failure ledger.
    #[arg(long)]
    retry_failed: bool,
    /// Python with faster-whisper for verifying short dialogue cuts.
    #[arg(long)]
    asr_python: Option<PathBuf>,
    #[arg(long, default_value_t = 1800, value_parser = clap::value_parser!(u64).range(0..=86_400))]
    gpu_wait_secs: u64,
    /// Run MOSS audio embeddings and codec on CPU to reduce VRAM use.
    #[arg(long)]
    aux_cpu: bool,
    #[arg(long, default_value_t = 180, value_parser = clap::value_parser!(u64).range(1..=1200))]
    clip_timeout_secs: u64,
    /// Directory containing legacy takes.json and the MOSS run's WAVs and metrics.
    #[arg(long)]
    legacy_takes: Option<PathBuf>,
    #[command(flatten)]
    silence: SilenceArgs,
}

#[derive(Args)]
pub struct SilenceArgs {
    /// Silence threshold, in dB relative to the clip's speech level.
    #[arg(long, default_value_t = SilenceOptions::default().relative_db, allow_negative_numbers = true)]
    silence_db: i32,
    /// Silence kept at the start and end of a clip.
    #[arg(long, default_value_t = SilenceOptions::default().edge_ms)]
    silence_edge_ms: usize,
    /// Compress internal pauses longer than this.
    #[arg(long, default_value_t = SilenceOptions::default().pause_limit_ms)]
    pause_limit_ms: usize,
    /// Length a compressed pause is reduced to.
    #[arg(long, default_value_t = SilenceOptions::default().pause_keep_ms)]
    pause_keep_ms: usize,
}

impl From<SilenceArgs> for SilenceOptions {
    fn from(args: SilenceArgs) -> Self {
        Self {
            relative_db: args.silence_db,
            edge_ms: args.silence_edge_ms,
            pause_limit_ms: args.pause_limit_ms,
            pause_keep_ms: args.pause_keep_ms,
        }
    }
}

pub fn run(args: RenderArgs, json: bool) -> Result<u8> {
    let (content, diagnostics) = input::read_content(&args.content)?;
    if let Some(error) = diagnostics
        .iter()
        .find(|item| item.severity == Severity::Error)
    {
        return Err(format!("{}: {}", error.file, error.message).into());
    }
    let options = Options {
        content: args.content,
        selection: Selection {
            station: args.station,
            tracks: args.tracks,
            playlist: args.playlist,
            segments: args.segments,
            include_drafts: args.include_drafts,
            include_generic_drafts: args.include_generic_drafts,
        },
        cache: args.cache,
        voices: args.voices,
        ffmpeg: args.ffmpeg,
        moss: MossOptions {
            server: args.server,
            weights: args.weights,
            gpu_lock: match args.gpu_lock {
                Some(path) => path,
                None => default_gpu_lock()?,
            },
            gpu_wait: Duration::from_secs(args.gpu_wait_secs),
            aux_cpu: args.aux_cpu,
            external_gpu_lock: args.external_gpu_lock,
        },
        clip_timeout: Duration::from_secs(args.clip_timeout_secs),
        legacy_takes: args.legacy_takes,
        silence: args.silence.into(),
        budget: args
            .budget_minutes
            .map(|minutes| Duration::from_secs(minutes * 60)),
        priority: matches!(args.order, Order::Priority),
        retakes: args.retakes as usize,
        retry_failed: args.retry_failed,
        repair_asr: args.asr_python.map(|python| AsrOptions {
            python,
            worker: "workers/qc_asr.py".into(),
            model: "small".into(),
            min_recall: 1.0,
            max_seconds: 0,
        }),
    };
    let report = radio_render::run(&options, &content)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        for clip in &report.clips {
            if let Some(entry) = &clip.entry {
                let rtf = clip
                    .rtf
                    .map_or_else(|| "-".to_owned(), |rtf| format!("{rtf:.2}"));
                println!(
                    "{}\t{}\t{rtf}\t{:.2} LUFS\t{:.2} dBTP\t{} B\t{} ms",
                    clip.id,
                    clip.source,
                    entry.loudness_lufs,
                    entry.true_peak_dbtp,
                    entry.bytes,
                    entry.duration_ms
                );
            }
        }
        let done = report
            .clips
            .iter()
            .filter(|clip| clip.entry.is_some())
            .count();
        println!(
            "Rendered or reused {done}/{} clips in {:.2}s",
            report.clips.len(),
            report.elapsed_s
        );
        if report.stopped.is_some() {
            println!("Stopped at the render budget.");
        }
    }
    Ok(u8::from(!report.ok && report.stopped.is_none()))
}

pub fn default_gpu_lock() -> Result<PathBuf> {
    let cwd = std::env::current_dir()?;
    let parent = cwd.ancestors().find(|p| p.ends_with("radio-worktrees"));
    if let Some(parent) = parent {
        return Ok(parent.join(".gpu.lock"));
    }
    let sibling = cwd
        .ancestors()
        .find(|p| p.join(".git").exists())
        .and_then(|root| root.parent())
        .map(|parent| parent.join("radio-worktrees"));
    Ok(sibling
        .filter(|dir| dir.is_dir())
        .unwrap_or(cwd)
        .join(".gpu.lock"))
}
