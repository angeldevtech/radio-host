# Workflow

## Branches

- `main`: released baselines only. The owner updates it from `develop`.
- `develop`: integration branch. Every task branch is cut from it and merged back.
- Task branches: `feat/`, `fix/`, `perf/`, `docs/`, `chore/` + `<slug>`.
- Content branches (scheduled routines): `content/<routine>-<yyyymmdd>`.

```powershell
# start a task (from the main checkout, which stays on develop)
git -C . worktree add ..\radio-worktrees\<slug> -b feat/<slug> develop

# finish (orchestrator only)
git -C . merge --no-ff feat/<slug> -m "merge: feat/<slug> into develop"
git -C . worktree remove ..\radio-worktrees\<slug>
git -C . branch -d feat/<slug>
```

Rebase on `develop` before reporting if `develop` moved and you touch the same
files. Keep merges small: one feature or fix per branch.

## Checks

| Touched | Run (from the worktree) |
| --- | --- |
| `crates/` | `cargo test --workspace` and `cargo clippy --workspace -- -D warnings` |
| `content/` | `cargo run -p radio_cli -- validate content/` |
| `docs/specs/` | Matching fixture in `fixtures/` parses (`radio validate fixtures/`) |
| `radio_render` | Render the fixture set, report LUFS, true peak, RTF and bytes per clip |
| `radio_studio` | Launch and attach a screenshot |

(The workspace does not exist yet. These commands become real in R1.)

## TTS / GPU

- Qwen3-TTS workers and weights come from `..\voices` and
  `..\alpha`. Read them only; never edit them.
- One render job at a time. Lock file:

```powershell
$lock = '..\radio-worktrees\.gpu.lock'
New-Item -ItemType File -Path $lock -Value "<branch> $(Get-Date -Format o)" -ErrorAction Stop   # acquire
Remove-Item $lock                                                                                 # release
```

A lock older than 60 minutes is stale and may be removed. Always release it.

## Reports

When you finish, report the branch, commits, checks run with their results,
measurements, and anything left open.
