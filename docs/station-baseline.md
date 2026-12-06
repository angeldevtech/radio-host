# Station baseline

The owner approved this distribution on 2026-12-02 for 48 hours at about
31 host and imaging events per hour. The earlier 2,150-clip estimate used
the full rate including commercials and news.

| Pool per station | Scripts |
| --- | ---: |
| Station IDs | 120 |
| Transitions (`next_up`, `just_played`, `back_to_music`) | 300 |
| Time of day (`morning`, `late_night`) | 40 |
| Bits (skits, fake ads, call-ins, one-host riffs) | 450 |
| Host dialogues | 800 |
| **Total** | **1,710** |

IDs and transitions can rotate within the 48 hours. Bits and dialogues
each need a distinct premise and payoff and must play at most once in the
rolling 48-hour window. At the measured 31.34 events/hour, the total is
about 1,505 events. The 1,250 editorial pieces cover as many fresh bits
and exchanges, and imaging and handoffs cover the other events. The player
must preserve play history across sessions and resyncs, respect fits and
dayparts and fall back to eligible cues or music when fresh material runs
out. Sentio owns those playback decisions.

Keep the ID pool small and its files separate. Say the existing literal
`{station}` placeholder. The station is Sobredosis FM (`es`) or Overdrive FM
(`en`). An ID may name a host (Fogón, Zero, Bambú; Mr. Smooth, Astro, Cherry)
or pun on the station name.

## Topics and music fit

Draw from music, booth gossip, pop culture, sports (the Olympics, World Cup,
NBA and boxing), festivals, films and series, anime classics such as Dragon
Ball, video games, food, travel, tech, internet culture, everyday life,
adult life and absurd hypotheticals. Keep politics, religion and real
tragedies (the Holocaust, genocides, terrorist attacks, disasters with real
victims) off air. Dark humour, drugs and explicit language are allowed.
Keep sex premises between adults. Never state made-up claims about real
people as fact. Comedic references to recognizable public figures can work
when the premise stays grounded in verifiable public material. Prefer
evergreen scenes. A current event or a recent final needs sourced facts and
an expiry, just as a news item does.

Both stations budget 200 of their 1,250 editorial clips for `adult_life`.
Use it for premises about hookups, exes, bedroom mishaps between adults,
weed, drinking, nightlife, debts, scams, bad jobs, bodies, gym mishaps,
roommates, landlords and adult confessions. Choose the category by the
conflict that drives the joke. A landlord showing an apartment during a
breakup fits `adult_life`. A story about losing your keys fits `everyday`.
The `everyday` quota is 70 per station.

The shared topic bank holds 387 concrete, recognizable premises and nine
comedy angles (`hot_take`, `ranking`, `nostalgia`,
`would_you_rather`, `roast`, `fake_ad`, `call_in`, `mock_news` and
`confession`). Some premises are limited to one station (a Puerto Rican
parranda, a Houston cookout), to the angles that suit them, or by an
expiry date. A seed ID pairs a premise with an allowed angle. Counting
expired premises, there are 3,327 seed IDs for `es` and 3,269 for `en`.
Each station gets its own assignment order and flavor notes. Run the
seed through the assigned format and the cast's habits until you have a
setup, one escalation and a payoff. When another angle revisits that
seed, read the previous scripts and change the source of the joke, the
conflict and the ending. Grow the bank with real, recognizable topics.
Leave out abstract sitcom premises ("a tennis ball keeps disappearing"),
because they produce anti-jokes. [Topic bank](../content/station/baseline-topics.json)

Both station configs use the same measured library mix (about 36% electronic
and dance, 29% unknown genre, 10% Latin urbano, 9% hip-hop and R&B, 7% pop,
6% rock and 3% Asian and screen, with a small other bucket). Tempo is about
20% slow, 27% mid and 53% fast. The Spanish station also plays mostly
non-Latin music. The configs apply the measured family-by-tempo distribution
to 140 fitted transitions. The unknown-family allocation from the research
is absorbed into the 1,570 neutral scripts so they can serve untagged
tracks. Use family and tempo for specific audible claims, and energy and
moods where the line requires them. In particular, a party line needs
`fits.energy: [4, 5]` and a fit that really supports dancing. Check the
previous record for `just_played` and the next for `next_up` or `back_to_music`.

## Run a station

From the checkout root, build `radio` with `cargo build -p radio_cli`, or
substitute `cargo run -p radio_cli --` for `radio` in these commands.

```text
radio baseline status --station es
radio baseline next --station es --size 60 --json
radio validate content/
radio baseline lint --station es
radio baseline lint --station es --strict
```

Follow the [station baseline routine](../agents/routines/station-baseline.md)
once per chunk. Start each run from the latest integrated content for the
station. `next` reads the tree and emits a deterministic chunk ID, assignments
and any topic shortages. Run sequentially for a
given station, or give independent worktrees different stations. If work
overlaps, re-run `next` on the integrated tree before filling another chunk.

`status` reports pool, kind, format, fit and topic budgets. Writing gaps count
non-low, unexpired drafts and approvals. Approval gaps count approved scripts
only and do not measure render completion. Old untagged bits and exchanges
count by pool but show up as unclassified for topic and format. Unbudgeted
slots and fits are reported separately. Classifying an existing script can
close several gaps at once. If it does not fit a seed or is due for
replacement, `next` can assign more scripts to close individual quota gaps,
even if another quota is already full. Stop writing when
`writing_complete` is true. Approve and render through the regular pipeline.

All three subcommands support `--json` and `--content <directory>`. Exit 0
means the command succeeded, including an empty completed queue or a
report-only lint with findings. Exit 1 means invalid content, a seed shortage
in `next`, or lint findings with `--strict`. Exit 2 means a usage or input
error such as a missing station config. Grow the topic bank when
`blocked_topics` reports gaps. Keep historical seed IDs stable.

Lint compares active generic scripts within the station after normalizing
case, Unicode and punctuation and removing delivery tags. It flags exact
word matches, at least 65% Jaccard similarity of word bigrams for scripts
of six words or more, and a four-word opener used by three or more clips.
It also flags a persona's listed catchphrase when occurrences in one
authoring file exceed `max_per_hour`, using that cap as a conservative
batch limit. Actual on-air catchphrase frequency depends on playback.
Read scripts for similar premises and recycled punchlines that a text
comparison can miss.

## Add a station

1. Pick a station ID and create `content/station/<station>/station.json` with
   the station language and eligibility. Add three host profiles under
   `agents/hosts/` and their matching persona files under `content/personas/`.
2. Create `content/station/<station>/baseline.json`, using an existing
   station config or the [fixture](../fixtures/valid/station/fr/baseline.json).
   Set the roster and locale, the pools, fit targets, format and topic quotas
   and a shortlist of original writing directions. Use slots the intended
   player can schedule. Update the shared topic bank for any new categories.
3. Run `radio validate content/` and `radio baseline status --station <station>`.
   Fill chunks using the same routine until status shows no writing gaps.
   For an empty station, the first chunk creates the generic directory.

The schema describes all fields and how scripts retain the selected seed.
[Content schema](specs/content-schema.md#station-baseline)
