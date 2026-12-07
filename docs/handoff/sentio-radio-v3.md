# Handoff to Sentio: radio content v3 (2026-12-06)

For the Sentio Native chat that updates radio automode. Sentio's current plan
is `sentio-native/docs/plans/radio-automode.md` (v1 2026-12-02, v2 booth
styles). This note says what changed in this repo since then, where the data
lives and what the pacing research says. Playback decisions stay in Sentio.

## 1. What changed

- **Whole library, not Playlist 001.** 871 tracks in
  `library/dev_windows_main.json`; every track has approved segments on both
  stations (at least an intro, an outro, release trivia and a second trivia
  fact). Validation passes with no warnings.
- **Everything is approved** (owner sample review 2026-12-06). The 7 news
  items in `content/news/` are expired examples and stay draft.
- **Names** (owner, 2026-12-06). Code keeps the codenames.

  | Station id | On-air name | Hosts (`h1`, `h2`, `h3`) |
  | --- | --- | --- |
  | `es` | Sobredosis FM | Fogón, Zero, Bambú |
  | `en` | Overdrive FM | Mr. Smooth, Astro, Cherry |

  `content/station/<id>/station.json` has `name` and `slogans`;
  `content/personas/<id>.json` has `alias`. Scripts may contain the literal
  `{station}` placeholder (241 scripts). The renderer must replace it with the
  station name before TTS; that substitution is not implemented yet and is
  part of the render phase here. Sentio never sees the placeholder in audio.
- **No audio yet for the new text.** Rendering is the next phase in this repo
  (the TTS engine choice waits on the owner's blind-test scores). Existing
  bundles are older and partial: `out/bundle-p001` (Playlist 001, 608 clips)
  and `out/bundle-library` (644 clips, 139 missing). Use them to build and test
  pacing; a re-render only swaps clips, the catalog shape stays.

## 2. Approved inventory per station

| Kind | `es` | `en` | Plays |
| --- | ---: | ---: | --- |
| Song `intro` | 921 | 924 | before its track |
| Song `outro` | 905 | 901 | after its track |
| Song `trivia` | 2,024 | 2,022 | next to its track |
| Song `dialogue` | 1,825 | 1,825 | `placement`: 812 intro, 811 outro, 202 any |
| `station_id` | 120 | 120 | any gap |
| `generic` `next_up` / `just_played` / `back_to_music` | 130 / 80 / 90 | same | slot rules below |
| `generic` `morning` / `late_night` | 20 / 20 | same | daypart only |
| `bit` (one host: fake ads, call-ins, riffs) | 450 | 463 | any gap |
| `dialogue` (generic, 2–3 hosts) | 800 | 805 | any gap |

About 9% of generic scripts carry `fits` (genre family, tempo, energy or
moods of the adjacent track); the rest are neutral. A party line has
`fits.energy: [4, 5]`. Schema: `docs/specs/content-schema.md`; catalog and
bundle: `docs/specs/sync-protocol.md` (`placement` defaults to `any`).

## 3. Pacing ("flow y ritmo")

Source: `docs/research/cocoteo-fm-baseline.md` (measured GTA VI Cocoteo FM,
the owner's reference), `docs/research/generic-budget-2day.md` and
`docs/station-baseline.md`.

- Measured density: **31.3 host + imaging events per hour** (40.7 counting
  ads and news). With our ~212 s average track that is about 15 tracks/h, so
  roughly two to three short clips per talking gap, not one clip every few
  songs.
- **Most transitions get a quick cue or two; some stay music-only.** Now and
  then let a 15–30 s exchange (a dialogue or bit) take a gap by itself. Follow
  a longer exchange with a short station ID so the listener knows where they
  are.
- Typical stack in one gap: outro or `just_played` about the song that ended
  → optional bit/ID → intro, `next_up` or trivia about the next song. A
  dialogue with `placement: outro` goes after its track, `intro` before it.
- Render-length targets (measured after synthesis): ID ~5 s, slot lines
  6–7 s, bits ~16 s, dialogues ~18 s. Song intros can play over the next
  track's instrumental intro when it fits (v1 plan), else in the gap.
- `station.json` `hints` (`talk_every_songs` 3–5, ID every 15–25 min, at most
  one news per hour) are older suggestions; the measured rate above is what
  the owner approved for the 48 h baseline. Sentio decides the final mix.
- **No repeats within 48 h** for bits and dialogues: the pool was sized for
  48 h at the measured rate. IDs and slot lines may rotate faster. Keep play
  history across sessions and resyncs; when fresh material runs out, fall back
  to eligible cues or plain music.
- Song segments: up to ~15 per track per station; rotate so a track repeated
  in a session gets a different intro/trivia each time.
- `morning` lines only in the morning, `late_night` only late at night (local
  time). Every other generic script is written to work at any hour and day.
- `next_up` describes the next track and `just_played` the previous one:
  respect `fits` against that track; `back_to_music` is neutral.
- News: `max_plays` 3 and `expires_at`; never after expiry.

## 4. Track identity

Segments target `meta-v1:<sha256>` keys (normalized artists + title; see
`docs/specs/library-manifest.md` and Sentio's copy of the test vectors).
Titles fixed later in SHINO keep their segments; their segments keep their original keys through the
manifest's retained keys, so the catalog maps them already.

## 5. Owner taste that affects playback

- Not every gap has talk; silence between songs is part of the style.
- Generic content is timeless by design; do not schedule it by date.
- The owner judges by listening: start with the measured rate and expose a
  talk-density setting to tune it.
