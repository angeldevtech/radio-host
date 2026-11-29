# Library manifest (v1)

Exported by Sentio (phone or Windows) and sent on "Sync radio". It is stored
in the private repo as `library/<library_id>.json` (the owner allows this),
so routines and CI can read it. `content/coverage.json` is derived from the
union of all manifests.

```json
{
  "schema_version": 1,
  "library_id": "dev_8c1f...",
  "generated_at": "2026-11-29T10:00:00Z",
  "tracks": [
    {
      "local_track_id": 412,
      "track_key": "meta-v1:3f9a...",
      "title": "...",
      "artists": ["...", "..."],
      "album": "...",
      "year": 1998,
      "genres": ["..."],
      "languages": ["es"],
      "version": null,
      "duration_ms": 215000,
      "recording_mbid": null
    }
  ]
}
```

- No paths or URIs. `local_track_id` exists only so the phone can map the
  track back.
- Delta form (`library_delta`): `{base_revision, op_id, added[], changed[], removed[]}`
  with the same track object. The full form is used on the first sync or when
  the base revision is lost.

## Track key

```
meta-v1:<hex sha256( json_array([ [artist_1, ..., artist_n], title ]) )>
```

Each string is normalized with Unicode NFKC, full casefold, trimmed, with
inner whitespace collapsed to one space. Accents and version text such as
"(Live)" or "- Remastered 2011" are kept. Artist order is the tag order.

- The recording MBID, when present, is stored as an alias, and matching prefers
  it.
- Two tracks with the same key (duplicates, live vs studio with identical tags)
  share content, which is acceptable.
- The reference implementation lives in `radio_core::track_key`. Sentio must
  use the same function (shared crate), not reimplement it.
