# Sync protocol (v1, draft)

All endpoints need HTTPS and `Authorization: Bearer <device token>`. The
token is revocable and kept in the OS secure storage. The server is the
Cloudflare Worker (R5). `radio sync-serve` implements the same API for local
mode.

## Flow when the user taps "Sync radio"

1. `POST /v1/library` with a `library_delta` (or the full manifest). The body
   includes an `op_id`, so retries are idempotent. Response:
   `{revision}`. If the base revision is unknown, the response is
   `409 {need: "full"}`.
2. `POST /v1/plays` with `{install_id, counts: {segment_id: total_valid_plays}}`,
   cumulative totals. The server keeps `max(previous, received)` per
   (install, segment), so a retry or an out-of-order delivery cannot double
   count. A play is valid when ≥90% of the clip was heard.
3. `GET /v1/catalog` with `If-None-Match: <etag>`. The response is `304`, or
   `200` with the catalog (below), gzip-compressed.
4. The client computes the diff: it downloads missing `clip` hashes with
   `GET /v1/clips/<sha256>` (at most 4 at a time, into a temp file, verifying
   SHA-256 before activating). It activates the new catalog only when every
   clip is present, and then deletes local clips that are not listed.
5. While offline, the client hides news past `expires_at` or past `max_plays`
   local plays.

Pending play counts stay on the device until the server acknowledges them.

## Catalog

Catalog entries can carry the segment's optional [`fits` constraints](content-schema.md#segment)
for matching against adjacent track metadata. The embedded pack uses the same field.

```json
{
  "schema_version": 1,
  "revision": "2026-11-29T12:00:00Z",
  "generated_at": "2026-11-29T12:00:00Z",
  "stations": [
    {
      "id": "es",
      "name": "Sobredosis FM",
      "slogans": ["En tu frecuencia."],
      "lang": "es-419",
      "talk_every_songs": [3, 5],
      "station_id_every_min": 20
    }
  ],
  "personas": [{"id": "es_h1", "name": "es_h1", "alias": "Fogón", "role": "host", "station": "es"}],
  "aliases": {"yt-v1:dQw4w9WgXcQ": "meta-v1:3f9a..."},
  "track_fits": {"meta-v1:3f9a...": {"energy": 4, "moods": ["playful"]}},
  "segments": [
    {
      "id": "seg_01JF8Z3K7Q2W5X",
      "kind": "trivia",
      "station": "es",
      "persona": "es_h1",
      "tracks": ["meta-v1:3f9a..."],
      "slot": null,
      "placement": "any",
      "talk_over": true,
      "clip": "sha256:9b1c...",
      "bytes": 31877,
      "duration_ms": 8120,
      "expires_at": null,
      "max_plays": null,
      "tags": [],
      "draft": false
    }
  ]
}
```

- Readers ignore unknown fields. Empty `tracks` identifies a generic entry.
- Station `name` and `slogans` come from the station config. The optional
  persona `alias` is its on-air name. Older catalogs may omit these fields.
- Station hints come from `content/station/<id>/station.json`. The scalar
  station-ID interval is the midpoint of the configured range, rounded down.
- Aliases map provisional `yt-v1` and `file-v1` keys to `meta-v1` keys.
  High- and medium-confidence identity overrides supply aliases. Resolved
  manifest rows also supply aliases from their YouTube IDs and from their
  filename titles and durations. Manifest evidence takes precedence over
  overrides. For tags corrected on a known video, the YouTube alias and
  per-song segment targets both use the
  [retained key](library-manifest.md#track-key). Sentio looks up the video ID
  from the source URL or a SHINO Opus filename before hashing the tags.
  A phone with neither uses the tag hash. An alias with conflicting manifest
  targets is omitted. Heard counts use the segment ID and carry across tag edits.
- The optional `track_fits` map carries energy and moods by resolved
  track key for tracks in scope with either field populated. File tags
  take precedence over [identity overrides](content-schema.md#identity-override)
  for each field. Missing energy is null and missing moods are an empty array.
  Playback can look up the resolved track key here to fill missing local values.
- The studio and the history read script text
  from git.
- Synced catalogs include approved, non-low-confidence segments whose tracks
  are in the registered devices' library union, plus untargeted entries.
  The phone enforces expiry and play caps.
- The embedded app pack (generic, station_id, bit) uses the same catalog shape
  with `"embedded": true`, and is never deleted by sync.

| Kind or generic slot | `placement` | `talk_over` |
| --- | --- | --- |
| `intro`, `generic` with slot `next_up` | `before` | `true` |
| `outro`, `generic` with slot `just_played` | `after` | `true` (over the outgoing track's instrumental ending only) |
| `trivia` | `any` | `true` |
| Track-targeted `dialogue` | `intro` maps to `before`, `outro` to `after`, omitted or `any` to `any` | `false` |
| `station_id`, `bit`, untargeted `dialogue`, `bridge`, `news`, other generic slots (`back_to_music`, `morning`, `late_night`) | `any` | `false` |

Readers default a missing catalog `placement` to `any`. Track-targeted
dialogue competes in the existing track-specific pools, with any `fits`
evaluated against the targeted adjacent track. Fact references stay in the
source content.

For entries that allow talk-over, the phone uses the rendered duration and
the next track's vocal start. The clip plays between tracks when the vocal
start is unknown or the clip plus 600 ms exceeds the available intro.

## Offline bundles

```powershell
radio package --out out/bundle-p016 --station es --station en `
    --tracks-from library/dev_windows_main.json --playlist "Playlist 016" `
    --exclude-news --qc-report out/render-batches/<timestamp>.qc.json --json
```

The command reads `content/` and `out/cache/` by default. `--content` and
`--cache` override these paths. The bundle contains `catalog.json` and
`clips/<sha256>.ogg`, with one copy per digest. The catalog's `clip` field
has the `sha256:` prefix. Repackaging replaces the catalog after writing the
referenced clips. Use `--qc-report` to require a passing QC result for each segment ID and
digest. In that mode packaging also cleans up unreferenced digest-named
files after writing the catalog. It reuses identical clip files already in
the bundle.

With no track filter, the bundle includes eligible content for all tracks
and uses manifests in `library/` for aliases when available.
`--tracks-from` accepts a manifest file or a folder name (the final path
component, matched against playlist membership in `library/`). Combine a
manifest file with `--playlist` to scope membership to that file. Untargeted
entries remain eligible, and all targets of a multi-track segment must be in
scope. `--include-drafts` adds non-low-confidence drafts with `draft: true`
for demo bundles only. Rejected and superseded entries are excluded.

Missing cache entries or clip files are skipped and reported in
`missing_clips`. Exit 0 means the bundle was written, including partial
bundles. Exit 1 means input validation failed. Exit 2 means an input could
not be read, the cache is corrupt, or the bundle could not be written.

## Server state (D1)

`devices`, `library_tracks(device, key, present, removed_at)`,
`plays(install, segment, total)`, `segments_active`,
`clip_refs(hash, segment)`, `clip_reservations(hash, until)`,
`catalog_revisions`. Retention rules: `docs/PLAN.md` §4.
