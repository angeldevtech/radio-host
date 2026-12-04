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
| `radio import-script <FILE> --station <id>` | Validate and import draft scripts into song or generic content |
| `radio facts --track <key-or-query> [--station <id>]` | List numbered song facts and their references |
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

## Import scripts

`radio validate` checks active scripts against the
[host veto lists](../../agents/hosts/vetoed.json) and rejects unknown
[`payoff:` tags](../../docs/specs/content-schema.md#segment).

```powershell
radio import-script lead-in.txt --station en --track <track-key> --kind dialogue --placement intro --json
radio import-script reaction.json --station es --artist "Example Artist" --title "Example Song" --json
radio import-script station-id.txt --station en --kind station_id --persona en_h1
```

Use `--track` to append to an existing song. Supply `--artist` and `--title`
to calculate the track key and create its song file if needed. Repeat
`--artist` in credit order for a collaboration. With neither option, the
command writes a new file under `generic/<station>/`. `--content` selects a
content root (default `content`).

A UTF-8 text file contains one script. Supply `--kind` and use `--persona`
for a single speaker. For dialogue, put one `persona: text` turn on each
nonblank line in speaking order. Use `--slot` for generic lines and
`--placement intro|outro|any` for track dialogue.

A `.json` file contains a single script object or an array of them, using the
[segment fields](../../docs/specs/content-schema.md#segment). Use JSON to
include facts, references to existing facts, delivery turns, or other segment
metadata. The importer sets the station and target tracks from the command
and checks any supplied values against the destination. Flags for kind,
persona, slot and placement fill omitted JSON fields. Language defaults to the
station language and confidence to `medium`. The importer generates a new
ID and creation timestamp and sets `status` to `draft` for each script. It
sets `created_by` from `--created-by` (default `import`).

The command validates the resulting content tree before writing the file.
JSON output includes the saved path, generated IDs and diagnostics. Exit 0
means the drafts were written, 1 means validation failed, and 2 indicates
a usage or I/O error.

## Numbered song facts

```powershell
radio facts --track "Example Artist - Example Song" --station en --json
```

Use a track key or a unique title or artist query. Matching ignores case and
accents. Including the full artist and title can resolve an ambiguous match.
Without `--station`, the command lists each configured station. Numbering
starts at 1 for each station and follows song-file order. Each entry includes
the claim and its `reference` object for `uses_facts`. It uses sourced facts
from draft and approved segments of medium or high confidence.

The track heading includes editorial flags and notes when supplied by the
[song queue](../../docs/review/song-queue.md). Use `--queue` to select a
different queue file and `--content` to select a different content root.
Exit 0 means the lookup succeeded, including a track with zero facts. Exit 1
means the content could not be parsed, and 2 means a lookup, usage, or I/O
error.

## Planned commands

| Command | Does |
| --- | --- |
| `radio plan` | Lists approved segments that have no clip, with their render keys |
| `radio render [--engine qwen\|sherpa] [--kind news]` | Renders pending clips (takes the GPU lock) |
| `radio package [--embedded]` | Builds the catalog, uploads clips, publishes the revision |
| `radio gc [--dry-run]` | Applies retention and deletes orphan objects |
| `radio sync-serve` | Local-mode server with the sync protocol |
