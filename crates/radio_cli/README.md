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
| `radio import-script <FILE> [--station <id>]` | Validate and import draft scripts into song or generic content |
| `radio facts --track <key-or-query> [--station <id>]` | List numbered song facts and their references |
| `radio dialogue-report --batch <NN>` or `--tracks <key-or-query> ...` | Report dialogue distributions and writer quotas |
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

A UTF-8 text file without headers contains one script. Supply `--station`,
`--kind` and, for a single speaker, `--persona`.
For dialogue, put one `persona: text` turn on each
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

For several scripts or destinations, run `radio import-script scripts.txt`.
Start each script with a `---` line.

```text
---
queue: 40
station: en
kind: dialogue
placement: intro
payoff: deadpan
uses_facts: 1
hosts: h2, h1
h2: Gorillaz put out «Feel Good Inc.» as a single in May two thousand five.
h1: That's when I said I'd clear out my watch list.
h2: How's that going?
h1: I made a second list.
---
track: meta-v1:7011d911055c007425079af988a278941580002c3a4cbf0b577e89106ad66946
station: en
kind: dialogue
placement: outro
payoff: callback
uses_facts: 1, 2
hosts: h1, h3
h1: That one dropped in oh-five and won a Grammy the next year.
h3: Good. It had time to practise the acceptance speech.
```

Use either `track` for an existing song key or `queue` for its one-based
position in `docs/review/song-queue.json` (override with `--queue`). Each
script has its own station and kind. The comma-separated `hosts` lists speakers
in order of first appearance. Use the matching `h1:`, `h2:` or `h3:` label
for each turn. Omit optional `placement`, `payoff` or `uses_facts` headers
when unused. Fact numbers come from `radio facts` for that track and station.
A single-host kind uses one spoken line. Both text formats and JSON accept
`--created-by` and `--content`.

The command validates the resulting content before writing any draft.
Vetoed phrases on existing scripts are warnings during import and errors in
`radio validate`. JSON includes generated IDs, saved `paths`, and diagnostics.
Single-destination imports also include `path`. Exit 0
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

## Dialogue quotas

```powershell
radio dialogue-report --batch 02 --json
radio dialogue-report --tracks "Bangarang" "The Hills"
```

Choose a queue batch or a set of track keys or queries. The report includes
queue notes and counts per track for each station, including zeroes. It counts
draft and approved dialogues targeting only that song. Use the same
`--content` and `--queue` options as for `facts`.

Shares use the station's total number of selected dialogues. Pairs count
dialogues with exactly those two hosts, and the final turn determines the
closer. The report shows both the share with a `[pause]` anywhere and the
share with one in the closing turn. Spoken length sums the trimmed Unicode
character counts of the turns after removing delivery tags. An omitted
placement counts as `any`.

The report flags three-host share above 50%, any pair below 10%, any closer
above 45%, any payoff above 15%, and any-position pause share above 33%.
Checks use exact counts so rounding the displayed percentages cannot change
the result. A station with no dialogues has no quota violations. Exit 0
means the report met all quotas, 1 means it found a quota violation or a
content parse error, and 2 means a lookup, usage, or I/O error.

## Planned commands

| Command | Does |
| --- | --- |
| `radio plan` | Lists approved segments that have no clip, with their render keys |
| `radio render [--engine qwen\|sherpa] [--kind news]` | Renders pending clips (takes the GPU lock) |
| `radio package [--embedded]` | Builds the catalog, uploads clips, publishes the revision |
| `radio gc [--dry-run]` | Applies retention and deletes orphan objects |
| `radio sync-serve` | Local-mode server with the sync protocol |
