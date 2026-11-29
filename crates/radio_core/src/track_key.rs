use caseless::Caseless;
use sha2::{Digest, Sha256};
use unicode_normalization::UnicodeNormalization;

/// NFKC, full default (non-Turkic) case folding, and Unicode whitespace folding.
pub(crate) fn normalize(text: &str) -> String {
    let folded: String = text.nfkc().default_case_fold().collect();
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn track_key(artists: &[impl AsRef<str>], title: &str) -> String {
    let artists: Vec<_> = artists
        .iter()
        .map(|artist| normalize(artist.as_ref()))
        .collect();
    let json = serde_json::to_vec(&(artists, normalize(title)))
        .expect("a tuple of strings always serializes");
    format!("meta-v1:{:x}", Sha256::digest(json))
}

pub(crate) fn is_track_key(key: &str) -> bool {
    key.strip_prefix("meta-v1:").is_some_and(|hash| {
        hash.len() == 64
            && hash
                .bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_compatibility_case_and_whitespace() {
        assert_eq!(
            track_key(
                &["  Ｓtraße\tRecords ", "Beyonce\u{301}"],
                "  A\u{a0}\tSong "
            ),
            track_key(&["STRASSE records", "Beyoncé"], "a song"),
        );
        assert_eq!(normalize("Σ σ ς"), "σ σ σ");
    }

    #[test]
    fn preserves_accents_artist_order_and_version() {
        let key = track_key(&["Beyoncé", "JAY-Z"], "Song");
        assert_ne!(key, track_key(&["Beyonce", "JAY-Z"], "Song"));
        assert_ne!(key, track_key(&["JAY-Z", "Beyoncé"], "Song"));
        assert_ne!(key, track_key(&["Beyoncé", "JAY-Z"], "Song (Live)"));
    }

    #[test]
    fn hashes_the_compact_utf8_json_array() {
        let bytes = r#"[["beyoncé","jay-z"],"a song"]"#;
        assert_eq!(
            track_key(&["Beyoncé", "JAY-Z"], "A Song"),
            format!("meta-v1:{:x}", Sha256::digest(bytes)),
        );
    }
}
