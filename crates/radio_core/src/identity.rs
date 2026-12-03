use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use crate::model::{
    Confidence, IdentityCandidate, IdentityOverride, LibraryTrack, MetadataSource, TrackKeyMetadata,
};
use crate::track_fit::normalize_moods;
use crate::track_key::{
    is_provisional_key, is_track_key, is_youtube_id, normalize, provisional_key, track_key,
};

pub struct FilenameMetadata {
    pub title: String,
    pub youtube_id: Option<String>,
    pub artist_hint: Option<String>,
}

pub fn parse_filename(stem: &str) -> FilenameMetadata {
    let mut title = stem.trim();
    let mut youtube_id = None;
    if let Some((prefix, id)) = title
        .strip_suffix(']')
        .and_then(|text| text.rsplit_once('['))
        && is_youtube_id(id)
    {
        title = prefix.trim_end();
        youtube_id = Some(id.to_owned());
    }

    let mut cleaned = String::new();
    while let Some((prefix, bracket)) = title.split_once('[')
        && let Some((label, rest)) = bracket.split_once(']')
    {
        cleaned.push_str(prefix);
        if matches!(
            normalize(label).as_str(),
            "official"
                | "official audio"
                | "official video"
                | "official music video"
                | "official lyric video"
                | "official lyrics video"
                | "lyric video"
                | "lyrics"
                | "audio"
                | "music video"
                | "visualizer"
                | "official visualizer"
                | "hd"
                | "4k"
                | "hq"
        ) {
            cleaned.push(' ');
        } else {
            cleaned.push('[');
            cleaned.push_str(label);
            cleaned.push(']');
        }
        title = rest;
    }
    cleaned.push_str(title);
    let title = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let artist_hint = title.split_once(" - ").map(|(hint, _)| hint.to_owned());
    FilenameMetadata {
        title,
        youtube_id,
        artist_hint,
    }
}

pub fn override_filename(key: &str) -> String {
    format!("{}.json", key.replace(':', "_"))
}

impl IdentityOverride {
    pub fn apply(&self, track: &mut LibraryTrack) {
        if !track.needs_identity
            || track.track_key != self.provisional_key
            || self.confidence == Confidence::Low
        {
            return;
        }
        track.track_key = track_key(&self.artists, &self.title);
        track.artists.clone_from(&self.artists);
        track.title.clone_from(&self.title);
        if let Some(album) = &self.album {
            track.album = Some(album.clone());
        }
        track.year = self.year.or(track.year);
        if let Some(genres) = &self.genres {
            track.genres.clone_from(genres);
        }
        if let Some(languages) = &self.languages {
            track.languages.clone_from(languages);
        }
        self.fill_fit(track);
        track.metadata_source = MetadataSource::Identity;
        track.needs_identity = false;
    }

    fn fill_fit(&self, track: &mut LibraryTrack) {
        track.energy = track.energy.or(self.energy);
        if track.moods.is_empty()
            && let Some(moods) = &self.moods
        {
            track.moods = normalize_moods(moods.iter().map(String::as_str));
        }
    }
}

/// Apply identity overrides to provisional tracks, and fill missing fit
/// metadata on established tracks using unambiguous manifest aliases.
pub(crate) fn resolve_tracks<'a>(
    tracks: Vec<LibraryTrack>,
    identities: impl IntoIterator<Item = &'a IdentityOverride>,
) -> Vec<LibraryTrack> {
    let identities: BTreeMap<_, _> = identities
        .into_iter()
        .filter(|identity| identity.confidence != Confidence::Low)
        .map(|identity| (identity.provisional_key.as_str(), identity))
        .collect();
    if identities.is_empty() {
        return deduplicate(tracks);
    }

    let aliases = identity_aliases(&tracks, identities.values().copied());
    let mut tracks = deduplicate(tracks);
    for track in &mut tracks {
        if let Some(identity) = identities.get(track.track_key.as_str()) {
            identity.apply(track);
        }
    }
    let mut tracks = deduplicate(tracks);
    let mut fit_overrides = BTreeMap::<_, Vec<_>>::new();
    // Reverse key order gives YouTube aliases first choice of each field.
    for (alias, identity) in identities.into_iter().rev() {
        if let Some(key) = aliases.get(alias) {
            fit_overrides
                .entry(key.as_str())
                .or_default()
                .push(identity);
        }
    }
    for track in &mut tracks {
        if let Some(overrides) = fit_overrides.get(track.track_key.as_str()) {
            for identity in overrides {
                identity.fill_fit(track);
            }
        }
    }
    tracks
}

pub(crate) fn identity_aliases<'a>(
    library: &[LibraryTrack],
    identities: impl IntoIterator<Item = &'a IdentityOverride>,
) -> BTreeMap<String, String> {
    let mut aliases: BTreeMap<_, _> = identities
        .into_iter()
        .filter(|identity| {
            identity.confidence != Confidence::Low && is_provisional_key(&identity.provisional_key)
        })
        .map(|identity| {
            (
                identity.provisional_key.clone(),
                track_key(&identity.artists, &identity.title),
            )
        })
        .collect();
    let mut evidence = BTreeMap::<_, BTreeSet<_>>::new();
    for track in library
        .iter()
        .filter(|track| !track.needs_identity && is_track_key(&track.track_key))
    {
        if let Some(id) = track.youtube_id.as_deref().filter(|id| is_youtube_id(id)) {
            evidence
                .entry(provisional_key(Some(id), "", track.duration_ms))
                .or_default()
                .insert(track.track_key.as_str());
        }
        if let Some(title) = track
            .filename_title
            .as_deref()
            .filter(|title| !title.trim().is_empty())
        {
            evidence
                .entry(provisional_key(None, title, track.duration_ms))
                .or_default()
                .insert(track.track_key.as_str());
        }
    }
    for (key, targets) in evidence {
        if targets.len() == 1 {
            aliases.insert(key, (*targets.first().unwrap()).to_owned());
        } else {
            aliases.remove(&key);
        }
    }
    aliases
}

/// Retain established keys from the same library's previous scan. Apply this
/// before deduplication so a tag change cannot hide a known video ID.
pub fn carry_forward_identities(tracks: &mut [LibraryTrack], previous: &[LibraryTrack]) {
    let mut by_video = BTreeMap::new();
    for track in previous {
        let Some(id) = track.youtube_id.as_deref().filter(|id| is_youtube_id(id)) else {
            continue;
        };
        // A scanner manifest has one row per video. An imported manifest can
        // have conflicting rows, so only carry keys from a unique prior row.
        by_video
            .entry(id)
            .and_modify(|prior| *prior = None)
            .or_insert((!track.needs_identity && is_track_key(&track.track_key)).then_some(track));
    }
    for track in tracks {
        let Some(Some(prior)) = track.youtube_id.as_deref().and_then(|id| by_video.get(id)) else {
            continue;
        };
        if prior.metadata_source == MetadataSource::Identity {
            track.track_key.clone_from(&prior.track_key);
            track.artists.clone_from(&prior.artists);
            track.title.clone_from(&prior.title);
            track.key_metadata = None;
            track.metadata_source = MetadataSource::Identity;
            track.needs_identity = false;
        } else if track.metadata_source == MetadataSource::Tags
            && !track.needs_identity
            && track.track_key != prior.track_key
        {
            track.track_key.clone_from(&prior.track_key);
            track.key_metadata =
                Some(
                    prior
                        .key_metadata
                        .clone()
                        .unwrap_or_else(|| TrackKeyMetadata {
                            artists: prior.artists.clone(),
                            title: prior.title.clone(),
                        }),
                );
        }
    }
}

/// Use a retained key for another device's row with the same video and tag
/// hash. Leave conflicting evidence for the normal alias checks to handle.
pub(crate) fn unify_retained_keys(tracks: &mut [LibraryTrack]) {
    let mut retained = BTreeMap::<_, BTreeMap<_, Option<_>>>::new();
    for track in tracks.iter() {
        if let (Some(id), Some(metadata)) = (&track.youtube_id, &track.key_metadata) {
            retained
                .entry(id.clone())
                .or_default()
                .entry(track_key(&track.artists, &track.title))
                .and_modify(|prior| {
                    if let Some((key, _)) = prior
                        && *key != track.track_key
                    {
                        *prior = None;
                    }
                })
                .or_insert_with(|| Some((track.track_key.clone(), metadata.clone())));
        }
    }
    if retained.is_empty() {
        return;
    }
    for track in tracks {
        if track.metadata_source == MetadataSource::Tags
            && track.key_metadata.is_none()
            && let Some(id) = &track.youtube_id
            && let Some(Some((key, metadata))) = retained
                .get(id)
                .and_then(|by_hash| by_hash.get(&track.track_key))
        {
            track.track_key.clone_from(key);
            track.key_metadata = Some(metadata.clone());
        }
    }
}

/// Group all matches before choosing a representative. A duplicate can link
/// two groups through its key and video ID even when neither wins on metadata.
pub fn deduplicate(tracks: Vec<LibraryTrack>) -> Vec<LibraryTrack> {
    fn root(parents: &mut [usize], mut index: usize) -> usize {
        while parents[index] != index {
            parents[index] = parents[parents[index]];
            index = parents[index];
        }
        index
    }

    let mut parents: Vec<_> = (0..tracks.len()).collect();
    let mut keys = BTreeMap::new();
    let mut ids = BTreeMap::new();
    for (index, track) in tracks.iter().enumerate() {
        let previous_key = keys.insert(track.track_key.as_str(), index);
        let previous_id = track
            .youtube_id
            .as_deref()
            .and_then(|id| ids.insert(id, index));
        for previous in [previous_key, previous_id].into_iter().flatten() {
            let a = root(&mut parents, previous);
            let b = root(&mut parents, index);
            parents[a] = b;
        }
    }

    let mut groups = BTreeMap::new();
    for (index, mut track) in tracks.into_iter().enumerate() {
        match groups.entry(root(&mut parents, index)) {
            Entry::Vacant(entry) => {
                entry.insert(track);
            }
            Entry::Occupied(mut entry) => {
                let best = entry.get_mut();
                if (track.metadata_source, track.key_metadata.is_some())
                    > (best.metadata_source, best.key_metadata.is_some())
                {
                    std::mem::swap(best, &mut track);
                }
                best.youtube_id = best.youtube_id.take().or(track.youtube_id);
                best.filename_title = best.filename_title.take().or(track.filename_title);
                best.filename_artist_hint = best
                    .filename_artist_hint
                    .take()
                    .or(track.filename_artist_hint);
                best.energy = best.energy.or(track.energy);
                if best.moods.is_empty() {
                    best.moods = track.moods;
                }
                best.playlists.extend(track.playlists);
                best.genres.extend(track.genres);
                best.languages.extend(track.languages);
            }
        }
    }
    let mut tracks: Vec<_> = groups.into_values().collect();
    for track in &mut tracks {
        for values in [
            &mut track.playlists,
            &mut track.genres,
            &mut track.languages,
        ] {
            values.sort_unstable();
            values.dedup();
        }
    }
    tracks.sort_unstable_by(|a, b| a.track_key.cmp(&b.track_key));
    tracks
}

impl From<LibraryTrack> for IdentityCandidate {
    fn from(track: LibraryTrack) -> Self {
        Self {
            provisional_key: track.track_key,
            filename_title: track.filename_title.unwrap_or(track.title),
            youtube_id: track.youtube_id,
            playlists: track.playlists,
            filename_artist_hint: track.filename_artist_hint,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::catalog::{self, Clip, Scope};
    use crate::coverage;
    use crate::model::{LibraryManifest, SongFile};
    use crate::validate::{Content, Source, validate, validate_manifest};

    fn manifest() -> LibraryManifest {
        let mut manifest: LibraryManifest =
            serde_json::from_str(include_str!("../../../library/example.json")).unwrap();
        manifest.tracks[0].youtube_id = Some("dQw4w9WgXcQ".into());
        manifest
    }

    fn retag(track: &LibraryTrack, artist: &str, title: &str) -> LibraryTrack {
        let mut track = track.clone();
        track.artists = vec![artist.into()];
        track.title = title.into();
        track.track_key = track_key(&track.artists, &track.title);
        track.key_metadata = None;
        track
    }

    #[test]
    fn retains_the_original_key_across_repeated_tag_changes_and_reversion() {
        let mut previous = manifest();
        let original = previous.tracks[0].clone();
        for (artist, title) in [
            ("First Credit", "Corrected Title"),
            ("Second Credit", "Corrected Title"),
            ("Example Artist", "Example Song"),
        ] {
            let fresh = retag(&original, artist, title);
            let mut next = [fresh.clone()];
            carry_forward_identities(&mut next, &previous.tracks);
            let [track] = next;
            assert_eq!(track.track_key, original.track_key);
            assert_eq!(track.artists, [artist]);
            assert_eq!(track.title, title);
            assert_eq!(track.metadata_source, MetadataSource::Tags);
            if fresh.track_key == original.track_key {
                assert!(track.key_metadata.is_none());
            } else {
                let metadata = track.key_metadata.as_ref().unwrap();
                assert_eq!(metadata.artists, original.artists);
                assert_eq!(metadata.title, original.title);
            }
            previous.tracks = vec![track];
            assert!(validate_manifest(&previous, "manifest.json").is_empty());
        }
    }

    #[test]
    fn carries_keys_before_deduplication_and_skips_ambiguous_video_matches() {
        let first = manifest().tracks.remove(0);
        let mut second = retag(&first, "Another Artist", "Another Title");
        second.youtube_id = Some("1Wrs5QeFWbE".into());
        let corrected = [
            retag(&first, "Corrected Artist", "Corrected Title"),
            retag(&second, "Corrected Artist", "Corrected Title"),
        ];
        let mut next = corrected.clone();
        carry_forward_identities(&mut next, &[first.clone(), second.clone()]);
        assert_eq!(deduplicate(next.to_vec()).len(), 2);
        assert_eq!(next[0].track_key, first.track_key);
        assert_eq!(next[1].track_key, second.track_key);

        second.youtube_id.clone_from(&first.youtube_id);
        let mut next = corrected.clone();
        carry_forward_identities(&mut next, &[first, second]);
        for (actual, expected) in next.iter().zip(corrected) {
            assert_eq!(actual.track_key, expected.track_key);
            assert!(actual.key_metadata.is_none());
        }
    }

    #[test]
    fn ingest_and_scoped_catalog_use_the_retained_key_across_devices() {
        let previous = manifest();
        let original = &previous.tracks[0];
        let mut fresh = retag(original, "Corrected Artist", "Corrected Title");
        fresh.playlists.push("Phone Playlist".into());
        let mut scanned = [fresh.clone()];
        scanned[0].playlists.clear();
        carry_forward_identities(&mut scanned, &previous.tracks);
        let windows = LibraryManifest {
            tracks: scanned.to_vec(),
            ..previous.clone()
        };
        let phone = LibraryManifest {
            library_id: "phone".into(),
            tracks: vec![fresh.clone()],
            ..previous.clone()
        };
        let song: SongFile = serde_json::from_str(include_str!(
            "../../../fixtures/valid/songs/c1/c17a08a63494576891606c2a7acb83da2dd2d9b9ee5c8a075444ad80d4bb05e8.json"
        ))
        .unwrap();
        let report = coverage::build(&[phone, windows], [&song], []);
        assert_eq!(report.tracks.len(), 1);
        let covered = &report.tracks[0];
        assert_eq!(covered.track.key, original.track_key);
        assert_eq!(covered.track.title, "Corrected Title");
        assert_eq!(covered.stations["en"].intro, 1);

        let mut content = Content::default();
        content.songs.push(Source::new("song.json".into(), song));
        let selection = catalog::select(
            &content,
            &[fresh, scanned[0].clone()],
            Scope {
                restrict_tracks: true,
                playlist: Some("Phone Playlist"),
                ..Scope::default()
            },
        );
        let intro = selection
            .segments()
            .iter()
            .find(|s| s.kind == crate::model::Kind::Intro)
            .unwrap();
        let clips = BTreeMap::from([(
            intro.id.clone(),
            Clip {
                hash: format!("sha256:{}", "a".repeat(64)),
                bytes: 1,
                duration_ms: 1000,
            },
        )]);
        let id = intro.id.clone();
        let catalog = catalog::build(
            "test".into(),
            previous.generated_at.clone(),
            selection,
            &clips,
        );
        assert_eq!(catalog.aliases["yt-v1:dQw4w9WgXcQ"], original.track_key);
        assert_eq!(catalog.segments[0].tracks, [original.track_key.clone()]);
        assert_eq!(catalog.segments[0].id, id);

        content.songs[0].data.track = covered.track.clone();
        assert!(
            validate(&content)
                .iter()
                .all(|diagnostic| diagnostic.code != "song_key")
        );
        content.songs[0].data.track.key_metadata = None;
        assert!(
            validate(&content)
                .iter()
                .any(|diagnostic| diagnostic.code == "song_key")
        );
    }

    #[test]
    fn parses_library_filename_examples() {
        type Example = (String, String, Option<String>, Option<String>);
        let examples: Vec<Example> =
            serde_json::from_str(include_str!("../../../fixtures/filename-parsing.json")).unwrap();
        for (name, title, id, hint) in examples {
            let stem = Path::new(&name).file_stem().unwrap().to_str().unwrap();
            let parsed = parse_filename(stem);
            assert_eq!(
                (parsed.title, parsed.youtube_id, parsed.artist_hint),
                (title, id, hint),
                "{name}"
            );
        }
    }
}
