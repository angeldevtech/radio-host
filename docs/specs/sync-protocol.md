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
  "revision": 1842,
  "generated_at": "2026-11-29T12:00:00Z",
  "personas": [{ "id": "vale", "name": "Vale", "role": "host" }],
  "segments": [
    {
      "id": "seg_01JF8Z3K7Q2W5X",
      "kind": "trivia",
      "persona": "vale",
      "tracks": ["meta-v1:3f9a..."],
      "slot": null,
      "clip": "sha256:9b1c...",
      "bytes": 31877,
      "duration_ms": 8120,
      "expires_at": null,
      "max_plays": null,
      "tags": []
    }
  ]
}
```

- Text is not included (it saves space). The studio and the history read text
  from git.
- The catalog includes only segments whose tracks are in the union of the
  registered devices' libraries, plus generic, station_id, bit and live news.
- The embedded app pack (generic, station_id, bit) uses the same catalog shape
  with `"embedded": true`, and is never deleted by sync.

## Server state (D1)

`devices`, `library_tracks(device, key, present, removed_at)`,
`plays(install, segment, total)`, `segments_active`,
`clip_refs(hash, segment)`, `clip_reservations(hash, until)`,
`catalog_revisions`. Retention rules: `docs/PLAN.md` §4.
