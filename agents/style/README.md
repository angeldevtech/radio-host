# What a writer reads

Every routine or agent that writes radio text (`trivia`, `generic-pack`,
`news`, `refresh`) builds its prompt from these inputs, in this order. Later
layers are more specific and win when they disagree with earlier ones.

| Layer | File | What it holds | Who changes it |
| --- | --- | --- | --- |
| 1. Project rules | `AGENTS.md`, `docs/specs/content-schema.md` | Hard rules: sources, length limits, delivery tags, coverage minimums, no voice clones. | Orchestrator |
| 2. General host rules | [`host-rules.md`](host-rules.md) | How every host talks on air: spoken not written, coherent jokes, vibe matching, name rules, repetition caps. | Orchestrator, from owner reviews |
| 3. Owner preferences | [`owner-preferences.md`](owner-preferences.md) | What the owner liked and rejected, with examples. The fastest way to learn his taste. | Orchestrator, after each review |
| 4. Station | `content/station/<station>/station.json` | Language, slogans, frequency hints. | Generic-pack routine, owner |
| 5. Host profile | `agents/hosts/<persona>.md` + `content/personas/<persona>.json` | One host's baseline: alias, real-artist vibe being channeled, verified lexicon with sources, rhythm, signature phrases, do and don't. The JSON is the compact machine version (lexicon, catchphrases, voice); the Markdown is the full speech bible. | Orchestrator, from research and reviews |
| 6. Song data | `content/coverage.json` (from `library/*.json`) | Track key, artists, title, album, year, genres, languages, energy (1–5), moods. Use energy and moods to match the line to the song's real vibe. | `radio ingest` |
| 7. Song facts | Web research at write time | Sourced facts with `checked_at`. | The routine |

Research behind layers 2–5 lives in `docs/research/tone-voices.md`. Review
sheets the owner marks live in `docs/review/`.

When an owner review changes taste, update layer 3 (and layer 2 or 5 if the
rule is general or host specific) in the same branch as the content fix, so
the next scheduled run already knows it.
