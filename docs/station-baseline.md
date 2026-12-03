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
`{station}` placeholder. Station and host names are pending, so leave host
aliases out of the IDs. The owner can regenerate that pool after naming.

## Topics and music fit

Draw from music, booth gossip, pop culture, sports (the Olympics, World Cup,
NBA and boxing), festivals, films and series, anime classics such as Dragon
Ball, video games, food, travel, tech, internet culture, everyday life and
absurd hypotheticals. Keep politics and religion off air. Leave tragedies
and defamation out. Comedic references to recognizable public figures can
work when the premise stays grounded in verifiable public material. Prefer
evergreen scenes. A current event or a recent final needs sourced facts
and an expiry, just as a news item does.

The shared [topic bank](../content/station/baseline-topics.json) provides
280 evergreen starting premises and eight writing angles, for 2,240
seed IDs. Each station gets its own assignment order and flavor notes.
Run a premise through the assigned angle and the cast's habits until you
have a concrete situation with a fresh consequence. When another angle
revisits that premise, read the previous scripts and change the source
of the joke, the conflict and the ending.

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
