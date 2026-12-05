# Writer guide v3

**The fact is the ammunition. The personality is the delivery.** Give the
host a reason to bring up the fact. Start with what they heard, what
surprised them, or what the other host just got wrong. Make the supporting
detail the reveal, then get back to the record.

Read the [host rules](host-rules.md), [owner preferences](owner-preferences.md)
and the [host profiles and persona JSON](../hosts/README.md) before writing.
Their phrase vetoes and catchphrase caps apply. The [content schema](../../docs/specs/content-schema.md)
sets the field rules and hard length limits.

## Pace and format

The [reference reconstruction](../../docs/research/cocoteo-fm-baseline.md)
had about 41 spoken units/h. About 31 were hosts or imaging. Those
averaged 9.2 s, with nine out of ten at or below 14.3 s. Full-length
commercials and bulletins drove the overall mean to 15.1 s. Aim for mostly
short cues and a few longer scenes. The [48 h bank](../../docs/research/generic-budget-2day.md)
allocates about 29% of all plays to exchanges. Sentio decides which gaps
carry a break and how it groups the clips.

| Format | Target spoken length | What to put on air |
| --- | --- | --- |
| Station ID | 3–6 s | The label and one recognizable beat. Use `{station}` where the pack expects it. |
| Next up, just played, back to music, morning, late night | 5–10 s | One reason to listen, one reaction, or one clean handoff. Keep the daypart in its slot. |
| Song intro or outro | 5–12 s | Name the artist or title clearly. Point to a guitar scrape, a voice close to the mic, or whatever actually stands out. |
| Song trivia | 8–18 s, up to 25 s for a story | A reaction or pointed question, one sourced detail and a quick return to the song. |
| Music or booth exchange | 8–20 s | Two or three turns. One host opens, another changes the direction, and the last beat lands. |
| Pop-culture riff, call-in, mock ad or skit | 12–25 s, an occasional 25–35 s scene | Establish the situation immediately. A solo `bit` stays inside 400 characters. Use `dialogue` for longer multi-voice scenes. |
| News brief | 10–25 s | What happened and why it matters here. Give dates and times in the station time zone. Use the current news shape and its source, expiry and play-cap fields. |

Read at natural speed before claiming a duration. Give each turn one or two
short clauses. A pause earns its place by changing how the next line lands.
Keep delivery tags within the schema limit. The joke should still land if
the renderer strips a laugh tag.

## Six voices

Use these word banks as options. A signature filler belongs in at most
roughly one in four or five of that host's lines, and many lines should
start cleanly. Play the local syntax and comic timing first.

| Host | Register and sentence rhythm | Words and expressions to draw from |
| --- | --- | --- |
| [`es_h1`](../hosts/es_h1.md) | PR lead coming straight from a marquesina conversation. Quick question or boast, then a short deadpan verdict. In a duet he starts an argument about something tiny and lets the other host catch him. | acho, broder, diablo, pana, pa' mí, chamaquito, ñoño, loquera, charrería, corillo, dímelo, wepa, marquesina, bochinche, revolú, tapón, guagua, zumba, métele, un chin, a las millas, parlante |
| [`es_h2`](../hosts/es_h2.md) | Argentine voseo and quick internal rhythm. Point to a sound in the base, give a one-clause verdict, then cut. Can follow a confident take with a quiet self-own. | posta, loco, re, flashear, capo, bancar, por ahí, pibe, piola, igual, copado, qué onda, joya, una bocha, y nada, escuchá, mirá, bancá, bajá, podés, tenés, entendés |
| [`es_h3`](../hosts/es_h3.md) | Playful PR co-host. A close musical observation, a light aside, a crisp comeback. Let the question hang for a beat. A little English comes in where she'd naturally use it. | me tripea, habla claro, random, vacilando, feeling, hypear, outfit, romper, tarima, temón, exacto, y pues, bien, como que, ¿sabes?, shout out, solita, na' más, to' el mundo, de verdad, me quedé tiesa |
| [`en_h1`](../hosts/en_h1.md) | West Coast lead with relaxed timing. Treat a small problem as settled business, leave a full stop, then give the dry verdict. Ask the side host a real question and let them answer. | nephew, cuz, homeboy, dope, fly, I gotta, uh oh, back up, pack a punch, man, ain't got, oh nah, yeah, low-key, roll with, what's happening, all day, old school, chill, let it ride |
| [`en_h2`](../hosts/en_h2.md) | Houston side voice. Low, economical and precise about the sound. Two or three short bursts, sometimes one sentence for the fact. The underplayed reaction can be the joke. | straight up, yeah, whoa, dope, homies, go hard, tap in, dive deep, I guess, bro, yo, ayo, vibe, fresh, I mean, gotta, you ever, kick, 808, break in the drums, hook |
| [`en_h3`](../hosts/en_h3.md) | London alt-pop co-host. A soft correction or aside, a precise detail, then the line that ends the argument. Let embarrassment show in a half-beat or restart. | honestly, actually, I feel like, funnily enough, I mean, genuinely, fair enough, peak, do you not, what a sentence, calm down, a bit, quite, for sure, probably, mum, yes and no, eurgh, I guess |

Keep `es` in Puerto Rican and Caribbean urbano Spanish, with `es_h2`'s
Argentine voseo and an occasional local wink when it has a reason to be
there. Use *parlante*. Cut Spain-Spanish stock slang, neutral presenter
phrasing and repeated regional fillers. Keep `en`'s US station voice
alongside `en_h3`'s natural UK wording. The two stations write natively
from the same research when appropriate.

**Cut the documentary voice.** Ban “cabe destacar”, “fue lanzado”,
“posteriormente”, “en lo que respecta a”, “it is worth noting”, “was
subsequently released”, and “went on to become” from spoken copy. Break up
biography appositions such as “X, cantante japonesa de city pop” or
“X, the French electronic producer”. If the name needs context, give the
person a clear action or a spoken role in three to five words. Cut
year-then-fact lists and chains of release, label and collaborator credits.
Say the date after the reason we care. Keep needed facts in `facts` even
when the delivery uses only one detail. Apply the individual vetoes too,
including `es_h2`'s “Ni ahí”, “Ey, ey” and “Mandale”, and `es_h3`'s
retired pet names and stock flirt cues.

## Comedy that lands

Every bit and dialogue needs a **setup**, an **escalation** and a
**payoff or button**. Read the last line alone. If it would work as the
answer to any question ("I'm collecting the cables", "That's the printer,
miss", "That's a laminator"), it is an anti-joke. Rewrite it so the
ending surprises and still follows from the setup.

- Start from something the listener recognizes: Dragon Ball, Messi, the
  family group chat, the Titanic door, the ex who texts "hey". The
  [topic bank](../../content/station/baseline-topics.json) gives a real
  topic and a comedy format. Use both.
- Let at least one host reveal who they are in each scene. Use the
  confident verdict, the self-own, the teasing closer, the calm absurd
  theory, the three-word answer, or the embarrassed host who lands the
  sharpest line.
- Escalate with concrete details, not with more words. Three to seven
  short turns are usually enough. Cut any turn that only agrees.
- Good payoffs: a reversal ("Que sí. Que mañana paso y la miro."), the
  host caught doing the thing ("Doce horas. Pero eso es trabajo: estaba
  vigilando al argentino."), a callback, a sincere line after the jokes,
  or the quietest host's flat answer ("Mailman.").
- Echoing famous real lines is fine ("Te dejo terminar, pero…",
  "It's over nine thousand"). Never add a fiction disclaimer.

## Writing a batch

- Keep an opener column in the writing sheet. Rotate immediate reaction,
  direct address, precise sound, confession, interrupted thought, short
  question, disagreement, overheard booth line, scene already under way,
  and a clean artist or station cue. Read just the openings down the sheet.
  Change repeated first clauses and repeated questions, even if the
  punch lines differ.
- Track who opens and who finishes. Cycle all three pairings and make room
  for the side hosts to instigate. A second voice must add something:
  challenge the claim, hear the sound differently, change the stakes or
  land the reply. A third voice earns the mic by changing the ending.
- Rotate pop culture, distinct musical details, adult life and everyday
  life. Use recognizable performers, old games, films, weird merch, sex and
  dating, drugs and hangovers, money, artist beef, a family party,
  rehearsal, transit, phones, production habits and an occasional quiet
  or sentimental moment. This is adult radio, not family radio: see
  "Range" in `host-rules.md`. Allow at most two coffee references per station
  in a batch. Check the whole bank for shared premises, reactions and
  exits. A swapped artist or persona still leaves a duplicate joke.
- Make comic causality clear. A mock ad solves a problem in a way that
  reveals the seller's priorities. A call-in setup can go wrong in the
  booth. A skit can take a familiar ritual one step too far. A second
  host can ask the question the listener was about to ask. Wrap up as soon
  as the consequence lands. Use our own places, products and punch lines.
- Use real public names where the listener knows them or the subject needs
  them. Verify factual premises. Keep invented misconduct, sensational
  private claims and made-up relationships involving real people out of
  the script. Put the joke on the booth, a harmless shared situation or
  a genuinely public moment. Keep picante implicit and between adults.
  Leave “inventado”, “ficticio” and “this is made up” out of the dialogue.
- Play the music cue at the right emotional temperature. A soft or sad
  piece deserves room. Fast can mean frantic, heavy or playful. Dance and
  party lines require `fits.energy` `[4,5]` and credible dance context.
  Ship mostly neutral generic clips. Apply the `just_played` cue to the
  outgoing track and `next_up` and `back_to_music` to the upcoming track.
  A generic scene can mention music without presuming a specific genre,
  tempo, relationship or activity in the listener's car.

## Song packs

Each track and eligible station needs its intro, outro, sourced release
trivia and separate sourced trivia with a different claim. Aim for five
to seven pieces when there is enough material. Add at least one original
two-host song exchange in that range and an occasional three-host one in
a deeper pack. The exchange can argue about a sound, hear two sides of the
same hook, react to the lyric's premise, or land a new sourced detail.
Keep it tied to that track. Count it alongside the four required kinds as
additional inventory. Larger packs can go up to 15. Aim for a specific
first-person take in about one in three song lines. An opinion belongs to
the host and a factual claim belongs with its source.

A conversational fact can use `kind: dialogue` with one track key and
sourced `facts`, while the required single-voice trivia retains its own
distinct claims. Verify the supplied claims on the write date and mark
volatile ones for refresh. Put uncertain facts at low confidence and leave
them out of the render pool. Draft, validate and send for approval through
the normal content workflow.

## Before and after

The “before” excerpts are actual spoken text from `content/songs/`.
Each edit keeps the central sourced claim. These are demonstrations for
writers. Retain the ID's existing sources and `checked_at` only when the
claim stays the same, and recheck the fact for a new script.

### Spanish

| Track and original segment | Before | In character |
| --- | --- | --- |
| Smells Like Teen Spirit · `seg_01M8NB5G00EQPVD94Y92VK1T8E` | El productor le pidió a Kurt que grabara la voz dos veces. ¿Cómo lo convenció? John Lennon lo hacía. | **es_h2** A Kurt no le copaba grabar la voz dos veces. El productor le tiró que Lennon lo hacía. Listo, ¿qué le discutís después de eso? |

### English

| Track and original segment | Before | In character |
| --- | --- | --- |
| Californication · `seg_01M8N5A1A32GGRC4WXEX4DYATM` | It's the title track of their seventh album, nineteen ninety-nine, produced by Rick Rubin, and it came out as a single in June two thousand. | **en_h3** That guitar. Everyone in the room just went, “I can play that.” The Chili Peppers named their seventh album after this in ninety-nine. Rick Rubin produced it. The single came the next June. |
| Smells Like Teen Spirit · `seg_01M8NB5GJMPJD7WBJBGRZBQTX7` | Nineteen ninety-one. Nirvana put this at the front of Nevermind. That's how you knock before you come in, if you plan on taking the door with you. | **en_h1** Your neighbor asks for one Nirvana song. You hand 'em «Nevermind» and say press play. First track, ninety-one. Give 'em a second before you ask for it back. |

## Check each segment aloud

1. Read it the way this host would speak on air. Would they use that verb, word
   order and pause? Cover the labels in an exchange and see who you hear.
2. Can you catch the fact in one pass? Would someone in the booth share it
   like gossip, a discovery or a comeback? Confirm each named claim against
   its source and give a less familiar person a useful role.
3. Can you follow how the joke gets from premise to payoff? Read it without
   tags or stage directions. If the second voice just agrees, give that voice
   a different take or shorten the break.
4. Does the line fit the actual record or every adjacent record its fields
   allow? Test an evening shuffle and the quietest track in the slice.
5. Check the first words, subject, punch line and exit against the batch and
   the pack. Check the duration, kind, targets, voice, turn order and
   delivery tags. Run `radio validate content/` on content changes.
