# radio-host

A content maker for a personal "radio mode": it turns music library metadata
into DJ segments (intros, back-announces, sourced song trivia, two- and
three-host dialogues, station IDs, comedy bits and short news briefs) for two
GTA-style stations, **Sobredosis FM** (Spanish) and **Overdrive FM**
(English). Everything is generated ahead of time, validated, rendered to audio
and packaged so a phone can play it offline between songs.

The radio host segments in `content/` are AI-written, for a personal project.
I play the output in my own music player, Sentio (not part of this repo).
A recording of two station transitions in Sentio is in
[`docs/demo/demo_video.mp4`](docs/demo/demo_video.mp4), and the presentation
is [`docs/slides/radio-host_slides.pptx`](docs/slides/radio-host_slides.pptx).

The project was built with LLM coding agents: one orchestrator chat that
planned, delegated, reviewed and merged, plus task agents and scheduled
content routines working in separate branches. The git history (684 commits
of agent-assisted development, plus a few that published this copy) is that
work, kept as it happened.

> **About this public copy.** The private repo indexed an 871-song library.
> For this copy, history was rewritten so that every commit holds only a
> 50-song sample of well-known tracks (`library/dev_windows_main.json`), with
> their song segments, identities and tag corrections. Local paths and
> personal details were replaced. Commit structure and messages are unchanged
> apart from one message that named removed songs.

## Key features

- **Track identity.** Stable `meta-v1` track keys from normalized artists and
  title. Provisional keys (`yt-v1`, `file-v1`) for files with incomplete
  tags, identity overrides with sources, and keys that survive later tag
  fixes.
- **Two stations, six hosts.** Each station has three recurring hosts with a
  persona sheet, a speech profile, signature phrases, catchphrase caps and
  veto lists (`content/personas/`, `agents/hosts/`).
- **Sourced song trivia.** Every fact carries a source URL, `checked_at` and
  a volatility flag. Each song needs an intro, an outro, release trivia and
  trivia with a different fact on each station before it counts as covered.
- **48-hour generic baseline per station.** Station IDs, "next up" and
  "back to music" lines, time-of-day lines, comedy bits and dialogues, planned
  by topic, format and fit quotas (`radio baseline`).
- **Music-aware matching.** Generic lines declare the energy, mood, genre
  family and tempo they fit, so a mellow line doesn't land after a club track.
- **Strict validation.** `radio validate` checks the schema, IDs, personas,
  station casts, sources, dates, length limits, delivery tags, vetoed phrases,
  repeated text, dialogue payoff tags and text a TTS engine would misread
  (`//`, trailing `..`). Exit codes are 0 (ok), 1 (content errors) and
  2 (usage or I/O).
- **Writer tooling.** Import plain-text scripts as validated drafts, list
  numbered facts per song, report dialogue quotas, and approve drafts in bulk
  with a dry run.
- **Audio stage (optional, GPU).** Rendering with a local TTS server (MOSS),
  loudness and true-peak checks, dead-air trimming, ASR checks and offline
  bundles. This needs a GPU and the Python workers.

## Repository layout

| Path | What |
| --- | --- |
| `crates/radio_core` | Domain model and rules: track keys, segments, personas, validation, coverage, matching. No I/O. |
| `crates/radio_cli` | The `radio` binary. |
| `crates/radio_render` | TTS rendering, audio QC and packaging (optional, needs FFmpeg and a TTS server). |
| `content/` | Sample content: 731 song segments for the 50 songs, 3,438 generic segments, 6 personas, 2 stations, 2 news briefs. |
| `library/` | Sample library manifest (50 tracks) and a one-track example. |
| `fixtures/` | Valid and invalid content used by the tests and by `radio validate`. |
| `agents/` | Prompts and writer inputs: routines, host profiles, style rules. |
| `docs/` | Plan, status, workflow, specs, research and review sheets. |
| `workers/` | Python TTS workers and benchmarks (optional, GPU only). |

## Setup

Only the Rust toolchain is needed for the text pipeline.

1. Install [rustup](https://rustup.rs). `rust-toolchain.toml` pins Rust
   **1.99.0** (edition 2024) with clippy and rustfmt, and rustup installs it
   automatically on the first `cargo` command.
2. Clone and build:

   ```sh
   git clone https://github.com/angeldevtech/radio-host.git
   cd radio-host
   cargo build --release -p radio_cli
   ```

`requirements.txt` lists the Python packages for the TTS workers. They are
optional and only work with an NVIDIA GPU, CUDA 12.8 and FFmpeg. Nothing in
the commands below needs them.

Tested on Windows 11 with Rust 1.99.0. The text pipeline has no
platform-specific code, but it was not run on Linux or macOS for this copy.

## Commands to run

All commands run from the repo root on the sample data. `cargo run` builds
the binary if needed. The output of a full run from a fresh clone is in
[`docs/demo/cli-run.txt`](docs/demo/cli-run.txt), and
[`docs/demo/cli-run.png`](docs/demo/cli-run.png) shows an excerpt of it
rendered as a terminal.

![radio CLI run on the sample data](docs/demo/cli-run.png)

```sh
# Version
cargo run --release -q -p radio_cli -- --version

# Coverage report for the sample library (writes content/coverage.json)
cargo run --release -q -p radio_cli -- ingest

# Validate the sample content (exit 0)
cargo run --release -q -p radio_cli -- validate content

# Validate the fixtures: valid ones pass (exit 0), invalid ones fail (exit 1)
cargo run --release -q -p radio_cli -- validate fixtures/valid
cargo run --release -q -p radio_cli -- validate fixtures/invalid

# Tracks still waiting for identity (empty for the sample)
cargo run --release -q -p radio_cli -- identify-queue --limit 5

# Numbered, sourced facts for one song
cargo run --release -q -p radio_cli -- facts --track "Bangarang" --station en

# Dialogue counts and writer quotas for two songs
# (exit 1: two songs alone break the per-batch quotas, which the report lists)
cargo run --release -q -p radio_cli -- dialogue-report --tracks "Bangarang" "The Hills"

# Writing and approval gaps of the English baseline
cargo run --release -q -p radio_cli -- baseline status --station en

# What a bulk approval would do, without writing
cargo run --release -q -p radio_cli -- approve --dry-run --all

# A new segment ID
cargo run --release -q -p radio_cli -- new-id

# Machine-readable report for agents
cargo run --release -q -p radio_cli -- --json validate content

# Tests and lints
cargo test --workspace
cargo clippy --workspace -- -D warnings
```

`radio scan` needs a folder of tagged audio files, and `render`, `qc`,
`retouch` and `package` need rendered audio, so they are not part of the
sample run. See `crates/radio_cli/README.md` and `docs/WORKFLOW.md`.

## Core prompts used during development

The prompts are files in the repo, so every agent started from the same
written rules.

- **`AGENTS.md`: rules for every agent.** One task is one branch and one git
  worktree cut from `develop`. Everything is a headless CLI command with
  `--json` and meaningful exit codes. Logic lives in `radio_core`, and the
  other crates are thin wrappers. Text goes in git and audio never does.
  Content agents write only under `content/` and must pass `radio validate`.
  Every fact needs a source and a check date. Commits are conventional, and
  only the orchestrator merges, with `--no-ff`. Agents verify before they
  report and say what they ran. The file also records the owner's decisions
  (station style, three hosts per station, the four-segment minimum, offline
  generic clips, retention, news volume), so agents don't ask again.
- **`docs/ORCHESTRATOR.md`: the gatekeeper chat.** It plans, writes
  self-contained briefs (worktree, branch, owner decisions copied word for
  word, acceptance checks, "do not merge; report SHA, measurements and open
  issues") and delegates. Codex is the default implementer, with Claude Sonnet
  or Opus as fallback. One render job holds the shared GPU lock at a time.
  Before each merge it reads the diff, merges with `--no-ff`, runs tests,
  clippy and `radio validate`, and asks for numbers (LUFS, true peak, RTF)
  instead of "sounds fine". It also fixes a closed list of five content
  limits (no politics, no religion, no jokes about real tragedies, no made-up
  claims about real people, no sexual content involving minors), which agents
  copy into every brief and may not extend.
- **`agents/routines/`: scheduled content tasks.** Each routine says what it
  reads, what it writes, its per-run caps and its checks:
  - `identify.md` confirms artist and title for up to 60 queued tracks with
    two independent sources and never guesses.
  - `trivia.md` covers up to 25 tracks per run: identify the recording,
    collect 2–4 verifiable facts, write an intro, an outro and two trivia
    lines per station in each host's voice.
  - `refresh.md` rechecks up to 40 facts, prioritizing volatile ones such as
    awards and charts, and supersedes stale ones.
  - `news.md` writes 0–2 short, sourced briefs a day, treats zero as a good
    result, and sets expiry and play caps.
  - `generic-pack.md` and `station-baseline.md` write the offline generic
    pack in chunks from `radio baseline next`. Each comedy script needs a
    setup, escalation, payoff and character, varied joke shapes and no
    anti-jokes, and must pass validation and lint.
- **Writer inputs** in `agents/style/` and `agents/hosts/`: general host
  rules, the owner's liked and rejected lines, a writer guide with
  before-and-after rewrites, and one speech profile per host with approved
  example lines.

## Problem-solving process

The work took eight days (2026-11-29 to 2026-12-08): 684 commits, of which 154
are merges, 401 content commits, 70 docs commits, 28 features and 23 fixes.
`docs/PLAN.md`, `docs/STATUS.md`, `docs/research/` and `docs/review/` hold the
details.

1. **Research and plan first (day 1).** Prior art (AI radio projects,
   AzuraCast, Liquidsoap rotation rules, Podcastfy) led to a staged design:
   research, then a validated script, then TTS with a cache, with clips placed
   between songs and no audio generated during playback. Formats were written
   as specs (`docs/specs/`) before code.
2. **Core model and validation.** `radio_core` got versioned models, track
   keys and a validator, with valid and invalid fixtures, so every later agent
   had a fast, objective check.
3. **Messy libraries.** The first scan found 926 tracks, only 16 with
   complete tags. Provisional keys from YouTube IDs or filenames, an identity
   queue ordered by playlist count, sourced identity overrides and reviewed
   tag-correction batches fixed this. A later fix kept track keys stable
   across tag corrections, so existing segments didn't break.
4. **Choosing a voice.** Six local voice-cloning models were benchmarked on
   one GPU with a fixed listening set and a blind listening page, measuring
   real-time factor, memory, loudness and gaps. MOSS was picked for
   rendering.
5. **Writing at scale.** The 871 songs were split into 21 batches of about
   38. Routines wrote trivia and dialogues per batch, and review sheets
   sampled the output for the owner. New tools came from what writers needed:
   `import-script`, `facts` and `dialogue-report`.
6. **Quality loops.** Repetition audits found reused premises and
   catchphrases, which led to host veto lists, payoff tags, dialogue quotas and
   rewrites. A censorship and variety audit found the agents had been
   softening jokes beyond the owner's limits. The owner then fixed a closed
   list of five limits, and over-censored lines were rewritten. A
   speakable-text check now catches names a TTS engine would misread.
7. **Rendering for real.** Hourly render batches on the shared GPU got a
   time budget, a memory check with a CPU fallback, loudness and true-peak
   gates, pause and duration checks, splitting of long scripts and recovery
   of truncated dialogue turns. Most of these fixes started from failures
   seen in the batch logs and QC reports.
8. **Result.** In the private run, every song had approved segments on both
   stations, each station had a 48-hour generic baseline, and Sentio played
   the packaged bundle on Android. In this copy, all 50 sample songs meet
   the coverage minimum on both stations.

## License and content

Song titles, artist names and facts refer to real recordings for commentary.
No audio is included. The host personas are original characters. Their
writing references to public figures are noted in `AGENTS.md`.
