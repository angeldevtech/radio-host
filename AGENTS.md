# Instructions for agents working in radio

Radio is the content maker for Sentio's "radio" mode. It turns the owner's
library metadata into DJ segments (script text and TTS clips): song trivia,
intros and back-announces, personalized news, station IDs and random bits. The
phone syncs them and plays them offline between songs. Playback rules live in
Sentio (`..\sentio-native`), not here.

| Folder | What | Language |
| --- | --- | --- |
| `crates/radio_core` | Domain model: tracks, track keys, segments, personas, manifests, retention rules, delta computation. No I/O. | Rust |
| `crates/radio_cli` | `radio` binary: `ingest`, `plan`, `validate`, `render`, `package`, `gc`, `sync-serve`. | Rust |
| `crates/radio_render` | TTS engines (Qwen3-TTS on GPU or quantized CPU, optional paid TTS API) and audio post-processing (loudness, Opus). | Rust (+ Python worker) |
| `crates/radio_sync` | Sync protocol: library upload, delta download, heard-count reports. | Rust |
| `crates/radio_studio` | Desktop studio (gpui) to browse, listen to, approve and edit segments and personas. | Rust, gpui |
| `content/` | **Text only**, in git: personas, generic clips, per-song trivia, news, station IDs. | JSON / Markdown |
| `agents/routines/` | Prompts for scheduled AI tasks that write into `content/`. | Markdown |
| `agents/style/`, `agents/hosts/` | Writer inputs: general host rules, owner preferences, and one speech profile per host (see `agents/style/README.md`). | Markdown |
| `workers/` | Python TTS worker adapter (Qwen3-TTS, reused from `..\voices`). | Python |
| `library/` | Library manifests uploaded by each device (`library/<library_id>.json`). The public repo ships a 50-song sample. | JSON |
| `docs/specs/` | Formats and protocols. Change the spec in the same commit as the code. | |
| `docs/research/` | Research notes behind the decisions in `docs/PLAN.md`. | |

Read `docs/WORKFLOW.md` (branches, worktrees, checks) and `docs/PLAN.md`
(architecture, phases) before starting. `docs/STATUS.md` says what is done and
what is next.

## Rules

1. **One task = one branch = one worktree**, cut from `develop`:
   `git worktree add ../radio-worktrees/<slug> -b <type>/<slug> develop`.
   Types: `feat/`, `fix/`, `perf/`, `docs/`, `chore/`, `content/`. The main
   checkout stays on `develop` and is used only for merging.
2. **CLI first, headless.** Every pipeline step (ingest, validate, plan,
   render, package, gc, sync) is a `radio` subcommand that runs without a
   display, takes flags or config files, has a `--json` output mode and uses
   meaningful exit codes. Scheduled agents in cloud VMs use only the CLI. The
   gpui studio is an optional front end over the same library calls, with no
   logic of its own.
3. **Logic goes in `radio_core`.** The CLI, studio and sync crates are thin
   wrappers around it. The Sentio phone app will reuse `radio_core` (UniFFI) to
   read bundles and choose segments, so `radio_core` stays free of
   heavy dependencies and I/O.
4. **Text in git, audio out of git.** Never commit `.wav`, `.ogg` or `.opus`
   files. Audio is rendered from text, named by content hash and uploaded to
   object storage (`docs/specs/storage.md`). The only exception is a persona
   voice reference (`content/personas/<id>.ref.wav`, at most 2 MB).
5. **Content agents write only under `content/`**, following
   `docs/specs/content-schema.md`, and must pass `radio validate` before
   committing. They never edit code, specs or other agents' prompts.
6. **Facts need a source.** Every trivia or news item carries `sources` (URL)
   and `checked_at`. Content that is not verified is marked
   `"confidence": "low"` and is not rendered. Write nothing defamatory or made
   up about real people. Comedic references to public figures are allowed.
7. **Commits:** conventional, one-line subject (`feat(core): ...`,
   `content(trivia): ...`), optional body of at most a few lines.
8. **Merges** into `develop` with `git merge --no-ff -m "merge: <branch> into develop"`.
   Only the orchestrator merges. Agents commit on their branch and report.
9. **Verify before reporting.** Run the checks in `docs/WORKFLOW.md` for what
   you touched. Say what you ran and what it returned.
10. **No migrations for now.** Formats are at version 1 and may change in place.
11. **Repo visibility:** the repo is public (`radio-host`). It ships a
    50-song sample library. Never commit secrets, personal data or real
    device manifests.

## Owner decisions (requirements; do not re-ask)

- Style: GTA-like station. Music plus DJ chatter, trivia, news and random,
  funny bits. Not every gap between songs has talk; frequency is decided by
  Sentio's playback logic.
- Each station has exactly three recurring hosts. The hosts also read the news.
  For private use, their aliases can channel a real artist's public on-air vibe.
  Host voices are cloned from reference recordings the owner supplies
  (`out/voice-refs/`, outside git).
  - `es`: a satirical Puerto Rican urbano commentator leads, joined by a man
    with Argentine trap flow and a woman with a playful, flirtatious Puerto Rican style.
  - `en`: a laid-back West Coast OG leads, joined by a Houston-trap side voice
    and a shy but sassy UK alt-pop woman who gets embarrassed by the other two
    and joins in anyway.
  - Reference people the audience is likely to recognize or who are relevant
    to the segment.
- Per eligible station, each song needs at least four approved, non-low
  segments (an intro, an outro, release trivia, and trivia with a different
  fact). Write up to 15 when there is enough to say.
- Generic fallback clips ("up next...", station IDs, transitions) ship inside
  the app, so radio works fully offline and for songs with no trivia.
- Generation is ahead of time, not live: scheduled AI tasks write text; a
  renderer produces audio; the phone downloads deltas with a "Sync radio"
  button that also uploads the current library.
- Retention: text history is kept forever. News audio is deletable after it
  has been heard at least 3 times (or when stale). Audio for songs removed from
  the library is kept 30 days, then deleted. The repo must not grow without
  bounds.
- Trivia can change over time (for example a later Grammy win): song facts have
  `checked_at` and are refreshed periodically.
- Two stations to start: one in Spanish (codename `es`) and one in English
  (codename `en`). Names (owner, 2026-12-06), with each host's private
  writing reference:
  - `es` is **Sobredosis FM**: `es_h1` Fogón (Bad Bunny), `es_h2` Zero
    (Duki), `es_h3` Bambú (Young Miko).
  - `en` is **Overdrive FM**: `en_h1` Mr. Smooth (Snoop Dogg), `en_h2` Astro
    (Travis Scott), `en_h3` Cherry (PinkPantheress).
  Code and file names keep the codenames and persona ids. Scripts may say the
  station and host names, and slogans can play on them.
- News: about 30 items a week at most, across interests. Each one is a short
  brief, a teaser the owner may research later. Not a full article. Relevance
  over volume: 0 or 1 relevant briefs beat many weak ones, and a day with no
  news is fine. Interests: `content/station/news-interests.json`. Event times
  use the time zone in that file.
- Library growth: at most about 50 new songs a month.
- The owner's final library is Ogg Opus produced and tagged by SHINO
  (`..\shino`, read-only for us) into `..\..\Music\Library`
  (`Playlist NNN` folders, file names `Artist - Title [youtube_id].opus`).
  `..\..\Music\Playlists` (1,050 untagged `.m4a`) is the legacy copy and is
  not indexed for now. **Demo scope: only `..\..\Music\Library\Playlist 001`
  (50 `.opus`; 16 tagged today, the rest still to be tagged by SHINO).** Do
  not scale to the whole catalog until the owner approves the demo. Read music
  folders only; never write there. A song can appear in several playlists:
  dedupe by track key.
- Git remote: `https://github.com/angeldevtech/radio-host.git` (public;
  there is no `gh` CLI in the owner's setup).
- ElevenLabs sounds better than Qwen in expression (laughs, whispers); the
  owner tested both.
- Voice quality comes first: hosts and news must sound lively and natural
  (ElevenLabs-level is the bar). A cheaper robotic voice is not acceptable,
  even for news. Rendering may be slow: a daily delta has up to 24 h.
- Low resource use: Rust tooling. The CLI is the primary interface (agents in
  cloud VMs run the pipeline headless); the desktop UI with gpui is optional and
  built on the same calls.
- TTS reference: Qwen3-TTS through `..\voices`. Do not edit
  that project; reuse its workers. A paid TTS service (for example ElevenLabs)
  is an acceptable alternative if its quality is better.
- Schedulers: the owner turns scheduled tasks on and off in the Claude Code
  and Codex UIs (one at a time), using the 20 USD subscriptions, not paid API
  keys.

The orchestrator (the chat that plans, delegates and merges) follows
`docs/ORCHESTRATOR.md`. Task agents do not need it.
