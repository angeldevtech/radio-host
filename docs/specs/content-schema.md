# Content schema (v1)

Everything under `content/` is UTF-8 JSON. One file per subject keeps diffs
small and lets routines run without conflicts.

```
content/
  station/<station>/station.json        name, slogans, language, eligibility, frequency hints
  station/<station>/baseline.json       optional generic baseline budget and writing inputs
  station/baseline-topics.json           shared bank of evergreen premises and editorial angles
  station/news-interests.json           topics with include/exclude, timezone, budget, feeds (shared by both stations)
  personas/<persona>.json               host sheet + voice spec (persona.station says where it works)
  personas/<persona>.ref.wav            optional voice reference (only allowed audio in git, ≤ 2 MB)
  generic/<station>/<file>.json         array of generic segments for a slot or baseline chunk
  songs/<kk>/<track_key_hex>.json       one file per track: {track, segments[]} (segments of all stations)
  identity/<sanitized-key>.json        verified metadata for a provisional track
  news/<station>/<yyyy>/<mm>/<yyyymmdd>.json  segments of a day
  coverage.json                         written by `radio ingest`, read by routines (per station counts)
```

`<kk>` is the first two hex characters of the key (sharding). Stations start
as `es` and `en`. Persona ids are `es_h1`, `es_h2`, `es_h3`, `en_h1`,
`en_h2` and `en_h3`.

## Segment

```json
{
  "id": "seg_01JF8Z3K7Q2W5X",
  "kind": "trivia",
  "station": "es",
  "persona": "es_h1",
  "lang": "es-419",
  "text": "¿Sabías que este tema se grabó en una sola toma? ...",
  "turns": null,
  "targets": { "tracks": ["meta-v1:3f9a..."], "slot": null },
  "facts": [
    { "claim": "Se grabó en una sola toma", "category": "recording",
      "volatile": false,
      "sources": ["https://..."], "checked_at": "2026-11-29" }
  ],
  "confidence": "high",
  "status": "approved",
  "expires_at": null,
  "max_plays": null,
  "tags": ["funny"],
  "created_at": "2026-11-29T10:00:00Z",
  "created_by": "routine:trivia",
  "supersedes": null
}
```

| Field | Rules |
| --- | --- |
| `id` | `seg_` + ULID. Never reused. Stable across edits that keep the meaning. A new fact gets a new id plus `supersedes`. |
| `kind` | `intro`, `outro`, `trivia`, `bridge`, `news`, `station_id`, `generic`, `bit`, `dialogue` |
| `station` | A configured station ID. The persona must belong to that station, and `lang` must match the station's language. |
| `persona` | Must name a host from the segment's station, including for news. For `dialogue`, it is `null` and `turns` is `[{persona, text}]`. |
| `lang` | BCP 47; default `es-419`. |
| `text` | Plain text, spoken as written. Numbers and acronyms are spelled the way they should be said when that is ambiguous. No SSML. Optional delivery tags from this closed set only: `[laughs]`, `[whispers]`, `[excited]`, `[sighs]`, `[pause]`; at most 2 per segment. Tags do not count toward the length limit. Length limit by kind (below). |
| `targets` | `tracks`: track keys (1 for intro/outro/trivia, 2 for bridge). `slot`: generic slot id. Both empty for news, station_id and bit. |
| `fits` | Optional adjacent-track constraints for generic lines, IDs, bits and dialogue. An omitted or null value is neutral. |
| `placement` | Optional for a dialogue targeting only the track in its song file. Use `intro` before the track, `outro` after it, or `any` on either side. Omission or null means `any`. Other kinds and untargeted dialogue use their existing playback rules. |
| `uses_facts` | Optional list of references for a segment targeting only the track in its song file. Each reference records the source segment's ID, the one-based fact number and the date the source fact was checked. |
| `facts` | Required for `trivia`, `news` and `bridge`; each has ≥1 `sources` URL and `checked_at`. `volatile: true` for awards, charts and "latest" claims (refreshed after 30 days). |
| `confidence` | `high` / `medium` / `low`. `low` is never rendered. |
| `status` | `draft` → `approved` → (`superseded` / `rejected`). Routines write `draft`; CI or the studio promote it. Auto-approve: `high` confidence plus validate pass. |
| `expires_at` | Required for `news` (default: published date + 48 h). Also set a deadline for generic pieces tied to a timely event. |
| `max_plays` | `news`: 3. Otherwise `null`. |

Use `fits` for lines that describe the adjacent song, including `next_up`,
`just_played`, `back_to_music`, and bits or IDs that refer to dancing or
the music's energy. Sentio tests `just_played` against the previous track
and `next_up` and `back_to_music` against the next track. Use the next
track for fitted bits, IDs, and generic dialogue outside those slots.

```json
{
  "energy": [4, 5],
  "moods": ["playful"],
  "not_moods": ["sad"],
  "genre_families": ["latin_urban", "electronic_dance"],
  "tempo": ["mid", "fast"]
}
```

Each member can be omitted or set to null. The energy range is inclusive
and must satisfy `1 <= min <= max <= 5`. If `moods` is supplied, at least
one label must match. If `not_moods` is supplied, none may match. Mood
comparisons ignore case and surrounding whitespace. For `genre_families`
and `tempo`, at least one listed value must match the track's family or
tempo band respectively. An empty array matches no track. All supplied
constraints must pass. A required family or tempo with missing track data
makes the clip ineligible. A supplied energy range must include 3 when
track energy is missing. Genre and tempo constraints can be used without
energy data when the segment has no energy range.

Families are assigned in the priority below across all of a track's genre
tags. Compare complete labels ignoring ASCII case and surrounding whitespace.

| Family | Genre labels |
| --- | --- |
| `latin_urban` | Latin Music, Latin Pop, Reggaeton, Dembow, Trap Latino, Bachata, Salsa, Cumbia, Regional Mexican |
| `asian_screen` | Asian Music, J-Pop, K-Pop, City Pop, Anime, Films/Games, Film Scores, Soundtrack |
| `rock_alt` | Rock, Hard Rock, Metal, Alternative, Punk, Grunge |
| `hiphop_rnb` | Rap/Hip Hop, Hip-Hop, Trap, Grime, R&B, Contemporary R&B, Soul & Funk |
| `electronic_dance` | Dance, Electro, Techno/House, House, Electro House, Big Room House, EDM, Disco, Drum & Bass, Dubstep, Trance, Hardstyle |
| `pop` | Pop, International Pop, Indie Pop, Indie Pop/Folk |
| `other` | At least one nonblank genre tag and no match above |

Tracks without a nonblank genre tag have an unknown family. Tempo uses the
stored positive, finite BPM. The bands are `slow` below 90, `mid` from
90 inclusive to 125 exclusive, and `fast` at 125 and above.

The catalog carries `fits` with the clip. Sentio derives the track's family
and tempo band from its local library genres and BPM. Sentio's Rust booth
preserves playback eligibility for existing entries that supply neither new
field.

Keep most generic lines energy-neutral. Dance and party lines need
`"energy": [4, 5]`. Use a lower range such as `[1, 2]` for mellow or sad
lines. Keep references to the previous and next song consistent with the slot.

If a dialogue riffs on a fact already recorded for its song and station, cite
the original in `uses_facts` and keep the claim and sources in the original:

```json
"uses_facts": [
  { "segment_id": "seg_00000000000000000000000003", "fact": 1, "checked_at": "2026-11-29" }
]
```

The source must be another draft or approved segment with medium or high
confidence that targets the same track alone and belongs to the same station.
Keep existing fact positions stable. If a fact changes meaning, supersede its
segment and give the revised claim a new segment ID. When a source is rejected,
superseded, removed, lowered to low confidence, or given a new check date,
`radio validate` reports an error on each active dependent script. Review the
script and update the reference, revise the script, or retire it. Rejected and
superseded scripts preserve their historical references.

`radio facts` numbers structurally valid sourced claims per track and station
in song-file order. The display number selects a claim from this list. Each
entry also gives the claim's position in its source segment as `fact`.
The [song queue](../review/song-queue.md) can supply optional editorial
`sensitive` and `notes` fields for the track. They are not content limits;
the owner's only limits are in `agents/style/host-rules.md`.

The [header text importer](../../crates/radio_cli/README.md#import-scripts)
resolves these display numbers when it builds a draft's `uses_facts`
references. It copies the source fact's ID, index, and check date at import.

A `payoff:<shape>` tag classifies the ending. The supported shapes are
`escalation`, `reversal`, `deadpan`, `literal`, `callback`, `self_own`,
`pride`, `counter_roast`, `misunderstanding`, `expert`, `statistic`,
`broken_list`, `topper`, `caught`, and `sincere`. Validation rejects other
`payoff:` values. [`radio dialogue-report`](../../crates/radio_cli/README.md#dialogue-quotas)
counts each shape at most once per dialogue for the station's quota.

Draft and approved scripts must respect the speaking host's
[veto list](../../agents/hosts/vetoed.json). Validation checks each spoken line
for whole words and phrases, folding case and ignoring delivery tags and
paired title quotes. The [veto entry format](../../agents/hosts/README.md#veto-entries)
defines accent handling, positional rules and adjacent-word exceptions.

`radio validate` emits an `unspeakable_text` warning for a draft or approved
segment when its `text` or a dialogue turn's `text` contains `//`, a word
character followed by exactly two dots (`..`), a `?` between two word
characters, or any of `\`, `|`, `#`, `*`, `_`, `~`, `^`, `<`, `>`, `@`, `$`, `%`.
Word characters here are Unicode letters and numbers and `_`. The warning
includes the file, segment ID, and first matching snippet. Write those parts
as the host should say them. The delivery tags listed above and the `{station}`
placeholder are allowed. Ellipses (`...` or `…`) and ordinary question marks
at the end of a question are allowed.

Use `release` for release dates, albums, and release context. Other song
fact categories include `recording`, `chart`, `award`, `sample`, `cover`,
`collaboration`, `film-tv`, `meaning`, and `anecdote`. News categories
include `event`, `live/festival`, `patch`, `product`, and `tournament`.

Keep disclaimers such as “inventado”, “ficticio”, and “this is made up” out
of spoken text. Comedic bits may reference real public figures. Trivia and news
facts require sources. Avoid invented claims about real people and any
defamatory material.

### Length limits (characters of `text`; about 15 chars ≈ 1 s)

| Kind | Max | Target |
| --- | --- | --- |
| `station_id` | 120 | 3–6 s |
| `generic`, `intro`, `outro` | 220 | 5–12 s |
| `trivia`, `bridge`, `bit` | 400 | 8–25 s |
| `news` | 350 | 10–25 s (a brief/teaser, not an article) |
| `dialogue` | 900 total | ≤ 60 s |

### Per-track rules

- Per track and eligible station, at least four `approved` non-low segments
  are required (an `intro`, an `outro`, a `trivia` with a `release` fact,
  and a separate `trivia` with a different fact). The same fact may be told on
  both stations in each station's language and style.
- `radio validate` warns about coverage shortfalls and when the number of
  approved, non-low intros, outros, and trivia segments exceeds 15 for a
  track and station. Each must target that track alone. Validation uses
  wildcard stations for these warnings because song files lack track
  languages. Ingest uses the library manifest to determine eligibility.
- `coverage.json` reports `intro`, `outro`, `trivia`, `release_trivia` (a
  subset of `trivia`), `distinct_facts` (unique trivia claims), and `missing`
  (how many segments would complete that station's minimum). Track entries
  can also carry `energy` and `moods` from the manifest or identity override.
- Within a station, active segments for the same track must use different
  claims. Quote at most a few words of lyrics.

## Song file

```json
{
  "track": { "key": "meta-v1:3f9a...", "artists": ["..."], "title": "...",
             "album": "...", "year": 1998, "recording_mbid": null },
  "segments": [ ... ]
}
```

Keep existing song filenames, keys and segment IDs after tag corrections.
When creating a song file from coverage, copy the full `track` object,
including `key_metadata` if present. It contains the original `artists`
and `title` used to validate the key. The top-level track metadata in that
object describes the current recording.

## Identity override

```json
{
  "provisional_key": "yt-v1:cR2XilcGYOo",
  "artists": ["Skrillex", "Sirah"],
  "title": "Bangarang",
  "sources": ["https://www.youtube.com/watch?v=cR2XilcGYOo"],
  "checked_at": "2026-11-29",
  "confidence": "medium",
  "resolved_by": "routine:identify"
}
```

Save this example as `identity/yt-v1_cR2XilcGYOo.json`. Replace the colon
in the provisional key with an underscore to form the filename. Preserve
artist order and provide one artist per array element. Optional fields are
`album`, `year`, `genres`, `languages`, `energy` (integer 1–5), and
`moods` (array of strings normalized as in the library manifest). The override
must have at least one HTTP(S) source URL and a `YYYY-MM-DD` check date. Confidence uses the
segment enum. High and medium confidence overrides resolve tracks during
ingest. Low confidence leaves the track in the queue and supplies no metadata.

On an already-resolved track, an override can fill `energy` and `moods`
through the same aliases used by the catalog. Unambiguous YouTube ID or
filename-and-duration evidence takes precedence over the key computed from
the override's artist and title. A YouTube override takes precedence over
a filename override for each field. The track retains its existing key
and identity. Each field uses the manifest's file tags when present, then
the override, for both provisional and resolved tracks.
Omitted or null override values leave missing energy unknown and missing
moods empty.

## Tag correction batches

Save a JSON array under `content/tag-corrections/<batch>.json`. Each entry
has the following fields. The [example batch](../../fixtures/valid/tag-corrections/example.json)
shows the complete format with synthetic data.

| Field | Requirement |
| --- | --- |
| `youtube_id` | The 11-character, case-sensitive video ID that SHINO uses to target the recording. |
| `track_key` | The Radio `meta-v1:` key at research time, or `yt-v1:<youtube_id>` for a provisional track. The key records provenance. SHINO locates the file by its video ID. |
| `set` | One or more tag names mapped to arrays of non-blank strings. Use one value for `TITLE`, `ALBUM`, `ALBUMARTIST` and `VERSION`. For `ARTIST`, use one value per credited artist in release order. Supply the release year as one four-digit string under `DATE` or `YEAR`. The latter is an alias for SHINO's `DATE`. |
| `sources` | One or more HTTP(S) URLs supporting the corrections. |
| `checked_at` | The date the sources were checked, in `YYYY-MM-DD`. |
| `confidence` | `high` to propose a write or `low` to record an uncertain finding. |
| `note` | A short explanation distinguishing the recording or release and the evidence for the changes. |

Each field in `set` replaces that tag's complete value list. Omit fields
that need no correction. High-confidence entries for the same video ID and
tag must agree, including when one uses `YEAR` and the other uses `DATE`.
`radio validate` checks the batches alongside the other content. See the
[apply workflow](../tag-corrections.md) for manual override conflicts.

## Persona

```json
{
  "id": "es_h1",
  "name": "es_h1",
  "station": "es",
  "role": "host",
  "alias": "",
  "style_reference": "Satirical Puerto Rican urbano commentator",
  "lexicon": ["corillo"],
  "signature_takes": true,
  "personality": "Energética, burlona, ama los 2000s ...",
  "catchphrases": [{ "text": "...", "max_per_hour": 1 }],
  "avoid": ["política partidaria"],
  "pronunciation": { "Beyoncé": "bi-ion-sé" },
  "voice": {
    "engine": "qwen3-tts",
    "model": "Qwen3-TTS-12Hz-1.7B-VoiceDesign",
    "mode": "design",
    "design_prompt": "Voz brillante, ritmo rápido, acento puertorriqueño ligero",
    "speed": 1.0,
    "seed": 1234
  }
}
```

Each configured station has exactly three personas, all with role `host`.
Any of the station's hosts can voice its news.

| Optional field | Type | Meaning |
| --- | --- | --- |
| `alias` | string | On-air name. It may be empty until the owner chooses. |
| `style_reference` | string | Free text for writers describing the public on-air vibe. |
| `lexicon` | array of strings | Words and slang the host uses. |
| `signature_takes` | boolean or short string | Whether the host sometimes adds a first-person opinion about the song in character. A string can describe how. |

Describe original voice qualities in `voice.design_prompt`. Keep public
style references in the writing sheet. Never clone a real person's voice
or design a voice to imitate one. An optional reference can come from an
original synthetic voice.

For voices selected by a provider ID, `voice_id` is optional.
`settings` is an optional object for engine-specific parameters.

## Station

```json
{
  "id": "es", "name": "es", "lang": "es-419",
  "slogans": ["..."],
  "eligibility": { "track_languages": ["*"] },
  "hints": { "talk_every_songs": [3, 5], "station_id_every_min": [15, 25],
             "news_max_per_hour": 1 }
}
```

`hints` are suggestions. Sentio's scheduler owns the final decision.

Station IDs start with a lowercase ASCII letter or digit and can also contain
hyphens and underscores. A station has three distinct host personas. Without
a baseline config, use `<station>_h1` through `<station>_h3` for their IDs.

## Station baseline

`station/<station>/baseline.json` pins the station's writing budget. See the
[future-station fixture](../../fixtures/valid/station/fr/baseline.json) for a
complete example with a custom roster.

| Field | Rules |
| --- | --- |
| `schema_version` | `1`. |
| `station`, `lang` | Match the directory's station ID and the BCP 47 tag in `station.json`. |
| `hosts` | Three distinct IDs from `personas/`, all on this station. Their order is used for writing assignments. |
| `pools` | Positive integer totals keyed by `station_id` (required), `bit`, `dialogue` or a generic slot such as `next_up` or `morning`. A generic slot becomes a `kind: "generic"` assignment. |
| `formats` | For each budgeted `bit` or `dialogue` pool, a map of format keys to clip totals. Each map adds up to its pool. `fake_ad`, `call_in` and `skit` can work in either pool. Use `riff` for a single-host take and `exchange` for a host conversation. |
| `topics` | Allow list keyed by topic category with positive integer quotas. Each key comes from the shared bank, which must provide enough eligible seed IDs for the station's quota. The sum equals the total bit and dialogue budget. |
| `deny_topics` | Editorial exclusions. Always include `politics`, `religion`, `tragedies` (real atrocities and disasters with real victims, such as the Holocaust, genocides, terrorist attacks) and `defamation` (made-up claims about real people stated as fact). Dark humour, drugs, sex and explicit language are allowed. The routine applies these to the spoken premise. |
| `fits` | Array of unique buckets with a positive `target` and optional `genre_family` and `tempo` (one value per axis). Omit both axes for the neutral bucket. Targets sum to all pools, with more than half neutral. |
| `fitted_pools` | Pool keys eligible to receive fitted assignments. Their combined capacity covers all fitted targets. Keep station IDs in the neutral pool. |
| `flavors` | Nonempty list of station-specific writing directions. The planner includes one in each assignment. |

An editorial assignment puts three machine-readable strings in the segment's
ordinary `tags` array. For example,
`["format:skit", "topic:sports", "seed:imaginary-relay/first_attempt"]`.
Keep the assigned tags together and use each full seed ID once per station,
including across rejected, superseded and expired content. Existing generic
scripts without these tags still count by pool and fit, and can be classified
when their premise matches an unused seed. Station IDs, dayparts and
transitions need no seed.

The `es` and `en` configs include `adult_life` with 200 clips apiece.
Use `topic:adult_life` with a matching seed ID for adult relationships,
sex between adults, nightlife, drinking, weed, money and work, bodily
mishaps, housing and adult confessions.

`station/baseline-topics.json` contains `schema_version: 1`, an `angles` map
from stable keys to comedy formats (the engine of the joke, such as a hot
take, a ranking or a mock news flash), and `categories`, a nested map of
category keys to maps of premise keys and seeds. Premise keys are unique
across categories. The work queue uses `<premise-key>/<angle-key>` as a seed
ID. Keep keys stable after use. Quota, category, format, premise and angle keys
use the same character rules as station IDs.

A seed is either a prompt string or an object:

```json
{
  "prompt": "Navidad boricua: lechón, pasteles, parrandas at two in the morning",
  "stations": ["es"],
  "angles": ["nostalgia", "confession", "call_in"],
  "expires_at": "2027-01-20T00:00:00Z"
}
```

| Field | Rules |
| --- | --- |
| `prompt` | Required, nonblank. A concrete, recognizable topic, not an abstract premise. |
| `stations` | Optional nonempty list of unique station IDs. Other stations never receive the seed. Omit for both. |
| `angles` | Optional nonempty list of unique keys from `angles`. Only these pairings become seed IDs. Omit for all. |
| `expires_at` | Optional RFC 3339 time. `next` and `status` stop offering the seed after it, and the assignment carries it for the script's own `expires_at`. Validation still accepts tags from expired seeds. |

The planner's pool `format` (`fake_ad`, `call_in`, `skit`, `riff`, `exchange`)
is the delivery shape and the angle is the comic engine. They combine freely:
a `fake_ad` with a `ranking` angle ranks the product's features, and a solo
`riff` with a `call_in` angle reads a listener's voice note. The capacity
check counts a station's seed IDs without expiry. A tag on another station's
seed or on an angle the seed excludes fails validation.

A neutral script omits `fits` (or sets it to null). A fitted script counts
toward one matching bucket when its family and tempo fields are exactly the
assigned singleton arrays, with any unspecified axis omitted or null.
Energy and mood constraints may narrow that bucket further. Multi-value
genre or tempo filters and energy-only or mood-only fits without a matching
bucket appear as unbudgeted fits in the report.
