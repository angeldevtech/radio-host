use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::model::{Catalog, CatalogEntry, CatalogPersona, Persona, Segment};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Clip {
    pub hash: String,
    pub bytes: u64,
    pub duration_ms: u64,
}

/// Builds entries for approved, non-low-confidence segments with rendered clips.
/// The caller selects which segments are active and supplies the catalog revision.
pub fn build<'a>(
    revision: u64,
    generated_at: String,
    personas: impl IntoIterator<Item = &'a Persona>,
    segments: impl IntoIterator<Item = &'a Segment>,
    clips: &BTreeMap<String, Clip>,
) -> Catalog {
    let mut personas: Vec<_> = personas
        .into_iter()
        .map(|persona| CatalogPersona {
            id: persona.id.clone(),
            name: persona.name.clone(),
            role: persona.role,
        })
        .collect();
    personas.sort_unstable_by(|a, b| a.id.cmp(&b.id));

    let mut segments: Vec<_> = segments
        .into_iter()
        .filter(|segment| segment.is_approved())
        .filter_map(|segment| {
            let clip = clips.get(&segment.id)?;
            Some(CatalogEntry {
                id: segment.id.clone(),
                kind: segment.kind,
                persona: segment.persona.clone(),
                tracks: segment.targets.tracks.clone(),
                slot: segment.targets.slot.clone(),
                fits: segment.fits.clone(),
                clip: clip.hash.clone(),
                bytes: clip.bytes,
                duration_ms: clip.duration_ms,
                expires_at: segment.expires_at.clone(),
                max_plays: segment.max_plays,
                tags: segment.tags.clone(),
            })
        })
        .collect();
    segments.sort_unstable_by(|a, b| a.id.cmp(&b.id));

    Catalog {
        schema_version: 1,
        revision,
        generated_at,
        embedded: false,
        personas,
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
            ..Default::default()
        });
        let clips = ["a", "z", "draft", "low"]
            .into_iter()
            .map(|id| (id.to_owned(), clip("sha256:shared")))
            .collect();
        let catalog = build(11, "2026-11-29T10:00:00Z".into(), [], &segments, &clips);
        assert_eq!(catalog.revision, 11);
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
        let mut previous = build(11, String::new(), [], &segments[..3], &clips);
        let next = build(12, String::new(), [], &segments[2..], &clips);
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
}
