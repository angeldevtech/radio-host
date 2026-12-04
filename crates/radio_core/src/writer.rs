use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::dialogue::fold_accents;
use crate::model::{Confidence, Fact, FactReference, Segment, SongFile};
use crate::validate::{Content, valid_checked_at, valid_sources};

mod script;
pub use script::{ScriptTrack, TextScript, parse_text_scripts};

#[derive(Default, Deserialize)]
pub struct SongQueue {
    pub tracks: Vec<QueueTrack>,
}

#[derive(Deserialize)]
pub struct QueueTrack {
    pub track_key: String,
    pub artists: Vec<String>,
    pub title: String,
    pub batch: String,
    #[serde(default)]
    pub sensitive: bool,
    pub notes: Option<String>,
}

#[derive(Serialize)]
pub struct WriterTrack<'a> {
    pub track_key: &'a str,
    pub title: &'a str,
    pub artists: &'a [String],
    pub queue_index: Option<usize>,
    pub batch: Option<&'a str>,
    pub sensitive: bool,
    pub notes: Option<&'a str>,
    #[serde(skip)]
    pub song: Option<&'a SongFile>,
}

pub fn tracks<'a>(
    content: &'a Content,
    queue: &'a SongQueue,
) -> BTreeMap<&'a str, WriterTrack<'a>> {
    let mut tracks = BTreeMap::new();
    for (index, row) in queue.tracks.iter().enumerate() {
        tracks.insert(
            row.track_key.as_str(),
            WriterTrack {
                track_key: &row.track_key,
                title: &row.title,
                artists: &row.artists,
                queue_index: Some(index + 1),
                batch: Some(&row.batch),
                sensitive: row.sensitive,
                notes: row.notes.as_deref(),
                song: None,
            },
        );
    }
    for source in &content.songs {
        let track = &source.data.track;
        let entry = tracks.entry(&track.key).or_insert(WriterTrack {
            track_key: &track.key,
            title: &track.title,
            artists: &track.artists,
            queue_index: None,
            batch: None,
            sensitive: false,
            notes: None,
            song: None,
        });
        entry.song = Some(&source.data);
    }
    tracks
}

pub fn find_track<'a, 'data>(
    tracks: &'a BTreeMap<&'data str, WriterTrack<'data>>,
    query: &str,
) -> Result<&'a WriterTrack<'data>, String> {
    let query = query.trim();
    if let Some(track) = tracks.get(query) {
        return Ok(track);
    }
    let needle = fold_accents(query);
    if needle.is_empty() {
        return Err("track query must be nonblank".into());
    }
    let mut exact = Vec::new();
    let mut partial = Vec::new();
    for track in tracks.values() {
        let title = fold_accents(track.title);
        let artists = fold_accents(&track.artists.join(", "));
        let credit = format!("{artists} - {title}");
        if title == needle || credit == needle {
            exact.push(track);
        } else if [title, artists, credit]
            .iter()
            .any(|field| field.contains(&needle))
        {
            partial.push(track);
        }
    }
    let matches = if exact.is_empty() { partial } else { exact };
    match matches.as_slice() {
        [] => Err(format!("no track matches {query:?}")),
        [track] => Ok(track),
        _ => {
            let names = matches
                .iter()
                .map(|track| {
                    format!(
                        "{} - {} ({})",
                        track.artists.join(", "),
                        track.title,
                        track.track_key
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            Err(format!("track query {query:?} is ambiguous: {names}"))
        }
    }
}

#[derive(Serialize)]
pub struct NumberedFact<'a> {
    pub number: usize,
    pub reference: FactReference,
    pub confidence: Confidence,
    #[serde(flatten)]
    pub fact: &'a Fact,
}

pub(crate) fn is_fact_source(segment: &Segment, track: &str, station: &str) -> bool {
    segment.station == station
        && segment.targets.tracks.as_slice() == [track]
        && segment.is_renderable(true)
}

pub fn numbered_facts<'a>(song: Option<&'a SongFile>, station: &str) -> Vec<NumberedFact<'a>> {
    let mut facts = Vec::new();
    if let Some(song) = song {
        for segment in &song.segments {
            if !is_fact_source(segment, &song.track.key, station) {
                continue;
            }
            for (index, fact) in segment.facts.iter().enumerate() {
                if fact.claim.trim().is_empty()
                    || fact.category.trim().is_empty()
                    || !valid_sources(&fact.sources)
                    || !valid_checked_at(&fact.checked_at)
                {
                    continue;
                }
                facts.push(NumberedFact {
                    number: facts.len() + 1,
                    reference: FactReference {
                        segment_id: segment.id.clone(),
                        fact: index + 1,
                        checked_at: fact.checked_at.clone(),
                    },
                    confidence: segment.confidence,
                    fact,
                });
            }
        }
    }
    facts
}
