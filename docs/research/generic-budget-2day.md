# Two-day generic content budget

The owner approved the [1,710-clip station baseline](../station-baseline.md)
on 2026-12-02 using the host and imaging rate. This research records the earlier
estimate at the full event rate and the library distribution used for fits.

Build a **standalone bank of 1,953 usable generic clips per station**.
Budget **2,150 per station** for production, including 197 alternatives
weighted to the library. The baseline listener has **zero** per-song clips
and **zero** fresh news. Run the same budget independently in `es` and `en`.

## Demand over 48 hours

The [Cocoteo measurement](cocoteo-fm-baseline.md) found 74 distinct spoken
events in 6,548.021 s in the game-file reconstruction. Counting every ID,
commercial and bulletin gives `ceil(48 × 3,600 × 74 / 6,548.021) = 1,953`
plays. The host and imaging layer alone would need 1,505 at 31.34 events/h.
Using the full count lets original comedy and music talk fill the ad and
bulletin slots even on days with no news.

The 879 local tracks in the SHINO plan total 51.79 music hours
(212.1 s per track). At the lengths below, 40.68 short events/h use
about 7.2 minutes of airtime per hour, leaving about 14.9 tracks/hour in
continuous gap playback. With talk at 90% of the gaps, that implies
roughly three clips per active gap. For example, a music cue or reaction
can follow a bit or an ID. Play an occasional exchange by itself and leave
some gaps music-only. A scheduler with a hard one-clip limit per gap could
sustain about 15 events/h on this catalog. Sentio owns that playback choice
and any stacking, fade or overlap rules. The reconstruction's 10.24 spoken
min/h includes long ads and bulletins. The same event count with the shorter
scripts below leaves more time for music.

## Clips per station

The format split follows the reconstruction's frequent imaging and cues,
with shorter original bits and exchanges in commercial and news positions.
The split and the additional 10% inventory are planning choices. Spoken
duration is measured after synthesis.

| Rotation kind or slot | 48 h draws | `es` bank | `en` bank | Mean render target |
| --- | ---: | ---: | ---: | ---: |
| `station_id` | 500 | 550 | 550 | 5 s |
| `next_up` | 370 | 407 | 407 | 7 s |
| `just_played` | 100 | 110 | 110 | 7 s |
| `back_to_music` | 170 | 187 | 187 | 6 s |
| `bit` | 230 | 253 | 253 | 16 s |
| `dialogue` | 569 | 627 | 627 | 18 s |
| `morning` | 7 | 8 | 8 | 8 s |
| `late_night` | 7 | 8 | 8 | 8 s |
| **Total** | **1,953** | **2,150** | **2,150** | **10.7 s** |

A clip occupies one row. Within the 253 bits, plan for 150 booth/music or
pop-culture riffs, 75 mock ads or solo skits, and 28 one-voice listener or
dedication setups. Within the 627 dialogues, plan for 300 booth/music
exchanges, 150 pop-culture riffs, 100 mock ads or skits, and 77 listener
or call-in setups. Tag the primary format once for inventory. A second
format can inform the script without using another slot. Rotate all three
pairings and use all three hosts selectively when the third has a payoff.
Host exchanges are about 29% of the planned plays.

The current pack has 51 Spanish and 51 English drafts, including five
dialogues per station. The counts above are totals of distinct clips
available for playback. Existing drafts count after approval, rendering
and review for style, eligibility and near-duplicates. At the ceiling
where all 51 per station qualify, the additional production is 2,099 per
station. At the time of the scan, the generic JSON has zero approved
segments on either station.

### Rotation assumptions

- Each of the 1,953 floor clips is adjacent-track neutral and has a distinct
  premise or spoken line. Deduplicate by segment and audio identity and
  suppress near-identical scripts during editorial review. Sentio must
  select without replacement over a rolling 48 hours of station playback.
  Keep the play history across sessions, track shuffles and resyncs.
- The quota for each row is an upper bound for the modeled 48 h.
  Time-of-day slots apply only in the corresponding local hours, with
  seven total draws at most in each slot over the window. When a daypart
  is skipped, its draws can use eligible extras or be dropped. For strict
  full-rate playback independent of daypart, reserve at least 14 of the
  197 extras as time-neutral handoffs or bits. A narrower queue or a
  changed format mix can exhaust a niche first. Use a fresh neutral clip
  or play music when all eligible alternatives are exhausted.
- As an informational case, if 25% of spoken events become reliably
  eligible, distinct track clips, 488 events can come from songs and 1,465
  from generic. Complete coverage of the radio manifest would give
  3,484–13,065 track clips per station (871 × 4–15). Eligibility still
  depends on the adjacent track, and the balance changes with repeats,
  skips and download coverage.
  The full generic target remains 1,953 playable clips before headroom.

## SHINO distribution and matching

Read the private `data/metadata-v1/tag-plan.json` on 2026-12-02.
Snapshot SHA-256 `3c9dc0ac69f57eef7aa47e71de32c999ac5cc6c257c20b65b023f895c5c5c881`.
It contains 881 track rows, two without a local Opus. One of the 879 rows
with local audio lists two copies, explaining the 880 files. Count each
local SHINO track key once. The Radio manifest dedupes with its own keys
and has 871 tracks and 51.35 music hours. Its mean of 212.3 s per track
gives the same pacing estimate. Both station configurations accept all
track languages. The bucket weights below use the SHINO rows, as requested.
Repeated plays of a favourite playlist can give different exposure.

Use the track row's `comments`. For the two missing plan BPM values, use
the local file comment embedded in that row (69.77 and 125.00). Tempo
bands use the tagged BPM as stored (`<90`, `90–<125`, `≥125`). SHINO
tempo can be half- or double-time relative to what a listener taps.

Bin each track into the first attached genre family in this priority:
Latin/urbano (Latin Music, Latin Pop, Reggaeton), Japanese/Asian and screen
(Asian Music, J-Pop, City Pop, Films/Games, Film Scores), rock/alternative
(Rock, Hard Rock, Metal, Alternative), hip-hop/R&B (Rap/Hip Hop, Hip-Hop,
Trap, Grime, R&B, Contemporary R&B, Soul & Funk), electronic/dance (Dance,
Electro, Techno/House, House, Electro House, Big Room House, EDM, Disco,
Drum & Bass, Dubstep), then pop (Pop, International Pop, Indie Pop,
Indie Pop/Folk). Remaining tagged styles go to other. Missing genre stays
unknown. Screen is a broad tag family and yields no separate anime count.

For the 197 alternatives, multiply each family's count by `197 / 879`
and allocate integers by largest remainder. Within each family apply the
same method using its tempo distribution. The table is an **authoring**
allocation. Use records from the targeted slice as listening references.
Publish genre/tempo-safe copy under v1, with the audible genre or tempo
assumption reserved for track-targeted scripts or approved matcher support.
The 57 alternatives from the unknown-genre slice can include the 14
time-neutral reserves using tempo as inspiration for the read.

| Genre family | Tracks (% catalog) | Tracks slow / mid / fast | Extra clips per station slow / mid / fast | Extra total |
| --- | ---: | ---: | ---: | ---: |
| Electronic and dance | 321 (36.5%) | 25 / 58 / 238 | 6 / 13 / 53 | 72 |
| Unknown | 252 (28.7%) | 43 / 65 / 144 | 10 / 15 / 32 | 57 |
| Latin and urbano | 85 (9.7%) | 40 / 34 / 11 | 9 / 8 / 2 | 19 |
| Hip-hop and R&B | 80 (9.1%) | 41 / 26 / 13 | 9 / 6 / 3 | 18 |
| Pop | 58 (6.6%) | 12 / 20 / 26 | 3 / 4 / 6 | 13 |
| Rock and alternative | 50 (5.7%) | 11 / 14 / 25 | 2 / 3 / 6 | 11 |
| Japanese/Asian and screen | 28 (3.2%) | 5 / 15 / 8 | 1 / 3 / 2 | 6 |
| Other tagged | 5 (0.6%) | 2 / 2 / 1 | 1 / 0 / 0 | 1 |
| **Total** | **879** | **179 / 234 / 466** | **41 / 52 / 104** | **197** |

| Axis | Observed distribution | Fits allocation for this snapshot |
| --- | --- | --- |
| ENERGY | 1: 1 track. 2–5: 0 each. Unknown: 878. | `[1,2]`: 0, `[3,3]`: 0, `[4,5]`: 0 after weighting 197 by exposure. |
| MOOD | Cool: 1. Plain: 1. Unknown: 877. | 0 Cool-only, 0 Plain-only after weighting. Keep mood-neutral copy in the bank. |
| BPM | Slow 179 (20.4%), mid 234 (26.6%), fast 466 (53.0%). | 41 / 52 / 104 writing references. No v1 BPM constraint. |
| Genre family | See table above. | No v1 genre constraint. |
| LANGUAGE | `und` 369, `eng` 354, `spa` 114, `jpn` 25, `kor` 12, `chi` 2, `por` 2, `rus` 1. | Same mix on both stations. Unknown language stays eligible. |

For better tagged libraries, scale energy and mood pilots with observed
coverage. Count a clip once, and weight intersections directly when both
constraints apply. Dance or party copy needs `fits.energy` `[4,5]` and
music that can sustain the specific invitation. A fast BPM, intense rock
record or loud master is insufficient evidence of danceability. V1 can
allow energy ranges that include 3 for unknown tracks, so use a neutral
line when it needs to work anywhere. `just_played` tests the previous
track. `next_up`, `back_to_music`, bits, IDs and unanchored dialogue test
the next. Check playback against a shuffled queue and a genre-heavy
queue before enforcing specific style quotas.

## Schema proposal for the orchestrator

Keep the existing kinds and use optional values in the existing `tags`
array: `fake_ad`, `call_in`, `skit`, `pop_culture`, `music_talk`,
`booth_banter`. Single-voice scenes use `bit` with empty targets. An
exchange uses `dialogue` with null `persona` and `text`, and ordered
`turns` from two or three station hosts. Use a generic dialogue slot for
a booth exchange and a single track target for a song exchange. Track
dialogue is additional to the required intro, outro and two trivia pieces.
The tag describes the format and can help editorial rotation. Adjacent
music matching comes from `fits`.

If live listening tests call for a second match axis, add optional
`fits.genre_families` (any allowed family) and later a `fits.bpm` inclusive
range if supported by track data and cue selection. Define the family
mapping once, apply supplied constraints together, and use eligible
neutral clips when a needed tag is absent. Shipping that would require
the manifest, catalog and Sentio picker to agree about the family/tempo
values and missing tags.

News briefs already use `news`, dated sources, expiry and the play cap.
The validator currently permits `turns` only in `dialogue`, and applies
news expiry/play rules to `news`. A future sourced conversational brief
would need `news` to accept the existing turn shape and retain those
rules. Keep today's actual news in its supported format. A comedy news
parody can use `bit` or `dialogue` and a recognizable satire premise.
