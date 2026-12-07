# Routine: news

Goal: short news **briefs** (teasers the owner may research later), read by
a host of the station that airs the brief. Read that host's persona sheet.

Inputs: `content/station/news-interests.json` (topics, include/exclude,
timezone, budget, optional feeds) and the artists in `content/coverage.json`.

## Relevance comes first: zero is a valid result

The owner prefers **0 or 1 relevant briefs over many weak ones**. For every
candidate, ask: "Would the owner stop the music and look this up?" If not,
drop it. Most days should produce 0–2 briefs. Never write a brief just to
reach a number. If nothing qualifies, open no PR. Write only a one-line run
summary.

Hard caps: `budget.max_per_day` and `budget.max_per_week` (count
`content/news/` for the last 7 days).

## Steps

1. For each topic, search the web for the last 24 h (72 h for album or
   festival announcements). Check `feeds` first if any are listed.
   For `library-artists`, look up only artists present in coverage.json.
2. Apply each topic's `include`/`exclude`. Deduplicate by canonical URL and by
   same event. Skip stories told in the last 7 days unless there is a real
   update (then `supersedes`).
3. Write each brief in your own words: **at most 350 characters**, one or two
   sentences, what happened and the key detail (date, version, stage), naming
   the outlet. Keep the facts neutral while using the host's delivery style.
   Record the source URL and check date with each fact.
4. **Times:** convert event times to `timezone` and say them with
   `time_label` ("a las 9 p. m., hora UTC"). Write dates as spoken words,
   not ambiguous numbers.
5. **Expiry:** `expires_at` is the end of the event for festivals or streams.
   Otherwise publication + 48 h (72 h for album releases). `max_plays: 3`.
6. **Station:** `es` by default (es-419). Use `en` for topics marked `en`, or
   with `auto`, when the artist or story is mainly English-language. A story
   goes to one station only.
7. Optional: one `bit` linking a light story to music, from a host.

File: `content/news/<station>/<yyyy>/<mm>/<yyyymmdd>.json`.

## Reference examples

Two expired briefs from November 2026 show the expected length, structure
and host voice: `content/news/es/2026/11/`. Match their shape (one hook,
what happened, the key detail, where to find it, a short host aside), not
their topics. A host aside is a reaction from the host; it never puts words
or feelings in a real person's mouth.
