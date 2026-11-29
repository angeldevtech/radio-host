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
    key.strip_prefix("meta-v1:").is_some_and(is_digest)
}

fn is_digest(hash: &str) -> bool {
    hash.len() == 64
        && hash
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

pub(crate) fn is_provisional_key(key: &str) -> bool {
    key.strip_prefix("yt-v1:").is_some_and(is_youtube_id)
        || key.strip_prefix("file-v1:").is_some_and(is_digest)
}

pub fn is_youtube_id(id: &str) -> bool {
    id.len() == 11
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}

pub fn provisional_key(youtube_id: Option<&str>, filename_title: &str, duration_ms: u64) -> String {
    if let Some(id) = youtube_id {
        return format!("yt-v1:{id}");
    }
    let seconds = duration_ms / 1000 + u64::from(duration_ms % 1000 >= 500);
    let json = serde_json::to_vec(&(normalize(filename_title), seconds))
        .expect("a string and integer always serialize");
    format!("file-v1:{:x}", Sha256::digest(json))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provisional_keys_prefer_video_ids_and_hash_normalized_title_with_rounded_seconds() {
        assert_eq!(
            provisional_key(Some("abcDEF23456"), "Unused", 0),
            "yt-v1:abcDEF23456"
        );
        assert_eq!(
            provisional_key(None, "  Ｐaper MOON ", 2500),
            format!("file-v1:{:x}", Sha256::digest(br#"["paper moon",3]"#))
        );
        assert_eq!(
            provisional_key(None, "Paper Moon", 2500),
            provisional_key(None, "Paper Moon", 3499)
        );
        assert_ne!(
            provisional_key(None, "Paper Moon", 2500),
            provisional_key(None, "Paper Moon", 2499)
        );
    }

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
