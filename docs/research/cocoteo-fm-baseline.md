# Cocoteo FM pacing baseline

Measured on 2026-12-02. The closest available station sample had **40.68 spoken
events per hour**, including ads, news and imaging. Its host and imaging layer
ran at **31.34 events per hour**, with short cues, longer exchanges and a
separate commercial/news layer. The requested upload is a playlist edit with
uploader promotions. Its results are included below.

## Recordings and method

- **Requested edit (MGŃ), 1:49:23.701.** The uploader describes assembling the
  songs. The description lists **29 tracks**, an opening and a subscribe ad.
  The audio also includes a closing promotion and extra salsa tracks.
  [Requested upload](https://www.youtube.com/watch?v=desdj_Ydh54)
- **Game-file reconstruction (GTA 6 Radio), 1:49:08.021.** The uploader says it
  was rebuilt from the game files and lists 30 tracks. It contains DJ chatter,
  station imaging, game-world ads and news. Rockstar credits Bad Bunny as
  El Martillo, RaiNao as La Gata, and Issa Lopez for imaging. The credits
  substantiate the roles. The reconstruction's sequence and choices of
  inserts come from the uploader and could differ from a live gameplay session.
  [Reconstruction](https://www.youtube.com/watch?v=qtrFpZpj13g) ·
  [Rockstar credits](https://www.rockstargames.com/VI/credits)
- Downloaded the Opus audio with yt-dlp into gitignored
  `out/research/cocoteo/` and decoded to 16 kHz mono with FFmpeg. The decode
  reported a malformed Opus packet in each file. The PCM durations differed
  from the container figures by under 0.03 s. Ran faster-whisper 1.2.1
  (large-v3-turbo, Spanish, beam 3, word timestamps) locally, using Silero
  VAD (350 ms silence, 300 ms padding) and a second pass on contiguous
  24-second windows that bypassed VAD. The GPU was released after both runs.
- Reviewed the transcripts against the chapters, checking for complete
  artist/title cues, repeated sung material, rapper ad-libs, character turns
  and changes in subject. Where the passes disagreed, used the pass with the
  more coherent words and timing. Excluded lyrics, artist tags and spoken
  passages embedded in the tracks. For example, the reported historical
  preamble before the verses of *La Rebelión* belongs to the recording.
  Isolated subscribe tokens with no coherent pitch were treated as ASR
  artifacts. The fan edit's coherent uploader pitches were counted.
- A spoken event is one on-air unit. An ID, cue, ad or bulletin can follow
  another unit at the same boundary. Exchanges and their punch lines remain
  one unit. A multi-story bulletin counts once. Duration runs from first
  through last estimated word, including internal pauses. Words are
  approximate ASR tokens within those bounds, excluding punctuation-only
  tokens and duplicated words where processing windows overlapped. P90 uses
  the nearest rank.
- Chapter positions are navigation markers with variable offsets from actual
  cuts. Placement labels record the strongest positional evidence. An intro
  or outro edge is speech next to the first or last music of a track and
  can include overlap. “Inside outro” marks speech bracketed by material
  from the same track near its end. “Gap” includes interstitials with their
  own sound beds. Continuous music underneath individual voices, loop
  boundaries, exact voice attribution and faint mid-song talk remain
  unverified. Host counts are inferred from turns and presentation context,
  with one voice assigned to imaging and `0+` marking ads, news or guest
  talent outside the recurring host/imaging layer. An independent listening and
  diarization pass could change those estimates.

## Measured density

| Metric | Requested edit, all | Requested edit, hosts + imaging | Reconstruction, all | Reconstruction, hosts + imaging |
| --- | ---: | ---: | ---: | ---: |
| Spoken events | 53 | 51 | 74 | 57 |
| Spoken time | 8.65 min | 7.52 min | 18.62 min | 8.70 min |
| Estimated spoken words | 1,124 | 949 | 2,779 | 1,286 |
| Events per broadcast hour | 29.07 | 27.97 | 40.68 | 31.34 |
| Spoken minutes per broadcast hour | 4.74 | 4.13 | 10.24 | 4.78 |
| Mean / median / P90 length | 9.8 / 8.2 / 15.8 s | 8.9 / 8.1 / 13.7 s | 15.1 / 9.4 / 40.6 s | 9.2 / 8.3 / 14.3 s |
| Between-song boundaries with speech | 28/28 | 28/28 | 29/29 | 29/29 |
| Boundaries with an editorial host line | 27/28 | 27/28 | 24/29 | 24/29 |
| Two recurring voices exchanging turns | 12/53 (23%) | 10/51 (20%) | 16/74 (22%) | 16/57 (28%) |
| One host or imaging voice | 41/53 (77%) | 41/51 (80%) | 41/74 (55%) | 41/57 (72%) |
| Adjacent song or artist is part of the premise | 28/53 (53%) | 28/51 (55%) | 19/74 (26%) | 19/57 (33%) |

The host and imaging columns exclude two uploader promos from the requested
edit and 14 ads, two bulletins and one guest-artist imaging montage from the
reconstruction. “Editorial host line” also excludes IDs and break handoffs.
It gives a second view of how often something substantial happens. Some
commercial transitions start over the outgoing song and finish between
songs. The reconstructed cut had three clearly identifiable inside-outro
handoffs. The transcripts yielded no confirmed host insert deep inside a
song or clearly identifiable loop under a cue.

The reconstruction averages 2.55 spoken units per song boundary. One to
three host or imaging units usually make the transition, with commercial
stacks adding more. Roughly 83% of its running time falls outside the
annotated speech spans, with some music also playing underneath speech.
The requested edit has much less interstitial airtime, most of it in its
promotional ad and farewell. The ad's real subject is the uploading channel.

| Primary format | Requested edit | Reconstruction |
| --- | ---: | ---: |
| Intro, including unnamed next-track cues | 27 | 17 |
| Back-announce or direct reaction to a song | 1 | 4 |
| Station ID and imaging | 18 | 19 |
| Joke or booth bit | 3 | 5 |
| Pop-culture or music-culture riff | 1 | 2 |
| Call-in invitation or listener dedication | 0 | 2 |
| Break handoff | 1 | 9 |
| Fake commercial or TV/game promo with ad structure | 0 | 14 |
| In-world news bulletin | 0 | 2 |
| Uploader self-promotion | 2 | 0 |

Several ads are little skits, including an exorcism that turns into a food
pitch and melodramas that turn into station-world product spots. They are
included in the ad count. The call-in is a prompt inside a conversation. The
listener entry is a dedication. The audio offers no confirmed live caller.

## What to carry into Sentio

- Give most transitions a quick cue or two. Let some pass with music only.
  Leave an occasional 15–30 s exchange room to build. A short ID after a
  longer exchange makes the station easy to find again.
- Let a second voice change where the first one is going. In the
  reconstruction, a compliment about a song can turn into an argument about
  its genre, a weather report turns into a family observation, and curiosity
  about an animal story ends at the breakfast table. Both the premise and
  the turn are clear in one listen.
- Use details the listener can hear. The cue for the bachata record establishes
  a taste for drama and hands it off to the song. Elsewhere the host reacts
  to the record, credits a remixer, or uses a title as the payoff. A short
  piece about an unrelated subject gives those music cues more room.
- Make satire sound like a recognizable format. A meticulous insurance read
  reveals who benefits from disaster. A news bulletin treats a small local
  incident with the weight of a major headline. Use original businesses,
  scenes and premises, with all the spoken roles voiced by Sentio's three
  hosts. Regional rhythm, interruption, reversal and concise sign-offs do
  the work. Write every script in our hosts' own words.
- The [budget](generic-budget-2day.md) takes the reconstruction's total
  event rate as a capacity target. The [writer guide](../../agents/style/writer-guide-v3.md)
  uses the shorter host and imaging lengths and leaves space for occasional
  longer scenes. Sentio can place complete clips in gaps today. Matching a
  specific instrumental intro or outro needs verified cue points and player
  support.

## Boundary and event logs

Track numbers are chapter order in the indicated upload. A row keyed to
track N covers the transition from N−1 to N, including speech near either
edge. Track 1 can include the opening. The ad chapter in the requested edit
falls between tracks 11 and 12. Each event row includes estimated word count
and speaker count. Times are elapsed minutes and seconds.

### Requested playlist edit

<details>
<summary>Track numbers and chapter locations</summary>

1. 00:00:24 Bad Bunny – EoO
2. 00:03:45 Fuerza Regida – Suzuki
3. 00:06:00 Axel Rulay ft. Farruko & El Alfa – Si Es Trucho Es Trucho
4. 00:09:37 Romeo Santos & El Chaval de la Bachata – Canalla
5. 00:13:38 Young Miko – Ni le cabe
6. 00:16:20 Anuel AA & Haze – Amanece
7. 00:19:38 Joe Arroyo – La Rebelión
8. 00:25:55 Bad Bunny – Otra Noche en Miami
9. 00:29:45 KAROL G & Mariah Angeliq – EL MAKINÓN
10. 00:33:02 Rauw Alejandro – Macacoa 2000
11. 00:36:00 Feid – CHORRITO PA LAS ANIMAS
12. 00:39:37 Elvis Crespo – Nuestra Canción
13. 00:43:10 Calle 13 – Suave Mix (Blass Remix)
14. 00:46:40 Farruko – Pepas
15. 00:51:25 Rawayana – Se Presta
16. 00:54:05 Chimbala & Omega – Se Me Nota (Agarrame)
17. 00:56:55 ROSALÍA – CANDY
18. 01:00:09 Myke Towers – Girl
19. 01:03:18 Bad Bunny – 25/8
20. 01:07:15 JHAYCO – X
21. 01:10:32 Tainy & Bad Bunny – MOJABI GHOST
22. 01:14:32 Don Omar - Intocable
23. 01:17:25 Tokischa & Bulin 47 – CELOS
24. 01:20:10 El Alfa, El Cherry Scom & CJ – La Mamá de la Mamá
25. 01:23:50 Bad Bunny – Baile Inolvidable
26. 01:30:05 Oscar D'León – Llorarás
27. 01:33:43 El Gran Combo – Brujería
28. 01:37:08 Willie Colón – Pedro Navajas
29. 01:44:26 Willie Colón - Todo Tiene su final

</details>

| Track | Speech span | s | Words ≈ | Hosts | Primary form | Placement | Tied to song | What happens |
| ---: | --- | ---: | ---: | ---: | --- | --- | --- | --- |
| 1 | 00:00.0–00:08.9 | 8.9 | 19 | 1 | ID | opening | no | Launch imaging names both hosts |
| 1 | 00:09.3–00:23.0 | 13.7 | 33 | 1 | bit | opening | no | Welcome stretches the geography for a joke |
| 1 | 00:25.0–00:31.7 | 6.7 | 16 | 1 | intro | intro edge | yes | First artist cue |
| 2 | 03:49.7–03:58.2 | 8.5 | 19 | 1 | intro | intro edge | yes | Motorbike setup plays on the title |
| 3 | 05:15.8–06:00.0 | 44.2 | 101 | 2 | riff | gap | no | Folklore story starts with a dance invitation |
| 3 | 06:00.1–06:05.7 | 5.6 | 12 | 1 | ID | gap | no | Question and answer station tag |
| 3 | 06:07.8–06:19.3 | 11.5 | 25 | 1 | intro | intro edge | yes | Slang follows the title into the artist list |
| 4 | 09:37.1–09:41.9 | 4.8 | 8 | 1 | ID | gap | no | Host pair imaging |
| 4 | 09:45.6–09:56.7 | 11.1 | 27 | 1 | intro | intro edge | yes | Guitar detail and artist names |
| 5 | 13:26.3–13:32.5 | 6.2 | 7 | 1 | ID | outro edge | no | Short station promise |
| 5 | 13:37.4–13:45.7 | 8.3 | 18 | 1 | intro | intro edge | yes | Personal favorite and familiar artist |
| 6 | 16:25.4–16:29.8 | 4.4 | 11 | 1 | ID | gap | no | Neighbor-volume gag |
| 6 | 16:36.8–16:42.8 | 6.0 | 12 | 1 | intro | intro edge | yes | Record framed through the love theme |
| 7 | 19:39.2–19:42.4 | 3.2 | 5 | 1 | ID | gap | no | Station tag |
| 7 | 19:51.0–20:03.3 | 12.3 | 27 | 1 | intro | intro edge | yes | Energy downshift and salsa cue |
| 8 | 26:03.5–26:11.6 | 8.1 | 24 | 1 | intro | intro edge | yes | City-name twist plays on title |
| 9 | 29:54.0–30:03.3 | 9.3 | 20 | 2 | intro | intro edge | yes | Title as a reaction and reply |
| 10 | 33:03.2–33:08.7 | 5.5 | 8 | 1 | ID | outro edge | no | Host names after record ad-libs |
| 10 | 33:12.1–33:22.4 | 10.3 | 30 | 1 | intro | intro edge | yes | Nostalgia leads into the next record |
| 11 | 36:00.0–36:03.8 | 3.8 | 7 | 1 | ID | gap | no | Stay with the station |
| 11 | 36:09.5–36:15.3 | 5.8 | 18 | 1 | intro | intro edge | yes | Dedication to people who have died |
| 12 | 38:48.0–38:56.5 | 8.5 | 19 | 1 | promo | outro edge | no | Commercial break cue |
| 12 | 38:58.6–39:38.5 | 39.9 | 100 | 2 | self-promo | gap | no | Uploader pitch framed as a fake ad |
| 12 | 39:40.0–39:42.3 | 2.3 | 6 | 1 | ID | gap | no | Return tag |
| 12 | 39:44.9–39:51.7 | 6.8 | 17 | 1 | intro | intro edge | yes | Family dance memory |
| 13 | 43:12.5–43:15.9 | 3.4 | 8 | 1 | ID | gap | no | Return to station image |
| 13 | 43:18.1–43:28.3 | 10.2 | 23 | 1 | intro | intro edge | yes | Dance cue plus remix credit |
| 14 | 46:44.1–46:47.5 | 3.4 | 3 | 1 | ID | outro edge | no | Short local tag |
| 14 | 46:53.6–47:01.5 | 7.9 | 17 | 1 | intro | intro edge | yes | Dance cue with teasing aside |
| 15 | 51:24.7–51:34.9 | 10.2 | 19 | 2 | intro | intro edge | yes | One hears flavor, the other identifies it |
| 16 | 54:06.9–54:11.4 | 4.5 | 7 | 1 | ID | gap | no | Latin music and location tag |
| 16 | 54:14.1–54:18.7 | 4.6 | 5 | 1 | intro | intro edge | yes | Track and artist fragments |
| 17 | 56:55.8–57:01.2 | 5.4 | 6 | 1 | ID | gap | no | Short imaging |
| 17 | 57:04.4–57:09.0 | 4.6 | 6 | 1 | intro | intro edge | yes | Title used as a mood cue |
| 18 | 60:10.0–60:13.6 | 3.6 | 11 | 1 | ID | gap | no | Night-driving imaging |
| 18 | 60:20.0–60:27.2 | 7.2 | 12 | 1 | intro | intro edge | yes | Direct dedication to listeners |
| 19 | 63:29.9–63:35.6 | 5.7 | 12 | 1 | intro | intro edge | yes | Title as a numerical wordplay |
| 20 | 67:16.1–67:33.3 | 17.2 | 15 | 1 | intro | intro edge | yes | Artist return frames the cue |
| 21 | 70:32.4–70:38.0 | 5.6 | 8 | 1 | ID | gap | no | Host pair imaging |
| 21 | 70:39.0–70:48.0 | 9.0 | 18 | 1 | intro | intro edge | yes | Advice about how to hear the track |
| 22 | 74:31.7–74:36.0 | 4.3 | 7 | 1 | ID | gap | no | Latin music tag |
| 22 | 74:37.0–74:48.2 | 11.2 | 18 | 1 | intro | intro edge | yes | Energetic song cue |
| 23 | 77:26.3–77:29.2 | 2.9 | 6 | 1 | ID | intro edge | no | Quick tag around the track change |
| 24 | 80:00.0–80:09.8 | 9.8 | 14 | 2 | outro | outro edge | yes | Jealousy question back-announces the previous track |
| 24 | 80:14.7–80:25.5 | 10.8 | 18 | 1 | intro | intro edge | yes | Title repetition echoes the hook |
| 25 | 83:52.8–84:01.0 | 8.2 | 17 | 1 | ID | gap | no | Imaging in two languages |
| 25 | 84:09.6–84:23.7 | 14.1 | 31 | 2 | intro | intro edge | yes | Question sets up the title as a payoff |
| 26 | 90:05.6–90:18.5 | 12.9 | 32 | 2 | intro | intro edge | yes | Late-night ex chat turns into title wordplay |
| 27 | 93:44.2–93:57.2 | 13.0 | 31 | 2 | intro | intro edge | yes | Co-host gives an unexpected diagnosis |
| 28 | 97:08.8–97:27.8 | 19.0 | 51 | 2 | intro | intro edge | yes | Song story teaser stops before the ending |
| 29 | 104:26.3–104:37.4 | 11.1 | 27 | 2 | bit | intro edge | no | Two hosts react to the end of the show |
| 29 | 104:37.7–105:05.3 | 27.6 | 75 | 2 | self-promo | intro edge | no | Credits and requests for comments |
| 29 | 105:05.7–105:21.5 | 15.8 | 38 | 2 | bit | intro edge | no | Farewell calls back to the folklore joke |

### Game-file reconstruction

No speech was identified at the start of track 1.

<details>
<summary>Track numbers and chapter locations</summary>

1. 0:00 X - Jhayco
2. 3:09 Hecho Para Ti - Latin Mafia / Omar Apollo
3. 5:39 Suave Mix Blass Remix - Calle 13
4. 9:28 Ni Le Cabe - Young Miko
5. 14:12 Mariposas En El Estomago - Rainao / El Laberinto del Coco
6. 17:48 Eoo - Bad Bunny
7. 21:22 Sin Dormir - Slow Jamz
8. 24:45 Malvada - BB Trickz
9. 26:53 Celos - Tokischa / Bulin 47
10. 30:50 Si Es Trucho Es Trucho - Axel Rulay / Farruko / El Alfa
11. 34:53 Girl - Myke Towers
12. 39:25 Sandunguea - Arca
13. 43:49 Suzuki - Fuerza Regida
14. 45:35 Se Me Nota - Chimbala / Omega / Bone
15. 48:36 Macacoa - Rauw Alejandro
16. 51:37 Intocable - Don Omar
17. 54:43 Canalla - Romeo Santos / El Chaval de la Bachata
18. 59:37 Pepas - Farruko
19. 1:04:35 El Makinon - Karol G / Mariah Angeliq
20. 1:07:49 La Mama De La Mama - El Alfa / El Cherry Scom / CJ
21. 1:13:01 Otra Noche En Miami - Bad Bunny
22. 1:16:55 Amanece - Anuel AA / Haze
23. 1:20:15 Nuestra Cancion - Elvis Crespo
24. 1:25:09 La Pari - MJ Nebreda
25. 1:27:58 Chorrito Pa Las Animas - Feid
26. 1:30:44 Largate - Kali Uchis / Helado Negro
27. 1:35:27 Besito - Judeline
28. 1:38:34 Candy - Rosalía
29. 1:41:43 Mojabi Ghost - Bad Bunny / Tainy
30. 1:46:40 Dumbai - Ca7riel / Paco Amoroso

</details>

| Track | Speech span | s | Words ≈ | Hosts | Primary form | Placement | Tied to song | What happens |
| ---: | --- | ---: | ---: | ---: | --- | --- | --- | --- |
| 2 | 03:19.6–03:30.0 | 10.4 | 28 | 1 | intro | intro edge | yes | Being understood for the duration of a record |
| 3 | 05:37.6–05:38.4 | 0.8 | 2 | 1 | ID | gap | no | Partial host ID |
| 3 | 05:41.2–05:49.5 | 8.3 | 24 | 1 | intro | intro edge | yes | Remixer credit |
| 4 | 08:57.8–09:28.0 | 30.2 | 62 | 2 | riff | gap | no | Flirtation story becomes a folklore joke |
| 4 | 09:37.9–09:47.7 | 9.8 | 31 | 2 | intro | intro edge | no | Volume dare and comeback |
| 5 | 11:47.5–11:53.5 | 6.0 | 15 | 1 | promo | inside outro | no | Brief farewell for commercials |
| 5 | 12:26.3–13:06.9 | 40.6 | 84 | 0+ | ad | gap | no | Soap opera trailer with escalating secrets |
| 5 | 13:10.6–13:58.9 | 48.3 | 81 | 0+ | ad | gap | no | Game trailer runs an extended double meaning |
| 5 | 14:22.6–14:31.7 | 9.1 | 19 | 2 | intro | intro edge | no | Dance invitation with a corrective aside |
| 6 | 17:50.7–17:57.9 | 7.2 | 17 | 1 | intro | intro edge | yes | City requests music, artist and title payoff |
| 7 | 21:15.0–21:22.8 | 7.8 | 21 | 1 | ID | gap | no | Co-host names and playful evasiveness |
| 8 | 24:24.3–24:32.3 | 8.0 | 29 | 1 | bit | gap | no | Hometown weather with an absurd Vice City detail |
| 8 | 24:41.7–24:45.1 | 3.4 | 10 | 1 | ID | intro edge | no | Imaging in English |
| 9 | 26:38.9–26:52.9 | 14.0 | 25 | 2 | call-in | gap | no | Radio call invitation follows the orca riff |
| 9 | 27:03.0–27:10.1 | 7.1 | 29 | 2 | intro | intro edge | no | Dancing to make an ex jealous, co-host objects |
| 10 | 29:04.8–29:11.4 | 6.6 | 17 | 1 | promo | break toward ads | no | Sponsorship cue |
| 10 | 29:23.2–29:59.8 | 36.6 | 95 | 0+ | ad | gap | no | Restaurant pitch contrasts two neighborhoods |
| 10 | 30:31.4–30:39.3 | 7.9 | 24 | 0+ | ad | gap | no | End of an influencer product pitch |
| 10 | 30:40.7–30:47.6 | 6.9 | 22 | 0+ | ID | intro edge | no | Artist guest imaging montage |
| 11 | 34:08.3–34:17.8 | 9.5 | 27 | 1 | outro | outro edge | yes | Reaction to the previous song becomes a fast-food joke |
| 11 | 34:24.0–34:53.7 | 29.7 | 71 | 2 | riff | gap | no | Co-host asks for a genre distinction |
| 12 | 37:39.7–37:47.2 | 7.5 | 19 | 2 | promo | break toward news | no | News handoff with a reaction |
| 12 | 38:05.8–39:09.5 | 63.7 | 175 | 0+ | news | gap | no | Two satirical headlines in one bulletin |
| 12 | 39:29.4–39:41.6 | 12.2 | 19 | 1 | intro | intro edge | yes | Location and exclusive artist cue |
| 13 | 41:38.9–41:45.7 | 6.8 | 16 | 2 | promo | inside outro | no | Out-of-breath reaction and ad handoff |
| 13 | 42:00.0–42:35.2 | 35.2 | 100 | 0+ | ad | gap | no | Soda spot uses mock unity and repetition |
| 13 | 42:49.4–43:42.0 | 52.6 | 135 | 0+ | ad | gap | no | Food promotion staged as an exorcism |
| 13 | 43:45.4–43:49.5 | 4.1 | 10 | 1 | ID | intro edge | no | Dance tag |
| 13 | 43:58.1–44:09.5 | 11.4 | 34 | 1 | listener | intro edge | yes | Dedication to a local business |
| 14 | 45:12.7–45:21.4 | 8.7 | 24 | 2 | outro | outro edge | yes | Immediate song reaction turns into a drink tangent |
| 14 | 45:24.7–45:35.2 | 10.5 | 27 | 2 | ID | gap | no | One host lists activities, the other adds a condition |
| 14 | 45:40.9–45:50.9 | 10.0 | 21 | 1 | intro | intro edge | yes | Geographic cue for the next artist pair |
| 15 | 48:22.0–48:35.9 | 13.9 | 43 | 2 | bit | gap | no | Absurd animal theft ends in a mundane food order |
| 16 | 51:12.9–51:20.3 | 7.4 | 12 | 1 | outro | outro edge | yes | Exclusive back-announce |
| 16 | 51:26.0–51:35.6 | 9.6 | 17 | 1 | ID | gap | no | Host names and promise of more music |
| 16 | 51:45.6–51:57.3 | 11.7 | 35 | 1 | intro | intro edge | yes | Contradictory advice before the Don Omar cue |
| 17 | 54:03.9–54:18.2 | 14.3 | 36 | 2 | bit | gap | no | Hot weather versus an even hotter family meal |
| 17 | 54:24.2–54:42.9 | 18.7 | 52 | 2 | ID | gap | no | Dance imperative and exaggerated agreement |
| 17 | 54:48.0–55:02.0 | 14.0 | 35 | 1 | intro | intro edge | yes | Confession about gossip ties into the record |
| 18 | 58:13.7–58:20.5 | 6.8 | 15 | 1 | promo | outro edge | no | Claims the ads are the real party |
| 18 | 58:26.7–58:52.4 | 25.7 | 67 | 0+ | ad | gap | no | Bad choices as a beer identity |
| 18 | 58:52.5–59:29.3 | 36.8 | 114 | 0+ | ad | gap | no | Panic buying plays as apocalypse |
| 18 | 59:33.8–59:36.9 | 3.1 | 6 | 1 | ID | gap | no | Short tag in two languages |
| 18 | 59:48.2–59:59.4 | 11.2 | 24 | 1 | intro | intro edge | yes | Self-reversing buckle-up cue |
| 19 | 64:20.4–64:36.2 | 15.8 | 32 | 1 | ID | intro edge | no | Lineup of genres and host names |
| 20 | 67:38.7–67:44.4 | 5.7 | 9 | 1 | ID | outro edge | no | Flow tease |
| 20 | 67:52.3–68:00.3 | 8.0 | 21 | 1 | intro | intro edge | yes | Title rhythm leads into the record |
| 21 | 70:58.1–71:06.6 | 8.5 | 22 | 1 | promo | inside outro | no | Context-based warning ahead of ads |
| 21 | 71:40.3–72:01.1 | 20.8 | 62 | 0+ | ad | gap | no | Campaign pitch with absurd promises |
| 21 | 72:01.2–72:47.5 | 46.3 | 98 | 0+ | ad | gap | no | Soap-trailer parody and exaggerated casting |
| 21 | 72:55.4–73:00.2 | 4.8 | 13 | 1 | ID | gap | no | Return from ads |
| 21 | 73:06.4–73:10.4 | 4.0 | 10 | 1 | intro | intro edge | yes | Host lightly mocks his own repeat appearance |
| 22 | 76:41.4–76:56.0 | 14.6 | 34 | 1 | ID | gap | no | Stretching the sweep of a welcome to an absurd location |
| 22 | 77:08.0–77:17.2 | 9.2 | 19 | 1 | intro | intro edge | yes | A love theme leads into the next artist |
| 23 | 80:31.1–80:36.0 | 4.9 | 19 | 1 | bit | gap | no | Fragment about a strange incident |
| 24 | 83:27.9–83:37.4 | 9.5 | 14 | 1 | promo | outro edge | no | Self-aware commercial handoff |
| 24 | 83:42.7–84:31.9 | 49.2 | 120 | 0+ | ad | gap | no | Insurer celebrates disaster in a corporate read |
| 24 | 84:48.0–84:58.5 | 10.5 | 23 | 0+ | ad | gap | no | End of a TV-family promo |
| 24 | 84:58.6–85:07.8 | 9.2 | 13 | 1 | ID | intro edge | no | Joke about a family role before the station name |
| 25 | 87:45.6–87:58.0 | 12.4 | 39 | 2 | ID | gap | no | Very different listeners fit the same station |
| 25 | 88:07.0–88:10.4 | 3.4 | 8 | 1 | intro | intro edge | yes | Artist and song cue over first part of the track |
| 26 | 90:50.9–91:03.4 | 12.5 | 48 | 2 | bit | gap | no | Personal question, sideways answer, then cue music |
| 27 | 93:36.0–93:40.3 | 4.3 | 12 | 1 | promo | outro edge | no | Station promise interrupted by ads |
| 27 | 94:00.6–94:46.5 | 45.9 | 119 | 0+ | ad | gap | no | Soap scene resolves into a cleaning product pitch |
| 27 | 95:12.0–95:15.3 | 3.3 | 9 | 0+ | ad | gap | no | Only the tail of a separate pitch is intelligible |
| 27 | 95:20.9–95:26.3 | 5.4 | 13 | 1 | ID | gap | no | Brief imaging with a final expressive sound |
| 27 | 95:34.7–95:39.2 | 4.5 | 8 | 1 | intro | intro edge | yes | Introduction with artist origin |
| 28 | 98:02.2–98:05.1 | 2.9 | 4 | 1 | outro | outro edge | yes | Short artist back-announce |
| 28 | 98:22.7–98:34.1 | 11.4 | 23 | 1 | ID | intro edge | no | Station promise in two languages |
| 29 | 101:52.3–101:59.9 | 7.6 | 15 | 2 | ID | intro edge | no | False last-song announcement and a rebuttal |
| 30 | 105:08.3–105:13.6 | 5.3 | 19 | 1 | promo | outro edge | no | Music break for news |
| 30 | 105:28.1–106:33.1 | 65.0 | 165 | 0+ | news | gap | no | Two comic local stories and a common sign-off |
| 30 | 106:35.6–106:39.6 | 4.0 | 10 | 1 | ID | gap | no | Short radio tag in two languages |
| 30 | 107:00.2–107:04.6 | 4.4 | 9 | 1 | intro | intro edge | yes | Artist and title cue after music has begun |
