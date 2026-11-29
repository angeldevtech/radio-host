use std::collections::{BTreeMap, BTreeSet};

use crate::model::{
    Coverage, Kind, LibraryManifest, Segment, SongFile, SongTrack, Station, StationCoverage,
    TrackCoverage,
};
use crate::track_key::normalize;

#[derive(Default)]
pub(crate) struct Counts<'a> {
    pub intro: usize,
    pub outro: usize,
    pub trivia: usize,
    claims: BTreeSet<String>,
    counted_ids: BTreeSet<&'a str>,
}

impl<'a> Counts<'a> {
    pub fn add(&mut self, segment: &'a Segment) {
        if !segment.is_approved() || !self.counted_ids.insert(&segment.id) {
            return;
        }
        match segment.kind {
            Kind::Intro => self.intro += 1,
            Kind::Outro => self.outro += 1,
            Kind::Trivia => {
                self.trivia += 1;
                self.claims.extend(
                    segment
                        .facts
                        .iter()
                        .map(|fact| normalize(&fact.claim))
                        .filter(|claim| !claim.is_empty()),
                );
            }
            _ => {}
        }
    }

    pub fn summary(&self) -> StationCoverage {
        let distinct_facts = self.claims.len();
        let missing_lines = 3_usize.saturating_sub(self.intro + self.outro + self.trivia);
        let missing_trivia = 2_usize.saturating_sub(self.trivia.min(distinct_facts));
        StationCoverage {
            intro: self.intro,
            outro: self.outro,
            trivia: self.trivia,
            distinct_facts,
            missing: missing_lines.max(missing_trivia),
        }
    }
}

fn is_eligible(station: &Station, languages: &[String]) -> bool {
    station.eligibility.track_languages.iter().any(|eligible| {
        eligible == "*"
            || languages.iter().any(|language| {
                language.eq_ignore_ascii_case(eligible)
                    || language.get(..eligible.len()).is_some_and(|prefix| {
                        prefix.eq_ignore_ascii_case(eligible)
                            && language.as_bytes().get(eligible.len()) == Some(&b'-')
                    })
            })
    })
}

pub(crate) const STATION_IDS: [&str; 2] = ["en", "es"];

pub(crate) fn eligible_stations<'a>(
    stations: &'a BTreeMap<&str, &Station>,
    languages: &'a [String],
) -> impl Iterator<Item = &'static str> + 'a {
    STATION_IDS.into_iter().filter(move |id| {
        stations
            .get(id)
            .is_none_or(|station| is_eligible(station, languages))
    })
}

/// Takes manifests in caller order and uses the first track's display metadata
/// for each key. Genres and languages are combined across all devices.
pub fn build<'a>(
    manifests: &[LibraryManifest],
    songs: impl IntoIterator<Item = &'a SongFile>,
    stations: impl IntoIterator<Item = &'a Station>,
) -> Coverage {
    let stations: BTreeMap<_, _> = stations
        .into_iter()
        .map(|station| (station.id.as_str(), station))
        .collect();
    let mut tracks = BTreeMap::new();
    for track in manifests.iter().flat_map(|manifest| &manifest.tracks) {
        let entry = tracks
            .entry(&track.track_key)
            .or_insert_with(|| TrackCoverage {
                track: SongTrack {
                    key: track.track_key.clone(),
                    artists: track.artists.clone(),
                    title: track.title.clone(),
                    album: track.album.clone(),
                    year: track.year,
                    recording_mbid: track.recording_mbid.clone(),
                },
                genres: Vec::new(),
                languages: Vec::new(),
                stations: BTreeMap::new(),
            });
        entry.genres.extend(track.genres.iter().cloned());
        entry.languages.extend(track.languages.iter().cloned());
    }

    let mut counts: BTreeMap<String, BTreeMap<String, StationCoverage>> = BTreeMap::new();
    for song in songs {
        let mut song_counts: BTreeMap<&str, Counts<'_>> = BTreeMap::new();
        for segment in &song.segments {
            if segment.targets.tracks.as_slice() == [song.track.key.as_str()] {
                song_counts
                    .entry(&segment.station)
                    .or_default()
                    .add(segment);
            }
        }
        counts.insert(
            song.track.key.clone(),
            song_counts
                .into_iter()
                .map(|(station, counts)| (station.to_owned(), counts.summary()))
                .collect(),
        );
    }

    for (key, track) in &mut tracks {
        track.genres.sort_unstable();
        track.genres.dedup();
        track.languages.sort_unstable();
        track.languages.dedup();
        for station in eligible_stations(&stations, &track.languages) {
            let summary = counts
                .get(*key)
                .and_then(|counts| counts.get(station))
                .cloned()
                .unwrap_or_else(|| Counts::default().summary());
            track.stations.insert(station.to_owned(), summary);
        }
    }

    Coverage {
        schema_version: 1,
        tracks: tracks.into_values().collect(),
    }
}
