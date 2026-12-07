use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::model::Turn;

/// The JSON object stored at `out/cache/index.json`, keyed by segment ID.
pub type RenderCacheIndex = BTreeMap<String, RenderCacheEntry>;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RenderCacheEntry {
    pub render_key: String,
    pub clip_path: PathBuf,
    pub duration_ms: u64,
    pub bytes: u64,
    /// Lowercase hex SHA-256 of the final Ogg bytes, without a prefix.
    pub sha256: String,
    pub engine: String,
    /// Key of the synthesized audio, independent of post-processing. Absent in
    /// entries written before pipeline version 2, where it equals `render_key`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_key: Option<String>,
    /// Post-processing pipeline that produced the clip. Absent means 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pipeline_version: Option<u32>,
    pub loudness_lufs: f64,
    pub true_peak_dbtp: f64,
    /// Whether the segment was a draft when this cache mapping was last rendered.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub draft: bool,
    /// The decoded render passed the current inline checks before publication.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub qc_passed: bool,
}

impl RenderCacheEntry {
    pub fn source_key(&self) -> &str {
        self.source_key.as_deref().unwrap_or(&self.render_key)
    }

    /// Resolve the index path against the cache root. Reject rooted paths and traversal.
    pub fn clip_file(&self, root: &Path) -> Option<PathBuf> {
        let mut components = self.clip_path.components().peekable();
        (components.peek().is_some() && components.all(|part| matches!(part, Component::Normal(_))))
            .then(|| root.join(&self.clip_path))
    }

    /// Return the actual digest when the bytes match the index.
    pub fn verify_clip(&self, audio: &[u8]) -> Option<String> {
        if audio.is_empty() || audio.len() as u64 != self.bytes || self.duration_ms == 0 {
            return None;
        }
        let hash = format!("{:x}", Sha256::digest(audio));
        (hash == self.sha256).then_some(hash)
    }
}

/// Hash compact JSON for [script, persona, engine, voice_ref_hash].
/// Dialogue uses ordered [persona, text] pairs as its script and no single persona.
/// Preserve case, punctuation and delivery tags, and fold whitespace in each line.
pub fn render_key(
    text: &str,
    turns: Option<&[Turn]>,
    persona: Option<&str>,
    engine: &str,
    voice_ref_hash: &str,
) -> String {
    fn normalize(text: &str) -> String {
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    let (script, persona) = if let Some(turns) = turns {
        let pairs: Vec<_> = turns
            .iter()
            .map(|turn| (&turn.persona, normalize(&turn.text)))
            .collect();
        (serde_json::json!(pairs), None)
    } else {
        (serde_json::json!(normalize(text)), persona)
    };
    let input = serde_json::to_vec(&(script, persona, engine, voice_ref_hash))
        .expect("the render key input only contains strings, arrays, and null");
    blake3::hash(&input).to_hex().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialogue_keys_use_ordered_turns_and_preserve_delivery_tags() {
        let turns = [
            Turn {
                persona: "es_h1".into(),
                text: "  [laughs]   ¡Ya!\n".into(),
            },
            Turn {
                persona: "es_h2".into(),
                text: "Sí.".into(),
            },
        ];
        let expected = r#"[[["es_h1","[laughs] ¡Ya!"],["es_h2","Sí."]],null,"moss","refs"]"#;
        assert_eq!(
            render_key("", Some(&turns), None, "moss", "refs"),
            blake3::hash(expected.as_bytes()).to_hex().as_str(),
        );
    }
}
