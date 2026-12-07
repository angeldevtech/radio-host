use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use radio_core::model::{Confidence, Kind, LibraryManifest, Segment};
use radio_core::validate::Content;
use serde::Deserialize;

use crate::{Result, sha256};

#[derive(Default)]
pub struct Selection {
    pub station: Option<String>,
    pub tracks: Vec<String>,
    pub playlist: Option<String>,
    pub segments: Vec<String>,
    pub include_drafts: bool,
    pub include_generic_drafts: bool,
}

impl Selection {
    pub fn select<'a>(&self, root: &Path, content: &'a Content) -> Result<Vec<&'a Segment>> {
        if let Some(station) = &self.station
            && !content.stations.iter().any(|s| s.data.id == *station)
        {
            return Err(format!("unknown station {station}").into());
        }
        let tracks = self.track_keys(content)?;
        let generic_root = root.join("generic");
        let news_root = root.join("news");
        let include_news = tracks.is_none() || self.include_drafts;
        let songs = content
            .songs
            .iter()
            .filter(|song| {
                tracks
                    .as_ref()
                    .is_none_or(|keys| keys.contains(&song.data.track.key))
            })
            .flat_map(|song| song.data.segments.iter().map(|segment| (segment, false)));
        let standalone = content
            .standalone
            .iter()
            .filter_map(|source| {
                let file = Path::new(&source.file);
                let is_generic = file.starts_with(&generic_root);
                (is_generic || include_news && file.starts_with(&news_root))
                    .then_some((source, is_generic))
            })
            .flat_map(|(source, is_generic)| {
                source.data.iter().map(move |segment| (segment, is_generic))
            });

        let requested: BTreeSet<_> = self.segments.iter().map(String::as_str).collect();
        let mut selected = BTreeMap::new();
        for (segment, generic) in songs.chain(standalone) {
            if segment.is_renderable(self.include_drafts || generic && self.include_generic_drafts)
                && self.station.as_ref().is_none_or(|s| *s == segment.station)
                && (requested.is_empty() || requested.contains(segment.id.as_str()))
                && selected.insert(segment.id.as_str(), segment).is_some()
            {
                return Err(format!("duplicate segment ID {}", segment.id).into());
            }
        }
        let missing: Vec<_> = requested
            .into_iter()
            .filter(|id| !selected.contains_key(id))
            .collect();
        if !missing.is_empty() {
            return Err(format!(
                "segments outside the render selection: {}",
                missing.join(", ")
            )
            .into());
        }
        Ok(selected.into_values().collect())
    }

    fn track_keys(&self, content: &Content) -> Result<Option<BTreeSet<String>>> {
        if self.tracks.is_empty() {
            if self.playlist.is_some() {
                return Err("--playlist requires a library manifest in --tracks".into());
            }
            return Ok(None);
        }
        let identities: BTreeMap<_, _> = content
            .identities
            .iter()
            .map(|source| (source.data.provisional_key.as_str(), &source.data))
            .collect();
        let mut keys = BTreeSet::new();
        let mut found_playlist = false;
        for track in &self.tracks {
            if track.starts_with("meta-v1:")
                || track.starts_with("file-v1:")
                || track.starts_with("yt-v1:")
            {
                keys.insert(track.clone());
                if let Some(identity) = identities.get(track.as_str())
                    && identity.confidence != Confidence::Low
                {
                    keys.insert(radio_core::track_key::track_key(
                        &identity.artists,
                        &identity.title,
                    ));
                }
                continue;
            }

            let bytes = fs::read(track).map_err(|error| format!("{track}: {error}"))?;
            let manifest: LibraryManifest =
                serde_json::from_slice(&bytes).map_err(|error| format!("{track}: {error}"))?;
            if manifest.schema_version != 1 {
                return Err(format!("{track}: unsupported library manifest version").into());
            }
            for mut entry in manifest.tracks {
                if let Some(playlist) = &self.playlist {
                    if !entry
                        .playlists
                        .iter()
                        .any(|name| name.eq_ignore_ascii_case(playlist))
                    {
                        continue;
                    }
                    found_playlist = true;
                }
                keys.insert(entry.track_key.clone());
                if let Some(youtube_id) = &entry.youtube_id {
                    keys.insert(format!("yt-v1:{youtube_id}"));
                }
                if let Some(identity) = identities.get(entry.track_key.as_str()) {
                    identity.apply(&mut entry);
                    keys.insert(entry.track_key);
                }
            }
        }
        if let Some(playlist) = &self.playlist
            && !found_playlist
        {
            return Err(
                format!("playlist {playlist:?} has no tracks in the supplied manifests").into(),
            );
        }
        Ok(Some(keys))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct VoiceConfig {
    wav: PathBuf,
    #[serde(default)]
    text: String,
    transcript_file: Option<PathBuf>,
    #[serde(default)]
    continuation: bool,
}

pub(crate) struct Voice {
    pub wav_b64: String,
    pub wav_hash: String,
    pub text: String,
    pub continuation: bool,
}

impl VoiceConfig {
    pub fn load(&self, base: &Path) -> Result<Voice> {
        let wav = base.join(&self.wav);
        let bytes = fs::read(&wav).map_err(|error| format!("{}: {error}", wav.display()))?;
        let (wav_hash, wav_b64) = {
            use base64::{Engine, engine::general_purpose::STANDARD};
            (sha256(&bytes), STANDARD.encode(bytes))
        };
        let text = match &self.transcript_file {
            Some(file) => {
                let file = base.join(file);
                fs::read_to_string(&file).map_err(|error| format!("{}: {error}", file.display()))?
            }
            None => self.text.clone(),
        };
        let text = normalize(text.trim_start_matches('\u{feff}'));
        if self.continuation && text.is_empty() {
            return Err("continuation requires a reference transcript".into());
        }
        Ok(Voice {
            wav_b64,
            wav_hash,
            text,
            continuation: self.continuation,
        })
    }
}

pub(crate) struct Turn<'a> {
    pub persona: &'a str,
    pub text: String,
    pub parts: Vec<String>,
}

pub(crate) fn station_turns<'a>(segment: &'a Segment, content: &Content) -> Result<Vec<Turn<'a>>> {
    let station = content
        .stations
        .iter()
        .find(|source| source.data.id == segment.station)
        .ok_or_else(|| format!("{}: unknown station {}", segment.id, segment.station))?;
    turns(segment, &station.data.name)
}

pub(crate) fn turns<'a>(segment: &'a Segment, station_name: &str) -> Result<Vec<Turn<'a>>> {
    let lines: Vec<_> = match (&segment.turns, &segment.persona, &segment.text) {
        (Some(turns), None, None) if !turns.is_empty() => turns
            .iter()
            .map(|t| (t.persona.as_str(), t.text.as_str()))
            .collect(),
        (None, Some(persona), Some(text)) => vec![(persona.as_str(), text.as_str())],
        _ => {
            return Err(format!(
                "{}: expected spoken text with a persona or dialogue turns",
                segment.id
            )
            .into());
        }
    };
    lines
        .into_iter()
        .map(|(persona, text)| {
            let expanded = expand(text, station_name)?;
            let clean = ["[laughs]", "[whispers]", "[excited]", "[sighs]"]
                .iter()
                .fold(expanded.clone(), |text, tag| text.replace(tag, ""));
            let parts: Vec<_> = clean.split("[pause]").map(normalize).collect();
            if parts.iter().all(String::is_empty) {
                return Err(format!("{}: turn by {persona} has no spoken text", segment.id).into());
            }
            Ok(Turn {
                persona,
                text: expanded,
                parts,
            })
        })
        .collect()
}

fn expand(text: &str, station_name: &str) -> Result<String> {
    let expanded = text.replace("{station}", station_name);
    if let Some((_, rest)) = expanded.split_once('{')
        && let Some((placeholder, _)) = rest.split_once('}')
    {
        return Err(format!("unresolved placeholder {{{placeholder}}}").into());
    }
    Ok(expanded)
}

pub(crate) fn priority(segment: &Segment) -> u8 {
    match (segment.kind, segment.targets.tracks.is_empty()) {
        (Kind::Generic | Kind::StationId, true) => 1,
        (Kind::Intro | Kind::Outro, false) => 2,
        (Kind::Trivia, false) => 3,
        (Kind::Dialogue, false) => 4,
        (Kind::Bit, true) => 5,
        (Kind::Dialogue, true) => 6,
        _ => 7,
    }
}

pub(crate) fn prioritize(segments: &mut [&Segment]) {
    let mut ranks = BTreeMap::new();
    let mut ranked: Vec<_> = segments
        .iter()
        .copied()
        .map(|segment| {
            let tier = priority(segment);
            let rank = ranks.entry((tier, segment.station.as_str())).or_insert(0);
            *rank += 1;
            (
                (
                    tier,
                    *rank,
                    segment.station != "es",
                    segment.station.as_str(),
                ),
                segment,
            )
        })
        .collect();
    ranked.sort_unstable_by_key(|(key, _)| *key);
    for (target, (_, segment)) in segments.iter_mut().zip(ranked) {
        *target = segment;
    }
}

pub(crate) fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use radio_core::model::{SongFile, Status};
    use radio_core::validate::Source;

    #[test]
    fn expands_station_for_the_spoken_text_and_cache_key() {
        let mut segments: Vec<Segment> = serde_json::from_str(include_str!(
            "../../../fixtures/valid/generic/es/station_id.json"
        ))
        .unwrap();
        let script = &mut segments[0];
        script.text = Some("Esto es {station}.".into());
        let prepared = turns(script, "Sobredosis FM").unwrap();
        assert_eq!(prepared[0].text, "Esto es Sobredosis FM.");
        assert_eq!(prepared[0].parts, ["Esto es Sobredosis FM."]);
        let voices = BTreeMap::from([(
            "es_h1",
            Voice {
                wav_b64: String::new(),
                wav_hash: "fixture".into(),
                text: String::new(),
                continuation: false,
            },
        )]);
        let different_station = turns(script, "Otra FM").unwrap();
        assert_ne!(
            crate::render_key(&prepared, &voices, false, "test").unwrap(),
            crate::render_key(&different_station, &voices, false, "test").unwrap()
        );
        script.text = Some("Esto es {station}, {unknown}.".into());
        assert!(turns(script, "Sobredosis FM").is_err());
    }

    #[test]
    fn demo_render_selects_non_low_song_and_news_drafts_with_a_track_filter() {
        let mut song: SongFile = serde_json::from_str(include_str!(
            "../../../fixtures/valid/songs/c1/c17a08a63494576891606c2a7acb83da2dd2d9b9ee5c8a075444ad80d4bb05e8.json"
        ))
        .unwrap();
        let draft_id = song.segments[0].id.clone();
        let low_id = song.segments[1].id.clone();
        song.segments[0].status = Status::Draft;
        song.segments[1].status = Status::Draft;
        song.segments[1].confidence = Confidence::Low;
        let mut news: Vec<Segment> = serde_json::from_str(include_str!(
            "../../../fixtures/valid/news/en/2026/11/20261129.json"
        ))
        .unwrap();
        news[0].status = Status::Draft;
        let news_id = news[0].id.clone();
        let track = song.track.key.clone();
        let content = Content {
            songs: vec![Source::new("content/songs/index.json".into(), song)],
            standalone: vec![Source::new("content/news/en/news.json".into(), news)],
            ..Content::default()
        };
        let root = Path::new("content");
        let mut selection = Selection {
            tracks: vec![track],
            include_generic_drafts: true,
            ..Selection::default()
        };
        assert!(
            selection
                .select(root, &content)
                .unwrap()
                .iter()
                .all(|s| s.id != draft_id && s.id != news_id)
        );
        selection.include_drafts = true;
        let selected = selection.select(root, &content).unwrap();
        assert!(selected.iter().any(|s| s.id == draft_id));
        assert!(selected.iter().any(|s| s.id == news_id));
        assert!(selected.iter().all(|s| s.id != low_id));
    }
}
