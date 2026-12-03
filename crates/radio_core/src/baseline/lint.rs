use std::collections::{BTreeMap, BTreeSet, HashMap};

use time::OffsetDateTime;

use crate::model::Segment;
use crate::track_key::normalize;
use crate::validate::{Content, DELIVERY_TAGS, Diagnostic, Severity};

use super::{active, clips};

const OPENER_WORDS: usize = 4;
const OPENER_LIMIT: usize = 2;
const MIN_SHINGLE_WORDS: usize = 6;
const SIMILARITY_PERCENT: usize = 65;

fn words(text: &str) -> Vec<String> {
    let clean = DELIVERY_TAGS
        .iter()
        .fold(text.to_owned(), |text, tag| text.replace(tag, " "));
    normalize(&clean)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

fn lines(segment: &Segment) -> Vec<(&str, &str)> {
    match &segment.turns {
        Some(turns) => turns
            .iter()
            .map(|turn| (turn.persona.as_str(), turn.text.as_str()))
            .collect(),
        None => segment
            .persona
            .as_deref()
            .zip(segment.text.as_deref())
            .into_iter()
            .collect(),
    }
}

/// Checks scripts and batch density. An hourly playback cap requires Sentio's play history.
pub fn lint(
    content: &Content,
    station: &str,
    now: OffsetDateTime,
    strict: bool,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut emit = |file: &str, segment: &Segment, code, message| {
        diagnostics.push(Diagnostic {
            file: file.to_owned(),
            segment_id: Some(segment.id.clone()),
            code,
            message,
            severity: if strict {
                Severity::Error
            } else {
                Severity::Warning
            },
        });
    };
    let caps: BTreeMap<_, Vec<_>> = content
        .personas
        .iter()
        .filter(|source| source.data.station == station)
        .map(|source| {
            (
                source.data.id.as_str(),
                source
                    .data
                    .catchphrases
                    .iter()
                    .filter_map(|phrase| {
                        let tokens = words(&phrase.text);
                        (!tokens.is_empty()).then_some((tokens, phrase))
                    })
                    .collect(),
            )
        })
        .collect();
    let mut counts = BTreeMap::<_, usize>::new();
    let mut exact = HashMap::new();
    let mut openers = BTreeMap::<_, Vec<_>>::new();
    let mut scripts = Vec::new();
    for (file, segment) in clips(content, station).filter(|(_, segment)| active(segment, now)) {
        let mut all_words = Vec::new();
        for (speaker, line) in lines(segment) {
            let tokens = words(line);
            for (needle, phrase) in caps.get(speaker).into_iter().flatten() {
                let occurrences = tokens
                    .windows(needle.len())
                    .filter(|window| *window == needle.as_slice())
                    .count();
                let count = counts
                    .entry((file, speaker, phrase.text.as_str()))
                    .or_default();
                let cap = phrase.max_per_hour as usize;
                if *count <= cap && *count + occurrences > cap {
                    emit(
                        file,
                        segment,
                        "baseline_catchphrase_cap",
                        format!(
                            "{speaker} uses {:?} more than {} time(s) in this file",
                            phrase.text, phrase.max_per_hour
                        ),
                    );
                }
                *count += occurrences;
            }
            all_words.extend(tokens);
        }
        if all_words.is_empty() {
            continue;
        }
        let normalized = all_words.join(" ");
        if let Some(previous) = exact.insert(normalized, segment.id.as_str()) {
            emit(
                file,
                segment,
                "baseline_duplicate_text",
                format!("same normalized script as {previous}"),
            );
        }
        if let Some(opener) = all_words.get(..OPENER_WORDS) {
            openers
                .entry(opener.join(" "))
                .or_default()
                .push((file, segment));
        }
        scripts.push((file, segment, all_words));
    }
    for (opener, matches) in openers {
        if matches.len() > OPENER_LIMIT {
            let (file, segment) = matches[OPENER_LIMIT];
            let ids = matches
                .iter()
                .map(|(_, segment)| segment.id.as_str())
                .collect::<Vec<_>>();
            emit(
                file,
                segment,
                "baseline_repeated_opener",
                format!(
                    "{:?} opens {} scripts: {}",
                    opener,
                    ids.len(),
                    ids.join(", ")
                ),
            );
        }
    }

    // Intersect only scripts sharing a word bigram. Each list contains a script at most once.
    let mut postings = HashMap::<_, Vec<usize>>::new();
    let mut lengths = vec![0; scripts.len()];
    for (index, (file, segment, words)) in scripts.iter().enumerate() {
        if words.len() < MIN_SHINGLE_WORDS {
            continue;
        }
        let shingles: BTreeSet<_> = words
            .windows(2)
            .map(|pair| (pair[0].as_str(), pair[1].as_str()))
            .collect();
        lengths[index] = shingles.len();
        let mut intersections = BTreeMap::<usize, usize>::new();
        for shingle in shingles {
            let previous = postings.entry(shingle).or_default();
            for &other in previous.iter() {
                *intersections.entry(other).or_default() += 1;
            }
            previous.push(index);
        }
        for (other, overlap) in intersections {
            let union = lengths[index] + lengths[other] - overlap;
            if overlap * 100 >= SIMILARITY_PERCENT * union && *words != scripts[other].2 {
                emit(
                    file,
                    segment,
                    "baseline_near_duplicate",
                    format!(
                        "{}% word-bigram overlap with {}",
                        overlap * 100 / union,
                        scripts[other].1.id
                    ),
                );
            }
        }
    }
    diagnostics
}
