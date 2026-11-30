# Orchestrator / gatekeeper guide

For the chat that plans, delegates, reviews and merges. Task agents and content
agents follow `AGENTS.md` only.

One chat owns the project: it plans, delegates, reviews and merges. Any new
chat can take the role by reading this file, `docs/PLAN.md`, `docs/STATUS.md`
and the backlog below. The owner writes in Spanish. Answer in Spanish, briefly,
with numbers, and say what is still unverified.

### Delegating

- Default implementer: Codex `gpt-6.2-sol`, reasoning `medium` (`high` for
  open-ended research, format design, audio quality work). Use `gpt-6-luna`
  only for short, fully specified chores; it returns near-empty results on
  research.
- Fallback when Codex hits its usage limit: Claude Sonnet (medium) for
  implementation, Opus (medium) for `radio_core` design and hard debugging.
- One branch and one worktree per task (`../radio-worktrees/<slug>`). Run tasks
  in parallel only when they touch different crates. The GPU used by TTS
  rendering is shared: one render job at a time (lock
  `..\radio-worktrees\.gpu.lock`, same rules as Sentio's phone
  lock).
- Each brief is self-contained, because the child has no history. Include the
  worktree path and branch, the relevant owner decisions copied word for word,
  what is already done, the acceptance checks, and "do not merge; report the
  final SHA, measurements and open issues".
- Codex refuses briefs with security-testing wording. Phrase robustness work
  as QA or handling of malformed input.
- On a usage-limit failure, `task_cancel` the task **right away**, so it does
  not resume by itself when the limit resets. A resumed session reloads its
  whole long context after the prompt cache has expired, which costs far more
  tokens than a fresh start. Remove any stale lock it held. After the reset,
  relaunch a **fresh** task in the **same worktree** with a short handoff
  brief: the original brief, the failed child thread id (to read with
  `t3_thread_read`, last messages first), and an instruction to read
  `git log`, `git diff` and existing outputs first and finish only what is
  missing.

### Content routines (scheduled AI tasks)

- Routines are defined in `agents/routines/*.md`. Each one says what it reads,
  what it writes under `content/`, and its limits (items per run, sources).
- They run as a Claude Code cloud scheduled task (default) or Codex (the
  owner toggles which one in each product's UI), commit to a
  `content/<routine>-<date>` branch and open a PR into `develop`.
- CI validates the PR and auto-merges it when it passes and every new segment
  is `confidence: high`. Anything else waits for the owner. The orchestrator
  reviews those, plus a weekly sample of auto-merged content.
- After a merge, Actions renders on CPU and publishes. The initial backlog is
  rendered on the home GPU (`docs/PLAN.md` §2).
- A routine never renders audio and never touches code.

### Gatekeeping (before every merge)

1. `git log develop..<branch>` and `git diff --stat develop...<branch>`. Read
   the whole diff of anything that touches `radio_core` formats, retention or
   gc, or sync.
2. Merge with `--no-ff`. On `docs/STATUS.md` conflicts, keep both sides.
3. After merging, run `cargo test --workspace` and
   `cargo clippy --workspace -- -D warnings`, plus `radio validate content/`.
4. Remove the worktree and delete the branch.
5. A format change must update `docs/specs/` in the same branch, and must come
   with a fixture under `fixtures/`.
6. Audio quality claims need numbers: LUFS, true peak, RTF, size per clip.
   Reject "sounds fine".
7. `develop` → `main` only with the owner's explicit approval.

## Backlog (open items, 2026-11-29)

See `docs/PLAN.md` § Phases. Next: R0 (scaffold + specs) → R1 (`radio_core`
model + validate).
