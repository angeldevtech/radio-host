# Routine: trivia

Goal: give songs in `content/coverage.json` with `missing > 0` at least 3
approved-quality lines (trivia, intro, outro) from the station's hosts.

Run `radio ingest` to refresh coverage from merged identity overrides
(see `identify.md`) and tags. Use only entries in `coverage.tracks` with a
`meta-v1` key. Leave provisional entries in `needs_identity` for the
identity routine.

Per run: at most **25 tracks**, oldest `added_at` first. Skip tracks marked
`skip` or with `match: ambiguous`.

For each track:

1. Identify the recording: MusicBrainz (≤1 req/s, descriptive User-Agent,
   no personal data) by recording MBID, else artist + title (+ album, duration).
   If unsure, report the track as `match: ambiguous` in your summary and move on.
2. Collect 2–4 **verifiable** facts from Wikidata/Wikipedia, MusicBrainz
   relations, or reputable press (release, recording, chart, award, sample,
   cover, collaboration, film/TV use, anecdote). Record the URL for each one.
   Mark awards, charts and "latest" claims `volatile: true`.
3. For **each eligible station** (`es` in es-419, `en` in en-US), write
   segments in that station's host voices (`content/personas/*.json` with a
   matching `station`): at least 2 `trivia` (different facts) and 1 `intro`
   or `outro`. Research once and reuse the facts for both stations, but write
   each line natively in its language. Keep to the length limits. One fact per trivia line. Add
   humor in the persona's style, but the fact itself must stay accurate.
4. Without good facts, write only `intro`/`outro` lines that need none (mood,
   genre, era), with `facts: []`, and leave the track as missing trivia.

Never invent facts, quote more than a few words of lyrics, or say anything
defamatory. `confidence: high` only when the source states the fact
directly.

Summary in the PR body: tracks done, tracks skipped and why, sources used.
