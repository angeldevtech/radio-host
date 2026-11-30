use serde::{Deserialize, Deserializer};

use crate::model::{LibraryTrack, SegmentFits};

pub fn valid_energy(energy: u8) -> bool {
    (1..=5).contains(&energy)
}

pub fn normalize_moods<'a>(moods: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut moods: Vec<_> = moods
        .into_iter()
        .map(str::trim)
        .filter(|mood| !mood.is_empty())
        .map(str::to_lowercase)
        .collect();
    moods.sort_unstable();
    moods.dedup();
    moods
}

pub(crate) fn deserialize_moods<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<String>, D::Error> {
    let moods = Vec::<String>::deserialize(deserializer)?;
    Ok(normalize_moods(moods.iter().map(String::as_str)))
}

/// Checks a segment against the previous or next track selected by the caller.
pub fn fits_track(segment_fits: Option<&SegmentFits>, track_meta: &LibraryTrack) -> bool {
    let Some(fits) = segment_fits else {
        return true;
    };
    let energy_matches = match (fits.energy, track_meta.energy) {
        (Some([min, max]), energy) => {
            valid_energy(min) && valid_energy(max) && (min..=max).contains(&energy.unwrap_or(3))
        }
        (None, energy) => energy.is_some(),
    };
    let has_mood = |mood: &String| track_meta.moods.contains(&mood.trim().to_lowercase());
    energy_matches
        && fits
            .moods
            .as_ref()
            .is_none_or(|moods| moods.iter().any(has_mood))
        && fits
            .not_moods
            .as_ref()
            .is_none_or(|moods| !moods.iter().any(has_mood))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track() -> LibraryTrack {
        serde_json::from_value(serde_json::json!({
            "local_track_id": 1,
            "track_key": "meta-v1:example",
            "title": "Example",
            "artists": ["Example Artist"],
            "genres": [],
            "languages": [],
            "duration_ms": 120000,
            "moods": ["  Uplifting", "uplifting", "  ", "Energetic "]
        }))
        .unwrap()
    }

    #[test]
    fn unknown_energy_allows_neutral_and_ranges_covering_three() {
        let track = track();
        let mut fits = SegmentFits::default();
        assert!(fits_track(None, &track));
        assert!(!fits_track(Some(&fits), &track));
        fits.energy = Some([4, 5]);
        assert!(!fits_track(Some(&fits), &track));
        fits.energy = Some([2, 3]);
        assert!(fits_track(Some(&fits), &track));
        fits.moods = Some(vec!["sad".into()]);
        assert!(!fits_track(Some(&fits), &track));
    }

    #[test]
    fn checks_inclusive_energy_and_normalized_mood_constraints() {
        let mut track = track();
        assert_eq!(track.moods, ["energetic", "uplifting"]);
        track.energy = Some(4);
        let mut fits = SegmentFits {
            energy: Some([4, 5]),
            moods: Some(vec!["  UPLIFTING ".into(), "dance".into()]),
            not_moods: Some(vec!["mellow".into()]),
        };
        assert!(fits_track(Some(&fits), &track));
        fits.not_moods = Some(vec![" ENERGETIC ".into()]);
        assert!(!fits_track(Some(&fits), &track));
        fits.not_moods = None;
        track.energy = Some(2);
        assert!(!fits_track(Some(&fits), &track));
        fits.energy = None;
        assert!(fits_track(Some(&fits), &track));
        track.moods.clear();
        assert!(!fits_track(Some(&fits), &track));
    }
}
