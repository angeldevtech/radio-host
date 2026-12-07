use std::error::Error;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use radio_core::coverage;
use radio_core::validate::{Diagnostic, Severity, validate};
use serde::Serialize;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::{approve, baseline, import_script, input, package, qc, render, retouch, scan, writer};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Parser)]
#[command(about = "Prepare offline radio content", version)]
struct Args {
    #[arg(long, global = true, help = "Output a JSON report")]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Plan and review a station's generic baseline.
    Baseline {
        #[command(subcommand)]
        command: baseline::Command,
    },
    /// Check content schema and authoring rules.
    Validate {
        #[arg(default_value = "content")]
        path: PathBuf,
    },
    /// Approve reviewed drafts in bulk.
    Approve(approve::Options),
    /// Write the library union's coverage report.
    Ingest {
        #[arg(long, default_value = "library")]
        library: PathBuf,
        #[arg(long, default_value = "content")]
        content: PathBuf,
    },
    /// List tracks awaiting artist and title confirmation.
    IdentifyQueue {
        #[arg(long, default_value = "library")]
        library: PathBuf,
        #[arg(long, default_value = "content")]
        content: PathBuf,
        #[arg(long)]
        limit: Option<usize>,
    },
    /// Read audio metadata and write a library manifest.
    Scan {
        #[arg(required = true)]
        music_dirs: Vec<PathBuf>,
        #[arg(long, value_parser = parse_library_id)]
        library_id: String,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Build an offline catalog and copy its rendered clips.
    Package {
        #[command(flatten)]
        options: package::Options,
    },
    /// Synthesize station clips and update the render cache.
    Render(Box<render::RenderArgs>),
    /// Remove dead air from clips already in the render cache. Uses no GPU.
    Retouch(retouch::RetouchArgs),
    /// Check cached audio against its script and optionally quarantine failures.
    Qc(qc::Options),
    /// Import plain text or JSON scripts as validated drafts.
    ImportScript(import_script::Options),
    /// List a song's verified facts and their script references.
    Facts(writer::FactsOptions),
    /// Report dialogue counts, distributions and quota violations.
    DialogueReport(writer::ReportOptions),
    /// Generate a segment ID.
    NewId,
}

fn parse_library_id(input: &str) -> std::result::Result<String, &'static str> {
    if !input.is_empty()
        && input
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
    {
        Ok(input.to_owned())
    } else {
        Err("library id must contain only ASCII letters, numbers, hyphens or underscores")
    }
}

pub fn run() -> ExitCode {
    let args = Args::parse();
    let result = match args.command {
        Command::Baseline { command } => baseline::run(command, args.json),
        Command::Validate { path } => validate_command(&path, args.json),
        Command::Approve(options) => approve::run(options, args.json),
        Command::Ingest { library, content } => ingest(&library, &content, None, args.json),
        Command::IdentifyQueue {
            library,
            content,
            limit,
        } => ingest(
            &library,
            &content,
            Some(limit.unwrap_or(usize::MAX)),
            args.json,
        ),
        Command::Scan {
            music_dirs,
            library_id,
            out,
        } => {
            let out =
                out.unwrap_or_else(|| Path::new("library").join(format!("{library_id}.json")));
            scan::run(&music_dirs, library_id, &out, args.json)
        }
        Command::Render(options) => render::run(*options, args.json),
        Command::Qc(options) => qc::run(options, args.json),
        Command::Retouch(options) => retouch::run(options, args.json),
        Command::ImportScript(options) => import_script::run(options, args.json),
        Command::Facts(options) => writer::facts(options, args.json),
        Command::DialogueReport(options) => writer::report(options, args.json),
        Command::NewId => {
            let id = new_segment_id();
            if args.json {
                println!("{}", serde_json::json!({ "id": id }));
            } else {
                println!("{id}");
            }
            Ok(0)
        }
        Command::Package { options } => package::run(&options, args.json),
    };
    match result {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            if args.json {
                println!(
                    "{}",
                    serde_json::json!({ "ok": false, "error": error.to_string() })
                );
            } else {
                eprintln!("radio: {error}");
            }
            ExitCode::from(2)
        }
    }
}

fn validate_command(path: &Path, json: bool) -> Result<u8> {
    let (content, mut diagnostics) = input::read_content(path)?;
    diagnostics.extend(validate(&content));
    report_diagnostics(&mut diagnostics, json, None)
}

fn ingest(library: &Path, root: &Path, queue_limit: Option<usize>, json: bool) -> Result<u8> {
    let (manifests, mut diagnostics) = input::read_manifests(library)?;
    let (content, parse_diagnostics) = input::read_content(root)?;
    diagnostics.extend(parse_diagnostics);
    diagnostics.extend(validate(&content));
    let output = root.join("coverage.json");
    let mut written = None;
    if !has_errors(&diagnostics) {
        let coverage = coverage::build_with_identities(
            &manifests,
            content.songs.iter().map(|source| &source.data),
            content.stations.iter().map(|source| &source.data),
            content.identities.iter().map(|source| &source.data),
        );
        if let Some(limit) = queue_limit {
            let queue = &coverage.needs_identity[..limit.min(coverage.needs_identity.len())];
            if json {
                println!("{}", serde_json::to_string_pretty(queue)?);
            } else {
                for track in queue {
                    println!(
                        "{}\t{}\tYouTube {}\tplaylists {}\tartist hint {}",
                        track.provisional_key,
                        track.filename_title,
                        track.youtube_id.as_deref().unwrap_or("-"),
                        track.playlists.join(", "),
                        track.filename_artist_hint.as_deref().unwrap_or("-"),
                    );
                }
            }
            return Ok(0);
        }
        write_json(&output, &coverage)?;
        written = Some((&output, coverage.tracks.len()));
    }
    report_diagnostics(&mut diagnostics, json, written)
}

pub(crate) fn has_errors(diagnostics: &[Diagnostic]) -> bool {
    diagnostics
        .iter()
        .any(|item| item.severity == Severity::Error)
}

pub(crate) fn report_diagnostics(
    diagnostics: &mut [Diagnostic],
    json: bool,
    written: Option<(&PathBuf, usize)>,
) -> Result<u8> {
    diagnostics
        .sort_by(|a, b| (&a.file, &a.segment_id, a.code).cmp(&(&b.file, &b.segment_id, b.code)));
    let ok = !has_errors(diagnostics);
    if json {
        let mut report = serde_json::json!({ "ok": ok, "diagnostics": diagnostics });
        if let Some((path, tracks)) = written {
            report["coverage"] = serde_json::json!({ "path": path, "tracks": tracks });
        }
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        for item in diagnostics {
            let level = if item.severity == Severity::Error {
                "error"
            } else {
                "warning"
            };
            let segment = item
                .segment_id
                .as_ref()
                .map_or_else(String::new, |id| format!(" ({id})"));
            eprintln!(
                "{}{}: {level}[{}]: {}",
                item.file, segment, item.code, item.message
            );
        }
        if let Some((path, tracks)) = written {
            println!("Wrote coverage for {tracks} tracks to {}", path.display());
        } else if ok {
            println!("Content validation passed");
        }
    }
    Ok(u8::from(!ok))
}

pub fn new_segment_id() -> String {
    format!("seg_{}", ulid::Ulid::new())
}

pub fn timestamp() -> Result<String> {
    Ok(OffsetDateTime::now_utc().format(&Rfc3339)?)
}

pub fn write_json(path: &Path, data: &impl Serialize) -> Result<()> {
    stage_json(path, data)?
        .persist(path)
        .map_err(|error| format!("{}: {}", path.display(), error.error))?;
    Ok(())
}

pub(crate) fn stage_json(path: &Path, data: &impl Serialize) -> Result<tempfile::NamedTempFile> {
    stage_write(path, |writer| {
        serde_json::to_writer_pretty(&mut *writer, data)?;
        writeln!(writer)?;
        Ok(())
    })
}

pub(crate) fn stage_write(
    path: &Path,
    write: impl FnOnce(&mut BufWriter<&mut File>) -> Result<()>,
) -> Result<tempfile::NamedTempFile> {
    let parent = path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    let mut temp = tempfile::NamedTempFile::new_in(parent)
        .map_err(|error| format!("{}: {error}", parent.display()))?;
    let mut writer = BufWriter::new(temp.as_file_mut());
    write(&mut writer)?;
    writer.flush()?;
    drop(writer);
    File::sync_all(temp.as_file())?;
    Ok(temp)
}
