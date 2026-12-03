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
      "recording_mbid": null,
      "energy": 4,
      "moods": ["energetic", "playful"],
      "bpm": 122.5,
      "vocal_type": "vocal",
      "explicit": false,
      "metadata_source": "tags",
      "youtube_id": "cR2XilcGYOo",
      "filename_title": "...",
      "filename_artist_hint": null,
      "playlists": ["Playlist 001"],
      "needs_identity": false
    }
  ]
}
```

- No paths or URIs. `local_track_id` exists only so the phone can map the
  track back.
- `metadata_source` is `tags` for complete artist and title tags, `filename`
  for provisional metadata, or `identity` for metadata supplied by an
  [identity override](content-schema.md#identity-override).
  Existing v1 manifests may omit the additions. Their source defaults to
  `tags`, playlist membership to an empty list, and `needs_identity` to false.
- The scanner extracts a trailing bracketed YouTube ID (11 ASCII letters,
  digits, underscores or hyphens). `filename_title` is the filename stem
  with the ID and bracketed labels such as `[Official Audio]` removed.
  Other bracketed text is preserved. In `X - Y`, `X` becomes an
  optional `filename_artist_hint` and the cleaned stem stays intact.
- The scanner reads SHINO's Vorbis comments `ENERGY` (integer 1–5),
  repeated `MOOD` (free text), `BPM` (positive decimal), `VOCAL_TYPE`
  (text), and `EXPLICIT` (`1` for true or `0` for false). Mood labels are
  lowercased, trimmed, deduplicated, sorted, and empty labels are discarded.
  These fields are optional in v1. Missing values appear in scan output
  as null, or as an empty array for `moods`.
- `playlists` contains the sorted, unique names of the containing folders.
  Copies with the same key or YouTube ID are deduplicated across scan
  roots, including chains of matches. Tagged metadata wins, with a retained
  key preferred among tagged copies. Remaining ties use the
  first copy in root argument order and then sorted traversal order.
  Another copy can supply energy or moods when the representative lacks them.
- When `radio scan` writes over a v1 manifest for the same library ID, it
  matches each file's YouTube ID to a unique previous row before deduplication.
  Previous `metadata_source: identity` rows retain their artist, title, key
  and source. For rows with complete current and previous tags, the scan
  retains the previous `track_key` and reads the current artist and title
  from the file. If those tags hash to a different key, the row has an
  optional `key_metadata: {"artists": [...], "title": "..."}` object with the
  original hash inputs. The validator requires a valid YouTube ID and
  verifies the retained key against those inputs. A later scan carries the
  same key through further tag edits. If the tags hash to the original key
  again, it omits `key_metadata`. The scan reports the number of such rows
  as `retained_keys` in JSON.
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
- Ingest and package use the retained key for rows across manifests with the
  same YouTube ID and the same current tag hash when a single retained key
  matches. This preserves coverage and playlist scope when another device
  computes a fresh key from the corrected tags.

Tracks without both artist and title tags have `needs_identity: true` and use
`yt-v1:<youtube_id>` if available. Otherwise the key is
`file-v1:<hex sha256(compact UTF-8 JSON array [normalized filename_title, duration_seconds])>`.
The title uses the same normalization as a metadata key. Duration is rounded
to the nearest second, with half seconds rounded up.

`radio ingest` applies identity overrides in memory. For a provisional track
it computes the same `meta-v1` key as a later scan of matching tags. Resolved
tracks keep their keys. Energy and moods come from file tags first, then an
applicable [identity override](content-schema.md#identity-override). Missing
energy is unknown and missing moods are empty.

Ingest writes resolved tracks to `coverage.json` under `tracks` and unresolved
tracks under `needs_identity`. `radio identify-queue` uses the same inputs
and orders unresolved tracks by descending playlist count, then ascending key.
