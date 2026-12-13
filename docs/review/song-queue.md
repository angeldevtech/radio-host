# Song queue

In this public copy, [song-queue.json](song-queue.json) holds the queue rows
for the 50 tracks of the sample library. Every one of them meets the approved
segment minimum on both stations. The coverage report also includes the
example manifest.

The batch, genre, language and flag tables below describe the full private
scan (871 tracks) that the writer routines worked through in December 2026.
They are kept as a record of that process.

Each row may include `"sensitive": true` and `"notes": "…"` for editorial
guidance, such as a title ambiguity. They are not content limits: the owner's
only limits are in `agents/style/host-rules.md`, and on 2026-12-05 the
earlier "avoid jokes about…" notes were removed. Omission means false and no notes. These fields are shown by
`radio facts` and `radio dialogue-report` and do not change track eligibility.
The queue index is the one-based position in the JSON `tracks` array, across
all batches. The initial notes come from the
batch 02 and batch 03
dialogue reviews.

## Batches

Each track is assigned to its earliest numbered playlist. The SHINO tag plan supplies
its position within that playlist. The JSON retains every playlist membership from
the scan. Batches contain 38–39 tracks and can span playlist boundaries.

| Batch | Tracks | Playlist range | Flagged |
| --- | --- | --- | --- |
| 01 | 39 | Playlist 002 | 7 |
| 02 | 39 | Playlist 002–003 | 8 |
| 03 | 39 | Playlist 003–004 | 10 |
| 04 | 39 | Playlist 004–005 | 9 |
| 05 | 39 | Playlist 005 | 12 |
| 06 | 39 | Playlist 005–006 | 18 |
| 07 | 39 | Playlist 006–007 | 14 |
| 08 | 39 | Playlist 007–008 | 11 |
| 09 | 39 | Playlist 008–009 | 12 |
| 10 | 39 | Playlist 009 | 13 |
| 11 | 39 | Playlist 009–010 | 13 |
| 12 | 39 | Playlist 010–011 | 5 |
| 13 | 39 | Playlist 011–012 | 11 |
| 14 | 39 | Playlist 012–013 | 8 |
| 15 | 38 | Playlist 013 | 12 |
| 16 | 38 | Playlist 013–014 | 9 |
| 17 | 38 | Playlist 014–015 | 5 |
| 18 | 38 | Playlist 015–016 | 5 |
| 19 | 38 | Playlist 016 | 4 |
| 20 | 38 | Playlist 016 | 9 |
| 21 | 38 | Playlist 016 | 4 |

## Genre families

A track counts once. For multiple tags, the first matching family in the table
takes precedence. Latin includes reggaeton, and Asian pop includes city pop
and J-pop. The queue preserves the original genre tags.

| Family | Tracks |
| --- | --- |
| Soundtrack | 7 |
| Latin | 82 |
| Asian pop | 20 |
| Electronic and dance | 312 |
| Hip-hop and rap | 59 |
| Rock and alternative | 35 |
| R&B, funk and disco | 9 |
| Pop and folk | 53 |
| Other tagged genres | 4 |
| Untagged | 231 |

## Languages

Counts use every language tag on each track. A multilingual track can count
under more than one code. SHINO uses `und` for undetermined language.

| Tag | Tracks |
| --- | --- |
| und | 362 |
| eng | 306 |
| spa | 105 |
| jpn | 23 |
| kor | 12 |
| chi | 2 |
| por | 2 |
| rus | 1 |

## Tracks that may take extra research

199 unique tracks were flagged using the artist, title, genre, and SHINO
source title and version fields. The categories overlap. Treat these flags as
research prompts and confirm the specific recording before writing.

| Flag | Tracks |
| --- | --- |
| Missing or placeholder artist/title | 0 |
| Generic title or same normalized title on multiple library tracks | 45 |
| Cover marker | 6 |
| Remix, mashup, edit or related version marker | 157 |
| Anime, VTuber, Vocaloid or soundtrack marker | 16 |

## Track identity and metadata

The manifest retains the artist, title and key from existing song files for
17 demo tracks and four tracks from later playlists whose current SHINO tags
produce different keys. Those entries are marked `metadata_source: identity`.
The other metadata and playlist memberships come from the current file scan.
When rescanning into the existing manifest for this library, `radio scan`
carries forward the artist, title, key and metadata source for these 21
entries by matching their YouTube IDs.

The earlier demo manifest used 34 provisional YouTube keys. All 34 still identify
the same files through `youtube_id`. Their manifest entries now use the resolved
`meta-v1` keys already used by the song files.

BPM, language, YouTube ID and playlist are present for all 871 tracks. The scan
found genre on 622, album on 668, year on 595, energy on one and moods on two.
Missing fields stay empty.
