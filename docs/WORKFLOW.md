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
| `docs/specs/` | `cargo run -p radio_cli -- validate fixtures/valid` (exit 0) and `cargo run -p radio_cli -- validate fixtures/invalid` (exit 1) |
| `radio_render` | Render the fixture set, report LUFS, true peak, RTF and bytes per clip |
| `radio_studio` | Launch and attach a screenshot |

## Bulk draft approval

After reviewing a sample, preview the batch and then apply the same selection.

```powershell
radio approve --station es --scope songs --dry-run --json
radio approve --station es --scope songs
```

- `--scope songs|generic|all` defaults to `all`, which also includes news.
- Repeat `--station` or `--kind` to match any of the supplied values for that
  option. Different filters must all match. Kind names use the schema spelling,
  such as `station_id`.
- `--ids-file` includes only listed IDs and `--exclude-ids-file` removes listed
  IDs from the selection. Use one ID per line. Blank lines are ignored.
  `--created-by` matches the start of the segment's author field.
- Use `--all` explicitly for an unrestricted batch. `--content` selects an
  alternate content root.

Selected drafts with low confidence stay drafts. The JSON report gives the
approval count, counts by station, kind and scope, and skipped IDs.
`--dry-run` computes the same selection in memory. The command validates
the proposed content before saving. Exit codes are 0 for success (including
zero matches), 1 for validation errors, and 2 for usage or I/O errors.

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
