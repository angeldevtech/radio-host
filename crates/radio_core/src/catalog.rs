use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::identity::{identity_aliases, resolve_tracks, unify_retained_keys};
use crate::model::{
    Catalog, CatalogEntry, CatalogPersona, CatalogStation, CatalogTrackFit, DialoguePlacement,
    Kind, LibraryTrack, Persona, Placement, Segment, Station, Status,
};
use crate::validate::Content;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Clip {
    pub hash: String,
    pub bytes: u64,
    pub duration_ms: u64,
}

pub struct Selection<'a> {
    stations: Vec<&'a Station>,
    personas: Vec<&'a Persona>,
    aliases: BTreeMap<String, String>,
    track_fits: BTreeMap<String, CatalogTrackFit>,
    segments: Vec<&'a Segment>,
}

impl<'a> Selection<'a> {
    pub fn segments(&self) -> &[&'a Segment] {
        &self.segments
    }
}

#[derive(Default)]
pub struct Scope<'a> {
    pub stations: &'a [String],
    pub include_drafts: bool,
    pub restrict_tracks: bool,
    pub playlist: Option<&'a str>,
}

/// Resolve track identities and choose playable content before loading any clips.
pub fn select<'a>(
    content: &'a Content,
    library: &[LibraryTrack],
    scope: Scope<'_>,
) -> Selection<'a> {
    let identities = content.identities.iter().map(|source| &source.data);
    let mut library = library.to_vec();
    unify_retained_keys(&mut library);
    let aliases = identity_aliases(&library, identities.clone());
    let tracks: BTreeSet<_> = library
        .iter()
        .filter(|track| {
            scope.playlist.is_none_or(|name| {
                track
                    .playlists
                    .iter()
                    .any(|playlist| playlist.eq_ignore_ascii_case(name))
            })
        })
        .map(|track| {
            aliases
                .get(&track.track_key)
                .unwrap_or(&track.track_key)
                .clone()
        })
        .collect();
    let in_station = |id: &str| scope.stations.is_empty() || scope.stations.iter().any(|s| s == id);
    let track_fits = resolve_tracks(library, identities)
        .into_iter()
        .filter(|track| {
            !track.needs_identity && (track.energy.is_some() || !track.moods.is_empty())
        })
        .filter(|track| scope.playlist.is_none() || tracks.contains(&track.track_key))
        .map(|track| {
            (
                track.track_key,
                CatalogTrackFit {
                    energy: track.energy,
                    moods: track.moods,
                },
            )
        })
        .collect();
    let segments = content
        .songs
        .iter()
        .flat_map(|source| &source.data.segments)
        .chain(content.standalone.iter().flat_map(|source| &source.data))
        .filter(|segment| in_station(&segment.station))
        .filter(|segment| segment.is_renderable(scope.include_drafts))
        .filter(|segment| {
            !scope.restrict_tracks
                || segment
                    .targets
                    .tracks
                    .iter()
                    .all(|key| tracks.contains(key))
        })
        .collect();
    Selection {
        stations: content
            .stations
            .iter()
            .map(|source| &source.data)
            .filter(|station| in_station(&station.id))
            .collect(),
        personas: content
            .personas
            .iter()
            .map(|source| &source.data)
            .filter(|persona| in_station(&persona.station))
            .collect(),
        aliases,
        track_fits,
        segments,
    }
}

/// Generic next-up and back-announcement lines express their kind via their slot.
/// For trivia the phone decides whether the rendered duration fits before vocals.
pub fn playback_hints(kind: Kind, slot: Option<&str>) -> (Placement, bool) {
    match (kind, slot) {
        (Kind::Intro, _) | (Kind::Generic, Some("next_up")) => (Placement::Before, true),
        (Kind::Outro, _) | (Kind::Generic, Some("just_played")) => (Placement::After, true),
        (Kind::Trivia, _) => (Placement::Any, true),
        (
            Kind::StationId
            | Kind::Generic
            | Kind::Bit
            | Kind::Dialogue
            | Kind::Bridge
            | Kind::News,
            _,
        ) => (Placement::Any, false),
    }
}

/// Build entries for the selected segments that have a verified rendered clip.
pub fn build(
    revision: String,
    generated_at: String,
    selection: Selection<'_>,
    clips: &BTreeMap<String, Clip>,
) -> Catalog {
    let mut stations: Vec<_> = selection
        .stations
        .into_iter()
        .map(|station| {
            let [min, max] = station.hints.station_id_every_min;
            CatalogStation {
                id: station.id.clone(),
                name: station.name.clone(),
                slogans: station.slogans.clone(),
                lang: station.lang.clone(),
                talk_every_songs: station.hints.talk_every_songs,
                station_id_every_min: u32::midpoint(min, max),
            }
        })
        .collect();
    stations.sort_unstable_by(|a, b| a.id.cmp(&b.id));

    let mut personas: Vec<_> = selection
        .personas
        .into_iter()
        .map(|persona| CatalogPersona {
            id: persona.id.clone(),
            name: persona.name.clone(),
            alias: persona.alias.clone(),
            role: persona.role,
            station: persona.station.clone(),
        })
        .collect();
    personas.sort_unstable_by(|a, b| a.id.cmp(&b.id));

    let mut segments: Vec<_> = selection
        .segments
        .into_iter()
        .filter_map(|segment| {
            let clip = clips.get(&segment.id)?;
            let (placement, talk_over) = match segment.placement {
                Some(DialoguePlacement::Intro) => (Placement::Before, false),
                Some(DialoguePlacement::Outro) => (Placement::After, false),
                Some(DialoguePlacement::Any) => (Placement::Any, false),
                None => playback_hints(segment.kind, segment.targets.slot.as_deref()),
            };
            Some(CatalogEntry {
                id: segment.id.clone(),
                kind: segment.kind,
                station: segment.station.clone(),
                persona: segment.persona.clone(),
                tracks: segment.targets.tracks.clone(),
                slot: segment.targets.slot.clone(),
                placement,
                talk_over,
                fits: segment.fits.clone(),
                clip: clip.hash.clone(),
                bytes: clip.bytes,
                duration_ms: clip.duration_ms,
                expires_at: segment.expires_at.clone(),
                max_plays: segment.max_plays,
                tags: segment.tags.clone(),
                draft: segment.status == Status::Draft,
            })
        })
        .collect();
    segments.sort_unstable_by(|a, b| a.id.cmp(&b.id));

    Catalog {
        schema_version: 1,
        revision,
        generated_at,
        embedded: false,
        stations,
        personas,
        aliases: selection.aliases,
        track_fits: selection.track_fits,
        segments,
    }
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct CatalogDelta {
    pub to_fetch: Vec<String>,
    pub to_delete: Vec<String>,
}

pub fn diff(previous: &Catalog, next: &Catalog) -> CatalogDelta {
    fn hashes(catalog: &Catalog) -> BTreeSet<&str> {
        catalog
            .segments
            .iter()
            .map(|entry| entry.clip.as_str())
            .collect()
    }
    let old = hashes(previous);
    let new = hashes(next);
    CatalogDelta {
        to_fetch: new.difference(&old).map(|&hash| hash.to_owned()).collect(),
        to_delete: if previous.embedded {
            Vec::new()
        } else {
            old.difference(&new).map(|&hash| hash.to_owned()).collect()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Confidence, Status};

    fn segment(id: &str, status: Status, confidence: Confidence) -> Segment {
        serde_json::from_value(serde_json::json!({
            "id": id,
            "kind": "intro",
            "station": "en",
            "persona": "en_h1",
            "lang": "en-US",
            "text": "Next up.",
            "targets": { "tracks": ["meta-v1:example"] },
            "status": status,
            "confidence": confidence,
            "created_at": "2026-11-29T10:00:00Z",
            "created_by": "test"
        }))
        .unwrap()
    }

    fn clip(hash: &str) -> Clip {
        Clip {
            hash: hash.into(),
            bytes: 3200,
            duration_ms: 800,
        }
    }

    #[test]
    fn builds_only_playable_segments_with_clips_sorted_by_id() {
        let mut segments = [
            segment("z", Status::Approved, Confidence::High),
            segment("a", Status::Approved, Confidence::Medium),
            segment("draft", Status::Draft, Confidence::High),
            segment("low", Status::Approved, Confidence::Low),
            segment("unrendered", Status::Approved, Confidence::High),
        ];
        segments[1].fits = Some(crate::model::SegmentFits {
            energy: Some([4, 5]),
            genre_families: Some(vec![
                crate::track_classification::GenreFamily::ElectronicDance,
            ]),
            tempo: Some(vec![crate::track_classification::TempoBand::Fast]),
            ..Default::default()
        });
        let clips = ["a", "z", "draft", "low"]
            .into_iter()
            .map(|id| (id.to_owned(), clip("sha256:shared")))
            .collect();
        let catalog = build_test("11", &segments, &clips);
        assert_eq!(catalog.revision, "11");
        assert_eq!(
            catalog
                .segments
                .iter()
                .map(|entry| entry.id.as_str())
                .collect::<Vec<_>>(),
            ["a", "z"]
        );
        let entry = &catalog.segments[0];
        assert_eq!(entry.persona.as_deref(), Some("en_h1"));
        assert_eq!(entry.clip, "sha256:shared");
        assert_eq!(entry.bytes, 3200);
        assert_eq!(entry.duration_ms, 800);
        assert_eq!(entry.fits.as_ref().unwrap().energy, Some([4, 5]));
        assert_eq!(
            serde_json::to_value(entry).unwrap()["fits"],
            serde_json::json!({
                "energy": [4, 5], "moods": null, "not_moods": null,
                "genre_families": ["electronic_dance"], "tempo": ["fast"]
            })
        );
    }

    #[test]
    fn maps_dialogue_placement_without_enabling_talk_over() {
        let clips = BTreeMap::from([("dialogue".to_owned(), clip("sha256:shared"))]);
        for (authored, packaged) in [
            (Some(DialoguePlacement::Intro), Placement::Before),
            (Some(DialoguePlacement::Outro), Placement::After),
            (Some(DialoguePlacement::Any), Placement::Any),
            (None, Placement::Any),
        ] {
            let mut script = segment("dialogue", Status::Approved, Confidence::High);
            script.kind = Kind::Dialogue;
            script.placement = authored;
            let catalog = build_test("11", &[script], &clips);
            assert_eq!(catalog.segments[0].placement, packaged);
            assert!(!catalog.segments[0].talk_over);
        }
    }

    #[test]
    fn diffs_unique_clip_hashes_and_preserves_embedded_clips() {
        let segments =
            ["a", "b", "c", "d", "e"].map(|id| segment(id, Status::Approved, Confidence::High));
        let clips = [
            ("a", "old"),
            ("b", "shared"),
            ("c", "shared"),
            ("d", "new"),
            ("e", "new"),
        ]
        .into_iter()
        .map(|(id, hash)| (id.to_owned(), clip(hash)))
        .collect();
        let mut previous = build_test("11", &segments[..3], &clips);
        let next = build_test("12", &segments[2..], &clips);
        assert_eq!(
            diff(&previous, &next),
            CatalogDelta {
                to_fetch: vec!["new".into()],
                to_delete: vec!["old".into()],
            }
        );
        previous.embedded = true;
        assert!(diff(&previous, &next).to_delete.is_empty());
    }

    #[test]
    fn demo_adds_only_non_low_drafts_and_marks_them() {
        let segments = vec![
            segment("draft", Status::Draft, Confidence::Medium),
            segment("low", Status::Draft, Confidence::Low),
            segment("rejected", Status::Rejected, Confidence::High),
            segment("superseded", Status::Superseded, Confidence::High),
        ];
        let clips = segments
            .iter()
            .map(|segment| (segment.id.clone(), clip("sha256:shared")))
            .collect();
        let mut content = Content::default();
        content
            .standalone
            .push(crate::validate::Source::new("test".into(), segments));
        let scope = Scope {
            include_drafts: true,
            ..Scope::default()
        };
        let catalog = build(
            "demo".into(),
            String::new(),
            select(&content, &[], scope),
            &clips,
        );
        assert_eq!(catalog.segments.len(), 1);
        assert_eq!(catalog.segments[0].id, "draft");
        assert!(catalog.segments[0].draft);
    }

    #[test]
    fn generic_slots_and_trivia_get_phone_playback_hints() {
        assert_eq!(
            playback_hints(Kind::Generic, Some("next_up")),
            (Placement::Before, true)
        );
        assert_eq!(
            playback_hints(Kind::Generic, Some("just_played")),
            (Placement::After, true)
        );
        assert_eq!(
            playback_hints(Kind::Generic, Some("back_to_music")),
            (Placement::Any, false)
        );
        assert_eq!(playback_hints(Kind::Trivia, None), (Placement::Any, true));
    }

    fn build_test(revision: &str, segments: &[Segment], clips: &BTreeMap<String, Clip>) -> Catalog {
        let mut content = Content::default();
        content.standalone.push(crate::validate::Source::new(
            "test".into(),
            segments.to_vec(),
        ));
        build(
            revision.into(),
            "2026-11-29T10:00:00Z".into(),
            select(&content, &[], Scope::default()),
            clips,
        )
    }
}
