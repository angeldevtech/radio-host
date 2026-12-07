# Storage (v1, draft)

| What | Where | Lifetime |
| --- | --- | --- |
| Code, specs, `content/` text | Private GitHub repo | Forever |
| Persona reference WAVs | `content/personas/*.ref.wav` (the only audio in git, ≤ 2 MB each) | While the persona exists |
| Rendered clips | R2 `clips/<sha256>.ogg` (private bucket) | While referenced, plus a 30-day reservation for removed tracks |
| Render cache (local) | `out/cache/index.json`, Ogg Opus files and source WAVs | Local; wiping it costs a new synthesis |
| Library, plays, catalog state | D1 | Library rows of removed tracks: 30 days after removal; plays: forever (small) |
| Temporary uploads | R2 `tmp/` | Lifecycle rule: 1 day |

## Keys

- **render_key** is the lowercase BLAKE3 hex digest of the compact UTF-8 JSON
  array `[script, persona, engine, voice_ref_hash]`. Script is normalized
  text, or an ordered array of `[persona, normalized_text]` pairs for
  dialogue. Normalization trims and folds whitespace while preserving case,
  punctuation and delivery tags. The persona field is null for dialogue.
  The renderer supplies the engine ID and reference hash. For dialogue the
  renderer supplies a combined hash of the references in turn order. The
  same key can reuse an existing clip.
- **clip id** = `sha256` of the final `.ogg` bytes. It is what the phone
  verifies.
- Published `segment → clip` mappings are stored in the D1 `clip_refs` table.

## Local render cache

`radio render` writes each final Ogg Opus before publishing its entry in
`out/cache/index.json`. The index is a JSON object keyed by segment ID.
`clip_path` is relative to the cache directory, with no parent traversal.
`sha256` is the lowercase hex digest without a prefix. `bytes` is the exact
file size and `duration_ms` is the positive rendered duration in milliseconds.
Loudness and true peak are numeric measurements. A mapping last rendered
from draft content carries `draft: true`. Missing `draft` defaults to false.
Packaging reads the current content status, which can change after render.
`qc_passed: true` records that the decoded clip passed inline audio QC at
render time. Missing `qc_passed` defaults to false. The batch bundle uses the
latest QC report to match each published ID and digest to a passing result.

```json
{
  "seg_00000000000000000000000001": {
    "render_key": "<blake3 hex>",
    "clip_path": "clips/<sha256 hex>.ogg",
    "duration_ms": 8120,
    "bytes": 34012,
    "sha256": "<sha256 hex>",
    "engine": "moss-tts-p3",
    "source_key": "<blake3 hex>",
    "pipeline_version": 3,
    "loudness_lufs": -16.0,
    "true_peak_dbtp": -1.0,
    "draft": true,
    "qc_passed": true
  }
}
```

`source_key` identifies the synthesized audio, kept as
`sources/<source_key>.wav` (24 kHz mono float). It is the render key computed
with the first pipeline's engine ID (`...-p1`), so post-processing changes do not
change it. `pipeline_version` is the post-processing that made the clip. Entries
without these two fields are from version 1, and their `render_key` is their
source key. `radio retouch` rewrites `engine`, the clip fields and these two, but
keeps `render_key`, which the next `radio render` replaces. The first retouch
saves the old index as `index.pre-retouch.json`.

The MOSS renderer expands station names before hashing and includes the post
pipeline version in its engine ID. For WAV-only conditioning the voice
reference hash is the WAV's SHA-256. For continuation it is the SHA-256 of
compact JSON `[wav_sha256, normalized_transcript]`. For dialogue it is the
SHA-256 of the compact JSON array of those effective hashes in turn order.

The shared index types and key helper are in `radio_core::render_cache`.
`radio package` trusts the segment-to-render mapping in the index and
verifies the clip size and digest before publishing. Run the renderer
after editing scripts or voices to update that mapping.

## GC

`radio gc` (or a Worker cron) deletes `clips/<hash>` only when no active
segment references it, its reservation has expired, and the last catalog
revision that listed it is older than 24 h (grace period for in-flight
downloads). Deletion is serialized with publishing. If a purged hash is
needed again, it is re-rendered (from the cache, or synthesized again), then
re-uploaded before it goes into a catalog.
