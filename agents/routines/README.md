# Routines

Prompts for scheduled AI tasks (Claude Code cloud scheduled tasks, Codex cloud,
or GitHub Actions calling an agent). Each run:

1. Clones the repo and checks out `develop`. Creates `content/<routine>-<yyyymmdd>`.
2. Reads `AGENTS.md`, `docs/specs/content-schema.md`, the routine file,
   `content/coverage.json`, and the writer inputs listed in
   [`agents/style/README.md`](../style/README.md): general host rules, owner
   preferences, and the profile of every host it writes for
   (`agents/hosts/<persona>.md` + `content/personas/<persona>.json`).
3. Writes **only** under `content/`, within the per-run caps.
4. Runs `radio validate content/` (once R1 exists) and fixes what it reports.
5. Commits (`content(<routine>): <n> segments for <n> tracks`), pushes, opens a PR.
   Never merges, never renders audio, never edits code or prompts.

| Routine | Schedule | Writes |
| --- | --- | --- |
| `identify.md` | weekly during the backlog, then when new songs arrive | `content/identity/**` |
| `trivia.md` | daily, off the hour, uses resolved keys from ingest | `content/songs/**` |
| `news.md` | daily, early morning local time | `content/news/**` |
| `refresh.md` | weekly | `content/songs/**` (superseding stale facts) |
| `generic-pack.md` | on demand | `content/generic/**`, `content/station/**` |
| `station-baseline.md` | on demand, one chunk per station per run | `content/generic/<station>/**` |
