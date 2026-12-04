use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::LazyLock;

use serde::Deserialize;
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
    context: VetoContext,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum VetoEntry {
    Phrase(String),
    Contextual {
        phrase: String,
        #[serde(flatten)]
        context: VetoContext,
    },
}

#[derive(Default, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
struct VetoContext {
    position: Position,
    accent_sensitive: bool,
    except_followed_by: Vec<String>,
    except_preceded_by: Vec<String>,
}

#[derive(Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Position {
    #[default]
    Any,
    ClauseEnd,
    Standalone,
}

static VETOES: LazyLock<BTreeMap<String, Vec<Veto>>> = LazyLock::new(|| {
    let lists: BTreeMap<String, Vec<VetoEntry>> =
        serde_json::from_str(include_str!("../../../agents/hosts/vetoed.json"))
            .expect("the checked-in host veto list must be valid JSON");
    lists
        .into_iter()
        .map(|(host, phrases)| {
            let mut vetoes: Vec<Veto> = Vec::new();
            for entry in phrases {
                let (label, mut context) = match entry {
                    VetoEntry::Phrase(phrase) => (phrase, VetoContext::default()),
                    VetoEntry::Contextual { phrase, context } => (phrase, context),
                };
                let words = tokens(&label)
                    .map(|(_, word)| normalize_word(word, context.accent_sensitive))
                    .collect::<Vec<_>>();
                for exception in context
                    .except_followed_by
                    .iter_mut()
                    .chain(&mut context.except_preceded_by)
                {
                    *exception = normalize_word(exception, context.accent_sensitive);
                }
                if !words.is_empty()
                    && !vetoes
                        .iter()
                        .any(|veto| veto.words == words && veto.context == context)
                {
                    vetoes.push(Veto {
                        label,
                        words,
                        context,
                    });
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

fn is_word_separator(c: char) -> bool {
    !c.is_alphanumeric() && !is_combining_mark(c) && !matches!(c, '\'' | '’')
}

fn tokens(text: &str) -> impl Iterator<Item = (Range<usize>, &str)> {
    let mut offset = 0;
    text.split_inclusive(is_word_separator)
        .filter_map(move |piece| {
            let start = offset;
            offset += piece.len();
            let word = piece
                .trim_end_matches(is_word_separator)
                .trim_matches(['\'', '’']);
            let start = start + piece.len() - piece.trim_start_matches(['\'', '’']).len();
            (!word.is_empty()).then_some((start..start + word.len(), word))
        })
}

fn normalize_word(word: &str, accent_sensitive: bool) -> String {
    let word = if accent_sensitive {
        normalize(word).nfc().collect()
    } else {
        fold_accents(word)
    };
    word.replace('’', "'")
}

fn quoted_spans(text: &str) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut remaining = text;
    while let Some((index, open)) = remaining
        .char_indices()
        .find(|&(_, c)| matches!(c, '«' | '“' | '"'))
    {
        let close = match open {
            '«' => '»',
            '“' => '”',
            _ => '"',
        };
        let start = text.len() - remaining.len() + index;
        remaining = &remaining[index + open.len_utf8()..];
        if let Some(end) = remaining.find(close) {
            remaining = &remaining[end + close.len_utf8()..];
            spans.push(start..text.len() - remaining.len());
        }
    }
    spans
}

fn is_sentence_end(c: char) -> bool {
    matches!(c, '.' | '?' | '!' | '…' | '\n' | '\r')
}

fn is_clause_end(c: char) -> bool {
    is_sentence_end(c) || matches!(c, ',' | ';' | ':' | '—' | '–')
}

struct Token {
    span: Range<usize>,
    accented: String,
    folded: String,
}

impl Token {
    fn word(&self, accent_sensitive: bool) -> &str {
        if accent_sensitive {
            &self.accented
        } else {
            &self.folded
        }
    }
}

impl Veto {
    fn matches(&self, spoken: &str, tokens: &[Token], quoted: &[Range<usize>]) -> bool {
        let context = &self.context;
        tokens
            .windows(self.words.len())
            .enumerate()
            .any(|(index, window)| {
                if !window
                    .iter()
                    .map(|token| token.word(context.accent_sensitive))
                    .eq(&self.words)
                {
                    return false;
                }
                let start = window[0].span.start;
                let end = window[window.len() - 1].span.end;
                if quoted
                    .iter()
                    .any(|span| start < span.end && span.start < end)
                {
                    return false;
                }

                let previous = tokens[..index].last();
                let next = tokens.get(index + window.len());
                let before = &spoken[previous.map_or(0, |token| token.span.end)..start];
                let after = &spoken[end..next.map_or(spoken.len(), |token| token.span.start)];
                let excepted = previous.is_some_and(|token| {
                    !before.contains(is_clause_end)
                        && context
                            .except_preceded_by
                            .iter()
                            .any(|item| item == token.word(context.accent_sensitive))
                }) || next.is_some_and(|token| {
                    !after.contains(is_clause_end)
                        && context
                            .except_followed_by
                            .iter()
                            .any(|item| item == token.word(context.accent_sensitive))
                });
                if excepted {
                    return false;
                }

                match context.position {
                    Position::Any => true,
                    Position::ClauseEnd => next.is_none() || after.contains(is_clause_end),
                    Position::Standalone => {
                        (previous.is_none() || before.contains(is_sentence_end))
                            && (next.is_none() || after.contains(is_sentence_end))
                    }
                }
            })
    }
}

pub(crate) fn vetoed_phrases(host: &str, text: &str) -> Vec<&'static str> {
    let Some(vetoes) = VETOES.get(host) else {
        return Vec::new();
    };
    let spoken = DELIVERY_TAGS
        .iter()
        .fold(text.to_owned(), |text, tag| text.replace(tag, " "));
    // Keep line breaks and punctuation for context checks.
    let spoken: String = spoken.nfkc().collect();
    let quoted = quoted_spans(&spoken);
    let tokens: Vec<_> = tokens(&spoken)
        .map(|(span, word)| Token {
            span,
            accented: normalize_word(word, true),
            folded: normalize_word(word, false),
        })
        .collect();
    vetoes
        .iter()
        .filter(|veto| veto.matches(&spoken, &tokens, &quoted))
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

    #[test]
    fn vetoes_distinguish_retired_cues_from_literal_uses() {
        for (host, phrase, retired, literal) in [
            ("es_h2", "de una", "¡De una!", "La foto de una sopa."),
            (
                "es_h2",
                "de una",
                "Lo hacemos de una.",
                "Salió de una máquina.",
            ),
            (
                "es_h2",
                "viste",
                "Ya entró, viste.",
                "¿Viste cuando entra el rap?",
            ),
            ("es_h2", "viste", "¿Viste?", "¿La viste?"),
            (
                "es_h2",
                "viste",
                "Ya quedó, ¿viste? Seguimos.",
                "¿Y qué viste?",
            ),
            ("es_h2", "laburo", "Mucho LABURO.", "Mi viejo LABURÓ."),
            (
                "es_h2",
                "laburo",
                "Al laburo.",
                "Desde chico laburo\u{301}.",
            ),
            ("es_h2", "mandale", "¡Mandále!", "Mandale el mensaje."),
            (
                "es_h2",
                "mandale",
                "Mandale, el ritmo ya entró.",
                "Mandále tu ubicación.",
            ),
            (
                "es_h3",
                "nena",
                "Sí, nena, dale.",
                "La nena perdió la tarea.",
            ),
            ("en_h2", "bet", "Bet, run it.", "I bet my chain."),
            ("en_h2", "bet", "Bet!", "I lost the bet."),
            (
                "en_h2",
                "locked in",
                "We locked in tonight.",
                "The keys are locked in the car.",
            ),
            (
                "en_h2",
                "locked in",
                "Locked in.",
                "The bracket is locked in place.",
            ),
            (
                "en_h3",
                "lush",
                "Run it again. Lush.",
                "That was Nova Lush.",
            ),
            (
                "en_h3",
                "so lush",
                "That's so lush.",
                "Nova Lush flips this one.",
            ),
        ] {
            assert_eq!(vetoed_phrases(host, retired), [phrase], "{retired}");
            assert!(vetoed_phrases(host, literal).is_empty(), "{literal}");
        }
    }

    #[test]
    fn vetoes_skip_paired_title_quotes() {
        for title in ["«B. Fam»", "“B. Fam”", "\"B. Fam\""] {
            assert!(vetoed_phrases("en_h1", &format!("That was {title}.")).is_empty());
            assert_eq!(
                vetoed_phrases("en_h1", &format!("That was {title}, fam.")),
                ["fam"]
            );
        }
        assert_eq!(vetoed_phrases("en_h1", "That was «B. Fam."), ["fam"]);
        assert!(vetoed_phrases("en_h1", "What «It» do?").is_empty());
        assert!(vetoed_phrases("es_h2", "¿Viste «El Padrino»?").is_empty());
    }
}
