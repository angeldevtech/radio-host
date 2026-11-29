use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{self, Path, PathBuf};
use std::time::Instant;

use lofty::config::ParseOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::probe::Probe;
use lofty::tag::{Accessor, ItemKey, Tag};
use radio_core::model::{LibraryManifest, LibraryTrack};
use radio_core::track_key::track_key;
use serde::Serialize;
use walkdir::WalkDir;

use crate::app::{Result, timestamp, write_json};

#[derive(Default, Serialize)]
struct Stats {
    audio_files: usize,
    tracks: usize,
    files_skipped: usize,
    unreadable_files: usize,
    walk_errors: usize,
    missing_artist: usize,
    missing_title: usize,
    album_artist_fallbacks: usize,
    duplicates: usize,
    elapsed_ms: u128,
}

pub fn run(music_dir: &Path, library_id: String, out: &Path, json: bool) -> Result<u8> {
    let start = Instant::now();
    let root = music_dir
        .canonicalize()
        .map_err(|error| format!("{}: {error}", music_dir.display()))?;
    if !root.is_dir() {
        return Err(format!("{}: expected a directory", music_dir.display()).into());
    }
    let destination = resolve_destination(&root, out)?;

    let mut stats = Stats::default();
    let mut tracks = BTreeMap::new();
    for entry in WalkDir::new(&root).sort_by_file_name() {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                stats.walk_errors += 1;
                eprintln!("warning: {error}");
                continue;
            }
        };
        let file = entry.path();
        if !entry.file_type().is_file() || !is_audio(file) {
            continue;
        }
        stats.audio_files += 1;
        let track = match read_track(file, &mut stats) {
            Ok(Some(track)) => track,
            Ok(None) => {
                stats.files_skipped += 1;
                continue;
            }
            Err(error) => {
                stats.files_skipped += 1;
                stats.unreadable_files += 1;
                eprintln!("warning: {}: {error}", file.display());
                continue;
            }
        };
        match tracks.entry(track.track_key.clone()) {
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(track);
            }
            std::collections::btree_map::Entry::Occupied(_) => stats.duplicates += 1,
        }
    }

    let manifest = LibraryManifest {
        schema_version: 1,
        library_id,
        generated_at: timestamp()?,
        tracks: tracks
            .into_values()
            .zip(1..)
            .map(|(mut track, id)| {
                track.local_track_id = id;
                track
            })
            .collect(),
    };
    // Resolve the output again in case a directory changed during the scan.
    let destination = resolve_destination(&root, &destination)?;
    write_json(&destination, &manifest)?;
    stats.tracks = manifest.tracks.len();
    stats.elapsed_ms = start.elapsed().as_millis();

    if json {
        let mut report = serde_json::to_value(&stats)?;
        report["output"] = serde_json::to_value(out)?;
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "Wrote {} unique tracks from {} audio files to {} in {} ms",
            stats.tracks,
            stats.audio_files,
            out.display(),
            stats.elapsed_ms
        );
        println!(
            "Duplicates {}, skipped {} ({} unreadable), walk errors {}, missing artist {}, missing title {}, album artist fallbacks {}",
            stats.duplicates,
            stats.files_skipped,
            stats.unreadable_files,
            stats.walk_errors,
            stats.missing_artist,
            stats.missing_title,
            stats.album_artist_fallbacks
        );
    }
    Ok(0)
}

fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .is_some_and(|ext| {
            ["opus", "mp3", "flac", "m4a", "ogg", "wav"]
                .iter()
                .any(|supported| ext.eq_ignore_ascii_case(supported))
        })
}

fn tag_values(tag: &Tag, key: ItemKey) -> Vec<String> {
    tag.get_strings(key)
        .flat_map(|value| value.split('\0'))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect()
}

fn read_track(path: &Path, stats: &mut Stats) -> Result<Option<LibraryTrack>> {
    let audio = Probe::open(path)?
        .options(ParseOptions::new().read_cover_art(false))
        .read()?;
    let tags = audio.primary_tag().into_iter().chain(audio.tags());
    let title = tags
        .clone()
        .find_map(|tag| tag_values(tag, ItemKey::TrackTitle).into_iter().next());
    let mut artists = tags
        .clone()
        .find_map(|tag| {
            let mut artists = tag_values(tag, ItemKey::TrackArtists);
            if artists.is_empty() {
                artists = tag_values(tag, ItemKey::TrackArtist);
            }
            (!artists.is_empty()).then_some(artists)
        })
        .unwrap_or_default();
    if artists.is_empty() {
        artists = tags
            .clone()
            .find_map(|tag| {
                let mut artists = tag_values(tag, ItemKey::AlbumArtists);
                if artists.is_empty() {
                    artists = tag_values(tag, ItemKey::AlbumArtist);
                }
                (!artists.is_empty()).then_some(artists)
            })
            .unwrap_or_default();
        stats.album_artist_fallbacks += usize::from(!artists.is_empty());
    }
    stats.missing_title += usize::from(title.is_none());
    stats.missing_artist += usize::from(artists.is_empty());
    let Some(title) = title.filter(|_| !artists.is_empty()) else {
        return Ok(None);
    };
    let first = |key| {
        tags.clone()
            .find_map(|tag| tag_values(tag, key).into_iter().next())
    };
    let multi = |key| {
        tags.clone()
            .map(|tag| tag_values(tag, key))
            .find(|values| !values.is_empty())
            .unwrap_or_default()
    };
    let duration_ms = u64::try_from(audio.properties().duration().as_millis())?;
    Ok(Some(LibraryTrack {
        local_track_id: 0,
        track_key: track_key(&artists, &title),
        title,
        artists,
        album: first(ItemKey::AlbumTitle),
        year: tags
            .clone()
            .find_map(|tag| tag.date().map(|date| u32::from(date.year))),
        genres: multi(ItemKey::Genre),
        languages: multi(ItemKey::Language),
        version: None,
        duration_ms,
        recording_mbid: first(ItemKey::MusicBrainzRecordingId),
    }))
}

fn within(candidate: &Path, root: &Path) -> bool {
    let mut candidate = candidate.components();
    root.components().all(|part| {
        candidate.next().is_some_and(|next| {
            if cfg!(windows) {
                next.as_os_str().to_string_lossy().to_lowercase()
                    == part.as_os_str().to_string_lossy().to_lowercase()
            } else {
                next == part
            }
        })
    })
}

/// Resolve junctions and symlinks in the existing part of the output path
/// before creating any directory or temporary file.
fn resolve_destination(root: &Path, out: &Path) -> Result<PathBuf> {
    let absolute = path::absolute(out)?;
    let file_name = absolute.file_name().ok_or("expected an output file")?;
    let mut parent = absolute.parent().ok_or("expected a parent directory")?;
    let mut suffix = Vec::new();
    let resolved_parent = loop {
        match parent.canonicalize() {
            Ok(existing) => break existing,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                // A dangling symlink can make canonicalize report NotFound.
                if fs::symlink_metadata(parent).is_ok() {
                    return Err(format!("{}: {error}", parent.display()).into());
                }
                suffix.push(
                    parent
                        .file_name()
                        .ok_or("cannot resolve the output directory")?,
                );
                parent = parent
                    .parent()
                    .ok_or("cannot resolve the output directory")?;
            }
            Err(error) => return Err(format!("{}: {error}", parent.display()).into()),
        }
    };
    let destination = suffix
        .into_iter()
        .rev()
        .fold(resolved_parent, |path, name| path.join(name))
        .join(file_name);
    if within(&destination, root)
        || destination
            .canonicalize()
            .is_ok_and(|target| within(&target, root))
    {
        return Err("scan output must be outside the music directory".into());
    }
    Ok(destination)
}

#[cfg(test)]
mod tests {
    use lofty::mp4::{Atom, AtomData, AtomIdent, Ilst};

    use super::*;

    #[test]
    fn reads_standard_mp4_atoms_and_preserves_multiple_artist_values() {
        let mut ilst = Ilst::new();
        for (fourcc, values) in [
            (b"\xA9ART", &["Beyoncé", "JAY-Z"][..]),
            (b"aART", &["Various Artists"][..]),
            (b"\xA9nam", &["Example (Live)"][..]),
            (b"\xA9alb", &["Example Album"][..]),
            (b"\xA9day", &["2026-11-29"][..]),
            (b"\xA9gen", &["Pop"][..]),
        ] {
            let data = values
                .iter()
                .map(|value| AtomData::UTF8((*value).to_owned()))
                .collect();
            ilst.insert(Atom::from_collection(AtomIdent::Fourcc(*fourcc), data).unwrap());
        }
        let tag = Tag::from(ilst);
        assert_eq!(tag_values(&tag, ItemKey::TrackArtist), ["Beyoncé", "JAY-Z"]);
        assert_eq!(tag_values(&tag, ItemKey::AlbumArtist), ["Various Artists"]);
        assert_eq!(tag_values(&tag, ItemKey::TrackTitle), ["Example (Live)"]);
        assert_eq!(tag_values(&tag, ItemKey::AlbumTitle), ["Example Album"]);
        assert_eq!(tag.date().unwrap().year, 2026);
        assert_eq!(tag_values(&tag, ItemKey::Genre), ["Pop"]);
    }
}
