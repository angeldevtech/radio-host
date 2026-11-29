# Storage (v1, draft)

| What | Where | Lifetime |
| --- | --- | --- |
| Code, specs, `content/` text | Private GitHub repo | Forever |
| Persona reference WAVs | `content/personas/*.ref.wav` (the only audio in git, ≤ 2 MB each) | While the persona exists |
| Rendered clips | R2 `clips/<sha256>.ogg` (private bucket) | While referenced, plus a 30-day reservation for removed tracks |
| Render cache (local) | `out/cache/<render_key>.wav` + SQLite `out/radio.db` | Local; can be wiped |
| Library, plays, catalog state | D1 | Library rows of removed tracks: 30 days after removal; plays: forever (small) |
| Temporary uploads | R2 `tmp/` | Lifecycle rule: 1 day |

## Keys

- **render_key** = `blake3(canonical_json{text_normalized, persona_voice, engine, model, model_sha, params, pipeline_version})`.
  If the same key was already rendered, the clip is reused.
- **clip id** = `sha256` of the final `.ogg` bytes. It is what the phone
  verifies.
- `segment → clip` is stored in `out/radio.db` and in the D1 `clip_refs` table.

## GC

`radio gc` (or a Worker cron) deletes `clips/<hash>` only when no active
segment references it, its reservation has expired, and the last catalog
revision that listed it is older than 24 h (grace period for in-flight
downloads). Deletion is serialized with publishing. If a purged hash is
needed again, it is re-rendered (from the cache, or synthesized again), then
re-uploaded before it goes into a catalog.
