use std::num::NonZeroUsize;
use std::path::PathBuf;

use radio_core::baseline::{self, Progress};
use radio_core::validate::validate;
use time::OffsetDateTime;

use crate::app::{Result, has_errors, report_diagnostics};
use crate::input::read_content;

#[derive(clap::Args)]
pub(crate) struct Options {
    #[arg(long)]
    station: String,
    #[arg(long, default_value = "content")]
    content: PathBuf,
}

#[derive(clap::Subcommand)]
pub(crate) enum Command {
    /// Show writing and approval gaps.
    Status(Options),
    /// Assign the next batch of scripts.
    Next {
        #[command(flatten)]
        options: Options,
        #[arg(long, default_value = "60")]
        size: NonZeroUsize,
    },
    /// Check scripts for repeated wording and catchphrases.
    Lint {
        #[command(flatten)]
        options: Options,
        /// Exit 1 when any redundancy finding is reported.
        #[arg(long)]
        strict: bool,
    },
}

fn print_row(name: &str, row: &Progress) {
    println!(
        "{name}\t{}\t{}\t{}\t{}\t{}",
        row.target, row.draft, row.approved, row.missing, row.approval_gap
    );
}

pub(crate) fn run(command: Command, json: bool) -> Result<u8> {
    let options = match &command {
        Command::Status(options)
        | Command::Next { options, .. }
        | Command::Lint { options, .. } => options,
    };
    let (content, mut diagnostics) = read_content(&options.content)?;
    if !matches!(command, Command::Lint { .. }) {
        diagnostics.extend(validate(&content));
    }
    if has_errors(&diagnostics) {
        return report_diagnostics(&mut diagnostics, json, None);
    }
    let station = &options.station;
    let configuration = || {
        baseline::configuration(&content, station)
            .ok_or_else(|| format!("no baseline config for station {station}"))
    };
    let now = OffsetDateTime::now_utc();
    match command {
        Command::Status(_) => {
            let (config, bank) = configuration()?;
            let report = baseline::status(&config.data, bank, &content, now);
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!("Baseline {station}");
                println!("Group\tTarget\tDraft\tApproved\tTo write\tApproval gap");
                for (kind, row) in &report.kinds {
                    let kind = serde_json::to_value(kind)?;
                    print_row(kind.as_str().unwrap_or_default(), row);
                }
                for (pool, row) in &report.pools {
                    print_row(&format!("pool/{pool}"), row);
                }
                for (pool, formats) in &report.formats {
                    for (format, row) in formats {
                        print_row(&format!("format/{pool}/{format}"), row);
                    }
                }
                for (topic, row) in &report.topics {
                    print_row(&format!("topic/{topic}"), row);
                }
                for fit in &report.fits {
                    print_row(&format!("fits/{}", fit.bucket), &fit.progress);
                }
                println!(
                    "Unclassified editorial drafts or approvals: {}",
                    report.unclassified_editorial
                );
                println!(
                    "Scripts in unbudgeted fits buckets: {}",
                    report.unbudgeted_fits
                );
                for (pool, count) in &report.unbudgeted_pools {
                    println!("Unbudgeted pool {pool}: {count}");
                }
            }
            Ok(0)
        }
        Command::Next { size, .. } => {
            let (config, bank) = configuration()?;
            let chunk = baseline::next(&config.data, bank, &content, now, size.get());
            if json {
                println!("{}", serde_json::to_string_pretty(&chunk)?);
            } else {
                println!(
                    "Baseline {station} chunk {} ({} assignments)",
                    chunk.chunk,
                    chunk.items.len()
                );
                for item in &chunk.items {
                    let fit = serde_json::to_string(&item.fits)?;
                    println!(
                        "{} | {} | fits {fit} | {}",
                        item.pool,
                        item.hosts.join(", "),
                        item.flavor
                    );
                    if let Some(topic) = &item.topic {
                        println!(
                            "  {} | {} | {}",
                            item.tags.join(", "),
                            topic.premise,
                            topic.angle
                        );
                    }
                }
                for (topic, shortage) in &chunk.blocked_topics {
                    eprintln!("Topic {topic} needs {shortage} more unused seeds");
                }
                if chunk.blocked_editorial {
                    eprintln!("Editorial assignments need more unused seeds");
                }
            }
            Ok(u8::from(
                chunk.blocked_editorial || !chunk.blocked_topics.is_empty(),
            ))
        }
        Command::Lint { strict, .. } => {
            if !content
                .stations
                .iter()
                .any(|source| source.data.id == *station)
            {
                return Err(format!("unknown station {station}").into());
            }
            let mut findings = baseline::lint(&content, station, now, strict);
            findings.sort_by(|a, b| {
                (&a.file, &a.segment_id, a.code, &a.message).cmp(&(
                    &b.file,
                    &b.segment_id,
                    b.code,
                    &b.message,
                ))
            });
            let ok = !strict || findings.is_empty();
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "station": station, "ok": ok, "findings": findings,
                    }))?
                );
            } else {
                for item in &findings {
                    let level = if strict { "error" } else { "warning" };
                    println!(
                        "{} ({}): {level}[{}]: {}",
                        item.file,
                        item.segment_id.as_deref().unwrap_or_default(),
                        item.code,
                        item.message
                    );
                }
                println!(
                    "Baseline {station}: {} redundancy finding(s)",
                    findings.len()
                );
            }
            Ok(u8::from(!ok))
        }
    }
}
