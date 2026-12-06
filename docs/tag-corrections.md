# Apply researched tags with SHINO

Run from the Radio checkout in PowerShell 7 with Cargo and uv available.
The SHINO checkout must include the `feat/apply-tags-id-filter` changes and
have its library root configured. The wrapper defaults to
`..\shino`. Pass `-Shino` to select another checkout.

Preview the current batches and then apply the reviewed changes.

```powershell
pwsh -NoProfile -File .\scripts\apply-tag-corrections.ps1 -Json
pwsh -NoProfile -File .\scripts\apply-tag-corrections.ps1 -Write -Json
```

Use the same `-File .\content\tag-corrections\<batch>.json` on both commands to
limit the run to one batch. Without `-Json`, the script prints the same
old and new values in a text report.

- Review the proposed override changes and the actual file diffs. In the
  preview, `files_pending` counts files eligible for a write.
- `changed`, `unchanged`, `conflicting` and `forced` count override
  fields. A conflict leaves that field's override and audio tag as-is.
  Review the existing value before previewing and applying with `-Force`.
  Low-confidence entries are counted and skipped.
- After a write, check `files_written` and the `backup` path. A timestamped
  backup sits next to `overrides.json` when existing overrides change.
  SHINO's exporter refreshes `tag-plan.json` from the merged overrides. The
  writer applies the tag diffs to eligible files for the selected video IDs.
- Exit 0 means the run resolved all proposals. Exit 1 means some proposals
  were skipped or remain pending. The report can include successful writes
  in the same run. Exit 2 means validation, the job guard or another
  operation failed. Check the `error` and file statuses before retrying.
- Retry a recent file after SHINO's three-minute age guard expires. For
  `no_local_files` or `files_needs_review`, check the ID and SHINO's plan.
  Accepted overrides stay on disk so downloads and retries use the same values.

## Refresh Radio after the write

Rescan the registered library roots using the existing manifest path and
the same library ID. The previous manifest supplies the established keys.
For the Windows library, run the following from the Radio checkout.

```powershell
cargo run -p radio_cli -- scan '../../Music/Library' --library-id dev_windows_main --out library/dev_windows_main.json --json
cargo run -p radio_cli -- ingest --json
cargo run -p radio_cli -- validate content/
```

`retained_keys` counts tracks whose current tags hash differently from
their established key. Review those manifest rows and the ingested coverage.
Song files and queue assignments use the established keys. Identity
overrides use their provisional keys. In-progress batches can merge with
their original keys, then ingest picks up the added segments.
When packaging for Sentio, keep the refreshed manifest in scope so the
bundle includes its YouTube aliases.

## Test with a copy

For a test, create an isolated SHINO metadata workspace and a separate library
copy with its playlist paths intact. Copy relevant SHINO metadata inputs and
`overrides.json` into the test workspace. Pass both paths on the preview and
write commands.

```powershell
pwsh -NoProfile -File .\scripts\apply-tag-corrections.ps1 -Work C:\Temp\shino-test-metadata -Root C:\Temp\shino-test-library -File C:\Temp\sample-corrections.json -Json
pwsh -NoProfile -File .\scripts\apply-tag-corrections.ps1 -Work C:\Temp\shino-test-metadata -Root C:\Temp\shino-test-library -File C:\Temp\sample-corrections.json -Write -Json
```

Keep SHINO's downloader and enrichment idle while applying corrections. The
script checks SHINO's PID files and serializes Radio writes to the same metadata
workspace. Restore audio from a separate copy if you need to undo a file write.
The overrides backup restores SHINO's source of truth for future exports.

## Owner tag conventions (2026-12-06)

Writers proposing corrections follow the owner's normalization, so SHINO
overrides stay uniform:

- `VERSION` holds one plain value, no parentheses or slashes:
  `Radio Edit` (also for "Radio Mix"), `Live` (any live performance),
  `Cover` (any language), the main remix name only (`Example Remix`,
  not `… / Radio Edit`), and `Mashup Remake` when the remaker is not well
  known. Leave `VERSION` empty when the file is the plain release, not an edit.
- `ARTIST` credits the original artist next to the performer when a cover or
  flip samples or reuses the original recording or vocals (for example
  a remixer with the original vocalist), and keeps the artist an
  upload credits for a festival cut (a guest DJ on a festival
  recording).
- Do not propose a change that only rewrites a value into a longer or more
  specific form of the same convention.
