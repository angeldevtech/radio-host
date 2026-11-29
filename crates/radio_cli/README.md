# radio_cli (`radio`)

The **primary interface**. Scheduled agents in cloud VMs run the whole
pipeline with it, headless. Commands take flags, print human output by default
or `--json` for agents, and return 0 on success, 1 on validation or content
errors and 2 on environment errors. The gpui studio will call the same
library functions.

## Available commands

| Command | Does |
| --- | --- |
| `radio ingest [--library library] [--content content]` | Write sorted `coverage.json` under the content directory from the library manifest union |
| `radio validate [path]` | Check the content tree (default `content`) and report coverage warnings |
| `radio scan <DIR>... --library-id <id> [--out library/<id>.json]` | Scan audio tags and filename metadata, then write a v1 manifest outside all input roots |
| `radio identify-queue [--limit N] [--json]` | List unresolved tracks by descending playlist count. Uses the same `--library` and `--content` options as ingest |
| `radio new-id` | Generate a segment ID |

Scan uses the track artist when present and falls back to the album artist.
Artist values separated by semicolons are split in tag order. Files with
incomplete tags get provisional keys from a YouTube ID or from the filename
and rounded duration. Scan merges duplicate keys and video IDs, preferring
tagged copies. Local track IDs are assigned in sorted key order.

Ingest applies identity overrides from `content/identity` in memory. It
reports unresolved tracks under `needs_identity` in `coverage.json`.
The identity queue reads the same manifests and overrides and can be used
without regenerating coverage.

## Planned commands

| Command | Does |
| --- | --- |
| `radio plan` | Lists approved segments that have no clip, with their render keys |
| `radio render [--engine qwen\|sherpa] [--kind news]` | Renders pending clips (takes the GPU lock) |
| `radio package [--embedded]` | Builds the catalog, uploads clips, publishes the revision |
| `radio gc [--dry-run]` | Applies retention and deletes orphan objects |
| `radio sync-serve` | Local-mode server with the sync protocol |
