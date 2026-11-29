# radio_core

Pure domain logic, without I/O. Sentio reuses it.

- `track_key`: normalization + `meta-v1` key (spec: `docs/specs/library-manifest.md`).
- `model`: Segment, Persona, Station, Catalog, LibraryManifest (serde, v1).
- `validate`: schema + semantic rules (`docs/specs/content-schema.md`).
- `coverage`: what each track has and is missing.
- `retention`: which segments are active, given the library union, plays and time.
- `catalog`: build a catalog and diff two catalogs (clips to fetch or delete).
- `pick` (later, for Sentio): pick the next segment for a gap (rotation
  without replacement, frequency caps, expiry).
