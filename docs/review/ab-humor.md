# A/B de humor: banco de temas v2

Muestra del 2026-12-02 para comparar con el escritor habitual sobre el mismo banco nuevo. Rama `content/topic-bank-v2`. Todo está en `draft`.

## Qué cambió

- **Banco de temas v2** ([`baseline-topics.json`](../../content/station/baseline-topics.json)). Pasa de 280 premisas abstractas a 330 temas reconocibles: Dragon Ball, One Piece, Pokémon, el Mundial, Messi contra Cristiano, LA 2028, Titanic, Shrek, el chat de la familia, el ex que escribe «hey»… Algunos temas son de una sola emisora (parranda boricua, mate, cookout de Houston, críquet explicado a los gringos) y los temas de temporada (Navidad, fin de año, Super Bowl, LA 2028) tienen fecha de caducidad.
- **Ángulos → formatos de comedia.** Los ocho ángulos que fabricaban antichistes (`hidden_cost`, `one_job`, `tiny_upgrade`…) se cambian por nueve formatos: `hot_take`, `ranking`, `nostalgia`, `would_you_rather`, `roast`, `fake_ad`, `call_in`, `mock_news` y `confession`. Cada uno dice cómo se construye el remate.
- **Esquema.** Un tema puede ser texto o un objeto `{prompt, stations?, angles?, expires_at?}`. `next` y `status` filtran por emisora, ángulo y caducidad, y la asignación lleva el `expires_at`. Hay spec, validador, prueba unitaria y fixture del CLI.
- **Flavors** de `es` y `en` reescritos para que cada uno pida personaje (el veredicto de El Martillo, el orgullo del argentino, la que cierra; la teoría absurda del OG, las tres palabras de Houston, la inglesa que se avergüenza y luego remata) en lugar de «una infracción mínima en la cabina».
- **Guía de comedia** en la [rutina](../../agents/routines/station-baseline.md) y la [guía de escritura](../../agents/style/writer-guide-v3.md): planteamiento, escalada y remate. Al menos un host muestra quién es, y no se aceptan antichistes.

Los antichistes de la muestra anterior, como referencia: «Le puse un cojín al asiento que nadie quiere…», "I printed all the guest badges. This one says Trevor." / "That's a laminator.", «¿Y por eso estás moviendo la silla con los pies?» / «Estoy recogiendo los cables.».

## Mis favoritas

**es**

- #00 «Que sí. Que mañana paso y la miro.»
- #02 «Era un viaje re largo. Y la parte del “mu” la hago yo.»
- #11 «Eso no era mentira, era amenaza. Arroz blanco y un huevo frito.»
- #14 «Él pasó seguridad. Tú perdiste el vuelo.»
- #16 «Doce horas. Pero eso es trabajo: estaba vigilando al argentino.»
- #23 «A silenciar notificaciones.»
- #24 «Oro seguro. La plata se pierde discutiendo quién barajeó.»
- #29 «Yo no pregunto cómo está. Yo pregunto dónde está.»

**en**

- #00 “Which one did I get?” / “Mailman.”
- #02 “When it rings, I know it's her. She's the only one who calls.”
- #11 “Me, in the backyard, with my nephews. Undefeated, cuz. They're six.”
- #16 “The intern denies it. The intern is wearing one sock.”
- #17 “Star Nav. You won't get there any faster, but it'll feel like a final.”
- #21 “You lose at cards every Friday and you wear a blazer.” / “Like I said. Relatable.”
- #28 “Des… pa… cito.” / “That's the slow part, cuz.”
- #29 “He signed the bill. I still paid it.”

## Genéricos `es` · chunk `15deb9087c57`

Asignados por `radio baseline next --station es --size 30`. Son 15 diálogos, 8 bits, 5 transiciones con `fits` y 2 IDs.

| # | Tipo | Formato · tema · seed | Guion |
| ---: | --- | --- | --- |
| 00 | dialogue | exchange · everyday · landlord-says-tomorrow/nostalgia | **es_h3** Mi primer apartamento, en Río Piedras. La ducha soltaba agua fría y el dueño siempre: «Mañana paso y te la arreglo».<br>**es_h2** Un clásico. ¿Y cuánto le duró ese mañana?<br>**es_h3** Me mudé hace cuatro años. Anoche me escribe: «¿Sigue el problema de la ducha?».<br>**es_h2** Pará. ¿Y qué le contestaste?<br>**es_h3** Que sí. Que mañana paso y la miro. |
| 01 | bit | riff · music_talk · award-show-moments/mock_news · [fuente](https://en.wikipedia.org/wiki/2009_MTV_Video_Music_Awards) | **es_h3** Última hora desde la cabina. En la premiación de anoche, el argentino ganó «Mejor freestyle en la ducha». Subió a dar las gracias y mi compañero le quitó el micrófono, como Kanye con Taylor en el dos mil nueve: «Te dejo terminar, pero mi abuela canta mejor que tú». La abuela estaba en primera fila. Se paró a aplaudir. Desde la alfombra roja, su corresponsal. |
| 02 | dialogue | skit · booth_banter · music-wrapped-embarrassment/ranking · caduca 2027-01-01 | **es_h1** Salió el resumen del año de la app de música. Vamos a leer el del argentino, en vivo. Número tres: Duki.<br>**es_h2** Obvio. Respeto.<br>**es_h1** Número dos: la sesión de Bizarrap con Quevedo.<br>**es_h2** Cultura general, loco.<br>**es_h1** Y número uno, con cuatrocientas reproducciones… «La vaca Lola».<br>**es_h2** Eso es de mi sobrino. Le presté el teléfono en un viaje largo.<br>**es_h1** ¿Cuatrocientas veces?<br>**es_h2** Era un viaje re largo. Y la parte del «mu» la hago yo. |
| 03 | generic | next_up · electronic_dance/fast | **es_h3** Lo próximo viene rapidito y con bajo. Si se te mueve el pie solo, no es culpa mía. Bueno… un poquito. |
| 04 | dialogue | call_in · hypothetical · zombie-team-pick/ranking | **es_h2** Escuchá este audio de Yadiel, de Carolina. Armó su equipo para sobrevivir a los zombis. Tercero, Bear Grylls. Segundo, Goku. Y primero… su abuela.<br>**es_h3** ¿La abuela por encima de Goku?<br>**es_h2** Dice que Goku se va a entrenar y te deja solo. La abuela no te deja salir ni a la esquina.<br>**es_h1** Y cuando lleguen los zombis a la marquesina, ella les pregunta: «¿Y ustedes ya comieron?».<br>**es_h3** Y en una semana los zombis le están pidiendo la receta del arroz. |
| 05 | bit | skit · food_travel · cilantro-wars/nostalgia | **es_h1** Yo tenía nueve años cuando descubrí que hay gente que odia el cilantro. Cumpleaños de mi primo. La tía que vino de Miami cogió el tenedor y empezó a sacar hojita por hojita del arroz con gandules. Cuarenta minutos, broder. Se le enfrió el plato. Mami la miraba desde la cocina como en novela. Hasta el día de hoy, en la familia le dicen «la cirujana». |
| 06 | station_id | station_id | **es_h3** Estás en {station}. Quédate un ratito más, que la próxima te la escogí yo. |
| 07 | dialogue | fake_ad · cinema_tv · mean-girls-rules/roast | **es_h3** ¿Tu pana repite la misma camisa toda la semana? Como en Mean Girls: los miércoles, rosado. Llegó Miércoles Rosa, una camisa rosada que te llega a la casa cada semana.<br>**es_h1** Yo me suscribí. Ahora tengo una sola camisa, rosada, y me la pongo de lunes a lunes.<br>**es_h3** Miércoles Rosa. No cambia a tu pana, pero por lo menos ahora combina con algo. |
| 08 | generic | back_to_music · electronic_dance/mid | **es_h1** Volvemos con sintetizador y paso firme. No corre, pero el hombro se te va a mover igual. |
| 09 | dialogue | exchange · anime_games · animal-crossing-loans/ranking | **es_h1** Ranking de deudas que yo le pasaría a Tom Nook, el mapache de Animal Crossing. Número tres: la luz.<br>**es_h3** ¿Por qué la luz?<br>**es_h1** Porque el mapache no te cobra intereses y le pagas vendiendo frutas. Número dos: la tarjeta de crédito.<br>**es_h3** ¿Y el número uno?<br>**es_h1** Lo que le debo a mi mamá desde el dos mil quince.<br>**es_h3** Ese no te lo cubre el mapache. Tu mamá no acepta frutas. Tu mamá acepta que la llames los domingos. |
| 10 | bit | fake_ad · tech_internet · airplane-mode-weekend/hot_take | **es_h2** Escuchá: el celular te está quemando la cabeza. Por eso existe Finde Avión. Un fin de semana en la montaña, sin señal, sin wifi, vos y tus pensamientos. Incluye cabaña, mate y un guía que te esconde el cargador. Y ahora, con rescate incluido: a las dos horas te pasamos a buscar, porque nadie aguanta más. Posta, nadie. Finde Avión. Desconectate un rato. Un rato chiquito. |
| 11 | dialogue | exchange · sports · esports-money/ranking · [fuente](https://en.wikipedia.org/wiki/Fortnite_World_Cup) | **es_h2** Mi vieja me decía que la Play no me iba a dar de comer. Y un pibe de dieciséis ganó tres millones de dólares en el Mundial de Fortnite.<br>**es_h1** Acho, ranking de mentiras de mamá, entonces. Número tres: «Si sigues haciendo esa cara, se te queda así».<br>**es_h2** Número dos: «Los videojuegos no dan de comer».<br>**es_h1** Y número uno, la más grande: «Hay comida en la casa».<br>**es_h2** Eso no era mentira, era amenaza. Arroz blanco y un huevo frito. |
| 12 | generic | just_played · hiphop_rnb/slow | **es_h3** Eso fue suavecito, con el bajo grave y sin prisa. Si te pusiste romántico, yo no vi nada. |
| 13 | bit | call_in · pop_culture · gordon-ramsay-raw/confession | **es_h3** Me llegó un audio de Keila, de Bayamón: «Yo cocino con videos de Gordon Ramsay y, si me queda crudo, me grito “it's raw” a mí misma». Keila, eso no es nada. Yo pongo el video na' más pa' que alguien me grite mientras pido comida por la app. Me siento acompañada. |
| 14 | dialogue | exchange · everyday · airport-security/roast | **es_h3** Viajar con el argentino es lo peor. En seguridad pita la máquina y le abren el bulto.<br>**es_h2** Era un termo.<br>**es_h3** Un termo, un mate y una bolsa de un kilo de hierba verde.<br>**es_h2** Yerba. Se dice yerba.<br>**es_h3** Eso le dijiste al guardia. Cuarenta minutos explicándole que se toma caliente y se comparte.<br>**es_h2** Y al final le convidé uno. Ahora somos amigos, me manda fotos de su mate.<br>**es_h3** Él pasó seguridad. Tú perdiste el vuelo. |
| 15 | dialogue | exchange · music_talk · song-on-repeat-neighbors/nostalgia | **es_h1** En el dos mil cinco yo puse «Gasolina» como doscientas veces en una semana.<br>**es_h2** ¿Y los vecinos?<br>**es_h1** Doña Carmen, la de al lado, me tocó la puerta. Yo pensé que venía a quejarse.<br>**es_h2** ¿Y?<br>**es_h1** Venía a pedirme que la subiera, que no oía el coro.<br>**es_h2** Una genia, Doña Carmen.<br>**es_h1** Veinte años después, cada vez que me ve: «Nene, ¿y la gasolina?». Y yo ya ni carro tengo. |
| 16 | bit | riff · booth_banter · screen-time-report/roast | **es_h1** Me llegó el reporte de tiempo de pantalla del argentino. Nueve horas al día. ¿Haciendo qué? Videos de gente haciendo asado. No haciendo asado, broder. Mirando a otro hacerlo. Nueve horas mirando carne. Yo fui a ver el mío pa' comparar. Doce horas. Pero eso es trabajo: estaba vigilando al argentino. |
| 17 | dialogue | skit · hypothetical · swap-lives-with-a-star/would_you_rather | **es_h2** Bancá, pregunta seria. Un día en la vida de Messi o de Shakira. Pero ojo: con tu talento, no con el de ellos.<br>**es_h3** Shakira. Sin la voz, pero con las caderas que no mienten. Igual me salvo.<br>**es_h2** Yo Messi. Me pongo la diez, salgo a la cancha y…<br>**es_h3** Y le das el primer pase al árbitro.<br>**es_h2** Y el estadio me aplaude igual. Porque soy Messi, loco.<br>**es_h3** Por un día. Al otro, Messi se levanta con doscientos mensajes de Argentina preguntando qué le pasó. |
| 18 | generic | next_up · latin_urban/slow | **es_h1** Ahora bajamos las revoluciones con algo latino y lentito. Ideal pa' extrañar a alguien que no se lo merece. |
| 19 | dialogue | call_in · food_travel · cold-delivery-fries/would_you_rather | **es_h3** Pregunta de Jomar, de Ponce: ¿papitas frías ahora mismo, o papitas calientes, pero en una hora?<br>**es_h1** Frías ahora. Yo con hambre no negocio.<br>**es_h3** Yo calientes. Yo espero.<br>**es_h1** Tú no esperas ni que cambie el semáforo.<br>**es_h3** Por papitas, sí. Y Jomar dice que él no escoge: las pide, llegan frías y las mete en la air fryer. Dice que la air fryer es su relación más estable. |
| 20 | bit | riff · cinema_tv · squid-game-red-light/would_you_rather | **es_h2** Pregunta seria. ¿Qué preferís? ¿Jugar «Luz roja, luz verde» con la muñeca gigante de El juego del calamar, o cruzar la 9 de Julio en Buenos Aires a las seis de la tarde? Yo elijo la muñeca, loco. Por lo menos ella te avisa cuándo frenar. Los colectivos, no. |
| 21 | dialogue | exchange · anime_games · one-piece-thousand-episodes/mock_news · [fuente](https://en.wikipedia.org/wiki/One_Piece) | **es_h1** Último minuto. Un hombre en esta cabina lleva tres años viendo One Piece y por fin llegó… al capítulo cuatrocientos.<br>**es_h3** Confirmado. Le pregunté qué pasaba y me dijo «no me hagas spoiler». De algo que salió en el dos mil nueve.<br>**es_h2** Son más de mil capítulos. Hay que laburarlos.<br>**es_h1** Los expertos calculan que termina en el dos mil treinta y ocho.<br>**es_h2** Si Luffy no se apura, yo tampoco.<br>**es_h1** Seguiremos informando. En unos doscientos capítulos. |
| 22 | station_id | station_id | **es_h1** {station}. Aquí no damos el clima ni el tráfico. Pa' eso tienes ventana. |
| 23 | dialogue | exchange · tech_internet · we-miss-you-notifications/would_you_rather | **es_h2** Me llegó una notificación de la app de idiomas: «Te extrañamos». Hace dos años que no estudio nada.<br>**es_h1** Esa lechuza verde es más insistente que mi ex.<br>**es_h2** ¿Qué preferís? ¿Que tu ex te escriba «te extraño» o que te escriba la lechuza?<br>**es_h1** La lechuza. Por lo menos la lechuza me quiere enseñar algo.<br>**es_h2** Mi ex también me enseñó algo.<br>**es_h1** ¿Qué?<br>**es_h2** A silenciar notificaciones. |
| 24 | bit | skit · sports · la-2028-new-sports/hot_take · caduca 2028-07-14 · [fuente](https://en.wikipedia.org/wiki/2028_Summer_Olympics) | **es_h3** Los Juegos de Los Ángeles dos mil veintiocho añaden flag football, críquet, lacrosse y squash. Y yo digo: ¿y el dominó? En Puerto Rico tenemos atletas de alto rendimiento. Cuatro tíos en la marquesina, doce horas sin pararse, el trash talk ya entrenadito. Oro seguro. La plata se pierde discutiendo quién barajeó. |
| 25 | dialogue | fake_ad · pop_culture · sunglasses-at-night/call_in | **es_h3** ¿Quieres parecer famosa? Gafas Noche de Gala: gafas oscuras pa' usar adentro y de noche, como las estrellas. Tenemos un cliente en línea.<br>**es_h2** Hola, soy Bruno, de Rosario. Me las compré y ahora me reconocen en todos lados.<br>**es_h3** ¿Como a un famoso?<br>**es_h2** No. Como al que se chocó con la puerta de vidrio del cine.<br>**es_h3** Gafas Noche de Gala. No ves nada, pero te ves increíble. |
| 26 | generic | back_to_music · latin_urban/mid | **es_h2** Volvemos con la música. Algo latino, a paso tranqui. Dejá que el bajo te lleve. |
| 27 | bit | fake_ad · everyday · new-years-eve-rituals/ranking · caduca 2027-01-05 | **es_h1** ¿No sabes qué hacer este treinta y uno? El Kit de Fin de Año trae las tres costumbres que sí funcionan. En tercer lugar, las doce uvas. En segundo, la maleta pa' darle la vuelta a la cuadra. Y en primer lugar, el cubo de agua pa' tirar por la ventana a las doce. Advertencia: no nos hacemos responsables si el vecino de abajo iba saliendo. |
| 28 | dialogue | exchange · music_talk · karaoke-friendship-enders/confession | **es_h1** Tengo que confesar algo. En el karaoke del cumpleaños de mi prima escogí «Despacito».<br>**es_h2** Bien. Un clásico.<br>**es_h1** La parte rápida no me la sé. Cuando llegó, me hice el que me estaban llamando por teléfono.<br>**es_h2** Eso no es nada. Yo canté «Bohemian Rhapsody». Solo. Con todas las voces.<br>**es_h1** ¿Los seis minutos?<br>**es_h2** Los seis. Cuando terminé no quedaba nadie. Hasta el del bar se había ido. Tuve que cerrar yo. |
| 29 | dialogue | exchange · booth_banter · resolutions-already-broken/fake_ad · caduca 2027-02-01 | **es_h2** Para el año nuevo lancé un producto: Propósitos Prerrotos. Te llegan ya rotos, así no sufrís en enero.<br>**es_h3** ¿Cómo que ya rotos?<br>**es_h2** «Ir al gimnasio» incluye la membresía y una excusa por semana. «Comer sano» incluye la ensalada y una pizza de rescate.<br>**es_h3** ¿Y el de dejar de escribirle al ex?<br>**es_h2** Ese viene con el mensaje ya escrito: «Hola, ¿cómo estás?». Solo apretás enviar.<br>**es_h3** Ese no me sirve. Yo no pregunto cómo está. Yo pregunto dónde está. |

## Genéricos `en` · chunk `36b58868b8a8`

Asignados por `radio baseline next --station en --size 30`. Son 15 diálogos, 8 bits, 5 transiciones con `fits` y 2 IDs.

| # | Tipo | Formato · tema · seed | Guion |
| ---: | --- | --- | --- |
| 00 | dialogue | exchange · everyday · secret-santa-candle/fake_ad · caduca 2027-01-10 | **en_h3** So I got a candle for Secret Santa. Twenty-dollar limit. I'm not complaining. I'm just… noting it.<br>**en_h2** That was me. Fresh candle.<br>**en_h3** The label says «Generic Holiday Scent».<br>**en_h2** Yeah. They make it for when you don't know somebody.<br>**en_h3** We've worked together for a year.<br>**en_h2** Comes in three: Coworker, Neighbor, Mailman.<br>**en_h3** Which one did I get?<br>**en_h2** Mailman. |
| 01 | bit | riff · music_talk · ticket-queue/fake_ad | **en_h3** Honestly, as a British person, I was born for queues. So I've started Queue Mate. You're number ninety thousand in the online ticket queue? Queue Mate stands in it for you, apologises to everyone in front, and texts you when you're at the top. Funnily enough, the tickets cost double by then. Queue Mate. We can't get you in. But we'll be very polite about it. |
| 02 | dialogue | skit · booth_banter · ringtone-on-air/roast | **en_h1** Hold up. Somebody's phone is ringing in my booth.<br>**en_h2** That's me.<br>**en_h1** Is that the Pokémon theme song?<br>**en_h2** Gotta catch 'em all.<br>**en_h1** Your ringtone sounds like a seven-year-old's birthday party, cuz.<br>**en_h2** My mom set it. Two thousand three. Never changed it.<br>**en_h1** Why not?<br>**en_h2** When it rings, I know it's her. She's the only one who calls.<br>**en_h1** [pause] That's the saddest thing ever said in this booth. Pick it up, man. |
| 03 | generic | next_up · electronic_dance/fast | **en_h2** Yo. Next one moves fast. Kick on every beat. Hold on to something. |
| 04 | dialogue | call_in · hypothetical · celebrity-roommate/call_in | **en_h2** Voicemail. Tasha, Sacramento. Wants to know the worst famous roommate.<br>**en_h3** Honestly? A celebrity chef. You'd make toast and someone would just shout «it's raw» at you.<br>**en_h1** Nah. A DJ. Testing drops at three in the morning. Every drop, you fall out the bed.<br>**en_h2** Tasha says she already lives with one.<br>**en_h3** Who?<br>**en_h2** Her cat. Two million followers.<br>**en_h1** That cat got more followers than this whole booth.<br>**en_h3** And I bet it doesn't pay rent. |
| 05 | bit | skit · food_travel · tourist-traps/call_in | **en_h1** Dwayne from Ohio called in. First trip to New York. Takes a picture with Spider-Man in Times Square. Spider-Man says, twenty dollars. Dwayne says, man, you're a hero. Spider-Man says, not on weekends. Then Elmo walks up and charges him for watching. Lesson, nephew. In Times Square, even the Muppets got a business plan. |
| 06 | station_id | station_id | **en_h3** {station}. Turn it up a bit. Not that much. Okay… that much. |
| 07 | dialogue | fake_ad · cinema_tv · shrek-cast-the-booth/fake_ad | **en_h3** Right, he's asked me to read this. «Tired of your little apartment? Try the Swamp Getaway. Mud bath, a toad on a stick, and nobody knocks on your door.» That's just Shrek's house.<br>**en_h1** Ogres are like onions. They got layers. This getaway got layers too.<br>**en_h3** What are the layers?<br>**en_h1** Mud. Then more mud. Then a donkey that won't stop talking.<br>**en_h3** Sorry. Is the donkey… you?<br>**en_h1** Swamp Getaway. Donkey included. Cannot be removed. |
| 08 | generic | back_to_music · electronic_dance/mid | **en_h2** Back to it. Synths up, nice and steady. Let that groove walk. |
| 09 | dialogue | exchange · anime_games · naruto-run-when-late/roast | **en_h1** Real talk. She was late this morning. I saw her coming across the parking lot doing the Naruto run.<br>**en_h3** I was not. I was… carrying something.<br>**en_h1** Arms straight back. Head down. Like a ninja late for the bus.<br>**en_h3** It's aerodynamic, actually.<br>**en_h1** You were holding a croissant.<br>**en_h3** And it arrived perfectly safe. Which is more than your knees would. |
| 10 | bit | fake_ad · tech_internet · liked-an-old-photo/would_you_rather | **en_h2** You ever like your ex's photo from twenty fifteen by accident? Two choices. Move to another country. Or Thumb Brake. A little glove for your scrolling thumb. Stops you at twenty twenty. Thumb Brake. Cheaper than a plane ticket. |
| 11 | dialogue | exchange · sports · messi-or-cristiano/ranking · [fuente](https://en.wikipedia.org/wiki/Ballon_d%27Or) | **en_h2** Messi or Cristiano? Messi.<br>**en_h1** You asked and answered your own question. Not even a pause?<br>**en_h2** World Cup. Eight Ballon d'Ors.<br>**en_h1** All right. I got my own ranking. Number three, Cristiano. Number two, Messi.<br>**en_h2** Number one?<br>**en_h1** Me, in the backyard, with my nephews. Undefeated, cuz. They're six. |
| 12 | generic | just_played · hiphop_rnb/slow | **en_h3** That was lovely and slow. I've gone a bit soft, actually. Give me a minute. |
| 13 | bit | call_in · pop_culture · pitch-a-reboot/confession | **en_h3** Voice note from Jess in Portland. She's never seen the original of anything, so she thinks every reboot is brilliant. Honestly, Jess, I'm worse. I watched a remake, then the original, and told everyone the original copied it. To their faces. At a dinner party. Nobody corrected me. I think they felt sorry for me. |
| 14 | dialogue | exchange · everyday · sunday-nap-confusion/call_in | **en_h3** We've had a text from Marco in Phoenix. «Napped at two on Sunday. Woke up at eight. Got dressed for work.»<br>**en_h2** Whoa.<br>**en_h3** He was halfway down the road before he noticed the sun was going the wrong way.<br>**en_h2** I did that once.<br>**en_h3** And when did you realise?<br>**en_h2** Didn't. Ate breakfast. Brushed my teeth. Went back to bed.<br>**en_h3** That's just… a normal evening.<br>**en_h2** Best morning I ever had. |
| 15 | dialogue | exchange · music_talk · speaker-at-the-beach/roast | **en_h1** You brought that big speaker to the beach Sunday.<br>**en_h2** Yeah.<br>**en_h1** Then the family next to us pulled out a bigger one.<br>**en_h2** Yeah.<br>**en_h1** And you turned yours up.<br>**en_h2** Had to.<br>**en_h1** Then their auntie turned hers all the way up. Luther Vandross, louder than the ocean. Auntie won, nephew.<br>**en_h2** She had the better playlist too. |
| 16 | bit | riff · booth_banter · lost-and-found-box/mock_news | **en_h1** This just in from the booth lost-and-found. Officials have recovered one sock, three chargers that fit nothing, and a concert wristband from twenty nineteen. No one has come forward. Investigators believe the sock belongs to the intern. The intern denies it. The intern is wearing one sock. More at eleven. |
| 17 | dialogue | skit · hypothetical · celebrity-gps-voice/fake_ad | **en_h2** Approaching the roundabout. Pressure's on. And he's… missed the exit.<br>**en_h3** That's Star Nav. Directions read by a sports commentator. Sorry, is it going round again?<br>**en_h2** Second attempt. Crowd on its feet. Missed it again. Whoa.<br>**en_h3** Star Nav. You won't get there any faster, but it'll feel like a final. |
| 18 | generic | next_up · latin_urban/slow | **en_h3** Something slow and Latin next. I don't understand every word. I understand the feeling. |
| 19 | dialogue | call_in · food_travel · hot-sauce-challenge/fake_ad | **en_h3** Message from Kevin in El Paso. He finished the spicy wings challenge, last wing and everything, and he wants us to advertise his new product.<br>**en_h1** Let me guess. A glass of milk.<br>**en_h3** A T-shirt. It says «I survived the ghost pepper».<br>**en_h1** That's dope. Where can folks get one?<br>**en_h3** He hasn't printed them yet. He can't feel his hands. |
| 20 | bit | riff · cinema_tv · home-alone-traps/roast | **en_h2** Set up Home Alone traps by the snack drawer. Paint can on a string. Toy cars on the floor. Ornaments by the door. Who stepped on all of it? Me. Twice. He just walked around it. Took the chips. Didn't even say thank you. |
| 21 | dialogue | exchange · anime_games · vegeta-energy/hot_take | **en_h1** Hot take. Vegeta is the most relatable man in anime.<br>**en_h3** He's quite rude, though.<br>**en_h1** Man loses to Goku for thirty years and still shows up to every fight in his good outfit. That's grown man behavior.<br>**en_h2** It's over nine thousand.<br>**en_h3** Hang on, you're describing yourself. You lose at cards every Friday and you wear a blazer.<br>**en_h1** Like I said. Relatable. |
| 22 | station_id | station_id | **en_h1** {station}. We don't take requests. We take suggestions, then ignore 'em respectfully. |
| 23 | dialogue | exchange · tech_internet · wii-remote-through-tv/confession | **en_h2** Got a confession. Threw a Wii remote through a TV.<br>**en_h1** Bowling?<br>**en_h2** Tennis. Overhand serve.<br>**en_h1** Everybody did that in oh-seven, man.<br>**en_h2** Last week.<br>**en_h1** Last week? Who still got a Wii?<br>**en_h2** My grandma. It was her TV.<br>**en_h1** Uh oh. Grandma about to serve you overhand, cuz. |
| 24 | bit | skit · sports · extreme-sports-screamer/nostalgia | **en_h3** Funnily enough, I've done a bungee jump. School trip, I was sixteen. I screamed so loudly the instructor asked if I wanted to stop. I hadn't jumped. I was still on the platform. I'd just looked down. Mum has the video. She plays it every Christmas, and everyone cheers at the bit where I don't go. |
| 25 | dialogue | fake_ad · pop_culture · red-carpet-commentary/fake_ad | **en_h3** Tired of nobody asking who you're wearing?<br>**en_h2** Yeah.<br>**en_h3** Introducing Red Carpet Ready. A red rug for your hallway, so every trip to the bin is a premiere.<br>**en_h2** Who you wearing?<br>**en_h3** Pyjamas. From Tuesday.<br>**en_h2** Fresh.<br>**en_h3** Red Carpet Ready. Photographers sold separately. Your neighbour with a phone is included. |
| 26 | generic | back_to_music · latin_urban/mid | **en_h3** Right, back to the music. Latin, mid-tempo, very hard to sit still to. I'm trying. |
| 27 | bit | fake_ad · everyday · ex-texts-hey/would_you_rather | **en_h1** It's two in the morning. Your ex just texted «hey». You got two choices. Answer it yourself and ruin your whole week. Or let Hey Blocker handle it. Hey Blocker replies «new phone, who dis» and blocks the number. Side effects may include peace of mind and missing some drama you were low-key looking forward to. Hey Blocker. Let it ride. |
| 28 | dialogue | exchange · music_talk · karaoke-friendship-enders/hot_take | **en_h1** Hot take. Nobody in this country knows the fast part of «Despacito». They just wait for the title.<br>**en_h2** I know it.<br>**en_h1** Go ahead, then.<br>**en_h2** [pause] Des… pa… cito.<br>**en_h1** That's the slow part, cuz. The slow part is the name of the song.<br>**en_h2** Still counts. |
| 29 | dialogue | exchange · booth_banter · celebrity-lookalike-sighting/confession | **en_h2** Saw Drake at the gas station.<br>**en_h3** You did not.<br>**en_h2** Took a picture.<br>**en_h3** Show me. [pause] That's a man in a Raptors hoodie.<br>**en_h2** Yeah.<br>**en_h3** Fine. I'll confess. I once asked a waiter for an autograph because I thought he was Harry Styles.<br>**en_h2** He sign it?<br>**en_h3** He signed the bill. I still paid it. |

## Diálogos de canción: antes y después

Cinco temas del lote 01, un diálogo por emisora. Los archivos de canciones no se tocaron. El «después» es una propuesta para reemplazar el diálogo con el mismo ID si el dueño la aprueba.

### 01. Madeon — The Prince

Vibra: dark, dramatic.

**es** · `seg_01M8WX993RJ4GXKRSP410JTEWT`

| Antes | Después |
| --- | --- |
| **es_h2** Si tengo que pausar «The Prince», lo hago antes de que se abra el coro.<br>**es_h1** ¿Y qué te corre tanta prisa?<br>**es_h2** Nada. Debí haberlo pensado antes de meter la pizza al horno. | **es_h1** «The Prince» suena a cuando llegas a la casa a las tres de la mañana y la luz de la sala está prendida.<br>**es_h2** Y tu vieja sentada en el sillón. Sin decir nada.<br>**es_h3** Y tú con los tenis en la mano, en puntitas. Así de bajito canta Madeon al principio.<br>**es_h1** Y el coro es cuando ella dice tu nombre completo. |

Por qué: El tema oscuro se vuelve una escena que todo latino conoce. Cada voz suma un detalle y el coro se convierte en el remate.

**en** · `seg_01M8WX993RWFFSF0AVA6X373CP`

| Antes | Después |
| --- | --- |
| **en_h1** I put «The Prince» on when I want the room dark.<br>**en_h3** Could you leave one lamp on?<br>**en_h2** It's for the pizza. She's checking the crust. | **en_h1** «The Prince» sounds like walking into a villain's castle.<br>**en_h3** It sounds like coming home at three in the morning, honestly. Mum sitting in the dark.<br>**en_h1** Then the chorus opens up.<br>**en_h2** That's the lamp. |

Por qué: La misma tensión dicha a lo inglés. El de Houston cierra con tres palabras, la lámpara que se enciende cuando se abre el coro.

### 13. Fat Joe, Remy Ma, French Montana, Infared — All The Way Up

Vibra: brassy, triumphant.

**es** · `seg_01M8WXCCA7K4PXV0EYCHBRYQQR`

| Antes | Después |
| --- | --- |
| **es_h2** Con esos metales yo entro al estudio como si hubieran anunciado mi nombre.<br>**es_h3** Te anunciaron que muevas el carro. Estás en el espacio del productor. | **es_h1** Si yo fuera boxeador, salgo al ring con los metales de «All the Way Up».<br>**es_h2** ¿Y la pelea?<br>**es_h1** La pelea no importa. Yo vengo por la entrada.<br>**es_h3** Exacto. Camina tres minutos, se quita la bata y se tira al piso solito.<br>**es_h1** Pero mientras suenen los metales, estoy invicto. |

Por qué: Los metales son música de entrada. El Martillo presume, ella lo desinfla y él se sale con la suya.

**en** · `seg_01M8WXCCA7T1MY0F37A1M4PYQ6`

| Antes | Después |
| --- | --- |
| **en_h1** Those horns make me wanna announce who's coming through the door.<br>**en_h2** That's the delivery guy.<br>**en_h1** Give him his moment. Man brought every sauce I asked for. | **en_h2** Those horns. That's a walkout song.<br>**en_h1** That's my walkout song for the DMV. Number forty-seven, now serving. Horns hit. I'm waving to the line.<br>**en_h3** And then the licence photo still comes out like a hostage picture. |

Por qué: Una entrada de campeón para el trámite más gris del país. Remata la foto de la licencia, que todo el mundo tiene.

### 14. Diplo, French Montana, Lil Pump, Zhavia — Welcome to the Party

Vibra: hype, Deadpool 2.

**es** · `seg_01M8WXCCA7GP5W74GN5C2VXNEG`

| Antes | Después |
| --- | --- |
| **es_h1** Yo salgo por la puerta con «Welcome to the Party» de fondo y un traje de Deadpool.<br>**es_h3** Ponte los zapatos también, que el traje tuyo son las medias rojas. | **es_h3** «Welcome to the Party» salió con Deadpool 2. Y desde entonces este señor cree que habla como Deadpool.<br>**es_h1** Es que yo también rompo la cuarta pared. Hola, tú, el que me está oyendo.<br>**es_h2** Eso no es romper la cuarta pared. Eso es la radio, loco.<br>**es_h3** Lo único que tiene de Deadpool es que nadie le pidió que siguiera hablando. |

Por qué: Usa el dato real de la banda sonora. El chiste se entiende al tiro: un locutor que le habla al oyente no rompe nada.

**en** · `seg_01M8WXCCA7KS4AVDR9M8K564CX`

| Antes | Después |
| --- | --- |
| **en_h2** I need that «Welcome to the Party» entrance for my birthday.<br>**en_h1** You wanna wear the Deadpool suit too?<br>**en_h2** I'm not taking requests in that mask. | **en_h2** Deadpool 2 soundtrack. Welcome to the party.<br>**en_h1** Deadpool's the only superhero I trust. Man's whole thing is chimichangas.<br>**en_h3** That's not his whole thing.<br>**en_h1** It's the part I relate to.<br>**en_h2** Same. |

Por qué: La lógica absurda y tranquila del OG, la corrección de ella y el «Same.» seco del de Houston.

### 22. Skillet — Monster

Vibra: heavy, growl.

**es** · `seg_01M8WXCCA7NBS0KGM1H476YXJN`

| Antes | Después |
| --- | --- |
| **es_h1** Yo puedo hacer el gruñido de «Monster».<br>**es_h2** ¿En serio?<br>**es_h1** Sí, pero tú vas a tener que cerrar la puerta, que se me va a oír hasta en recepción. | **es_h2** Skillet canta «I feel like a monster». Así me siento yo cuando me despierto de la siesta.<br>**es_h3** No. Tú te pones así cuando tienes hambre. Eres otra persona.<br>**es_h1** Eso es verdad. Antes del almuerzo el argentino me contesta en gruñidos.<br>**es_h2** Después de una empanada vuelvo a ser yo. Re tranqui.<br>**es_h3** Por eso cargo una en la cartera. Pa' emergencias. |

Por qué: El monstruo se vuelve «hambre de antes del almuerzo». Ella cierra con un detalle tierno que también es una pulla.

**en** · `seg_01M8WXCCA71NZPD67465PC1MD5`

| Antes | Después |
| --- | --- |
| **en_h3** Do you practise the growl from «Monster» when you're on your own?<br>**en_h2** I did it once. Neighbour checked the pipes. | **en_h2** That growl in «Monster»? That's me when the alarm goes off.<br>**en_h1** Nah. That's you when somebody says «quick question» before noon.<br>**en_h3** I've heard the real one. It's quieter. It's worse. |

Por qué: Tres líneas que escalan. La tímida termina con la frase más afilada.

### 26. Earth, Wind & Fire — December

Vibra: festive, groove.

**es** · `seg_01M8WXCCA7P00NPB3CY9M61TDX`

| Antes | Después |
| --- | --- |
| **es_h3** Cantaste septiembre encima de «December».<br>**es_h1** Estoy probando qué versión se sabe el corillo.<br>**es_h3** El corillo va por Navidad. Tú llevas tres meses de atraso. | **es_h1** Earth, Wind & Fire cogió «September» y la convirtió en «December». Mismo tema, otro mes.<br>**es_h2** Eso es reciclar, loco. Yo hago lo mismo con los regalos.<br>**es_h3** Ah, ¿por eso el perfume que me diste en Navidad traía una tarjeta que decía «Feliz cumpleaños, Yarelis»?<br>**es_h2** Mismo regalo. Otra fecha. |

Por qué: El dato real (December reescribe September) prepara el remate. «Mismo regalo. Otra fecha» le devuelve el «mismo tema, otro mes».

**en** · `seg_01M8WXCCA7JBJ76R76VW465M24`

| Antes | Después |
| --- | --- |
| **en_h1** Put «December» on while I'm wrapping gifts.<br>**en_h2** You gonna sing the September words anyway.<br>**en_h1** Long as I don't write September on the gift tag. | **en_h3** Earth, Wind & Fire did «December». It's «September», but festive.<br>**en_h1** Smartest move in music. Same song, two holidays.<br>**en_h2** Do one for every month.<br>**en_h1** «February». Valentine's. Print money.<br>**en_h3** «Do you remember… the twenty-first night of February».<br>**en_h2** Whoa. That works. |

Por qué: Ella, que se quejaba, termina cantando la versión de febrero. El arco de embarrassed-then-joins-in en seis turnos.
