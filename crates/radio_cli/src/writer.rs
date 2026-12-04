use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use radio_core::dialogue::{Share, dialogue_report};
use radio_core::writer::{SongQueue, WriterTrack, find_track, numbered_facts, tracks};
use serde_json::json;

use crate::app::{Result, has_errors, report_diagnostics};
use crate::input;

#[derive(clap::Args)]
pub(crate) struct FactsOptions {
    /// Exact track key, title, or artist and title.
    #[arg(long)]
    track: String,
    #[arg(long)]
    station: Option<String>,
    #[arg(long, default_value = "content")]
    content: PathBuf,
    /// Override docs/review/song-queue.json.
    #[arg(long)]
    queue: Option<PathBuf>,
}

#[derive(clap::Args)]
pub(crate) struct ReportOptions {
    /// Number of the batch in the song queue.
    #[arg(long, required_unless_present = "tracks", conflicts_with = "tracks")]
    batch: Option<u8>,
    /// Track keys or queries to include together in one report.
    #[arg(long, num_args = 1.., value_name = "KEY_OR_QUERY")]
    tracks: Vec<String>,
    #[arg(long, default_value = "content")]
    content: PathBuf,
    /// Override docs/review/song-queue.json.
    #[arg(long)]
    queue: Option<PathBuf>,
}

pub(crate) fn load_queue(path: Option<&Path>, required: bool) -> Result<SongQueue> {
    let default = Path::new("docs/review/song-queue.json");
    let file = path.unwrap_or(default);
    match fs::read(file) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|error| format!("{}: {error}", file.display()).into()),
        Err(error) if error.kind() == ErrorKind::NotFound && path.is_none() && !required => {
            Ok(SongQueue::default())
        }
        Err(error) => Err(format!("{}: {error}", file.display()).into()),
    }
}

pub(crate) fn facts(options: FactsOptions, json_output: bool) -> Result<u8> {
    let (content, mut diagnostics) = input::read_content(&options.content)?;
    if has_errors(&diagnostics) {
        return report_diagnostics(&mut diagnostics, json_output, None);
    }
    let queue = load_queue(options.queue.as_deref(), false)?;
    let tracks = tracks(&content, &queue);
    let track = find_track(&tracks, &options.track)?;
    let mut stations: Vec<_> = content
        .stations
        .iter()
        .map(|source| source.data.id.as_str())
        .collect();
    if let Some(station) = options.station.as_deref() {
        if !stations.contains(&station) {
            return Err(format!("unknown station {station:?}").into());
        }
        stations.retain(|id| *id == station);
    }
    let facts: BTreeMap<_, _> = stations
        .into_iter()
        .map(|station| (station, numbered_facts(track.song, station)))
        .collect();
    if json_output {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({ "track": track, "stations": facts }))?
        );
    } else {
        println!("{}", track_label(track));
        for (station, facts) in facts {
            println!("\n{station}");
            if facts.is_empty() {
                println!("  No verified facts");
            }
            for fact in facts {
                println!(
                    "  {}. {} ({} fact {}, checked {})",
                    fact.number,
                    fact.fact.claim,
                    fact.reference.segment_id,
                    fact.reference.fact,
                    fact.reference.checked_at,
                );
            }
        }
    }
    Ok(0)
}

pub(crate) fn report(options: ReportOptions, json_output: bool) -> Result<u8> {
    let (content, mut diagnostics) = input::read_content(&options.content)?;
    if has_errors(&diagnostics) {
        return report_diagnostics(&mut diagnostics, json_output, None);
    }
    let queue = load_queue(options.queue.as_deref(), options.batch.is_some())?;
    let all_tracks = tracks(&content, &queue);
    let batch = options.batch.map(|number| format!("{number:02}"));
    let mut selected: Vec<_> = if let Some(batch) = batch.as_deref() {
        let mut matches: Vec<_> = all_tracks
            .values()
            .filter(|track| track.batch == Some(batch))
            .collect();
        if matches.is_empty() {
            return Err(format!("no tracks in queue batch {batch}").into());
        }
        matches.sort_by_key(|track| track.queue_index);
        matches
    } else {
        options
            .tracks
            .iter()
            .map(|query| find_track(&all_tracks, query))
            .collect::<std::result::Result<_, _>>()?
    };
    let mut seen = BTreeSet::new();
    selected.retain(|track| seen.insert(track.track_key));
    let stations = dialogue_report(&content, &selected);
    let ok = stations
        .values()
        .all(|station| station.violations.is_empty());
    if json_output {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "ok": ok, "batch": batch, "tracks": selected, "stations": stations,
            }))?
        );
    } else {
        for (id, station) in stations {
            println!(
                "\n{id} — {} dialogues across {} tracks",
                station.dialogues,
                selected.len()
            );
            for track in &selected {
                println!(
                    "  {:>2}  {}",
                    station.tracks[track.track_key],
                    track_label(track)
                );
            }
            print_shares("Placement", &station.placement);
            println!("  Three hosts  {}", format_share(station.three_host));
            print_shares("Pairs", &station.pairs);
            print_shares("Closers", &station.closers);
            print_shares("Payoffs", &station.payoffs);
            println!("  Without payoff tag  {}", format_share(station.untagged));
            println!("  [pause] anywhere  {}", format_share(station.pause));
            println!(
                "  [pause] in closing turn  {}",
                format_share(station.closer_pause)
            );
            if let Some([min, max]) = station.spoken_chars {
                println!("  Spoken characters  {min}–{max}");
            }
            if station.violations.is_empty() {
                println!("  No quota violations");
            }
            for violation in station.violations {
                let direction = if violation.minimum { "min" } else { "max" };
                println!(
                    "  Quota violation  {} {} ({direction} {}%)",
                    violation.metric,
                    format_share(violation.share),
                    violation.limit_percent
                );
            }
        }
    }
    Ok(u8::from(!ok))
}

fn format_share(share: Share) -> String {
    format!("{} ({:.1}%)", share.count, share.percent)
}

fn print_shares(label: &str, shares: &BTreeMap<impl Display, Share>) {
    let values = shares
        .iter()
        .map(|(key, &share)| format!("{key} {}", format_share(share)))
        .collect::<Vec<_>>()
        .join(", ");
    println!("  {label}  {values}");
}

pub(crate) fn track_label(track: &WriterTrack<'_>) -> String {
    let mut label = format!(
        "{} - {} ({})",
        track.artists.join(", "),
        track.title,
        track.track_key
    );
    if let Some(index) = track.queue_index {
        label.push_str(&format!(" [queue {index}]"));
    }
    if track.sensitive {
        label.push_str(" [sensitive]");
    }
    if let Some(notes) = track.notes {
        label.push_str(&format!(" — {notes}"));
    }
    label
}
