# radio_cli (`radio`)

The **primary interface**. Scheduled agents in cloud VMs run the whole
pipeline with it, headless. Every command reads its config from
`radio.toml` and flags, prints human output by default or `--json` for
agents, and returns 0 on success, 1 on validation or content errors and 2 on
environment errors (missing engine, network). The gpui studio calls the same
library functions.

Thin commands over `radio_core` / `radio_render` / `radio_sync`:

| Command | Does |
| --- | --- |
| `radio ingest <manifest>` | Track keys, then writes `content/coverage.json` |
| `radio validate [path]` | Schema and rules; non-zero exit on errors (used in CI) |
| `radio plan` | Lists approved segments that have no clip, with their render keys |
| `radio render [--engine qwen\|sherpa] [--kind news]` | Renders pending clips (takes the GPU lock) |
| `radio package [--embedded]` | Builds the catalog, uploads clips, publishes the revision |
| `radio gc [--dry-run]` | Applies retention and deletes orphan objects |
| `radio sync-serve` | Local-mode server with the sync protocol |
