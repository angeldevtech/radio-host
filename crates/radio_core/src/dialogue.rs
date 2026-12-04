use std::collections::BTreeMap;
use std::sync::LazyLock;

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use crate::track_key::normalize;
use crate::validate::DELIVERY_TAGS;

mod report;
pub use report::{Share, StationReport, dialogue_report};

pub const PAYOFFS: [&str; 15] = [
    "escalation",
    "reversal",
    "deadpan",
    "literal",
    "callback",
    "self_own",
    "pride",
    "counter_roast",
    "misunderstanding",
    "expert",
    "statistic",
    "broken_list",
    "topper",
    "caught",
    "sincere",
];

struct Veto {
    label: String,
    words: Vec<String>,
}

static VETOES: LazyLock<BTreeMap<String, Vec<Veto>>> = LazyLock::new(|| {
    let lists: BTreeMap<String, Vec<String>> =
        serde_json::from_str(include_str!("../../../agents/hosts/vetoed.json"))
            .expect("the checked-in host veto list must be valid JSON");
    lists
        .into_iter()
        .map(|(host, phrases)| {
            let mut vetoes: Vec<Veto> = Vec::new();
            for label in phrases {
                let normalized = fold_accents(&label);
                let words: Vec<_> = words(&normalized).map(str::to_owned).collect();
                if !words.is_empty() && !vetoes.iter().any(|veto| veto.words == words) {
                    vetoes.push(Veto { label, words });
                }
            }
            (host, vetoes)
        })
        .collect()
});

pub(crate) fn fold_accents(text: &str) -> String {
    normalize(text)
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .collect()
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && !matches!(c, '\'' | '’'))
        .map(|word| word.trim_matches(['\'', '’']))
        .filter(|word| !word.is_empty())
}

pub(crate) fn vetoed_phrases(host: &str, text: &str) -> Vec<&'static str> {
    let Some(vetoes) = VETOES.get(host) else {
        return Vec::new();
    };
    let spoken = DELIVERY_TAGS
        .iter()
        .fold(text.to_owned(), |text, tag| text.replace(tag, " "));
    let normalized = fold_accents(&spoken).replace('’', "'");
    let tokens: Vec<_> = words(&normalized).collect();
    vetoes
        .iter()
        .filter(|veto| {
            tokens
                .windows(veto.words.len())
                .any(|window| window == veto.words)
        })
        .map(|veto| veto.label.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vetoes_match_whole_words_and_phrases_for_the_speaker() {
        assert_eq!(
            vetoed_phrases("es_h2", "Eso, NI AHI\u{301}. Ey [pause] ey."),
            ["ni ahí", "ey, ey"]
        );
        assert_eq!(
            vetoed_phrases("en_h1", "WHAT’S CRACKIN’?"),
            ["what's crackin'"]
        );
        assert!(vetoed_phrases("en_h1", "Famous, hungry, and wholesome.").is_empty());
        assert!(vetoed_phrases("en_h2", "What’s crackin’?").is_empty());
    }
}
