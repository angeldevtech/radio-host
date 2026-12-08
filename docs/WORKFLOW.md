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


## Hourly render batches

Run one batch or inspect the latest snapshot from the integrated checkout.

```powershell
pwsh -NoProfile -File .\scripts\radio\render-batch.ps1
pwsh -NoProfile -File .\scripts\radio\render-status.ps1
pwsh -NoProfile -File .\scripts\radio\render-schedule.ps1 -Status
```

The default is a 48-minute render budget, so render, QC, ASR and packaging
finish inside the hour (with 55 the batches ran 60–62 min and the next hourly
trigger was skipped). The renderer finishes the clip
and its retakes in flight at the deadline, reports `stopped: "budget"`,
and exits 0. Each batch builds the release CLI, takes the shared GPU lock
for rendering, audits the cache, and updates `out/bundle-p016/`. The scope
is approved generic content and approved song content from Playlist 016 in
`library/dev_windows_main.json`. Within each tier, the runner alternates
Spanish and English while both have work.

| Tier | Clips |
| --- | --- |
| 1 | Station IDs and short generic lines, including morning and late night |
| 2 | Song intros and outros |
| 3 | Song trivia |
| 4 | Song dialogue |
| 5 | Generic bits |
| 6 | Generic dialogue |

Use the same output directory for successive batches. From a worktree,
set `-OutRoot` to retain the cache and bundle in the main checkout.

```powershell
pwsh -NoProfile -File .\scripts\radio\render-batch.ps1 -BudgetMinutes 30 `
    -OutRoot .\out -AsrSeconds 0
pwsh -NoProfile -File .\scripts\radio\render-status.ps1 -OutRoot .\out
```

`-RepoRoot` defaults to the checkout containing the script. `-OutRoot`
defaults to that checkout's `out`. It must contain `voices.json` with paths
to the six reference WAVs. The batch uses the pinned MOSS server and weights
in `..\radio-worktrees\.bench-envs\moss`. On the RTX 5060 Ti,
a six-voice pilot used 14,955 MiB peak board memory and measured 0.55
synthesis RTF with GPU audio embeddings and codec. `--aux-cpu` used 9,618
MiB and measured 1.79 RTF on the same scripts. The batch uses GPU audio
when at least 14,350 MiB are free (MOSS peaks at about 14,100 MiB), falls back to `--aux-cpu` with 10,000 to
14,349 MiB free (for example when idle apps hold more GPU memory), and logs a skip
and exits 0 below that.
A held GPU lock or another batch on the same output directory logs a skip
and exits 0.

The decoded clip passes QC when its measured duration is 0.50–2.20 times
the estimate (15 Unicode characters per second, at least 1 s per spoken
piece, plus authored pauses and dialogue gaps). The six GPU pilot clips
ran 0.93–1.92 times their estimates. The bounds allow for short reads and
deliberate pacing. QC also checks for audible speech, both silence edges
(60 ms by default, plus 20 ms for the RMS windows and Opus), internal
pauses (up to 1,200 ms for one speaker, and up to 320 ms plus a 300 ms
margin for dialogue), −17.5 to −14.5 LUFS and at most −1 dBTP. Render runs
these checks before indexing any new clip. If encoding exposes a long pause
or excessive edge silence, render uses the decoded timing to trim the PCM
again and checks the new Opus. Render splits over-budget single-voice scripts
into shorter requests with the same voice and joins them with a short pause.
A frame-limit or runaway error can trigger smaller requests in the same take.
Dialogue parts hitting the frame limit first retry with wider caps. Short
dialogue parts use a 0.24–3.0 s synthesis window, and the batch can verify
cuts of overruns or carrier reads with the CPU ASR environment. The
[renderer guide](../crates/radio_render/README.md#audio-and-cache) describes
the guards for those cuts.
The batch reuses a passing acoustic check only when the script, digest, QC
version and settings match the previous report.

Optional ASR uses the multilingual Whisper `small` model on CPU with an
INT8 compute type. Set up `out/asr` once if that environment does not exist.

```powershell
uv venv --python 3.13 out/asr
uv pip install --python out/asr/Scripts/python.exe 'faster-whisper==1.2.1' 'av==16.0.1' 'num2words==0.5.14'
$env:HF_HUB_CACHE = Join-Path (Resolve-Path out) 'asr-models'
& out/asr/Scripts/python.exe -c "from faster_whisper import WhisperModel; WhisperModel('small', device='cpu', compute_type='int8')"
```

By default, allow 180 seconds to start ASR transcriptions of newly cached
clips. `-AsrSeconds 0` checks the entire set of new clips, and `-NoAsr`
omits ASR. The worker normalizes case, accents, punctuation and integer
spellings, then compares word counts with the script. Review recall
scores below 0.70 in the ASR report. Names, slang and accent recognition
can lower the score even when the audio is usable.

To audit the whole cache independently or check specific clips, run

```powershell
& target/release/radio.exe qc --cache out/cache --json
$env:HF_HUB_CACHE = Join-Path (Resolve-Path out) 'asr-models'
$ids = 'out/render-batches/replace-with-timestamp.asr-ids.txt'
& target/release/radio.exe qc --cache out/cache --segments-file $ids `
    --asr --asr-python out/asr/Scripts/python.exe --json
```

QC exits 1 when any clip fails. The batch uses `--quarantine`. Failing
entries and their aliases leave the index, their source WAVs are evicted,
and the Ogg files stay available for review.
`out/cache/qc-quarantine.jsonl` records the path, reason and measurements.
The next render retries those clips with new seeds. When inline QC or
synthesis exhausts its three takes, `out/render-failures.json` records the
segment ID, station, kind, reason, attempts and script excerpt. Inspect
the failures. Run one batch from `develop` after integrating the long-script
and silence fixes to retry the existing ledger.

```powershell
pwsh -NoProfile -File .\scripts\radio\render-batch.ps1 -RetryFailed
```

Audio rejected by inline QC and the last WAV from failed synthesis, when
available, are linked from render notes under `out/cache/rejected/`.

Each completed batch appends a row to `out/render-batches/ledger.jsonl`.
Use `render-status.ps1` for the latest done and remaining counts and a
weighted ETA. The per-batch rate is new audio in the finished bundle per
wall minute, including build, QC and packaging. RTF is wall time spent
producing successful new renders, including in-clip retakes, divided by
those clips' audio duration. The ETA counts all remaining segments,
including ones pending review in the failure ledger. For details, open
the timestamped `.log`, `.render.json`, `.qc.json`, `.asr.json`,
`.package.json` and `.vram.csv` next to the ledger.

From the integrated checkout, the owner can register or remove the
hourly task. Task Scheduler runs as the current interactive user and
skips a trigger while the previous run is active.

```powershell
pwsh -NoProfile -File .\scripts\radio\render-schedule.ps1 -Enable
pwsh -NoProfile -File .\scripts\radio\render-schedule.ps1 -Disable
```

## Reports

When you finish, report the branch, commits, checks run with their results,
measurements, and anything left open.
