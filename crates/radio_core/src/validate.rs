use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use time::{
    Date, OffsetDateTime, format_description::well_known::Rfc3339, macros::format_description,
};

use crate::baseline::{self, BaselineConfig, TopicBank};
use crate::coverage::{Counts, MAX_TRACK_SEGMENTS, eligible_stations};
use crate::dialogue::{PAYOFFS, vetoed_phrases};
use crate::identity::override_filename;
use crate::model::{
    IdentityOverride, Kind, LibraryManifest, MetadataSource, NewsInterests, Persona, Segment,
    SongFile, Station, Status, TrackKeyMetadata,
};
use crate::track_fit::valid_energy;
use crate::track_key::{
    is_provisional_key, is_track_key, is_youtube_id, normalize, provisional_key, track_key,
};
use crate::writer::is_fact_source;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Serialize)]
pub struct Diagnostic {
    pub file: String,
    pub segment_id: Option<String>,
    pub code: &'static str,
    pub message: String,
    pub severity: Severity,
}

pub struct Source<T> {
    pub file: String,
    pub data: T,
}

impl<T> Source<T> {
    pub fn new(file: String, data: T) -> Self {
        Self { file, data }
    }
}

#[derive(Default)]
pub struct Content {
    pub stations: Vec<Source<Station>>,
    pub baselines: Vec<Source<BaselineConfig>>,
    pub baseline_topics: Vec<Source<TopicBank>>,
    pub personas: Vec<Source<Persona>>,
    pub news_interests: Vec<Source<NewsInterests>>,
    pub songs: Vec<Source<SongFile>>,
    pub standalone: Vec<Source<Vec<Segment>>>,
    pub generic_files: BTreeSet<String>,
    pub identities: Vec<Source<IdentityOverride>>,
    pub tag_corrections: Vec<Source<Vec<TagCorrection>>>,
}

impl Content {
    pub fn add_generic(&mut self, source: Source<Vec<Segment>>) {
        self.generic_files.insert(source.file.clone());
        self.standalone.push(source);
    }

    pub fn generic_sources(&self) -> impl Iterator<Item = &Source<Vec<Segment>>> {
        self.standalone
            .iter()
            .filter(|source| self.generic_files.contains(&source.file))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TagCorrection {
    youtube_id: String,
    track_key: String,
    set: BTreeMap<String, Vec<String>>,
    sources: Vec<String>,
    checked_at: String,
    confidence: TagConfidence,
    note: String,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum TagConfidence {
    High,
    Low,
}

#[derive(Clone, Copy)]
struct Location<'a> {
    file: &'a str,
    segment: Option<&'a str>,
}

impl Location<'_> {
    fn error(self, output: &mut Vec<Diagnostic>, code: &'static str, message: impl Into<String>) {
        self.emit(output, code, message, Severity::Error);
    }

    fn emit(
        self,
        output: &mut Vec<Diagnostic>,
        code: &'static str,
        message: impl Into<String>,
        severity: Severity,
    ) {
        output.push(Diagnostic {
            file: self.file.to_owned(),
            segment_id: self.segment.map(str::to_owned),
            code,
            message: message.into(),
            severity,
        });
    }
}

pub fn validate(content: &Content) -> Vec<Diagnostic> {
    let mut output = Vec::new();
    validate_tag_corrections(&content.tag_corrections, &mut output);
    let mut identity_keys = BTreeSet::new();
    for Source { file, data } in &content.identities {
        let at = Location {
            file,
            segment: None,
        };
        validate_identity(data, at, &mut output);
        if !identity_keys.insert(&data.provisional_key) {
            at.error(
                &mut output,
                "duplicate_identity",
                "duplicate provisional key",
            );
        }
    }
    let mut stations = BTreeMap::new();
    for Source {
        file,
        data: station,
    } in &content.stations
    {
        let at = Location {
            file,
            segment: None,
        };
        if !baseline::valid_key(&station.id) {
            at.error(
                &mut output,
                "station_id",
                "station id needs lowercase ASCII letters, digits, hyphens or underscores",
            );
        }
        if stations.insert(station.id.as_str(), station).is_some() {
            at.error(
                &mut output,
                "duplicate_station",
                format!("duplicate station {}", station.id),
            );
        }
        if !is_language(&station.lang)
            || station
                .eligibility
                .track_languages
                .iter()
                .any(|lang| lang != "*" && !is_language(lang))
        {
            at.error(
                &mut output,
                "invalid_language",
                "station languages must be BCP 47 tags",
            );
        }
    }

    let mut personas = BTreeMap::new();
    for Source {
        file,
        data: persona,
    } in &content.personas
    {
        let at = Location {
            file,
            segment: None,
        };
        if personas.insert(persona.id.as_str(), persona).is_some() {
            at.error(
                &mut output,
                "duplicate_persona",
                format!("duplicate persona {}", persona.id),
            );
        }
        if !stations.contains_key(persona.station.as_str()) {
            at.error(
                &mut output,
                "unknown_station",
                format!("unknown station {}", persona.station),
            );
        }
    }

    for Source {
        file,
        data: station,
    } in &content.stations
    {
        let default_ids = [1, 2, 3].map(|number| format!("{}_h{number}", station.id));
        let host_ids = content
            .baselines
            .iter()
            .find(|source| source.data.station == station.id)
            .map_or(&default_ids, |source| &source.data.hosts);
        let hosts: BTreeSet<_> = personas
            .values()
            .filter(|persona| persona.station == station.id)
            .map(|persona| &persona.id)
            .collect();
        if hosts.len() != host_ids.len() || hosts != host_ids.iter().collect() {
            Location {
                file,
                segment: None,
            }
            .error(
                &mut output,
                "station_roster",
                format!(
                    "station {} needs exactly these hosts: {}",
                    station.id,
                    host_ids.join(", ")
                ),
            );
        }
    }

    for Source {
        file,
        data: interests,
    } in &content.news_interests
    {
        if interests.schema_version != 1 {
            Location {
                file,
                segment: None,
            }
            .error(
                &mut output,
                "schema_version",
                "expected news interests version 1",
            );
        }
    }

    let segments: Vec<_> = content
        .songs
        .iter()
        .map(|song| {
            (
                &song.file,
                &song.data.segments,
                Some(song.data.track.key.as_str()),
            )
        })
        .chain(
            content
                .standalone
                .iter()
                .map(|source| (&source.file, &source.data, None)),
        )
        .flat_map(|(file, segments, track)| {
            segments.iter().map(move |segment| (file, segment, track))
        })
        .collect();
    let ids: BTreeSet<_> = segments
        .iter()
        .map(|(_, segment, _)| segment.id.as_str())
        .collect();
    let mut seen_ids = BTreeSet::new();
    let mut texts = BTreeSet::new();
    let mut claims = BTreeMap::new();
    for (file, segment, song_key) in segments {
        let at = Location {
            file,
            segment: Some(&segment.id),
        };
        if !seen_ids.insert(&segment.id) {
            at.error(&mut output, "duplicate_id", "segment id already used");
        }
        if segment
            .supersedes
            .as_deref()
            .is_some_and(|id| !ids.contains(id) || id == segment.id)
        {
            at.error(
                &mut output,
                "invalid_supersedes",
                "supersedes must reference another existing segment",
            );
        }
        let single_song = song_key.is_some_and(|key| segment.targets.tracks.as_slice() == [key])
            && segment.targets.slot.is_none();
        if segment.placement.is_some() && !(single_song && segment.kind == Kind::Dialogue) {
            at.error(
                &mut output,
                "invalid_placement",
                "placement requires a dialogue targeting only its song file's track",
            );
        }
        if !segment.uses_facts.is_empty() && !single_song {
            at.error(
                &mut output,
                "invalid_fact_reference",
                "uses_facts requires a segment targeting only its song file's track",
            );
        }
        let spoken = validate_segment(segment, at, &stations, &personas, &mut output);
        if matches!(segment.status, Status::Superseded | Status::Rejected) {
            continue;
        }
        let mut scopes: BTreeSet<_> = segment
            .targets
            .tracks
            .iter()
            .map(|track| ("track", track.as_str()))
            .collect();
        if let Some(slot) = &segment.targets.slot {
            scopes.insert(("slot", slot));
        }
        if scopes.is_empty() {
            scopes.insert((
                "untargeted",
                match segment.kind {
                    Kind::News => "news",
                    Kind::StationId => "station_id",
                    Kind::Bit => "bit",
                    _ => "other",
                },
            ));
        }
        let normalized = normalize(&spoken);
        let mut repeated_text = false;
        if !normalized.is_empty() {
            for (scope, target) in scopes {
                repeated_text |=
                    !texts.insert((segment.station.as_str(), scope, target, normalized.clone()));
            }
        }
        if repeated_text {
            at.error(
                &mut output,
                "duplicate_text",
                "spoken text repeats in this station and target",
            );
        }

        let new_claims: BTreeSet<_> = segment
            .facts
            .iter()
            .map(|fact| normalize(&fact.claim))
            .filter(|claim| !claim.is_empty())
            .collect();
        let mut repeated_claim = false;
        if !new_claims.is_empty() {
            let tracks: BTreeSet<_> = segment.targets.tracks.iter().collect();
            for track in tracks {
                let seen: &mut BTreeSet<_> = claims.entry((&segment.station, track)).or_default();
                repeated_claim |= !seen.is_disjoint(&new_claims);
                seen.extend(new_claims.iter().cloned());
            }
        }
        if repeated_claim {
            at.error(
                &mut output,
                "duplicate_claim",
                "fact claim repeats for this track and station",
            );
        }
    }

    let mut song_keys = BTreeSet::new();
    for Source { file, data: song } in &content.songs {
        let at = Location {
            file,
            segment: None,
        };
        let key = &song.track.key;
        if !matches_metadata_key(
            key,
            &song.track.artists,
            &song.track.title,
            song.track.key_metadata.as_ref(),
        ) {
            at.error(
                &mut output,
                "song_key",
                "song key must match its artist and title metadata",
            );
        }
        if !song_keys.insert(key) {
            at.error(
                &mut output,
                "duplicate_song",
                "track already has a song file",
            );
        }
        let mut counts = BTreeMap::<&str, Counts<'_>>::new();
        let sources: BTreeMap<_, _> = song
            .segments
            .iter()
            .map(|segment| (segment.id.as_str(), segment))
            .collect();
        for segment in &song.segments {
            validate_fact_references(
                segment,
                key,
                &sources,
                Location {
                    segment: Some(&segment.id),
                    ..at
                },
                &mut output,
            );
            if !segment.targets.tracks.contains(key) {
                Location {
                    segment: Some(&segment.id),
                    ..at
                }
                .error(
                    &mut output,
                    "song_target",
                    "segment must target the song file's track",
                );
            } else if segment.targets.tracks.as_slice() == [key.as_str()] {
                counts.entry(&segment.station).or_default().add(segment);
            }
        }
        // Song files do not carry languages. Only wildcard stations are known
        // to be eligible here. Ingest applies the real manifest languages.
        for station in eligible_stations(&stations, &[]) {
            let coverage = counts
                .get(station)
                .map_or_else(|| Counts::default().summary(), Counts::summary);
            let total = coverage.intro + coverage.outro + coverage.trivia;
            if coverage.missing > 0 {
                let unit = if coverage.missing == 1 {
                    "segment"
                } else {
                    "segments"
                };
                at.emit(
                    &mut output,
                    "track_coverage",
                    format!(
                        "{key} on {station} needs {} more playable {unit} to cover an intro, an outro, and two trivia segments with different facts including a release (intro: {}, outro: {}, trivia: {}, release trivia: {}, distinct trivia facts: {})",
                        coverage.missing, coverage.intro, coverage.outro, coverage.trivia,
                        coverage.release_trivia, coverage.distinct_facts
                    ),
                    Severity::Warning,
                );
            }
            if total > MAX_TRACK_SEGMENTS {
                at.emit(
                    &mut output,
                    "track_coverage_max",
                    format!("{key} on {station} has {total} playable segments (soft maximum {MAX_TRACK_SEGMENTS})"),
                    Severity::Warning,
                );
            }
        }
    }
    output.extend(baseline::validate(content));
    output
}

fn is_language(value: &str) -> bool {
    value.parse::<language_tags::LanguageTag>().is_ok()
}

fn validate_segment(
    segment: &Segment,
    at: Location<'_>,
    stations: &BTreeMap<&str, &Station>,
    personas: &BTreeMap<&str, &Persona>,
    output: &mut Vec<Diagnostic>,
) -> String {
    for shape in segment
        .tags
        .iter()
        .filter_map(|tag| tag.strip_prefix("payoff:"))
    {
        if !PAYOFFS.contains(&shape) {
            at.error(
                output,
                "unknown_payoff",
                format!("unknown payoff tag payoff:{shape}"),
            );
        }
    }
    if let Some([min, max]) = segment.fits.as_ref().and_then(|fits| fits.energy)
        && (!valid_energy(min) || !valid_energy(max) || min > max)
    {
        at.error(
            output,
            "invalid_energy",
            "fits.energy needs 1 <= min <= max <= 5",
        );
    }
    if !segment.id.strip_prefix("seg_").is_some_and(|id| {
        matches!(id.as_bytes().first(), Some(b'0'..=b'7')) && ulid::Ulid::from_string(id).is_ok()
    }) {
        at.error(output, "invalid_id", "expected seg_ followed by a ULID");
    }
    if let Some(station) = stations.get(segment.station.as_str()) {
        if !is_language(&segment.lang) || !segment.lang.eq_ignore_ascii_case(&station.lang) {
            at.error(
                output,
                "language_mismatch",
                format!("expected station language {}", station.lang),
            );
        }
    } else {
        at.error(
            output,
            "unknown_station",
            format!("unknown station {}", segment.station),
        );
    }

    let parts = if segment.kind == Kind::Dialogue {
        let turns = segment.turns.as_deref().unwrap_or_default();
        let speakers: BTreeSet<_> = turns.iter().map(|turn| &turn.persona).collect();
        if segment.persona.is_some() || segment.text.is_some() || !(2..=3).contains(&speakers.len())
        {
            at.error(
                output,
                "invalid_dialogue",
                "dialogue needs turns from two or three hosts, with null persona and text",
            );
        }
        for persona in speakers {
            validate_persona(persona, segment, at, personas, output);
        }
        for (index, turn) in turns.iter().enumerate() {
            validate_vetoes(
                segment,
                at,
                &turn.persona,
                &turn.text,
                Some(index + 1),
                output,
            );
        }
        turns.iter().map(|turn| turn.text.as_str()).collect()
    } else {
        if segment.turns.is_some() {
            at.error(
                output,
                "invalid_dialogue",
                "turns are only allowed on dialogue",
            );
        }
        if let Some(persona) = &segment.persona {
            validate_persona(persona, segment, at, personas, output);
            if let Some(text) = &segment.text {
                validate_vetoes(segment, at, persona, text, None, output);
            }
        } else {
            at.error(output, "missing_persona", "segment needs a persona");
        }
        vec![segment.text.as_deref().unwrap_or_default()]
    };
    validate_speakable_text(segment, at, output);
    let spoken = validate_delivery(parts, segment.kind, at, output);
    validate_targets(segment, at, output);
    validate_facts(segment, at, output);

    if OffsetDateTime::parse(&segment.created_at, &Rfc3339).is_err() {
        at.error(
            output,
            "invalid_created_at",
            "created_at must be an RFC 3339 timestamp",
        );
    }
    if segment.kind == Kind::News && segment.expires_at.is_none()
        || segment
            .expires_at
            .as_deref()
            .is_some_and(|date| OffsetDateTime::parse(date, &Rfc3339).is_err())
    {
        at.error(
            output,
            "invalid_expiry",
            "news needs expires_at and expiry must be an RFC 3339 timestamp",
        );
    }
    let expected_max_plays = (segment.kind == Kind::News).then_some(3);
    if segment.max_plays != expected_max_plays {
        at.error(
            output,
            "invalid_max_plays",
            "max_plays must be 3 for news and null otherwise",
        );
    }
    spoken
}

fn validate_speakable_text(segment: &Segment, at: Location<'_>, output: &mut Vec<Diagnostic>) {
    if matches!(segment.status, Status::Rejected | Status::Superseded) {
        return;
    }

    let fields = segment.text.as_deref().map(|text| (None, text)).into_iter();
    let turns = segment.turns.as_deref().unwrap_or_default();
    let mut fields = fields.chain(
        turns
            .iter()
            .enumerate()
            .map(|(index, turn)| (Some(index + 1), turn.text.as_str())),
    );
    if let Some((turn, snippet)) =
        fields.find_map(|(turn, text)| unspeakable_snippet(text).map(|snippet| (turn, snippet)))
    {
        let field = turn.map_or_else(|| "text".to_owned(), |turn| format!("turn {turn} text"));
        at.emit(
            output,
            "unspeakable_text",
            format!("{field} contains {snippet:?}; write it as the host should say it"),
            Severity::Warning,
        );
    }
}

fn unspeakable_snippet(text: &str) -> Option<&str> {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    // Delivery tags and {station} contain no matching symbols. Scanning the
    // original text keeps their boundaries from joining unrelated punctuation.
    let mut previous = None;
    for (index, ch) in text.char_indices() {
        let end = index + ch.len_utf8();
        let after = &text[end..];
        match ch {
            '/' if after.starts_with('/') => return Some(&text[index..end + 1]),
            '.' if let Some((start, word)) = previous
                && is_word(word)
                && after.starts_with('.')
                && !after.starts_with("..") =>
            {
                return Some(&text[start..end + 1]);
            }
            '?' if let Some((start, word)) = previous
                && is_word(word)
                && let Some(next) = after.chars().next().filter(|c| is_word(*c)) =>
            {
                return Some(&text[start..end + next.len_utf8()]);
            }
            '\\' | '|' | '#' | '*' | '_' | '~' | '^' | '<' | '>' | '@' | '$' | '%' => {
                return Some(&text[index..end]);
            }
            _ => {}
        }
        previous = Some((index, ch));
    }
    None
}

#[cfg(test)]
mod speakable_text_tests {
    use super::*;

    #[test]
    fn flags_unspeakable_patterns() {
        for (text, snippet) in [
            ("Moss // Stone", "//"),
            ("Stay again..", "n.."),
            ("Stay again.. next", "n.."),
            ("m?x", "m?x"),
            ("é?ñ", "é?ñ"),
            ("é..", "é.."),
        ] {
            assert_eq!(unspeakable_snippet(text), Some(snippet), "{text}");
        }
        for symbol in r"\|#*_~^<>@$%".chars() {
            let text = format!("Write {symbol} out loud.");
            assert_eq!(
                unspeakable_snippet(&text),
                Some(symbol.to_string().as_str())
            );
        }
    }

    #[test]
    fn allows_delivery_tags_station_placeholder_and_spoken_punctuation() {
        for tag in DELIVERY_TAGS {
            assert_eq!(
                unspeakable_snippet(&format!("{tag} You're on {{station}}.")),
                None
            );
        }
        for text in [
            "Stay again...",
            "Wait....",
            "¿Qué? Sí.",
            "Wait…",
            "A/B",
            "a ..",
            "a[pause]..",
        ] {
            assert_eq!(unspeakable_snippet(text), None, "{text}");
        }
    }

    #[test]
    fn warns_on_text_and_dialogue_turns_only_for_active_statuses() {
        let mut segments: Vec<Segment> = serde_json::from_str(include_str!(
            "../../../fixtures/valid/generic/en/dialogue.json"
        ))
        .unwrap();
        let mut segment = segments.pop().unwrap();
        segment.turns.as_mut().unwrap()[1].text = "Put on m?x.".into();
        let at = Location {
            file: "generic/en/dialogue.json",
            segment: Some(&segment.id),
        };
        for status in [
            Status::Approved,
            Status::Draft,
            Status::Rejected,
            Status::Superseded,
        ] {
            segment.status = status;
            let mut output = Vec::new();
            validate_speakable_text(&segment, at, &mut output);
            if matches!(status, Status::Approved | Status::Draft) {
                assert_eq!(output.len(), 1);
                let warning = &output[0];
                assert_eq!(warning.severity, Severity::Warning);
                assert_eq!(warning.code, "unspeakable_text");
                assert_eq!(warning.file, at.file);
                assert_eq!(warning.segment_id.as_deref(), at.segment);
                assert!(warning.message.contains("turn 2 text"));
                assert!(warning.message.contains("m?x"));
            } else {
                assert!(output.is_empty());
            }
        }

        segment.status = Status::Approved;
        segment.turns = None;
        segment.text = Some("That was Moss // Stone.".into());
        let mut output = Vec::new();
        validate_speakable_text(&segment, at, &mut output);
        assert_eq!(output.len(), 1);
        assert!(output[0].message.contains("//"));
    }
}

fn validate_vetoes(
    segment: &Segment,
    at: Location<'_>,
    host: &str,
    text: &str,
    turn: Option<usize>,
    output: &mut Vec<Diagnostic>,
) {
    if !matches!(segment.status, Status::Draft | Status::Approved) {
        return;
    }
    for phrase in vetoed_phrases(host, text) {
        let speaker = turn.map_or_else(|| host.to_owned(), |turn| format!("{host} (turn {turn})"));
        at.error(
            output,
            "vetoed_phrase",
            format!("{speaker} uses vetoed phrase {phrase:?}"),
        );
    }
}

fn validate_persona(
    persona: &str,
    segment: &Segment,
    at: Location<'_>,
    personas: &BTreeMap<&str, &Persona>,
    output: &mut Vec<Diagnostic>,
) {
    match personas.get(persona) {
        None => at.error(
            output,
            "unknown_persona",
            format!("unknown persona {persona}"),
        ),
        Some(persona) if persona.station != segment.station => {
            at.error(
                output,
                "persona_station_mismatch",
                format!("persona {} belongs to {}", persona.id, persona.station),
            );
        }
        Some(_) => {}
    }
}

pub(crate) const DELIVERY_TAGS: [&str; 5] =
    ["[laughs]", "[whispers]", "[excited]", "[sighs]", "[pause]"];

fn validate_delivery(
    parts: Vec<&str>,
    kind: Kind,
    at: Location<'_>,
    output: &mut Vec<Diagnostic>,
) -> String {
    let mut tag_count = 0;
    let mut length = 0;
    let mut spoken = Vec::new();
    for part in parts {
        let mut plain = String::new();
        let mut remaining = part;
        let mut stray_bracket = false;
        while let Some((before, tag)) = remaining.split_once('[') {
            stray_bracket |= before.contains(']');
            plain.push_str(before);
            let Some(end) = tag.find(']') else {
                at.error(output, "invalid_delivery_tag", "unclosed delivery tag");
                remaining = tag;
                break;
            };
            let candidate = &remaining[before.len()..before.len() + end + 2];
            if DELIVERY_TAGS.contains(&candidate) {
                tag_count += 1;
            } else {
                at.error(
                    output,
                    "invalid_delivery_tag",
                    format!("unknown delivery tag {candidate}"),
                );
                plain.push_str(candidate);
            }
            remaining = &tag[end + 1..];
        }
        plain.push_str(remaining);
        if stray_bracket || remaining.contains(']') {
            at.error(output, "invalid_delivery_tag", "unexpected closing bracket");
        }
        let plain = plain.trim();
        if plain.is_empty() {
            at.error(
                output,
                "missing_text",
                "each segment or dialogue turn needs spoken text",
            );
        }
        if plain.split('<').skip(1).any(|suffix| {
            suffix.starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?'))
        }) {
            at.error(
                output,
                "markup_in_text",
                "spoken text must be plain text without SSML",
            );
        }
        length += plain.chars().count();
        spoken.push(plain.to_owned());
    }
    if tag_count > 2 {
        at.error(
            output,
            "too_many_delivery_tags",
            "at most two delivery tags are allowed per segment",
        );
    }
    let max = match kind {
        Kind::StationId => 120,
        Kind::Generic | Kind::Intro | Kind::Outro => 220,
        Kind::Trivia | Kind::Bridge | Kind::Bit => 400,
        Kind::News => 350,
        Kind::Dialogue => 900,
    };
    if length > max {
        at.error(
            output,
            "text_too_long",
            format!("spoken text has {length} characters, limit is {max}"),
        );
    }
    spoken.join(" ")
}

fn validate_targets(segment: &Segment, at: Location<'_>, output: &mut Vec<Diagnostic>) {
    let tracks = &segment.targets.tracks;
    let slot = segment.targets.slot.as_deref();
    let valid = match segment.kind {
        Kind::Intro | Kind::Outro | Kind::Trivia => tracks.len() == 1 && slot.is_none(),
        Kind::Bridge => {
            matches!(tracks.as_slice(), [first, second] if first != second) && slot.is_none()
        }
        Kind::News | Kind::StationId | Kind::Bit => tracks.is_empty() && slot.is_none(),
        Kind::Generic => tracks.is_empty() && slot.is_some(),
        Kind::Dialogue => true,
    };
    if !valid
        || tracks.iter().any(|key| !is_track_key(key))
        || slot.is_some_and(|slot| slot.trim().is_empty())
    {
        at.error(
            output,
            "invalid_targets",
            "track keys or slot do not match this kind's targets",
        );
    }
}

fn validate_fact_references(
    segment: &Segment,
    track: &str,
    sources: &BTreeMap<&str, &Segment>,
    at: Location<'_>,
    output: &mut Vec<Diagnostic>,
) {
    if matches!(segment.status, Status::Superseded | Status::Rejected) {
        return;
    }
    let mut seen = BTreeSet::new();
    for reference in &segment.uses_facts {
        let id = reference.segment_id.as_str();
        let number = reference.fact;
        let fact = sources
            .get(id)
            .filter(|source| id != segment.id && is_fact_source(source, track, &segment.station))
            .and_then(|source| source.facts.get(number.checked_sub(1)?));
        match fact {
            Some(_) if !seen.insert((id, number)) => {
                at.error(output, "duplicate_fact_reference", format!("{id} fact {number} is listed more than once"));
            }
            Some(fact) if fact.checked_at != reference.checked_at => {
                at.error(
                    output,
                    "refreshed_fact_reference",
                    format!("{id} fact {number} was checked on {}; review this script before updating the reference", fact.checked_at),
                );
            }
            Some(_) => {}
            None => at.error(
                output,
                "invalid_fact_reference",
                format!("{id} fact {number} must exist on an active, non-low segment for the same track and station"),
            ),
        }
    }
}

fn validate_facts(segment: &Segment, at: Location<'_>, output: &mut Vec<Diagnostic>) {
    if matches!(segment.kind, Kind::Trivia | Kind::Bridge | Kind::News) && segment.facts.is_empty()
    {
        at.error(
            output,
            "missing_facts",
            "trivia, bridge and news need at least one sourced fact",
        );
    }
    for (index, fact) in segment.facts.iter().enumerate() {
        let number = index + 1;
        if fact.claim.trim().is_empty() || fact.category.trim().is_empty() {
            at.error(
                output,
                "invalid_fact",
                format!("fact {number} needs a claim and category"),
            );
        }
        if !fact.volatile
            && matches!(
                normalize(&fact.category).as_str(),
                "award" | "awards" | "chart" | "charts" | "latest"
            )
        {
            at.error(
                output,
                "fact_not_volatile",
                format!("fact {number} must be marked volatile"),
            );
        }
        if !valid_sources(&fact.sources) {
            at.error(
                output,
                "invalid_sources",
                format!("fact {number} needs valid HTTP(S) source URLs"),
            );
        }
        if !valid_checked_at(&fact.checked_at) {
            at.error(
                output,
                "invalid_checked_at",
                format!("fact {number} needs a checked_at date (YYYY-MM-DD)"),
            );
        }
    }
}

fn validate_tag_corrections(batches: &[Source<Vec<TagCorrection>>], output: &mut Vec<Diagnostic>) {
    let mut proposed = BTreeMap::new();
    for Source { file, data } in batches {
        for correction in data {
            let id = &correction.youtube_id;
            let at = Location {
                file,
                segment: Some(id),
            };
            if !is_youtube_id(id)
                || !(is_track_key(&correction.track_key)
                    || correction.track_key == format!("yt-v1:{id}"))
            {
                at.error(
                    output,
                    "invalid_correction_key",
                    "expected a YouTube ID and a Radio track key",
                );
            }
            if !valid_sources(&correction.sources) {
                at.error(
                    output,
                    "invalid_sources",
                    "correction needs HTTP(S) source URLs",
                );
            }
            if Date::parse(
                &correction.checked_at,
                format_description!("[year]-[month]-[day]"),
            )
            .is_err()
            {
                at.error(
                    output,
                    "invalid_checked_at",
                    "correction needs a checked_at date (YYYY-MM-DD)",
                );
            }
            if correction.note.trim().is_empty() || correction.set.is_empty() {
                at.error(
                    output,
                    "invalid_correction",
                    "correction needs a note and at least one tag",
                );
            }
            if correction.set.contains_key("DATE") && correction.set.contains_key("YEAR") {
                at.error(output, "invalid_correction_tag", "use either DATE or YEAR");
            }
            for (tag, values) in &correction.set {
                let valid = match tag.as_str() {
                    "ARTIST" => !values.is_empty(),
                    "TITLE" | "ALBUM" | "ALBUMARTIST" | "VERSION" => values.len() == 1,
                    "DATE" | "YEAR" => matches!(values.as_slice(), [year] if
                        year.len() == 4 && year.bytes().all(|c| c.is_ascii_digit())
                            && !year.starts_with('0')),
                    _ => false,
                };
                if !valid
                    || values
                        .iter()
                        .any(|value| value.trim().is_empty() || value.contains('\0'))
                {
                    at.error(
                        output,
                        "invalid_correction_tag",
                        format!("invalid correction for {tag}"),
                    );
                }
                let canonical = if tag == "YEAR" { "DATE" } else { tag.as_str() };
                if correction.confidence == TagConfidence::High
                    && proposed
                        .insert((id, canonical), values)
                        .is_some_and(|other| other != values)
                {
                    at.error(
                        output,
                        "conflicting_corrections",
                        format!("high-confidence corrections disagree on {canonical}"),
                    );
                }
            }
        }
    }
}

pub(crate) fn valid_checked_at(date: &str) -> bool {
    Date::parse(date, format_description!("[year]-[month]-[day]")).is_ok()
}

pub(crate) fn valid_sources(sources: &[String]) -> bool {
    !sources.is_empty()
        && sources.iter().all(|source| {
            fluent_uri::Iri::parse(source.as_str()).is_ok_and(|url| {
                let scheme = url.scheme().as_str();
                (scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
                    && url
                        .authority()
                        .is_some_and(|authority| !authority.host().is_empty())
            })
        })
}

fn validate_identity(identity: &IdentityOverride, at: Location<'_>, output: &mut Vec<Diagnostic>) {
    if identity.energy.is_some_and(|energy| !valid_energy(energy)) {
        at.error(
            output,
            "invalid_energy",
            "identity energy must be from 1 to 5",
        );
    }
    let filename = at.file.rsplit(['/', '\\']).next();
    if !is_provisional_key(&identity.provisional_key)
        || filename != Some(override_filename(&identity.provisional_key).as_str())
    {
        at.error(
            output,
            "identity_key",
            "identity filename must match its sanitized provisional key",
        );
    }
    if !has_artist_and_title(&identity.artists, &identity.title)
        || normalize(&identity.resolved_by).is_empty()
    {
        at.error(
            output,
            "invalid_identity",
            "identity needs artists, title and resolved_by",
        );
    }
    if !valid_sources(&identity.sources) {
        at.error(
            output,
            "invalid_sources",
            "identity needs valid HTTP(S) source URLs",
        );
    }
    if Date::parse(
        &identity.checked_at,
        format_description!("[year]-[month]-[day]"),
    )
    .is_err()
    {
        at.error(
            output,
            "invalid_checked_at",
            "identity needs a checked_at date (YYYY-MM-DD)",
        );
    }
    if identity
        .languages
        .iter()
        .flatten()
        .any(|language| !is_language(language))
    {
        at.error(
            output,
            "invalid_language",
            "identity languages must be BCP 47 tags",
        );
    }
}

fn has_artist_and_title(artists: &[String], title: &str) -> bool {
    !artists.is_empty()
        && artists.iter().all(|artist| !normalize(artist).is_empty())
        && !normalize(title).is_empty()
}

fn matches_metadata_key(
    key: &str,
    artists: &[String],
    title: &str,
    key_metadata: Option<&TrackKeyMetadata>,
) -> bool {
    match key_metadata {
        Some(original) => {
            has_artist_and_title(artists, title)
                && has_artist_and_title(&original.artists, &original.title)
                && key == track_key(&original.artists, &original.title)
                && key != track_key(artists, title)
        }
        None => key == track_key(artists, title),
    }
}

pub fn validate_manifest(manifest: &LibraryManifest, file: &str) -> Vec<Diagnostic> {
    let at = Location {
        file,
        segment: None,
    };
    let mut output = Vec::new();
    if manifest.schema_version != 1 {
        at.error(
            &mut output,
            "schema_version",
            "expected library manifest version 1",
        );
    }
    if manifest.library_id.trim().is_empty()
        || OffsetDateTime::parse(&manifest.generated_at, &Rfc3339).is_err()
    {
        at.error(
            &mut output,
            "invalid_manifest",
            "manifest needs a library id and RFC 3339 generated_at timestamp",
        );
    }
    for track in &manifest.tracks {
        if track.energy.is_some_and(|energy| !valid_energy(energy)) {
            at.error(
                &mut output,
                "invalid_energy",
                format!(
                    "energy must be from 1 to 5 for local track {}",
                    track.local_track_id
                ),
            );
        }
        let id = track.youtube_id.as_deref();
        let valid_key = if track.needs_identity {
            track.metadata_source == MetadataSource::Filename
                && track.key_metadata.is_none()
                && track.filename_title.as_deref().is_some_and(|title| {
                    track.track_key == provisional_key(id, title, track.duration_ms)
                })
        } else {
            track.metadata_source != MetadataSource::Filename
                && has_artist_and_title(&track.artists, &track.title)
                && (track.key_metadata.is_none()
                    || (track.metadata_source == MetadataSource::Tags && id.is_some()))
                && matches_metadata_key(
                    &track.track_key,
                    &track.artists,
                    &track.title,
                    track.key_metadata.as_ref(),
                )
        };
        if !valid_key || id.is_some_and(|id| !is_youtube_id(id)) {
            at.error(
                &mut output,
                "manifest_track_key",
                format!(
                    "key does not match metadata for local track {}",
                    track.local_track_id
                ),
            );
        }
    }
    output
}
