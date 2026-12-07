# Revisión de borradores genéricos en inglés, parte A

Rama `content/generic-review-en-A`. Alcance: los primeros 54 archivos de `content/generic/en` (orden alfabético, de `back_to_music.json` a `baseline-788f21327c09.json`), todos los segmentos en `draft`. Se aplica la revisión del dueño del 2026-12-06 a Overdrive FM (`en_h1` Mr. Smooth, `en_h2` Astro, `en_h3` Cherry).

## Resumen

- Borradores leídos: 873 (157 `generic`, 423 `dialogue`, 238 `bit`, 55 `station_id`).
- Reescritos: 150 (132 por motivos de la revisión y 18 `station_id` con nombres de la emisora o de los anfitriones). Los otros 723 se dejaron intactos.
- Se conservaron `id`, `kind`, personas, `targets`, `fits`, `tags` y `status: draft`; solo cambió el texto (y, en diálogos, el contenido y el número de turnos).
- `content/station/en/station.json`: se mantienen los 6 eslóganes y se agregan 4 con los nombres de la emisora y de los tres anfitriones.
- `cargo run -q -p radio_cli -- validate`: «Content validation passed». `content/coverage.json` no cambió.

## Conteo por motivo

Un segmento puede contar en más de un motivo.

| # | Motivo | Segmentos |
| --- | --- | --- |
| 1 | Trato entre anfitriones (etiquetas de origen) | 62 |
| 2 | Mensajes de oyentes sin canal | 34 |
| 3 | Historias inventadas contadas como propias | 22 |
| 4 | Escena atada a un momento | 21 |
| 5 | Premisa que no se entiende a la primera | 9 |
| 6 | Payoff de emergencia de baño | 3 |
| 7 | Fuera de personaje | 1 |
| 8 | Nombres hablables (`//`, `..`, `?`) | 0 |
| – | `station_id` con nombre de emisora o anfitrión | 18 |

Notas sobre los motivos:

1. Se reemplazaron también las referencias en tercera persona («la chica de Londres», «el hombre de Houston», «West Coast») por Cherry, Astro y Mr. Smooth, o por nada. Houston, Tulsa o Londres siguen apareciendo cuando son lugares de una historia (brisket de Houston, «North London») y no una etiqueta para un anfitrión.
2. Se aclaró el canal y el remitente («Text from…», «Got an iMessage from…», «Voice memo from…», «Voicemail from…»). Los segmentos que ya decían «Caller», «Line two» o «Voice note from» se dejaron.
3. Las anécdotas largas e inventadas contadas en primera persona pasaron a hipótesis dirigida al oyente («Picture…», «Say you…», «Try…»), a mensaje de un oyente o a una exageración absurda. Se dejaron los autorreproches breves y claramente de chiste.
4. Se quitaron «anoche», «el martes», «diciembre» y cuentas de años que fechaban el guion (por ejemplo «eleven years», «Fourteen years», «Seven birthdays»).
5. Se reescribieron los que requerían una segunda escucha (la oferta del tostón, el cargo del resort de Vegas, el recibo del autolavado, el rating de pasajero, el cumpleaños con sobre equivocado, el baile de fusión).
6. Los tres payoffs de baño (pre-workout dos veces y el Pit Safe) cambiaron de remate; se conserva el filo (sexo, gimnasio, humor adulto).
7. El único ajuste de personaje fue Astro en el tono sincero y triste del tono de llamada de su mamá: ahora lo exagera de forma obvia («Eleven times a day»). El resto pasó la prueba «¿suena a ese anfitrión?».
8. No se encontró ningún título o nombre con `//`, `..` o `?` dentro; los `...` que quedan son pausas de un turno.

## Doce ejemplos antes y después

### 1. `baseline-0126e3933627` · `…8X33JR9R` · bit (motivo 1)

**Antes**

> **Cherry**: Controversial opinion, honest dating profiles work. I wrote one for our Houston man. «Very quiet. Owns one hoodie in nine copies. Will listen to your entire day and then say yeah.» Two hundred matches by lunch. One woman sent him four paragraphs about her boss. He said yeah. [pause] She's now asking me about venues.

**Después**

> **Cherry**: Controversial opinion, honest dating profiles work. I wrote one for Astro. «Very quiet. Owns one hoodie in nine copies. Will listen to your entire day and then say yeah.» Two hundred matches by lunch. One woman sent him four paragraphs about her boss. He said yeah. [pause] She's now asking me about venues.

### 2. `baseline-182d24effbef-comedy` · `…W4MGX127` · dialogue (motivo 1)

**Antes**

> **Mr. Smooth**: Aight, couple names for this booth. Go.  
> **Cherry**: Third, me and Houston. «Hush.»  
> **Mr. Smooth**: Second.  
> **Cherry**: You and Houston. «Westie.»  
> **Mr. Smooth**: Sound like a lil' dog.  
> **Cherry**: It is a lil' dog. Number one, me and you.  
> **Mr. Smooth**: Lay it on me.  
> **Cherry**: «Sorry, Man.»  
> **Mr. Smooth**: That's just what you say when I talk.  
> **Cherry**: Yes. It's tested very well.

**Después**

> **Mr. Smooth**: Aight, couple ship names for this booth. Go.  
> **Cherry**: Third, me and Astro. «Hush.»  
> **Mr. Smooth**: Second.  
> **Cherry**: You and Astro. «Smoothie.»  
> **Mr. Smooth**: Sound like something you order with a straw.  
> **Cherry**: It is something you order with a straw. Number one, me and you.  
> **Mr. Smooth**: Lay it on me.  
> **Cherry**: «Sorry, Man.»  
> **Mr. Smooth**: That's just what you say when I talk.  
> **Cherry**: Yes. It's tested very well.

### 3. `baseline-0126e3933627` · `…GPBZGA1G` · dialogue (motivo 3, motivo 2)

**Antes**

> **Cherry**: Confession. I asked a wedding DJ for the same song three times.  
> **Astro**: Whoa.  
> **Cherry**: Third time he said, «Who even sings this?» And I went bright red and said, «Me.»  
> **Astro**: He play it?  
> **Cherry**: Handed me the cable. I played it. The floor emptied completely.  
> **Astro**: Cold.  
> **Cherry**: And now he rings me every Saturday.  
> **Astro**: For the song?  
> **Cherry**: For closing time. It gets everyone out.

**Después**

> **Cherry**: Got an iMessage from Odette in Leeds. She asked a wedding DJ for the same song three times.  
> **Astro**: Whoa.  
> **Cherry**: Third time he said, «Who even sings this?» She went bright red and said, «Me.»  
> **Astro**: He play it?  
> **Cherry**: Handed her the cable. She played it. The floor emptied completely.  
> **Astro**: Cold.  
> **Cherry**: And now he rings her every Saturday.  
> **Astro**: For the song?  
> **Cherry**: For closing time. It gets everyone out.

### 4. `baseline-0126e3933627` · `…SWQGM4HV` · bit (motivo 3)

**Antes**

> **Mr. Smooth**: I gotta confess. Dude spotting me kept yelling «Beautiful! Beautiful!» So I threw on forty more pounds. He yelling «Easy, easy!» I figured I made it look easy. Added a plate. Now I'm pinned under the bar and he's on his knees begging me to quit flirting with the weight. I said say beautiful one more time. He said it to the paramedic. She took it way better.

**Después**

> **Mr. Smooth**: Picture benching with a spotter who keeps yelling «Beautiful! Beautiful!» So you throw on forty more pounds. He yells «Easy, easy!» You figure you made it look easy. Add a plate. Now you're pinned under the bar and he's on his knees begging you to quit flirting with the weight. You say, say beautiful one more time. He says it to the paramedic. She takes it way better.

### 5. `baseline-0126e3933627` · `…81SHS0J9` · bit (motivo 1, motivo 4)

**Antes**

> **Cherry**: Our West Coast man says he doesn't cry in the car, it's allergies. So I followed him out. He wound up the windows, put on an old slow jam and sang the whole thing into a drive-through napkin, with harmonies. Then he saw me, ever so calm, and said, «Pollen.» Mate. It's December, and you're on the third floor of a multi-storey.

**Después**

> **Cherry**: Mr. Smooth says he doesn't cry in the car, it's allergies. So I followed him out. He wound up the windows, put on an old slow jam and sang the whole thing into a drive-through napkin, with harmonies. Then he saw me, ever so calm, and said, «Pollen.» Mate. You're on the third floor of a multi-storey. Where's the pollen?

### 6. `baseline-7217a680712c-comedy` · `…GXX77E0F` · bit (motivo 4, motivo 3)

**Antes**

> **Mr. Smooth**: Got a listener doing every New Year's ritual at once. Round the block with a suitcase, twelve grapes in her cheeks, yellow drawers over her jeans so luck can find it. By lap two the neighbors joined. Now it's forty folks with luggage, a man selling grapes, and somebody on a porch charging for carry-ons.

**Después**

> **Mr. Smooth**: Try every New Year's ritual at once. Round the block with a suitcase, twelve grapes in your cheeks, yellow drawers over your jeans so luck can find it. By lap two the neighbors join. Now it's forty folks with luggage, a man selling grapes, and somebody on a porch charging for carry-ons.

### 7. `baseline-0126e3933627` · `…9BVX0N34` · dialogue (motivo 5)

**Antes**

> **Astro**: Got an offer. Last tostón. Or my window seat.  
> **Mr. Smooth**: You doing the Godfather voice with your cheeks full?  
> **Astro**: Choose.  
> **Mr. Smooth**: Lemme get that tostón.  
> **Astro**: Yours. You never get chips again.  
> **Mr. Smooth**: Oh, nah. Window seat.  
> **Astro**: Window seat. Back row. Next to the toilet. Doesn't open.  
> **Mr. Smooth**: Then I'll refuse the whole offer.  
> **Astro**: Can't.  
> **Mr. Smooth**: Why not?  
> **Astro**: Already ate your tostón.

**Después**

> **Astro**: Offer. My window seat on the flight, or my last tostón.  
> **Mr. Smooth**: Man, what's the catch?  
> **Astro**: Window seat's back row. Next to the toilet. Doesn't open.  
> **Mr. Smooth**: Then I'll take the tostón.  
> **Astro**: Can't.  
> **Mr. Smooth**: Why not?  
> **Astro**: Already ate it.  
> **Mr. Smooth**: Then why you ask me?  
> **Astro**: [pause] Needed a witness.

### 8. `baseline-267b1caf6b89-comedy` · `…91EFPKTJ` · dialogue (motivo 5)

**Antes**

> **Mr. Smooth**: Back in oh-three, Vegas resort fee was nine dollars and a headache.  
> **Astro**: Cheap.  
> **Mr. Smooth**: Now they bill you for the towel you cried in.  
> **Astro**: You cried.  
> **Mr. Smooth**: Man lost his rent on roulette, nephew.  
> **Astro**: Red.  
> **Mr. Smooth**: Black. Then he married the dealer for the discount.  
> **Astro**: Get it?  
> **Mr. Smooth**: Fifteen percent off.  
> **Astro**: The fee.  
> **Mr. Smooth**: [pause] Nah, the divorce. She charged a resort fee on that too.

**Después**

> **Mr. Smooth**: Back in oh-three, a Vegas resort fee was nine dollars and a headache.  
> **Astro**: Cheap.  
> **Mr. Smooth**: Now they bill you for the towel you cried in.  
> **Astro**: You cried.  
> **Mr. Smooth**: Man lost his rent on roulette, nephew.  
> **Astro**: Red.  
> **Mr. Smooth**: Black. Then he married the dealer for the employee discount.  
> **Astro**: Worth it?  
> **Mr. Smooth**: Fifteen percent off the room. Then the divorce.  
> **Astro**: And?  
> **Mr. Smooth**: [pause] She charged him a resort fee on that too.

### 9. `baseline-7217a680712c-comedy` · `…6B3107J3` · dialogue (motivo 6)

**Antes**

> **Mr. Smooth**: Hot take. Pre-workout is just a laxative with a skull on the tub.  
> **Astro**: Energy.  
> **Mr. Smooth**: Energy to get where, nephew?  
> **Astro**: Stall.  
> **Mr. Smooth**: Dude was squatting two plates, then he was sprinting.  
> **Astro**: Cardio.  
> **Mr. Smooth**: Through the hot yoga class. Whole room in downward dog.  
> **Astro**: Respectful.  
> **Mr. Smooth**: Stall locked. He started praising the lady inside to hurry her up.  
> **Astro**: Did it work.  
> **Mr. Smooth**: She stayed in there to hear more.  
> **Astro**: [pause] He ran out of nice things. Used the mop bucket. She still clapped.

**Después**

> **Mr. Smooth**: Hot take. Pre-workout is just a panic attack with a skull on the tub.  
> **Astro**: Energy.  
> **Mr. Smooth**: Energy to get where, nephew?  
> **Astro**: Everywhere.  
> **Mr. Smooth**: Dude was squatting two plates, then he was sprinting laps around the parking lot. In his socks.  
> **Astro**: Cardio.  
> **Mr. Smooth**: Then he walked through the hot yoga class. Whole room in downward dog.  
> **Astro**: Respectful.  
> **Mr. Smooth**: He started complimenting every pose. Out loud. Fast as a auctioneer.  
> **Astro**: Did it work.  
> **Mr. Smooth**: The teacher stopped the class to hear more.  
> **Astro**: [pause] He ran out of nice things. Reorganized the mats. She still clapped.

### 10. `baseline-7217a680712c-comedy` · `…0FX9HEDD` · dialogue (motivo 6)

**Antes**

> **Mr. Smooth**: First time I took pre-workout, I felt like a superhero.  
> **Astro**: Which part.  
> **Mr. Smooth**: The part where he flies to the toilet.  
> **Astro**: How far.  
> **Mr. Smooth**: Six miles. I ran home.  
> **Astro**: Gym got a stall.  
> **Mr. Smooth**: Couple in it.  
> **Astro**: Doing what.  
> **Mr. Smooth**: Not cardio, nephew. Well. Some cardio.  
> **Astro**: Waited.  
> **Mr. Smooth**: Knocked. They asked did I want to join. I said y'all gon' have to move.

**Después**

> **Mr. Smooth**: First time I took pre-workout, I felt like a superhero.  
> **Astro**: Which part.  
> **Mr. Smooth**: The part where I could hear everything. Every plate. Every grunt. Some dude's phone three blocks away.  
> **Astro**: Useful.  
> **Mr. Smooth**: Not when the supply closet got a couple in it.  
> **Astro**: Doing what.  
> **Mr. Smooth**: Not cardio, nephew. Well. Some cardio.  
> **Astro**: Walked away.  
> **Mr. Smooth**: Knocked. They asked did I want to join. I said y'all gon' have to turn it down. I can hear all of it.

### 11. `baseline-36b58868b8a8` · `…3CN0BA32` · dialogue (motivo 7)

**Antes**

> **Mr. Smooth**: Hold up. Somebody's phone is ringing in my booth.  
> **Astro**: That's me.  
> **Mr. Smooth**: Is that the Pokémon theme song?  
> **Astro**: Gotta catch 'em all.  
> **Mr. Smooth**: Your ringtone sounds like a seven-year-old's birthday party, cuz.  
> **Astro**: My mom set it. Two thousand three. Never changed it.  
> **Mr. Smooth**: Why not?  
> **Astro**: When it rings, I know it's her. She's the only one who calls.  
> **Mr. Smooth**: [pause] That's the saddest thing ever said in this booth. Pick it up, man.

**Después**

> **Mr. Smooth**: Hold up. Somebody's phone is ringing in my booth.  
> **Astro**: That's me.  
> **Mr. Smooth**: Is that the Pokémon theme song?  
> **Astro**: Gotta catch 'em all.  
> **Mr. Smooth**: Your ringtone sounds like a seven-year-old's birthday party, cuz.  
> **Astro**: My mom set it. Two thousand three. Never changed it.  
> **Mr. Smooth**: Why not?  
> **Astro**: When it rings, I know it's her. She's the only one who calls. Eleven times a day.  
> **Mr. Smooth**: [pause] That's the saddest thing ever said in this booth. Pick it up, man.

### 12. `baseline-19fd70bd6ad5-ids` · `…41XTS5M1` · station_id (station_id)

**Antes**

> **Astro**: Under the headphones. Over the noise. {station}.

**Después**

> **Astro**: Under the headphones. Over the noise. Overdrive FM.

