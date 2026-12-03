use std::fs;
use std::io::ErrorKind;
use std::path::{self, Path, PathBuf};
use std::time::Instant;

use lofty::config::ParseOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::ogg::tag::VorbisComments;
use lofty::probe::Probe;
use lofty::tag::{Accessor, ItemKey, Tag, TagType};
use radio_core::identity::{carry_forward_identities, deduplicate, parse_filename};
use radio_core::model::{LibraryManifest, LibraryTrack, MetadataSource};
use radio_core::track_fit::{normalize_moods, valid_energy};
use radio_core::track_key::{provisional_key, track_key};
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
    from_tags: usize,
    from_filename: usize,
    from_identity: usize,
    retained_keys: usize,
    with_youtube_id: usize,
    without_youtube_id: usize,
    elapsed_ms: u128,
}

pub fn run(music_dirs: &[PathBuf], library_id: String, out: &Path, json: bool) -> Result<u8> {
    let start = Instant::now();
    let mut roots = Vec::new();
    for music_dir in music_dirs {
        let root = music_dir
            .canonicalize()
            .map_err(|error| format!("{}: {error}", music_dir.display()))?;
        if !root.is_dir() {
            return Err(format!("{}: expected a directory", music_dir.display()).into());
        }
        if !roots.contains(&root) {
            roots.push(root);
        }
    }
    let destination = resolve_destination(&roots, out)?;
    let previous = match fs::read(&destination) {
        Ok(data) => Some(
            serde_json::from_slice::<LibraryManifest>(&data)
                .map_err(|error| format!("{}: {error}", destination.display()))?,
        ),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };

    let mut stats = Stats::default();
    let mut tracks = Vec::new();
    for entry in roots
        .iter()
        .flat_map(|root| WalkDir::new(root).sort_by_file_name())
    {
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
        tracks.push(track);
    }

    let found = tracks.len();
    if let Some(previous) = previous
        && previous.library_id == library_id
        && previous.schema_version == 1
    {
        carry_forward_identities(&mut tracks, &previous.tracks);
    }
    let tracks = deduplicate(tracks);
    stats.duplicates = found - tracks.len();
    stats.from_tags = tracks
        .iter()
        .filter(|track| track.metadata_source == MetadataSource::Tags)
        .count();
    stats.from_identity = tracks
        .iter()
        .filter(|track| track.metadata_source == MetadataSource::Identity)
        .count();
    stats.from_filename = tracks.len() - stats.from_tags - stats.from_identity;
    stats.retained_keys = tracks
        .iter()
        .filter(|track| track.key_metadata.is_some())
        .count();
    stats.with_youtube_id = tracks
        .iter()
        .filter(|track| track.youtube_id.is_some())
        .count();
    stats.without_youtube_id = tracks.len() - stats.with_youtube_id;
    let manifest = LibraryManifest {
        schema_version: 1,
        library_id,
        generated_at: timestamp()?,
        tracks: tracks
            .into_iter()
            .zip(1..)
            .map(|(mut track, id)| {
                track.local_track_id = id;
                track
            })
            .collect(),
    };
    // Resolve the output again in case a directory changed during the scan.
    let destination = resolve_destination(&roots, &destination)?;
    write_json(&destination, &manifest)?;
    stats.tracks = manifest.tracks.len();
    stats.elapsed_ms = start.elapsed().as_millis();

    if json {
        let mut report = serde_json::to_value(&stats)?;
        report["output"] = serde_json::to_value(out)?;
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "From tags {} ({} retained keys), from filename {}, from identity {}, with YouTube ID {}, without ID {}",
            stats.from_tags,
            stats.retained_keys,
            stats.from_filename,
            stats.from_identity,
            stats.with_youtube_id,
            stats.without_youtube_id
        );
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
    let split_artists = matches!(
        key,
        ItemKey::TrackArtist | ItemKey::TrackArtists | ItemKey::AlbumArtist | ItemKey::AlbumArtists
    );
    tag.get_strings(key)
        .flat_map(|value| value.split(|c| c == '\0' || (split_artists && c == ';')))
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
    let Some(stem) = path.file_stem().map(|stem| stem.to_string_lossy()) else {
        return Ok(None);
    };
    let filename = parse_filename(&stem);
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
    let comments = audio
        .tag(TagType::VorbisComments)
        .cloned()
        .map(VorbisComments::from);
    let comment = |key| {
        comments
            .as_ref()
            .and_then(|tag| tag.get(key))
            .map(str::trim)
            .filter(|value| !value.is_empty())
    };
    let duration_ms = u64::try_from(audio.properties().duration().as_millis())?;
    let needs_identity = title.is_none() || artists.is_empty();
    let title = title.unwrap_or_else(|| filename.title.clone());
    let (track_key, metadata_source) = if needs_identity {
        (
            provisional_key(filename.youtube_id.as_deref(), &filename.title, duration_ms),
            MetadataSource::Filename,
        )
    } else {
        (track_key(&artists, &title), MetadataSource::Tags)
    };
    Ok(Some(LibraryTrack {
        local_track_id: 0,
        track_key,
        key_metadata: None,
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
        energy: comment("ENERGY")
            .and_then(|value| value.parse().ok())
            .filter(|&value| valid_energy(value)),
        moods: normalize_moods(comments.iter().flat_map(|tag| tag.get_all("MOOD"))),
        bpm: comment("BPM")
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value > 0.0),
        vocal_type: comment("VOCAL_TYPE").map(str::to_owned),
        explicit: match comment("EXPLICIT") {
            Some("1") => Some(true),
            Some("0") => Some(false),
            _ => None,
        },
        metadata_source,
        youtube_id: filename.youtube_id,
        filename_title: Some(filename.title),
        filename_artist_hint: filename.artist_hint,
        playlists: path
            .parent()
            .and_then(Path::file_name)
            .map(|name| name.to_string_lossy().into_owned())
            .into_iter()
            .collect(),
        needs_identity,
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
fn resolve_destination(roots: &[PathBuf], out: &Path) -> Result<PathBuf> {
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
    let target = destination.canonicalize().ok();
    if roots.iter().any(|root| {
        within(&destination, root) || target.as_ref().is_some_and(|target| within(target, root))
    }) {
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
