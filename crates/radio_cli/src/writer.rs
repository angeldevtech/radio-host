use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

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
