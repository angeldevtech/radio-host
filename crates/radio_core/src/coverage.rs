use std::collections::{BTreeMap, BTreeSet};

use crate::identity::deduplicate;
use crate::model::{
    Coverage, IdentityOverride, Kind, LibraryManifest, Segment, SongFile, SongTrack, Station,
    StationCoverage, TrackCoverage,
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

pub fn build<'a>(
    manifests: &[LibraryManifest],
    songs: impl IntoIterator<Item = &'a SongFile>,
    stations: impl IntoIterator<Item = &'a Station>,
) -> Coverage {
    build_with_identities(manifests, songs, stations, [])
}

pub fn build_with_identities<'a>(
    manifests: &[LibraryManifest],
    songs: impl IntoIterator<Item = &'a SongFile>,
    stations: impl IntoIterator<Item = &'a Station>,
    identities: impl IntoIterator<Item = &'a IdentityOverride>,
) -> Coverage {
    let stations: BTreeMap<_, _> = stations
        .into_iter()
        .map(|station| (station.id.as_str(), station))
        .collect();
    let identities: BTreeMap<_, _> = identities
        .into_iter()
        .map(|identity| (identity.provisional_key.as_str(), identity))
        .collect();
    let raw_tracks = manifests
        .iter()
        .flat_map(|manifest| manifest.tracks.iter().cloned())
        .collect();
    let mut all_tracks = deduplicate(raw_tracks);
    if !identities.is_empty() {
        for track in &mut all_tracks {
            if let Some(identity) = identities.get(track.track_key.as_str()) {
                identity.apply(track);
            }
        }
        all_tracks = deduplicate(all_tracks);
    }
    let mut needs_identity = Vec::new();
    let mut tracks = Vec::new();
    for track in all_tracks {
        if track.needs_identity {
            needs_identity.push(crate::model::IdentityCandidate::from(track));
            continue;
        }
        tracks.push(TrackCoverage {
            track: SongTrack {
                key: track.track_key,
                artists: track.artists,
                title: track.title,
                album: track.album,
                year: track.year,
                recording_mbid: track.recording_mbid,
            },
            genres: track.genres,
            languages: track.languages,
            stations: BTreeMap::new(),
        });
    }
    needs_identity.sort_by(|a, b| {
        b.playlists
            .len()
            .cmp(&a.playlists.len())
            .then_with(|| a.provisional_key.cmp(&b.provisional_key))
    });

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

    for track in &mut tracks {
        for station in eligible_stations(&stations, &track.languages) {
            let summary = counts
                .get(&track.track.key)
                .and_then(|counts| counts.get(station))
                .cloned()
                .unwrap_or_else(|| Counts::default().summary());
            track.stations.insert(station.to_owned(), summary);
        }
    }

    Coverage {
        schema_version: 1,
        tracks,
        needs_identity,
    }
}
