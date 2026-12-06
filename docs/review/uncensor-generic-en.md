# Reescritura sin censura de la comedia genérica `en`

Se reescribieron 261 guiones de `content/generic/en/` en el mismo sitio:
las 157 filas 269–425 de `censorship-audit-flags.json` y otros 104
guiones elegidos entre los más domésticos, mansos o repetidos de las
categorías que superaban su cuota. No se borró ni se añadió ningún guion.
Cada uno conserva `id`, `kind`, formato, archivo, reparto de voces, `fits` y
`status`. Cambian el texto, las etiquetas `topic:` y `seed:` y, cuando la
premisa anterior citaba un dato, `facts` queda vacío.

## Cuentas por categoría (`bit` + `dialogue`)

| Categoría | Cuota | Antes (`develop`) | Después |
| --- | ---: | ---: | ---: |
| `adult_life` | 200 | 0 | 200 |
| `anime_games` | 115 | 115 | 115 |
| `booth_banter` | 100 | 150 | 100 |
| `cinema_tv` | 120 | 120 | 120 |
| `everyday` | 70 | 160 | 70 |
| `food_travel` | 95 | 125 | 95 |
| `hypothetical` | 95 | 126 | 96 |
| `music_talk` | 150 | 151 | 151 |
| `pop_culture` | 100 | 101 | 101 |
| `sports` | 100 | 101 | 101 |
| `tech_internet` | 105 | 106 | 106 |
| sin clasificar | – | 13 | 13 |

A `adult_life` pasaron: 90 de `everyday`, 50 de `booth_banter`, 30 de `hypothetical`, 30 de `food_travel`. Antes de esta rama tenía 0 guiones.

### Excedente que queda

`adult_life` queda exactamente en 200. Quedan cinco categorías con un guion de
más: `hypothetical`, `music_talk`, `pop_culture`, `sports` y `tech_internet`.
Es aritmética del inventario anterior: hay 1.268 guiones editoriales para 1.250
plazas (463/450 `bit`, 805/800 `dialogue`) y 13 no tienen categoría, así que
1.255 clasificados no caben en cuotas que suman 1.250. Sin borrar guiones ni
quitar etiquetas, los cinco sobrantes tienen que estar en alguna categoría.
Cuatro de esos +1 ya existían en `develop`. `status` no muestra nada pendiente
de escritura.

## Comprobaciones

- `radio validate content/`: pasa (las únicas advertencias son de cobertura de
  canciones, ajenas a esta rama).
- `radio baseline status --station en`: `adult_life` 200/200, columna `To write`
  en 0.
- `radio baseline lint --station en --strict`: 0 hallazgos.
- Semillas: ninguna repetida.

## Notas para escuchar

- `[pause]` antes del remate sigue siendo frecuente en los guiones nuevos. Se
  quitó de dos de cada tres diálogos que terminaban así; conviene escuchar si
  aún suena a molde.
- `en_h3` cierra más escenas que antes, porque su perfil pide que la vergüenza
  acabe en la línea más afilada.
- Las premisas de `adult_life` se repiten entre dos y cinco veces con ángulos
  distintos (el banco `en` es limitado). El lint compara palabras, no ideas.

## Filas marcadas por la auditoría, por grupo

### `dj-trouble-request` (8)

#### `seg_01M8X340S7VNBJ2H82Y39FGGTC` · exchange · `dialogue`

`music_talk` · `wedding-playlist-politics/mock_news` → `music_talk` · `tour-rider-demands/ranking`

**Antes**

> **en_h1** Live from the reception. The aunties have taken the DJ table.  
> **en_h3** Their demand, the «Cha Cha Slide», three times back to back.  
> **en_h1** DJ tried to sneak in a slow jam. Auntie Pat unplugged him.  
> **en_h3** The bride asked for her own first dance. Request denied.  
> **en_h1** And this just in. Somebody slid him a napkin asking for a sad indie song about a man who never texted back.  
> **en_h3** Sources say it's a very good song.  
> **en_h1** Girl. At a wedding?  
> **en_h3** [sighs] Back to the studio.  

**Después**

> **en_h1** Ranking tour rider demands. Second place, a bed in every green room.  
> **en_h3** That's quite practical.  
> **en_h1** That bed gonna get visitors.  
> **en_h3** It's a single.  
> **en_h1** Never stopped your bass player. First place. A weed sommelier.  
> **en_h3** What does he even do?  
> **en_h1** Sniffs it. Says, «Notes of couch.»  
> **en_h3** [sighs] Hire him. Someone needs to tell me what that man rolled out of my pillowcase.  

#### `seg_01M8X4CJ0STDXHDS1717YA8M3V` · riff · `bit`

`music_talk` · `wedding-playlist-politics/would_you_rather` → `music_talk` · `ticket-queue/mock_news`

**Antes**

> **en_h2** Wedding. Two choices. Skip the bride's song. Or skip auntie's. Bride. Easy. Bride gets one day. Auntie gets every holiday till I'm gone. Bride cried a little. Auntie sent me home with a plate. [pause] Correct choice.

**Después**

> **en_h2** News. Ticket queue. Ninety thousand ahead. Houston man waited six hours. Price tripled twice. Sold his speakers. Sold his grill. Got a quote on a kidney. Made the front. One seat. Behind a pole. Restroom side. Bought it. [pause] Show got moved to his wedding night. He's now listing the wedding.

#### `seg_01M8YB34QFM5047TNNE6R9K6SJ` · exchange · `dialogue`

`music_talk` · `dj-request-hell/roast` → `music_talk` · `boy-bands-vs-girl-groups/would_you_rather`

**Antes**

> **en_h3** You asked a club DJ to play «something with a beat».  
> **en_h1** Reasonable request.  
> **en_h3** During a beat.  
> **en_h1** I wanted a different one.  
> **en_h3** Then you asked him to turn it down so he could hear what you meant.  
> **en_h1** Says the lady who requested a song and then asked to skip to the quiet part.  
> **en_h3** The quiet part is the best part.  
> **en_h1** Girl, you had a whole club shushing each other for a flute.  
> **en_h3** And all four of them said it was lovely.  

**Después**

> **en_h3** Would you rather date a whole boy band, or be managed by the Spice Girls?  
> **en_h1** Whole band at once?  
> **en_h3** There's a rota.  
> **en_h1** Which one's the quiet one?  
> **en_h3** The one you end up crying on at four in the morning.  
> **en_h1** And the girls?  
> **en_h3** Brutal. One of them asks what you paid for that jacket and you never recover.  
> **en_h1** I'll take the managers. I'd be Chill Spice.  
> **en_h3** [pause] You'd be Sacked Spice. By lunch. For eating the catering and napping in the wig box.  

#### `seg_01M8YV8WA2H8NEADFMTB3TWRNA` · riff · `bit`

`music_talk` · `wedding-playlist-politics/fake_ad` → `music_talk` · `vinyl-no-record-player/fake_ad`

**Antes**

> **en_h2** Wedding DJs. Auntie Radar. One stands up. Slow beep. Walking. Faster. Holding a napkin. Faster. Tested it Saturday. Solid tone. Looked up. Nobody. Looked left. Nobody. Looked down. Under the table. Twelve of 'em. Crawling. In formation. Gave 'em the laptop. Left through the kitchen.

**Después**

> **en_h2** No record player? Get Sleeve Life. Rare vinyl, no needle. Lean it by the couch when company comes. Premium, a man in your closet hums it. Deluxe, he hums slower when things get going. Fine print. He takes requests. [pause] He wants the lights on.

#### `seg_01M8YBXVE8D53367BX3V6VFP2M` · fake_ad · `bit`

`music_talk` · `wedding-playlist-politics/confession` → `music_talk` · `crying-in-the-car/fake_ad`

**Antes**

> **en_h3** Right, small admission with a product attached. I sneaked my own song into a wedding queue and an auntie caught me. So I've made the Lanyard. It says "DJ's assistant", and nobody questions you. Except the auntie, who now thinks I work there. I've done nine weddings. I've got a golden anniversary in June. I still can't mix. I just nod very seriously at the laptop.

**Después**

> **en_h3** Having a sob in the car after seeing his new girlfriend? Try Weep Tint. Windows go black the moment your lip wobbles. Premium plays loud drill, so passers-by assume you're hard. Deluxe wipes your nose, which nobody should have to. [pause] Fine print. From outside, black windows and a rocking car look like something else. People have started applauding.

#### `seg_01M8YWPPFHRXTAJ7FVHW9V8120` · skit · `bit`

`music_talk` · `dj-request-hell/hot_take` → `music_talk` · `auto-tune-debate/nostalgia`

**Antes**

> **en_h2** Hot take. «Play something good» is a great request. Tested it. DJ looked hurt. Played his own track. Four minutes. Staring at me. So I nod. He restarts it. I nod harder. Hour three. Can't leave. He's got a remix.

**Después**

> **en_h2** Oh-nine. Everybody tuned. Me too. Broke up on voicemail. Full tune. «It's not you-ou-ou.» She played it at a party. Slapped. People asked for the file. Now it's her ringtone. New man dances to it. [pause] I want royalties.

#### `seg_01M8ZC8W0DKKH14WDFE0HEZEGG` · exchange · `dialogue`

`music_talk` · `dj-request-hell/nostalgia` → `music_talk` · `boy-bands-vs-girl-groups/confession`

**Antes**

> **en_h3** At our school disco the DJ had a request box. A shoebox with a slot.  
> **en_h2** Used it.  
> **en_h3** Same song, every week, in different handwriting.  
> **en_h2** Forger.  
> **en_h3** Left hand, right hand, and once with my foot.  
> **en_h2** He bought it.  
> **en_h3** He thought the whole year was begging. Played it eleven times in one night.  
> **en_h2** Crowd.  
> **en_h3** Livid. They set up a committee to find out who'd started it.  
> **en_h2** Caught you.  
> **en_h3** [whispers] I chaired it. We blamed a boy called Gareth.  

**Después**

> **en_h3** Confession. Last Christmas, three wines in, I wrote a very explicit letter to a reunited boy band.  
> **en_h2** Which one.  
> **en_h3** All five. One envelope.  
> **en_h2** Efficient.  
> **en_h3** Mum found the draft. She had notes.  
> **en_h2** On what.  
> **en_h3** She said it favoured the blond one and the others would be hurt.  
> **en_h2** Fair.  
> **en_h3** So we rewrote it together, at the kitchen table, in total silence.  
> **en_h2** Whoa.  
> **en_h3** [pause] Then she signed it. I've never had a reply. She has.  

#### `seg_01M8YX0ENE3FNADKE1H821Q4XM` · exchange · `dialogue`

`music_talk` · `wedding-playlist-politics/roast` → `music_talk` · `super-bowl-halftime-best/roast`

**Antes**

> **en_h2** Heard your wedding set. Six ballads. Straight.  
> **en_h3** It was romantic.  
> **en_h2** Groom cried. Caterers cried.  
> **en_h3** Moved, all of them.  
> **en_h2** Floor empty. Auntie walks up. Wants «Cupid Shuffle».  
> **en_h3** And I played it.  
> **en_h2** Slow. Acoustic.  
> **en_h3** Well, yes.  
> **en_h2** They did it anyway.  
> **en_h3** [sighs] All forty aunties, every step, at a quarter speed, looking straight at me. It lasted till Tuesday.  

**Después**

> **en_h2** You did a halftime show. Her birthday.  
> **en_h3** It was a tribute.  
> **en_h2** Rode in on a mobility scooter.  
> **en_h3** It was the platform.  
> **en_h2** Dancers.  
> **en_h3** Two of my cousins in bin bags.  
> **en_h2** Wardrobe issue.  
> **en_h3** One nipple. Mine. Briefly.  
> **en_h2** Nine seconds. Her nan counted.  
> **en_h3** Nan was supportive.  
> **en_h2** Nan filmed.  
> **en_h3** [pause] And sold it to the family chat for a tenner. I've asked for a cut.  

### `air-guitar-mishap` (6)

#### `seg_01M8X41P4JB4STTFK77C8MGJ67` · skit · `dialogue`

`anime_games` · `guitar-hero-plastic-legends/nostalgia` → `anime_games` · `fortnite-emotes-at-parties/mock_news`

**Antes**

> **en_h2** Guitar Hero Two. «Free Bird».  
> **en_h1** You was a legend on that plastic.  
> **en_h2** Expert.  
> **en_h1** Then your uncle put a real one in your lap.  
> **en_h2** Looked for the buttons.  
> **en_h1** You strummed it once and waited on the little green light.  
> **en_h2** Still waiting.  
> **en_h1** You still got that real guitar in the corner for company?  
> **en_h2** Painted five dots on it.  
> **en_h1** And what can you play now?  
> **en_h2** Green.  

**Después**

> **en_h2** News. Man hits the Floss at a bachelor party.  
> **en_h1** Dancer asked him to stop.  
> **en_h2** Tipped her to watch.  
> **en_h1** Then did the default dance for forty minutes straight.  
> **en_h2** She put a dollar on him.  
> **en_h1** His first one ever.  
> **en_h2** Now he wants a stage name.  
> **en_h1** Oh, nah. What he pick?  
> **en_h2** Default Daddy.  

#### `seg_01M8X3XD4SS6H0RFN0YJP4R7CZ` · skit · `bit`

`music_talk` · `air-guitar-in-traffic/would_you_rather` → `music_talk` · `gym-playlist-power/confession`

**Antes**

> **en_h3** Would you rather get caught doing air drums by the car next to you, or air guitar by your boss? Drums. Please. I've done the boss one. Full solo, eyes shut, at a red light, and when I opened them he was in the next lane. We held eye contact. Then he came in on air bass. Neither of us has mentioned it, but on Mondays he nods at me in time.

**Después**

> **en_h3** There's one song that makes me lift like a lorry driver, and it's the one my ex attached to the breakup text. Said it explained things. So now I deadlift to being dumped. Up fifteen kilos. Absolutely hench. Saw him last week and he asked, all gentle, if I'd been crying. I picked up the bench he was sat on. [pause] Put it down outside. He's still there. It's started raining.

#### `seg_01M8YA94AZT8Z1TA3SSDMNFVMA` · riff · `bit`

`music_talk` · `air-guitar-in-traffic/confession` → `music_talk` · `skipping-album-skits/confession`

**Antes**

> **en_h1** Lemme own up. I do a full air guitar solo at red lights, with a air pedal. Light turn green, I'm still on the wah. Dude behind me ain't even honk. He walked up to my window, held a lighter in the air and requested «Free Bird». I ain't know the ending. We been sitting there since spring.

**Después**

> **en_h1** Confession. I don't skip album skits. I act 'em out. Last night I'm doing the answering machine skit in bed, deep voice, «Yo, call me back, it's about the money.» My girl thought I had another woman. Then the phone rang. It's the weed man. «Call me back. It's about the money.» [pause] I ain't ever been that proud of my delivery, or that single.

#### `seg_01M8YAYCYS9KBW2SWCTMTQWFVB` · skit · `dialogue`

`anime_games` · `guitar-hero-plastic-legends/call_in` → `anime_games` · `dragon-ball-transformations-for-daily-problems/roast`

**Antes**

> **en_h3** Nico in Reno's rung. Hundred percent on «Through the Fire and Flames», on Guitar Hero, expert.  
> **en_h1** Man got fingers like a spider.  
> **en_h3** So his mate's band lost their guitarist and asked him in.  
> **en_h1** Uh oh. He tell 'em he ain't never held a real one?  
> **en_h3** He told them he only does five buttons.  
> **en_h1** How they take that?  
> **en_h3** They put coloured stickers on a real guitar.  
> **en_h1** And?  
> **en_h3** He's marvellous at the green one. They've written the whole album around it.  

**Después**

> **en_h3** You tried to go Super Saiyan so you'd last longer in bed.  
> **en_h1** It's a technique.  
> **en_h3** Forty seconds of screaming with your hair up.  
> **en_h1** Power level was climbing.  
> **en_h3** The downstairs neighbour banged on the ceiling.  
> **en_h1** Man was powering me up.  
> **en_h3** Your girl got her book out.  
> **en_h1** She was supporting.  
> **en_h3** Finished a whole chapter. Then you went Super.  
> **en_h1** And?  
> **en_h3** Nine seconds, love. The scream was longer than the form.  

#### `seg_01M8YW5GRQ4DS0VD3BNEMXEMW4` · skit · `dialogue`

`anime_games` · `guitar-hero-plastic-legends/would_you_rather` → `anime_games` · `the-sims-pool-ladder/confession`

**Antes**

> **en_h1** Rather. Legend on the plastic guitar and can't play a lick, or just okay on both.  
> **en_h2** Plastic.  
> **en_h1** Man at the cookout hand you a real acoustic.  
> **en_h2** Ask for buttons.  
> **en_h1** He ain't got buttons.  
> **en_h2** Brought stickers.  
> **en_h1** On that man's guitar?  
> **en_h2** Five colors.  
> **en_h1** How you sound?  
> **en_h2** [pause] Five stars.  

**Después**

> **en_h1** Confession. I made a Sim of your ex.  
> **en_h2** Why.  
> **en_h1** Research. Put him in a pool.  
> **en_h2** Ladder.  
> **en_h1** Gone. Then I got to feeling bad and gave him a hot tub.  
> **en_h2** Soft.  
> **en_h1** He met somebody in it.  
> **en_h2** Who.  
> **en_h1** The Sim of you.  
> **en_h2** ...  
> **en_h1** Nephew, they went at it all weekend. Little hearts.  
> **en_h2** Take the tub's ladder.  

#### `seg_01M8YWTWZW2KH1BMHG3GQDYEH8` · skit · `bit`

`music_talk` · `air-guitar-in-traffic/roast` → `music_talk` · `crowd-sings-louder/nostalgia`

**Antes**

> **en_h1** Pulled up to a red light and Houston in the next lane going crazy on air drums. Eyes shut. Light go green. Eyes still shut. Cars honking, and this man taking the honks as crowd noise. Stood up through the sunroof and thanked Phoenix.

**Después**

> **en_h1** Oh-six, whole arena sang so loud the singer sat down and ate a sandwich. I seen it from row two. She held that mic out the whole second verse. Girl next to me sang straight into my ear, off key, with her whole chest. We got married in the parking lot, divorced by the encore. [pause] She still got my half of the sandwich.

### `lookalike-gas` (6)

#### `seg_01M8X3410M6K5W88Z2B0HGDK39` · skit · `bit`

`pop_culture` · `lookalike-contest/ranking` → `pop_culture` · `wax-museum-figures/mock_news`

**Antes**

> **en_h3** Booth lookalikes, ranked. Third, Houston, as a hoodie. Second, our West Coast man, as everybody's uncle. And first, I'm afraid, me. Someone said I had the hair, so I entered a Timothée Chalamet contest. You know, like that one in New York where the real one turned up. [pause] I came sixth. Behind a mop in a cardigan.

**Después**

> **en_h3** Breaking. A London woman, five proseccos into a works do, got locked in a wax museum, told a famous footballer figure about her exes and her overdraft, and kissed him. Warm lips. [pause] Warm. It was the security guard on his break, standing dead still because nobody's spoken to him like that since March. They're seeing a film Friday. He's asked her to bring the overdraft.

#### `seg_01M8X3S3GC2NPAAC8MVN9DH9KM` · fake_ad · `dialogue`

`booth_banter` · `celebrity-lookalike-sighting/fake_ad` → `adult_life` · `ex-keeps-the-spare-key/fake_ad`

**Antes**

> **en_h3** Want to be spotted at a petrol station? Hire a Nearly Famous.  
> **en_h1** Who you got?  
> **en_h3** A man who looks exactly like Usher from the left.  
> **en_h1** And from the right?  
> **en_h3** Geography teacher.  
> **en_h1** What's on the premium?  
> **en_h3** He winks and drives off before anyone can check.  
> **en_h1** Hold up. I met him Tuesday. Talked to that man twenty minutes about lawn fertilizer.  
> **en_h3** We haven't had him out since Saturday.  
> **en_h1** So Usher real passionate about grass.  

**Después**

> **en_h3** Ex still got your spare key? Meet Lock Fairy. She pops round and changes everything.  
> **en_h1** Even the vibes?  
> **en_h3** Locks, wifi, passwords. The good pillow, which he'd already nicked.  
> **en_h1** What if he's down at the rooftop pool?  
> **en_h3** Premium. Lock Fairy gets in beside him, looks unbelievable, and asks who he is.  
> **en_h1** That's cold, cuz.  
> **en_h3** Fine print. Lock Fairy now also has a key.  
> **en_h1** She give it back?  
> **en_h3** No. She's on my sofa in my dressing gown asking what's for tea.  

#### `seg_01M8YA947JTQT4KYJ4QAQDY1PJ` · skit · `dialogue`

`booth_banter` · `celebrity-lookalike-sighting/would_you_rather` → `adult_life` · `drunk-tab-mystery/mock_news`

**Antes**

> **en_h3** You swore you saw Adele buying screen wash. I've investigated. It was a man called Colin with a lovely fringe.  
> **en_h2** Sang.  
> **en_h3** He did. Brilliantly, annoyingly.  
> **en_h2** Rather.  
> **en_h3** Rather what?  
> **en_h2** Real Adele, silent. Or Colin, singing.  
> **en_h3** Well, Colin. Obviously.  
> **en_h2** Good.  
> **en_h3** Why good?  
> **en_h2** Behind you.  
> **en_h3** [whispers] Hello, Colin. Do you know «Someone Like You»?  

**Después**

> **en_h3** Breaking. A woman in Peckham has opened her banking app.  
> **en_h2** Don't.  
> **en_h3** Fifty-eight quid on shots. Forty quid on a cab down her own street.  
> **en_h2** She lives there.  
> **en_h3** Then a hundred and twelve pounds, labelled «round for the birthday boy.»  
> **en_h2** Whose birthday?  
> **en_h3** A stranger's. He congratulated her on it and she got emotional.  
> **en_h2** Nice of her.  
> **en_h3** He's posted a thank you. He's wearing her shoe on his head, and the caption says «wifey».  

#### `seg_01M8YA948AN0PPYQAQS41222FA` · riff · `bit`

`pop_culture` · `lookalike-contest/hot_take` → `pop_culture` · `celebrity-fragrance/ranking`

**Antes**

> **en_h2** Hot take. Lookalike contests need security. Twenty twenty-four, New York, real Timothée Chalamet walked up to his own. So I held a Houston one. Me lookalikes. Four hundred black hoodies. Couldn't find a winner. Couldn't find me. Everybody went home. [pause] Went home with the wrong family. Three weeks. Nobody's noticed.

**Después**

> **en_h2** Booth fragrances. Ranked. Three, London. «Mild Panic.» Smells like a night bus. Two, me. «Eight Oh Eight.» Cologne and a hot car seat. One, West Coast. «Dispensary.» One spray, police dog sits down and asks for snacks. [pause] Dog's got a loyalty card now.

#### `seg_01M8YWTX021PBEJ64QAV1S4HGB` · exchange · `dialogue`

`booth_banter` · `celebrity-lookalike-sighting/hot_take` → `adult_life` · `washed-hand-stamp/ranking`

**Antes**

> **en_h2** Saw Shakira. Gas station. Pump four.  
> **en_h3** What was she wearing?  
> **en_h1** I went and checked. Big sunglasses, blonde wig, humming.  
> **en_h3** And?  
> **en_h1** That's Reginald. He do her hips for birthday parties.  
> **en_h2** Hips were real.  
> **en_h1** Twenty years of practice, nephew. Two knee braces.  
> **en_h3** So it wasn't her at all.  
> **en_h2** Hot take. Better.  
> **en_h3** You can't be better at being someone else.  
> **en_h2** She never pumped my gas.  

**Después**

> **en_h2** Worst places for a club stamp. Ranked. Three, forehead.  
> **en_h3** Slept on your hand, did we.  
> **en_h2** Two, neck.  
> **en_h1** That's a explanation at Sunday dinner.  
> **en_h2** One.  
> **en_h3** Go on.  
> **en_h2** Somebody else's backside.  
> **en_h1** Back up. How you know it transferred?  
> **en_h2** Mirror.  
> **en_h3** How did you see her mirror and her bum and not your keys?  
> **en_h1** Keys wasn't the priority, girl.  
> **en_h2** Bouncer needed to check it. For re-entry.  

#### `seg_01M8WYZV29239C5RQG2P5YPMMB` · exchange · `dialogue`

`booth_banter` · `celebrity-lookalike-sighting/confession` → `adult_life` · `birthday-table-deposit/call_in`

**Antes**

> **en_h2** Saw Drake at the gas station.  
> **en_h3** You did not.  
> **en_h2** Took a picture.  
> **en_h3** Show me. [pause] That's a man in a Raptors hoodie.  
> **en_h2** Yeah.  
> **en_h3** Fine. I'll confess. I once asked a waiter for an autograph because I thought he was Harry Styles.  
> **en_h2** He sign it?  
> **en_h3** He signed the bill. I still paid it.  

**Después**

> **en_h2** Caller. Nia. Collecting the table deposit.  
> **en_h3** Brave. How many have paid?  
> **en_h2** Her. Twice.  
> **en_h3** And the birthday girl?  
> **en_h2** Asking why it's not a bigger table.  
> **en_h3** Charming. What about the rest?  
> **en_h2** One sent a voice note crying. From Cancún.  
> **en_h3** Oh, that's got to be a refund.  
> **en_h2** Nia spent it.  
> **en_h3** On what?  
> **en_h2** [pause] A table for one. Same club. Same night.  
> **en_h3** [sighs] Right next to them? Nia, I think I fancy you.  

### `dating-profile` (5)

#### `seg_01M8X2W87D0TD3KZB3FHVXSFN9` · exchange · `dialogue`

`tech_internet` · `dating-profile-cliches/confession` → `tech_internet` · `browser-history-fame/would_you_rather`

**Antes**

> **en_h1** Lemme be real. My old dating profile had the fish picture.  
> **en_h2** Big one?  
> **en_h1** Biggest. Silver. Little scar on the lip.  
> **en_h2** [pause] That's Gary.  
> **en_h1** Who Gary?  
> **en_h2** Dock guy rents him. Ten dollars.  
> **en_h1** He rent him to you too?  
> **en_h2** Tuesdays and Fridays.  
> **en_h1** Man. We been courting with the same fish.  

**Después**

> **en_h1** Pick your poison. Browser history on a billboard, or your notes app read out at your mama's birthday?  
> **en_h2** Billboard.  
> **en_h1** Man, your history got «can you smoke a grape» in it.  
> **en_h2** Drivers are busy.  
> **en_h1** And «how long do a hickey last», four times this week.  
> **en_h2** Notes app is worse.  
> **en_h1** What's worse than that?  
> **en_h2** Poems.  
> **en_h1** About who, nephew?  
> **en_h2** [pause] Your auntie.  
> **en_h1** Put me on the billboard. Put me on two of 'em.  

#### `seg_01M8Y9RW04WJ2F9X3CJECQWZVK` · call_in · `bit`

`booth_banter` · `dating-profile-for-cohost/ranking` → `adult_life` · `date-mistakes-the-valet/call_in`

**Antes**

> **en_h3** Liv in Austin wants us to rank the dating bios we'd write each other. Third, mine for Houston. «Good listener, possibly asleep.» Second, his for our West Coast man. «Has ribs.» And first, theirs for me. «Pretty. Sorry. Will cancel.» I was livid. Then forty men matched it. I've cancelled on every single one.

**Después**

> **en_h3** Liv in Austin rang. First date at a swanky place. She tosses her keys to a fit man by the door and goes, «Careful with her.» He's not the valet. He's waiting for his own date. Both get stood up on the same step, split a garlic bread, and at midnight he asks where she parked. [pause] Best night she's had in years. Also her car's been towed with his coat in it.

#### `seg_01M8YA372QH0KR9MPBW7VK2G8F` · exchange · `dialogue`

`tech_internet` · `dating-profile-cliches/fake_ad` → `tech_internet` · `ai-chatbot-life-advice/confession`

**Antes**

> **en_h1** Dating pictures weak? Come down to Cliché Rentals.  
> **en_h2** Options.  
> **en_h1** Fish. Gym mirror. Dude on a mountain looking away.  
> **en_h2** Mountain.  
> **en_h1** We drop a rock in your driveway and you stare at your own garage.  
> **en_h2** «Partner in crime.»  
> **en_h1** Premium. Nice lady in a striped shirt, holding a sack with a dollar sign.  
> **en_h2** Matched.  
> **en_h1** With who, nephew?  
> **en_h2** Her.  
> **en_h1** Oh, nah. She billing you by the hour.  
> **en_h2** Best date yet.  

**Después**

> **en_h1** Confession. I asked the A.I. should I text my ex.  
> **en_h2** Said no.  
> **en_h1** Gave me a recipe.  
> **en_h2** For what.  
> **en_h1** Lemon chicken. Serves two.  
> **en_h2** Hint.  
> **en_h1** So I cooked it and texted her.  
> **en_h2** Came.  
> **en_h1** Ate. Had a lovely time. Left at nine.  
> **en_h2** Then.  
> **en_h1** Asked the A.I. what that meant.  
> **en_h2** Dessert recipe.  

#### `seg_01M8YW1MFTGRR0FSN21HXMN7FY` · skit · `dialogue`

`tech_internet` · `dating-profile-cliches/mock_news` → `tech_internet` · `youre-on-mute/roast`

**Antes**

> **en_h3** Tonight, the fish from four thousand dating photos has finally spoken.  
> **en_h2** Same fish?  
> **en_h3** One carp. Every man in the county has held him.  
> **en_h2** Statement.  
> **en_h3** He's exhausted, and sick of being the most interesting thing in the picture.  
> **en_h2** Next move.  
> **en_h3** He's made his own profile. Looking for a partner in crime.  
> **en_h2** Photo.  
> **en_h3** [pause] Him, holding a man.  

**Después**

> **en_h3** Our Houston man thought he was on mute on the Monday call.  
> **en_h2** Allegedly.  
> **en_h3** He rang a woman. With the camera on his ceiling.  
> **en_h2** Private.  
> **en_h3** «Baby, say it again.» Thirty-two colleagues said nothing.  
> **en_h2** Respectful.  
> **en_h3** HR unmuted just to ask him to stop.  
> **en_h2** Lies.  
> **en_h3** Your manager put a hand up. The emoji one.  
> **en_h2** Question.  
> **en_h3** She wanted to know who Baby is, because it's her wife.  

#### `seg_01M8YWPPE3R58GY6YWSST9FQR2` · riff · `bit`

`booth_banter` · `dating-profile-for-cohost/roast` → `adult_life` · `confession-secret-storage-unit/roast`

**Antes**

> **en_h3** I've been asked to write our West Coast man's dating bio, honestly. «Enjoys long walks to the sofa. Will describe a barbecue for forty minutes. Seeking someone who hasn't heard it.» He read it, went very quiet, and added a photo. Not of himself. Just the grill. Annoyingly, it's the best picture he's got.

**Después**

> **en_h3** I've found our West Coast man's secret storage unit, honestly. He told everyone it was old studio gear. I opened it. One velvet round bed, a mirror, a mini fridge and a framed photo of himself, signed, to himself. He says it's for reflection. [pause] There's a guest book. Every single entry's in his handwriting, and every one says he was fantastic.

### `voice-note-monologue` (5)

#### `seg_01M8Y9JBY90J1SNGS0E0XNVPYA` · exchange · `dialogue`

`booth_banter` · `voice-note-length/ranking` → `adult_life` · `bedroom-smart-watch/ranking`

**Antes**

> **en_h1** I done ranked the booth group chat. Number three, Houston. Thumbs up.  
> **en_h3** He thumbs-upped the news that we were locked out.  
> **en_h1** Number two, me. Four minutes, with a intro.  
> **en_h3** With a beat under it.  
> **en_h1** And number one is you, 'cause you send voice notes so quiet they need subtitles.  
> **en_h3** I'm on the bus. People can hear.  
> **en_h1** Not no more. I played the last one at the barbershop, all the way up. Whole shop leaning in.  
> **en_h3** [whispers] Which one was that?  
> **en_h1** The one about the new bass player's arms.  
> **en_h3** [pause] Burn the barbershop.  

**Después**

> **en_h1** Smartwatch interruptions, ranked. Third, «time to stand.»  
> **en_h3** Bit presumptuous.  
> **en_h1** Second, «your heart rate's high, are you working out?»  
> **en_h3** Flattering, actually.  
> **en_h1** Number one, closing your fitness ring right in the middle. Confetti on the wrist.  
> **en_h3** Did you finish?  
> **en_h1** Closed the whole ring.  
> **en_h3** Why were you wearing it?  
> **en_h1** So it counts. Shared it to my workout group.  
> **en_h3** [sighs] I'm in your workout group. [pause] I gave it kudos.  

#### `seg_01M8YAYCXPCQA2JRH31X05VQQ1` · skit · `dialogue`

`tech_internet` · `seven-minute-voice-notes/ranking` → `tech_internet` · `gps-recalculating/roast`

**Antes**

> **en_h1** Nephew. You get my voice note?  
> **en_h2** Seven minutes. Hired somebody.  
> **en_h1** To do what?  
> **en_h2** Historian.  
> **en_h1** For one little message?  
> **en_h2** Minute two. The sandwich period.  
> **en_h1** I was setting the scene.  
> **en_h2** Minute four. Long silence.  
> **en_h1** I was chewing.  
> **en_h2** He called it sacred.  
> **en_h1** So did the man find my point?  
> **en_h2** Still digging. Found a second sandwich underneath.  

**Después**

> **en_h1** Your GPS lady done stopped being polite with you.  
> **en_h2** She recalculates.  
> **en_h1** She sighs. I heard it. «Recalculating,» like a tired ex.  
> **en_h2** Missed one exit.  
> **en_h1** Eleven. You ended up at your old girl's job.  
> **en_h2** Scenic.  
> **en_h1** Then the box asked, «Are you doing this on purpose?»  
> **en_h2** New voice pack.  
> **en_h1** Whose voice?  
> **en_h2** Hers. Half off.  

#### `seg_01M8YBXVA3YRS1J8CG62V3ECKC` · skit · `dialogue`

`booth_banter` · `voice-note-length/call_in` → `adult_life` · `high-at-self-checkout/mock_news`

**Antes**

> **en_h2** Line one. Still talking.  
> **en_h1** Who is it?  
> **en_h2** Don't know. Minute nine.  
> **en_h1** Tell him we gotta get to the point.  
> **en_h2** He said "anyway."  
> **en_h1** Uh oh. "Anyway" is a whole new chapter.  
> **en_h2** Got a cousin now.  
> **en_h1** Hang up, nephew.  
> **en_h2** Can't. Fridge just opened.  
> **en_h1** Whose fridge?  
> **en_h2** Not his.  
> **en_h1** [pause] Turn him all the way up.  

**Después**

> **en_h2** Late news. Stoned man at self-checkout. Weighing one banana.  
> **en_h1** Honest citizen.  
> **en_h2** Machine asks is it organic.  
> **en_h1** Uh oh.  
> **en_h2** He asks the banana.  
> **en_h1** Banana got a right to privacy.  
> **en_h2** Silence. He takes it personal.  
> **en_h1** What the attendant do?  
> **en_h2** Comes over. Age check.  
> **en_h1** On a banana?  
> **en_h2** Pressed approve. Banana's twenty-one.  

#### `seg_01M8YW5GR010E6BKP6GP3NH1PE` · skit · `bit`

`tech_internet` · `seven-minute-voice-notes/hot_take` → `tech_internet` · `liked-an-old-photo/hot_take`

**Antes**

> **en_h1** Voice note beats text. Text ain't got no weather. In my note you get the kettle, a dog, a ice cream truck and me forgetting why I called. That's cinema, cuz. Text just say «k». If you gon' send «k», I need to hear it, and I need it to take seven minutes.

**Después**

> **en_h1** Hot take. Liking a twenty fifteen picture at two a.m. is the most honest thing a man can do. Flirting got rules. This got no rules. It say, I went all the way down, I seen the side part, and I'm still here. Tried it on a lady Friday. She liked one of mine back. Twenty oh nine. [pause] Cornrows and a visor, cuz. She said wear that Saturday.

#### `seg_01M8ZC8VPPT62XFETFZ9M53E6W` · exchange · `dialogue`

`booth_banter` · `voice-note-length/mock_news` → `adult_life` · `pub-lock-in-group-chat/hot_take`

**Antes**

> **en_h1** Breaking from the booth group chat. A voice note done been heard all the way to the end.  
> **en_h3** Impossible. Whose?  
> **en_h1** Mine. Four minutes. Ain't nobody ever made it past the kettle.  
> **en_h3** We've tracked down the listener, who was stuck in a lift at the time.  
> **en_h1** Witness say by minute three he started caring where I parked.  
> **en_h3** He had follow-up questions.  
> **en_h1** Sent 'em right back. Nine minutes.  
> **en_h3** And have you listened to it?  
> **en_h1** Girl, who got that kinda time? Thumbs up.  

**Después**

> **en_h1** Hot take. If you locked in a pub after closing, you ain't lying about going home. You just early for tomorrow.  
> **en_h3** Try that on my mum.  
> **en_h1** What she say?  
> **en_h3** She said, «Turn round.» She was at the next table.  
> **en_h1** Your mama at the lock-in?  
> **en_h3** On the landlord's lap.  
> **en_h1** Uh oh. So who snitched on who?  
> **en_h3** Neither. We've a pact.  
> **en_h1** Terms?  
> **en_h3** She never saw me, and I've got to call him Daddy Keith by Christmas.  

### `ex-texts` (4)

#### `seg_01M8X3XD0HGY92NBW2T3EYZ43K` · riff · `bit`

`everyday` · `ex-texts-hey/confession` → `adult_life` · `condoms-in-the-corner-shop/confession`

**Antes**

> **en_h3** My ex texted «hey» at two in the morning, a year to the day. I didn't reply. I'm very strong. I did draft a few, in a spreadsheet, with tabs for casual, breezy and devastating, all colour-coded. Took till sunrise. [pause] Then he wrote, «Sorry, that was meant for the gas people.» So I've sent him tab three.

**Después**

> **en_h3** Popped to the corner shop for condoms, and on the till is the neighbour whose parcels I sign for. So I bought bread. Milk. A birthday card. Twenty quid of camouflage. He scans the box, looks up and goes, «Big night?» I said they're for balloon animals. His whole face lit up. [pause] He teaches balloon animals. Thursdays. I've now got to attend, and he wants me to bring my own.

#### `seg_01M8YV8W98K3G8G7YJ2666HM28` · riff · `bit`

`everyday` · `ex-texts-hey/nostalgia` → `adult_life` · `dating-app-pause-breakup/confession`

**Antes**

> **en_h2** Oh-seven. Flip phone. Ex texts «hey». Replying took work. H. Two presses. E. Two. Y. Three. Seven whole presses. Got to five. Thought about it. Really thought. Closed the phone. Snap. Went outside. Now it's one tap. We lost something.

**Después**

> **en_h2** Paused my app. Got exclusive. App keeps emailing. «Happy anniversary of joining.» Cake emoji. She saw it. I said that's the gym. Gym don't send cake. So I deleted the account. App sent a goodbye. «We'll miss you, and so will the three people who liked you tonight.» [pause] Three. Tonight. I'm paused. I ain't dead.

#### `seg_01M8YWTX1WFCW04MHET2SRZMNJ` · exchange · `dialogue`

`everyday` · `ex-texts-hey/ranking` → `adult_life` · `confession-fake-alarm/ranking`

**Antes**

> **en_h3** Ranking ways to answer a «hey» from an ex. Third, «who's this», when you've still got the photo.  
> **en_h1** Cold. Second.  
> **en_h3** A thumbs up, so he has to think about it for a week.  
> **en_h1** Oh, nah, that's evil. What's number one?  
> **en_h3** Add him to a group chat with all his other exes and leave.  
> **en_h1** Girl.  
> **en_h3** One of them's organised a brunch.  
> **en_h1** He invited?  
> **en_h3** He's paying.  

**Después**

> **en_h3** Fake emergencies for escaping a date, ranked. Third, «my flat's flooding».  
> **en_h1** He gon' offer a mop.  
> **en_h3** Second, «my nan's locked out». Men love a nan.  
> **en_h1** What's number one, girl?  
> **en_h3** «The clinic rang.» Nobody's ever asked a follow-up.  
> **en_h1** Oh, that's cold. That's a man doing math all night.  
> **en_h3** I used it Tuesday. He went completely white and started scrolling his calendar.  
> **en_h1** And you got away.  
> **en_h3** [pause] Then he said, «Which clinic? Because I've had a call too.» We shared a cab.  

#### `seg_01M8WYZV10NVD10EET8WBRH82T` · fake_ad · `bit`

`everyday` · `ex-texts-hey/would_you_rather` → `adult_life` · `chargeback-for-bottle-service/hot_take`

**Antes**

> **en_h1** It's two in the morning. Your ex just texted «hey». You got two choices. Answer it yourself and ruin your whole week. Or let Hey Blocker handle it. Hey Blocker replies «new phone, who dis» and blocks the number. Side effects may include peace of mind and missing some drama you were low-key looking forward to. Hey Blocker. Let it ride.

**Después**

> **en_h1** Hot take, cuz. A man should be able to dispute bottle service on grounds he was handsome at the time. That wasn't me spending. That was lighting. I explained it to the bank lady. She asked to see the lighting. [pause] We back at the club now, she got the second bottle on her card, and she asking me for the fraud number.

### `long-drop` (4)

#### `seg_01M8X3MMW9A5NSEB4V47V7BN2W` · exchange · `dialogue`

`music_talk` · `waiting-for-the-drop/ranking` → `music_talk` · `festival-survival/hot_take`

**Antes**

> **en_h3** Ranking people who jump before the drop. Third, the early hop.  
> **en_h2** Two. The fake-out guy.  
> **en_h3** Jumps, pretends he was stretching, then does it again.  
> **en_h1** So who's number one? Gotta be somebody tragic.  
> **en_h3** You. You jumped at the first little snare, got tired, and had a sit-down for the actual drop.  
> **en_h1** I was ahead of schedule, cuz.  
> **en_h2** Snored on the beat.  

**Después**

> **en_h3** Hot take. At a festival, the friend who loses the group is having the best weekend.  
> **en_h1** Oh, nah. That friend is crying behind a porta potty.  
> **en_h2** Or married.  
> **en_h3** Last summer I lost you two for nine hours.  
> **en_h1** Where'd you end up, cuz?  
> **en_h3** In a tent with some Dutch physiotherapists. Got a massage and some opinions.  
> **en_h2** Just a massage?  
> **en_h3** And Joost. And Joost's mate. And a very supportive inflatable flamingo.  

#### `seg_01M8Y9RVWN969DNDT73Z6GY5ZS` · exchange · `dialogue`

`music_talk` · `waiting-for-the-drop/mock_news` → `music_talk` · `vinyl-no-record-player/confession`

**Antes**

> **en_h3** We interrupt this record. A build-up in a Sacramento club has entered its second week.  
> **en_h1** Folks holding up?  
> **en_h3** A man who raised both arms on Monday is being spoon-fed by volunteers.  
> **en_h1** That's loyalty. What the DJ say?  
> **en_h3** He says it's coming, and he's added another snare roll.  
> **en_h1** Uh oh. Anybody gone home?  
> **en_h3** One woman. The drop landed as she shut the taxi door.  
> **en_h1** Drop always know when you leaving.  
> **en_h3** She's back in the queue, and he's started building again.  

**Después**

> **en_h3** Confession. I own forty records and nothing to play them on.  
> **en_h1** So that's furniture.  
> **en_h3** It's for men.  
> **en_h1** Explain yourself.  
> **en_h3** He comes over, I'm knelt by the crate going, «Oh, this pressing's a bit rare.»  
> **en_h1** Then?  
> **en_h3** He says put it on.  
> **en_h1** Uh oh.  
> **en_h3** So I take my top off instead.  
> **en_h1** Every time?  
> **en_h3** Except Thursdays. Thursdays is the one man in North London with a turntable.  

#### `seg_01M8YWPPD5BRHK9HZXNP3A9WKC` · exchange · `dialogue`

`music_talk` · `waiting-for-the-drop/confession` → `music_talk` · `tour-rider-demands/call_in`

**Antes**

> **en_h3** Confession. I do my chores during build-ups.  
> **en_h2** Which.  
> **en_h3** All the washing up, between the snare roll and the drop.  
> **en_h1** Girl, how long are these builds?  
> **en_h3** There's a track on my phone that gives me eleven minutes.  
> **en_h2** Respect.  
> **en_h3** Only I got ambitious. Started changing a lightbulb.  
> **en_h1** Uh oh. Where was you when it hit?  
> **en_h3** Top of the stepladder, bulb in hand.  
> **en_h2** Jumped.  
> **en_h3** [sighs] Obviously. It's the drop. I'm not an animal.  

**Después**

> **en_h3** Caller. Her new boyfriend's sent her a tour rider. For sleeping over.  
> **en_h2** Read it.  
> **en_h3** Blackout curtains. Two pillows, cold side. No questions before coffee.  
> **en_h1** That's reasonable, girl.  
> **en_h3** Page two. A foot rub, minimum eight minutes.  
> **en_h2** Signed it?  
> **en_h3** With amendments. Hers goes on for six pages.  
> **en_h1** What's the headline item?  
> **en_h3** He goes first. Her go. Nobody sleeps till she's had the encore.  
> **en_h2** Encore.  
> **en_h1** Man got it in him?  
> **en_h3** She's just texted. He's brought in a lawyer. And a banana.  

#### `seg_01M8ZC8VVWRVEV2NKQ5F72NNK8` · fake_ad · `bit`

`music_talk` · `waiting-for-the-drop/fake_ad` → `music_talk` · `skipping-album-skits/fake_ad`

**Antes**

> **en_h1** Drops take forever 'cause the DJ lost it. So we trained Bass Hound, a lil' dog who sniff that drop out. Turn him loose on the snare roll, he find it in three seconds. Fine print, cuz. He like to bury it out back. Right now it's a whole club in the yard with shovels.

**Después**

> **en_h1** Tired of album skits killing the mood? Try Skit Skip, a lil' dude who live in your headphones and cut off anybody leaving a voicemail. Premium, he skip your ex mid sentence in real life too. Deluxe, he skip your whole hangover. Fine print, cuz. He got confused last night and skipped from the first kiss straight to the part where she was putting her shoes on.

### `phone-battery` (4)

#### `seg_01M8X341055JASMCNNKP3WF8RG` · riff · `bit`

`music_talk` · `festival-survival/call_in` → `music_talk` · `auto-tune-debate/mock_news`

**Antes**

> **en_h1** Kim just got through from the desert. Lost her whole crew at the festival. Phone on two percent. Say she found a dude with a inflatable flamingo on a stick, and she been following that flamingo since Friday. Update just came in. [pause] Flamingo man don't know where he going either. He following a bigger flamingo.

**Después**

> **en_h1** Hold up, news from my own bathroom. A West Coast man hung a little Auto-Tune box off the soap dish. Water goes off, the box stays on. He answers the door in his towel singing «Who is iiit», perfect C. It's the water company. Dude pulls the bill and sings it right back. Eight bars about the balance. [pause] No box. That man just got range, and now I owe him two hundred dollars.

#### `seg_01M8YA376XC5ASJQW0CHGSXA17` · fake_ad · `dialogue`

`everyday` · `phone-at-two-percent/ranking` → `adult_life` · `pre-workout-bathroom-queue/fake_ad`

**Antes**

> **en_h2** Two percent. Rank the heroes.  
> **en_h3** Third, a mate with entirely the wrong cable. Second, a socket behind a bin.  
> **en_h2** One.  
> **en_h3** Our new service. Hedge Lady. She leaps out holding exactly your charger.  
> **en_h2** Android.  
> **en_h3** Got it.  
> **en_h2** Old iPod.  
> **en_h3** Blimey, she's got that too.  
> **en_h2** Nokia.  
> **en_h3** She says leave it. It's still on forty percent from two thousand four.  

**Después**

> **en_h2** Pre-workout hitting. Bathroom's locked. Meet the Squat Pass.  
> **en_h3** Which is what?  
> **en_h2** Laminated key. Trainer can't say no.  
> **en_h3** And when he says finish the set?  
> **en_h2** Premium. Squat Pass finishes it. Man in a headband. Grunting.  
> **en_h3** Where do I go?  
> **en_h2** Run.  
> **en_h3** Any small print?  
> **en_h2** Whatever happens in there counts as reps.  
> **en_h3** [sighs] Then I've just done a personal best. [pause] I'd like it logged privately.  

#### `seg_01M8YV8W5VKT7CDZ142SQT41RM` · exchange · `dialogue`

`everyday` · `power-goes-out/call_in` → `adult_life` · `new-york-broker-fee-date/confession`

**Antes**

> **en_h1** Shh, we got a whisperer. Marcus in Tempe, power's out, phone on two percent, and he used it on us.  
> **en_h2** Why us.  
> **en_h1** Say it's too quiet. He need a beat.  
> **en_h2** Boom. Boom-tss.  
> **en_h1** Aw, he loving it. Say he dancing in the pitch black in nothing but his socks.  
> **en_h2** Hi-hat.  
> **en_h1** Marcus? What's that cheering?  
> **en_h2** Power's back.  
> **en_h1** [pause] And them blinds wide open.  

**Después**

> **en_h1** Confession. I went on a second date for the apartment.  
> **en_h2** What apartment.  
> **en_h1** New York. Affordable. Window and everything.  
> **en_h2** Wow.  
> **en_h1** Halfway through dinner she slides me an invoice.  
> **en_h2** For.  
> **en_h1** Broker fee. Fifteen percent of a year.  
> **en_h2** For the introduction.  
> **en_h1** To herself.  
> **en_h2** You pay it?  
> **en_h1** Paid a deposit on her.  
> **en_h2** Lease?  
> **en_h1** [pause] Twelve months. I can't dump her till August.  

#### `seg_01M8YW98F1KKZEZZZDJNG22D2R` · exchange · `dialogue`

`everyday` · `phone-at-two-percent/hot_take` → `adult_life` · `drunk-tab-mystery/confession`

**Antes**

> **en_h1** Dude with your exact charger is the most powerful man on earth.  
> **en_h2** Say more.  
> **en_h1** He can ask for anything. My seat, my fries, a opinion on his demo.  
> **en_h2** You listen?  
> **en_h1** Twice. On two percent.  
> **en_h2** Verdict.  
> **en_h1** Phone died at the hook. Best thing that coulda happened.  
> **en_h2** He offered the cable.  
> **en_h1** [pause] Nephew, I told him I'm good.  

**Después**

> **en_h1** Confession. Woke up with a three hundred dollar tab and no story.  
> **en_h2** Receipt.  
> **en_h1** Fourteen mozzarella sticks and one «emotional support round».  
> **en_h2** For who.  
> **en_h1** A man in the bathroom whose girl just left.  
> **en_h2** Kind.  
> **en_h1** Round two says «for the girl».  
> **en_h2** ...  
> **en_h1** Round three, «for the new man». Nephew, I bankrolled the whole breakup.  
> **en_h2** Round four.  
> **en_h1** [pause] Engagement champagne. They got back together on my card. I'm the best man.  

### `bail-when-shows` (3)

#### `seg_01M8X2W83DHN0B679QGTVSFK46` · riff · `bit`

`music_talk` · `too-fast-to-dance/nostalgia` → `music_talk` · `crying-in-the-car/confession`

**Antes**

> **en_h3** At every family do, someone puts on a song at about a hundred and seventy beats a minute, and my cousin Josh decides this is his moment. He's done it for nineteen years. He doesn't dance to the beat. He dances to all of them. Mum finally filmed him and played it back in slow motion to find out what it was. [pause] The Hokey Cokey. Absolutely flawless.

**Después**

> **en_h3** Confession. I cry in cars, and not tastefully. Last week it was a slow song on a petrol forecourt, mascara down to my chin. A man tapped on the window to ask if I was all right. I said it's allergies. He said, «To what?» I said, «Craig.» He went very quiet and said, «Which Craig?» [pause] Turns out we've both had him. We're getting lunch.

#### `seg_01M8X41P9GKW724G91PVVB56GV` · skit · `dialogue`

`music_talk` · `too-fast-to-dance/call_in` → `music_talk` · `sample-surprise/confession`

**Antes**

> **en_h3** Kelsey rang about her cousin, who insists on dancing to drum and bass.  
> **en_h2** One seventy.  
> **en_h3** He tries to hit every single beat, with every single limb.  
> **en_h2** Cardio.  
> **en_h3** At her nan's retirement lunch.  
> **en_h2** Respect.  
> **en_h3** Kelsey would like some advice.  
> **en_h2** Half time.  
> **en_h3** She says he tried that, and now he's doing it all in slow motion, still sweating.  
> **en_h2** Quarter time.  
> **en_h3** Oh, lovely. He's just standing there now.  
> **en_h2** Nailed it.  

**Después**

> **en_h3** Is that a sample on your new one?  
> **en_h2** Confession. It's old.  
> **en_h3** Lovely.  
> **en_h2** Played it for my dad.  
> **en_h3** And?  
> **en_h2** He closed the curtains.  
> **en_h3** Oh, no.  
> **en_h2** Said that's the bedroom song. Since before me.  
> **en_h3** Is that why the whole loop smells of candles?  
> **en_h2** He wants royalties.  
> **en_h3** [pause] Pay him. Listening to that bassline, he did most of the work.  

#### `seg_01M8YASGHKA32GVD93N1TWDEVD` · riff · `bit`

`music_talk` · `too-fast-to-dance/ranking` → `music_talk` · `filming-the-whole-concert/confession`

**Antes**

> **en_h1** New numbers on songs too fast to dance to. Thirty percent of folks try every beat. Forty percent do just the shoulders. Twenty-nine percent suddenly gotta go check on the food. [pause] And one percent is my cousin, who been airborne since a wedding in June. The weather people got him on radar.

**Después**

> **en_h1** Confession. I filmed a whole concert, two hours, never looked up. Got home, hit play. Camera was flipped. Two hours of my own face, lit up, high, crying at the ballad, eating a stranger's pretzel. And a couple behind me going at it in frame all night. [pause] I sent 'em the tape. They paid for it. Now they want me at the anniversary.

### `birthday-restaurant` (3)

#### `seg_01M8X4CHWK6VEGSP576159V4MV` · skit · `dialogue`

`everyday` · `restaurant-birthday-song/roast` → `adult_life` · `two-first-dates-one-venue/mock_news`

**Antes**

> **en_h1** Seven waiters came out clapping, and this man joined in. On the one and the three.  
> **en_h2** Seemed fun.  
> **en_h1** It was your birthday, nephew.  
> **en_h2** Forgot.  
> **en_h1** You looked around the restaurant to see who the lucky dude was.  
> **en_h2** Shouted him out.  
> **en_h1** Waiter had to point at you. Twice.  
> **en_h2** You sang at yours.  
> **en_h1** Somebody had to add them harmonies.  
> **en_h2** Solo. Four minutes. Waiters sat down and ordered.  

**Después**

> **en_h1** Breaking from a taco spot. One man, two first dates, same night.  
> **en_h2** Same hour?  
> **en_h1** Both reminders went off at six. Dimitri's got table four and table eleven.  
> **en_h2** Ambitious.  
> **en_h1** He been running to the restroom between 'em for an hour.  
> **en_h2** Stomach story.  
> **en_h1** Both ladies think he got a condition.  
> **en_h2** Update. They met in the restroom line.  
> **en_h1** Uh oh.  
> **en_h2** They left together. He got both checks and the condition.  

#### `seg_01M8YAYD3JDWD5XKJXWH092RKR` · fake_ad · `bit`

`everyday` · `restaurant-birthday-song/nostalgia` → `adult_life` · `bouncer-recognizes-work-badge/fake_ad`

**Antes**

> **en_h1** Remember when waiters sang birthdays like they meant it? We bringing it back. Rent-A-Crooner. Retired wedding singer, whole restaurant, key change for every year you been alive. If your family clap off beat, he start over. I booked him for my homeboy turning fifty. We on year thirty-one. Kitchen closed. Then it hit midnight, he turned fifty-one, and the man added a verse.

**Después**

> **en_h1** Bouncer won't let your office loafers in? Try Night Soles. They snap right over. Pre-sticky from a real club floor. Premium comes with a bouncer who remembers approving your expense report and gets real nervous. Deluxe, you approve his. [pause] Fine print. That man expensed three bottles and a fog machine, and now your signature's on all of it.

#### `seg_01M8YVG08ZV9MXH4XH3C4J0RMG` · skit · `bit`

`everyday` · `restaurant-birthday-song/ranking` → `adult_life` · `finish-line-cramp/mock_news`

**Antes**

> **en_h3** My ways of surviving a restaurant birthday song, ranked. Third, under the table. Second, the loo. And first, join the waiters. I borrowed an apron, clapped louder than anyone at my own birthday, and nobody had a clue. Flawless. Only the manager's put me on the rota, and I've now sung to nine strangers and been shouted at about table four.

**Después**

> **en_h3** Breaking, from my own bedroom. Mid shag, one calf seizes. Woman lands on the carpet making noises her partner takes as a compliment. She yells «Drawer!» He opens the wrong drawer. The drawer. Out comes the entire collection, including a charger shaped like a swan. He sits there asking how much things were. [pause] The calf's still locked, and he's got the swan on.

### `cheat-day-never-ends` (3)

#### `seg_01M8YVG043TV2JBJ8J8CVNHKER` · exchange · `dialogue`

`food_travel` · `cheat-day-to-cheat-week/call_in` → `adult_life` · `walk-of-shame-dog-disguise/ranking`

**Antes**

> **en_h3** We're on day two hundred of Sunil's cheat day, live from Leeds.  
> **en_h1** That ain't a day. That's a lease.  
> **en_h3** Last night he felt guilty and went looking for his diet plan.  
> **en_h1** He find it?  
> **en_h3** On the fridge, under a takeaway menu.  
> **en_h1** Is it mad?  
> **en_h3** He says it's gone a bit yellow and won't look at him.  
> **en_h1** Tell him get it some flowers.  
> **en_h3** He did. Cauliflower. It's a start.  

**Después**

> **en_h3** Walk of shame disguises, ranked. Third, a takeaway coffee, so it looks like you popped out.  
> **en_h1** In stilettos.  
> **en_h3** Second, running kit out of his drawer.  
> **en_h1** That man don't run.  
> **en_h3** Tags still on. First, a hi vis vest and a clipboard.  
> **en_h1** Nobody questions a clipboard.  
> **en_h3** Three neighbours stopped me to sign.  
> **en_h1** Sign what?  
> **en_h3** No idea. I've got forty-two signatures and one monthly direct debit.  

#### `seg_01M8YBXVB8NR6AC0W68YKARHW0` · exchange · `dialogue`

`food_travel` · `cheat-day-to-cheat-week/ranking` → `adult_life` · `pre-workout-bathroom-queue/roast`

**Antes**

> **en_h2** Cheat days. Ranked.  
> **en_h1** Uh oh. This week had seven.  
> **en_h2** Sunday. Cake.  
> **en_h1** That's legal.  
> **en_h2** Monday. Leftover cake.  
> **en_h1** Allowed under cookout law.  
> **en_h2** Wednesday. Lettuce.  
> **en_h1** That ain't cheating.  
> **en_h2** Dipped in cake.  
> **en_h1** Now we getting somewhere. What's number one?  
> **en_h2** Friday. Had a salad.  
> **en_h1** Man, you cheated on the cheat day? Do the cake know?  
> **en_h2** [pause] She saw.  

**Después**

> **en_h2** You did two scoops of pre-workout.  
> **en_h1** Gotta show up for leg day.  
> **en_h2** Then it showed up.  
> **en_h1** Nature called collect.  
> **en_h2** Trainer got the only key.  
> **en_h1** Said finish the set first.  
> **en_h2** You finished.  
> **en_h1** Fastest ten reps of my life.  
> **en_h2** Then you penguin walked to the door.  
> **en_h1** That was a technique.  
> **en_h2** [pause] Trainer filmed it. He sells it as a Monday class now.  

#### `seg_01M8ZC8VVPJ1QAP7V66B3107J3` · exchange · `dialogue`

`food_travel` · `cheat-day-to-cheat-week/fake_ad` → `adult_life` · `pre-workout-bathroom-queue/hot_take`

**Antes**

> **en_h1** «Day nine. The cheat day done took the whole calendar.» Call Diet Bail Bonds.  
> **en_h2** Bail.  
> **en_h1** We get your Monday back for a small fee and one salad as collateral.  
> **en_h2** Skip town.  
> **en_h1** Then we send the bounty hunter.  
> **en_h2** Who.  
> **en_h1** Big dude with a whistle and a treadmill in the truck.  
> **en_h2** Seen him.  
> **en_h1** Where at?  
> **en_h2** Drive-through. Ahead of me.  

**Después**

> **en_h1** Hot take. Pre-workout is just a laxative with a skull on the tub.  
> **en_h2** Energy.  
> **en_h1** Energy to get where, nephew?  
> **en_h2** Stall.  
> **en_h1** Dude was squatting two plates, then he was sprinting.  
> **en_h2** Cardio.  
> **en_h1** Through the hot yoga class. Whole room in downward dog.  
> **en_h2** Respectful.  
> **en_h1** Stall locked. He started praising the lady inside to hurry her up.  
> **en_h2** Did it work.  
> **en_h1** She stayed in there to hear more.  
> **en_h2** [pause] He ran out of nice things. Used the mop bucket. She still clapped.  

### `disappearing-socks` (3)

#### `seg_01M8X41PA7R96Z2VP5E4NXW5H7` · exchange · `dialogue`

`everyday` · `washing-machine-socks/confession` → `adult_life` · `washed-hand-stamp/mock_news`

**Antes**

> **en_h2** Confession. Never lost a sock.  
> **en_h3** Everybody's lost a sock.  
> **en_h2** Wear any two.  
> **en_h3** That's not a confession, that's giving up.  
> **en_h2** Yours.  
> **en_h3** Fine. I keep every widow in a drawer until the other one comes home.  
> **en_h2** How many.  
> **en_h3** Ninety-one. Some of them have names.  
> **en_h2** Whoa.  
> **en_h3** Lesley's been waiting since sixth form.  
> **en_h2** Wearing Lesley.  
> **en_h3** [whispers] Take her off. Now.  

**Después**

> **en_h2** News. Man leaves club. Naps on his own hand. Wakes with the stamp on his forehead.  
> **en_h3** Backwards.  
> **en_h2** Bouncer asks for the original.  
> **en_h3** He shows his hand. Totally blank.  
> **en_h2** Forehead it is.  
> **en_h3** Bouncer holds up a little mirror, reads it, and says, «That's not ours.»  
> **en_h2** Whose?  
> **en_h3** A strip club's. Tuesday lunchtime. He told his girlfriend he was at the dentist.  

#### `seg_01M8YASGGJYZJGBMYGW7PJ99XY` · call_in · `dialogue`

`everyday` · `washing-machine-socks/roast` → `adult_life` · `las-vegas-resort-fee-morning/call_in`

**Antes**

> **en_h3** Look at his feet. One red sock, one grey, and one's definitely a tea cosy.  
> **en_h1** Washer been eating good.  
> **en_h2** Feeding it.  
> **en_h3** Hang on. You're feeding the washing machine?  
> **en_h1** A man gotta keep his appliances happy.  
> **en_h2** Named it.  
> **en_h3** Dare I ask?  
> **en_h1** Mister Spin. He turning twelve Sunday. I'm throwing him a little something argyle.  
> **en_h2** Which argyle.  
> **en_h1** Don't start.  
> **en_h3** [whispers] I've been looking for my argyle since Monday.  
> **en_h1** He say it was delicious.  

**Después**

> **en_h3** Caller. Marcus, in Vegas, woke up about an hour ago.  
> **en_h1** Uh oh.  
> **en_h2** Where.  
> **en_h3** A suite. A resort fee. A club receipt. And a woman who thought the room was comped.  
> **en_h1** Why she think that?  
> **en_h2** Lobby.  
> **en_h3** Because the lobby smelled expensive.  
> **en_h1** That vanilla pump got folks making choices.  
> **en_h3** Marcus thought she was paying. She thought he was. Housekeeping thinks they're married.  
> **en_h2** Are they.  
> **en_h3** He's just found a receipt. Elvis impersonator, ninety dollars. [sighs] Check your finger, babe.  

#### `seg_01M8YX0ESNK6CSD49PFKNFCNQ7` · call_in · `dialogue`

`everyday` · `washing-machine-socks/ranking` → `adult_life` · `breakup-streaming-profiles/ranking`

**Antes**

> **en_h3** Caller's ranked every sock her washer ever ate. Third, a gym sock. No tears.  
> **en_h2** Two.  
> **en_h3** A festive one with a bell. She hears it at night.  
> **en_h2** One.  
> **en_h3** Her boyfriend's lucky sock.  
> **en_h2** He know.  
> **en_h3** He thinks she's hiding it. He's taken the machine to bits and moved into the laundrette to prove it.  
> **en_h2** Whoa.  
> **en_h3** She says it's the loveliest week she's had in years.  

**Después**

> **en_h3** Caller's ranked what her ex does on her streaming account. Third, watches ahead and rates it.  
> **en_h2** Petty.  
> **en_h3** Second, renamed her profile «Moved On».  
> **en_h2** One.  
> **en_h3** He's watching a series on how to satisfy your partner.  
> **en_h2** Late.  
> **en_h3** Eight episodes. Taking breaks. Rewinding.  
> **en_h2** For who.  
> **en_h3** That's what she can't bear. She's changed nothing, she just sits there waiting for episode nine.  
> **en_h2** Call him.  
> **en_h3** [pause] She did. Strictly to see if he's learnt anything. She'll report back after the weekend.  

### `family-chat` (3)

#### `seg_01M8X3XD21F6MD1V8W51FK05QD` · fake_ad · `bit`

`everyday` · `family-group-chat/roast` → `adult_life` · `debt-reminder-with-emoji/fake_ad`

**Antes**

> **en_h2** My man in the booth answers his family chat like an uncle. Thumbs up. Everything. Cousin had twins. One thumb. So I bought him Thumb Plus. Gives you a whole second reaction. He's thrilled. Grandma sent a new recipe. Two thumbs. Both the same. Says one's for the casserole.

**Después**

> **en_h2** Your boy owe you? Keeps hearting the request? Get Heart Tax. Every little heart, five dollars. Fire emoji, ten. «Got you Friday,» double. Premium sends a man to his crib to heart him in person. Just stands there. Smiling. Holding a sign. Fine print. Our man owes us money too. [pause] He sent a heart. Not even mad. It was a real nice heart.

#### `seg_01M8YWTX3FZ028YEHNQ7CHQYES` · exchange · `dialogue`

`everyday` · `family-group-chat/mock_news` → `adult_life` · `debt-reminder-with-emoji/hot_take`

**Antes**

> **en_h3** Breaking news from a family group chat. An uncle has sent his first full sentence.  
> **en_h1** Uh oh. After all them thumbs?  
> **en_h3** It reads, «Okay.»  
> **en_h1** That's one word, girl.  
> **en_h3** With a full stop. Experts say that's practically a speech.  
> **en_h1** How the family holding up?  
> **en_h3** Two cousins have flown home. Grandma's put the good plates out.  
> **en_h1** He gonna follow up?  
> **en_h3** He's typing. It's been since Wednesday. People are sleeping in shifts.  

**Después**

> **en_h3** Hot take. Owing your ex money counts as still dating.  
> **en_h1** Back up. That's just business.  
> **en_h3** Business doesn't text at midnight asking how you'd like it.  
> **en_h1** I pay her in installments.  
> **en_h3** Of what?  
> **en_h1** Twenty dollars. In person. Every other Friday.  
> **en_h3** And how long's the visit?  
> **en_h1** Till Sunday, nephew. Paperwork.  
> **en_h3** You owe her sixty quid. You've been paying since spring.  
> **en_h1** Interest.  
> **en_h3** You're the one adding it, you saucy old loan shark.  

#### `seg_01M8X248X7PQ31CKHPKFPGH8YJ` · riff · `bit`

`everyday` · `family-group-chat/confession` → `adult_life` · `roommate-airbnb-overlap/confession`

**Antes**

> **en_h3** My family chat sends a rose that says «good morning» every single day. I muted it two years ago. At lunch my auntie asked what I thought of Tuesday's. I said, «Stunning. Best one yet.» [pause] Tuesday wasn't a rose. Tuesday was a close-up of my uncle's toe, asking if it looked infected. Anyway. I'm on toe duty now.

**Después**

> **en_h3** Right, confession. My flatmate went to Lisbon, so I let her room to a silent meditation weekend. She came home early with a bloke and went straight at it. Eight strangers on mats next door, under vow, unable to complain. [pause] One broke at minute forty to say «surely not». Another left us a one star review, and a third's asked if there's an evening session.

### `food-fridge-thief` (3)

#### `seg_01M8Y9JC0Y9KJ4YN11XR9N182B` · skit · `dialogue`

`booth_banter` · `fridge-food-thief/mock_news` → `adult_life` · `birthday-table-deposit/mock_news`

**Antes**

> **en_h2** News. Booth fridge. Burrito missing.  
> **en_h1** Investigators looking at a new theory. The burrito left.  
> **en_h2** Walked.  
> **en_h1** It been in there since August, nephew. Plenty of time to grow legs.  
> **en_h2** Footprints.  
> **en_h1** Guacamole. Size four. Heading toward the freezer.  
> **en_h2** Found him.  
> **en_h1** He cooperating?  
> **en_h2** Got a lawyer.  
> **en_h1** Oh, nah. Who representing a burrito?  
> **en_h2** Hot Pocket.  

**Después**

> **en_h2** News. Birthday chat. Table deposit due.  
> **en_h1** How many folks suddenly can't read?  
> **en_h2** Nine.  
> **en_h1** Who's paying for three people?  
> **en_h2** Same dude. Every year.  
> **en_h1** And somebody asking about the cake fee.  
> **en_h2** Seventeen times. Says he ain't having cake.  
> **en_h1** He having cake?  
> **en_h2** Two slices.  
> **en_h1** Deposit?  
> **en_h2** He sent a picture of money.  

#### `seg_01M8YAYD0KCD5H8QR7753P5PDC` · exchange · `dialogue`

`booth_banter` · `fridge-food-thief/confession` → `adult_life` · `afterparty-host-goes-to-bed/hot_take`

**Antes**

> **en_h2** Fridge case. Confession. Me.  
> **en_h3** Which item?  
> **en_h2** Items.  
> **en_h1** My enchiladas?  
> **en_h3** My trifle?  
> **en_h2** Intern's yogurt. Label too.  
> **en_h3** You ate the label? It said «do not eat».  
> **en_h2** Ate that part first.  
> **en_h1** Man, you destroying evidence.  
> **en_h2** [pause] Needed salt.  

**Después**

> **en_h2** Hot take. Afterparty host can go to bed.  
> **en_h1** He begged us. «My crib. Unlimited vibes.»  
> **en_h3** He was asleep by half two in a silk eye mask.  
> **en_h2** Self care.  
> **en_h1** Nobody knows where the glasses at. I'm drinking gin out a vase.  
> **en_h2** Resourceful.  
> **en_h3** Someone found the airing cupboard and now there's a whole toga situation.  
> **en_h1** Who ordered forty dollars of wings on his phone?  
> **en_h2** Face ID.  
> **en_h3** With his sleeping face? You absolute menace. Get me a dozen.  

#### `seg_01M8ZC8VTTN1QYWS3H2JCVTT8K` · fake_ad · `dialogue`

`booth_banter` · `fridge-food-thief/would_you_rather` → `adult_life` · `roommate-sounds-on-record/fake_ad`

**Antes**

> **en_h3** «There was a samosa on that shelf!»  
> **en_h1** Aight, calm down. What you need is a Fridge Witness.  
> **en_h3** A what, sorry?  
> **en_h1** Lil' dude who live behind the mustard. He see everything, and for a small fee he say who.  
> **en_h3** Like a courtroom show.  
> **en_h1** Only chillier. He wear a scarf.  
> **en_h3** And what if the person he saw is you?  
> **en_h1** Then it's a slightly bigger fee, so he remember it different.  
> **en_h3** How much bigger?  
> **en_h1** I'm on a monthly plan.  

**Después**

> **en_h3** «Oh yes, oh yes, oh, is that the bins?» Sound familiar through your wall? Try Moan Cover.  
> **en_h1** How it work?  
> **en_h3** It's a speaker that plays a hoover every time your flatmate gets going.  
> **en_h1** That's a loud night.  
> **en_h3** Premium does a polite cough at the finish.  
> **en_h1** What if they thank it?  
> **en_h3** Deluxe replies. With your voice.  
> **en_h1** Hold up. Replies how?  
> **en_h3** Very supportive. «Lovely work, both.»  
> **en_h1** Side effect.  
> **en_h3** They've invited it in. It's been in there since Saturday and it won't tell me anything.  

### `gym-membership` (3)

#### `seg_01M8X3MN0AFDM7C4WXSWQGM4HV` · riff · `bit`

`booth_banter` · `gym-membership-twice/roast` → `adult_life` · `gym-spotter-misread/confession`

**Antes**

> **en_h1** My London co-host been paying a gym since January and went twice. Once to sign up, once to borrow the toilet. She call it «supporting local business». So I rang the front desk. They know her. Got her picture up on the wall. Under «Member of the Year». Most profitable woman in the building, cuz, and she never touched a thing.

**Después**

> **en_h1** I gotta confess. Dude spotting me kept yelling «Beautiful! Beautiful!» So I threw on forty more pounds. He yelling «Easy, easy!» I figured I made it look easy. Added a plate. Now I'm pinned under the bar and he's on his knees begging me to quit flirting with the weight. I said say beautiful one more time. [pause] He said it to the paramedic. She took it way better.

#### `seg_01M8YA370TFRW1N0B7GGREC9CA` · exchange · `dialogue`

`booth_banter` · `gym-membership-twice/mock_news` → `adult_life` · `locker-room-towel-mixup/would_you_rather`

**Antes**

> **en_h1** Breaking news. A gym in Houston reports a paying member been sighted on the premises.  
> **en_h2** Unconfirmed.  
> **en_h1** Staff say he walked in, looked at a dumbbell and nodded at it.  
> **en_h2** Respect.  
> **en_h1** Trainer came running with a clipboard, and the member took off.  
> **en_h2** Cardio.  
> **en_h1** Seven miles. Now the gym billing him for the run.  
> **en_h2** Canceling.  
> **en_h1** Gotta cancel in person, sir.  
> **en_h2** Lifetime member.  

**Después**

> **en_h1** Would you rather dry your face on a stranger's gym shirt, or find your towel on him?  
> **en_h2** On him where.  
> **en_h1** Everywhere.  
> **en_h2** Shirt.  
> **en_h1** Shirt's still warm. Got a whole leg day in it.  
> **en_h2** Towel.  
> **en_h1** Towel's been places your mouth's gonna be.  
> **en_h2** Shirt.  
> **en_h1** Last week you did that, then asked the man what cologne it was.  
> **en_h2** Smelled nice.  
> **en_h1** He said he don't wear none.  
> **en_h2** [pause] Then it's him. Got his number.  

#### `seg_01M8YV8W68N32549NSY0MGWHW5` · call_in · `dialogue`

`everyday` · `first-day-at-the-gym/roast` → `adult_life` · `ex-at-the-dog-park/call_in`

**Antes**

> **en_h2** Lou texted. Works the gym desk.  
> **en_h1** Uh oh.  
> **en_h2** About your first day.  
> **en_h1** I was in there putting in work.  
> **en_h2** Massage chair.  
> **en_h1** That's recovery.  
> **en_h2** Before the work?  
> **en_h1** Pre-covery. It's cutting edge.  
> **en_h2** Four hours.  
> **en_h1** I did legs.  
> **en_h2** Chair did.  
> **en_h1** [pause] And we hit a personal best on level nine.  

**Después**

> **en_h2** Line one. Jordan. Dog park.  
> **en_h1** Uh oh.  
> **en_h2** Ex walks in. New man. Matching fleeces.  
> **en_h1** Cold.  
> **en_h2** Jordan's dog sprints over. Rolls on her feet. Crying.  
> **en_h1** Dog been waiting on that appeal.  
> **en_h2** Won't come back.  
> **en_h1** New man say anything?  
> **en_h2** «Who's a good boy?»  
> **en_h1** To the dog.  
> **en_h2** To Jordan.  
> **en_h1** Oh, nah.  
> **en_h2** Jordan came when he called.  

### `house-food-order` (3)

#### `seg_01M8X4CHXEQ14BYTH7E5NQX61M` · exchange · `dialogue`

`booth_banter` · `booth-food-order-whatever/nostalgia` → `adult_life` · `coat-check-wrong-pocket/confession`

**Antes**

> **en_h2** Age seven. Told my mom «whatever» for dinner.  
> **en_h1** Uh oh. What she bring?  
> **en_h2** Liver.  
> **en_h1** Every kid learn that one time.  
> **en_h2** Twice.  
> **en_h1** Twice?  
> **en_h2** Thought she forgot.  
> **en_h1** So that's why you turn down everything now. Wings, no. Pho, no. You been shook by a organ.  
> **en_h2** Yeah.  
> **en_h1** All right, I'm calling it in. Say what you want, or I'm ordering for you.  
> **en_h2** [pause] Whatever.  
> **en_h1** Lord. The man done relapsed.  

**Después**

> **en_h2** Confession. Took the wrong coat at closing.  
> **en_h1** Give it back.  
> **en_h2** Pockets first. A vape. Two lip glosses. Receipt for one oyster.  
> **en_h1** One oyster is a decision.  
> **en_h2** Then a note. «Things to tell Marcus.»  
> **en_h1** Oh, you gotta read it.  
> **en_h2** One. The cat ain't yours. Two. Neither's the rent money.  
> **en_h1** Man, who is Marcus?  
> **en_h2** Your middle name.  
> **en_h1** [pause] Hand me that coat. Whose cat is it?  

#### `seg_01M8YVG0898C5BKEFBCNYBTWAT` · riff · `bit`

`booth_banter` · `booth-food-order-whatever/ranking` → `adult_life` · `edible-movie-plot/confession`

**Antes**

> **en_h1** I done ranked what my London co-host mean by «whatever» when we ordering. Third, anything but what you just said. Second, whatever's on your plate, in about ten minutes. And number one, noodles from one particular spot that closed in twenty nineteen. Y'all, I asked her was she sure, and she said «honestly, whatever». So I'm calling you from the sidewalk, asking the landlord could he reopen it.

**Después**

> **en_h1** I gotta own up. Two gummies, nature documentary. Meerkat's on lookout. I'm like, he knows something. Twenty minutes later whole house is in the dark staring at the front door, me, my girl, the pizza dude. We held that watch till sunrise. [pause] Pizza dude got a sunburn on one side and won't clock out. He's head lookout now.

#### `seg_01M8YBXV9PVBW2GCYD4J26S3VB` · skit · `dialogue`

`booth_banter` · `booth-food-order-whatever/hot_take` → `adult_life` · `pub-lock-in-group-chat/mock_news`

**Antes**

> **en_h3** "Whatever" is a perfectly good food order. It's an act of trust.  
> **en_h1** Then why you send the burrito back?  
> **en_h3** I trusted you to guess better.  
> **en_h1** Noodles.  
> **en_h3** Noodles are a bit Tuesday.  
> **en_h1** It is Tuesday.  
> **en_h3** Exactly. Too much.  
> **en_h1** Pizza.  
> **en_h3** Shouty.  
> **en_h1** Girl, then I just won't get nothing. I'll sit here hungry with you.  
> **en_h3** Oh, lovely. That. Hungry together. That's what I fancied.  

**Después**

> **en_h3** Breaking from a pub in Clapton. Last orders was eleven. It's four.  
> **en_h1** Doors locked?  
> **en_h3** Bolted. Landlord's in a blanket.  
> **en_h1** Anybody get photographed?  
> **en_h3** A visiting West Coast gentleman, asleep under the dartboard.  
> **en_h1** That's a serious allegation.  
> **en_h3** Posted by the man he used as his excuse.  
> **en_h1** I said I was helping Terry move.  
> **en_h3** Terry's behind the bar.  
> **en_h1** See? Terry moved.  
> **en_h3** Terry's drawn a bullseye on your forehead and taken bets.  

### `kitchen-tub-surprise` (3)

#### `seg_01M8Y9JBZ18555K3KMD9SPE78P` · call_in · `dialogue`

`everyday` · `ice-cream-tub-surprise/fake_ad` → `adult_life` · `roommate-airbnb-overlap/call_in`

**Antes**

> **en_h3** Tonya from Fresno's rung. She opened the butter tub for her toast and it was last Tuesday's green beans.  
> **en_h2** Classic.  
> **en_h3** She needs Lid Peek. A tiny man who lives in the freezer and tells you what's in each tub before you look.  
> **en_h2** Got one.  
> **en_h3** Lovely. Is he accurate?  
> **en_h2** Peas. Gravy. Soup. Perfect.  
> **en_h3** So what's she ringing about?  
> **en_h2** The ice cream.  
> **en_h3** Don't tell me it's fish.  
> **en_h2** Empty. Him. Spoon.  

**Después**

> **en_h3** Text from Mo in Leyton. Came home to a family of five eating crisps on her sofa.  
> **en_h2** Whose family.  
> **en_h3** Her flatmate let the spare room for the weekend.  
> **en_h2** Family got a room.  
> **en_h3** No. The room went to a stag do. Family's on the sofa.  
> **en_h2** Where's Mo sleep.  
> **en_h3** In her bed.  
> **en_h2** Good.  
> **en_h3** With the groom's inflatable mate.  
> **en_h2** Flatmate say anything?  
> **en_h3** [pause] Asked Mo for the cleaning fee. Technically she's a guest now.  

#### `seg_01M8YWPPCZNKQHR9FKAMN9JE88` · exchange · `dialogue`

`everyday` · `ice-cream-tub-surprise/would_you_rather` → `adult_life` · `gummy-at-board-game-night/nostalgia`

**Antes**

> **en_h2** Grandma's freezer. Rather. Tub's soup. Or cookie tin's thread.  
> **en_h1** Soup. I can wait on a soup.  
> **en_h2** Frozen solid.  
> **en_h1** I got a spoon and a afternoon.  
> **en_h2** Tin had a twenty.  
> **en_h1** Hold up, you changing the deal.  
> **en_h2** Took it.  
> **en_h1** From Grandma?  
> **en_h2** Bought real cookies. Filled the tin.  
> **en_h1** Aw. That's sweet, nephew.  
> **en_h2** She threw 'em out. Needed the tin.  

**Después**

> **en_h2** Game night. Two gummies. Monopoly.  
> **en_h1** Classic mistake.  
> **en_h2** Bought Park Place. Paid with a real fifty.  
> **en_h1** Who took it?  
> **en_h2** Your cousin. Quick.  
> **en_h1** What you get for it?  
> **en_h2** Hotel. Plastic. I slept on it.  
> **en_h1** Nephew, it's a inch long.  
> **en_h2** Felt roomy.  
> **en_h1** And the next morning?  
> **en_h2** [pause] Rent was due. He still sending me the invoices.  

#### `seg_01M8ZC8VWRGACR2FQVWV25JJEN` · exchange · `dialogue`

`everyday` · `ice-cream-tub-surprise/confession` → `adult_life` · `confession-bought-own-drink/confession`

**Antes**

> **en_h2** Confession. I swap labels.  
> **en_h1** Say what now?  
> **en_h2** Grandma's freezer. Ice cream. Now says «liver».  
> **en_h1** So you hiding it from the cousins.  
> **en_h2** Worked.  
> **en_h1** Til when?  
> **en_h2** She swapped back.  
> **en_h1** Back to what?  
> **en_h2** New labels. Everything. Eight years.  
> **en_h1** So where that ice cream at today?  
> **en_h2** Nobody knows. Could be any tub.  
> **en_h1** Nephew, that ain't a freezer no more. That's a casino.  

**Después**

> **en_h2** Confession. Sent myself a bottle.  
> **en_h1** At the club?  
> **en_h2** Sparkler. Sign. My name.  
> **en_h1** Nephew. Who was it from?  
> **en_h2** «A secret admirer.»  
> **en_h1** How much you admire yourself?  
> **en_h2** Three hundred.  
> **en_h1** It work?  
> **en_h2** Girl came over. Asked who sent it.  
> **en_h1** What you say?  
> **en_h2** Pointed at a stranger.  
> **en_h1** Uh oh.  
> **en_h2** She left with him. He kept my sign.  

### `landlord-tomorrow` (3)

#### `seg_01M8X2K229589C7KPXX0GBX469` · call_in · `dialogue`

`everyday` · `landlord-says-tomorrow/fake_ad` → `adult_life` · `landlord-showing-during-breakup/call_in`

**Antes**

> **en_h1** Rhonda in Fresno on the line. Her landlord been fixing her sink «tomorrow» for a month.  
> **en_h2** Classic.  
> **en_h1** So she made a product. The Tomorrow Calendar. Every page say the same day.  
> **en_h2** Cold.  
> **en_h1** Comes with a tiny plastic plumber who never leaves the box.  
> **en_h2** Sink fixed yet?  
> **en_h1** Nah. But she real chill about it. Rent was due on the first.  
> **en_h2** And?  
> **en_h1** She told that man tomorrow.  

**Después**

> **en_h1** Monique in Long Beach is calling. Mid-breakup, and the landlord just walked in with a young couple.  
> **en_h2** Mm. Timing.  
> **en_h1** She paused on «you slept with your trainer» to say the water pressure is excellent.  
> **en_h2** Professional.  
> **en_h1** Her man paused on «it was twice» to hold the pantry door for 'em.  
> **en_h2** Y'all should sell houses.  
> **en_h1** Hold on, she's whispering. The couple want the place.  
> **en_h2** Deposit?  
> **en_h1** They asking if the trainer comes with it. [pause] Monique says he's month to month.  

#### `seg_01M8YBXVENX1BFXTGJPQ401B0D` · fake_ad · `bit`

`everyday` · `landlord-says-tomorrow/would_you_rather` → `adult_life` · `fake-rental-viewing/would_you_rather`

**Antes**

> **en_h2** Tomorrow Insurance. Two plans. Plan one. Landlord shows today. Costs your deposit. Plan two. Landlord never shows. Free snacks. I took two. Great plan. Snacks arrive tomorrow.

**Después**

> **en_h2** Rental Rather. Plan one, studio, eight hundred, don't exist. Plan two, real room, real landlord, he sleep in it Sundays. Premium picks for you. I took the fake one. Paid the viewing fee. Viewed nothing. Best landlord I ever had. Never came over.

#### `seg_01M8YX0EPS3A5N8EGQZP2G38NB` · exchange · `dialogue`

`everyday` · `landlord-says-tomorrow/roast` → `adult_life` · `landlord-showing-during-breakup/roast`

**Antes**

> **en_h1** Houston owe me fifteen dollars since April. Every day it's tomorrow.  
> **en_h2** Tomorrow.  
> **en_h1** See? You got that whole landlord style down.  
> **en_h2** Good teacher.  
> **en_h1** You wearing a ring of keys.  
> **en_h2** Mine.  
> **en_h1** And a clipboard?  
> **en_h2** Inspection tomorrow.  
> **en_h1** Of what, man?  
> **en_h2** Your couch. Looks damp.  
> **en_h1** Hold up. And the fifteen?  
> **en_h2** [pause] Comes outta your deposit.  

**Después**

> **en_h1** Houston broke up with a girl while the landlord was doing a showing.  
> **en_h2** Timing.  
> **en_h1** You told two strangers the closet got great storage.  
> **en_h2** It does.  
> **en_h1** While she was emptying it onto your head.  
> **en_h2** Showed capacity.  
> **en_h1** Landlord asked y'all to hold the fight for the next group.  
> **en_h2** Two o'clock.  
> **en_h1** You did it again? Same lines?  
> **en_h2** Better. Added a lamp.  
> **en_h1** Nephew, she threw the lamp.  
> **en_h2** Got three applications. Landlord took fifty off.  

### `music-wrapped-shame` (3)

#### `seg_01M8X2K259SX48QZKYDY5E6YF0` · exchange · `dialogue`

`booth_banter` · `music-wrapped-embarrassment/mock_news` → `adult_life` · `date-at-the-usual-bar/confession`

**Antes**

> **en_h3** Streaming recaps are out, and his top artist is a children's choir.  
> **en_h1** Hold on. We doing mine? Let's do yours. Her top artist is a man who makes rain noises.  
> **en_h3** That's for sleeping.  
> **en_h1** Nine hundred hours. Witnesses say you in the top one percent.  
> **en_h3** [sighs] He sent a thank-you video.  
> **en_h1** The rain man?  
> **en_h3** He said my name, and then he did me a little drizzle.  
> **en_h1** Uh oh. Y'all go together.  
> **en_h3** Honestly, he's the most reliable man I've ever had.  

**Después**

> **en_h3** Confession. I take every first date to the same pub.  
> **en_h1** Smart. Home court.  
> **en_h3** Last night the barman slid over two margaritas and went, «Same as Tuesday, babe?»  
> **en_h1** Uh oh. What'd you tell your man?  
> **en_h3** I said Tuesday was my cousin.  
> **en_h1** He buy that?  
> **en_h3** Until the barman asked if my cousin wanted her knickers back. [pause] They're in lost property. Next to Saturday's.  

#### `seg_01M8X41P7JKKZJBPRP1J9P6GA1` · fake_ad · `dialogue`

`booth_banter` · `music-wrapped-embarrassment/confession` → `adult_life` · `hangover-with-a-brunch-shift/fake_ad`

**Antes**

> **en_h1** Recap day, and I got a confession. My number one song is my washing machine saying it's done.  
> **en_h2** Cold.  
> **en_h1** It's Schubert, nephew. So I built Recap Rinse. Run your top five through a fancy cycle.  
> **en_h2** Comes out as?  
> **en_h1** Jazz. Foreign films. A French man whispering.  
> **en_h2** Premium?  
> **en_h1** Premium swap your list with Houston's.  
> **en_h2** Mine's hard.  
> **en_h1** Yours is one lullaby, eight hundred times.  
> **en_h2** [pause] Goes hard.  

**Después**

> **en_h1** Hungover at brunch shift? Meet Cardboard You. Life size, big smile.  
> **en_h2** Talks?  
> **en_h1** Says «bottomless mimosas» once, then falls over.  
> **en_h2** Realistic.  
> **en_h1** Deluxe model throws up in the mop sink and asks table six about hash browns.  
> **en_h2** Table six was out with us.  
> **en_h1** That's why Cardboard You don't make eye contact.  
> **en_h2** Why?  
> **en_h1** Fine print. [pause] He went home with table six. He ain't clocked in since.  

#### `seg_01M8YBXV91VCS7YY232EVWRZTJ` · fake_ad · `dialogue`

`booth_banter` · `music-wrapped-embarrassment/fake_ad` → `adult_life` · `breakup-streaming-profiles/fake_ad`

**Antes**

> **en_h3** Streaming recap about to ruin you? Try Alibi Wrapped. It builds you a lovely fake one. Obscure jazz, an Icelandic trio, a poet.  
> **en_h2** Need that.  
> **en_h3** Why, what's yours?  
> **en_h2** Can't.  
> **en_h3** Is it worse than the children's choir?  
> **en_h2** Top song. Not music.  
> **en_h3** Then what is it?  
> **en_h2** Your voice note. "Sorry, can't make it." Eight hundred plays.  
> **en_h3** [whispers] Right. Put me down for two of those alibis.  

**Después**

> **en_h3** Still sharing an account with your ex? Try Profile Poison.  
> **en_h2** Mm.  
> **en_h3** It sneaks onto his profile at night and watches forty hours of Danish baking.  
> **en_h2** Algorithm cooked.  
> **en_h3** Premium plays a documentary on foot fungus right before his date comes round.  
> **en_h2** Deluxe.  
> **en_h3** Leaves a series finale on the last three minutes.  
> **en_h2** Evil.  
> **en_h3** Side effect. He's got really into the baking.  
> **en_h2** ...  
> **en_h3** [pause] He's made me a lemon tart. Cancel it. I think we're back on.  

### `neighbors-learn-loop` (3)

#### `seg_01M8X41PBQ3TS2NES5NMQ8CNKY` · exchange · `dialogue`

`music_talk` · `song-on-repeat-neighbors/ranking` → `music_talk` · `video-game-soundtracks/ranking`

**Antes**

> **en_h3** I played one song two hundred times, and I've ranked the neighbours. Third, a polite little knock.  
> **en_h2** Second.  
> **en_h3** A note through the door with the lyrics, corrected.  
> **en_h1** And number one?  
> **en_h3** The man downstairs has released a remix.  
> **en_h2** Heat.  
> **en_h1** Hold up, you on it?  
> **en_h3** I'm the intro. It's me through the ceiling going «once more, then».  
> **en_h2** Streaming.  
> **en_h1** Y'all getting paid?  
> **en_h3** He says I'm a sample.  

**Después**

> **en_h3** Game soundtracks ranked by how badly they kill the mood. Third, football menu music.  
> **en_h1** That one slaps.  
> **en_h3** You kept stopping to pick a formation.  
> **en_h2** Second.  
> **en_h3** Racing games. Someone gets competitive and finishes first.  
> **en_h1** Man was drifting.  
> **en_h2** First.  
> **en_h3** The shop theme from a farming game. Halfway through he asked if I'd water something.  
> **en_h1** Did you?  
> **en_h3** The fern. It was real. He cried. Honestly, strong night.  

#### `seg_01M8YBXVE3B0RCY42TR5RE9C0Q` · skit · `bit`

`music_talk` · `song-on-repeat-neighbors/mock_news` → `music_talk` · `two-thousands-music-videos/mock_news`

**Antes**

> **en_h2** Breaking. One song. Whole building. Mailman humming. Dog harmonizing. Elevator got the chorus. Man responsible finally pressed skip. Silence. Neighbors broke down his door. Demanded it back. He now playing it in shifts. Mrs. Ortiz does nights.

**Después**

> **en_h2** Breaking. Man found in a white suit. Hotel fountain. Four a.m. Says he's shooting a video. No camera. No song. One shoe. Security asked who the girl is. He said the video girl. She said she's the night manager. Update. She's in the fountain too. [pause] Leaf blower's on.

#### `seg_01M8YWTX8DQGX5PQMB35N8KJMF` · call_in · `dialogue`

`music_talk` · `song-on-repeat-neighbors/confession` → `music_talk` · `speaker-at-the-beach/call_in`

**Antes**

> **en_h3** Caller on line two played one song two hundred times in a week, and now she's frightened of her neighbour.  
> **en_h1** He complaining?  
> **en_h3** Worse. He's learned it. She heard him singing it in the shower.  
> **en_h1** How he do?  
> **en_h3** She says he keeps missing the same line.  
> **en_h1** Uh oh. And she can't take it.  
> **en_h3** She's been shouting it through the wall.  
> **en_h1** That's a duet, girl.  
> **en_h3** Eight days. He still gets it wrong. She thinks it's on purpose.  
> **en_h1** [pause] Tell her bring a plate over.  

**Después**

> **en_h3** Caller on the line from Brighton. A couple's speaker next to her has been playing slow jams under a very busy towel.  
> **en_h1** Aw, man. Respect the sunset.  
> **en_h3** It's half one. There's a Punch and Judy.  
> **en_h1** What she do about it?  
> **en_h3** She paired her phone to their speaker.  
> **en_h1** Uh oh. What she play?  
> **en_h3** The theme from a nature documentary. With narration.  
> **en_h1** «And now the male begins.»  
> **en_h3** And he did. Perfectly on cue, apparently.  
> **en_h1** Hold up. They liked it?  
> **en_h3** They've asked if she's free next Saturday. They want the penguins.  

### `new-year-broken` (3)

#### `seg_01M8X41PC1PH825W7D30RGB905` · skit · `bit`

`booth_banter` · `resolutions-already-broken/would_you_rather` → `adult_life` · `houston-afterhours-parking/confession`

**Antes**

> **en_h1** Would you rather break your resolution day one, or hang on till February and break it real loud? Day one. Saves everybody time. This year I swore off midnight snacks. Twelve oh one, I'm in the kitchen holding a slice of cake. But technically that cake from last year. A grown man gotta finish his old business.

**Después**

> **en_h1** Left a Houston after-hours at sunrise and hopped in my whip. Three strangers inside, plus a valet eating wings. I said y'all in my car. They scooted over. Real polite. We smoked, they roasted my playlist, I defended it, valet drove us to waffles. Coming out, I see a car just like mine across the lot. Windows down. Engine running. [pause] Mine. Since Friday. It's got its own regulars now.

#### `seg_01M8YB34RYE7FRVVFW431NPN35` · riff · `bit`

`booth_banter` · `resolutions-already-broken/nostalgia` → `adult_life` · `double-date-breakup/confession`

**Antes**

> **en_h3** I've never kept a resolution. Twenty eighteen, write a diary. One page. Twenty twenty, learn the piano. Learnt where it is. Twenty twenty-three, stop apologising. I lasted nine minutes, until I walked into a coat stand. This year I resolved to make no resolutions at all, which I've now broken by making that one. Sorry. Sorry to the coat stand as well.

**Después**

> **en_h3** Confession. A couple invited us on a double date and broke up in the car park. They still wanted the tasting menu for two. So I ate his half and hers, heard both sides between courses, and by the cheese I had her number and his. [pause] I arrived with one boyfriend. I left with a family plan.

#### `seg_01M8YV8W53A767K1ZSHDYWCP8Y` · exchange · `dialogue`

`booth_banter` · `resolutions-already-broken/hot_take` → `adult_life` · `roommate-sounds-on-record/confession`

**Antes**

> **en_h3** Controversial, but resolutions should only be made for other people. His: stop saying «yeah».  
> **en_h2** Yeah.  
> **en_h1** Broke it. Didn't even make it to the comma.  
> **en_h3** Yours is no story over four minutes.  
> **en_h1** So check it, back when I was nine,  
> **en_h2** Her turn.  
> **en_h1** Mine for her. Take one compliment.  
> **en_h3** Easy. Go on.  
> **en_h2** Nice jacket.  
> **en_h3** This old thing? It was on sale and it's slightly too big.  
> **en_h1** Three seconds, girl.  

**Después**

> **en_h3** Confession. I was recording a voice note to say our walls are too thin.  
> **en_h1** Reasonable.  
> **en_h3** And through the wall my flatmate was doing me.  
> **en_h2** Doing you.  
> **en_h3** An impression. Of me. In bed.  
> **en_h1** Uh oh.  
> **en_h3** The little «sorry, sorry», then the very serious «actually».  
> **en_h2** She got the actually?  
> **en_h3** Flawless. I listened four times.  
> **en_h1** What you do with it?  
> **en_h3** [pause] Sent it to the man in question. He said hers was better and asked for her number.  

### `office-cold` (3)

#### `seg_01M8X2K21G7P7H98B1HNCTZPY8` · exchange · `dialogue`

`booth_banter` · `air-conditioning-war/call_in` → `adult_life` · `mutual-friend-on-a-hookup/hot_take`

**Antes**

> **en_h2** Caller. Walt, Duluth. Wears gloves at work.  
> **en_h1** See, Walt one of mine. This booth been cold enough to hang meat.  
> **en_h2** Eight-oh-eights sound better cold.  
> **en_h1** Walt say that's word for word what his boss say.  
> **en_h2** Smart boss.  
> **en_h1** Then the boss locked the thermostat in a box and flew to Cancún with the key.  
> **en_h2** Writing that down.  
> **en_h1** Gimme that pen. Gimme my gloves, too.  

**Después**

> **en_h2** Hookups should come with a mutual friends list. Like a food label.  
> **en_h1** Oh, nah. Mystery is the whole flavor.  
> **en_h2** Mid-kiss. Your phone lights up. Her phone lights up. Same name. Terrell.  
> **en_h1** Terrell is a people person.  
> **en_h2** Terrell wants to know where y'all at.  
> **en_h1** So you drop him one pin from both phones. Saves the man some data.  
> **en_h2** He texted back.  
> **en_h1** Yeah. Said don't lean on the left side of the headboard. [pause] Good looking out, Terrell.  

#### `seg_01M8YAYCZERM4KT6SD5XME5D73` · exchange · `dialogue`

`booth_banter` · `air-conditioning-war/mock_news` → `adult_life` · `bedroom-inflatable-mattress/ranking`

**Antes**

> **en_h1** This just in. A penguin done moved into the booth.  
> **en_h2** Confirmed.  
> **en_h1** Say he heard about the thermostat from friends.  
> **en_h2** Respect.  
> **en_h1** He been here three days. Ate the intern's fish sticks.  
> **en_h2** Earned.  
> **en_h1** Update. Penguin filed a complaint.  
> **en_h2** Which way.  
> **en_h1** Too cold. Man wearing our London girl's spare hoodie.  
> **en_h2** [pause] Turning it up.  

**Después**

> **en_h1** Air mattress problems, ranked. Third, the squeak.  
> **en_h2** Percussion.  
> **en_h1** Second, one end stays puffy and rolls y'all into the wall.  
> **en_h2** Gravity.  
> **en_h1** First, slow leak, and both adults pretending you still level with the nightstand.  
> **en_h2** Eye contact.  
> **en_h1** From the floorboards.  
> **en_h2** Lamp's real tall now.  
> **en_h1** Nobody stopped?  
> **en_h2** Nobody stopped. Somebody kept pumping with their foot. Team effort.  

#### `seg_01M8YWTX6W0ZC2F6S51X2A5Y6M` · fake_ad · `dialogue`

`booth_banter` · `air-conditioning-war/fake_ad` → `adult_life` · `bedroom-smart-watch/fake_ad`

**Antes**

> **en_h3** «Is anyone else losing feeling in their fingers?» Not with Climate Court, a judge who rules on your thermostat.  
> **en_h1** Ruled for me. Sixty degrees.  
> **en_h3** He's wearing two coats while he says it.  
> **en_h1** Judge got range.  
> **en_h3** He can be appealed. Appeals are heard in the sauna.  
> **en_h1** And who sit up there?  
> **en_h3** His wife. She rules ninety.  
> **en_h1** So what happens to us?  
> **en_h3** We get a month each. [pause] Mine's in July. In the parka.  

**Después**

> **en_h3** «Congratulations, you've closed your exercise ring!» Never mid-shag again, with Wrist Gag.  
> **en_h1** A little sock for your watch.  
> **en_h3** Thick one. Premium's got a built-in liar that tells your partner it was forty minutes.  
> **en_h1** What if it was four?  
> **en_h3** Then it awards you a medal and a minute's applause.  
> **en_h1** Side effects.  
> **en_h3** It's started giving notes. «Elbow. Elbow. Other side.»  
> **en_h1** Girl, that's a coach.  
> **en_h3** Fine print. It invites friends to compete.  
> **en_h1** My cousin just sent me a thumbs up. I was only stretching, cuz.  

### `potato-salad-gatekeeping` (3)

#### `seg_01M8X41PARYGMC8PWD2D91SSR8` · exchange · `dialogue`

`food_travel` · `cookout-potato-salad/ranking` → `adult_life` · `confession-bought-own-drink/roast`

**Antes**

> **en_h3** Right. I've ranked who's allowed to bring potato salad. Third, the cousin who leaves the deli receipt on.  
> **en_h1** Least he honest.  
> **en_h3** Second, your grandma.  
> **en_h1** Grandma second? Girl, they gonna escort you out the yard.  
> **en_h3** And first, an empty bowl. Everyone's safe.  
> **en_h1** Hold on. Who brought that empty bowl last summer?  
> **en_h3** It was lovely and clean.  
> **en_h1** My uncle stood there with a spoon for an hour.  
> **en_h3** [sighs] And did he get ill? No.  

**Después**

> **en_h3** Right. I watched you send yourself a drink last night.  
> **en_h1** Prove it.  
> **en_h3** The bartender said, «From the gentleman at the end.» The gentleman at the end is you.  
> **en_h1** I got great taste.  
> **en_h3** Then you acted surprised. Raised your glass to yourself.  
> **en_h1** Got a nice nod back from the mirror.  
> **en_h3** You tipped him twice to play along.  
> **en_h1** Third round, he comped it. Said I'm the only one buying me anything.  
> **en_h3** [sighs] Fine. I bought you the fourth. [pause] You looked so pleased with him.  

#### `seg_01M8YASGHSBNFA8F37XWKY9V4B` · fake_ad · `bit`

`food_travel` · `cookout-potato-salad/call_in` → `adult_life` · `chargeback-for-bottle-service/fake_ad`

**Antes**

> **en_h1** Voice note from Bernice in Inglewood. Who certified to bring potato salad? Bernice, we got a court for that. A judge, a bailiff, and a three-foot expert witness. Yesterday a grown man walked in with a tub still wearing the gas station sticker. The judge turned to the baby. Baby looked at the tub, looked at him, and asked, «Who raised you?» He had to take a recess.

**Después**

> **en_h1** Woke up with bottle service on your card? Call Dispute Dave. Dave tells your bank you never authorized that second bottle. Premium, Dave sounds just like you. Deluxe, Dave watches the video of you on the couch in a paper crown yelling it's all on you, and he tears up with you. [pause] Fine print. Dave was one of the people it was on.

#### `seg_01M8YVG04A5C41ZGKFF487VJA5` · exchange · `dialogue`

`food_travel` · `cookout-potato-salad/fake_ad` → `adult_life` · `ex-keeps-the-spare-key/roast`

**Antes**

> **en_h3** «Made by Pearl.» Pop that on your potato salad, in lovely wobbly handwriting. That's Auntie Sticker.  
> **en_h1** That's criminal.  
> **en_h3** I tried it on mine. Peas, raisins, mint sauce.  
> **en_h1** Girl, they gonna chase you out the yard.  
> **en_h3** They had seconds. It said Pearl.  
> **en_h1** Who Pearl?  
> **en_h3** There's no Pearl.  
> **en_h1** Then who that over there taking bows?  
> **en_h3** Some woman. She's got my serving spoon.  

**Después**

> **en_h3** Your ex gave back your spare key in a gift bag.  
> **en_h1** Tissue paper. Classy woman.  
> **en_h3** Then asked if the breakup cancels the rooftop pool.  
> **en_h1** Pool's a separate department.  
> **en_h3** She's up there every Sunday. You make her a sandwich.  
> **en_h1** Man gotta eat. Woman too.  
> **en_h3** You warm her towel. You bought a second inflatable swan.  
> **en_h1** She's a guest.  
> **en_h3** She brought her new man, and you cut him a key.  

### `same-outfit` (3)

#### `seg_01M8Y9JC5TTC7XXQNP16D5FEX7` · call_in · `bit`

`booth_banter` · `matching-outfits/would_you_rather` → `adult_life` · `pub-lock-in-group-chat/call_in`

**Antes**

> **en_h3** Lauren in Boise asks, would you rather match the bride, or match the DJ? The DJ. Lauren, I've done it. Same pineapple shirt. Nobody could tell us apart, so when he nipped out, I did his set. Played one song four times. Got a tip. He never came back. He's seen the gap in the booth rota, put on a posh accent and started doing my links.

**Después**

> **en_h3** Voice note from Nate in Walthamstow. He told the group chat he was leaving the pub at closing. Early night. Lock-in. At three he gets tagged: Nate, topless, doing the Macarena on the bar. Who posted it? The girl he'd cancelled on to get that early night. [pause] She's been behind the bar the whole time. She's keeping his shirt as a deposit.

#### `seg_01M8YWPPCCVCBYG6REH1CD7C6M` · fake_ad · `dialogue`

`booth_banter` · `matching-outfits/hot_take` → `adult_life` · `walk-of-shame-dog-disguise/fake_ad`

**Antes**

> **en_h3** «Excuse me, that's my jumper.» Never again, with Receipt Knit, a cardigan with the date you bought it stitched across the back.  
> **en_h1** Hot take. Don't matter who bought it first. Matter who look better.  
> **en_h3** And who looked better yesterday?  
> **en_h1** Me.  
> **en_h3** You had it on back to front.  
> **en_h1** That's the remix.  
> **en_h3** Our deluxe model flashes when somebody copies you.  
> **en_h1** Mine been flashing all morning.  
> **en_h3** [sighs] Yes. Back to front really is better. I've turned mine round under the desk.  

**Después**

> **en_h3** «Morning! Just walking the dog!» Say it with confidence, with Alibi Hound, a borrowed spaniel for the morning after.  
> **en_h1** He come with a leash?  
> **en_h3** And a tracksuit, so nobody clocks the sequins.  
> **en_h1** What if the dog don't know you?  
> **en_h3** Premium dog pretends. Looks at you like you've had him since school.  
> **en_h1** Side effects.  
> **en_h3** He takes you back to the last place he walked someone.  
> **en_h1** Oh, nah.  
> **en_h3** He's pulled me to your door. How many women have you been renting him to?  

#### `seg_01M8ZC8VZHZRFD8Z1H4Z4F7JZW` · call_in · `bit`

`booth_banter` · `matching-outfits/ranking` → `adult_life` · `two-first-dates-one-venue/call_in`

**Antes**

> **en_h3** «Who wore it better, me or the sofa?» A listener's bought a jumper in exactly the same print as her settee, and she'd like a ranking. In third, I'm afraid, her. In second, the sofa. And first, the cat, who's been fast asleep on the pair of them since Sunday and can't tell where she ends.

**Después**

> **en_h3** Voice note from Kemi in Peckham. She's got a first date with Sam at eight, and another first date, also with a Sam, at eight. Same wine bar. She decided to run both. Halfway through the starters she clocks them chatting at the bar. They're exes. [pause] They've got back together, split her bill with her, and asked if she's free Friday, as a sort of thank you. Kemi's shaving her legs.

### `screen-time-roast` (3)

#### `seg_01M8X41P61ABN91TJCEXZJZWKJ` · exchange · `dialogue`

`booth_banter` · `screen-time-report/mock_news` → `adult_life` · `walk-of-shame-dog-disguise/hot_take`

**Antes**

> **en_h3** Breaking, this week's screen-time report is out. A man who says he only checks the weather.  
> **en_h1** A responsible citizen.  
> **en_h3** Thirty-one hours on the weather app.  
> **en_h1** That radar real soothing.  
> **en_h3** Sources say he's been following one small cloud across Nebraska.  
> **en_h1** His name Gerald.  
> **en_h3** You've named it.  
> **en_h1** He started out as wisp, girl. I watched that boy grow.  
> **en_h3** And where's Gerald now?  
> **en_h1** Rained out Tuesday. I took the afternoon off.  

**Después**

> **en_h3** Hot take. A walk of shame is fine if you borrow his dog.  
> **en_h1** A dog ain't hiding sequins at nine in the morning.  
> **en_h3** It's a very wholesome look. Early walk. Fresh air. Last night's eyeliner.  
> **en_h1** What if the dog don't walk?  
> **en_h3** He didn't. He's a dachshund. I carried him up the hill like a clutch bag.  
> **en_h1** Neighbors see you?  
> **en_h3** They said, «Lovely dog, what's his name?»  
> **en_h1** And?  
> **en_h3** Didn't know. So I said Gary. [pause] Gary's the man in the bed.  

#### `seg_01M8YV8W4G3ZT1TNDX1B76DTJM` · exchange · `dialogue`

`booth_banter` · `screen-time-report/fake_ad` → `adult_life` · `gym-shorts-rip-on-camera/ranking`

**Antes**

> **en_h2** Weekly report coming. Scared? Hire a Scroll Lawyer.  
> **en_h3** She argues every single minute was educational.  
> **en_h1** I watched three hours of folks restoring rusty knives.  
> **en_h3** «My client is training as a blacksmith.»  
> **en_h2** Dog videos.  
> **en_h3** «Veterinary studies.»  
> **en_h1** Girl, she good. What she charge?  
> **en_h3** By the minute, on a video call.  
> **en_h1** So where do that call show up?  
> **en_h2** On the report.  
> **en_h3** «And my client was studying law.»  

**Después**

> **en_h2** Gym disasters. Ranked. Three, headphones unplugged.  
> **en_h1** Whole room hears your slow jams.  
> **en_h2** Two, shorts rip.  
> **en_h3** On camera. The audio's very crisp.  
> **en_h1** Mid squat?  
> **en_h3** Filming my form check.  
> **en_h2** One.  
> **en_h3** Sending it to your trainer without watching it back.  
> **en_h1** What'd he say?  
> **en_h3** Depth was excellent. Then he asked if I usually train with nothing underneath.  
> **en_h1** And?  
> **en_h3** I do now. He's knocked a tenner off.  

#### `seg_01M8YWTX8KCC1526ZBR9ZS6613` · exchange · `dialogue`

`booth_banter` · `screen-time-report/would_you_rather` → `adult_life` · `confession-bought-own-drink/would_you_rather`

**Antes**

> **en_h1** Rather. Booth read your screen time out loud, or read your whole search history?  
> **en_h3** Screen time. Easy.  
> **en_h2** Eleven hours.  
> **en_h3** Hang on, I hadn't finished choosing.  
> **en_h1** What on there?  
> **en_h3** Oh, search history, then.  
> **en_h2** «Is eleven hours bad.»  
> **en_h3** Right. Neither. I'll throw the phone in the canal.  
> **en_h1** Girl, then how you gon' check it?  
> **en_h3** [sighs] I've got an old one in the drawer for emergencies. Six hours on it.  

**Después**

> **en_h1** Rather. Get caught sending yourself a drink at the bar, or get caught writing your own number on the napkin?  
> **en_h3** Napkin. Easy.  
> **en_h2** Handwriting.  
> **en_h3** I'd disguise it.  
> **en_h1** Bartender gon' read it out loud. «From a secret admirer, who also asked for a discount.»  
> **en_h3** Right, drink, then.  
> **en_h2** Paying twice.  
> **en_h1** Drink, plus ten dollars to keep a straight face.  
> **en_h3** And if he won't?  
> **en_h2** He won't.  
> **en_h1** He laughing already. Pointing at you. Whole bar looking.  
> **en_h3** [pause] Well, someone's coming over. Pity's still pulling, babes.  

### `secret-lyrics-holiday` (3)

#### `seg_01M8X3XD2HAXYWVJJ5QBKYJPZK` · call_in · `bit`

`music_talk` · `mariah-defrosting/mock_news` → `music_talk` · `two-thousands-music-videos/call_in`

**Antes**

> **en_h3** Kev in Tulsa's sent his own news report. «Breaking. A local woman has watched Mariah's “It's time” video and gone straight up to the attic for the tree. Neighbours can hear the song through two walls. Her husband has been located in the car.» [pause] That's Kev. He'd like to know how long you can run a heater.

**Después**

> **en_h3** Voice note from Jodie in Wigan. Her boyfriend recreated a two-thousands video for their anniversary. White suit, pouring rain, slow turn. Only it's their shower, the suit's rented, and it's gone completely see-through. Jodie says it's the sexiest thing he's ever done. Then the rental bloke turned up early to collect. [pause] He's booked the same performance for next Friday, and Jodie's not invited.

#### `seg_01M8YA9492Y7RY9YAE4WR30S1S` · exchange · `dialogue`

`music_talk` · `mariah-defrosting/would_you_rather` → `music_talk` · `super-bowl-halftime-best/hot_take`

**Antes**

> **en_h2** Rather. Hear her first. Or last.  
> **en_h1** We talking Mariah and the thaw?  
> **en_h2** Yeah.  
> **en_h1** First. Get it over with, start healing.  
> **en_h2** Last.  
> **en_h1** Last gonna be Christmas Eve, nephew. How you dodging that long?  
> **en_h2** Cave.  
> **en_h1** Peaceful?  
> **en_h2** Was.  
> **en_h1** Uh oh. What happened?  
> **en_h2** High note. Echo.  
> **en_h1** Man, you got it nine hundred times.  

**Después**

> **en_h2** Hot take. Prince in the rain won on the wet shirt.  
> **en_h1** Man shredded in a storm. Don't make it about the shirt.  
> **en_h2** Shirt helped.  
> **en_h1** What you gonna do out there?  
> **en_h2** Rain machine. Me. Fireworks.  
> **en_h1** You shower with the bathroom window open.  
> **en_h2** Neighbor.  
> **en_h1** Neighbor got a lawn chair set up.  
> **en_h2** [pause] Selling tickets. Halftime's at seven.  

#### `seg_01M8YV2TMYB4GVJ4T1VSM45721` · exchange · `dialogue`

`music_talk` · `mariah-defrosting/confession` → `music_talk` · `guilty-pleasure-songs/would_you_rather`

**Antes**

> **en_h1** Tried that Mariah high note out in the front yard.  
> **en_h2** Result.  
> **en_h1** Every dog on the block showed up.  
> **en_h2** Angry.  
> **en_h1** Nah. Backing vocals.  
> **en_h2** Touring.  
> **en_h1** Three houses a night. Little poodle singing lead.  
> **en_h2** Split.  
> **en_h1** I offered fifty-fifty. [pause] Poodle say that's disrespectful. Now he solo.  

**Después**

> **en_h1** Pick one, nephew. Your girl catch you crying to «Barbie Girl», or catch you with your ex?  
> **en_h2** ...  
> **en_h1** Man, you thinking.  
> **en_h2** Ex.  
> **en_h1** Explain yourself.  
> **en_h2** Ex she understands. Barbie she won't.  
> **en_h1** What if it's both?  
> **en_h2** Both what.  
> **en_h1** You crying to «Barbie Girl» with your ex.  
> **en_h2** [pause] That's closure.  
> **en_h1** That's three therapists, nephew.  

### `tupper-mom` (3)

#### `seg_01M8X340S0MTTKTZ0G7SR3PZM3` · riff · `bit`

`everyday` · `grandma-leftovers/mock_news` → `adult_life` · `dispensary-loyalty-birthday/nostalgia`

**Antes**

> **en_h1** This just in. Grandma has loaded up a man who only came over to drop off a charger. Witnesses report three foil bricks, a butter tub full of greens and half a pound cake. The man tried to refuse. Grandma said, «Bring my tub back.» That was Sunday. [pause] Y'all, I ain't brought the tub back. I got it living under a new name.

**Después**

> **en_h1** Used to be your weed man knew your birthday 'cause he was at the party eating your cake. Now the dispensary texts at six a.m. «Happy birthday, valued guest.» Beat my mama by four hours and spelled my name right. So I showed up with ribs for the budtender. He already had a plate. Somebody else's birthday ribs. [pause] I been cheating on my family for a text he sends everybody.

#### `seg_01M8Y9JBXSC8XM079VWH8JDH2M` · fake_ad · `bit`

`everyday` · `grandma-leftovers/hot_take` → `adult_life` · `bedroom-shuffle-betrayal/fake_ad`

**Antes**

> **en_h3** Saying no to Nan's leftovers is terribly rude. But if you must, hire Tub Bouncer, a very large man who stands at her door going, «No thank you, she's had enough.» I booked him for Sunday. He went in and came out with a shepherd's pie, two crumbles and a cardigan. He's moved into her spare room. When I knocked, he said, «No thank you. She's had enough.»

**Después**

> **en_h3** Mood playlist keeps betraying you? Try Hush Hour. Ninety minutes of slow jams. No adverts for orthopaedic insoles. No true crime. No autoplay into a man explaining mortgages. Premium senses when things end early and plays a long, supportive saxophone, so the neighbours think you're still going. [pause] We've had to hire a second saxophonist for one customer. Not for the reason he says.

#### `seg_01M8ZC8VV50CGKCAZZ8P0ZN61Q` · skit · `bit`

`everyday` · `grandma-leftovers/would_you_rather` → `adult_life` · `coat-check-wrong-pocket/call_in`

**Antes**

> **en_h3** «One tub or two?» That's my nan at the door, and there isn't a third answer. One, she's offended. Two, she thinks you're starving and fetches a third. Once I said none. She nodded, ever so calm, handed me the whole pot with the lid taped on, and now she rings every Sunday to ask how the pot's getting on.

**Después**

> **en_h3** Voice note from Dee in Manchester. She took the wrong coat home from a club. Pockets: one false eyelash, a loyalty card for a chicken shop, nine stamps, and a pregnancy test, unopened, with a receipt from that evening. So she's tracked the owner down. They've swapped coats in a car park. [pause] The woman asked if Dee fancied waiting while she did it. Dee's now godmother, apparently.

### `unasked-playlist` (3)

#### `seg_01M8X3XD91SHFAMZESG2C6HG9V` · call_in · `bit`

`music_talk` · `everything-except/fake_ad` → `music_talk` · `guilty-pleasure-songs/confession`

**Antes**

> **en_h3** Message from Rosa in Albuquerque. Her boyfriend listens to everything except reggaeton. So we sent her Perreo Proof, a discreet little monitor for his hips. Week one, nothing. Week two, his knee went at a petrol station. Week three, she came home early. [pause] Curtains shut, a playlist called «Work Emails», and he says he was stretching.

**Después**

> **en_h3** Voice note from Gaz in Doncaster. His guilty pleasure is «Barbie Girl», but only in bed. It came on shuffle once and now nothing works without it. His girlfriend hums it at brunch to wind him up. [pause] Gaz says he's had to leave two meetings this month because it's his boss's ringtone. HR wants a word. Gaz wants a minute.

#### `seg_01M8YV8W6VZEDH07PF920H9F4A` · skit · `dialogue`

`music_talk` · `everything-except/hot_take` → `music_talk` · `booth-festival-lineup/roast`

**Antes**

> **en_h2** Hot take. «Everything except» means untested.  
> **en_h3** I've tested it. Everything except yodelling.  
> **en_h2** Playing some.  
> **en_h3** Absolutely not.  
> **en_h2** Playing.  
> **en_h3** It's just showing off. Nobody's throat needs to go up there.  
> **en_h2** Foot's tapping.  
> **en_h3** That's a twitch.  
> **en_h2** Shoulders.  
> **en_h3** [excited] Yodel-ay-hee-hoo! Right. Delete that from the tape.  

**Después**

> **en_h2** My headliner. Me.  
> **en_h3** Your headliner is you.  
> **en_h2** Fireworks. Fog. Me on a mechanical bull.  
> **en_h3** Your set's thirty seconds long.  
> **en_h2** Hits only.  
> **en_h3** And your surprise reunion?  
> **en_h2** Me and my ex.  
> **en_h3** She'd sooner headline a wheelie bin.  
> **en_h2** She said yes.  
> **en_h3** What.  
> **en_h2** [pause] Her fee is one hour alone with the bull.  
> **en_h3** [sighs] I'm buying a ticket to watch that bull throw you.  

#### `seg_01M8YBXVDXN5ADBSCHFMDHV0ZA` · fake_ad · `bit`

`music_talk` · `everything-except/roast` → `music_talk` · `festival-survival/fake_ad`

**Antes**

> **en_h1** Houston say he listen to everything except country. So we brought in the Genre Hound, a little dog that sniff your headphones. He sniffed Houston's. He howled. We pulled the history. Four hundred plays of one banjo song. Houston say it's research. Dog say it's a lifestyle. [pause] Houston ain't denied nothing. He just tipped his hat.

**Después**

> **en_h1** Lost your whole crew at the festival and that thing you took just kicked in? Rent Tent Mama. She sit by the medic flag with water, wet wipes and no judgment. Premium, she holds your phone so you don't text your ex from the porta potty. Fine print, cuz. She already texted him. They got a weekend planned.

### `wrong-delivery` (3)

#### `seg_01M8X3XD4J47C2A6171Q4SHX5J` · call_in · `dialogue`

`everyday` · `delivery-driver-circles/nostalgia` → `adult_life` · `ex-emergency-contact/call_in`

**Antes**

> **en_h1** Cheryl in Reno left a voice note. Say back in the day the pizza man just knew her house.  
> **en_h3** No map?  
> **en_h1** You told him, «the one with the busted fence».  
> **en_h3** And now she watches a little car go round her block for twenty minutes.  
> **en_h1** She say she miss that fence.  
> **en_h3** Did she ever mend it?  
> **en_h1** Last night she went out there and kicked it back over.  
> **en_h3** And?  
> **en_h1** Pizza in two minutes. Same dude from ninety-eight.  
> **en_h3** Oh, lovely.  
> **en_h1** He asked where the fence been.  

**Después**

> **en_h1** Line one. Keisha, Oakland. Her new gym just rang her ex.  
> **en_h3** Oh, don't.  
> **en_h1** She forgot he's still her emergency contact. Left her keys in the shower.  
> **en_h3** Did he come?  
> **en_h1** Came running with flowers. Thought she was in the hospital.  
> **en_h3** That's rather sweet.  
> **en_h1** Then the front desk held up the ring, and he said, «Why's my car key on there?»  
> **en_h3** [pause] Why is it?  
> **en_h1** And his front door. And his new girl's front door.  
> **en_h3** [sighs] Keisha. Love. That isn't a key ring. That's a burglary kit.  

#### `seg_01M8YBXV9WV71WVXPNVQ6K6315` · fake_ad · `dialogue`

`everyday` · `delivery-driver-circles/ranking` → `adult_life` · `weed-smell-at-open-house/fake_ad`

**Antes**

> **en_h1** Driver circling your house? Lap Tracker ranks every pass.  
> **en_h3** Lap three, he's reading door numbers.  
> **en_h1** Lap nine, he waving at your neighbor.  
> **en_h2** Neighbor waving back.  
> **en_h3** Lap twenty, there's a small parade.  
> **en_h1** Lap thirty, they gave him a nickname on the block.  
> **en_h2** Fries?  
> **en_h3** Your fries have moved in with the family at number six.  
> **en_h1** Premium let you go outside and join.  
> **en_h2** Lap forty.  
> **en_h3** [sighs] You're in the passenger seat. Neither of you can find your house.  

**Después**

> **en_h1** Selling a house that smells like my van? Meet Incense Alibi.  
> **en_h2** Spray.  
> **en_h1** One can. Smells like a nice hippie lady just left.  
> **en_h3** And the premium?  
> **en_h1** We send the hippie lady. She stands in the hall saying, «Oh, that's me, sorry.»  
> **en_h2** Deluxe.  
> **en_h1** She says it in every room, holding a lighter.  
> **en_h3** Side effects?  
> **en_h1** Buyers get real relaxed. Offers way over asking.  
> **en_h2** Way over.  
> **en_h3** [pause] There's a couple on the carpet bidding against each other since Thursday.  

#### `seg_01M8YWTX4F9955T7YC7G93X5QX` · exchange · `dialogue`

`everyday` · `delivery-driver-circles/hot_take` → `adult_life` · `dating-app-radius-at-work/would_you_rather`

**Antes**

> **en_h3** Our delivery driver's done nine laps of the car park.  
> **en_h2** Lost.  
> **en_h1** Nah, look at the map. He drawing something.  
> **en_h3** Oh. That's a heart.  
> **en_h2** Who for.  
> **en_h1** It's centered right on your window.  
> **en_h3** Don't. I've only ordered from him forty times.  
> **en_h1** Girl, forty?  
> **en_h3** He remembers I like extra napkins.  
> **en_h2** Tenth lap.  
> **en_h3** [whispers] Is that an arrow through it? Right. I'm going down. Someone hold my chips.  

**Después**

> **en_h3** Would you rather match with your delivery driver, or with your boss, one kilometre away.  
> **en_h2** Driver.  
> **en_h1** Hold up. He know your address and your order.  
> **en_h3** Exactly. He already knows I eat for two and he still swiped.  
> **en_h2** Boss.  
> **en_h3** Why would anybody want the boss?  
> **en_h2** Leverage.  
> **en_h1** Nephew, it's Monday, he in the next stall, and both y'all phones go ding.  
> **en_h3** Eurgh. Flush and resign.  
> **en_h1** What if the driver is your boss? Second job.  
> **en_h2** Raise.  
> **en_h3** Then he's late, cold, and I've still got to give him five stars.  

### `aux-hostage` (2)

#### `seg_01M8YA371NQ6AZS179H0RP2B3W` · call_in · `dialogue`

`booth_banter` · `aux-cord-control/confession` → `adult_life` · `weed-smell-at-open-house/call_in`

**Antes**

> **en_h1** Terry from Sacramento called asking what I'd play if nobody stopped me. Terry, I'ma be honest. Pan flute.  
> **en_h3** Pan flute? When have you ever had the chance?  
> **en_h1** Thursday. When y'all stepped out.  
> **en_h3** We popped out for six minutes.  
> **en_h1** Y'all was gone three hours. I locked the door.  
> **en_h3** We thought it was jammed!  
> **en_h1** Flute «Super Mario». Flute «Eye of the Tiger».  
> **en_h3** [whispers] Was there a flute «Toxic»?  
> **en_h1** Twice.  
> **en_h3** Oh, go on, then. Lock it.  

**Después**

> **en_h1** Line one is Pam in Riverside, at an open house right now.  
> **en_h3** Is it nice?  
> **en_h1** Smells like the inside of my van. Agent says it's the old tenant's incense.  
> **en_h3** Lovely lie.  
> **en_h1** Whole room nodding like they never smelled it.  
> **en_h3** What's she whispering?  
> **en_h1** The agent just asked her if she wants to try some incense.  
> **en_h3** Oh, he's the old tenant.  
> **en_h1** He ain't old. He ain't moved out.  
> **en_h3** Get the flat, Pam. Rent includes incense and a man to roll it.  

#### `seg_01M8YWPPH6G1PEH8GJTPRKYVB8` · skit · `dialogue`

`booth_banter` · `aux-cord-control/would_you_rather` → `adult_life` · `bedroom-shuffle-betrayal/would_you_rather`

**Antes**

> **en_h3** Would you rather have the aux for life but only one song, or never touch it again and own the volume knob?  
> **en_h1** Knob, girl. All day.  
> **en_h3** Really? No songs at all?  
> **en_h1** You pick whatever you like. I decide did it happen.  
> **en_h3** That's properly sinister.  
> **en_h1** Your favorite part coming up.  
> **en_h3** Don't you dare.  
> **en_h1** [whispers] Volume two.  
> **en_h3** Right, I'll take my one song. It's «Happy Birthday», and every time you touch that knob, forty strangers turn round and look at you.  

**Después**

> **en_h3** Would you rather the sex playlist jumps to a funeral home advert, or to your own voice note?  
> **en_h1** What the note say?  
> **en_h3** You, rehearsing. «Hey girl. Hey, girl. Heeey.»  
> **en_h1** Ad. Gimme the ad.  
> **en_h3** «Pre-plan your final resting place.»  
> **en_h1** At the worst possible time.  
> **en_h3** At the best. She pulls the duvet up and starts asking about prices.  
> **en_h1** Aight, the note, then.  
> **en_h3** Take three's you asking yourself if she's out your league.  
> **en_h1** And what I say back?  
> **en_h3** «Absolutely, nephew.» She heard it and agreed.  

### `beach-speaker-war` (2)

#### `seg_01M8X3S3BP8ECWSR3JGF15E5GX` · riff · `bit`

`music_talk` · `speaker-at-the-beach/hot_take` → `music_talk` · `crowd-sings-louder/mock_news`

**Antes**

> **en_h3** Controversial, but bring the speaker. Headphones at the beach are selfish. I want to hear what everyone's going through. The man next to us played break-up songs for three solid hours, and by sunset nine strangers had their arms round him. Somebody was doing his sun cream. [pause] It was me. He's coming to mine for Easter.

**Después**

> **en_h3** Late news from a gig in Brixton. A woman who only knows the chorus invented verse two, quite a filthy one. Her row picked it up. By the bridge, five thousand people were singing about her ex's stamina in three-part harmony, and the singer stopped to write it down. [pause] If it charts, she wants half, and her ex wants a word. A short one. Like him.

#### `seg_01M8YV8W6M0KQK30VB2YED2FXT` · fake_ad · `dialogue`

`music_talk` · `speaker-at-the-beach/call_in` → `music_talk` · `worst-food-before-a-concert/fake_ad`

**Antes**

> **en_h1** Two speakers, one towel, and Dee from Santa Cruz in the middle. So we selling Beach Blender. Mixes both neighbors into one song.  
> **en_h3** What's on either side?  
> **en_h1** Mariachi on the left. Drum and bass on the right.  
> **en_h3** That's a crime.  
> **en_h1** She switched it on. Both families got up dancing.  
> **en_h3** Oh, lovely, so there's peace.  
> **en_h1** Nah. Now they fighting over who wrote it.  
> **en_h3** And Dee's quietly registered it in her own name.  

**Después**

> **en_h1** Going to a show? Put down that gas station sushi. Try Pit Safe.  
> **en_h3** Which is?  
> **en_h1** One certified cracker. Sits real still in you.  
> **en_h3** Any extras?  
> **en_h1** Premium cracker saves your spot when the sushi gets you anyway.  
> **en_h3** In the portaloo queue?  
> **en_h1** Cracker got patience.  
> **en_h3** Fine print.  
> **en_h1** Cracker may catch feelings for the headliner.  
> **en_h3** [pause] It's gone backstage. It's on the rider now, being dipped in hummus by a bassist.  

### `can-only-hum` (2)

#### `seg_01M8YBXVFYEZD93FD0FRPE37C2` · fake_ad · `bit`

`music_talk` · `misheard-lyrics/call_in` → `music_talk` · `sample-surprise/mock_news`

**Antes**

> **en_h1** Terrence in Tacoma say he been singing "hold me closer, Tony Danza" since high school. Brother, we selling Lyric Lock-In. We teach your version to the whole family till it's official. Terrence bought deluxe. Every cousin sing it his way. And now I'm at the cookout saying "tiny dancer," and they all looking at me like I need help.

**Después**

> **en_h1** Newsflash. Man in Fontana found out the beat he been making love to for a whole year samples a song off a mattress store commercial. His girl knew. Never said nothing. Now every time it drop, she whisper «zero percent financing». Man can't perform without a coupon. [pause] Mattress store sent him a loyalty card.

#### `seg_01M8YWPPH09MFMNJ07CRCW5X2K` · riff · `bit`

`music_talk` · `misheard-lyrics/ranking` → `music_talk` · `one-hit-wonders/confession`

**Antes**

> **en_h1** Lyrics I had wrong, ranked. Three, «Lorraine is gone». I felt bad for Lorraine for years. Two, «there's a bathroom on the right», off Creedence. Useful. And number one, Pat Benatar, «hit me with your pet shark». I got so fond of it, cuz, I bought one. Little bitty dude. Ain't hit me once. I'm starting to take it personal.

**Después**

> **en_h1** I'ma come clean. I been a one hit wonder in the bedroom since twenty sixteen. One move. Went platinum that summer. Every lady since, same move, same order, and I hum the intro. Last one said, «Is that the Macarena?» I said it's got hand motions. [pause] She did 'em with me, nephew. All four. That's wife behavior.

### `captain-blue-shell` (2)

#### `seg_01M8X340YT2R6TDKVPA3Y6V363` · exchange · `dialogue`

`anime_games` · `mario-kart-blue-shell/confession` → `anime_games` · `smash-bros-friendships/confession`

**Antes**

> **en_h2** I stay in last place on purpose.  
> **en_h1** In Mario Kart?  
> **en_h2** Everything.  
> **en_h1** Now why would you do that, nephew?  
> **en_h2** First place gets the blue shell.  
> **en_h1** Man, that's your whole life philosophy?  
> **en_h2** Never been hit.  
> **en_h1** Never been promoted neither.  
> **en_h2** Safest man alive.  

**Después**

> **en_h2** Tell 'em why she left.  
> **en_h1** I unplugged the console. Two a.m. Surge protection.  
> **en_h2** You was losing.  
> **en_h1** She picked the pink one. Swallowed my whole man and came out wearing his hat.  
> **en_h2** Kirby.  
> **en_h1** That's identity theft. I had to protect the family.  
> **en_h2** She slept at her sister's.  
> **en_h1** With both controllers. I'm single and I can't even practice.  

#### `seg_01M8ZC8VV0DND32H6A91NMDB82` · exchange · `dialogue`

`anime_games` · `mario-kart-blue-shell/hot_take` → `anime_games` · `animal-crossing-loans/hot_take`

**Antes**

> **en_h1** The blue shell is the fairest thing ever built.  
> **en_h3** It hit me on the last bend of the last lap.  
> **en_h1** 'Cause you was winning.  
> **en_h3** I was winning politely.  
> **en_h1** Shell ain't got manners.  
> **en_h3** Back home we'd at least make it queue behind second place.  
> **en_h1** Then second place get it.  
> **en_h3** Yes. That's you.  
> **en_h1** Hot take withdrawn.  

**Después**

> **en_h1** Hot take. Tom Nook is the best sugar daddy in gaming.  
> **en_h3** He's a raccoon with a mortgage book.  
> **en_h1** Man buy you a house, no interest, never hit you up at night.  
> **en_h3** He also never lets you finish paying.  
> **en_h1** That's commitment.  
> **en_h3** Eurgh. You'd move in with him.  
> **en_h1** Already did. Upstairs, basement, side room.  
> **en_h3** And what's he asking for in return?  
> **en_h1** Just a few peaches.  
> **en_h3** Is that what we're calling them? In front of the nephews?  

### `cold-fries` (2)

#### `seg_01M8YV8W82JVAV3QZAQBPVV2PP` · exchange · `dialogue`

`food_travel` · `cold-delivery-fries/mock_news` → `adult_life` · `jealous-of-the-seat-memory/roast`

**Antes**

> **en_h3** Extraordinary scenes in Dayton, where a man has received delivery fries that are actually hot.  
> **en_h2** Impossible.  
> **en_h3** And crisp. Experts are baffled. Neighbours have gathered.  
> **en_h2** He eating.  
> **en_h3** Not yet. He's frightened of them.  
> **en_h2** Update.  
> **en_h3** He's left them on the step for forty minutes.  
> **en_h2** Why.  
> **en_h3** [pause] Says now they feel like his.  

**Después**

> **en_h3** Your car's got a seat setting you won't explain.  
> **en_h2** Which.  
> **en_h3** Number two. Fully reclined, heater on, massage.  
> **en_h2** That's for backs.  
> **en_h3** Whose back? You're one. I'm not two.  
> **en_h2** ...  
> **en_h3** I pressed it. Your slow playlist came on and the window dropped an inch.  
> **en_h2** Air.  
> **en_h3** I'm not jealous, I'm measuring. She's about five foot two.  
> **en_h2** Five three.  
> **en_h3** Five three. Didn't even hesitate. I'm pressing three.  
> **en_h2** Don't press three.  
> **en_h3** There's a three?  

#### `seg_01M8YX0ET1YWJZ0A5DV3S6G2B5` · riff · `bit`

`food_travel` · `cold-delivery-fries/nostalgia` → `adult_life` · `gym-shorts-rip-on-camera/nostalgia`

**Antes**

> **en_h2** Twenty twelve. One delivery fry slid under the couch. Cold. Soft. Moved last week. Lifted the couch. Still there. Same shape. Same bend. Everybody else changed. Not him. Put him in the car. Buckled him in.

**Después**

> **en_h2** Oh-sixteen. Filmed my first squat. Shorts split on rep one. Didn't know. Posted it. «Form check.» Eight thousand comments. Nobody checked form. One trainer slid in. «Depth is good.» Another lady slid in. Different reasons. We dated a year. [pause] Anniversary, she bought me the same shorts. Pre-ripped.

### `failed-diet` (2)

#### `seg_01M8YAYCZ511N3P872F69AQPKV` · skit · `dialogue`

`booth_banter` · `diet-day-pizza/hot_take` → `adult_life` · `edible-movie-plot/mock_news`

**Antes**

> **en_h1** Hot take. A diet should start right after the pizza. Respect the timing.  
> **en_h2** Started noon.  
> **en_h1** Pizza pulled up at twelve oh two.  
> **en_h2** Technically before.  
> **en_h1** Before what, nephew?  
> **en_h2** Lunch.  
> **en_h1** You a doctor now?  
> **en_h2** Asked one.  
> **en_h1** Which doctor?  
> **en_h2** Delivery guy. Premed. Says carbs don't count in the box.  
> **en_h1** Did he sign anything?  
> **en_h2** Receipt.  

**Después**

> **en_h1** Breaking from a living room. Gummy hit fifty minutes into a thriller.  
> **en_h2** Roommate went for popcorn.  
> **en_h1** Came back to a whiteboard.  
> **en_h2** Theory.  
> **en_h1** The coat on the chair is the killer. It's been watching the whole movie.  
> **en_h2** That's my coat.  
> **en_h1** So you admit it.  
> **en_h2** I'm in the movie?  
> **en_h1** You're in the chair.  
> **en_h2** [pause] Then why's your man feeding it popcorn.  
> **en_h1** Developing. He's asking the coat for a lawyer.  

#### `seg_01M8YV2TQS0R0E86EPNCGTX5AT` · call_in · `bit`

`booth_banter` · `diet-day-pizza/ranking` → `adult_life` · `condoms-in-the-corner-shop/call_in`

**Antes**

> **en_h3** Superb defence work from Ohio, where Hollie started a diet and the office ordered pizza. She's ranked her methods. Third, sitting on her hands. Second, crunching celery right at them. And first, she told everyone the pizza was made to a British recipe, and the whole floor backed away. Hollie, that's our national reputation you're spending. Oh, go on, then. It's not busy.

**Después**

> **en_h3** Voice note from Ana in Slough. Her local chemist knows the whole family, so she drove two towns over for condoms. Same chemist. He does Saturdays there. He bags the box, pops in a free sachet for cystitis and says, «Just in case, darling, that's a big pack.» [pause] Ana says it's the most thoughtful thing a man's done for her sex life since uni.

### `family-dance-uncle` (2)

#### `seg_01M8Y9RVXT5HFFGJES76GZHD73` · call_in · `dialogue`

`everyday` · `wedding-dance-floor-uncle/ranking` → `adult_life` · `dating-app-radius-at-work/call_in`

**Antes**

> **en_h1** Shondra in Dallas ranked her uncle's wedding moves. Number three, the knee slide.  
> **en_h2** Classic.  
> **en_h1** Number two, the worm, straight across the bride's train.  
> **en_h2** Whoa.  
> **en_h1** Number one, he snatched the cousin who was filming and dipped him.  
> **en_h2** Who filmed.  
> **en_h1** Groom had to. Nobody else free.  
> **en_h2** Vows.  
> **en_h1** On hold. Groom say the footage too good to stop.  
> **en_h2** Bride.  
> **en_h1** She got tired of waiting, nephew. She doing the worm.  

**Después**

> **en_h1** Line two, Andre in Sacramento.  
> **en_h2** Talk.  
> **en_h1** Coworker said she can't cover his Friday. Too busy.  
> **en_h2** Mm.  
> **en_h1** On his break Andre drops the dating app radius to one mile.  
> **en_h2** Uh oh.  
> **en_h1** There she go. Thirty feet away. «Free Friday, looking for something fun.»  
> **en_h2** Cold.  
> **en_h1** He swiped right just to bring it up. She matched.  
> **en_h2** So who's covering Friday?  
> **en_h1** [pause] The manager. Both of 'em called out sick.  

#### `seg_01M8YB34Q9TZMPEYTN52BACWRE` · call_in · `dialogue`

`everyday` · `wedding-dance-floor-uncle/mock_news` → `adult_life` · `confession-secret-storage-unit/call_in`

**Antes**

> **en_h3** Gemma in Manchester says her uncle owns the wedding floor, and her cousin's now filming him with a drone.  
> **en_h2** Upgrade.  
> **en_h3** So the uncle's started choreographing for the sky.  
> **en_h2** Floor work.  
> **en_h3** Eight solid minutes flat on his back doing a snow angel.  
> **en_h2** Bride.  
> **en_h3** Stood over him in the dress, while he waves past her at the drone.  
> **en_h2** Battery.  
> **en_h3** It died. He's asked for a second take, so they're doing the vows again.  

**Después**

> **en_h3** Joanne in Croydon's rung about her boyfriend.  
> **en_h2** Mm.  
> **en_h3** They've been rowing about storage. Turns out he's paying for a locker.  
> **en_h2** What's in it.  
> **en_h3** Three boxes and an armchair with one arm.  
> **en_h2** Good chair?  
> **en_h3** He says it's where the best night of his life happened. Last April.  
> **en_h2** Romantic.  
> **en_h3** They got together in twenty nineteen.  
> **en_h2** Oh.  
> **en_h3** She's taken the chair home. She wants to see who comes round asking for it.  

### `gym-machine-confusion` (2)

#### `seg_01M8X41P8S6XBAMDZWFFVSH00B` · exchange · `dialogue`

`everyday` · `first-day-at-the-gym/would_you_rather` → `adult_life` · `gummy-at-board-game-night/ranking`

**Antes**

> **en_h1** First day at the gym. Ask a stranger how the machine work, or pretend you know?  
> **en_h3** Pretend. Obviously.  
> **en_h2** Asked.  
> **en_h1** You asked, and then said «yeah» to everything the man told you.  
> **en_h2** Yeah.  
> **en_h3** So what did you do after?  
> **en_h2** Sat on it backwards.  
> **en_h1** Don't laugh. She pretended on the water fountain for three sets.  
> **en_h3** I had a really good burn going.  
> **en_h1** From the fountain?  
> **en_h3** It was the hot tap.  

**Después**

> **en_h1** Board games ranked by how bad they go with gummies. Third, Scrabble.  
> **en_h2** Word.  
> **en_h1** Second, Monopoly. Houston been banker an hour and ain't paid a soul.  
> **en_h2** Money's pink.  
> **en_h1** First is any game with a booklet.  
> **en_h3** I've explained the booklet three times. He keeps asking if he's allowed to be the dog.  
> **en_h1** Am I?  
> **en_h2** You're the dog now.  
> **en_h3** [sighs] And now the banker's under the table, feeding the little metal dog. [pause] Waiting for it to chew.  

#### `seg_01M8YX0ER5SF92XDJJX6FHTBPX` · exchange · `dialogue`

`everyday` · `first-day-at-the-gym/nostalgia` → `adult_life` · `gym-spotter-misread/nostalgia`

**Antes**

> **en_h3** My first day at a gym, I got on the running machine and couldn't find stop.  
> **en_h2** Hop.  
> **en_h3** I was too embarrassed to hop. I just kept strolling and looking busy.  
> **en_h2** How long.  
> **en_h3** Till closing. A man brought me water on his way home.  
> **en_h2** Button.  
> **en_h3** Under my own towel. The whole time.  
> **en_h2** Now.  
> **en_h3** Now I only run outside, where the floor stays where I put it.  

**Después**

> **en_h3** My first spotter was a gorgeous liar. «Last one,» he said. Seventeen times.  
> **en_h2** Believed him.  
> **en_h3** Every single one. I'd have believed anything in that vest.  
> **en_h2** Legs.  
> **en_h3** Gone. He carried me to my car.  
> **en_h2** Number.  
> **en_h3** «Last time I'll ask,» I said. He made me ask seventeen times.  
> **en_h2** Payback.  
> **en_h3** We went out. In bed I got my own back.  
> **en_h2** How.  
> **en_h3** «Last one.» He's on a protein drip, babes, and he still believes me.  

### `holding-middle-armrest` (2)

#### `seg_01M8X394WRF61TNDJEY586JGXC` · call_in · `dialogue`

`food_travel` · `middle-seat-armrest/ranking` → `adult_life` · `night-bus-sequin-commute/call_in`

**Antes**

> **en_h2** Ben in Newark ranked his flight. Three, window guy snoring. Two, aisle guy with tuna.  
> **en_h3** And number one?  
> **en_h2** Dude who takes both armrests.  
> **en_h3** Hang on. The middle seat gets both. It's the only thing the middle gets.  
> **en_h2** Ben says thanks.  
> **en_h3** So who took them?  
> **en_h2** Aisle dude. Reaching across Ben to get the window dude's.  
> **en_h3** So Ben was just being hugged.  
> **en_h2** Five hours.  

**Después**

> **en_h2** Caller. Shan, South London.  
> **en_h3** Go on, love.  
> **en_h2** Night bus home. Borrowed jacket. Bloke from the club's. Sheds sequins.  
> **en_h3** Oh, no.  
> **en_h2** Next morning. Same bus. Same driver.  
> **en_h3** Please say she sat somewhere else.  
> **en_h2** He picks a sequin off her seat. Says, «Rough one?»  
> **en_h3** I'd have got off and walked to Scotland.  
> **en_h2** She asked what he's staring at. He said, «My jacket.»  
> **en_h3** [pause] Shan. Babe. You pulled the night bus.  

#### `seg_01M8YBXVD5VFR882Y234F7P5P9` · exchange · `dialogue`

`food_travel` · `middle-seat-armrest/fake_ad` → `adult_life` · `houston-afterhours-parking/hot_take`

**Antes**

> **en_h2** Middle seat? Armrest Attorney.  
> **en_h1** He sit on your lap and file the paperwork.  
> **en_h2** Objection.  
> **en_h1** Window man lean in, objection. Aisle man sneeze, objection.  
> **en_h2** Premium.  
> **en_h1** Premium he settle the case. You get the front half of both armrests.  
> **en_h2** Back half?  
> **en_h1** Back half go to the lawyer.  
> **en_h2** Fee?  
> **en_h1** Your pretzels, nephew. All of 'em, and the little cookie.  

**Después**

> **en_h2** Hot take. Leaving a Houston after-hours, let the valet find your car.  
> **en_h1** I know my own whip.  
> **en_h2** You hit the key. Four cars chirped.  
> **en_h1** I'm popular.  
> **en_h2** Climbed in a minivan.  
> **en_h1** Smelled nice.  
> **en_h2** Dentist asleep in it.  
> **en_h1** Gave me a free consult.  
> **en_h2** At six a.m.  
> **en_h1** Said I been grinding my teeth. In Houston? Everybody out here grinding.  

### `holiday-sleep` (2)

#### `seg_01M8YV8W4ANJCW8915AGQWFHCX` · call_in · `dialogue`

`booth_banter` · `road-trip-first-asleep/roast` → `adult_life` · `work-trial-unpaid-shift/call_in`

**Antes**

> **en_h3** A listener wants to know who nods off first on our road trips. Him. Before the seatbelt clicks.  
> **en_h1** I rest my eyes with purpose.  
> **en_h3** Then you give directions in your sleep.  
> **en_h1** Were they any good?  
> **en_h3** «Left at the big cow.» There was a big cow.  
> **en_h1** See?  
> **en_h3** «Now ask for Dolores.»  
> **en_h1** Who's Dolores?  
> **en_h3** A woman with a spare room and a lasagne. She was expecting us.  
> **en_h1** Next trip, y'all wake me up for Dolores.  

**Después**

> **en_h3** Caller. Remy in Bristol. First unpaid trial shift at a restaurant.  
> **en_h1** How long they have him?  
> **en_h3** Eleven hours. He locked up.  
> **en_h1** By himself?  
> **en_h3** Then the manager asked him to train the new lad on the lad's trial.  
> **en_h1** Train him on what? Remy got there at lunch.  
> **en_h3** He said that. Manager said, «And look how far you've come.»  
> **en_h1** Did he get the job?  
> **en_h3** No idea. He's been running the place three weeks.  
> **en_h1** Man's the owner now.  
> **en_h3** He's just offered the actual owner a trial. Unpaid. Starts Monday.  

#### `seg_01M8YBXVDQ3P2K6GZ6NGHCYWAT` · fake_ad · `bit`

`booth_banter` · `road-trip-first-asleep/call_in` → `adult_life` · `confession-fake-alarm/fake_ad`

**Antes**

> **en_h3** Nina from Flagstaff, your boyfriend nods off on every road trip? Meet Passenger Pal, a lifelike doll who stays wide awake and says "ooh, cows." Nina's been driving with him a week. Lovely company. Only now the boyfriend's sat in the back, bolt upright, red-eyed, shouting "cows" first every time. He's not slept since Tuesday. He's determined to be her favourite.

**Después**

> **en_h3** Dreadful date? Book Exit Auntie. Fifteen minutes in, she rings in full hysterics: the boiler's exploded and the cat's eloped. If he offers to help, Premium Auntie turns up in her dressing gown and takes him home herself. Deluxe, she keeps him. [pause] We've lost nine dates this month and she's booked a couples' spa with number six.

### `karaoke-ban` (2)

#### `seg_01M8YWPPBSCXHS081MF5V19NEC` · riff · `bit`

`booth_banter` · `karaoke-ban/would_you_rather` → `adult_life` · `hangover-with-a-brunch-shift/confession`

**Antes**

> **en_h3** They gave me a choice. Banned for life from «Total Eclipse of the Heart», or I'm allowed the «turn around» bits only. I took the bits. So I sit in the corner telling strangers to turn around, very softly, and by the second chorus the whole pub's facing the wall. I've never been so obeyed.

**Después**

> **en_h3** Confession from my waitressing days. I turned up so hungover I read the specials to table six with my eyes shut. «Today we've got a smashed avocado, a smashed me, and a bellini I can't look at.» Table six clapped. Gave me twenty quid and asked where I'd been. [pause] I'd been with them. That was the table I'd lost my bra to.

#### `seg_01M8ZC8VW1QCWTM4BABC20R0NX` · skit · `dialogue`

`booth_banter` · `karaoke-ban/nostalgia` → `adult_life` · `afterparty-host-goes-to-bed/nostalgia`

**Antes**

> **en_h2** Oh-eight. First ban.  
> **en_h3** For which song?  
> **en_h2** «Low». Flo Rida.  
> **en_h3** Everyone did that one. What went wrong?  
> **en_h2** Got low.  
> **en_h3** That's the instruction.  
> **en_h2** Stayed there.  
> **en_h3** Till when?  
> **en_h2** Mop guy.  
> **en_h3** Mine was «Wannabe». Banned for life.  
> **en_h2** For.  
> **en_h3** [whispers] Doing all five of them. With the kicks.  

**Después**

> **en_h2** Oh-twelve. My afterparty. Went to bed.  
> **en_h3** At what time?  
> **en_h2** Before they got there.  
> **en_h3** You invited forty people and put your bonnet on?  
> **en_h2** Door open.  
> **en_h3** Who let them in?  
> **en_h2** Pizza man.  
> **en_h3** And when you woke up?  
> **en_h2** Strangers. Waffles.  
> **en_h3** Anyone you knew?  
> **en_h2** One. My dad. Shirtless.  
> **en_h3** Your dad stayed? Is he single, or have I got to ask quietly?  

### `karaoke-duet-feud` (2)

#### `seg_01M8X3S3DSG2SQ8EH5Q7T101PQ` · call_in · `bit`

`music_talk` · `karaoke-friendship-enders/nostalgia` → `music_talk` · `wedding-playlist-politics/call_in`

**Antes**

> **en_h3** Keisha in Sacramento sent this. Back at college she and her best friend split «Bohemian Rhapsody» between them. Keisha was given «Galileo». Only «Galileo». Her friend took the ballad, the rock bit, everything. That's fourteen years ago. Keisha still won't say the word. [pause] Her little boy's doing a school project on astronomers, and she's told him to pick another one.

**Después**

> **en_h3** Voice note from Dev in Croydon. He says the aunties at his cousin's wedding demanded the same slow jam five times, and by the fifth, Auntie Reena had the DJ pinned to the cake table. Dev tried to cut in. She said it's her night. He said it's the bride's night. [pause] She said the bride had her go on Friday. Dev, I'm so sorry. And could you send the DJ's number? For research.

#### `seg_01M8YA944NFAQ1KGWEJX01PQ24` · exchange · `dialogue`

`music_talk` · `karaoke-friendship-enders/call_in` → `music_talk` · `one-hit-wonders/would_you_rather`

**Antes**

> **en_h2** Caller. Devon, Sacramento. Friend picked «Bohemian Rhapsody».  
> **en_h3** Ambitious. And what was Devon's job?  
> **en_h2** Gong.  
> **en_h3** The one hit at the very end?  
> **en_h1** So the man just standing there?  
> **en_h2** Six minutes. Holding the stick.  
> **en_h3** Please tell me he got it right.  
> **en_h2** Early.  
> **en_h1** Uh oh. That's the end of the friendship.  
> **en_h3** Devon, are you two even speaking?  
> **en_h2** Rematch Friday.  
> **en_h1** What you doing different, Devon?  
> **en_h2** [pause] Own gong.  

**Después**

> **en_h2** Rather. Rich one hit wonder. Or broke and underground.  
> **en_h1** Rich. Macarena rich.  
> **en_h3** You'd do the arms at your own funeral.  
> **en_h1** Catered funeral.  
> **en_h2** I'd do «Mambo Number Five».  
> **en_h3** A song that's a list of women.  
> **en_h2** Updated yearly.  
> **en_h1** Man gonna need a longer song.  
> **en_h3** I'd stay underground. Dignity.  
> **en_h1** You got four flatmates and a mould problem.  
> **en_h3** [sighs] Fine. Rich. [pause] I've been rehearsing the Macarena naked since June, just in case.  

### `losing-password` (2)

#### `seg_01M8X3MMXHKB1XE3EWW80KTEV1` · skit · `dialogue`

`everyday` · `new-password-rules/hot_take` → `adult_life` · `sex-toy-delivery-mazes/mock_news`

**Antes**

> **en_h3** Hot take. Password rules are the only thing keeping people humble.  
> **en_h1** My phone say my password too weak. Girl, my password is my grandma.  
> **en_h3** Needs a capital and a symbol.  
> **en_h1** Capital G. Exclamation point, 'cause she yell.  
> **en_h3** And a number.  
> **en_h1** Her age.  
> **en_h3** It also can't be any of your last ten.  
> **en_h1** Uh oh. I done ran through every grandma in the family.  
> **en_h3** So what did you do?  
> **en_h1** Started calling the lady next door Meemaw. She thrilled.  

**Después**

> **en_h3** Breaking news from a block of flats in Hackney. A parcel for flat twelve has landed at flat two.  
> **en_h1** What's in it, cuz?  
> **en_h3** Something rechargeable. Very discreet box. It's humming.  
> **en_h1** Oh, nah. They shipped it with batteries.  
> **en_h3** The building chat has opened an inquiry. Flat nine says it isn't his, then asks what colour.  
> **en_h1** A witness with preferences.  
> **en_h3** Flat six posted a photo of hers to rule herself out.  
> **en_h1** Respect the transparency.  
> **en_h3** The lady on the ground floor's claimed it. Third one this year. Flat nine can have the old one.  

#### `seg_01M8Y9RW2EE315BHBJW7GRZXVF` · exchange · `dialogue`

`everyday` · `new-password-rules/fake_ad` → `adult_life` · `employee-discount-paycheck/hot_take`

**Antes**

> **en_h1** Computer won't take your password? Hire my man Pete.  
> **en_h3** What does Pete do?  
> **en_h1** He changed his legal name to one that pass. Capital P, exclamation point, seven. You just type him.  
> **en_h3** His poor mother.  
> **en_h1** She call him Seven.  
> **en_h3** And what happens in ninety days?  
> **en_h1** Gotta change it.  
> **en_h3** To anything he likes?  
> **en_h1** Can't be none of his last ten.  
> **en_h3** So who is he this week?  
> **en_h1** [pause] He don't know. He locked out his own house.  

**Después**

> **en_h1** Hot take. Working somewhere for the discount is a raise.  
> **en_h3** You spend your entire wage there.  
> **en_h1** At thirty percent off. That's profit.  
> **en_h3** You work at an adult shop.  
> **en_h1** Wellness retail.  
> **en_h3** You own eleven massagers.  
> **en_h1** Man got a lot of neck.  
> **en_h3** Your manager's made you employee of the month.  
> **en_h1** See that?  
> **en_h3** And customer of the year. You owe her four hundred quid.  

### `movie-family` (2)

#### `seg_01M8YA9448FDH2A5SAJRSB7XSA` · exchange · `dialogue`

`cinema_tv` · `fast-and-furious-family/ranking` → `cinema_tv` · `godfather-offer/call_in`

**Antes**

> **en_h1** Ranking problems Dom Toretto solve with a car. Number three, a leaky faucet.  
> **en_h2** Drift it.  
> **en_h1** Number two, his taxes.  
> **en_h2** Nitrous.  
> **en_h1** And number one, outer space. They already drove up there in part nine.  
> **en_h2** Rocket car.  
> **en_h1** So what's left he can't do with a car, nephew?  
> **en_h2** Parallel park.  
> **en_h1** Man been to space.  
> **en_h2** Never filmed one.  
> **en_h1** Hold up. All them movies. We ain't never seen it.  

**Después**

> **en_h1** Nia in Compton's on the line. Says she made her man an offer he can't refuse.  
> **en_h2** For what.  
> **en_h1** The last tostón.  
> **en_h2** Mm.  
> **en_h1** Take it and sleep on the couch. Leave it and sleep upstairs.  
> **en_h2** Strong offer.  
> **en_h1** He ate it. Slow. Looking right at her.  
> **en_h2** Couch.  
> **en_h1** Couch got the big TV and the heating pad.  
> **en_h2** Bad offer.  
> **en_h1** Now it's one in the morning and Nia's down there asking him to scoot over.  

#### `seg_01M8ZC8VQ7HTN9DZMQWAX2N7K5` · skit · `dialogue`

`cinema_tv` · `fast-and-furious-family/confession` → `cinema_tv` · `pixar-made-me-cry/confession`

**Antes**

> **en_h3** Confession. Since those «Fast & Furious» films, I grip the wheel and whisper «one last job».  
> **en_h2** What job.  
> **en_h3** Collecting my mum's parcel.  
> **en_h2** Intense.  
> **en_h3** I've got driving gloves. I stare at the depot for a full minute first.  
> **en_h2** Worse here.  
> **en_h3** It can't be.  
> **en_h2** Drive-through. Made a toast. «Family.»  
> **en_h3** To the lad on the speaker?  
> **en_h2** Whole queue.  
> **en_h3** [sighs] And did they laugh at you?  
> **en_h2** Car three's coming Thanksgiving.  

**Después**

> **en_h3** Confession. I put «Up» on during a hookup to look like I've got depth.  
> **en_h2** Bold.  
> **en_h3** Thought we'd be busy by minute three.  
> **en_h2** First ten minutes.  
> **en_h3** He was holding me, sobbing, trousers round one ankle.  
> **en_h2** Mood.  
> **en_h3** Gone. Then he rang his nan.  
> **en_h2** Like that?  
> **en_h3** Video call.  
> **en_h2** Whoa.  
> **en_h3** [pause] She said pull your trousers up, then asked me what happens to the old man.  

### `movie-titanic-door` (2)

#### `seg_01M8X41PBFGHZ04EWQPNDRA7MJ` · exchange · `dialogue`

`cinema_tv` · `titanic-door/confession` → `cinema_tv` · `matrix-pills/ranking`

**Antes**

> **en_h2** Confession. I'd keep the whole door.  
> **en_h1** Jack your man, and you ain't gonna scoot?  
> **en_h2** Starfish.  
> **en_h1** That's cold.  
> **en_h2** Water is.  
> **en_h1** You did that on the couch Sunday.  
> **en_h2** Starfish.  
> **en_h1** I watched that whole three-hour movie from the floor.  
> **en_h2** Gave you a blanket.  
> **en_h1** You dropped it on my face.  
> **en_h2** Rose never offered.  

**Después**

> **en_h2** Pills, ranked. Second, red. First, blue.  
> **en_h1** Blue just wakes you up in your bed.  
> **en_h2** Safe.  
> **en_h1** Whose bed, though?  
> **en_h2** Don't know.  
> **en_h1** Then you need the red one. Red shows the truth.  
> **en_h2** Truth is you're in her bed and your car's on a tow truck.  
> **en_h1** Yeah?  
> **en_h2** Her ex is driving it.  
> **en_h1** [pause] Blue. Gimme the whole bottle and shut them blinds.  

#### `seg_01M8X248YJEG3Z7HCQJ3TTB6MB` · fake_ad · `dialogue`

`cinema_tv` · `titanic-door/call_in` → `cinema_tv` · `jaws-two-notes/fake_ad`

**Antes**

> **en_h2** Ship going down? Big Door. It floats. Seats two. Cupholders.  
> **en_h1** Finally. Jack coulda made it. That's all I ever asked for.  
> **en_h2** Customer review. Brianna, Tampa. «Plenty of room. My man got right on.»  
> **en_h1** See, that's love.  
> **en_h2** «Then he called his boys. Four dudes, a cooler and a speaker. I'm in the water.»  
> **en_h1** [pause] Man. Now I see why Rose didn't scoot over.  

**Después**

> **en_h2** Ex nearby? Get Shark Buzz. Underwear. Plays the two notes.  
> **en_h1** When?  
> **en_h2** He gets within fifty feet. Dun dun.  
> **en_h1** From the drawers?  
> **en_h2** Premium speeds up.  
> **en_h1** What if you like it when he get close?  
> **en_h2** Deluxe.  
> **en_h1** What deluxe do?  
> **en_h2** Just goes fast. No warning. Whole bar knows.  
> **en_h1** Fine print.  
> **en_h2** Battery dies, you're back together. Dun.  

### `naruto-late` (2)

#### `seg_01M8YAYCYZVB2JV5HVBS9MG0XC` · call_in · `dialogue`

`anime_games` · `naruto-run-when-late/mock_news` → `anime_games` · `street-fighter-button-mashing/call_in`

**Antes**

> **en_h1** This just in. Naruto run now officially acceptable in three places.  
> **en_h3** One, the sprint for the bus. Two, an airport travelator.  
> **en_h2** Three.  
> **en_h3** Three, the corridor to the loo after a very long film.  
> **en_h1** Experts say it's real aerodynamic with a large drink behind you.  
> **en_h3** Update. A fourth location's been requested.  
> **en_h2** Where.  
> **en_h3** [sighs] The walk back from the mic, after I've said something embarrassing.  
> **en_h1** Approved. Unanimous. We seen you go.  

**Después**

> **en_h1** Caller. Paulie in Reno. Lost a Street Fighter set to his date.  
> **en_h2** She mash?  
> **en_h1** Every button. Eyes closed.  
> **en_h3** And she won?  
> **en_h1** Twelve straight. Calls it skill.  
> **en_h2** Cold.  
> **en_h3** What was the bet?  
> **en_h1** Winner picks the bedroom playlist.  
> **en_h3** Oh, don't.  
> **en_h1** Character select music. On loop.  
> **en_h2** How long.  
> **en_h1** All night. When things peak she yells «Perfect!»  
> **en_h3** [pause] And now he can't hear «Fight!» at work without taking his socks off.  

#### `seg_01M8WYZTN9AV1B0FC0M1VX51AF` · exchange · `dialogue`

`anime_games` · `naruto-run-when-late/roast` → `anime_games` · `vegeta-energy/roast`

**Antes**

> **en_h1** Real talk. She was late this morning. I saw her coming across the parking lot doing the Naruto run.  
> **en_h3** I was not. I was… carrying something.  
> **en_h1** Arms straight back. Head down. Like a ninja late for the bus.  
> **en_h3** It's aerodynamic, actually.  
> **en_h1** You were holding a croissant.  
> **en_h3** And it arrived perfectly safe. Which is more than your knees would.  

**Después**

> **en_h1** Real talk. She got turned down by a man Saturday and went full Vegeta.  
> **en_h3** I was testing him.  
> **en_h1** Arms folded. In the rain. «You have no idea what you passed on.»  
> **en_h3** He hadn't.  
> **en_h1** Powered up in the taxi line.  
> **en_h3** I did a small scream, honestly.  
> **en_h1** Driver canceled. Then you texted the man «this ain't even my final form».  
> **en_h3** And what did he say?  
> **en_h1** Asked to see it.  
> **en_h3** Well, he has. Twice. It's mainly a thong and a dressing gown.  

### `pic-traffic-captcha` (2)

#### `seg_01M8YVX9V5PNG5JHSTK4BJB0V1` · exchange · `dialogue`

`tech_internet` · `captcha-traffic-lights/roast` → `tech_internet` · `read-receipts/hot_take`

**Antes**

> **en_h1** You was clicking traffic lights for eleven minutes yesterday.  
> **en_h2** Hard ones.  
> **en_h1** Then it asked you for buses.  
> **en_h2** Blurry.  
> **en_h1** Then bicycles.  
> **en_h2** Tiny.  
> **en_h1** Then it quit asking, nephew. Popped up and said «you know what, just go on in».  
> **en_h2** Trust.  
> **en_h1** That's pity. First time a computer ever let a man in 'cause he looked tired.  
> **en_h2** [pause] Still in.  

**Después**

> **en_h1** Hot take. Read receipts should work in the bedroom.  
> **en_h2** Explain.  
> **en_h1** Little blue check when somebody actually heard you.  
> **en_h2** «Slower.»  
> **en_h1** Delivered. Not read.  
> **en_h2** ...  
> **en_h1** Nephew, you been left on read by your own girl.  
> **en_h2** Seen it.  
> **en_h1** And?  
> **en_h2** She typing.  
> **en_h1** Right now? In bed?  
> **en_h2** Three dots. Since Easter.  

#### `seg_01M8X2491SVQMWRJ46NKG9306J` · riff · `bit`

`tech_internet` · `captcha-traffic-lights/hot_take` → `tech_internet` · `terms-and-conditions/hot_take`

**Antes**

> **en_h1** I'm calling it. The robots already won. Computer asked me to prove I'm human by finding traffic lights. Is the pole part of the light? That little yellow corner? Failed six times. Seventh time I let my smart fridge do it. First try, man. [pause] Now the fridge done changed my password and we ain't speaking.

**Después**

> **en_h1** I'm calling it. Hookups need terms and conditions. Who's staying, who's cooking, what happens to the hoodie. Handed mine over Friday, thirty pages. She scrolled to the bottom in one second and hit accept. So I read her clause twenty-eight out loud. [pause] Man gets the left side of the bed and helps her mama move. I wrote it drunk. Mama got a piano.

### `secret-santa-candle` (2)

#### `seg_01M8X3S3D92S871AQC7XMMKWES` · skit · `dialogue`

`everyday` · `secret-santa-candle/call_in` → `adult_life` · `high-at-self-checkout/roast`

**Antes**

> **en_h1** Got a call from Dee in Akron. Third Secret Santa in a row, she get a candle.  
> **en_h2** Rough.  
> **en_h1** So she brought all three to the office party and lit 'em at once.  
> **en_h2** Warm.  
> **en_h1** Fire marshal showed up. Say it's the best smelling building he ever had to clear.  
> **en_h2** What'd she give?  
> **en_h1** That's why she calling. She had a name to buy for, too.  
> **en_h2** Don't.  
> **en_h1** Candle.  
> **en_h2** Dee.  

**Después**

> **en_h1** My boy walked into that self-checkout so high.  
> **en_h2** Allegedly.  
> **en_h1** Machine said «please remove the item.» This man took off his hat.  
> **en_h2** Felt right.  
> **en_h1** Then it said «unexpected item in the bagging area.»  
> **en_h2** Was me.  
> **en_h1** He climbed down off the bagging area and apologized to it.  
> **en_h2** Long talk.  
> **en_h1** He tipped it.  
> **en_h2** Twenty percent.  
> **en_h1** Nephew, it's a scale.  
> **en_h2** [pause] A scale that listens.  

#### `seg_01M8YV8W59992KPX8R3SKJ1G42` · exchange · `dialogue`

`everyday` · `secret-santa-candle/confession` → `adult_life` · `confession-fake-alarm/confession`

**Antes**

> **en_h2** Gotta own up. Regifted your candle.  
> **en_h3** The fig one? I spent a whole lunch choosing that.  
> **en_h2** Did you.  
> **en_h3** No. Somebody gave it me.  
> **en_h2** Me.  
> **en_h3** When?  
> **en_h2** Twenty twenty-three.  
> **en_h3** So it's just been going back and forth for three years?  
> **en_h2** Never lit.  
> **en_h3** Right, nobody strike a match. [whispers] It's yours again on the eighteenth. Act surprised.  

**Después**

> **en_h2** Confession. Had my boy call mid date. Fake emergency.  
> **en_h3** Classic.  
> **en_h2** «Your car got towed.»  
> **en_h3** Smooth.  
> **en_h2** Date said, «I'll drive you.»  
> **en_h3** To a tow lot, for a car that's outside.  
> **en_h2** So I had it towed.  
> **en_h3** You what?  
> **en_h2** Called a real truck. Two hundred dollars. Rode with it.  
> **en_h3** And her?  
> **en_h2** Loved the tow driver.  
> **en_h3** [pause] You paid two hundred quid to set her up.  
> **en_h2** I'm in the wedding.  

### `too-many-alarms` (2)

#### `seg_01M8YB34TMBZ5J8EB0JXZRH9PB` · fake_ad · `bit`

`everyday` · `seven-alarms/hot_take` → `adult_life` · `fake-rental-viewing/fake_ad`

**Antes**

> **en_h2** Seven alarms. Waste. Hired a rooster. One bird. Five a.m. He screams. I snooze him. He waits. Nine minutes. Screams. Snooze. Day four. He looks tired. Day six. Rooster's on the pillow. Eye mask. Day eight. I'm up at five, making breakfast. He says five more minutes.

**Después**

> **en_h2** Cheap apartment. Wanna see it. Viewing fee, forty dollars. Premium listing. Photos got a furniture catalog stamp. Kitchen, page nine. Bedroom, page twelve, bed's on sale. Deluxe, agent walks you to a real house and yells you the tour through the fence. Fine print. A man comes out. [pause] He wants a viewing fee too.

#### `seg_01M8YWPPG36YTPP55GSQ08Q32H` · exchange · `dialogue`

`everyday` · `seven-alarms/fake_ad` → `adult_life` · `hangover-with-a-brunch-shift/nostalgia`

**Antes**

> **en_h2** «Oh. Again. Okay.»  
> **en_h1** That's Soft Sigh, the alarm that don't ring. It just get disappointed.  
> **en_h2** Alarm two.  
> **en_h1** He say, «No, it's fine. I'll wait.»  
> **en_h2** Seven.  
> **en_h1** Packing a tiny suitcase.  
> **en_h2** Fine print.  
> **en_h1** You gon' start apologizing to your clock in your sleep.  
> **en_h2** Did.  
> **en_h1** What he say, nephew?  
> **en_h2** [pause] «We'll talk later.»  

**Después**

> **en_h2** Brunch shifts. Twenty nineteen. Came in still drunk.  
> **en_h1** Wearing what?  
> **en_h2** Last night's chain. One shoe from somebody.  
> **en_h1** You serve anybody?  
> **en_h2** Eggs. To the girl from the shoe.  
> **en_h1** Uh oh. She recognize it?  
> **en_h2** Wearing the other one.  
> **en_h1** What she order?  
> **en_h2** Her shoe. Side of dignity.  
> **en_h1** You comp it?  
> **en_h2** [pause] Manager did. Then asked for his hat back.  

### `traffic-lane` (2)

#### `seg_01M8YA945K8GNW05R3ZYXNA04D` · call_in · `bit`

`everyday` · `lane-changer-in-traffic/hot_take` → `adult_life` · `breakup-streaming-profiles/call_in`

**Antes**

> **en_h3** Jan's rung from Dallas with a theory. Lane-changers aren't rushing, they're just meeting people. She'd know. Today she swapped lanes forty times and met a lorry driver called Phil, a wedding party and a man eating cereal straight from the box. Jan, lovely theory. Only Phil's on line two, and he says you've taken his wing mirror and his heart.

**Después**

> **en_h3** Voice note from Carly in Reading. She and her ex share the streaming account on a custody schedule, weekends and bank holidays. Then she noticed he'd started a dating show on her profile. Eight series. He's rated every woman on it. [pause] Carly says she's not even upset. She just wants to know why the blonde with her old haircut got a nine, and she's under «skip intro».

#### `seg_01M8YWTX08R7N0BPDDQR4C4Y66` · exchange · `dialogue`

`everyday` · `lane-changer-in-traffic/call_in` → `adult_life` · `date-mistakes-the-valet/hot_take`

**Antes**

> **en_h3** Caller on the line weaves through all five lanes, and he insists it's saved him hours.  
> **en_h1** Ask him what he did with 'em.  
> **en_h3** He says he's put them aside.  
> **en_h1** Where?  
> **en_h3** A notebook. Four seconds here, nine there.  
> **en_h1** What's the total?  
> **en_h3** Eleven minutes since March.  
> **en_h1** That's a lot of honking for a snack break. He gon' spend it?  
> **en_h3** He's saving up. He wants one whole episode of something, all at once.  

**Después**

> **en_h3** Hot take. Never hand your keys to anyone on a first date unless they've got a name badge.  
> **en_h1** Man looked official. Black vest.  
> **en_h3** That was a waiter from next door on his break.  
> **en_h1** He took the car real smooth.  
> **en_h3** To pick up his kids.  
> **en_h1** And brought it back.  
> **en_h3** With the kids, because his sitter cancelled.  
> **en_h1** My date loved them.  
> **en_h3** You've spent dinner cutting up chicken for a six-year-old.  
> **en_h1** Cuz, she said she ain't never seen a man so ready.  
> **en_h3** And now she's off the pill. Drive those children home.  

### `wifi-relatives` (2)

#### `seg_01M8YV2TKVVRCDDW4SXMP3ME4N` · exchange · `dialogue`

`everyday` · `relatives-wifi-password/ranking` → `adult_life` · `mutual-friend-on-a-hookup/ranking`

**Antes**

> **en_h3** Relatives' wifi passwords, ranked. Third, my uncle, who's made his a riddle.  
> **en_h2** Second.  
> **en_h3** My nan, who reads hers out from memory, a different one every time.  
> **en_h1** Number one gotta be a cousin.  
> **en_h3** I'd rather not.  
> **en_h1** Go ahead, we family.  
> **en_h3** Fine. It's mine. «Please be nice to me», all one word.  
> **en_h2** Say it.  
> **en_h3** Every guest has to, out loud, at the router.  
> **en_h1** Girl, I said it Sunday. And I meant it.  

**Después**

> **en_h3** Mutual friends who ruin a hookup, ranked. Third, the one who likes both your photos, same minute.  
> **en_h1** Passive.  
> **en_h3** Second, the one who rings on speaker while you're still in the bed.  
> **en_h2** Nosy.  
> **en_h3** First, the one who set you up and wants a report.  
> **en_h1** That's a service.  
> **en_h3** You sent me a form.  
> **en_h2** Stars?  
> **en_h1** One to five. Room for comments.  
> **en_h3** You gave yourself five for matchmaking.  
> **en_h2** What'd the man get?  
> **en_h3** A four. And this one's getting blocked.  

#### `seg_01M8YWTWZG0VZW0NFBHC8F9F86` · call_in · `dialogue`

`everyday` · `relatives-wifi-password/mock_news` → `adult_life` · `sex-toy-delivery-mazes/call_in`

**Antes**

> **en_h3** Live from an auntie's kitchen, where a man has reached character thirty-eight.  
> **en_h2** Of forty.  
> **en_h3** Auntie's holding the router upside down and reading it by torchlight.  
> **en_h2** Zero or O.  
> **en_h3** The family's split. Two cousins aren't speaking.  
> **en_h2** Thirty-nine.  
> **en_h3** It's a smudge. It's been a smudge since the router arrived.  
> **en_h2** Guess.  
> **en_h3** He guessed. Wrong. It's sent him back to the start, and auntie's gone for a lie down.  

**Después**

> **en_h3** Caller. Bev in Croydon. A parcel meant for her has gone to her ex-boyfriend's new place.  
> **en_h2** Contents.  
> **en_h3** Eight inches, rechargeable, engraved.  
> **en_h2** Engraved.  
> **en_h3** With his name. Ordered it while they were together. Anniversary present, for her.  
> **en_h2** Cold.  
> **en_h3** The new girlfriend opened it and rang Bev.  
> **en_h2** Beef.  
> **en_h3** Questions. Is it to scale?  
> **en_h2** ...  
> **en_h3** Bev said it was a generous artist's impression.  
> **en_h2** Whoa.  
> **en_h3** They're getting brunch Sunday. He's not invited, and she's bringing the engraving.  

### `wrong-floor` (2)

#### `seg_01M8YBK9KEDED2HJJMMWEQ15BR` · exchange · `dialogue`

`everyday` · `elevator-small-talk/would_you_rather` → `adult_life` · `finish-line-cramp/hot_take`

**Antes**

> **en_h2** Rather. Stuck elevator. Chatty guy. Or silent guy staring.  
> **en_h1** Chatty. I love a talker. We gon' have a time.  
> **en_h2** Six hours.  
> **en_h1** By hour six we done planned a whole cookout.  
> **en_h2** Silent guy.  
> **en_h1** Silent guy creepy. He just stand there, looking.  
> **en_h2** Me.  
> **en_h1** Oh. Oh, yeah, you did do that in January.  
> **en_h2** Whole six hours.  
> **en_h1** What was you even thinking about?  
> **en_h2** Your cookout. Still waiting on the invite.  

**Después**

> **en_h2** Hot take. Cramp during sex counts as finishing.  
> **en_h1** You didn't finish. Your calf did.  
> **en_h2** Calf went hard.  
> **en_h1** You was giving directions from the floor. «Third drawer. Blue tube.»  
> **en_h2** Under the socks.  
> **en_h1** What if she grabbed the wrong tube?  
> **en_h2** She did.  
> **en_h1** Which tube, nephew.  
> **en_h2** Toothpaste.  
> **en_h1** [pause] Minty.  
> **en_h2** Straight up. Best night of my life.  

#### `seg_01M8YWPPJ5EB47HB7A151QDQD6` · exchange · `dialogue`

`everyday` · `elevator-small-talk/confession` → `adult_life` · `locker-room-towel-mixup/confession`

**Antes**

> **en_h1** Confession. When elevator talk get good, I hit every button.  
> **en_h2** Whoa.  
> **en_h1** Dude was mid-story, man. A raccoon had got in his hot tub.  
> **en_h2** Floors.  
> **en_h1** Thirty-one. He got off at twenty-nine.  
> **en_h2** Ending.  
> **en_h1** Never heard it. Been riding that elevator since Monday looking for him.  
> **en_h2** Saw him. Lobby.  
> **en_h1** Uh oh. He finish it for you?  
> **en_h2** Only tells it going up.  

**Después**

> **en_h1** Confession. Got out the gym shower and grabbed a robe off the hook.  
> **en_h2** Yours.  
> **en_h1** It had a monogram. I thought, they upgraded the membership.  
> **en_h2** Whose.  
> **en_h1** Big dude named Francois. Standing right there. Wearing nothing and a opinion.  
> **en_h2** Gave it back.  
> **en_h1** Tried. He said keep it, it's touched too much now.  
> **en_h2** Cold.  
> **en_h1** He took mine.  
> **en_h2** Yours say what.  
> **en_h1** «World's Okayest Lover». Man wore it out to the parking lot with pride.  

### `annoying-voice-assistant` (1)

#### `seg_01M8YW1MMX5J0AR5JYBXTTCGFV` · fake_ad · `bit`

`tech_internet` · `smart-speaker-misheard/call_in` → `tech_internet` · `ordered-vs-arrived/call_in`

**Antes**

> **en_h2** «Play rain.» «Playing Ray.» Ray's my neighbor. Sings. Introducing Mumble Mute. Clip it on. Talk clear. Speaker still picks Ray. Ray got a deal.

**Después**

> **en_h2** Caller. Ordered silk sheets. Cheap app. Showed up as a tarp. Blue. Crinkly. Used it anyway. Date night. Added baby oil. Slid off the bed. Through the door. Down the stairs. Landlord says nice entrance. [pause] Five stars. Reordering the king.

### `blowing-cartridge` (1)

#### `seg_01M8YVG069KN4C0XTTBZP05ERH` · exchange · `dialogue`

`anime_games` · `blowing-into-the-cartridge/nostalgia` → `anime_games` · `gta-cheat-codes/hot_take`

**Antes**

> **en_h3** I used to carry my PlayStation memory card to Jamie's house in a clean sock, like an heirloom.  
> **en_h1** Eight megabytes. That was your whole childhood.  
> **en_h3** He saved over it.  
> **en_h1** Ooh.  
> **en_h3** I haven't brought it up.  
> **en_h1** That's grown of you.  
> **en_h3** He got married in June and asked me to say a few words.  
> **en_h1** What you say?  
> **en_h3** «Jamie's a man who really knows how to start over.»  
> **en_h1** Girl, that ain't a toast. That's a lawsuit.  

**Después**

> **en_h3** Hot take. The best cheat code is one that gets you out of a booty call.  
> **en_h1** Ain't no code for that.  
> **en_h3** Up, up, left, helicopter on his balcony.  
> **en_h1** You'd take a chopper off some man's flat at six?  
> **en_h3** In my knickers, happily.  
> **en_h1** I only ever used the tank code. On repo men.  
> **en_h3** And your code for actual money?  
> **en_h1** Up, down, left, right, call cousin Ray.  
> **en_h3** [pause] Ray's blocked you, love. They patched it.  

### `grandma-restaurant` (1)

#### `seg_01M8YX0EM3PB01B22J8S5CWPKM` · skit · `dialogue`

`food_travel` · `nobody-cooks-like-grandma/hot_take` → `adult_life` · `date-at-the-usual-bar/call_in`

**Antes**

> **en_h3** My theory is your gran's cooking isn't any better. She just stands very close.  
> **en_h1** Girl, that's slander on a smothered chicken.  
> **en_h3** So I found a restaurant where the chef stands by your table.  
> **en_h1** And how was it?  
> **en_h3** Annoyingly delicious.  
> **en_h1** Then you full.  
> **en_h3** He asked, «Is that all you're having?» in a small, wounded voice.  
> **en_h1** Uh oh. How many plates?  
> **en_h3** Five. I rang work from the table. I'm still telling him it's lovely.  

**Después**

> **en_h3** Caller, Ray in Long Beach. First date at his local, and the barman says, «Two paloma, same as last night?»  
> **en_h1** Aw, man. Snitch with a shaker.  
> **en_h3** Ray swears he's never seen him in his life.  
> **en_h1** And the date?  
> **en_h3** Asks the barman how many this month.  
> **en_h1** Man gotta keep the code.  
> **en_h3** He didn't. He spun round the specials board. Seven names.  
> **en_h1** Uh oh. She mad?  
> **en_h3** Asked which one tipped best.  
> **en_h1** And what he say?  
> **en_h3** Her flatmate. So now Ray's buying the drinks and she's ringing home.  

### `jaws-signal` (1)

#### `seg_01M8X3S3FJ7GBYX15QGXSRTBAW` · skit · `dialogue`

`cinema_tv` · `jaws-two-notes/fake_ad` → `cinema_tv` · `home-alone-traps/mock_news`

**Antes**

> **en_h1** Bad news sneaking up on you? Get the Dun-Dun Detector.  
> **en_h2** Dun. Dun.  
> **en_h1** Two notes whenever trouble swimming your way.  
> **en_h2** Waiter with the check.  
> **en_h1** Dun dun.  
> **en_h2** Boss.  
> **en_h1** Dun dun dun dun.  
> **en_h2** My mom with her slipper off.  
> **en_h1** That's the whole orchestra, nephew.  
> **en_h2** Premium?  
> **en_h1** Premium come with a bigger boat.  
> **en_h2** She's got a bigger slipper.  

**Después**

> **en_h1** Breaking. A man rigged the whole apartment Home Alone style to catch whoever's eating his edibles.  
> **en_h2** Paint can.  
> **en_h1** On the door. Marbles on the stairs. Blowtorch on the knob.  
> **en_h2** Too much?  
> **en_h1** Roommate ain't even come home. Who walked in at four a.m.?  
> **en_h2** [pause] Me.  
> **en_h1** Witness took his own paint can to the face.  
> **en_h2** Was high.  
> **en_h1** On what, nephew?  
> **en_h2** Evidence.  

### `not-mute` (1)

#### `seg_01M8X3XD597EEYEWNJHSGY8HTA` · exchange · `dialogue`

`tech_internet` · `youre-on-mute/nostalgia` → `tech_internet` · `password-sharing-chain/confession`

**Antes**

> **en_h3** Remember when work calls first moved onto laptops? Smart shirt on top, pyjamas below.  
> **en_h2** Saw yours.  
> **en_h3** I stood up once, for a charger.  
> **en_h2** Little frogs.  
> **en_h3** The entire marketing department saw the frogs.  
> **en_h2** Big one on the back.  
> **en_h3** I've kept my camera off out of shame ever since.  
> **en_h2** Mic's been on.  
> **en_h3** For how long?  
> **en_h2** Since the frogs.  

**Después**

> **en_h3** Confession. I'm still on my ex's streaming password.  
> **en_h2** From when.  
> **en_h3** Two exes ago. His new girlfriend's on it now. And her mum.  
> **en_h2** Her mum.  
> **en_h3** Her mum watches very explicit things on my profile.  
> **en_h2** Report it.  
> **en_h3** Can't. Now it recommends them to me. By name.  
> **en_h2** Change the password.  
> **en_h3** Then they'd know I'm on there.  
> **en_h2** They know.  
> **en_h3** [pause] How?  
> **en_h2** Her mum made you a watchlist.  

### `overacting-voice` (1)

#### `seg_01M8YBK9J42DMNTAK8VZP64HRJ` · call_in · `dialogue`

`cinema_tv` · `telenovela-twists/confession` → `cinema_tv` · `reality-confessional/call_in`

**Antes**

> **en_h3** Carmen in Fresno confesses that whenever the bill comes, she does a telenovela zoom, leaning in and gasping.  
> **en_h2** Works.  
> **en_h3** Now the waiter does it back.  
> **en_h2** Escalating.  
> **en_h3** Last night a violinist appeared, and the manager slapped a menu.  
> **en_h2** Who paid.  
> **en_h3** Carmen says her evil twin.  
> **en_h2** She got one.  
> **en_h3** Only since the bill. The waiter's zooming in on the empty chair.  
> **en_h2** [pause] Twin ordered dessert.  

**Después**

> **en_h3** Caller. Shaz from Dagenham. She talks to her kettle like it's the confession cam.  
> **en_h2** Mm.  
> **en_h3** Dead into the spout. «I came here to find love, yeah?»  
> **en_h2** Kettle say.  
> **en_h3** Clicked off. Brutal edit.  
> **en_h2** Love with who.  
> **en_h3** Her flatmate's boyfriend. «We've just got a connection.»  
> **en_h2** Where's the flatmate.  
> **en_h3** Stood behind her. Waiting to use the kettle.  
> **en_h2** Elimination.  
> **en_h3** Recoupling, love. The flatmate's taken the kettle and left him.  

### `protein-pose` (1)

#### `seg_01M8Y9RW4DQEA1M95XXEGRSMGJ` · skit · `bit`

`pop_culture` · `the-rock-cheat-meals/mock_news` → `pop_culture` · `selfie-poses-through-time/nostalgia`

**Antes**

> **en_h1** This just in. Somebody in this booth tried a cheat day like The Rock. Pancake stack so tall a pilot asked about it. My London co-host took one bite and wrote it a apology. Me, I made it to nineteen. Then the stack started leaning. This broadcast now coming to you from underneath, y'all. It's warm. It's quiet. Somebody send butter.

**Después**

> **en_h1** Remember the duck face? Back in oh-ten I hit one so hard in the gym mirror, somebody offered to call a doctor. Held it for the whole photo. Then the light timer clicked off. Me in the dark, lips out, asking who's there. Somebody kissed me. [pause] Never found out who. I still go back at closing. Membership lapsed in twenty twelve. Love didn't.

### `terms-surprise` (1)

#### `seg_01M8YB34Q412QWJVYFG6PVKB6J` · skit · `dialogue`

`tech_internet` · `terms-and-conditions/mock_news` → `tech_internet` · `robot-vacuum-stuck/mock_news`

**Antes**

> **en_h2** News. Man read the whole terms.  
> **en_h1** Impossible. How long that take?  
> **en_h2** Nine days.  
> **en_h1** What he find?  
> **en_h2** Page two hundred. «Hi.»  
> **en_h1** Somebody wrote hi in there?  
> **en_h2** «Nobody ever gets this far.»  
> **en_h1** That's low-key lonely.  
> **en_h2** Wrote back. She's the lawyer.  
> **en_h1** Oh, they a couple now?  
> **en_h2** Wedding's June. Page two hundred one, prenup.  
> **en_h1** And he read that?  
> **en_h2** [pause] Scrolled.  

**Después**

> **en_h2** Breaking. Robot vacuum stuck under the couch since June.  
> **en_h1** It's been eating good.  
> **en_h2** Came out last night.  
> **en_h1** What it find?  
> **en_h2** Two gummies. A condom wrapper. One earring.  
> **en_h1** Whose earring?  
> **en_h2** Not the girlfriend's.  
> **en_h1** Oh, nah. Push it back under.  
> **en_h2** Too late. It dropped the earring at her feet.  
> **en_h1** Where she at now?  
> **en_h2** Following it. Taking notes.  

## Conversiones adicionales, por categoría de origen

### Desde `everyday` (45)

#### `seg_01M8YWPPM6ZVNNA0GSXW2WDSH6` · exchange · `dialogue`

`everyday` · `airport-security/ranking` → `adult_life` · `gym-shorts-rip-on-camera/would_you_rather`

**Antes**

> **en_h3** Ranking people in the security queue. Third, the man who starts undressing in the car park.  
> **en_h1** He prepared.  
> **en_h3** Second, whoever packed the laptop right at the bottom, under a ski boot.  
> **en_h1** Who got number one?  
> **en_h3** The woman who's done, shoes on, smiling, and then her bag goes back through.  
> **en_h1** Oh, nah. Why it go back?  
> **en_h3** A solid block of cheese, as long as my arm.  
> **en_h1** They take it off her?  
> **en_h3** Most of it came back. The officer turned up with crackers.  

**Después**

> **en_h3** Gym dilemma. Your leggings split in squat class, or your top stays on and your bra goes flying?  
> **en_h1** Leggings. I'll back into a wall.  
> **en_h3** The wall's a mirror.  
> **en_h1** Aight, the bra.  
> **en_h3** It lands on the instructor's microphone.  
> **en_h1** Wait, you got a bra in mind real specific.  
> **en_h3** Black. Thirty-four C. He still wears the headset with it on.  
> **en_h1** Girl, did you get it back?  
> **en_h3** [pause] I've had two classes of custody. He's fighting me for weekends.  

#### `seg_01M8YA373C669MWAW2XPTX5797` · skit · `dialogue`

`everyday` · `airport-security/roast` → `adult_life` · `high-at-self-checkout/hot_take`

**Antes**

> **en_h3** This gentleman tried to take a whole jug of lemonade through airport security.  
> **en_h1** That's family lemonade.  
> **en_h3** They only let you take the teeny bottles.  
> **en_h1** So I handled it.  
> **en_h3** You drank the entire jug at the front of the line.  
> **en_h1** Ain't wasted a drop.  
> **en_h3** Eleven minutes, with everyone behind you shouting.  
> **en_h1** They was cheering me on.  
> **en_h3** They were missing flights.  
> **en_h1** And when I finished, whole airport on they feet.  
> **en_h3** It's a queue. They were already stood up.  

**Después**

> **en_h3** Controversial. Self-checkout should refuse anyone with eyes that red.  
> **en_h1** That's profiling, girl. These is allergies.  
> **en_h3** You scanned a family bag of crisps nine times.  
> **en_h1** I was making sure.  
> **en_h3** Then you asked it for a loyalty discount.  
> **en_h1** I been loyal.  
> **en_h3** To a scale, babes. It's got your face saved.  
> **en_h1** See, that's a relationship.  
> **en_h3** It printed you a receipt that just said «go home».  

#### `seg_01M8YV8W5NK5PX0691524VG9D0` · exchange · `dialogue`

`everyday` · `delivery-driver-circles/mock_news` → `adult_life` · `dating-app-radius-at-work/mock_news`

**Antes**

> **en_h1** Breaking. A delivery driver been circling one block in Reno so long, he's a landmark now.  
> **en_h3** Locals are giving directions off him. «Left at the lad in the silver hatchback.»  
> **en_h1** Tour bus came through.  
> **en_h3** He waved. He's agreed to do two laps for them on Saturdays.  
> **en_h1** Any word from the dude still waiting on his noodles?  
> **en_h3** He tried to describe where he lives.  
> **en_h1** And?  
> **en_h3** «Just past the driver.»  

**Después**

> **en_h1** Breaking from a Reno office. A man set his dating radius to one mile and matched with every soul on the third floor.  
> **en_h3** Even accounts?  
> **en_h1** Accounts swiped first. Then HR.  
> **en_h3** Is that allowed, honestly?  
> **en_h1** HR say it's a wellness initiative.  
> **en_h3** And has he picked one?  
> **en_h1** He picked the CEO.  
> **en_h3** Oh, no. What's her bio say?  
> **en_h1** «Looking for someone who can take direction.»  
> **en_h3** He's just been made redundant by a woman who left him five stars.  

#### `seg_01M8X248YBF60TBCN36XBSSC70` · call_in · `bit`

`everyday` · `delivery-driver-circles/roast` → `adult_life` · `date-mistakes-the-valet/roast`

**Antes**

> **en_h3** My delivery driver circled the block for twenty minutes. So I went out to help. Dressing gown, one slipper, waving a tea towel like a lighthouse. Finally he rings me. I said, «Are you lost?» He said, «No, I found you ages ago.» [pause] «I've been going round till whoever that is goes back inside.»

**Después**

> **en_h3** Here is how our West Coast man impresses a date. He tossed his keys to a bloke in a red jacket. Very smooth. Bit of a wink. The bloke was her dad, dressed for his lodge dinner. [pause] Her dad kept the car. Says he'll return it when our man returns his daughter, and nobody's heard from either of them since Friday. Honestly? Dad's having the better weekend.

#### `seg_01M8Y9RW3Z6XQ8AZBQKN5ENWQW` · skit · `dialogue`

`everyday` · `elevator-small-talk/call_in` → `adult_life` · `bedroom-smart-watch/hot_take`

**Antes**

> **en_h2** Caller. Ray, Chicago. In an elevator. Talker.  
> **en_h3** Oh, Ray. What's he getting?  
> **en_h2** «Some floors, huh.»  
> **en_h3** Dreadful. Get off early.  
> **en_h2** Did. Man got off too.  
> **en_h3** Right, the stairs. Nobody chats on stairs.  
> **en_h2** Taking 'em.  
> **en_h3** Is he free? Tell me he's free.  
> **en_h2** [pause] «Some stairs, huh.»  

**Después**

> **en_h2** Hot take. Watch should count it as cardio.  
> **en_h3** Whose cardio? You lie there.  
> **en_h2** Heart rate.  
> **en_h3** Spiked once. When your food arrived.  
> **en_h2** Closed my ring.  
> **en_h3** The next morning it said, «Great stretch.»  
> **en_h2** Rude.  
> **en_h3** It texted me for a second opinion.  
> **en_h2** What you tell it.  
> **en_h3** [pause] I said I've seen more movement from a houseplant. It gave you a medal for turning up.  

#### `seg_01M8X3MMY8D1AHWGZ4FWQCHD5X` · fake_ad · `dialogue`

`everyday` · `elevator-small-talk/fake_ad` → `adult_life` · `bedroom-inflatable-mattress/fake_ad`

**Antes**

> **en_h2** Elevator too quiet? Get Floor Buddy.  
> **en_h1** And what do Floor Buddy do?  
> **en_h2** Rides with you. Says «some weather».  
> **en_h1** What if it's a nice day?  
> **en_h2** Some weather.  
> **en_h1** I'm on thirty-two. That's a long ride with this man.  
> **en_h2** Fine print. Buddy don't get off.  
> **en_h1** Oh, nah. He in my kitchen right now.  
> **en_h2** Some weather.  

**Después**

> **en_h1** Hooking up on a blowup mattress? Get Patch Daddy. He lay under the bed with a pump, working to your rhythm.  
> **en_h2** Speed settings.  
> **en_h1** Premium, he keep you level all night.  
> **en_h2** Quiet.  
> **en_h1** Mostly. He hum when it's going good.  
> **en_h2** Fine print.  
> **en_h1** If it's going bad, he stop pumping, and y'all sink to the floor in silence.  
> **en_h2** ...  
> **en_h1** [pause] Houston sank in four minutes. Patch Daddy asked for overtime anyway.  

#### `seg_01M8YBXV9FBDN8XSNPB6331WF2` · fake_ad · `dialogue`

`everyday` · `family-group-chat/nostalgia` → `adult_life` · `confession-secret-storage-unit/fake_ad`

**Antes**

> **en_h2** Remember chain messages? Forward to ten.  
> **en_h3** My auntie still believes them. So we've built Auntie Buffer.  
> **en_h2** What's in it?  
> **en_h3** Ten pretend relatives. You forward to them, and they're all terribly grateful.  
> **en_h2** Names?  
> **en_h3** Uncle Colin. Cousin Bev. A spare twin, for emergencies.  
> **en_h2** Bev reply?  
> **en_h3** Bev's started sending them back.  
> **en_h2** Whoa.  
> **en_h3** With a glittery rose. And it says if I don't forward Bev to ten people, I'll have bad luck till Easter.  
> **en_h2** Subscribe again.  

**Después**

> **en_h2** Got stuff your new girl can't see? Vault Pal. Storage with a story.  
> **en_h3** What kind of story?  
> **en_h2** We swear it's your nan's.  
> **en_h3** And the furry handcuffs?  
> **en_h2** Nan's.  
> **en_h3** The life-size cardboard cutout of his ex?  
> **en_h2** Nan loved her.  
> **en_h3** Charming. Premium?  
> **en_h2** A actual nan. Sits on the box. Cries if opened.  
> **en_h3** And what's the small print?  
> **en_h2** Nan's started bringing dates.  

#### `seg_01M8YV8W5F7GGVDJ5WVBVV1NR0` · exchange · `dialogue`

`everyday` · `family-group-chat/ranking` → `adult_life` · `breakup-streaming-profiles/roast`

**Antes**

> **en_h3** Family chat offenders. Third, the uncle who types entirely in capitals.  
> **en_h2** Second.  
> **en_h3** The cousin who sends a video at four in the morning with no explanation.  
> **en_h2** One.  
> **en_h3** Whoever leaves the group dramatically and waits to be begged back.  
> **en_h2** Seen that.  
> **en_h3** Nine days. Not a single person noticed.  
> **en_h2** Who.  
> **en_h3** [sighs] Me. Easter. I had to ring my cousin and ask to be added.  
> **en_h2** Did he.  
> **en_h3** He left me on read.  

**Después**

> **en_h3** Your ex is still on your streaming account and you haven't cut her off.  
> **en_h2** Generosity.  
> **en_h3** You made her a profile with a crown on it.  
> **en_h2** Cute icon.  
> **en_h3** You only watch what she watched. You're on season five of a wedding dress show.  
> **en_h2** Good season.  
> **en_h3** You cried at a mermaid cut.  
> **en_h2** It was wrong for her body.  
> **en_h3** Mate. She changed the password last night and you've been refreshing since two.  

#### `seg_01M8ZC8VPWNR0EJWTVKR8JQ6HJ` · exchange · `dialogue`

`everyday` · `family-party-interrogation/hot_take` → `adult_life` · `debt-reminder-with-emoji/ranking`

**Antes**

> **en_h2** Party questions. Good, actually.  
> **en_h1** Good? Auntie asked when I'm getting married before my shoes came off.  
> **en_h2** Interview practice.  
> **en_h1** She asked why I look tired, nephew.  
> **en_h2** Honest feedback.  
> **en_h1** Then she asked what I make.  
> **en_h2** Negotiation.  
> **en_h1** So what you tell yours when she ask about a girlfriend?  
> **en_h2** Hand her my phone.  
> **en_h1** To meet somebody?  
> **en_h2** To find one. Had it since August.  
> **en_h1** She found anybody?  
> **en_h2** Turned down forty. Very picky.  

**Después**

> **en_h2** Reactions to «you owe me», ranked. Third, thumbs up.  
> **en_h1** Cold.  
> **en_h2** Second, laughing face.  
> **en_h1** Oh, that's war.  
> **en_h2** First, the peach.  
> **en_h1** Hold up. What's a peach paying?  
> **en_h2** Depends.  
> **en_h1** On what, nephew?  
> **en_h2** Interest.  
> **en_h1** Who sent you a peach?  
> **en_h2** [pause] You did. Tuesday.  
> **en_h1** I was behind on that fifty.  

#### `seg_01M8YASGGSXEQW0CD0ADYXPQZ2` · exchange · `dialogue`

`everyday` · `family-party-interrogation/ranking` → `adult_life` · `ex-emergency-contact/ranking`

**Antes**

> **en_h3** I've ranked the party questions. Third, «So what is it you actually do?»  
> **en_h1** Don't nobody in this booth know that one.  
> **en_h3** Second, «You look tired», from a woman who hasn't sat down since two.  
> **en_h1** Number one gotta hurt.  
> **en_h3** Number one, my nan doesn't speak. She looks at the empty chair beside me, then at me.  
> **en_h1** Ooh. How you handle that?  
> **en_h3** Put my handbag on it.  
> **en_h1** That work?  
> **en_h3** She's asked the handbag what its intentions are.  

**Después**

> **en_h3** Worst people to still have as your emergency contact, ranked. Third, your ex's mum.  
> **en_h1** She gon' come with soup.  
> **en_h3** Second, the ex who moved to Perth.  
> **en_h1** Long drive.  
> **en_h3** First, the one you ghosted. She picks up on the first ring.  
> **en_h1** What she say?  
> **en_h3** «Is he conscious? Brilliant. Tell him he owes me an explanation.»  
> **en_h1** And you woke up with her there.  
> **en_h3** Not me. You, after your wisdom tooth.  
> **en_h1** [pause] She still got my gauze, huh?  

#### `seg_01M8X2W84D41FXNP46WZ8TCQ0X` · fake_ad · `bit`

`everyday` · `family-party-interrogation/roast` → `adult_life` · `washed-hand-stamp/fake_ad`

**Antes**

> **en_h2** Auntie asking when's the wedding? Get Chew Shield. Plate that never empties. She asks, you chew. Look real busy. My man in the booth tried it. Chewed four hours. Auntie waited. Pulled up a chair. Brought dessert. He's still chewing. She booked the hall. Chew Shield.

**Después**

> **en_h2** Left the club. Stamp's gone. Get Re-Ink. Tiny man in your pocket with every stamp in Houston. Premium, he does your forehead for sympathy. Deluxe stamps you VIP. Warning. Only stamp he has left says «paid». Tried it at the strip club. Dancer saw it. [pause] Gave me no more money. Which, same.

#### `seg_01M8X2K24A1CV0WK2JZ0C19G5P` · exchange · `dialogue`

`everyday` · `first-day-at-the-gym/call_in` → `adult_life` · `gym-spotter-misread/roast`

**Antes**

> **en_h3** Message from Beth in Tucson. First day at the gym, no idea what the machine did, so she stretched next to it.  
> **en_h2** Smart.  
> **en_h3** A man asked if she was using it. She panicked and said yes.  
> **en_h2** Whoa.  
> **en_h3** So he started stretching too. By Friday there were nine of them. Nobody's touched it.  
> **en_h2** That's a class.  
> **en_h3** She agrees. She's started charging.  
> **en_h2** What time Monday?  

**Después**

> **en_h3** I watched you ask a fit woman at the gym to spot you.  
> **en_h2** Safety.  
> **en_h3** On a bicep curl. With the five-pound ones.  
> **en_h2** Heavy day.  
> **en_h3** You grunted so hard a man called an ambulance.  
> **en_h2** Commitment.  
> **en_h3** Then she said «come on, push».  
> **en_h2** Encouragement.  
> **en_h3** She was on the phone to her sister in labour, love.  
> **en_h2** ...  
> **en_h3** And you named the baby. She said no. You've sent a pram.  

#### `seg_01M8YVG01SQGSBY81MRAARCTW8` · exchange · `dialogue`

`everyday` · `flat-pack-furniture/hot_take` → `adult_life` · `roommate-airbnb-overlap/hot_take`

**Antes**

> **en_h2** Hot take. Extra screw's a gift.  
> **en_h3** It's a warning. Somewhere there's a hole.  
> **en_h2** Gift.  
> **en_h3** Then why does my chair lean when I breathe?  
> **en_h2** Personality.  
> **en_h3** Right, I'm posting mine back to the factory.  
> **en_h2** Did that.  
> **en_h3** And what happened?  
> **en_h2** Sent two.  
> **en_h3** [whispers] Oh, they're escalating.  

**Después**

> **en_h2** Hot take. Subletting your roomie's bed is hustle.  
> **en_h3** With him in it?  
> **en_h2** Premium listing.  
> **en_h3** A couple from Dublin climbed in at one in the morning.  
> **en_h2** Five stars.  
> **en_h3** Did he get a say?  
> **en_h2** Got a cut.  
> **en_h3** How much?  
> **en_h2** Ten dollars.  
> **en_h3** [pause] You sold a man's sleep for a tenner, and he's just asked if they're coming back.  

#### `seg_01M8YBK9HY0JBD3DAMK6GXKZ1W` · exchange · `dialogue`

`everyday` · `flat-pack-furniture/mock_news` → `adult_life` · `hangover-with-a-brunch-shift/mock_news`

**Antes**

> **en_h1** News from the living room. A bookshelf done been built with eleven screws left over.  
> **en_h3** Experts say that's a whole second bookshelf.  
> **en_h1** Owner say they spares.  
> **en_h3** The shelf's disagreeing. Very slowly, towards the telly.  
> **en_h1** Hold up, we got a specialist on the scene.  
> **en_h3** It's the little cartoon man off the instructions.  
> **en_h1** What he say?  
> **en_h3** Nothing, he never does. He pointed at the shelf, drew a big cross through it, then drew a phone.  
> **en_h1** Man want a professional.  
> **en_h3** He's drawn the professional laughing.  

**Después**

> **en_h1** Breaking from a brunch spot. A server still drunk from last night has served a table of eight one single waffle.  
> **en_h3** Did they complain?  
> **en_h1** She told 'em it was for sharing, and then ate it.  
> **en_h3** Is she all right?  
> **en_h1** She laying in booth six with a bag of ice and the tip jar.  
> **en_h3** Management?  
> **en_h1** Manager under the table with her.  
> **en_h3** Both of them? So that's why she had his tie on as a headband.  

#### `seg_01M8X4CHY1YB3YEVNH11VN55Y7` · exchange · `dialogue`

`everyday` · `flat-pack-furniture/ranking` → `adult_life` · `night-bus-sequin-commute/ranking`

**Antes**

> **en_h1** Ranking folks you build furniture with. Number three, the dude who toss the instructions.  
> **en_h3** Second, whoever reads them aloud in a disappointed voice.  
> **en_h1** And number one, the one who keep saying «it don't look like that in the picture».  
> **en_h3** Hang on. That's very specific.  
> **en_h1** You said it forty times about one bookshelf.  
> **en_h3** It was leaning.  
> **en_h1** It's still leaning, girl. What you do with it?  
> **en_h3** Told my guests it's Swedish, and they've been terribly respectful.  

**Después**

> **en_h1** Night bus passengers, ranked. Third, the dude eating a whole chicken.  
> **en_h3** Fragrant.  
> **en_h1** Second, the couple who think the top deck is a hotel.  
> **en_h3** And number one?  
> **en_h1** A London woman in sequins, crying, with one shoe and a kebab, FaceTiming her ex.  
> **en_h3** I was FaceTiming my mum.  
> **en_h1** Your mama's name is Declan?  
> **en_h3** She's going through a lot. She's grown a beard and she wants me back.  

#### `seg_01M8YW98CP7JREZ0VYWFSESYX2` · fake_ad · `bit`

`everyday` · `googling-symptoms/roast` → `adult_life` · `finish-line-cramp/fake_ad`

**Antes**

> **en_h2** He Googled one sneeze. By midnight, something rare. By one, a documentary. So. Doctor Blanket. Comes with tea. Phone goes in the freezer. He Googled «cold phone». Now they both got it.

**Después**

> **en_h2** Cramp mid stroke? Charley Horse Hotline. Operator talks you down. «Breathe. Flex the toe. Don't stop.» Premium operator stays on to finish. Moral support. Deluxe, she counts. Warning. We recorded all calls for training. [pause] Mine's in the training video. They play it slow.

#### `seg_01M8Y9JC1VVSP478WQ6ZSS9HA2` · skit · `bit`

`everyday` · `googling-symptoms/would_you_rather` → `adult_life` · `condoms-in-the-corner-shop/would_you_rather`

**Antes**

> **en_h3** Midnight search. Would you rather it says it's nothing, or something thrilling off «Grey's Anatomy»? Mine said my sore wrist might be a rare Victorian complaint. So I put on a long nightie, draped myself over the sofa and wrote farewell letters. Turns out I'd been holding my phone up for six hours. Too late. The letters are posted, and my landlord's in bits.

**Después**

> **en_h3** Choose. The chemist asks your condom size over the tannoy, or your mum's behind you in the queue? I'd take the tannoy. I've had the mum. She leaned over, had a look at the box, and said «ambitious». [pause] Then she paid for it on her points card. I've never felt less sexy, and she's still got the receipt for the tax year.

#### `seg_01M8YB34S6ETA9JDVMYTB72FV6` · call_in · `bit`

`everyday` · `grandma-leftovers/fake_ad` → `adult_life` · `weed-smell-at-open-house/confession`

**Antes**

> **en_h3** Omar's rung from departures. For a one-hour flight, his nan packed him rice, stew and most of a lamb. Security said no. So Nan rang the airline, bought the lamb its own seat and gave it the window. Omar's in the middle. On his other side, a stranger's already tucking his napkin in.

**Después**

> **en_h3** Message from Jo in Bristol. Estate agent. Bored. Before a viewing she had a cheeky spliff in the master en-suite, then the couple arrived early. So she blamed the vendor, who was stood right behind her. [pause] He said, «Fair enough, got any left?» They've all been sat in the bath since lunch, and Jo's accepted an offer of twelve crisps.

#### `seg_01M8X340T3V36ZZ08KHZ2WGG3S` · skit · `bit`

`everyday` · `ice-cream-tub-surprise/hot_take` → `adult_life` · `bedroom-shuffle-betrayal/confession`

**Antes**

> **en_h3** My nan's freezer. Ice cream tub. Lifting that lid is the cruellest moment of childhood, and I'll say it, brilliant parenting. Fish fingers. Peas. Once, an entire tub of old gravy. I never trusted a label again. [pause] So when my friends open my biscuit tin and find a sewing kit, I just watch their little faces. Learned from the best.

**Después**

> **en_h3** Confession, and I hate it. I put my sex playlist on shuffle and it went straight from a slow jam into my own saved voice memo, a recipe for lentil soup. He didn't stop. Matched the rhythm to «then add your stock». [pause] Now he asks for it by name. I've had to record a second recipe because he's got bored of lentils, and I'm not telling you what goes in a risotto.

#### `seg_01M8X3XD8ARQYDHTXFFVXATWXQ` · fake_ad · `bit`

`everyday` · `job-interview-classics/mock_news` → `adult_life` · `fake-rental-viewing/mock_news`

**Antes**

> **en_h2** News. Houston man asked his five-year plan at a job interview. Answer. «Sit.» Hired. Brought to you by Interview Coach. Teaches the pause. Teaches the nod. Premium says «great question» for you. Update. Man's now the boss. Doing interviews. [pause] Hired a beanbag.

**Después**

> **en_h2** News. Man toured a luxury loft. Paid viewing fee. Loft was a furniture store. Salesman didn't blink. Showed the bedroom. Man laid down. Woke up at closing with a lamp, a sectional and a Brenda from lighting. [pause] Update. They're splitting the rent. Store wants a deposit.

#### `seg_01M8X2490NAD0XMFQMH0CY78MB` · fake_ad · `dialogue`

`everyday` · `job-interview-classics/ranking` → `adult_life` · `work-trial-unpaid-shift/fake_ad`

**Antes**

> **en_h2** Interview coming up? Interview Buddy. Little earpiece. Feeds you answers.  
> **en_h3** Shall we rank the features? Third: they ask your biggest weakness, it says «perfectionism.»  
> **en_h2** Second. Five years from now? «In your chair.»  
> **en_h3** And first: when you start to panic, a calm voice says, «You're doing great, love.»  
> **en_h2** Whose voice is that?  
> **en_h3** It's my mum. We had a very small budget. [pause] She's now asking them if there's a canteen.  

**Después**

> **en_h2** Unpaid trial shift? Hire Shift Stunt.  
> **en_h3** Who's that?  
> **en_h2** Man who does it for you. Wears your name tag.  
> **en_h3** Is he any good?  
> **en_h2** Too good.  
> **en_h3** Oh. How good?  
> **en_h2** Got your job.  
> **en_h3** Right. Premium?  
> **en_h2** Gets your boss.  
> **en_h3** Gets him how?  
> **en_h2** [pause] Dinner. Saturday. He's your manager now. He says smile more.  

#### `seg_01M8YWPPKN4KGYWFEMMQSYQAXN` · exchange · `dialogue`

`everyday` · `just-a-little-off-the-top/nostalgia` → `adult_life` · `bouncer-recognizes-work-badge/roast`

**Antes**

> **en_h1** Remember sitting on that wooden board across the barber chair?  
> **en_h2** Booster.  
> **en_h1** My daddy told the man just a little off the top. Man took everything but my ears.  
> **en_h2** Pictures.  
> **en_h1** School picture day. I looked like a thumb with a collar.  
> **en_h2** Now.  
> **en_h1** Now I hold two fingers real close and watch that barber the whole haircut.  
> **en_h2** Board.  
> **en_h1** [pause] I bring it. Gives me the height to argue.  

**Después**

> **en_h1** This man left his office lanyard on at the strip club.  
> **en_h2** Habit.  
> **en_h1** Dancer read it out loud. «Senior Compliance Officer.»  
> **en_h2** Proud.  
> **en_h1** Then she asked about her pension.  
> **en_h2** Helped.  
> **en_h1** For three songs. You was drawing a chart on a napkin.  
> **en_h2** Compound interest.  
> **en_h1** And your tip was a spreadsheet.  
> **en_h2** She opened an account. I get one percent.  

#### `seg_01M8YBK9R4V4MZQY92ZKGC1D25` · fake_ad · `bit`

`everyday` · `just-a-little-off-the-top/roast` → `adult_life` · `double-date-breakup/fake_ad`

**Antes**

> **en_h1** Houston told the barber «just a little off the top». Barber said, «Top of what?» 'Cause this fool never took his hood down. So the man did what he could. Lined up the hood. Put a fade on the drawstring. Two parts and a little design by the ear. Charged him forty dollars. Houston tipped ten, and says that hoodie ain't looked this sharp since high school.

**Después**

> **en_h1** Double date going south 'cause the other couple fighting? Call Fifth Wheel Frank. Frank pull up a chair, side with whoever buying dessert, and keep the bread coming. Premium Frank take one of 'em home. Deluxe, he take both, and y'all get the table. [pause] Fine print, cuz. Frank married. His wife the one who ordered him.

#### `seg_01M8Y9JC626VBRZVEW55AY1B5C` · fake_ad · `dialogue`

`everyday` · `la-freeway-traffic/nostalgia` → `adult_life` · `new-york-broker-fee-date/fake_ad`

**Antes**

> **en_h1** Remember when a hour on the 405 felt like a long time? I'm bringing that back. Freeway Classics.  
> **en_h2** What's in it.  
> **en_h1** We rent you a lane like it's nineteen ninety-four. Tape deck, and a map big as a tablecloth.  
> **en_h2** Moving?  
> **en_h1** Not a inch. That's authentic.  
> **en_h2** Booked Tuesday.  
> **en_h1** How far you get, nephew?  
> **en_h2** Same exit. Met the lady behind.  
> **en_h1** And?  
> **en_h2** We built a porch.  

**Después**

> **en_h1** Tired of broker fees just to meet your own date? Try Broke Cupid. We set you up with somebody who got rent control.  
> **en_h2** Love.  
> **en_h1** Love optional. Window required.  
> **en_h2** Premium.  
> **en_h1** Premium got a dishwasher, and she tolerate you.  
> **en_h2** Fine print.  
> **en_h1** She got a cat, a lease, and a man in the closet who pay half.  
> **en_h2** Roommate.  
> **en_h1** He says he's the broker. He's charging us to leave.  

#### `seg_01M8X3MMV9RBMB34YE5PT49XHH` · skit · `bit`

`everyday` · `la-freeway-traffic/roast` → `adult_life` · `washed-hand-stamp/confession`

**Antes**

> **en_h3** I asked our West Coast man how far away he lives. He said forty-five minutes. I said no, in miles. He said LA retired miles, because they kept upsetting people. So I walked it. [pause] Twelve minutes. He passed me twice in the car, looking terribly stressed, and gave me a little wave.

**Después**

> **en_h3** Confession. I've been getting into my local club for a month on one stamp. Never washed that hand. Wore a glove to work, ate left-handed, held my boyfriend's face with my knuckles. Last night the bouncer squinted and said, «Love, that's from a petting zoo.» [pause] Let me in anyway. Said I clearly wanted it more than anyone.

#### `seg_01M8X41P69ZCX8K1GMT72699G3` · fake_ad · `bit`

`everyday` · `landlord-says-tomorrow/call_in` → `adult_life` · `afterparty-host-goes-to-bed/fake_ad`

**Antes**

> **en_h2** Caller. Andre, Mesa. Sink's busted. Landlord says tomorrow. Daily. Introducing the Tomorrow Mirror. Hang it by the door. Anybody asks for anything, it answers for you. Andre loves it. Dishes. Tomorrow. Gym. Tomorrow. Rent day. Landlord knocks. Mirror says tomorrow. Man nodded with real respect and left.

**Después**

> **en_h2** Hosting but sleepy? Get Host Dummy. Inflatable you. Nods. Says «mi casa». Premium dummy mixes drinks. Deluxe dummy kisses your guests goodnight. Fine print. Somebody took the dummy upstairs. Stayed an hour. Came down fixing their shirt. [pause] Now they want the dummy's number. Dummy ain't answering.

#### `seg_01M8YV8W6168TTX54GPX5KQEWD` · exchange · `dialogue`

`everyday` · `landlord-says-tomorrow/confession` → `adult_life` · `drunk-tab-mystery/would_you_rather`

**Antes**

> **en_h1** Landlord still ain't fixed that drip?  
> **en_h2** Asked him to wait.  
> **en_h1** Nephew, you been complaining since September.  
> **en_h2** Was. Then listened.  
> **en_h1** And?  
> **en_h2** On beat.  
> **en_h1** You rapping over the leak?  
> **en_h2** Six tracks.  
> **en_h1** Do the landlord know he on there?  
> **en_h2** Wants royalties.  
> **en_h1** What you tell him?  
> **en_h2** [pause] Tomorrow.  

**Después**

> **en_h1** Rather. Wake up with a four hundred dollar tab, or a signed contract on a napkin?  
> **en_h2** Tab.  
> **en_h1** Napkin say you managing a mariachi band.  
> **en_h2** Famous?  
> **en_h1** Eight dudes. They in your kitchen.  
> **en_h2** Tab.  
> **en_h1** Tab say you bought them all boots.  
> **en_h2** Same night.  
> **en_h1** Yeah, nephew. Both happened.  
> **en_h2** Then book us. We owe money.  

#### `seg_01M8YBK9Q6V1XMYR3229TS4D72` · skit · `bit`

`everyday` · `line-that-never-moves/call_in` → `adult_life` · `bouncer-recognizes-work-badge/call_in`

**Antes**

> **en_h2** Derek. At the DMV since it opened. Line moved once. Backward. Derek adapted. Number forty runs snacks. Forty-one cuts hair. Derek got a fade. Nice one. Window finally calls him. Sixty. [pause] Derek waves somebody ahead. Wants his sides cleaned up.

**Después**

> **en_h2** Caller. Jamal in Dallas. Bouncer says no sneakers. Jamal looks up. It's his intern. The one he made redo the deck nine times. Intern says, «Revise the shoes.» Jamal changed. Came back. «Revise again.» [pause] Nine pairs, three Ubers. He's in socks now. Intern says it's close, send it Monday.

#### `seg_01M8X41P4940C5WQZCDY40F4Q6` · riff · `bit`

`everyday` · `line-that-never-moves/fake_ad` → `adult_life` · `chargeback-for-bottle-service/roast`

**Antes**

> **en_h2** License office. One person every twenty minutes. Get a Line Cousin. Stands with you. Sighs with you. Says «they got six windows, why's one open». Premium Line Cousin actually works there. Booked her. Great hire. Closed her window and came to stand with me.

**Después**

> **en_h2** West Coast disputed the champagne. Told the bank it wasn't him. Bank pulled the video. Him. Shirt open. Pouring it on a potted fern. Calling the fern «baby». Bank lady asked if the fern consented to the bill. [pause] He said they split it. Fern ain't paid yet.

#### `seg_01M8X2K202S02PZGB9MMW1MJYJ` · fake_ad · `dialogue`

`everyday` · `line-that-never-moves/hot_take` → `adult_life` · `employee-discount-paycheck/fake_ad`

**Antes**

> **en_h1** Way I see it, the DMV line ain't slow. Whoever's at the window just ain't ready.  
> **en_h2** Never.  
> **en_h1** That's why you need Folder Pat. Pat checks your papers before you hit the glass.  
> **en_h2** Birth certificate?  
> **en_h1** Pat got it.  
> **en_h2** Proof of address?  
> **en_h1** Pat got it.  
> **en_h2** Pen?  
> **en_h1** Uh oh. Pat ain't got a pen.  
> **en_h2** Back of line.  

**Después**

> **en_h1** Spending your whole check where you work? Try Paycheck Rehab.  
> **en_h2** Program.  
> **en_h1** Twelve steps. Step one, take off the uniform you bought at forty percent off.  
> **en_h2** Step two.  
> **en_h1** Stop asking for your own discount in bed.  
> **en_h2** ...  
> **en_h1** Premium sponsor answer the phone when you near the sneaker wall.  
> **en_h2** Fine print.  
> **en_h1** Sponsor work there too. We split the commission on your relapse.  

#### `seg_01M8X3MMZ0AC7ZR28DRX1PT26C` · exchange · `dialogue`

`everyday` · `mall-parking-spot/call_in` → `adult_life` · `date-mistakes-the-valet/would_you_rather`

**Antes**

> **en_h1** Caller. Lorenzo in Fresno circled the mall forty minutes for a spot by the door.  
> **en_h2** Worth it.  
> **en_h1** Got it. Then walked clean to the other end for a pretzel.  
> **en_h2** Far end.  
> **en_h1** He say it was all good till he came out and couldn't find the car.  
> **en_h2** Spot was by the door.  
> **en_h1** Which door, Lorenzo?  
> **en_h2** Mall's got eleven.  
> **en_h1** He say a mattress store been real good to him. This his third night.  
> **en_h2** Don't move the car.  

**Después**

> **en_h1** Pick one, nephew. Hand your keys to a stranger, or let your date park your whip?  
> **en_h2** Stranger.  
> **en_h1** He gon' take it to the next county.  
> **en_h2** She parallel parks?  
> **en_h1** Never.  
> **en_h2** Stranger.  
> **en_h1** Stranger turns out to be her ex.  
> **en_h2** Still stranger.  
> **en_h1** He got your car and your aux and he playing their song.  
> **en_h2** Then we all getting back together.  

#### `seg_01M8YA3711CT8V000A08MXCAS4` · exchange · `dialogue`

`everyday` · `mall-parking-spot/would_you_rather` → `adult_life` · `houston-afterhours-parking/ranking`

**Antes**

> **en_h2** Rather. Circle for the front spot. Or park far.  
> **en_h3** Far. I refuse to creep behind a woman with shopping bags.  
> **en_h1** I creep. Slow and respectful, blinker on.  
> **en_h2** How long.  
> **en_h1** Till she get in. Then she sit there doing her eyebrows.  
> **en_h3** And you just wait?  
> **en_h1** We committed now. I can't leave her.  
> **en_h2** Finally pulls out.  
> **en_h1** Two hours. And a golf cart slid right in that spot.  
> **en_h3** [sighs] Sorry. I took it from the far lot. It's an awfully long walk.  

**Después**

> **en_h2** After-hours lot. Worst moments. Rank.  
> **en_h3** Third, phone's dead and every car's black.  
> **en_h2** Two.  
> **en_h3** You find yours and it's rocking.  
> **en_h1** Uh oh. With who?  
> **en_h3** That's number one.  
> **en_h1** Spill it, girl.  
> **en_h3** It's your West Coast man, a lady and your spare blanket.  
> **en_h1** In my defense, it was unlocked.  
> **en_h2** It's my car.  
> **en_h1** Then it's a nice car, nephew. We'll get it cleaned.  

#### `seg_01M8YWTX6GFD9JGPDAS3DKASB1` · call_in · `dialogue`

`everyday` · `moving-day-friend/fake_ad` → `adult_life` · `coat-check-wrong-pocket/roast`

**Antes**

> **en_h2** Caller. Couch already inside. Friend rang the bell.  
> **en_h3** Typical. What's he done now?  
> **en_h1** She hired our guy. Late Mate Insurance.  
> **en_h3** What happens?  
> **en_h2** Friend shows up late.  
> **en_h1** Couch go back outside.  
> **en_h3** Sorry, outside?  
> **en_h2** All of it. Redo.  
> **en_h1** Till he carry something, y'all.  
> **en_h3** And has it worked?  
> **en_h2** He's later now.  
> **en_h1** Couch been on the lawn since Monday. Caller out there in a robe.  
> **en_h3** [sighs] Is it a nice lawn, at least?  

**Después**

> **en_h2** Caller. Tori. Roasting her man. Coat check.  
> **en_h1** What he do?  
> **en_h3** Took home a stranger's leather jacket, honestly, and kept it.  
> **en_h2** Pockets.  
> **en_h3** Condoms, extra large, and a loyalty card for a nail bar.  
> **en_h1** Dude upgraded.  
> **en_h3** He's been walking about like they're his.  
> **en_h2** Both.  
> **en_h3** He got the manicure.  
> **en_h1** And the other thing?  
> **en_h3** [pause] She says he's been very optimistic with the sizing, bless him, and it's flapping.  

#### `seg_01M8YV2TRPKT0TP0ZS3FF3SVTD` · call_in · `bit`

`everyday` · `moving-day-friend/hot_take` → `adult_life` · `sex-toy-delivery-mazes/roast`

**Antes**

> **en_h3** Dario in Mesa reckons the friend who turns up after the sofa's in is the true hero, for morale. Absolutely not. He says he arrives playing the «Rocky» theme on a speaker. Still no. He says the last bloke he did it for carried a fridge up alone, weeping with pride. Dario. I'm moving Friday. Don't you dare be early.

**Después**

> **en_h3** Voice note from Dario in Mesa, defending himself. He says he signed for his neighbour's discreet parcel and opened it by mistake. Fine. Then he kept it. Then he left her a review of it. [pause] Under her account. Four stars, «grips well, a bit loud». Dario, you didn't just open her post, you've put your whole thumb on it. She wants a new one and a word with your girlfriend.

#### `seg_01M8YWPPGN3PE0NNX88P98MC4K` · exchange · `dialogue`

`everyday` · `neighbor-renovation-sunday/call_in` → `adult_life` · `dispensary-loyalty-birthday/roast`

**Antes**

> **en_h1** Caller say her neighbor been drilling every Sunday since January.  
> **en_h2** Building.  
> **en_h1** She went over to look.  
> **en_h2** And.  
> **en_h1** One picture frame. Fifty-one holes.  
> **en_h2** Help him.  
> **en_h1** She did. Brought a level. Hung it first try.  
> **en_h2** Quiet now.  
> **en_h1** Nah. He was so happy he bought two more frames. Now she over there every Sunday at seven with the drill, and her whole building calling us.  

**Después**

> **en_h1** This dude got platinum at the dispensary.  
> **en_h2** Earned.  
> **en_h1** They named a strain after you.  
> **en_h2** Legacy.  
> **en_h1** It's called Couch. Effects, you don't call your mama back.  
> **en_h2** Accurate.  
> **en_h1** Your girl bought a gram, and the budtender asked how you doing.  
> **en_h2** Family.  
> **en_h1** Then he asked about your rash.  
> **en_h2** ...  
> **en_h1** Man, what are you telling them people at the counter?  

#### `seg_01M8YWPPHC214GHKMN81CQW366` · call_in · `dialogue`

`everyday` · `new-password-rules/would_you_rather` → `adult_life` · `ex-keeps-the-spare-key/call_in`

**Antes**

> **en_h1** Caller wanna know. One password forever, but it's printed on your shirt, or a new one every morning?  
> **en_h3** New one. I'm not wearing my secrets to the shops.  
> **en_h2** Shirt.  
> **en_h1** And what's on it, nephew?  
> **en_h2** «Password one.»  
> **en_h3** Is that it?  
> **en_h2** Capital P.  
> **en_h1** Anybody tried it?  
> **en_h3** Surely someone's had your whole bank by now.  
> **en_h2** One guy. Read it. Said too obvious. Walked off.  

**Después**

> **en_h1** Caller wanna know. Ex still got a key and let herself in. Do she get breakfast?  
> **en_h3** Did she ask nicely?  
> **en_h2** Eggs.  
> **en_h1** Hold on. The new girl's there too.  
> **en_h3** Oh, dear. Where?  
> **en_h1** In the kitchen. Wearing the ex's old robe.  
> **en_h2** Eggs for two.  
> **en_h3** And what's the caller doing?  
> **en_h1** Hiding in the shower.  
> **en_h2** Smart.  
> **en_h1** Update. Them two getting along. They just changed the locks.  
> **en_h3** [pause] With him in the shower, and neither of them gave him a key?  

#### `seg_01M8YAYD3CV3SZ3XRRJC96BCCR` · riff · `bit`

`everyday` · `new-years-eve-rituals/hot_take` → `adult_life` · `gummy-at-board-game-night/confession`

**Antes**

> **en_h1** Hot take. Twelve grapes at midnight is a trap if you bought the big grapes. I got them fat ones from the farmers market. Clock start ringing, I'm still chewing number one. Everybody else done wished for love and money. By my twelfth grape it was lunch, and the only wish I had left was no more grapes.

**Después**

> **en_h1** Man, I gotta tell on myself. Took a gummy before game night and played Twister like it was a court hearing. Left hand red, I objected. Right foot blue, I asked for a lawyer. Then I got tangled with a lady I ain't met and held that pose two hours. [pause] We been dating since. She still won't let me move my left foot.

#### `seg_01M8YBXVFRT06Y9G4MS8HVZG1F` · riff · `bit`

`everyday` · `pets-run-the-house/roast` → `adult_life` · `roommate-sounds-on-record/hot_take`

**Antes**

> **en_h2** London's cat. Runs the flat. Knocks her tea. Knocks her phone. Looks at her. She apologizes. Went over Saturday. Cat looked at me. Looked at my drink. Long stare. Whoa. Respect. [pause] Knocked it over myself. Cat nodded.

**Después**

> **en_h2** Hot take. Roommates who hear you should rate you. Honest feedback. Mine slid a note under the door. Seven out of ten. Strong open. Weak middle. So I asked him about the middle. Man pulled out a spreadsheet. [pause] Six months of data. Fridays are my best. He's been inviting people Fridays.

#### `seg_01M8YV2TM266WA46W8A2BZCXDY` · fake_ad · `dialogue`

`everyday` · `phone-at-two-percent/mock_news` → `adult_life` · `dating-app-pause-breakup/fake_ad`

**Antes**

> **en_h2** Breaking. Phone at two percent. Owner joined it.  
> **en_h1** Joined it how?  
> **en_h2** Low power mode. Personally.  
> **en_h1** This report brought to you by Human Battery Saver. What he switch off?  
> **en_h2** Small talk. Blinking. Left leg.  
> **en_h1** How the man get home?  
> **en_h2** Hopped. Dimly.  
> **en_h1** And the phone make it?  
> **en_h2** Died. Two blocks back.  
> **en_h1** Then who he still saving it for?  
> **en_h2** [pause] Habit.  

**Después**

> **en_h2** Got exclusive but your app still pinging? Try Ghost Mode Gary.  
> **en_h1** What Gary do?  
> **en_h2** Take over your profile. Bores every match.  
> **en_h1** How?  
> **en_h2** Talks about his sourdough.  
> **en_h1** Premium?  
> **en_h2** Gary shows up to the date. Brings the sourdough.  
> **en_h1** Fine print, nephew.  
> **en_h2** [pause] Your girl matched with Gary. Says he's very attentive. Bread's incredible.  

#### `seg_01M8X2K1YJMRZC4W3YTK3FTRMJ` · fake_ad · `bit`

`everyday` · `power-goes-out/mock_news` → `adult_life` · `roommate-airbnb-overlap/fake_ad`

**Antes**

> **en_h2** Developing story. Power's out. Local man opens the fridge. Fortieth time. Brought to you by Fridge Peek. Little window in the door. Check your snacks, keep the cold. Can't see? Fridge Peek comes with a candle. Goes inside. Melts the ice cream. Warms the chicken. Dinner. Fridge Peek.

**Después**

> **en_h2** Roommate renting your room again? Try Squatter Stan. He gets in your bed first. Snores. Eats the guest's snacks. Premium Stan wears nothing. Deluxe Stan asks to spoon. Reviews drop to one star in a night. Warning. Stan don't leave. [pause] He's on the lease now. He's renting your room on Fridays.

#### `seg_01M8WYZTF7GFNNNJV67FDE4X3C` · exchange · `dialogue`

`everyday` · `secret-santa-candle/fake_ad` → `adult_life` · `confession-bought-own-drink/hot_take`

**Antes**

> **en_h3** So I got a candle for Secret Santa. Twenty-dollar limit. I'm not complaining. I'm just… noting it.  
> **en_h2** That was me. Fresh candle.  
> **en_h3** The label says «Generic Holiday Scent».  
> **en_h2** Yeah. They make it for when you don't know somebody.  
> **en_h3** We've worked together for a year.  
> **en_h2** Comes in three: Coworker, Neighbor, Mailman.  
> **en_h3** Which one did I get?  
> **en_h2** Mailman.  

**Después**

> **en_h3** Hot take. Sending yourself a drink is self care, and I won't hear otherwise.  
> **en_h2** Pricey care.  
> **en_h3** I sent myself a champagne and a little note.  
> **en_h2** Saying.  
> **en_h3** «You looked incredible walking to the loo.»  
> **en_h2** ...  
> **en_h3** Then the barman read it to the whole queue.  
> **en_h2** Cold.  
> **en_h3** With my handwriting held up next to my signature on the tab.  
> **en_h2** Busted.  
> **en_h3** [pause] Yes, and a man in the queue agreed with the note, so who's laughing, in his Uber?  

#### `seg_01M8YW98G96XKJXC0R6H1QE52B` · exchange · `dialogue`

`everyday` · `self-checkout/fake_ad` → `adult_life` · `high-at-self-checkout/ranking`

**Antes**

> **en_h1** «Unexpected item.» It's your elbow.  
> **en_h2** Checkout Whisperer.  
> **en_h1** Real man who stand by the machine and talk it down.  
> **en_h2** How.  
> **en_h1** Real soft. «It's just a avocado, baby».  
> **en_h2** Work.  
> **en_h1** Too good. Now the machine won't scan nothing unless he's there.  
> **en_h2** Hours.  
> **en_h1** [pause] Man ain't been home since Sunday.  

**Después**

> **en_h2** Worst things to say to a self-checkout high. Rank.  
> **en_h1** Third, «I love you, though».  
> **en_h2** Common.  
> **en_h1** Second, «we should talk about us».  
> **en_h2** With the machine.  
> **en_h1** It said «please wait for assistance». I felt that.  
> **en_h2** And one.  
> **en_h1** «Do you take Venmo, baby?»  
> **en_h2** Did it?  
> **en_h1** Nah. But the lady at the next one did. She been charging me since.  

#### `seg_01M8YWPPEJ0H4P0H1P92F8YF6Z` · exchange · `dialogue`

`everyday` · `sudden-downpour/ranking` → `adult_life` · `locker-room-towel-mixup/hot_take`

**Antes**

> **en_h2** Rain hats. Ranked. Three, pizza box.  
> **en_h1** Soggy by the corner, nephew.  
> **en_h2** Two. Grocery bag.  
> **en_h1** Handles round your ears. Classic.  
> **en_h2** One. Tall dude.  
> **en_h1** Oh, nah. A tall dude ain't a hat.  
> **en_h2** Stand close.  
> **en_h1** And what the tall dude think about this?  
> **en_h2** [pause] Charging by the inch.  

**Después**

> **en_h1** Hot take, nephew. Locker room nudity is for dudes over sixty.  
> **en_h2** They earned it.  
> **en_h1** Mr. Henry blow-drying everything but his head.  
> **en_h2** Thorough.  
> **en_h1** He used my towel.  
> **en_h2** Which part.  
> **en_h1** Don't ask which part.  
> **en_h2** ...  
> **en_h1** He folded it and handed it back warm.  
> **en_h2** Courtesy.  
> **en_h1** Then I used it on my face. I been seeing things different since.  

#### `seg_01M8YVG08QVPZCYX07QYRXRV7H` · call_in · `bit`

`everyday` · `sunday-nap-confusion/roast` → `adult_life` · `hangover-with-a-brunch-shift/call_in`

**Antes**

> **en_h3** Kelly in Bakersfield has rung to report our West Coast man, who dozed off at her barbecue on Sunday at two. He woke at eight, looked up at the stars, asked who turned the sun off, and said turn it back on, he hadn't had a hot dog. Nobody wanted to upset him. So three grown adults held torches over a bun, and a fourth did birdsong.

**Después**

> **en_h3** Kelly in Bakersfield rang, mid shift, from under table nine. She's so hungover she's been taking orders from the floor. A regular's just got down there with her. They've shared a hash brown and a very long cry about their exes. [pause] He's left a forty percent tip and a hickey, and she's asking if that goes in the tip pool.

#### `seg_01M8X3S3FAKTZS72MMQ5BDB7HJ` · riff · `bit`

`everyday` · `sunday-nap-confusion/would_you_rather` → `adult_life` · `chargeback-for-bottle-service/ranking`

**Antes**

> **en_h2** Rather. Wake up at eight, think it's morning. Or wake up at eight, think it's last year. Morning. Last year's too much work. Gotta get back with people. [pause] Happened Sunday. Called my old barber. Told him see you Friday. He moved to Ohio. He's driving back.

**Después**

> **en_h2** Excuses to the bank for bottle service. Ranked. Three, «I was hacked». Two, «my twin». One, «that was my representative». Used one. Bank man played the video. Me. Holding the bottle. Saying «I am my own representative.» [pause] He approved nothing. Then asked where the club was.

### Desde `hypothetical` (30)

#### `seg_01M8X4CHWT0P24105BETDZDX7S` · call_in · `dialogue`

`hypothetical` · `accent-swap/would_you_rather` → `adult_life` · `sex-toy-delivery-mazes/would_you_rather`

**Antes**

> **en_h2** Caller. Joanna, Spokane. Rather. Wake up with your accent. Or mine.  
> **en_h3** Mine, obviously. It's lovely at the bank.  
> **en_h2** Mine's good at drive-thrus.  
> **en_h3** Right, you say «water» like me.  
> **en_h2** Wo-uh.  
> **en_h3** Horrifyingly good. Now I'll do you. «Yeah.»  
> **en_h2** Too many sounds.  
> **en_h3** Joanna's decided. She's taking yours.  
> **en_h2** Reason?  
> **en_h3** Her boss asked her to work Saturday, she said «yeah» exactly like you, and he still doesn't know.  

**Después**

> **en_h2** Caller. Joanna, Spokane. Her toy went to the wrong flat. Rather. Claim it. Or let it go.  
> **en_h3** Let it go. Obviously. How much was it?  
> **en_h2** Two hundred.  
> **en_h3** Right, claim it.  
> **en_h2** Neighbor's seventy-eight.  
> **en_h3** Oh, no. Let it go.  
> **en_h2** She's opened it.  
> **en_h3** Does she know what it is?  
> **en_h2** She left a review at the door.  
> **en_h3** Which says?  
> **en_h2** [pause] «Needs batteries. Brought my own.»  
> **en_h3** [sighs] That woman's my hero, and Joanna owes her flowers.  

#### `seg_01M8X394X7G7RWB1QSDHYQQGHH` · riff · `bit`

`hypothetical` · `alien-asks-for-one-song/call_in` → `adult_life` · `mutual-friend-on-a-hookup/fake_ad`

**Antes**

> **en_h2** Aliens land. Want one song that explains humans. Dre in Roswell played «Happy Birthday». Nobody likes singing it. Everybody does it. Whoa. Aliens asked who it's for. Dre said him. It ain't his birthday. They got him a cake. Dre's moved in.

**Después**

> **en_h2** Hooking up with a stranger? Run Mutual Check. We text everybody y'all both know. Premium rates the strokes. Deluxe, your cousin reviews. Warning. Cousin replied all. [pause] Whole barbecue knows your technique. Auntie says use your hips.

#### `seg_01M8YA37069B3TYZ506JKE4CSS` · exchange · `dialogue`

`hypothetical` · `alien-asks-for-one-song/fake_ad` → `adult_life` · `gummy-at-board-game-night/would_you_rather`

**Antes**

> **en_h2** Aliens. One song. Need help.  
> **en_h1** You want Orbit DJ. We pick the one record that explain humans.  
> **en_h2** Picked «Cha Cha Slide».  
> **en_h1** Smart. Come with instructions and everything.  
> **en_h2** They're following.  
> **en_h1** All of 'em?  
> **en_h2** Whole fleet. Slid left.  
> **en_h1** Uh oh. How far left?  
> **en_h2** Past Saturn.  
> **en_h1** Then the planet saved, nephew.  
> **en_h2** [pause] Till «take it back now».  

**Después**

> **en_h2** Game night, gummies. Rather. Be banker. Or be the rules guy.  
> **en_h1** Banker. Money don't ask questions.  
> **en_h2** Houston banker eats the money.  
> **en_h1** Aight, rules guy.  
> **en_h2** Booklet's in Portuguese.  
> **en_h1** Since when?  
> **en_h2** Since the gummy.  
> **en_h1** Nephew, then I'm just reading vibes.  
> **en_h2** Vibes say you owe.  
> **en_h1** Owe who?  
> **en_h2** Banker. In real dollars. He's very convincing.  

#### `seg_01M8X3S3ETKGBBNFMJ122R45MZ` · exchange · `dialogue`

`hypothetical` · `animal-sidekick/fake_ad` → `adult_life` · `dating-app-pause-breakup/roast`

**Antes**

> **en_h2** Need a sidekick? Rent-A-Raccoon.  
> **en_h1** What he do?  
> **en_h2** Finds your snacks.  
> **en_h1** And bring 'em back?  
> **en_h2** No.  
> **en_h1** What about the parrot package?  
> **en_h2** Repeats your mistakes.  
> **en_h1** In front of company? Oh, nah. The capybara?  
> **en_h2** Sits.  
> **en_h1** That's it?  
> **en_h2** Everybody comes to him.  
> **en_h1** So how much to be the capybara?  

**Después**

> **en_h2** You paused your app for her.  
> **en_h1** Commitment.  
> **en_h2** Paused. Not deleted.  
> **en_h1** Resting.  
> **en_h2** You check who likes you while it's resting.  
> **en_h1** Man check on his plants.  
> **en_h2** You updated your photos.  
> **en_h1** For the plants.  
> **en_h2** Added «open to something real».  
> **en_h1** ...  
> **en_h2** She's real.  
> **en_h1** Aight, her name on the list too.  
> **en_h2** Yeah. She liked you back. From the next pillow.  

#### `seg_01M8YX0EKX4VPT57VY02B21AMY` · exchange · `dialogue`

`hypothetical` · `born-in-another-decade/would_you_rather` → `adult_life` · `employee-discount-paycheck/ranking`

**Antes**

> **en_h2** Born again. Seventies disco or eighties arcade.  
> **en_h3** Disco, but only if there's somewhere to sit.  
> **en_h2** Arcade.  
> **en_h3** You'd line forty coins up on one machine and call it a queue.  
> **en_h2** Reserved.  
> **en_h3** That's a landlord.  
> **en_h2** Disco. White suit.  
> **en_h3** Fine. I'll take the disco, and I'll be the girl on the coat check, trying on all of yours.  

**Después**

> **en_h3** Jobs you shouldn't take for the discount, ranked. Third, a pub.  
> **en_h2** Obvious.  
> **en_h3** Second, a vape shop.  
> **en_h2** Cloudy.  
> **en_h3** First, a lingerie place. I did a summer.  
> **en_h2** Spend.  
> **en_h3** Whole wage, and my overdraft, on things with straps.  
> **en_h2** Wear 'em.  
> **en_h3** To the stockroom. Mainly.  
> **en_h2** Alone.  
> **en_h3** The stockroom had a manager. He had the discount too.  

#### `seg_01M8X394YEM9F269868TT09PTE` · exchange · `dialogue`

`hypothetical` · `cartoon-physics/fake_ad` → `adult_life` · `jealous-of-the-seat-memory/call_in`

**Antes**

> **en_h1** Cartoon law say you don't fall till you look down. So I'm selling the Chin-Up Collar.  
> **en_h3** Isn't that a neck brace?  
> **en_h1** A fashion neck brace. Walk off any cliff you like.  
> **en_h3** And if someone tells you about the cliff?  
> **en_h1** Your friends sign a form.  
> **en_h3** Does it work on bank accounts?  
> **en_h1** Girl, that's the bestseller.  
> **en_h3** I'll have two. Please don't tell me the price.  

**Después**

> **en_h1** Line two, Brent. Say his new girl's passenger seat got a saved spot for somebody real tall.  
> **en_h3** How tall?  
> **en_h1** Seat all the way back. Sunroof open.  
> **en_h3** Has he asked her?  
> **en_h1** She said it's for her harp.  
> **en_h3** Does she play?  
> **en_h1** No harp in sight, girl.  
> **en_h3** So what's he done?  
> **en_h1** Sat in it. Waiting. Turned on the seat heater.  
> **en_h3** And?  
> **en_h1** Update. Dude seven foot just got in the driver side. Said, «That's my spot, but you look comfy.»  

#### `seg_01M8YVX9Q0J26NWNPRS75WQ37B` · skit · `dialogue`

`hypothetical` · `cartoon-physics/ranking` → `adult_life` · `houston-afterhours-parking/would_you_rather`

**Antes**

> **en_h2** Cartoon rules. Rank. Third.  
> **en_h1** Getting flattened. You walk it off like a accordion, nephew.  
> **en_h2** Two.  
> **en_h1** Painting a tunnel on a wall.  
> **en_h2** Birds only.  
> **en_h1** Number one. You don't fall till you look down.  
> **en_h2** Why one?  
> **en_h1** That's how I treat my bank account. Ain't looked since spring. Ain't dropped yet.  
> **en_h2** Landlord looked.  
> **en_h1** Well, that's his fall.  

**Después**

> **en_h2** Rather. Six a.m., no car. Walk home. Or ride with the DJ.  
> **en_h1** DJ. Easy.  
> **en_h2** Still mixing.  
> **en_h1** In the whip?  
> **en_h2** Won't let the song end.  
> **en_h1** Aight, I'll walk.  
> **en_h2** Sixteen miles. One sandal.  
> **en_h1** DJ.  
> **en_h2** He takes requests. From his ex. On speaker.  
> **en_h1** She crying?  
> **en_h2** She directing.  
> **en_h1** Then we all going to her house, cuz, and I'm cooking.  

#### `seg_01M8ZC8W0K85K878JP0FX9HEDD` · exchange · `dialogue`

`hypothetical` · `celebrity-gps-voice/nostalgia` → `adult_life` · `pre-workout-bathroom-queue/nostalgia`

**Antes**

> **en_h1** Remember printing directions off the computer? Nine pages, somebody riding shotgun reading 'em.  
> **en_h2** Wrong page.  
> **en_h1** Every time. So I want Samuel L. Jackson on my GPS, reading a printout.  
> **en_h2** Hype.  
> **en_h1** «Where is page FOUR?»  
> **en_h2** Window.  
> **en_h1** Flew out the window. Now he want you to pull over and ask somebody.  
> **en_h2** Gas station.  
> **en_h1** Dude say turn left at the video store.  
> **en_h2** Closed.  
> **en_h1** Since oh-nine. Sam say we gon' wait.  
> **en_h2** [pause] Rewinding.  

**Después**

> **en_h1** First time I took pre-workout, I felt like a superhero.  
> **en_h2** Which part.  
> **en_h1** The part where he flies to the toilet.  
> **en_h2** How far.  
> **en_h1** Six miles. I ran home.  
> **en_h2** Gym got a stall.  
> **en_h1** Couple in it.  
> **en_h2** Doing what.  
> **en_h1** Not cardio, nephew. Well. Some cardio.  
> **en_h2** Waited.  
> **en_h1** Knocked. They asked did I want to join. I said y'all gon' have to move.  

#### `seg_01M8YBXVBT6H23VCJ6PJ4WTJ9N` · call_in · `dialogue`

`hypothetical` · `celebrity-gps-voice/ranking` → `adult_life` · `afterparty-host-goes-to-bed/call_in`

**Antes**

> **en_h2** Beto got a new satnav. Telenovela narrator.  
> **en_h3** Oh, go on.  
> **en_h2** "Turn left. If you dare."  
> **en_h3** That's gorgeous.  
> **en_h2** "Your exit was never truly yours."  
> **en_h3** Did he cry?  
> **en_h2** Pulled over.  
> **en_h3** I'd rank it above the sports commentator. Anything else?  
> **en_h2** "The car behind you is your long-lost twin."  
> **en_h3** Is it?  
> **en_h2** Beto braked.  
> **en_h3** And?  
> **en_h2** Now they share a deductible.  

**Después**

> **en_h2** Caller. Beto. Host went to bed. Locked the front door. Took the key.  
> **en_h3** With him?  
> **en_h2** Under the pillow.  
> **en_h3** How many are stuck?  
> **en_h2** Fourteen. Since Saturday.  
> **en_h3** Haven't they tried a window?  
> **en_h2** Fourth floor.  
> **en_h3** Right. What are they eating?  
> **en_h2** His meal prep.  
> **en_h3** He'll notice.  
> **en_h2** He did. Came out. Ate. Went back.  
> **en_h3** [pause] And nobody's grabbed the key because?  
> **en_h2** He sleeps naked.  

#### `seg_01M8WYZTJ3H2M2SEWYWNM45F0R` · call_in · `dialogue`

`hypothetical` · `celebrity-roommate/call_in` → `adult_life` · `las-vegas-resort-fee-morning/ranking`

**Antes**

> **en_h2** Voicemail. Tasha, Sacramento. Wants to know the worst famous roommate.  
> **en_h3** Honestly? A celebrity chef. You'd make toast and someone would just shout «it's raw» at you.  
> **en_h1** Nah. A DJ. Testing drops at three in the morning. Every drop, you fall out the bed.  
> **en_h2** Tasha says she already lives with one.  
> **en_h3** Who?  
> **en_h2** Her cat. Two million followers.  
> **en_h1** That cat got more followers than this whole booth.  
> **en_h3** And I bet it doesn't pay rent.  

**Después**

> **en_h2** Caller. Vegas. Wants her morning ranked.  
> **en_h1** Aight, what she woke up with?  
> **en_h2** Resort fee. Face tattoo. Man named Dwight.  
> **en_h3** Oh, babes. Rank it. Third?  
> **en_h1** The fee. Fee you can fight.  
> **en_h3** Second, the tattoo. That's makeup and a fringe.  
> **en_h1** And number one?  
> **en_h3** Dwight. Dwight's still there.  
> **en_h2** Eating.  
> **en_h1** What he eating, nephew?  
> **en_h2** Her wedding cake.  
> **en_h3** [pause] Whose wedding?  
> **en_h2** Hers. Check the photos.  

#### `seg_01M8YW1MHBMRM7GRTTBVQWDG4B` · call_in · `dialogue`

`hypothetical` · `celebrity-roommate/ranking` → `adult_life` · `roommate-airbnb-overlap/ranking`

**Antes**

> **en_h2** Worst roommate. Famous. Third.  
> **en_h3** A magician. Your keys are never where you left them.  
> **en_h2** Two.  
> **en_h3** A weather presenter, who keeps gesturing at your damp wall.  
> **en_h2** One.  
> **en_h3** A chess grandmaster, who winces every time you pick up a spoon.  
> **en_h2** Caller lives with one.  
> **en_h3** Oh. How bad is it?  
> **en_h2** Listening.  
> **en_h3** [whispers] Is he there now?  
> **en_h2** Says bad spoon.  

**Después**

> **en_h2** Caller. Ranking surprise guests her roomie booked. Three.  
> **en_h3** Go on.  
> **en_h2** Magician. Kept her toothbrush.  
> **en_h3** Two?  
> **en_h2** Divorced dad. Cries in her robe.  
> **en_h3** And the winner?  
> **en_h2** Polyamorous couple. Reviewed her mattress.  
> **en_h3** What'd they give it?  
> **en_h2** Five stars.  
> **en_h3** Well, that's nice, isn't it?  
> **en_h2** Five stars, room for three.  
> **en_h3** [pause] She's been invited. And she's checking her calendar, isn't she?  

#### `seg_01M8YVX9NYB9N1XQCYZFE1MM88` · skit · `dialogue`

`hypothetical` · `desert-island-albums/would_you_rather` → `adult_life` · `pub-lock-in-group-chat/confession`

**Antes**

> **en_h2** Island rule. Three albums, food stays plain. Or one album, whole buffet.  
> **en_h3** Three albums. I'm not spending forty years with one man's feelings.  
> **en_h2** Plain rice. Forever.  
> **en_h3** I'm British. That's just dinner.  
> **en_h2** No salt.  
> **en_h3** Still dinner.  
> **en_h2** Whoa. Which three?  
> **en_h3** Rain, more rain, and a bus pulling away without me. [pause] So I don't get homesick.  

**Después**

> **en_h2** Confession. Told my girl I was home. Was at a lock-in in London.  
> **en_h3** With me, unfortunately.  
> **en_h2** Sent her a photo of my pillow.  
> **en_h3** Which was the pub's bar towel.  
> **en_h2** Good angle.  
> **en_h3** Then she asked for a goodnight video.  
> **en_h2** Lay on the pool table.  
> **en_h3** Under a snooker lamp, pretending to yawn.  
> **en_h2** She bought it.  
> **en_h3** She did. Until the landlord shouted «last pint, sweetheart» in the background.  
> **en_h2** Said it's the TV.  
> **en_h3** He walked in shot and kissed your forehead. She's asked who the sweetheart is.  

#### `seg_01M8YVX9XXFARAF4AGG72CNVKF` · riff · `bit`

`hypothetical` · `dinosaurs-never-died/hot_take` → `adult_life` · `dispensary-loyalty-birthday/fake_ad`

**Antes**

> **en_h2** T. rex at the window. Best customer. Tiny arms. Can't reach his change. Every time. «Keep it.» Ain't a choice. Drive-thru girl bought a boat.

**Después**

> **en_h2** Forgot your anniversary again? Dispensary Daddy. We remember for you. Text her. Send gummies. Spell her name right. Premium, our budtender tells her she looks tired but cute. Deluxe, he stays. Warning. He remembers more than you. [pause] Six years in. They're very happy. You get the reward points.

#### `seg_01M8X3MN4P0CQD22P6ASJGDJ21` · fake_ad · `bit`

`hypothetical` · `horse-sized-duck/call_in` → `adult_life` · `confession-secret-storage-unit/ranking`

**Antes**

> **en_h2** Caller. Pete from Boise. Fighting the horse-size duck. Wrong. Introducing Duck Loaf. One giant bread. Duck calms right down. Hundred tiny horses want some too? Sold separately. Hundred little loaves. Pete bought the one. Update. Pete's up a tree. Duck's full. Horses brought a tiny ladder.

**Después**

> **en_h2** Weird stuff in a storage unit. Ranked. Three, wedding dress. Not hers. Two, a pole. Installed. One, a mannequin of me. Wearing my lost hoodie. Premium, it had candles. [pause] Called her. She said it listens better. Can't even argue.

#### `seg_01M8YA3741893ZZXWFP91S1Q7B` · fake_ad · `dialogue`

`hypothetical` · `living-in-a-video-game/ranking` → `adult_life` · `gym-shorts-rip-on-camera/fake_ad`

**Antes**

> **en_h2** Game Vacations. Three packages, ranked.  
> **en_h1** Lay it on me.  
> **en_h2** Three. Mario. Lot of pipes.  
> **en_h1** Two.  
> **en_h2** GTA. Bring insurance.  
> **en_h1** Number one better be paradise.  
> **en_h2** Animal Crossing.  
> **en_h1** Where you wake up owing a raccoon? That's low-key my real life.  
> **en_h2** Premium.  
> **en_h1** What premium do?  
> **en_h2** You're the raccoon.  
> **en_h1** Oh. Then run me my money, nephew.  

**Después**

> **en_h2** Split your shorts at the gym? Rip Kit.  
> **en_h1** What come in it?  
> **en_h2** Tape. Towel. Fake injury.  
> **en_h1** Premium?  
> **en_h2** Man walks behind you. Matching your steps.  
> **en_h1** Real close.  
> **en_h2** Real close. All the way to the car.  
> **en_h1** Deluxe.  
> **en_h2** He rips his too. Solidarity.  
> **en_h1** Fine print, nephew.  
> **en_h2** [pause] Y'all been trending as a couple since leg day.  

#### `seg_01M8YVX9QK6SC7D62NBWP6WFD5` · call_in · `dialogue`

`hypothetical` · `lottery-first-purchase/nostalgia` → `adult_life` · `new-york-broker-fee-date/call_in`

**Antes**

> **en_h1** «That machine at the skating rink still owe me a dollar.»  
> **en_h2** Who's this?  
> **en_h1** Lucille on line one. At ten, she swore if she ever hit the lotto, she gon' buy it.  
> **en_h2** She hit?  
> **en_h1** Eight hundred dollars in April. Rink was closing. She bought the whole machine.  
> **en_h2** Revenge.  
> **en_h1** Dragged it up two flights. Plugged it in. Fed it a dollar.  
> **en_h2** And?  
> **en_h1** [pause] Kept it.  

**Después**

> **en_h1** Line one, Tasha in Brooklyn. Dude on her date said he can get her a one bedroom.  
> **en_h2** Terms.  
> **en_h1** Fifteen percent. And a second date.  
> **en_h2** See it.  
> **en_h1** She saw it. It's his mama's.  
> **en_h2** Mama there.  
> **en_h1** Mama there, frying plantains, asking about her credit.  
> **en_h2** Score.  
> **en_h1** Seven forty.  
> **en_h2** Whoa.  
> **en_h1** [pause] Mama said never mind the apartment, marry him. She'll waive the fee.  

#### `seg_01M8X395164RW98C8QJD09ZW51` · riff · `bit`

`hypothetical` · `lottery-first-purchase/ranking` → `adult_life` · `work-trial-unpaid-shift/ranking`

**Antes**

> **en_h2** Lottery money. First buys, ranked. Three, second fridge. Two, dude to open my chips. One. Tiny man who follows me around saying «yeah». So I can rest. Held auditions. Twelve guys. Too much energy. Then my mama tried out. [pause] Said it with attitude. She got the job.

**Después**

> **en_h2** Worst unpaid trials. Ranked. Three, car wash. Two, haunted house. Got punched by a grandma. One, strip club. Trial shift. No pay. Tips go to training. [pause] Trained nine hours. Owe them forty dollars and one pair of boots.

#### `seg_01M8YASGFTE2KVEWH9AY82G5WK` · exchange · `dialogue`

`hypothetical` · `mars-colony-jobs/fake_ad` → `adult_life` · `debt-reminder-with-emoji/would_you_rather`

**Antes**

> **en_h1** Now hiring on Mars. Chief Window Looker. You stare at red rocks and say «mm».  
> **en_h2** Applied.  
> **en_h1** How the interview go?  
> **en_h2** «Mm.»  
> **en_h1** Oh, they gon' love you. We also need a man to knock on the dome and see who answer.  
> **en_h2** Yours.  
> **en_h1** First shift, somebody knocked back.  
> **en_h2** Who.  
> **en_h1** Real polite little dude. Say he been here a while and our rover on his lawn.  
> **en_h2** HOA.  

**Después**

> **en_h1** Rather. Your debt collector send a heart, or your ex send a invoice?  
> **en_h2** Heart.  
> **en_h1** Heart from a man named Bruno with a bat.  
> **en_h2** Invoice.  
> **en_h1** Itemized. «Emotional labor, nine hundred.»  
> **en_h2** Pay what.  
> **en_h1** Line two. «Faking it, six months.»  
> **en_h2** ...  
> **en_h1** Nephew, you got a discount for enthusiasm.  
> **en_h2** Dispute.  
> **en_h1** She attached receipts. And Bruno. Bruno's her new man.  

#### `seg_01M8X2K1XTWQE2MVBRS7M0ZRCX` · skit · `bit`

`hypothetical` · `mind-reading-at-a-party/ranking` → `adult_life` · `roommate-sounds-on-record/nostalgia`

**Antes**

> **en_h1** If I could read minds for one hour at the family cookout, here go my top three. Number three, my auntie, thinking about who ain't bring ice. Number two, my cousin, rehearsing how to ask me for twenty dollars. Number one, grandma. Looking me dead in the eye, thinking, «This boy can read minds.» [pause] Then she thought, «Good. Go get the ice.»

**Después**

> **en_h1** Back when I had a roommate, you had to turn the TV all the way up. We had a whole system. Sock on the knob, wrestling on loud. One night he came home to the sock and the wrestling, waited four hours on the stairs. I was just really into the match, nephew. [pause] He still won't believe me. He thinks I got a thing for The Rock.

#### `seg_01M8YW98GF0RY7BF77AJH6KANY` · fake_ad · `bit`

`hypothetical` · `one-app-forever/call_in` → `adult_life` · `ex-emergency-contact/fake_ad`

**Antes**

> **en_h2** «Oh-seven-seven-three-four.» Man kept one app. Calculator. Sent that to his girl. She flipped the phone. «Hello.» Now she thinks he's deep.

**Después**

> **en_h2** Ex still your emergency contact? Upgrade to Emergency Stranger. Big man. Shows up. Cries like he missed you. Premium whispers «I never stopped.» In front of the nurse. Deluxe fights your ex in the lobby. Fine print. He meant it. [pause] He's been in my bed since Sunday. Says it's still an emergency.

#### `seg_01M8Y9RVYTYN6PJE1NAE2XX1A3` · fake_ad · `dialogue`

`hypothetical` · `one-app-forever/would_you_rather` → `adult_life` · `date-at-the-usual-bar/fake_ad`

**Antes**

> **en_h1** One app forever. Would you rather keep the map or the camera? Trick question. Get Pocket Marvin.  
> **en_h3** And what does he do?  
> **en_h1** He's one app. Real dude. You ask, he figure it out.  
> **en_h3** Directions?  
> **en_h1** «Left where the video store used to be.»  
> **en_h3** Weather?  
> **en_h1** «Look out the window.»  
> **en_h3** Camera?  
> **en_h1** He draw you.  
> **en_h3** Oh, that's quite flattering. And can he do my banking?  
> **en_h1** Marvin say he got it. Ain't nobody seen Marvin since.  

**Después**

> **en_h1** Taking date number nine to the same bar? Get Amnesia Tab, for your bartender.  
> **en_h3** And what does it do to him?  
> **en_h1** He forget your face, your order, and last Friday.  
> **en_h3** Premium?  
> **en_h1** He greets you like a first timer. «Never seen this fine gentleman.»  
> **en_h3** Deluxe.  
> **en_h1** He say it to your face while holding your jacket.  
> **en_h3** Side effects?  
> **en_h1** He forgot his own wife.  
> **en_h3** Oh, that's grim.  
> **en_h1** She's been drinking free at table four. Now she the one on dates.  

#### `seg_01M8YW5GM9HC33YA9N0DHJRY2Y` · exchange · `dialogue`

`hypothetical` · `one-food-forever/nostalgia` → `adult_life` · `chargeback-for-bottle-service/mock_news`

**Antes**

> **en_h2** Ninth grade. Ramen only. Whole month. Wager.  
> **en_h1** Wager for what?  
> **en_h2** Five dollars.  
> **en_h1** A month, for five dollars?  
> **en_h2** Chicken flavor.  
> **en_h1** You make it?  
> **en_h2** Day thirty. Drank the last broth.  
> **en_h1** Your homeboy pay up?  
> **en_h2** Ain't had five.  
> **en_h1** What he give you?  
> **en_h2** [pause] Ramen.  

**Después**

> **en_h1** Breaking. A man's disputing a bottle charge on grounds of possession.  
> **en_h2** Demon.  
> **en_h1** Tequila.  
> **en_h2** Evidence.  
> **en_h1** Video of him speaking in a voice nobody knows.  
> **en_h2** Saying.  
> **en_h1** «Bring two more, and put it on me.»  
> **en_h2** Bank.  
> **en_h1** Bank sent an investigator to the club.  
> **en_h2** Findings.  
> **en_h1** Investigator done put three bottles on his own card. Now it's a class action.  

#### `seg_01M8X3XDA1B8DK4YP3W51F0R75` · riff · `bit`

`hypothetical` · `one-food-forever/ranking` → `adult_life` · `drunk-tab-mystery/fake_ad`

**Antes**

> **en_h2** Forever food, ranked. Three, tacos. Two, ramen. One, cereal. Breakfast, lunch, dinner. London says that's tragic. Brings me a roast. Gravy and all. «That's real food.» Aight. Took the gravy. Poured it on the cereal. She had to step outside.

**Después**

> **en_h2** Scared to open the tab? Hire Receipt Reader. Woman in glasses. Reads it soft. Candle lit. «Forty dollars. Karaoke bribe.» Premium holds your hand at the strip club line. Warning. She gasped. [pause] Page two. Wedding deposit. She asked who the lucky girl is. Neither one of us knows.

#### `seg_01M8YAYD43VG4CSRM8Z059C6PP` · fake_ad · `bit`

`hypothetical` · `reality-show-survival/fake_ad` → `adult_life` · `walk-of-shame-dog-disguise/call_in`

**Antes**

> **en_h1** Which reality show you surviving? We got a quiz, three results. One, you outlast the island. Two, you get a rose and a villa. Three, you get voted out your own living room. I took it. Got three. Took it again, lied on every question. Three. Third time it ain't even give a result. A man just showed up and carried out my chair.

**Después**

> **en_h1** Tre called from a stairwell in Oakland. He borrowed his date's dog so the walk home look innocent. Little pug. Dog knew a different route. Took him to three other buildings, scratched at every door, and a woman answered each one calling the dog by name. [pause] Tre say the pug got a better dating life than him, and now he's carrying its overnight bag.

#### `seg_01M8Y9JC31T0F8JNV1JGAA6T7M` · skit · `dialogue`

`hypothetical` · `robot-replaces-a-host/hot_take` → `adult_life` · `debt-reminder-with-emoji/roast`

**Antes**

> **en_h2** Robot did your shift.  
> **en_h1** Hot take, he ain't gonna last. Machine can't chill.  
> **en_h2** Napping.  
> **en_h1** On my couch?  
> **en_h2** Said «cuz».  
> **en_h1** Oh, nah. He got the pace?  
> **en_h2** Slower.  
> **en_h1** Can't nobody be slower than me.  
> **en_h2** Still finishing Tuesday.  
> **en_h1** That's a gifted young man. I gotta learn from him.  

**Después**

> **en_h2** You owe me. You send hearts.  
> **en_h1** Appreciation.  
> **en_h2** Fire emoji on Tuesday.  
> **en_h1** That request was hot.  
> **en_h2** Kiss face.  
> **en_h1** Man, you looked good asking.  
> **en_h2** Then a eggplant.  
> **en_h1** Slip of the thumb.  
> **en_h2** On a payment request.  
> **en_h1** ...  
> **en_h2** Eighty dollars. What's the eggplant?  
> **en_h1** Collateral, nephew.  

#### `seg_01M8YA947RGHV3TPS8AGJ6DCRG` · fake_ad · `bit`

`hypothetical` · `teleport-to-last-meal/would_you_rather` → `adult_life` · `date-at-the-usual-bar/hot_take`

**Antes**

> **en_h1** Would you rather walk home, or only teleport to the last place you ate? Don't walk. Get Pocket Cracker. Eat one on your own couch before you leave, and you got a free ride home all night. Worked beautiful till Friday, when a lady at the front desk handed me a mint. [pause] So I live at the dentist now. They real nice. They floss me at bedtime.

**Después**

> **en_h1** Hot take, y'all. Taking a new date to your regular spot is like bringing her to meet your parents. Bartender your daddy. Waitress your mama. And the dude asleep at the end is your uncle, who been there. Last one, the staff asked her intentions. [pause] She got approved. They kept her. I'm barred on weekends.

#### `seg_01M8X340SNWWW7HDQ3WF5PCRG2` · riff · `bit`

`hypothetical` · `time-machine-one-trip/fake_ad` → `adult_life` · `gym-spotter-misread/call_in`

**Antes**

> **en_h2** Time Machine Express. One trip. Buy Bitcoin in twenty ten, or watch Queen at Live Aid in eighty-five? I took Bitcoin. Bought a mountain of it. Wrote the password on a napkin. Came home rich. [pause] Napkin's still in twenty ten. Should've seen Queen. Time Machine Express. No second trips.

**Después**

> **en_h2** Caller. Dee. Spotted a man at the gym. He started moaning. «Yeah, harder.» She added plates. He yelled «stop». She thought safe word. Added more. [pause] He's in a brace now. Asked her out. Wants the same program. Fridays.

#### `seg_01M8X2W88M6TNZDS1PJRXC8PAK` · fake_ad · `bit`

`hypothetical` · `useless-superpower/hot_take` → `adult_life` · `high-at-self-checkout/fake_ad`

**Antes**

> **en_h2** Best superpower. Invisible, only when nobody's looking. Fight me. No pressure. No villains. Get yours at Houston Powers. Nine ninety-nine. Comes with a certificate. Full refund if you prove it don't work. Nobody has. Can't. I'm using mine right now. It's radio. Y'all can't see me. Working great.

**Después**

> **en_h2** Too high to checkout? Kiosk Cuddle. Padded wall around the scanner. Soft lights. Machine says «you're doing great». Premium weighs your feelings. Deluxe, it lets one banana go free. Warning. Man fell in love. Visits daily. [pause] Brought flowers. Scanned 'em. It said unexpected item.

#### `seg_01M8Y9JC4XK3CWXSFB31YSWXX3` · exchange · `dialogue`

`hypothetical` · `useless-superpower/nostalgia` → `adult_life` · `bouncer-recognizes-work-badge/nostalgia`

**Antes**

> **en_h1** As a kid I had one superpower. I could find the remote, but only after the show ended.  
> **en_h3** I've got one. I think of the perfect comeback exactly nine years late.  
> **en_h1** Still working?  
> **en_h3** Beautifully. One arrived yesterday, for a girl called Shannon.  
> **en_h1** What she say back then?  
> **en_h3** That my backpack was enormous.  
> **en_h1** Uh oh. Nine years in the oven. What you got?  
> **en_h3** [pause] «So's your face.» I've already sent it.  

**Después**

> **en_h1** Used to get in any club with a fake name and a nice shirt.  
> **en_h3** Did you? What name?  
> **en_h1** Doctor Smooth.  
> **en_h3** Oh, dear. Did it ever fail?  
> **en_h1** Bouncer was my old math teacher.  
> **en_h3** Stop.  
> **en_h1** Said show your work.  
> **en_h3** And did you?  
> **en_h1** Did long division on the sidewalk in a silk shirt. Line watched.  
> **en_h3** Did he let you in?  
> **en_h1** [pause] Said remainder gotta wait outside. The remainder was my date.  

#### `seg_01M8X2K21SPGW4KTM258ZK3V1Q` · fake_ad · `bit`

`hypothetical` · `world-record-attempt/would_you_rather` → `adult_life` · `ex-emergency-contact/would_you_rather`

**Antes**

> **en_h1** Want a world record without leaving your chair? Record Starter Kit. Pick your fighter. Forty hats, or the world's longest high-five. I took the high-five. We on day three. Me and the pizza man. He got other deliveries. He crying. I done told him history don't care about pepperoni. Record Starter Kit. Hand lotion sold separately.

**Después**

> **en_h1** Two choices, and neither one cute. The hospital calls your ex 'cause she still your emergency contact, or it calls your current girl and she brings your ex. I'ma take the first one. Tried the second. They compared notes in the waiting room, cuz. By the time I woke up they'd voted. [pause] I'm not allowed to go home with either one, so the nurse got me.

### Desde `food_travel` (19)

#### `seg_01M8X2W88W9W40K6K9J3MX4J3W` · exchange · `dialogue`

`food_travel` · `airport-food-prices/hot_take` → `adult_life` · `two-first-dates-one-venue/hot_take`

**Antes**

> **en_h2** Airport food should cost more.  
> **en_h3** I paid seven dollars for a bottle of water.  
> **en_h2** Shorter line.  
> **en_h3** Eleven for a sandwich with one tomato. It was a very sad tomato.  
> **en_h2** You tip?  
> **en_h3** The tomato?  
> **en_h2** Cashier.  
> **en_h3** [sighs] Twenty percent. I panicked.  
> **en_h2** That's why it's eleven.  

**Después**

> **en_h3** Hot take. Two first dates in one night is just efficient.  
> **en_h2** Same place?  
> **en_h3** Same sushi bar. One at seven, one at nine.  
> **en_h2** Nine showed early.  
> **en_h3** So I told seven that nine was my brother.  
> **en_h2** Brother.  
> **en_h3** And told nine that seven was my careers adviser.  
> **en_h2** And.  
> **en_h3** Brother and careers adviser got on terribly well.  
> **en_h2** Cold.  
> **en_h3** They're on their third date. I'm still sat there, with a lot of sushi and my own advice.  

#### `seg_01M8YB34NTDWRGT05991EFPKTJ` · exchange · `dialogue`

`food_travel` · `airport-food-prices/nostalgia` → `adult_life` · `las-vegas-resort-fee-morning/nostalgia`

**Antes**

> **en_h1** Back in oh-one you could walk through the airport with a whole cooler.  
> **en_h2** Peaceful.  
> **en_h1** Now nine outta ten sandwiches at gate B ain't never been bought.  
> **en_h2** Says who.  
> **en_h1** Me. I been watching 'em.  
> **en_h2** Tenth.  
> **en_h1** Tenth one, a man bought in a panic and can't face it.  
> **en_h2** Still wrapped.  
> **en_h1** He carrying it round like a newborn. Last I heard they both missed the flight.  
> **en_h2** Beautiful.  

**Después**

> **en_h1** Back in oh-three, Vegas resort fee was nine dollars and a headache.  
> **en_h2** Cheap.  
> **en_h1** Now they bill you for the towel you cried in.  
> **en_h2** You cried.  
> **en_h1** Man lost his rent on roulette, nephew.  
> **en_h2** Red.  
> **en_h1** Black. Then he married the dealer for the discount.  
> **en_h2** Get it?  
> **en_h1** Fifteen percent off.  
> **en_h2** The fee.  
> **en_h1** [pause] Nah, the divorce. She charged a resort fee on that too.  

#### `seg_01M8YV8W8NVD51PDJ0V91G39TH` · fake_ad · `bit`

`food_travel` · `all-inclusive-buffet/confession` → `adult_life` · `gym-spotter-misread/fake_ad`

**Antes**

> **en_h1** I get lost at them all-inclusive buffets. So we selling Buffet Sherpa. Dude carry your plates up Dessert Mountain. Had mine three days. He set up base camp by the crepe man. Yesterday he radioed down, say he can't feel his tongs, go on without him. So I took his shrimp, planted a little umbrella up top, and told the whole resort I did it solo.

**Después**

> **en_h1** Can't tell if your spotter flirting or fearing? Try Spot Translator. Clip it on the bar. «You got this» come out as «please drop it». «One more» come out as «she's single». Premium reads the grunts. Fine print, cuz. It got one wrong. [pause] Dude said «you're crushing me». I took it as a compliment for a whole minute.

#### `seg_01M8YA949W2TMVFWJHTN22WVQA` · call_in · `dialogue`

`food_travel` · `american-portions-uk-eyes/fake_ad` → `adult_life` · `dispensary-loyalty-birthday/call_in`

**Antes**

> **en_h2** Caller. Liv from London. Ordered nachos. In Houston.  
> **en_h3** Oh, no. Has she finished?  
> **en_h2** Day two.  
> **en_h3** Right, she needs a Portion Porter. A kind man who helps you carry it home.  
> **en_h2** Got one.  
> **en_h3** And how's he coping?  
> **en_h2** Called backup.  
> **en_h3** Where's the backup?  
> **en_h2** Living in it. Has a pool.  
> **en_h3** That's bigger than my flat. Is there a spare corner chip?  

**Después**

> **en_h2** Caller. Priya. Visiting LA. Joined a dispensary.  
> **en_h3** Oh, love, is she all right?  
> **en_h2** Birthday text came.  
> **en_h3** That's sweet. When's her birthday?  
> **en_h2** Not today.  
> **en_h3** Then whose is it?  
> **en_h2** She told 'em. Edibles. Twice.  
> **en_h3** How many birthdays has she had this week?  
> **en_h2** Five.  
> **en_h3** And how old is she now?  
> **en_h2** [pause] Thirty-one. Feels every one.  
> **en_h3** [sighs] Can she lend me the third one? I want the cake.  

#### `seg_01M8YV2TT7JHYBA49SZEAB9STC` · riff · `bit`

`food_travel` · `american-portions-uk-eyes/would_you_rather` → `adult_life` · `mutual-friend-on-a-hookup/confession`

**Antes**

> **en_h3** Would you rather a British large drink or an American small? I took the American small. Foolishly. It wouldn't fit in my bag, so I walked it to the bus, and it needed its own seat. The driver had a long look at it. Then he charged it a child's fare, and honestly, it's tall for its age.

**Después**

> **en_h3** Confession. I was at a bloke's flat when I spotted a framed photo on his shelf. Him and my best mate, arms round each other. I rang her mid-snog to ask. She said he's her ex, and then, «Is he still doing the thing with the ear?» [pause] He was. He did. I held the phone up so she could confirm it's the same ear.

#### `seg_01M8X24900NJFG2KEKSDPZMH5V` · call_in · `dialogue`

`food_travel` · `birthday-cake-flavors/hot_take` → `adult_life` · `birthday-table-deposit/hot_take`

**Antes**

> **en_h2** Tres leches. Number one. Automatic. Got one in the fridge for my birthday.  
> **en_h1** Ain't no automatic. A cake that need three kinds of milk got problems.  
> **en_h2** Good problems.  
> **en_h1** Red velvet don't need nobody.  
> **en_h2** Red velvet's just red.  
> **en_h1** [pause] Well. I gave yours a fair hearing.  
> **en_h2** Where's my cake.  
> **en_h1** Verdict's in, nephew. Automatic.  

**Después**

> **en_h2** Caller. Luis. Says whoever's birthday should pay the deposit.  
> **en_h1** On their own party? That's cruel, man.  
> **en_h2** He paid nine times.  
> **en_h1** Nine birthdays?  
> **en_h2** Nine friends. Same table.  
> **en_h1** Who got a birthday every month?  
> **en_h2** All of 'em. Different ID.  
> **en_h1** Hold up. Luis the only one real.  
> **en_h2** And the bouncer wants his.  
> **en_h1** [pause] What it say?  
> **en_h2** Nothing. He been using mine.  

#### `seg_01M8YA3722D34G9V64FQWAAPQE` · exchange · `dialogue`

`food_travel` · `breakfast-debates/hot_take` → `adult_life` · `edible-movie-plot/roast`

**Antes**

> **en_h2** Pancakes. Overrated.  
> **en_h1** Hold up. You going after the circle?  
> **en_h2** Waffle's got storage.  
> **en_h1** Storage for what, nephew?  
> **en_h2** Syrup. Every square.  
> **en_h1** That's a whole lotta planning before noon.  
> **en_h2** Fill each one. Level.  
> **en_h1** How long that take?  
> **en_h2** Till dinner.  
> **en_h1** And that one empty square in the middle, who that for?  
> **en_h2** [pause] Butter.  

**Después**

> **en_h1** This man got through a rom-com high and decided the wedding planner was a cop.  
> **en_h2** Suspicious.  
> **en_h1** Paused it. Took notes on your girl's feet.  
> **en_h2** Clues.  
> **en_h1** She wasn't even in the movie.  
> **en_h2** She was in the room.  
> **en_h1** Then you read her rights to her.  
> **en_h2** ...  
> **en_h1** She remain silent?  
> **en_h2** She asked for the handcuffs.  
> **en_h1** [pause] And that's when you called me, nephew? To ask how they work?  

#### `seg_01M8YWTWZPRXHBMDXVWWCYEY20` · exchange · `dialogue`

`food_travel` · `breakfast-debates/nostalgia` → `adult_life` · `ex-at-the-dog-park/nostalgia`

**Antes**

> **en_h1** Remember that tiny box of cereal in the variety pack?  
> **en_h2** Cut it open. Pour milk in.  
> **en_h1** Cardboard bowl. That was camping.  
> **en_h2** Leaked.  
> **en_h1** Every time, all over the table.  
> **en_h2** Fought for the frosted one.  
> **en_h1** And the plain bran sat there till August. Who ate that, man?  
> **en_h2** Dad.  
> **en_h1** He like it?  
> **en_h2** Said he loved it. Thirty years.  
> **en_h1** Hold up. Y'all never checked?  
> **en_h2** [pause] Checked Sunday. Hates it.  

**Después**

> **en_h1** Remember when the worst thing at the park was a flat frisbee?  
> **en_h2** Peaceful.  
> **en_h1** Last spring my ex rolled up with a new dude and a puppy.  
> **en_h2** Painful.  
> **en_h1** My old dog took one sniff of him and humped his leg.  
> **en_h2** Loyal.  
> **en_h1** For you, right? Standing up for daddy.  
> **en_h2** Nah.  
> **en_h1** Then why's he still at their house on weekends?  
> **en_h2** [pause] He likes the leg.  

#### `seg_01M8YA370DWKXEYMXF1F6D9XPQ` · fake_ad · `dialogue`

`food_travel` · `chopsticks-first-time/roast` → `adult_life` · `weed-smell-at-open-house/mock_news`

**Antes**

> **en_h3** Watching you with chopsticks is genuinely distressing, so I've hired you a Chopstick Chauffeur.  
> **en_h2** Don't need him.  
> **en_h3** You chased one soybean for eleven minutes.  
> **en_h2** Winning.  
> **en_h3** You stabbed it.  
> **en_h2** Got it.  
> **en_h3** It was in the next booth. A woman screamed. The Chauffeur just collects your food and delivers it.  
> **en_h2** Does he blow on it?  
> **en_h3** Only on the premium.  
> **en_h2** [pause] Premium.  

**Después**

> **en_h3** News from an open house in Sheffield. A buyer has noticed a very strong smell of skunk.  
> **en_h2** Source.  
> **en_h3** Agent blames an actual skunk.  
> **en_h2** In Sheffield.  
> **en_h3** He's brought one in. In a carrier. As evidence.  
> **en_h2** Committed.  
> **en_h3** The skunk's calm, glassy and eating crisps.  
> **en_h2** High.  
> **en_h3** Off its face. It's put in an offer.  
> **en_h2** Cash.  
> **en_h3** Under asking. It's holding out till the sellers throw in the bong.  

#### `seg_01M8Y9JC39JF8WK76MRFP4Q6MK` · riff · `bit`

`food_travel` · `cilantro-wars/nostalgia` → `adult_life` · `landlord-showing-during-breakup/confession`

**Antes**

> **en_h2** Taco night. My little brother. Hates cilantro. So Mom hid it. In the rice. In the beans. In the birthday cake. Found it every time. Like a airport dog. Years go by. Brother's grown. Needs work. [pause] Airport hired him. Cute little vest.

**Después**

> **en_h2** Confession. Broke up in the shower. Landlord brought a showing in. We stayed behind the curtain. Fighting quiet. Man opened it to show the water pressure. Turned it on. [pause] Couple said great pressure. Landlord said great couple. We got a lease renewal and a towel.

#### `seg_01M8X3XD5S3BMYSS7JAQZ9N5NW` · exchange · `dialogue`

`food_travel` · `cold-delivery-fries/roast` → `adult_life` · `gym-shorts-rip-on-camera/roast`

**Antes**

> **en_h1** This man reheat cold fries with a hair dryer.  
> **en_h2** Works.  
> **en_h1** It's pink. It got a diffuser.  
> **en_h2** Borrowed.  
> **en_h1** From our London girl.  
> **en_h2** She knows.  
> **en_h1** She do not know. She been asking all week why her curls smell like salt.  
> **en_h2** Compliment.  
> **en_h1** She said a seagull followed her to the bus.  
> **en_h2** Quality seagull.  

**Después**

> **en_h1** This man ripped his shorts squatting and kept filming.  
> **en_h2** Content.  
> **en_h1** You had drawers on with the days of the week.  
> **en_h2** Organized.  
> **en_h1** It was Friday. The drawers said Tuesday.  
> **en_h2** ...  
> **en_h1** Nephew, the comments ain't about your form.  
> **en_h2** Got views.  
> **en_h1** Nine hundred thousand. Your dentist commented.  
> **en_h2** Said.  
> **en_h1** [pause] Floss. And he ain't talking about your teeth.  

#### `seg_01M8YX0EQZ4SSZ17D5YG724JC7` · fake_ad · `bit`

`food_travel` · `hot-sauce-challenge/mock_news` → `adult_life` · `finish-line-cramp/call_in`

**Antes**

> **en_h2** News. Man sweats at mild. Doctors stumped. Report brought to you by Salsa Zero. It's water. In a salsa jar. Angry pepper on the label. Eat it in public. Look fearless. Our man tried it. Cried anyway. Read the label.

**Después**

> **en_h2** Caller. Marcy. Mid-act. Both calves. At once. Can't move. Partner called nine one one. Dispatcher asked position. He described it. Twice. Dispatcher put him on speaker for the whole room. [pause] Paramedics showed up with a diagram. They'd drawn it to be sure.

#### `seg_01M8X2K24TVMDFARRJ8X3KCZ8V` · fake_ad · `bit`

`food_travel` · `overpacker-vs-backpack/ranking` → `adult_life` · `roommate-sounds-on-record/ranking`

**Antes**

> **en_h2** Overpacker? Get Suitcase Coach. He ranks your junk. Number three, the second pair of boots. Gone. Number two, the iron. Gone. Number one, six hoodies. Coach says wear 'em. All six. Houston. July. Made it to the gate. Airline charged me for two seats. Suitcase Coach.

**Después**

> **en_h2** Noises through the wall. We'll rank yours. Call Wall Critic. Number three, the headboard. Basic. Number two, the one yelling his own name. Number one, silence, then «sorry». Premium sends a judge with a score card. Fine print. Judge is your roommate. [pause] He gave you a four. For effort.

#### `seg_01M8Y9JC54HBB88H8EWV0WK7HR` · fake_ad · `bit`

`food_travel` · `passport-photo/confession` → `adult_life` · `weed-smell-at-open-house/hot_take`

**Antes**

> **en_h2** Confession. Passport photo came out looking wanted. So I made Photo Crew. One dude holds your eyebrows up. One dude tilts your chin. Looked amazing. Calm. Rested. Passport office loved it. Airport. Man checks the picture. Checks me. [pause] Asks where's the other two. Can't fly without 'em. Had to book a row.

**Después**

> **en_h2** Hot take. A smelly house is a bonus. So. Contact High Realty. Every showing, free. Walk in. Love the carpet. Love the sink. Love the agent. Sign in nine minutes. Warning. Buyers come to around Wednesday. [pause] One bought the same house twice. He thinks it's got a twin.

#### `seg_01M8X340WBR0J4403B6JG56CXX` · exchange · `dialogue`

`food_travel` · `passport-photo/nostalgia` → `adult_life` · `ex-emergency-contact/nostalgia`

**Antes**

> **en_h1** My first passport picture, man told me don't smile. I came out looking like I owe somebody money.  
> **en_h3** Mine was in a booth at the post office. The curtain didn't shut, and a stranger leant in.  
> **en_h1** He make the picture?  
> **en_h3** Just his elbow. It's been on my passport for years.  
> **en_h1** They ask about it at the border?  
> **en_h3** No, he goes straight through. I get all the questions.  
> **en_h1** Y'all been a lot of places together.  
> **en_h3** [sighs] He got upgraded to business in Rome. I didn't.  

**Después**

> **en_h1** Remember when your emergency contact was your mama's house phone?  
> **en_h3** And she always picked up.  
> **en_h1** Now mine's a ex from twenty nineteen.  
> **en_h3** Why haven't you changed it?  
> **en_h1** The form's long.  
> **en_h3** It's two boxes, you liar.  
> **en_h1** Aight, I like hearing she rushed over.  
> **en_h3** Does she, though?  
> **en_h1** Last time she brought her new man and a clipboard.  
> **en_h3** What for?  
> **en_h1** [pause] He wanted to know who gets my speakers if it go bad.  
> **en_h3** [sighs] Put me down. I've been after that left one for ages.  

#### `seg_01M8X3XD82B30H7TBWQBT23R1Z` · exchange · `dialogue`

`food_travel` · `photographing-every-plate/hot_take` → `adult_life` · `two-first-dates-one-venue/ranking`

**Antes**

> **en_h1** That friend who shoot every plate? Hero. Without him you forget what you ate.  
> **en_h2** Disagree.  
> **en_h1** Name one time it hurt you.  
> **en_h2** Soup.  
> **en_h1** Respect the soup.  
> **en_h2** Forty angles. Got a skin on it.  
> **en_h1** Skin is texture.  
> **en_h2** London ate yours.  
> **en_h1** While I was lighting it?  
> **en_h2** Whole bowl.  
> **en_h1** But I still got the picture, so who really ate?  

**Después**

> **en_h1** Ways to handle two dates at one spot. Third, run.  
> **en_h2** Rookie.  
> **en_h1** Second, say you're the waiter at table two.  
> **en_h2** Apron.  
> **en_h1** Man brought an apron?  
> **en_h2** Always.  
> **en_h1** Then what's first, nephew?  
> **en_h2** Seat 'em together.  
> **en_h1** They gon' kill you.  
> **en_h2** Split the bill three ways.  
> **en_h1** You been doing this. That's why you got a loyalty card here.  

#### `seg_01M8YWTX490NFBEJV2JY06EYAK` · fake_ad · `bit`

`food_travel` · `pineapple-pizza/fake_ad` → `adult_life` · `confession-fake-alarm/hot_take`

**Antes**

> **en_h1** Y'all keep fighting over pineapple pizza, so here come Peace Slice. One half pineapple, one half plain, and a tiny wall down the middle. Comes with a guard. Guard take no sides. Fine print, cuz, guard get hungry round ten, and he been seen eating the wall.

**Después**

> **en_h1** Hot take, y'all. A fake emergency call is the most romantic thing a friend can do. My boy called me mid date, told me his house on fire. I said let it burn, she funny. Called again, said his hair on fire. I said you got a hat. [pause] Turn out it was real. He at dinner with us now, no eyebrows, and she like him better.

#### `seg_01M8YBXVG4H1HDVCV6BVDTS044` · riff · `bit`

`food_travel` · `rental-house-rules/would_you_rather` → `adult_life` · `night-bus-sequin-commute/roast`

**Antes**

> **en_h2** Rental rules. Rather. Mow the lawn. Or fold towel swans. Swans. Folded one. Looked lonely. Folded nine. Family. Gave 'em names. Checkout day. Host says leave no trace. Can't. Denise just had a baby.

**Después**

> **en_h2** London took the night bus home in a borrowed feather boa. Shedding. Whole top deck sneezing. Man proposed to her through a mouthful of pink. She said yes till Zone three. Got off at Zone four. Left him the boa. [pause] He wears it to work. He's in HR. People are asking.

#### `seg_01M8X3952F8EKBJAFZ63PH9F8N` · exchange · `dialogue`

`food_travel` · `secret-menu-orders/hot_take` → `adult_life` · `coat-check-wrong-pocket/ranking`

**Antes**

> **en_h3** Controversial. There's no secret menu, you're just bothering a teenager.  
> **en_h2** Ordered a «Houston Eclipse».  
> **en_h3** That's not a thing.  
> **en_h2** Kid said «of course».  
> **en_h3** He panicked.  
> **en_h2** Brought two buns. Onion in the middle. Lights off.  
> **en_h3** Was it any good?  
> **en_h2** Yeah.  
> **en_h3** Right. Could you order me one? Very quietly.  

**Después**

> **en_h3** Worst things to find in the wrong coat, ranked. Third, a single sock.  
> **en_h2** Whose.  
> **en_h3** Second, a wedding ring and a hotel key card.  
> **en_h2** Messy.  
> **en_h3** First, a photo of me.  
> **en_h2** ...  
> **en_h3** A recent one. Asleep. In my own bed.  
> **en_h2** Call police.  
> **en_h3** I did. Then I found a note, «Your mum asked me to check you're eating.»  
> **en_h2** Mum.  
> **en_h3** She's seeing him. Fit coat, though. I'm keeping it as child support.  

### Desde `booth_banter` (10)

#### `seg_01M8X3MN1V9EC8WXXTK7RM0F7D` · fake_ad · `dialogue`

`booth_banter` · `aux-cord-control/mock_news` → `adult_life` · `confession-bought-own-drink/nostalgia`

**Antes**

> **en_h2** Breaking. London woman seizes booth aux.  
> **en_h3** Borrowed. For the afternoon.  
> **en_h2** Two hours of old UK garage. Witnesses tired from bouncing.  
> **en_h3** Sources say they looked radiant.  
> **en_h2** Sponsor. Aux Vault. Cable goes in. Locked with a code.  
> **en_h3** Is it eight, oh, eight?  
> **en_h2** [pause] Whoa.  
> **en_h3** Back to the studio, and back to me.  

**Después**

> **en_h3** My first time sending myself a drink, I was twenty-one and skint.  
> **en_h2** Paid how.  
> **en_h3** I didn't. Which is why I've started Sugar Stranger.  
> **en_h2** Pitch.  
> **en_h3** A man in a nice shirt sends you a drink on our account.  
> **en_h2** Premium.  
> **en_h3** He sends it, looks gutted, and tells your ex you turned him down.  
> **en_h2** Deluxe.  
> **en_h3** He actually fancies you.  
> **en_h2** Fine print.  
> **en_h3** He sends the invoice to your ex. Your ex has paid it twice.  

#### `seg_01M8X394TZSHKS92XPP6K4VTB3` · call_in · `dialogue`

`booth_banter` · `birthday-candle-wont-die/call_in` → `adult_life` · `birthday-table-deposit/confession`

**Antes**

> **en_h3** Happy birthday to you. Sorry, that's as loud as I go.  
> **en_h1** This candle won't die, girl. I done blew it out eleven times.  
> **en_h3** It's probably one of those relighting ones.  
> **en_h1** Ms. Dee on the line from Compton. She say wet your fingers and pinch it.  
> **en_h3** Is that safe?  
> **en_h1** She want a picture first. Okay. She say, «Baby, that's a battery candle.»  
> **en_h3** Oh.  
> **en_h1** I been blowing on a flashlight for ten minutes.  
> **en_h3** And doing brilliantly.  

**Después**

> **en_h3** Voice note. Callum's got a confession. He collected nine deposits for his own birthday table.  
> **en_h1** Good man. Where the table at?  
> **en_h3** There isn't one.  
> **en_h1** Uh oh. Where the money go?  
> **en_h3** A tattoo of a table.  
> **en_h1** He did not.  
> **en_h3** On his thigh. With nine little chairs.  
> **en_h1** So where everybody sitting Saturday?  
> **en_h3** He says one at a time.  
> **en_h1** [pause] Sign me up for chair four, cuz. I paid.  
> **en_h3** [sighs] Chair four's mine, and it's very close to the middle.  

#### `seg_01M8YBXVB2499GC6964TZE2FKC` · fake_ad · `dialogue`

`booth_banter` · `birthday-candle-wont-die/mock_news` → `adult_life` · `bouncer-recognizes-work-badge/mock_news`

**Antes**

> **en_h1** This just in. Man's birthday cake still lit since March.  
> **en_h3** Brought to you by Forever Flame, the candle that won't commit to a date.  
> **en_h1** Firefighters showed up.  
> **en_h3** They sang.  
> **en_h1** Folks on his street moving their birthdays to it.  
> **en_h3** He's turned forty-one twice off one wish.  
> **en_h1** What he wish for, though?  
> **en_h3** A candle that goes out. [pause] And Forever Flame doesn't do refunds.  

**Después**

> **en_h1** Breaking from a velvet rope. A bouncer done turned away his own dentist for sneakers.  
> **en_h3** Bold. Hasn't he got a filling due?  
> **en_h1** Due Monday.  
> **en_h3** So what happened Monday?  
> **en_h1** Dentist made him wear loafers to get in the chair.  
> **en_h3** No.  
> **en_h1** And a collared shirt. Said it's a upscale cleaning.  
> **en_h3** Did he get numbed?  
> **en_h1** Dentist said you ain't on the list.  
> **en_h3** He drilled him raw over a pair of trainers? I've never wanted a man so badly.  

#### `seg_01M8X2W85E8J1VDY9VM53V2R5K` · fake_ad · `dialogue`

`booth_banter` · `booth-food-order-whatever/would_you_rather` → `adult_life` · `double-date-breakup/would_you_rather`

**Antes**

> **en_h3** Tired of saying «whatever» and then hating every option? Try the Whatever Box.  
> **en_h2** What's in it?  
> **en_h3** Whatever.  
> **en_h2** Tacos or wings?  
> **en_h3** Neither, obviously.  
> **en_h2** Box says neither.  
> **en_h3** Oh. Tacos, then.  
> **en_h2** Box says too late.  
> **en_h3** [sighs] Could I have some of yours?  
> **en_h2** Whatever.  

**Después**

> **en_h3** Double date's broken up at the starters. Do you pick a side, or let Switzerland Sue do it?  
> **en_h2** Sue.  
> **en_h3** She agrees with both and finishes their wine.  
> **en_h2** Premium.  
> **en_h3** Sue gets off with one and phones you with notes on the other.  
> **en_h2** Which would you rather.  
> **en_h3** Pick a side. I'd pick his.  
> **en_h2** Why.  
> **en_h3** He's got the car.  
> **en_h2** Cold.  
> **en_h3** [pause] And the better arms. Sorry, Jess. Sue's already in the passenger seat.  

#### `seg_01M8X41P9RKEYKPD7RDTZFHSPN` · call_in · `dialogue`

`booth_banter` · `booth-horoscopes/fake_ad` → `adult_life` · `ex-at-the-dog-park/roast`

**Antes**

> **en_h1** Caller. Vanessa. Her horoscope app keep ruining her mornings.  
> **en_h2** Horoscope Bleep.  
> **en_h1** What's that do?  
> **en_h2** Covers the bad parts. Air horn.  
> **en_h1** She tried it. «Today your boss will, air horn.»  
> **en_h2** Surprise.  
> **en_h1** «In love, air horn, air horn, air horn.»  
> **en_h2** Premium's all horn.  
> **en_h1** Vanessa say she finally at peace.  
> **en_h2** Classic Libra.  
> **en_h1** How you know she a Libra?  
> **en_h2** Horn told me.  

**Después**

> **en_h1** Caller Monique wanna roast her ex. Dude borrowed a puppy to run into her.  
> **en_h2** Weak.  
> **en_h1** Walked up in a tight shirt, whistling.  
> **en_h2** Whose dog.  
> **en_h1** Rented. By the hour.  
> **en_h2** Broke.  
> **en_h1** Puppy peed on him and walked off with her.  
> **en_h2** Smart dog.  
> **en_h1** Now ex owe forty an hour on a dog he don't have.  
> **en_h2** Monique charging him sixty. For visits.  

#### `seg_01M8YVG00XK1VX7DXM2JFS1G81` · skit · `dialogue`

`booth_banter` · `booth-mascot/call_in` → `adult_life` · `bedroom-inflatable-mattress/call_in`

**Antes**

> **en_h2** Gail. Modesto. Lending us a mascot.  
> **en_h1** What kinda mascot?  
> **en_h2** Tortoise.  
> **en_h1** He on the way?  
> **en_h2** Left Tuesday.  
> **en_h1** How far Gail stay?  
> **en_h2** Ten minutes. Driving.  
> **en_h1** Tell her we sending a car, nephew.  
> **en_h2** Sent one.  
> **en_h1** So where that car at?  
> **en_h2** [pause] He passed it.  

**Después**

> **en_h2** Caller. Gail. Air mattress. Second night with him.  
> **en_h1** How it hold up?  
> **en_h2** Burst. Mid.  
> **en_h1** Mid what?  
> **en_h2** Mid.  
> **en_h1** Uh oh. Where he land?  
> **en_h2** Floor. Tailbone.  
> **en_h1** Aw, man. She drive him to emergency?  
> **en_h2** Nurse asked how.  
> **en_h1** What he say?  
> **en_h2** Camping.  
> **en_h1** In a studio apartment?  
> **en_h2** Nurse wrote «enthusiastic camping». Gail asked for a copy. It's framed.  

#### `seg_01M8X4CHY71X86D7X5ECWH6DQH` · exchange · `dialogue`

`booth_banter` · `booth-mascot/hot_take` → `adult_life` · `employee-discount-paycheck/roast`

**Antes**

> **en_h2** Booth mascot should be a goose.  
> **en_h1** A goose bite.  
> **en_h2** Security.  
> **en_h1** A goose gonna hiss at the sponsor.  
> **en_h2** Honest.  
> **en_h1** And who watching him on the weekend?  
> **en_h2** Intern.  
> **en_h1** Intern scared of ducks, man. Why you pushing this goose so hard?  
> **en_h2** Don't sit down.  
> **en_h1** Why not?  
> **en_h2** Egg.  

**Después**

> **en_h1** You work at that sneaker store and you're in debt to it.  
> **en_h2** Discount.  
> **en_h1** Nephew, they took your check straight back.  
> **en_h2** Efficient.  
> **en_h1** Your manager call you by your shoe size.  
> **en_h2** Nickname.  
> **en_h1** Your girl left, and you got her a pair at thirty off.  
> **en_h2** Closure.  
> **en_h1** She returned 'em.  
> **en_h2** Without the receipt. I had to buy 'em back.  

#### `seg_01M8YWTWZAQJKB2V6E8MCEQRJS` · skit · `dialogue`

`booth_banter` · `lost-and-found-box/nostalgia` → `adult_life` · `coat-check-wrong-pocket/hot_take`

**Antes**

> **en_h2** Remember school lost-and-found? Big cardboard box.  
> **en_h1** Smelled like wet jacket.  
> **en_h2** Lost my green hoodie. Fourth grade.  
> **en_h1** You get it back?  
> **en_h2** Saw it. Smaller kid. Wearing it.  
> **en_h1** Oh, nah. You say something?  
> **en_h2** Sleeves past his hands.  
> **en_h1** And?  
> **en_h2** He looked so happy.  
> **en_h1** That's a good heart, nephew.  
> **en_h2** Still check the box. See who needs one.  

**Después**

> **en_h2** Hot take. Wrong coat's a blind date.  
> **en_h1** How you figure?  
> **en_h2** Smell it. Read the receipts. Know everything.  
> **en_h1** What yours smell like?  
> **en_h2** Cocoa butter. Bad decisions.  
> **en_h1** Man, you in love with a jacket.  
> **en_h2** Texted the number in it.  
> **en_h1** Uh oh. Who answered?  
> **en_h2** A dude.  
> **en_h1** And?  
> **en_h2** We're going Saturday. He's wearing mine.  

#### `seg_01M8YV2TJ1Z24FDZJQRJ6BMH11` · exchange · `dialogue`

`booth_banter` · `lost-and-found-box/would_you_rather` → `adult_life` · `drunk-tab-mystery/ranking`

**Antes**

> **en_h1** Pick one outta lost-and-found. One roller skate, or them mystery keys.  
> **en_h2** Keys.  
> **en_h1** Keys to what?  
> **en_h2** Trying doors.  
> **en_h1** Anything open?  
> **en_h2** Silver hatchback.  
> **en_h1** That's my ride! That's my spare, I lost it in April.  
> **en_h2** Claim form.  
> **en_h1** For my own car?  
> **en_h2** Thirty days.  
> **en_h1** And what I'm supposed to get home on till then?  
> **en_h2** [pause] One skate.  

**Después**

> **en_h1** Mystery charges from last night, ranked. Third, a eighteen dollar tip to the coat rack.  
> **en_h2** Generous.  
> **en_h1** Second, thirty bucks for a rose. For who?  
> **en_h2** Bouncer.  
> **en_h1** Did he keep it?  
> **en_h2** Behind his ear.  
> **en_h1** And number one, nine hundred dollars to a saxophone man.  
> **en_h2** What he play.  
> **en_h1** My girl's whole voicemail, live.  
> **en_h2** [pause] Take her back?  
> **en_h1** Nah, she took him.  

#### `seg_01M8X3MMVSWD4G8P1G2N6NQKKE` · exchange · `dialogue`

`booth_banter` · `matching-outfits/fake_ad` → `adult_life` · `walk-of-shame-dog-disguise/roast`

**Antes**

> **en_h2** Same tracksuit.  
> **en_h1** Plum velour, nephew. I'm hurt. I got dressed special.  
> **en_h2** Get Twin Alarm. Sniffs out your fit from a block away.  
> **en_h1** Then what, it send the other man home?  
> **en_h2** Hands him a poncho.  
> **en_h1** And if the poncho man run into another poncho man?  
> **en_h2** [pause] Bigger poncho.  

**Después**

> **en_h2** You walked home in your date's golden retriever hoodie.  
> **en_h1** Disguise.  
> **en_h2** With a leash. No dog.  
> **en_h1** Dog had other plans.  
> **en_h2** Neighbor asked where he at. You barked.  
> **en_h1** In character, man.  
> **en_h2** Twice.  
> **en_h1** Aight, the second one was for confidence.  
> **en_h2** Her roommate filmed it.  
> **en_h1** She tag me?  
> **en_h2** [pause] As a rescue. Nine people want to adopt.
