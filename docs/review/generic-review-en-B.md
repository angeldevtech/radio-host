# Revisión de borradores genéricos en inglés, parte B

Rama `content/generic-review-en-B`. Alcance: `sorted(os.listdir('content/generic/en'))[54:]`, es decir, 55 archivos (de `baseline-78ddffb19228-comedy.json` a `station_id.json`), todos los segmentos en `draft`. Se aplica la revisión del dueño del 2026-12-06 a Overdrive FM (`en_h1` Mr. Smooth, `en_h2` Astro, `en_h3` Cherry).

## Resumen

- Borradores leídos: 855 (183 `generic`, 382 `dialogue`, 225 `bit`, 65 `station_id`); todos estaban en `draft`.
- Reescritos: 178 (156 por motivos de la revisión y 22 `station_id` con el nombre de la emisora o de un anfitrión). Los otros 677 se dejaron intactos.
- Se conservaron `id`, `kind`, personas, `targets`, `fits`, `tags` y `status: draft`; solo cambió el texto (y, en diálogos, el contenido y el número de turnos). No se creó ni se borró ningún segmento.
- `content/station/en/station.json` no se tocó (lo hace la otra parte).
- `cargo run -q -p radio_cli -- validate`: «Content validation passed». `content/coverage.json` no cambió.

## Conteo por motivo

Un segmento puede contar en más de un motivo.

| # | Motivo | Segmentos |
| --- | --- | --- |
| 1 | Trato entre anfitriones (etiquetas de origen) | 71 |
| 2 | Mensajes de oyentes sin canal | 41 |
| 3 | Historias inventadas contadas como propias | 41 |
| 4 | Escena atada a un momento | 24 |
| 5 | Premisa que no se entiende a la primera | 0 |
| 6 | Payoff de emergencia de baño | 2 |
| 7 | Fuera de personaje | 0 |
| 8 | Nombres hablables (`//`, `..`, `?`) | 0 |
| – | `station_id` con nombre de la emisora o anfitrión | 22 (de 65) |

Notas sobre los motivos:

1. Se reemplazaron las etiquetas de origen en tercera persona («our West Coast man», «Houston», «my London co-host», «London woman», «our London girl», «Your London homegirl») por Mr. Smooth, Astro y Cherry, o por nada. Houston sigue apareciendo cuando es una ciudad (tacos de LA, robotaxi de Houston, «Priscilla in Houston») y no una etiqueta para un anfitrión. «Polite Londoner» pasó a «Polite Guest» y un código promocional «Houston» pasó a «Astro».
2. Se aclaró el canal y el remitente («Text from…», «Got an iMessage from…», «Voice note from…», «Voicemail from…»). Los que ya decían «Caller», «Line two», «has rung in» o «Voice note from» se dejaron.
3. Las anécdotas largas e inventadas contadas como propias pasaron a hipótesis dirigida al oyente («Say you…», «Picture…», «Try this», «Here's how it goes», «Remember your first…?»), a mensaje de un oyente o a un ranking sin «a mí me pasó». Se dejaron los autorreproches breves y claramente de chiste (el gato que aprueba el outfit, el karaoke vetado, el perro con su propia silla, etc.).
4. Se quitaron «last night», «last Sunday», «Friday night», «On Friday», «Yesterday», «this autumn», «This year» y el conteo «Twenty-two years» cuando fechaban el guion. El hilo de Año Nuevo y el de Navidad de otros guiones es un tema, no una escena, y se dejó.
5. No encontré premisas que necesitaran una segunda escucha: los anuncios falsos de esta parte (Spotter, Squat Pass, Decoy Tourist, etc.) tienen una configuración clara y un remate único.
6. Dos payoffs de emergencia de baño (el pre-workout con llave del baño en dos guiones: `Squat Pass` y el diálogo del entrenador) cambiaron de remate: ahora el pre-workout se gasta en ordenar la despensa o las mancuernas. Se conserva el filo (gimnasio, humor adulto). Los chistes de baño de pasada (cola de baños en el desierto, «porta-potty», cuarto de baño como lugar) se dejaron.
7. Después de aplicar la prueba «¿suena a ese anfitrión?» a cada línea no hubo cambios por personaje en esta parte: las confesiones sinceras de Astro y las de Cherry ya salen exageradas o con autoburla seca.
8. No se encontró ningún título o nombre con `//`, `..` o `?` dentro de los textos. Los `...` que quedan son pausas de un turno o puntos suspensivos dentro de una frase.
9. `station_id`: de 65 se reescribieron 22 (7 de Mr. Smooth, 7 de Astro, 8 de Cherry). Usan «Overdrive FM» o el nombre del anfitrión, y juegan con «overdrive» en dos casos («Into overdrive», «That's Overdrive breathing»). En los otros se mantiene `{station}`; en tres de ellos se añadió el nombre del anfitrión.

## Doce ejemplos antes y después

### 1. `baseline-78ddffb19228-comedy` · `…8X01SMX3` · dialogue (trato entre anfitriones)

**Antes**

> **Cherry**: This just in. Our West Coast man has a flawless Yoda, and he's been hiding it for years.  
> **Astro**: Proof.  
> **Cherry**: The intern asked for Friday off. «Take it, you may not.»  
> **Mr. Smooth**: Slipped out.  
> **Astro**: Do it.  
> **Mr. Smooth**: I don't perform on demand. I'm a artist.  
> **Cherry**: Update. His landlord's just rung about the rent.  
> **Mr. Smooth**: «Pay it later, I will.»  
> **Cherry**: And he accepted that?  
> **Astro**: Hung up.  
> **Mr. Smooth**: Disrespected the elder, he did.  

**Después**

> **Cherry**: This just in. Mr. Smooth has a flawless Yoda, and he's been hiding it for years.  
> **Astro**: Proof.  
> **Cherry**: The intern asked for Friday off. «Take it, you may not.»  
> **Mr. Smooth**: Slipped out.  
> **Astro**: Do it.  
> **Mr. Smooth**: I don't perform on demand. I'm a artist.  
> **Cherry**: Update. His landlord's just rung about the rent.  
> **Mr. Smooth**: «Pay it later, I will.»  
> **Cherry**: And he accepted that?  
> **Astro**: Hung up.  
> **Mr. Smooth**: Disrespected the elder, he did.  

### 2. `baseline-80b1ff85eb07` · `…ZEXWJ794` · dialogue (mensaje de oyente sin canal)

**Antes**

> **Cherry**: Trey in Atlanta wants one of those couple names, like Bennifer, for him and his girlfriend, Ashley.  
> **Mr. Smooth**: Easy. Trashley.  
> **Cherry**: You said that dangerously fast.  
> **Mr. Smooth**: It was just sitting there, cuz.  
> **Cherry**: We're not calling a woman that on the radio. Flip it round. Ash… Trey.  
> **Mr. Smooth**: [pause] Oh, nah.  
> **Cherry**: Sorry. Sorry, Trey. Oh, he's replied. «Ashtray. Ordering the hoodies.»  

**Después**

> **Cherry**: Text from Trey in Atlanta. He wants one of those couple names, like Bennifer, for him and his girlfriend, Ashley.  
> **Mr. Smooth**: Easy. Trashley.  
> **Cherry**: You said that dangerously fast.  
> **Mr. Smooth**: It was just sitting there, cuz.  
> **Cherry**: We're not calling a woman that on the radio. Flip it round. Ash… Trey.  
> **Mr. Smooth**: [pause] Oh, nah.  
> **Cherry**: Sorry. Sorry, Trey. Oh, he's replied. «Ashtray. Ordering the hoodies.»  

### 3. `baseline-78ddffb19228-comedy` · `…WZ6HKNY4` · bit (historia inventada como propia)

**Antes**

> **Mr. Smooth**: Would you rather skydive screaming the whole way, or bungee and don't make a sound? I took silent. Grown man. Composed. Jumped. Nothing. Bounced. Still nothing. Instructor real impressed. Then upside down I watched my wallet leave my pocket. Y'all, they heard me in the next county. The rope tried to get away from me. I got a noise complaint from a bird.

**Después**

> **Mr. Smooth**: Would you rather skydive screaming the whole way, or bungee and don't make a sound? Say you pick silent. Grown man. Composed. You jump. Nothing. Bounce. Still nothing. Instructor real impressed. Then upside down you watch your wallet leave your pocket. Y'all, they hear you in the next county. The rope tries to get away from you. You get a noise complaint from a bird.

### 4. `baseline-78f9b009a017-comedy` · `…JNG22D2R` · dialogue (historia inventada como propia)

**Antes**

> **Mr. Smooth**: Confession. Woke up with a three hundred dollar tab and no story.  
> **Astro**: Receipt.  
> **Mr. Smooth**: Fourteen mozzarella sticks and one «emotional support round».  
> **Astro**: For who.  
> **Mr. Smooth**: A man in the bathroom whose girl just left.  
> **Astro**: Kind.  
> **Mr. Smooth**: Round two says «for the girl».  
> **Astro**: ...  
> **Mr. Smooth**: Round three, «for the new man». Nephew, I bankrolled the whole breakup.  
> **Astro**: Round four.  
> **Mr. Smooth**: [pause] Engagement champagne. They got back together on my card. I'm the best man.  

**Después**

> **Mr. Smooth**: Say you wake up with a three hundred dollar tab and no story.  
> **Astro**: Receipt.  
> **Mr. Smooth**: Fourteen mozzarella sticks and one «emotional support round».  
> **Astro**: For who.  
> **Mr. Smooth**: A man in the bathroom whose girl just left.  
> **Astro**: Kind.  
> **Mr. Smooth**: Round two says «for the girl».  
> **Astro**: ...  
> **Mr. Smooth**: Round three, «for the new man». Nephew, you bankrolled the whole breakup.  
> **Astro**: Round four.  
> **Mr. Smooth**: [pause] Engagement champagne. They got back together on your card. You the best man.  

### 5. `baseline-9b2f2782c233-comedy` · `…VFQ3WCK0` · bit (historia inventada como propia, escena atada a un momento)

**Antes**

> **Mr. Smooth**: Resolutions I already broke, ranked by speed. Third, more water. Made it to lunch. Second, early nights. Died at ten oh five. And number one, quit buying sneakers. Broke that on December thirtieth, cuz, before it even started. That ain't failing. That's a pre-order.

**Después**

> **Mr. Smooth**: Resolutions, ranked by how fast you break them. Third, more water. Made it to lunch. Second, early nights. Died at ten oh five. And number one, quit buying sneakers. Broke that on December thirtieth, cuz, before it even started. That ain't failing. That's a pre-order.

### 6. `baseline-deae2357e85d` · `…35ATAAMZ` · dialogue (historia inventada como propia, escena atada a un momento)

**Antes**

> **Cherry**: Confession. Last night I liked a boy's beach photo from twenty fifteen. So I've started a company. Thumb Witness.  
> **Mr. Smooth**: And what the witness do?  
> **Cherry**: A grown man messages him within thirty seconds and says, «My bad, I had her phone.»  
> **Mr. Smooth**: That's low-key worse.  
> **Cherry**: Premium, he sends proof. A selfie, holding my phone, in my dressing gown.  
> **Mr. Smooth**: Now the boy think you got a man.  
> **Cherry**: He did ask. They've been chatting since six this morning.  
> **Mr. Smooth**: About you?  
> **Cherry**: About fishing. My witness has been invited to the lake, and I still haven't had a like back.  

**Después**

> **Cherry**: Say you like a boy's beach photo from twenty fifteen. By accident. Panic. Call Thumb Witness.  
> **Mr. Smooth**: And what the witness do?  
> **Cherry**: A grown man messages him within thirty seconds and says, «My bad, I had her phone.»  
> **Mr. Smooth**: That's low-key worse.  
> **Cherry**: Premium, he sends proof. A selfie, holding your phone, in your dressing gown.  
> **Mr. Smooth**: Now the boy think you got a man.  
> **Cherry**: He did ask. They've been chatting since six this morning.  
> **Mr. Smooth**: About you?  
> **Cherry**: About fishing. Your witness has been invited to the lake, and you still haven't had a like back.  

### 7. `baseline-e501ec259980` · `…9VH4QGMV` · dialogue (escena atada a un momento)

**Antes**

> **Mr. Smooth**: Got a confession. Friday night, red pill go out, blue pill stay in? I take both.  
> **Astro**: Both.  
> **Mr. Smooth**: Get dressed all the way up, shades and everything, then pass out on the couch.  
> **Astro**: Mine's reply now or reply tomorrow.  
> **Mr. Smooth**: You pick tomorrow?  
> **Astro**: Always.  
> **Mr. Smooth**: How long tomorrow been going on?  
> **Astro**: Since twenty twenty-three.  
> **Mr. Smooth**: Hold up. I asked you to pick me up from the airport.  

**Después**

> **Mr. Smooth**: Got a confession. Red pill go out, blue pill stay in? I take both.  
> **Astro**: Both.  
> **Mr. Smooth**: Get dressed all the way up, shades and everything, then pass out on the couch.  
> **Astro**: Mine's reply now or reply tomorrow.  
> **Mr. Smooth**: You pick tomorrow?  
> **Astro**: Always.  
> **Mr. Smooth**: How long tomorrow been going on?  
> **Astro**: Since twenty twenty-three.  
> **Mr. Smooth**: Hold up. I asked you to pick me up from the airport.  

### 8. `baseline-ab189c699b99-comedy` · `…CHGSXA17` · dialogue (payoff de baño)

**Antes**

> **Astro**: Pre-workout hitting. Bathroom's locked. Meet the Squat Pass.  
> **Cherry**: Which is what?  
> **Astro**: Laminated key. Trainer can't say no.  
> **Cherry**: And when he says finish the set?  
> **Astro**: Premium. Squat Pass finishes it. Man in a headband. Grunting.  
> **Cherry**: Where do I go?  
> **Astro**: Run.  
> **Cherry**: Any small print?  
> **Astro**: Whatever happens in there counts as reps.  
> **Cherry**: [sighs] Then I've just done a personal best. I'd like it logged privately.  

**Después**

> **Astro**: Pre-workout hitting. Heart drumming. Meet the Squat Pass.  
> **Cherry**: Which is what?  
> **Astro**: Laminated badge. Trainer can't say no.  
> **Cherry**: And when he says finish the set?  
> **Astro**: Premium. Squat Pass finishes it. Man in a headband. Grunting.  
> **Cherry**: And where do I go?  
> **Astro**: Anywhere. Buzz won't stop.  
> **Cherry**: Any small print?  
> **Astro**: Whatever you do while it's on counts as reps. Cleaning. Alphabetizing spices. Rearranging the garage.  
> **Cherry**: [sighs] Then I've just done a personal best. The pantry's never looked better. I'd like it logged privately.  

### 9. `baseline-f545e560e3bf-comedy` · `…8YKARHW0` · dialogue (payoff de baño)

**Antes**

> **Astro**: You did two scoops of pre-workout.  
> **Mr. Smooth**: Gotta show up for leg day.  
> **Astro**: Then it showed up.  
> **Mr. Smooth**: Nature called collect.  
> **Astro**: Trainer got the only key.  
> **Mr. Smooth**: Said finish the set first.  
> **Astro**: You finished.  
> **Mr. Smooth**: Fastest ten reps of my life.  
> **Astro**: Then you penguin walked to the door.  
> **Mr. Smooth**: That was a technique.  
> **Astro**: [pause] Trainer filmed it. He sells it as a Monday class now.  

**Después**

> **Astro**: You did two scoops of pre-workout.  
> **Mr. Smooth**: Gotta show up for leg day.  
> **Astro**: Then it showed up.  
> **Mr. Smooth**: Heart tried to leave through my ears.  
> **Astro**: Trainer said finish the set.  
> **Mr. Smooth**: Fastest ten reps of my life.  
> **Astro**: Then you reorganized every dumbbell by weight. Twice.  
> **Mr. Smooth**: That was a technique.  
> **Astro**: [pause] Trainer filmed it. He sells it as a Monday class now.  

### 10. `baseline-ab189c699b99-comedy` · `…6R75NZD1` · dialogue (trato entre anfitriones, mensaje de oyente sin canal)

**Antes**

> **Mr. Smooth**: Tia in Fresno wanna know why we call our Houston man «Tupperware».  
> **Cherry**: Because he seals everything. One word, lid on.  
> **Astro**: Wrong.  
> **Mr. Smooth**: Nah, it's 'cause he keep leftovers in his glovebox.  
> **Cherry**: Or because he's in every kitchen and nobody remembers buying him.  
> **Astro**: Fake.  
> **Mr. Smooth**: Tia, we boxing this up. Nickname Kit. Three stories, one dude, pick your favorite.  
> **Cherry**: Premium has a fourth, where he's the hero.  
> **Astro**: Tell it.  
> **Cherry**: Oh, it's only on premium.  
> **Astro**: Paid.  

**Después**

> **Mr. Smooth**: Text from Tia in Fresno. She wanna know why we call Astro «Tupperware».  
> **Cherry**: Because he seals everything. One word, lid on.  
> **Astro**: Wrong.  
> **Mr. Smooth**: Nah, it's 'cause he keep leftovers in his glovebox.  
> **Cherry**: Or because he's in every kitchen and nobody remembers buying him.  
> **Astro**: Fake.  
> **Mr. Smooth**: Tia, we boxing this up. Nickname Kit. Three stories, one dude, pick your favorite.  
> **Cherry**: Premium has a fourth, where he's the hero.  
> **Astro**: Tell it.  
> **Cherry**: Oh, it's only on premium.  
> **Astro**: Paid.  

### 11. `baseline-8b79013de911-ids` · `…Z7J7YAKK` · station_id (station_id con nombre de la emisora o del anfitrión)

**Antes**

> **Cherry**: The lads wanted a jingle. I managed to talk them down. {station}.

**Después**

> **Cherry**: Mr. Smooth and Astro wanted a jingle. I managed to talk them down. Overdrive FM. Cherry.

### 12. `baseline-e3961f88d74d-ids` · `…KQXG15PY` · station_id (station_id con nombre de la emisora o del anfitrión)

**Antes**

> **Astro**: Across town. Around the block. {station}.

**Después**

> **Astro**: Across town. Around the block. Into overdrive. Astro on {station}.
