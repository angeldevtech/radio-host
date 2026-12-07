use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::track_classification::{GenreFamily, TempoBand, genre_family, tempo_band};

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Intro,
    Outro,
    Trivia,
    Bridge,
    News,
    StationId,
    Generic,
    Bit,
    Dialogue,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    High,
    Medium,
    Low,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Draft,
    Approved,
    Superseded,
    Rejected,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Host,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Segment {
    pub id: String,
    pub kind: Kind,
    pub station: String,
    pub persona: Option<String>,
    #[serde(default = "default_language")]
    pub lang: String,
    pub text: Option<String>,
    pub turns: Option<Vec<Turn>>,
    pub targets: Targets,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placement: Option<DialoguePlacement>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uses_facts: Vec<FactReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fits: Option<SegmentFits>,
    #[serde(default)]
    pub facts: Vec<Fact>,
    pub confidence: Confidence,
    pub status: Status,
    pub expires_at: Option<String>,
    pub max_plays: Option<u32>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub created_at: String,
    pub created_by: String,
    pub supersedes: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DialoguePlacement {
    Intro,
    Outro,
    Any,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FactReference {
    pub segment_id: String,
    /// One-based position in the source segment's facts.
    pub fact: usize,
    pub checked_at: String,
}

fn default_language() -> String {
    "es-419".to_owned()
}

impl Segment {
    pub fn is_approved(&self) -> bool {
        self.status == Status::Approved && self.confidence != Confidence::Low
    }

    pub fn is_renderable(&self, include_drafts: bool) -> bool {
        self.is_approved()
            || (include_drafts
                && self.status == Status::Draft
                && self.confidence != Confidence::Low)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Turn {
    pub persona: String,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Targets {
    pub tracks: Vec<String>,
    pub slot: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SegmentFits {
    pub energy: Option<[u8; 2]>,
    pub moods: Option<Vec<String>>,
    pub not_moods: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub genre_families: Option<Vec<GenreFamily>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tempo: Option<Vec<TempoBand>>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Fact {
    pub claim: String,
    pub category: String,
    pub volatile: bool,
    pub sources: Vec<String>,
    pub checked_at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SongFile {
    pub track: SongTrack,
    pub segments: Vec<Segment>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SongTrack {
    pub key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_metadata: Option<TrackKeyMetadata>,
    pub artists: Vec<String>,
    pub title: String,
    pub album: Option<String>,
    pub year: Option<u32>,
    pub recording_mbid: Option<String>,
}

/// The original hash input for a track whose tags changed.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TrackKeyMetadata {
    pub artists: Vec<String>,
    pub title: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Persona {
    pub id: String,
    pub name: String,
    pub station: String,
    pub role: Role,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style_reference: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lexicon: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature_takes: Option<SignatureTakes>,
    pub personality: String,
    pub catchphrases: Vec<Catchphrase>,
    pub avoid: Vec<String>,
    pub pronunciation: BTreeMap<String, String>,
    pub voice: Voice,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum SignatureTakes {
    Enabled(bool),
    Guidance(String),
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Catchphrase {
    pub text: String,
    pub max_per_hour: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Voice {
    pub engine: String,
    pub model: String,
    pub mode: Option<String>,
    pub reference: Option<String>,
    pub reference_transcript: Option<String>,
    pub design_prompt: Option<String>,
    pub voice_id: Option<String>,
    pub speed: Option<f64>,
    pub seed: Option<u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub settings: BTreeMap<String, serde_json::Value>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Station {
    pub id: String,
    pub name: String,
    pub lang: String,
    pub slogans: Vec<String>,
    pub eligibility: Eligibility,
    pub hints: Hints,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Eligibility {
    pub track_languages: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Hints {
    pub talk_every_songs: [u32; 2],
    pub station_id_every_min: [u32; 2],
    pub news_max_per_hour: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NewsInterests {
    pub schema_version: u32,
    pub timezone: String,
    pub time_label: BTreeMap<String, String>,
    pub budget: NewsBudget,
    pub relevance_rule: String,
    pub default_station: String,
    pub topics: Vec<NewsTopic>,
    #[serde(default)]
    pub feeds: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NewsBudget {
    pub max_per_week: u32,
    pub max_per_day: u32,
    pub min_per_day: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NewsTopic {
    pub id: String,
    pub station: Option<String>,
    pub what: String,
    pub example_es: Option<String>,
    #[serde(default)]
    pub include: Vec<String>,
    #[serde(default)]
    pub exclude: Vec<String>,
    pub expiry: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LibraryManifest {
    pub schema_version: u32,
    pub library_id: String,
    pub generated_at: String,
    pub tracks: Vec<LibraryTrack>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LibraryTrack {
    pub local_track_id: u64,
    pub track_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_metadata: Option<TrackKeyMetadata>,
    pub title: String,
    pub artists: Vec<String>,
    pub album: Option<String>,
    pub year: Option<u32>,
    pub genres: Vec<String>,
    pub languages: Vec<String>,
    pub version: Option<String>,
    pub duration_ms: u64,
    pub recording_mbid: Option<String>,
    pub energy: Option<u8>,
    #[serde(default, deserialize_with = "crate::track_fit::deserialize_moods")]
    pub moods: Vec<String>,
    pub bpm: Option<f64>,
    pub vocal_type: Option<String>,
    pub explicit: Option<bool>,
    #[serde(default)]
    pub metadata_source: MetadataSource,
    pub youtube_id: Option<String>,
    pub filename_title: Option<String>,
    pub filename_artist_hint: Option<String>,
    #[serde(default)]
    pub playlists: Vec<String>,
    #[serde(default)]
    pub needs_identity: bool,
}

impl LibraryTrack {
    pub fn genre_family(&self) -> Option<GenreFamily> {
        genre_family(self.genres.iter().map(String::as_str))
    }

    pub fn tempo(&self) -> Option<TempoBand> {
        tempo_band(self.bpm)
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MetadataSource {
    Filename,
    Identity,
    #[default]
    Tags,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IdentityOverride {
    pub provisional_key: String,
    pub artists: Vec<String>,
    pub title: String,
    pub album: Option<String>,
    pub year: Option<u32>,
    pub genres: Option<Vec<String>>,
    pub languages: Option<Vec<String>>,
    pub energy: Option<u8>,
    pub moods: Option<Vec<String>>,
    pub sources: Vec<String>,
    pub checked_at: String,
    pub confidence: Confidence,
    pub resolved_by: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IdentityCandidate {
    pub provisional_key: String,
    pub filename_title: String,
    pub youtube_id: Option<String>,
    pub playlists: Vec<String>,
    pub filename_artist_hint: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    pub schema_version: u32,
    pub tracks: Vec<TrackCoverage>,
    #[serde(default)]
    pub needs_identity: Vec<IdentityCandidate>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TrackCoverage {
    pub track: SongTrack,
    pub genres: Vec<String>,
    pub languages: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub energy: Option<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub moods: Vec<String>,
    pub stations: BTreeMap<String, StationCoverage>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StationCoverage {
    pub intro: usize,
    pub outro: usize,
    pub trivia: usize,
    #[serde(default)]
    pub release_trivia: usize,
    pub distinct_facts: usize,
    pub missing: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Catalog {
    pub schema_version: u32,
    pub revision: String,
    pub generated_at: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub embedded: bool,
    pub stations: Vec<CatalogStation>,
    pub personas: Vec<CatalogPersona>,
    pub aliases: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub track_fits: BTreeMap<String, CatalogTrackFit>,
    pub segments: Vec<CatalogEntry>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CatalogTrackFit {
    pub energy: Option<u8>,
    #[serde(default, deserialize_with = "crate::track_fit::deserialize_moods")]
    pub moods: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CatalogStation {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub slogans: Vec<String>,
    pub lang: String,
    pub talk_every_songs: [u32; 2],
    pub station_id_every_min: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CatalogPersona {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    pub role: Role,
    pub station: String,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Placement {
    Before,
    After,
    #[default]
    Any,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CatalogEntry {
    pub id: String,
    pub kind: Kind,
    pub station: String,
    pub persona: Option<String>,
    pub tracks: Vec<String>,
    pub slot: Option<String>,
    #[serde(default)]
    pub placement: Placement,
    pub talk_over: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fits: Option<SegmentFits>,
    pub clip: String,
    pub bytes: u64,
    pub duration_ms: u64,
    pub expires_at: Option<String>,
    pub max_plays: Option<u32>,
    pub tags: Vec<String>,
    pub draft: bool,
}
