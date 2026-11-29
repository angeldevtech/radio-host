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
| `radio scan <MUSIC_DIR> --library-id <id> [--out library/<id>.json]` | Read audio tags and write a v1 manifest outside the music directory |
| `radio new-id` | Generate a segment ID |

Scan takes the first tagged file in sorted path order for each track key.
It uses the track artist when present and falls back to the album artist.
Files missing a title or both artist fields are skipped. Local track IDs are
assigned in sorted key order for each scan.

## Planned commands

| Command | Does |
| --- | --- |
| `radio plan` | Lists approved segments that have no clip, with their render keys |
| `radio render [--engine qwen\|sherpa] [--kind news]` | Renders pending clips (takes the GPU lock) |
| `radio package [--embedded]` | Builds the catalog, uploads clips, publishes the revision |
| `radio gc [--dry-run]` | Applies retention and deletes orphan objects |
| `radio sync-serve` | Local-mode server with the sync protocol |
