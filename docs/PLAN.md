# Plan

Last updated: 2026-11-29. Research behind each decision: `docs/research/`
(`prior-art.md`, `infra.md`, `rust-stack.md`, `integration-notes.md`).

## 1. What we build

A **content maker** for Sentio's radio mode. It is not a player and not a live
stream. It produces **segments**: short DJ lines with their text, sources and
rendered audio. Each segment is tied to a song, a pair of songs, a news item
or a generic slot. The phone downloads them by delta and Sentio's scheduler
decides when to play them.

No ready-made project fits (prior-art §1). We borrow from:

| From | What we take |
| --- | --- |
| RadioClyde | Separate stages: research → validated script → TTS with cache. |
| AI Radio (Music Assistant) | Batch-generated clips placed between tracks of a local library. |
| AzuraCast / Liquidsoap | Rotation rules, per-type frequency caps, play history, talk-over-intro timing. |
| Podcastfy | Two-host dialogue prompts and persona sheets. |

What we avoid: baking long shows with the music in them (prevents skipping and
reordering), and generating voice during playback.

### Stations

Two stations to start. Code uses the codenames; on air they are Sobredosis FM
(`es`) and Overdrive FM (`en`):

| Station | Lang | Hosts |
| --- | --- | --- |
| `es` | es-419 | `es_h1` Fogón, `es_h2` Zero, `es_h3` Bambú |
| `en` | en-US | `en_h1` Mr. Smooth, `en_h2` Astro, `en_h3` Cherry |

Every segment belongs to one station. All three hosts can read news for their
station. The whole library is eligible on both stations by default, so each
track needs four approved, non-low segments **per station** (an intro, an
outro, release trivia, and trivia with a different fact). The soft maximum is
15 per track and station.
`station.json` can restrict eligibility (for example `en` only for English
songs) if the volume or the cost is too high.

### How much talk this is

The initial catalog (3,000 tracks × 4 lines × about 8 s) is about 27 h of
audio per station. That is a **bank** of distinct lines, like the commentary
banks of a football game, not a continuous show. With one talk break every 3–5
songs, a given track's line comes up only when that track plays and the
scheduler picks talk, so the same line is rarely heard twice.

The steady state is small. The owner adds **at most about 50 songs a month**,
and news is 0–30 briefs a week (often fewer, because relevance comes first):

| Monthly volume (both stations) | Audio | Characters |
| --- | --- | --- |
| 50 songs × 4 lines × 2 stations | about 53 min | about 48k |
| News, ≤130 briefs | ≤ about 30 min | ≤ about 33k |
| **Total at four lines per song per station** | **up to about 83 min** | **up to about 81k** |
| Initial backlog at four lines (3,000 songs, once) | about 53 h | about 2.9 M |

## 2. Architecture

```
 phone (Sentio)                  cloud                                  home PC (GPU)
 ──────────────                  ─────                                  ─────────────
 [Sync radio] ──library delta──▶ Worker ─▶ D1 (library, plays, catalog)
              ◀─catalog + ETag── Worker ◀─ catalog builder (radio package)
              ◀─clips (hash)──── R2 (private, Ogg Opus by hash) ◀──────── radio render (Qwen3-TTS)
              ──plays report───▶ Worker                                     ▲
                                                                            │ approved scripts
 scheduled AI routines ──PR──▶ GitHub private repo: content/ (text only) ───┘
 (Claude Code / Codex, CLI only)        ▲ radio validate (CI)
                                        └─ steady-state render (cloud CPU or paid TTS; to be decided in R2)
```

### Stages

1. **Ingest.** `radio ingest <manifest.json>` reads the library manifest
   (`docs/specs/library-manifest.md`), computes track keys and writes
   `content/coverage.json`. That file lists what each track has and what it is
   missing (intro, outro, release trivia, distinct trivia), so routines know
   what to work on.
2. **Write (AI routines).** The prompts in `agents/routines/` research and write
   segments as JSON under `content/` (`docs/specs/content-schema.md`). They
   work in batches with caps per run. Output is text only.
3. **Validate.** `radio validate` checks the schema, required sources, length
   limits per kind, persona names, duplicate text and that facts are not
   expired. It runs in CI on every content PR.
4. **Render.** `radio render` takes approved segments that have no clip, builds
   a render key `blake3(normalized text, voice id, engine + model version,
   params)`, and skips keys it has already rendered. It synthesizes WAV
   through a pluggable engine (Qwen3-TTS worker on GPU or CPU, or a paid TTS
   API such as ElevenLabs), then resamples to 48 kHz, normalizes loudness and
   encodes Ogg Opus mono. The clip ID is the SHA-256 of the final bytes.
5. **Package.** `radio package` builds the **catalog**, the list of active
   segments with clip hash, duration, kind, targets, persona, expiry and play
   cap. It applies retention (§4), uploads missing clips to R2 and publishes the
   catalog revision.
6. **Sync.** The phone uploads its library delta and play counts, then GETs
   the catalog with `If-None-Match`. It downloads missing hashes and checks
   them. It deletes clips that are no longer listed. Expired news is hidden
   locally even when offline (`docs/specs/sync-protocol.md`).
7. **Play (Sentio, later).** Sentio reads the local catalog through
   `radio_core` and picks a segment for each gap between tracks. If a song has
   no segment, it uses the generic pack that ships in the app.

### Why this split

- **CLI first.** Every stage is a `radio` subcommand, so a scheduled agent in
  a cloud VM runs the whole pipeline headless (`radio ingest`, `radio
  validate`, `radio render`, `radio package`). The gpui studio is an optional
  front end for the owner on the same library calls.
- **Text is written by the AI routines.** Text is cheap, fits in git, can be
  reviewed and diffed, and stays as history forever.
- **Voice quality comes first.** Robotic CPU voices (Piper, Kokoro) are out,
  news included. Candidates are Qwen3-TTS with original voice designs and
  a paid TTS such as ElevenLabs. Render time is not critical: a daily delta has
  up to 24 h.
### Schedulers and render (from `docs/research/schedulers-and-tts.md`)

| Step | Who | Why |
| --- | --- | --- |
| Write text (trivia, news, refresh) | **Claude Code cloud scheduled task** on Pro (the PC can be off). It clones the repo, researches on the web, writes `content/`, runs `radio validate` and opens a PR into `develop`. **Codex** is the alternative the owner can switch to. | Uses the subscription. The prompt lives in `agents/routines/`, so either agent runs the same job. |
| Stable cron fallback | GitHub Actions cron → `anthropics/claude-code-action` with `CLAUDE_CODE_OAUTH_TOKEN` (`claude setup-token`), officially supported on Pro. For Codex: `codex exec` with the ChatGPT login (`auth.json`) in private CI, a documented advanced path. (`openai/codex-action` needs an API key, so not that one.) | Only if a product's scheduler turns out to be unreliable. |
| Validate | Actions on `pull_request` → `develop` (`content/**`): `radio validate`. | Read-only, no secrets. |
| Merge | Auto-merge by CI when validate passes and every new segment is `confidence: high`. Otherwise the PR waits for the owner (studio or GitHub). | The render must run without the owner. |
| Render + publish (steady state) | Actions on `push` to `develop` (`content/**`) run `radio render` with the persona's engine and `radio package` to R2. ElevenLabs rendering runs over HTTP. With Qwen 0.6B quantized on CPU, 83 min of audio at RTF 2–4 takes about 3–6 h a month. | Estimates use four lines per song and station. |
| TTS engine (tentative) | **ElevenLabs Eleven v3/v4 for every persona**. The owner preferred ElevenLabs for expression (laughs, whispers, audio tags). At the planning allowance of 121k credits and one credit per character, about 40k remain in a month with 81k characters of new content. | Confirm with a short A/B in R2 on our own lines. |
| Initial backlog | The 3,000 songs × 4 lines × 2 stations add up to about 2.9 M characters. Options for R2 are **(a)** use remaining monthly credits to cover the songs played most, **(b)** use a higher tier for a large first batch, **(c)** start with one line per song and station (about 0.7 M characters) and build to four, or **(d)** render the backlog with original Qwen voice designs on the home GPU. | The generic pack covers songs without lines from day one. |

Rules that follow:

- **One engine and one voice per persona, by default.** A host keeps the same
  ElevenLabs voice (or the same Qwen reference) in every clip. Option (d)
  above is the only planned exception, and it needs an owner listening check.
- **Expressive tags.** Scripts may use a small set of delivery tags
  (`[laughs]`, `[whispers]`, `[excited]`, `[sighs]`, `[pause]`). The ElevenLabs
  engine passes them through. Engines that do not support them strip them.
  They are listed in `docs/specs/content-schema.md`.
- Secrets live only in GitHub Actions (R2 keys, an optional TTS API key). The
  writing agents need none.
- A push made with `GITHUB_TOKEN` does not trigger other workflows, so
  auto-merge uses a token that does (a fine-grained PAT or a GitHub App).
- Claude Code scheduled tasks push to `claude/...` branches by default. The
  routine prompt asks for `content/<routine>-<date>` with base `develop`.
- Still unverified: Claude Pro's daily run quota (5 a day was announced in
  April 2026), whether Codex's own scheduler can start the cloud VM unattended
  on Plus, and the real CPU RTF on the 2 vCPU runner (measured in R2).

## 3. Content model

Each segment carries `id`, `kind`, `persona`, `lang`, `text`, `targets`,
`sources[]`, `checked_at`, `confidence`, `status`, optional `expires_at` and
`max_plays`, and `tags`. Full schema: `docs/specs/content-schema.md`.

| Kind | Target | Notes |
| --- | --- | --- |
| `intro` | track | Before the song: "Up next, ...". Talk-over-intro later, once the intro length is known. |
| `outro` | track | Back-announce after the song. |
| `trivia` | track | At least two different sourced facts per eligible station, including release trivia. Rotate without replacement. |
| `bridge` | pair of tracks / artist / genre | Links two songs. Optional and rare. |
| `news` | none | Short, dated, with `expires_at` and `max_plays: 3`. |
| `station_id` | generic | "Estás escuchando ...". Ships in the app. |
| `generic` | generic slot (`next_up`, `back_to_music`, `late_night`, `genre:<g>`, `decade:<d>`) | For songs with no trivia. Ships in the app. |
| `bit` | generic | Original jokes and fake ads (clearly parody). GTA-style flavor. |
| `dialogue` | any | Two or three hosts. Stored as ordered turns and rendered as one clip. |

**Personas** are the three hosts per station, stored in `content/personas/`.
Sheets include personality, catchphrases, topics to avoid, pronunciation
hints, and a voice spec. Optional fields record an alias, public on-air style
references for writers, a lexicon, and guidance for in-character opinions.
Use original voice designs for every host.

**Track key:** `meta-v1:<sha256(json([artists normalized], title normalized))>`,
normalized with NFKC, casefold and collapsed spaces, keeping accents and
version text. The recording MBID is used as a preferred alias when present
(integration-notes §manifest). Ambiguous matches fall back to generic content.

**Trivia refresh:** facts have `checked_at`. A refresh routine re-checks facts
older than 180 days, and those in a "volatile" category (awards, chart
records, "latest album") after 30 days. A changed fact gets a new segment, and
the old one is marked `superseded` (kept in history, not rendered).

## 4. Retention (decided by the owner)

| Item | Rule |
| --- | --- |
| Text (all segments) | Forever, in git. If the history ever gets large, archive closed years to a separate private repo. |
| News audio | Leaves the catalog after **≥3 valid plays** (≥90% heard) **or** `expires_at`, whichever comes first. |
| Audio of removed songs | Leaves the catalog when the track is gone from every registered device. The object is kept **30 days** (restored if the song comes back), then purged. |
| Superseded/rejected segments | Leave the catalog right away. The object is purged when no reference is left. |
| Orphan objects | GC deletes a hash only when no active reference and no reservation hold it, with a short grace period for in-flight downloads. |

The repo never holds audio, so it grows only with text (about KBs per song).

## 5. Storage and sync (recommendation, infra §3–4)

- **Private GitHub repo**: code, `content/` (text) and `library/<library_id>.json`
  (the device manifests). The owner allows the manifests in the private repo,
  which lets routines and CI read the library without another service.
- **Cloudflare R2 (private)** for clips. About 250–330 MB for 3,000 tracks × 3
  lines, 200 generic clips and a week of news, inside the free tier.
- **Cloudflare Worker + D1** for: library revisions per device, play counts
  (max per install and segment, so retries are idempotent), catalog
  revision/ETag, retention state, and audio served through the Worker after an
  ownership check. Device tokens are revocable.
- Until R5, a "local mode" can be used: `radio sync-serve` on the home PC over
  LAN or a USB copy, with the same protocol.

## 6. Audio

- Ogg Opus, mono, 48 kHz, **32 kbps VBR** for speech (compare 24 kbps).
  Extension `.ogg`.
- Loudness: integrated speech target **−16 LUFS**, ceiling **−1 dBTP**
  (start here; check against Sentio's music level, R128 gain is stored per
  track). Measured with `ebur128`; two-pass `ffmpeg loudnorm` is the
  reference to compare against.
- Pipeline: WAV 24 kHz (Qwen) → f32 → rubato 48 kHz → measure → gain plus true
  peak limiter → `opus` + `ogg` muxer (RFC 7845: correct pre-skip and granule
  positions).
- Ducking and talk-over belong to Sentio (it needs a third deck and an envelope
  on the music bus; integration-notes). The MVP plays clips **between** songs.

## 7. Stack

| Area | Choice |
| --- | --- |
| Toolchain | Rust stable 1.100.1, edition 2024, resolver 3 |
| Core | `serde`, `serde_json`, `toml`, `blake3`, `sha2`, `unicode-normalization`, `time` |
| CLI | `clap`, `tracing`, `ureq`, `minijinja` (prompt and brief templates), `rusqlite` (local state: render cache, approvals) |
| Render | Qwen3-TTS worker from `voices` (JSONL over stdin, PCM over stdout, adapted from `scripts/benchmark.py`), an HTTP engine for a paid TTS (ElevenLabs or similar), `hound`, `rubato`, `ebur128`, `opus` 0.4 + `ogg` 0.9 |
| Studio | `gpui-kit` 0.11.0 (Longbridge, "gpuikit"), `rodio` 0.23 + `symphonia` + `symphonia-adapter-libopus` for preview |
| Cloud | Cloudflare Worker (Rust `workers-rs` or TS, decided in R5), R2, D1 (free tiers); GitHub Actions (validate, auto-merge, CPU render, package) |
| Sentio side | `radio_core` as a dependency of `sentio_core`, exposed through Sentio's own UniFFI 0.33 boundary |

## 8. Phases

| Phase | Goal | Done when |
| --- | --- | --- |
| **R0** scaffold | Repo, agent docs, specs, routine prompts | This commit. Specs reviewed by the owner. |
| **R1** core + validate | Workspace, `radio_core` types (segment, persona, track key, catalog), `radio validate`, `radio ingest`, fixtures | `cargo test` is green; fixtures and a sample manifest of 20 songs pass; coverage is produced |
| **R2** voices + render | Cast original voices for each station. Test Qwen 1.7B / 0.6B with original designs or synthetic references vs ElevenLabs on 30 fixed lines per language. Measure CPU RTF in the cloud VM and an Actions runner. Build `radio render` with pluggable engines, Opus and loudness. | Table of RTF, LUFS, dBTP, bytes per clip and cost per month. The owner picks the engine and voices. |
| **R3** generic pack | About 200 generic clips (IDs, next-up, back-to-music, genre/decade lines, bits) per persona; `radio package --embedded` for the app | Pack ≤ 6 MB, owner approves samples |
| **R4** trivia routine | `agents/routines/trivia.md` runs on a schedule with 25 tracks per run and PR validation in CI. The first 100 tracks meet the four-segment minimum for each eligible station. | 100 tracks, every fact sourced, spot check by the owner |
| **R5** storage + sync | Worker + R2 + D1, `radio package` upload, catalog, retention + GC, `radio_sync` client, local mode | End-to-end sync with a CLI client, delta of 0 clips after a second sync, GC test with fixtures |
| **R6** studio | gpui app: segment browser, listen, approve or reject, edit text and re-render, persona editor, coverage view | Screenshot; idle RAM and CPU measured |
| **R7** news | `agents/routines/news.md` (owner's interests and RSS list), ≤30 briefs a week across both stations, rendered with the chosen engine, expiry and play cap | 7 days of news without manual steps; heard news drops after 3 plays |
| **R8** refresh + bridges | Trivia refresh routine, `bridge` and `dialogue` segments | Superseded facts handled end to end |
| **S1** Sentio integration (in sentio-native) | Library manifest export, sync button, `radio_core` via UniFFI, between-track injection; later overlay and ducking | Runs on the test phone |

R1 → R2 → R3 gives an **offline radio** that already works with the generic
pack. R4 and R5 add per-song content and sync.

## 9. Owner answers (2026-11-29) and what is still open

| Topic | Answer |
| --- | --- |
| Stations | Two: `es` (Sobredosis FM) and `en` (Overdrive FM). Code keeps the codenames. |
| News | Found by the scheduled AI from a prompt (it may mention RSS feeds). At most about 30 a week. Short briefs (teasers), tuned over time. |
| Schedulers | The owner toggles scheduled tasks in the Claude Code and Codex UIs, using the 20 USD subscriptions, no API spend. If one of them calls GitHub Actions, that is fine. |
| Cloud | Free-tier cloud (Cloudflare R2/Worker/D1) is welcome, so the home PC does not need to stay on. |
| Library in git | Allowed in the private repo. |
| Voices | High quality only (ElevenLabs-level). Paid TTS is acceptable. |

Still open:

1. How to build the initial backlog (§2, options a–d).
2. Names of the stations and the hosts (es_h1 is "El Martillo"; the rest are pending).
3. Optional RSS feeds for `content/station/news-interests.json`.

Answered: news interests (library artists' releases and remixes, festivals
with streams, tech/AI
milestones without finance news), a library growth of ≤50 songs a month, and
ElevenLabs preferred for expression.

### Backlog from the tone-v2 review (2026-11-29)

The owner approved the tone-v2 direction. These are for later versions:

1. **Scale the talk bank.** The app needs many more dialogues and bits per
   station, so a listener rarely hears the same one twice. A future
   `generic-pack` run should grow each station toward hundreds of bits and
   dialogues, measured against the listening hours per week.
2. **News as dialogue.** Briefs may later be told as short two- or three-host
   exchanges instead of one host reading.
3. **Vibe beyond energy.** `fits.energy` is one axis. A high-energy rock song
   and a high-energy dance song do not suit the same line (Bangarang is high
   energy, but not "bailable" the same way). Evaluate genre or style families
   as a second matching axis (for example `fits.styles`), without trying to
   support every genre.
4. **Voices from friends.** The owner supplies recordings of friends who voice
   the hosts, under `out/voice-refs/` (outside git). They are the clone
   references for every engine.
