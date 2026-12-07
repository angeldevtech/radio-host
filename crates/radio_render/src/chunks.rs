/// Prefer sentence boundaries, then whitespace and finally Unicode character
/// boundaries. A guillemet quote is indivisible even if it exceeds the budget.
pub(crate) fn split(line: &str, max_chars: usize) -> Vec<&str> {
    let mut chunks = Vec::new();
    let mut rest = line.trim();
    while !rest.is_empty() {
        let end = split_at(rest, max_chars);
        let (chunk, remaining) = rest.split_at(end);
        chunks.push(chunk.trim_end());
        rest = remaining.trim_start();
    }
    chunks
}

fn split_at(text: &str, max_chars: usize) -> usize {
    let mut depth = 0_usize;
    let mut sentence_end = false;
    let mut sentence = None;
    let mut word = None;
    let mut character = None;
    for (count, (offset, ch)) in text.char_indices().enumerate() {
        if depth == 0 && offset != 0 {
            if count > max_chars {
                if let Some(end) = sentence.or(word).or(character) {
                    return end;
                }
                // When the chunk starts with an oversized quote, keep any
                // closing punctuation with the quote.
                if !matches!(ch, '.' | '!' | '?' | '…' | ',' | ':' | ';' | ')' | ']') {
                    return offset;
                }
            } else {
                character = Some(offset);
                if ch.is_whitespace() {
                    word = Some(offset);
                    if sentence_end {
                        sentence = Some(offset);
                    }
                }
            }
        }
        match ch {
            '«' => depth += 1,
            '»' => depth = depth.saturating_sub(1),
            _ => {}
        }
        match ch {
            '.' | '!' | '?' | '…' => sentence_end = true,
            '»' | '”' | '’' | '"' | ')' | ']' => {}
            _ => sentence_end = false,
        }
    }
    if text.chars().count() > max_chars {
        sentence.or(word).or(character).unwrap_or(text.len())
    } else {
        text.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_fragments_at_sentence_boundaries() {
        let line = "Ranked. Three, wedding dress. Not hers. Two, a pole.";
        assert_eq!(
            split(line, 32),
            ["Ranked. Three, wedding dress.", "Not hers. Two, a pole."]
        );
    }

    #[test]
    fn preserves_nested_and_over_budget_quotes() {
        let quote = "«First. «Still inside.» Third!»";
        let line = format!("Lead in. {quote} Next.");
        assert_eq!(split(&line, 12), ["Lead in.", quote, "Next."]);
        assert_eq!(
            split("«Still inside.»! Next.", 8),
            ["«Still inside.»!", "Next."]
        );
        assert_eq!(
            split(&line, 40),
            [format!("Lead in. {quote}"), "Next.".to_owned()]
        );
    }

    #[test]
    fn falls_back_to_words_and_unicode_chars_for_a_long_sentence() {
        let line = "Everything inside the booth went sideways all at once";
        let chunks = split(line, 18);
        assert_eq!(chunks.join(" "), line);
        assert!(chunks.iter().all(|chunk| chunk.chars().count() <= 18));
        assert_eq!(split("áéíóú", 2), ["áé", "íó", "ú"]);
    }
}
