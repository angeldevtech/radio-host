# Routine: generic pack

Goal: the offline pack that ships inside the app and covers songs with no trivia.

Write for each host persona, without repeating within a slot:

- `station_id`: 15 lines (station name, slogan variations).
- `generic` slots `next_up` (20), `back_to_music` (15), `just_played` (15),
  `late_night` (8), `morning` (8), `genre:<g>` (5 each for the owner's top 10
  genres in coverage.json), `decade:<d>` (5 each for 70s–20s).
- `bit`: 20 original jokes, fake ads or absurd PSAs in the GTA-radio spirit
  (for example: "si no sientes el ritmo, tómate el pulso"). Clearly fictional,
  no real brands or real people as targets.

No facts needed (`facts: []`). Target 200–300 segments in total. Respect the
length limits.
