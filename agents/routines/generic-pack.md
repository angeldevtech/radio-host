# Routine: generic pack

For the owner-approved 48-hour station baseline, use the
[station baseline routine](station-baseline.md). The targets below describe
the small embedded fallback pack.

Goal: the offline pack that ships inside the app and covers songs with no trivia.

Write for each host persona, without repeating within a slot:

- `station_id`: 15 lines (station name, slogan variations).
- `generic` slots `next_up` (20), `back_to_music` (15), `just_played` (15),
  `late_night` (8), `morning` (8), `genre:<g>` (5 each for the owner's top 10
  genres in coverage.json), `decade:<d>` (5 each for 70s–20s).
- `bit`: 20 original jokes, fake ads or absurd PSAs in the GTA-radio spirit
  (for example: "si no sientes el ritmo, tómate el pulso"). Invented brands (no real
  brands or slogans); comedic references to well-known public figures are fine.

No facts needed (`facts: []`). Target 200–300 segments in total. Respect the
length limits.

Keep most lines energy-neutral. Describe a song's actual vibe when the line
calls for it, using energy and moods from coverage when available. Do not
assume a song is danceable. Set `fits.energy` to `[4, 5]` for dance or
party lines and use a low range such as `[1, 2]` for mellow or sad lines.
Keep references to the previous or next song consistent with the slot.
