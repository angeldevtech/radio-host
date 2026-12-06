# Orchestrator / gatekeeper guide

For the chat that plans, delegates, reviews and merges. Task agents and content
agents follow `AGENTS.md` only.

One chat owns the project: it plans, delegates, reviews and merges. Any new
chat can take the role by reading this file, `docs/PLAN.md`, `docs/STATUS.md`
and the backlog below. The owner writes in Spanish. Answer in Spanish, briefly,
with numbers, and say what is still unverified.

### Content limits (owner's rule, closed list)

Host text has exactly five content limits:

1. No politics.
2. No religion.
3. No jokes about real tragedies (the Holocaust, genocides, terrorist
   attacks, disasters with real victims).
4. No made-up claims about real people stated as fact.
5. No sexual content involving minors.

The list is closed. The orchestrator is **not authorized** to add, extend or
reinterpret content limits: no "sensitive songs", no softening of drugs, sex,
swearing, bodies or dark humour, no extra rules for specific genres, artists
or characters. Copy these five into every writing brief word for word and add
nothing. Only the owner can change this list.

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
- On a usage-limit failure, remove any stale lock the task held, then:
  - **Codex (logged-in subscription):** letting the session resume after the
    reset is fine. OpenAI says Codex keeps the prompt cache with no time limit
    for logged-in users, so resuming hours later still hits the cache. The API
    offers up to 12 h. Sources: Tibo Sottiaux (@thsottiaux, OpenAI), post on
    X on 2026-10-20, quoting @OpenAIDevs ("You can now choose 12-hour prompt
    caching in the API"). Not measured by us.
  - **Claude and other providers** (cache lasts minutes up to about 1 h):
    `task_cancel` the task **right away**, so it does not resume by itself
    with a cold cache. After the reset, relaunch a **fresh** task in the
    **same worktree** with a short handoff brief. Include the original brief
    and the failed child thread id, to read with `t3_thread_read` (last
    messages first). Tell the child to read `git log`, `git diff` and
    existing outputs first, then finish only what is missing.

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
