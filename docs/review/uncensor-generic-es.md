# Comedia genérica `es`: reescritura a registro adulto

Se reescribieron en sitio 264 guiones genéricos de `es`: las 162 filas 55–216 de censorship-audit-flags.json (premisas repetidas) y 102 guiones más, domésticos o suaves, de categorías pasadas de cupo. No se borró ni se añadió ningún guion; se conservan `id`, tipo, pool, formato, `fits` y estado. Contexto en la auditoría.

## Conteo por categoría

| Categoría | Cupo | Antes | Después |
| --- | ---: | ---: | ---: |
| adult_life | 200 | 0 | 200 |
| anime_games | 115 | 113 | 113 |
| booth_banter | 100 | 148 | 98 |
| cinema_tv | 120 | 119 | 119 |
| everyday | 70 | 158 | 66 |
| food_travel | 95 | 124 | 95 |
| hypothetical | 95 | 124 | 95 |
| music_talk | 150 | 149 | 149 |
| pop_culture | 100 | 99 | 99 |
| sports | 100 | 99 | 99 |
| tech_internet | 105 | 104 | 104 |

`adult_life` queda en su cupo y ninguna categoría lo supera. Faltan 13 en total (everyday 4, anime_games 2, booth_banter 2, cinema_tv, music_talk, pop_culture, sports y tech_internet 1): son los mismos 13 guiones antiguos sin etiquetas de tema ni formato que ya salían como «Unclassified» antes de esta tanda y que no se tocaron.

## Comprobaciones

- `radio validate content/`: pasa; quedan solo avisos `track_coverage` de canciones, ajenos a esta tanda.
- `radio baseline lint --station es --strict`: 0 hallazgos.
- `radio baseline status --station es`: station_id, generic, bit y dialogue sin huecos; los huecos de formato y tema son los 13 sin clasificar.

## Datos y caducidades

12 guiones perdieron su lista `facts` porque la premisa nueva ya no usa el dato, y 11 perdieron `expires_at` porque pasaron a una semilla sin caducidad. Cuatro reescrituras que citan hechos reales llevan fuente nueva (`PQQ36B`, `PMK6M4`, `8150DV`, `4P07VT`), comprobada el 2026-12-05 con resultados de búsqueda, sin abrir cada página.

`[pause]` quedó en 81 de los 264 guiones (31 %, la misma proporción que el resto del banco).

## Las ocho mejores

- `DED6TN` · h1: Escoge tu dedazo: like a una foto de tu ex de hace diez años, o a la de su mamá en la playa. / h2: A la mamá. Es más respetuoso. / h1: El sábado diste las dos. / h2: Estaba a oscuras. / h1: Y una del papá en un traje de baño chiquitito. / h2: Fue una racha. / h1: El señor te escribió. / h2: ¿Y qué puso? / h1: [pause] Que a las ocho en el sauna. Y que lleves toalla, que él no piensa llevar.
- `4K65X7` · h1: Tengo a una oyente llorando: le pagó a un famoso un saludo de cumpleaños pa' su novio. / h2: Qué detallazo. ¿Salió? / h1: Salió el señor en la cama, sin camisa, con bata. / h2: Re cercano. / h1: Y dijo: «Feliz cumpleaños, Kevin». / h2: ¿Y el novio se llama? / h1: Kenny. / h2: Uh. ¿Quién es Kevin? / h1: El de antes. Ella repitió el pedido del año pasado. / h2: [pause] ¿Y Kenny qué hizo? / h1: Pagó otro video del mismo señor pa' anunciar que ya no hay Kenny.
- `WD82E8` · h1: Escoge: el mensaje pa' tu ex te lo redacta la inteligencia artificial, o tu pana borracho. / h2: El borracho. Por lo menos se acuerda de ella. / h1: Yo probé la máquina. Le pedí sonar maduro. / h2: ¿Y qué te escribió? / h1: «Entiendo tu dolor. Aquí tienes cinco pasos para sanar». / h2: Re frío. / h1: Lo mandé así, con los numeritos. / h2: ¿Y contestó? / h1: Su inteligencia artificial. Dice que ella está ocupada, pero que la mía le parece interesante. / h2: [pause] Che, ¿las máquinas están saliendo? / h1: Desde el martes. Y a nosotros nos tienen bloqueados.
- `NK8VWF` · h3: Confieso: todavía tengo a mi ex de contacto de emergencia, a propósito. / h1: ¿Pa' qué? / h3: Pa' que cuando me pase algo, llegue corriendo y vea que estoy buena. / h1: ¿Y ha pasado? / h3: Me torcí un tobillo y me pinté los labios antes de que llamaran. / h1: ¿Llegó? / h3: Con el novio nuevo. / h1: Ay, qué golpe. / h3: Enfermero. / h1: ¿El novio? / h3: Me sobó el tobillo con unas manos brutales. / h1: ¿Y ahora? / h3: [pause] Ahora me tuerzo los martes, que es cuando él está libre.
- `4A6RZE` · h3: Confieso: salí de la disco, me dormí con la mano en la cara y amanecí con el sello en la mejilla. Así fui a trabajar. Mi jefa lo miró, lo leyó al revés y me dijo, bajito: «Yo también estuve». Enseñó el cuello. Mismo sello. [pause] No hablamos del tema, pero desde ese lunes me aprueba to' los viernes libres y yo no pregunto quién le puso la cara ahí.
- `9823SR` · h3: Llama Alondra, de Gurabo: noche de dominó y gomitas. Su abuelo se comió la bolsa creyendo que eran para la tos. / h2: No. ¿Cómo está? / h3: Ganando. / h2: ¿Ganando? / h3: Lleva once partidas, dice que ve las fichas por detrás. / h2: Re peligroso ese señor. / h3: Ya les quitó la renta, el carro y los tenis a dos nietos. / h2: ¿Y qué quiere Alondra? / h3: Saber cuánto dura el efecto. / h2: Unas horas. / h3: [pause] Dice el abuelo que mandes la dirección de la tienda, que mañana hay torneo.
- `W0ZD2C` · h2: Nos escribe Nahuel, de Quilmes: le tiró las llaves a un tipo de chaleco para impresionar a su cita. El tipo las agarró, dijo «gracias, rey» y se fue manejando. No había valet en ese lugar. Era una parrilla de barrio. [pause] Y la piba, fascinada: «Qué generoso, regalaste el auto». Nahuel no se anima a decirle la verdad. Van cuatro citas en colectivo y ella cree que es millonario con conciencia.
- `YD4P6Z` · h3: Cuenta lo del jueves, que reservaste dos citas en la misma pizzería. / h2: Fue un error de calendario. / h3: Les dijiste lo mismo a las dos: «Pedí lo que quieras, bombón». / h2: Soy coherente. / h3: Y pediste una pizza mitad y mitad, pa' llevarla de mesa en mesa. / h2: Optimización. / h3: Se te cayó la mitad de ella en la falda de la otra. / h2: ¿Y a vos quién te contó todo? / h3: [pause] Yo era la mesera. Y me debes la propina de dos mesas y el quitamanchas.

## Antes y después: filas marcadas, por grupo repetido

### voice-note-monologue (9)

**`GVZVNF`**

- Antes: `directing-the-olympic-opening/roast` · h2: Si yo dirigiera la apertura olímpica, le daría la antorcha al boricua. Cuatrocientos metros corriendo. Para motivarlo le digo que al final hay un camión de mantecado y capaz rompe un récord. A ella le dejo el discurso de bienvenida, que lo manda por audios y los juegos arrancan en marzo. Y yo cierro con un freestyle de cuarenta minutos. La delegación de Noruega ya pidió la hora de salida.
- Después: `hangover-with-a-brunch-shift/confession` · h2: Me toca blanquear: laburé en un brunch con una resaca de otro planeta. En la mesa seis, las mismas pibas que anoche me vieron sin remera arriba de la barra. Me pidieron la especialidad. Quise decir «mimosa de maracuyá» y salió «mimosa de mi vergüenza». Una me muestra el video y pregunta si el bailecito viene con la tostada o se cobra aparte. Se cobró aparte, loco. Con propina me saqué el delantal.

**`6VAPM5`**

- Antes: `seven-minute-voice-notes/roast` · h2: Ella manda audios de ocho minutos que empiezan con «es rapidito». / h3: Es un formato. / h2: Tienen intro, desarrollo y un cameo de la gata. / h3: La gata pide su crédito. / h2: En el último pidió comida a la mitad y me dejó escuchando cómo regateaba la salsa. / h3: Estaba aprovechando el tiempo. / h2: Minuto siete: «bueno, mejor te lo cuento en persona». / h3: Y te lo conté en persona. Cumplí. / h2: Dos horas, con cameo de la gata incluido.
- Después: `read-receipts/confession` · h2: Confieso: dejo los mensajes en visto a las tres y doce a propósito, para parecer ocupado. / h3: Y a las tres y trece estás mirando si sufrió. / h2: Un minuto de dignidad, nomás. / h3: Yo tengo una peor: dos celulares. Uno pa' espiar sin que salga el azulito. / h2: Zarpada. / h3: El sábado me confundí de aparato y contesté. / h2: ¿Qué le pusiste? / h3: [pause] «Qué rico lo que me mandaste». Y el muchacho todavía no me había mandado na'.

**`9WG1Q2`**

- Antes: `voice-note-length/would_you_rather` · h1: Escoge: un pana que to’ lo contesta con un pulgar, o uno que to’ lo contesta con audio de cuatro minutos. / h3: Pulgar. Rápido y sin daño. / h1: Le cuentas que te mudas de país. / h3: Pulgar. Chévere. / h1: Que adoptaste una iguana. / h3: Pulgar. Perfecto. / h1: Que lo extrañas mucho. / h3: …Ahí quiero audio. / h1: Pues te llegó uno: cuatro minutos del argentino masticando en la guagua. / h3: Devuélvanme mi pulgar.
- Después: `mutual-friend-on-a-hookup/would_you_rather` · h1: Escoge: tu mejor amiga conoce a tu levante, o no lo conoce na'. / h3: Que lo conozca. Ya me pasó: llamó ella y sonaron los dos celulares a la vez. / h1: Diablo. ¿Contestaron? / h3: Los dos, en altavoz. Ella le preguntó: «¿Todavía haces lo del ombligo?». / h1: [excited] ¿Qué es lo del ombligo? / h3: Eso quería saber yo. A mí nunca me lo hizo. / h1: ¿Y el tipo qué dijo? / h3: Que era algo especial. Así que yo estoy exigiendo mi ombligo y ella quiere derechos de autora.

**`8R25XQ`**

- Antes: `seven-minute-voice-notes/hot_take` · h3: El audio largo es un abuso. Un texto lo lees en dos segundos. / h1: El texto es frío. Ayer me escribiste «okey». Con punto. / h3: Era un okey normal. / h1: Con punto. Eso es una declaración de guerra. / h3: ¿Y qué hiciste? / h1: Te mandé un audio de nueve minutos pidiendo explicaciones. / h3: Lo escuché completo. / h1: ¿Hasta la parte donde lloro? ¿Y qué opinas? / h3: [pause] Okey.
- Después: `emoji-generation-gap/roast` · h3: Enseña el chat con tu jefa: le mandaste la berenjena. / h1: Estaba hablando de la cena. / h3: Berenjena, gotitas y un señor en el sauna. / h1: Es una receta. / h3: Era pa' tu muchacha y se la mandaste a la jefa. / h1: [excited] ¡Estaban pegaditas en la lista! / h3: ¿Qué te contestó la señora? / h1: Un pulgar. / h3: ¿Un pulgar? Eso es que te botaron. / h1: [pause] Eso pensé. Hasta que me citó a las seis con un melocotón.

**`KNQ5VV`**

- Antes: `thanos-snap-list/confession` · h1: Confieso: con el guante de Thanos, yo borraría los audios de más de un minuto. / h2: Boricua, el que mandaste ayer duraba seis. / h1: El mío es contenido. / h2: Igual el chasquido borra la mitad nomás. / h1: Perfecto, que borre la mitad de los míos. / h2: Te quedan tres minutos. / h1: [pause] Los mejores. La parte donde me saludo a mí mismo.
- Después: `matrix-pills/would_you_rather` · h1: Dilema de motel: la pastilla roja te muestra el chat completo de tu pareja. La azul te deja feliz. / h2: En el motel la azul hace otra cosa, loco. / h1: Mejor. Dame la azul. / h2: Pero no vas a leer el chat. / h1: Leo con una mano. / h2: ¿Y si dice que le gusta tu mejor pana? / h1: Con la azul puesta tengo cuatro horas pa' pensarlo. / h2: Pará. La cajita dice que si pasa de las cuatro horas se llama a un médico. Al pana, no.

**`H9DX9M`**

- Antes: `useless-superpower/hot_take` · h3: «Alerta, alerta». Ese es mi superpoder: se me paran los pelitos diez segundos antes de que me caiga un audio de siete minutos. Diez segundos. ¿Qué hago con eso? ¿Apagar el celular? Me tardo once. ¿Esconderme? El audio me encuentra. Ayer por fin llegué a tiempo y lancé el teléfono a la piscina. Hermoso. Y se me paran los pelitos otra vez: venía otro, por el reloj, y no sale con agua.
- Después: `bedroom-smart-watch/mock_news` · h3: [excited] ¡Alerta de salud desde Trujillo Alto! Un reloj inteligente interrumpió la acción pa' felicitar a su dueño por llegar a cien latidos. La muchacha preguntó si eso era récord. El reloj contestó que sí, pero del mes. El caballero exige soporte técnico. Mientras tanto, ella se puso el reloj, está rompiendo sus propias marcas sola y ya va por ciento sesenta.

**`W103BA`**

- Antes: `voice-note-length/mock_news` · h2: Atención: el audio que el boricua mandó al grupo el lunes todavía no termina. Quienes llegaron al minuto treinta confirman tres temas abiertos: un tapón, un primo y una receta. En el treinta y ocho apareció un personaje nuevo, con voz grave. Ya hay teorías, bandos y una señora pidiendo segunda temporada. Consultado, el autor no pudo responder: está grabando la contestación.
- Después: `roommate-sounds-on-record/confession` · h2: Confieso: grabé un audio para quejarme de las paredes finas y el boricua me imitó desde el otro lado. Le sale igual: el gemido, el «¡posta!» y la tosecita del final. Lo grave es que mandé el audio al grupo de la radio con su imitación pegada. Ahora el productor cree que tenemos algo, y nos ofreció un segmento de madrugada a los dos, con tarifa nocturna. Aceptamos, loco.

**`184RV1`**

- Antes: `seven-minute-voice-notes/would_you_rather` · h2: Elegí: te llega un audio de siete minutos o te cae una llamada sin aviso. / h3: El audio. Lo pongo a doble velocidad mientras me pinto las uñas. / h2: ¿Y si es de alguien que ya habla rápido? / h3: Lo pongo normal y finjo que lo respeto. / h2: Última oferta: un audio de siete minutos que al final dice «llamame». / h3: [pause] Cambio de número.
- Después: `daily-puzzle-brag/would_you_rather` · h2: Elegí: despertarte con alguien que presume su puntaje del juego de palabras, o con alguien que ronca. / h3: El que ronca. Ese no opina. / h2: El otro te pone los cuadritos verdes en la cara. / h3: Anoche me pasó: acabamos y agarró el celular a jugar. / h2: Uh. ¿Y cuál era la palabra del día? / h3: «Lento». / h2: Pará, ¿indirecta? / h3: Él la sacó en el primer intento. / h2: ¿Y vos? / h3: Yo se la fui cambiando letra por letra, mirándolo fijo, hasta que quedó «adiós».

**`EEPNA6`**

- Antes: `lottery-first-purchase/confession` · h1: Confesión: si me pego en la Loto, lo primero que compro es una máquina de mantecado como la de la heladería. Pa' mí solo. / h3: Flojo. Yo contrato un trío de boleros que me siga a to' lados. Al que me ignore, le cantan en la cara. / h1: Esos señores no van a descansar nunca. / h3: Y tú vas a ser el primero. Te mandé un audio esta mañana. / h1: Es que dura seis minutos. / h3: [pause] Pues lo bueno estaba en el minuto cinco.
- Después: `high-at-self-checkout/confession` · h1: Confesión: fui a la caja automática con dos gomitas en el sistema. / h3: Ya sé por dónde viene. / h1: Pasé un aguacate, me pidió pesarlo y le dije mi peso. / h3: ¿El tuyo? / h1: Me trepé en la balanza. Me cobró ciento setenta libras de aguacate. / h3: ¿Y pagaste? / h1: Con orgullo. / h3: Pues yo confieso: la caja me dio ternura y le conté de mi ex. / h1: ¿Qué te aconsejó? / h3: [pause] «Retire el artículo». Y lo retiré, mi amor. Lo bloqueé ahí mismo.

### dating-profile (6)

**`EBJN91`**

- Antes: `dating-profile-for-cohost/call_in` · h2: Zuleyka, de Trujillo Alto, quiere que nos escribamos la biografía de la app de citas. Sin mentir. / h1: Fácil. El argentino: «Busco alguien que me oiga rimar sin mirar el celular». / h2: El boricua: «Me gusta la playa, el perreo y que mi mamá me corte las uñas de los pies». / h1: ¡Eso fue una vez! Yo tenía un yeso. / h2: En la mano, che. / h1: [pause] Bórralo y pon «hombre sensible». / h2: Ya contestó Zuleyka. A los dos nos descarta, pero quiere el número de tu vieja, que tiene un gato que no se deja cortar las uñas.
- Después: `date-at-the-usual-bar/roast` · h2: Boricua, llevaste a otra cita al mismo bar de siempre. Contá. / h1: Es mi barra. Ahí me tratan como familia. / h2: Justamente. El bartender le sirvió a la piba sin preguntar. / h1: Un detallazo. / h2: El trago de la del martes. Con la pajita rosada y todo. / h1: Ella es alérgica a la fresa, broder. / h2: ¿Y vos qué hiciste? / h1: Le guiñé el ojo pa' que improvisara. / h2: Improvisó bárbaro: «¿Lo de siempre, jefe? ¿Ella se va en taxi a las once y usted pide nachos llorando?».

**`YBE483`**

- Antes: `dating-profile-cliches/mock_news` · h1: ¿Tu perfil de citas no pega? Aquí está Pez Prestado: te alquilamos un chillo congelado pa' la foto, el espejo del gimnasio y la frase «busco mi cómplice». Última hora: dos solteros de Arecibo hicieron match y se vieron en persona. Ella reconoció el pescado. Era el mismo, con la misma mordidita en la cola. Se están conociendo, pero el chillo ya pidió regresar al congelador.
- Después: `liked-an-old-photo/mock_news` · h1: Interrumpimos: a las tres y veinte alguien de esta cabina le dio like a una foto en bikini del dos mil quince. De la ex de su primo. El sospechoso quitó el like, lo volvió a poner por los nervios y después comentó «sin querer». La víctima contestó «¿Y los otros cuarenta y tres?». Expertos explican que el dedo estaba solo en la casa. El acusado se declara en modo avión y no piensa aterrizar.

**`7PDKS6`**

- Antes: `dating-profile-for-cohost/nostalgia` · h3: ¿Se acuerdan del «slam», el cuaderno de preguntas de la escuela? Hoy llenamos los perfiles de cita así, con la verdad. / h2: Yo tengo el slam original del boricua. Me lo prestó su prima. / h1: Bajen eso ahora mismo. / h2: Pregunta quince: «¿Quién te gusta?». Contestó: «La muchacha de la cabina». / h3: ¿Qué cabina? Nos conocimos el año pasado. / h1: La cabina de teléfono frente a la escuela. / h2: Pará. ¿Había una chica adentro? / h1: [pause] Una voz muy dulce que me pedía veinticinco centavos.
- Después: `previa-con-el-ex/roast` · h3: Argentino, cuéntales de la previa en el apartamento de tu ex. / h2: No sabía que vivía ahí. Llegué con fernet y buena onda. / h1: Llegaste, viste la foto de ella y te sentaste en el lado del novio. / h2: Era el sillón más cómodo. / h3: Le preguntaste al tipo si ella todavía deja la toalla mojada en la cama. / h2: Dato de convivencia, che. / h1: Él te preguntó si tú todavía lloras después de acabar. / h3: ¡Ay! ¿Y qué hiciste? / h2: Lloré ahí mismo, sin haber empezado nada.

**`ZTW0F8`**

- Antes: `dating-profile-cliches/call_in` · h2: [excited] Si pusiste «busco mi cómplice» en tu perfil, ya va en camino Cómplice a Domicilio. Nahomi, de Isabela, pidió el suyo. El pibe se lo tomó re en serio: llegó con guantes, linterna y un mapa de la casa. Ahora vigila la puerta mientras ella come helado a escondidas de la dieta. Cobra por turno y, si lo interrogan, asegura que estaban haciendo yoga.
- Después: `browser-history-fame/fake_ad` · h2: ¿Mañana te hacés famoso y tu historial te manda en cana? Probá Historial Decente: cambia «videos porno a las tres» por «tutoriales de cerámica». «Cómo saber si le gusto» pasa a «recetas de budín». Lo usé antes de una entrevista, loco, y quedé impecable. Tanto que un canal me invitó a hacer cerámica en vivo. Dos horas con el barro girando. Lo que me salió lo tuvieron que pixelar.

**`9B4EK1`**

- Antes: `dating-profile-for-cohost/ranking` · h1: Le escribí al argentino la biografía honesta pa' la app de citas, en tres puntos. Uno: habla en voseo hasta dormido. Dos: si le dan el aux, no lo suelta. Tres: borré to' lo anterior y puse «cocina brutal». Mentira completa, pero le explotaron los mensajes. Ahora hay una muchacha en la puerta de la cabina con un envase vacío y él está atrás de la consola, tratando de hervir agua.
- Después: `two-first-dates-one-venue/mock_news` · h1: Interrumpimos: en una terraza de Isla Verde un hombre citó a dos primeras citas la misma noche. Las dos llegaron con el mismo vestido. El sospechoso fue de mesa en mesa diciendo «voy al baño» doce veces. El mozo, por veinte pesos, juró que era cirujano de guardia. A las once las dos pidieron que operara a alguien. El acusado huyó por la cocina, con el flan y sin un zapato.

**`DED6TN`**

- Antes: `dating-profile-cliches/fake_ad` · h1: ¿No entiendes los perfiles de citas? Llegó Traductor Sin Filtro. / h2: «Amo viajar»: fue una vez a Colonia y sacó trescientas fotos. / h1: «Me encanta reírme»: no trae chistes, los esperas tú. / h2: «Fanático del gimnasio»: fue en enero. / h1: Yo le pasé mi perfil, pa' demostrar que hay gente honesta. / h2: A ver. Pusiste: «Soy un tipo sencillo». / h1: ¿Y qué tradujo la máquina? / h2: «Necesita que le corten la carne». / h1: Eso es difamación. / h2: Segunda lectura: «Y va a pedir hablar con el gerente del traductor».
- Después: `liked-an-old-photo/would_you_rather` · h1: Escoge tu dedazo: like a una foto de tu ex de hace diez años, o a la de su mamá en la playa. / h2: A la mamá. Es más respetuoso. / h1: El sábado diste las dos. / h2: Estaba a oscuras. / h1: Y una del papá en un traje de baño chiquitito. / h2: Fue una racha. / h1: El señor te escribió. / h2: ¿Y qué puso? / h1: [pause] Que a las ocho en el sauna. Y que lleves toalla, que él no piensa llevar.

### dj-trouble-request (6)

**`RGM7NA`**

- Antes: `dj-request-hell/hot_take` · h1: Veredicto de cabina: el peor pedido a un DJ no es reguetón en boda de salsa. Es «pon algo que no sea eso». ¿Eso qué? Pongo salsa: «eso no». Bolero: «eso no». Se me cae la señal y no suena na': «ay, ahí sí está bonito». Pues el sábado les di cuarenta minutos de silencio, mirando fijo a la pista. El dueño me pagó doble y ya me quiere pa' la boda de la hija.
- Después: `ticket-queue/hot_take` · h1: [excited] ¡Noventa mil personas delante pa' las boletas y subiendo el precio! Empecé a vender cosas: la tele, el aire, un riñón de un primo. Cuando me tocó, costaba el doble. Así que le escribí «te extraño» a mi ex, que tiene VIP. Me contestó con el código QR y una condición: vamos los tres, ella, yo y su marido nuevo. Broder, voy. En gafas, en el medio, y cantando con él.

**`PQQ36B`**

- Antes: `wedding-playlist-politics/call_in` · h2: Escribe Odette, de Cidra: su tía exige que en la boda suene «La Mayonesa» tres veces o no va. / h1: Una ya es demasiado cardio. / h2: La tía dice que es innegociable. / h1: Pues que se quede en su casa. / h2: Ella pone el lechón. / h1: Que suene siete veces. / h2: Odette negoció: dos mayonesas y un merengue. / h1: ¿Y la tía aceptó? / h2: [pause] Con una condición: que el merengue lo batan con la mayonesa. Che, para mí que está dictando una receta.
- Después: `super-bowl-halftime-best/would_you_rather` · h2: Elegí: tu primer beso mientras suena el medio tiempo de Prince bajo la lluvia, o el de Rihanna. / h1: Rihanna. Plataforma flotante, to' rojo, brutal. / h2: Ahí arriba Rihanna reveló que estaba embarazada, boricua. / h1: Diablo. Cambio. Prince. / h2: Prince con «Purple Rain» y vos empapado, sin paraguas. / h1: Eso se llama ambiente. / h2: ¿Y si el beso se alarga y empieza el solo de guitarra? / h1: Paro el beso. Hay que respetar prioridades. / h2: Y así fue como la chica se fue con el tipo del paraguas.

**`Y0PKMK`**

- Antes: `dj-request-hell/fake_ad` · h1: Anuncio pa' DJs desesperados: la Pulsera «Pon Algo Bueno». Detecta al que viene a pedir. / h2: ¿Y qué le hace? ¿Le tira agua? / h1: Peor. Le ofrece trabajo cargando parlantes. / h2: Zarpado. No vuelve más. / h1: Noventa y nueve de cada cien. El otro aceptó. / h2: Joya, te conseguiste ayudante. / h1: Ahora es DJ en la tarima de al lado, se compró la pulsera y no me deja pedirle na'.
- Después: `wedding-playlist-politics/roast` · h1: El argentino armó la lista de una boda y metió puro trap, con la abuela de la novia en primera fila. / h2: La señora pidió uno de Duki. / h1: Pidió que te sacaran. / h2: Después bailó. Me pidió repetir. / h1: Te pidió el número. / h2: Una admiradora con experiencia. / h1: Tiene setenta y ocho y te escribió «ven a mi cuarto con el parlante». / h2: Y fui. Quería que le explique la métrica. / h1: ¿Toda la noche? / h2: Tres horas. La señora tiene más aguante que vos.

**`HXPFZZ`**

- Antes: `wedding-playlist-politics/mock_news` · h2: Última hora desde una boda en Hatillo, con nuestro enviado escondido. / h1: [whispers] Las titis tomaron la consola. Exigen salsa gorda hasta nuevo aviso. / h3: ¿Cómo está la pista? / h1: Un trap quedó a la mitad y el DJ se encerró en el baño con la laptop. / h2: ¿Alguien está negociando? / h1: La novia ofreció dos merengues y una balada. / h3: ¿Aceptaron? / h1: Con una condición: que el novio les baile la primera, una por una. / h2: ¿Y vos desde dónde reportás? / h1: [whispers] Debajo de la mesa de regalos. Soy el novio.
- Después: `auto-tune-debate/call_in` · h2: Llama Samary, de Aguada: el pibe con el que sale le habla siempre con Auto-Tune. / h1: ¿Hasta en la cama? / h2: Tiene un pedal debajo de la almohada. / h3: Eso es compromiso artístico. / h2: Ella le pidió oír la voz de verdad. / h1: ¿Y la oyó? / h2: Apagó el pedal, dijo «te quiero» y sonó a señor pidiendo diésel. / h3: Ay, no, apaga y vámonos. / h2: Anoche se rompió el pedal. Samary pregunta si alguien vende uno usado, sin preguntas.

**`5V9WHJ`**

- Antes: `wedding-playlist-politics/nostalgia` · h2: Llama una novia del dos mil cuatro: la boda se la musicalizó un primo con un disco quemado. / h3: ¿Decía «Varios» con marcador? / h2: «Varios dos». El uno nunca apareció. / h3: ¿Y el primer baile? / h2: Tenía que ser la pista cinco. Saltó a la once. / h3: ¿Y qué había en la once? / h2: Un perreo bastante explicativo. / h3: ¿Pararon? / h2: Con todos mirando, no se animaron. Lo bailaron enterito, lentito, como un vals. / h3: Qué lindo. ¿Y conservan el disco? / h2: Cada aniversario lo ponen. Se traba en el mismo pedazo y los vecinos ya preguntan cuántos años van a cumplir.
- Después: `gym-playlist-power/call_in` · h2: Llama una piba: en el gimnasio le ponen salsa romántica justo en el peso muerto. / h3: ¿Y qué le pasa? / h2: Llora y levanta el doble. / h3: Récord sentimental. / h2: Ya va por ciento veinte kilos pensando en un tal Joel. / h3: ¿Qué hizo Joel? / h2: La cortó con un emoji de manito. / h3: Que se lo agradezca. / h2: Le mandó el video del récord. / h3: ¿Y Joel contestó? / h2: Pidió volver. Ella dijo que sí, pero que la corte de nuevo una semana antes del torneo.

**`570MA7`**

- Antes: `dj-request-hell/would_you_rather` · h3: Escoge, DJ: el que pide cumpleaños a las dos o el que pide «la que hace na-na-na». / h1: La del na-na. Hay miles, le pongo cualquiera. / h3: Ella va a decir «esa no, la otra na». / h1: Le pongo la otra. / h3: «Esa es na-na, yo digo na-na-na». / h1: Diablo, broder, son detallitos. ¿Cuánto dura esto? / h3: Hasta que cierren. Y cuando prendan las luces te pide una que hace tuqui.
- Después: `bizarrap-session-request/would_you_rather` · h3: Bizarrap te sienta en la silla: ¿le tiras a tu ex, o le tiras al banco? / h1: A los dos. Rimo «ex» con «interés». / h3: Eso no rima. / h1: En mi cabeza tiene música. / h3: Tu ex es abogada. / h1: Entonces al banco. / h3: Al banco le debes cuatro mil. / h1: [excited] ¡Le tiro a la ex y que el banco haga coros! / h3: Ella ya oyó el ensayo. / h1: ¿Y qué dijo? / h3: [pause] Te grabó respuesta de tres minutos sobre tu tamaño. Ya tiene más vistas que la tuya.

### lookalike-gas (5)

**`HKGE63`**

- Antes: `celebrity-lookalike-sighting/nostalgia` · h3: Todavía me acuerdo del día que vi a Bad Bunny en la gasolinera de la carretera tres, con gafas y capucha. Me temblaban las rodillas. Le pedí la foto, me firmó el recibo y me saludó con esa voz ronca. Dos años presumiendo la foto. El sábado me lo encontré otra vez, vendiendo bacalaítos en Loíza. Se llama Eduardo. Tiene la voz así desde un catarro del dos mil diecinueve.
- Después: `walk-of-shame-dog-disguise/nostalgia` · h3: Antes el walk of shame se hacía sin escudo. A los veintidós yo salía de Santurce a las siete, en lentejuelas y con el eyeliner en la oreja. Ahora le pido prestado el perro al muchacho, pa' que parezca paseo mañanero. El sábado salí con su pitbull y nadie sospechó. Hasta que el perro me arrastró derechito a otra casa, abrió la verja con el hocico y se tiró panza arriba. Conocía a la dueña, mi vida.

**`AKF95W`**

- Antes: `celebrity-lookalike-sighting/ranking` · h2: Ranking de famosos que juré ver en esta isla. Tercero, Ricky Martin en la farmacia: un señor con muy buen pelo. Segundo, Ozuna en la fila del cine: eran los anteojos, colgados en un exhibidor. Y primero, Myke Towers en una zapatería. Le hablé veinte minutos de métrica y él, humildísimo, callado. Le pedí la foto y la quise subir. Era un maniquí. Igual es lo más piola que me escucharon.
- Después: `bouncer-recognizes-work-badge/ranking` · h2: Ranking de patovicas que me rebotaron. Tercero, el que miró mis zapatillas y dijo «no». Segundo, el que me miró la cara y dijo «tampoco». Y primero, uno que me reconoció: esa mañana yo le había rechazado un reembolso de taxi. Me hizo llenar un formulario en la vereda, con tres copias y firma de mi jefe. Entré a las seis, cuando barrían, y encima me cobró la entrada con recargo.

**`4K65X7`**

- Antes: `lookalike-contest/would_you_rather` · h1: Tengo a alguien gritando antes de que lo salude: hay dos concursos de dobles el sábado y no sabe a cuál ir. / h2: Que elija, loco. ¿Dobles de quién? / h1: De Messi o de La Roca. Dice que es bajito, calvo y con una ceja que se le sube sola. / h2: Messi, por la altura. / h1: La Roca, por la ceja. El premio de Messi es una camiseta. El de La Roca, cargar la nevera del organizador pa' probar que eres. / h2: Entonces va al de Messi y listo. / h1: Ya fue el año pasado. Perdió contra doña Luz, que domina la bola con chancletas.
- Después: `celebrity-cameo-videos/call_in` · h1: Tengo a una oyente llorando: le pagó a un famoso un saludo de cumpleaños pa' su novio. / h2: Qué detallazo. ¿Salió? / h1: Salió el señor en la cama, sin camisa, con bata. / h2: Re cercano. / h1: Y dijo: «Feliz cumpleaños, Kevin». / h2: ¿Y el novio se llama? / h1: Kenny. / h2: Uh. ¿Quién es Kevin? / h1: El de antes. Ella repitió el pedido del año pasado. / h2: [pause] ¿Y Kenny qué hizo? / h1: Pagó otro video del mismo señor pa' anunciar que ya no hay Kenny.

**`8SDFPR`**

- Antes: `celebrity-lookalike-sighting/fake_ad` · h3: Juro por mis uñas que vi a Karol G en la fila de la farmacia, con el pelo azul y to'. / h1: Gracias por tu preferencia. Disfrutaste nuestro servicio Famoso Casi. / h3: ¿Cómo que Famoso Casi? / h1: Alquilamos parecidos pa' que tengas algo que contar el lunes. / h3: Le pedí que me cantara. / h1: El plan premium canta. / h3: Desafinó brutal. / h1: Es que el que afina cuesta el doble. / h3: Pues me dio un autógrafo y su número. / h1: ¿Número? Los nuestros no reparten número. [pause] Diablo. La parecida la mandamos al supermercado.
- Después: `mutual-friend-on-a-hookup/roast` · h3: El boricua se enredó con mi mejor amiga pensando que yo no me iba a enterar. / h1: Fue un secreto de adultos. / h3: Ella me iba mandando la reseña en vivo. / h1: [excited] ¿Cómo que reseña? / h3: «Se dejó las medias puestas». «Pidió agua tres veces». / h1: La hidratación es importante. / h3: «Preguntó si tú hablas de él». / h1: ¿Y hablas? / h3: Desde anoche sí. Tengo material pa' to' el mes.

**`DZ88TF`**

- Antes: `lookalike-contest/hot_take` · h3: En un concurso de dobles gana el que va más seguro, aunque no se parezca en na'. / h2: Banco. Yo me anoto de Messi con barba y listo. / h3: Ayer ganó un muchacho que se parecía al señor que organizaba. / h2: Pará, ¿ese no es un famoso? / h3: Pa' ese jurado sí. Se vio y se enamoró. / h2: ¿Y el que de verdad se parecía a alguien? / h3: Quedó cuarto. Le dijeron que le faltaba actitud.
- Después: `met-gala-themes/hot_take` · h3: Opinión: quien ignora el tema de una gala y llega en ropa normal merece que lo boten. / h2: Ir normal es lo más valiente. / h3: Fuiste a la fiesta temática de «jardín» en jogging. / h2: Un jardín informal. / h3: Y yo llegué de mata. / h2: Llegaste con dos hojas y cinta de embalar. / h3: Me llevé las miradas. / h2: A la una se te despegó una hoja. / h3: Y tú corriste a taparme con el jogging. / h2: Re caballero. / h3: Re caballero en calzoncillos de aguacates, mi vida. El premio de la noche fue pa' ti.

### air-guitar-mishap (4)

**`GA1735`**

- Antes: `air-guitar-in-traffic/confession` · h3: Confieso: en la luz roja de la sesenta y cinco de Infantería toco solos de guitarra con la sombrilla. / h1: ¿Y la gente te mira? / h3: Un señor del carro de al lado aplaudió. / h1: Qué bonito. / h3: Me tiró un peso por la ventana, pa’ otro solo. / h1: ¿Y cuánto llevas? / h3: [pause] Trescientos ochenta. Ahora escojo la ruta por el tapón y el lunes estreno platillos.
- Después: `vinyl-no-record-player/hot_take` · h3: Opinión: comprar vinilos sin tener tocadiscos es el nuevo «soy interesante». / h1: Es arte pa' la pared. / h3: Compraste siete pa' que la de la librería crea que oyes jazz. / h1: Y funcionó. Subió a mi casa. / h3: ¿Y cuando pidió que pusieras uno? / h1: Lo monté en el plato del microondas. / h3: ¡No! / h1: Giraba precioso. Yo tarareando la trompeta con la boca. / h3: ¿Y ella qué dijo? / h1: Se quedó a desayunar. Dice que nunca vio a un hombre tan comprometido con una mentira.

**`S48RGJ`**

- Antes: `air-guitar-in-traffic/ranking` · h2: Escalafón de instrumentos invisibles en la luz roja. Tercer puesto, la guitarra: clásico, nadie se asusta. Segundo, la batería en el guía, con platillo de boca. Y primero, el acordeón de la boricua. Lo abre tanto que saca el codo por la ventana. Ayer el señor de al lado le contestó con un acordeón de verdad, y llevan tres cambios de luz sin avanzar.
- Después: `perreo-eras/confession` · h2: Confieso: en público defiendo el trap nuevo, pero en el telo pongo a Tego Calderón. Anoche, en el mejor momento, entró «Pa' que retozen» y me puse a rapear la parte de Tego con voz ronca. Ella frenó y preguntó quién era ese señor. Le expliqué la era del dos mil, con discos y fechas. Se fue vistiendo mientras escuchaba. Se llevó el disco, loco, y a mí me dejó en medias.

**`MBM15S`**

- Antes: `air-guitar-in-traffic/hot_take` · h3: «¡Es un servicio público!», me gritan desde la línea. La teoría: la batería en el guía, con platillos de boca, entretiene a to' los que sufren atrás en el tapón. Lleva cinco años ensayando. La del carro de al lado le hace barra, el de la grúa le pide temas y nadie ha pitado jamás. Yo se lo estaba comprando. Hasta que contó que guía la guagua del aeropuerto, llena, y van tres vuelos perdidos.
- Después: `two-thousands-music-videos/call_in` · h3: Llama Idalis desde la bañera: quiso grabarse un video como los del dos mil, con traje blanco, lluvia y ojo de pez. El novio manejaba la manguera, la tía alumbraba con el celular y el ojo de pez era el culo de un vaso. Iba brutal, hasta que el traje mojado se volvió transparente delante de to' el mundo. El video no sale. El novio de la tía ya lo pidió tres veces.

**`N2V7X5`**

- Antes: `guitar-hero-plastic-legends/roast` · h1: Anoche le pasaron al argentino una guitarra de verdad, delante de to' el mundo. El hombre de «Guitar Hero» la miró, buscó los botones de colores, sudó. ¿Se rindió? Pidió cinco curitas de colores, las pegó en el mango y arrancó. Salió una nota, una sola, pero con una convicción brutal. Hoy la banda completa toca con curitas y él cobra como director musical.
- Después: `dragon-ball-transformations-for-daily-problems/confession` · h1: Confieso: en el motel intenté volverme Super Saiyan pa' impresionar. Grité, apreté, el ventilador me paró los pelos. A los tres minutos de grito ella preguntó si faltaba mucho. Le dije que Goku tarda capítulos. Se quedó dormida. Cuando por fin llegué al nivel dos, estaba solo, sudado, en una media, y el de la recepción tocando pa' preguntar si había alguien pariendo.

### can-only-hum (4)

**`SWYXGJ`**

- Antes: `misheard-lyrics/ranking` · h3: Ranking del peor inglés de la marquesina. Tercero, «Wannabe»: to' el mundo grita «zigazig-ah» como si supiera qué es. / h1: Nadie sabe. Segundo, «Umbrella», que en casa creíamos que Rihanna llamaba a una tal Ella. / h3: «Ella, ella». Tu tía contestaba desde la cocina. / h1: ¿Y el primero? / h3: Tú cantando «Hotel California» como «Hotel Cataño». / h1: Así lo dice la canción. Tanto que el mes pasado llamé a reservar. / h3: ¿Y existe? / h1: [pause] Existe un señor en Cataño que ya me dio tarifa de fin de semana.
- Después: `karaoke-friendship-enders/would_you_rather` · h3: Karaoke con tu suegra: ¿la ópera de «Bohemian Rhapsody» o «Despacito» completo? / h1: La ópera. Yo tengo falsete. / h3: Tienes un grito de gato encerrado. / h1: «Despacito», entonces. / h3: Cántale delante la parte de desnudar a besos. / h1: Bueno, mirando pa' la pared. / h3: Ella estaba recostada en esa pared, haciéndote el coro. / h1: Ay, no. ¿Y mi novia? / h3: [pause] Pidió que la repitieran sin mamá. Tu suegra pidió una tercera, sin hija.

**`TDSJK9`**

- Antes: `misheard-lyrics/hot_take` · h2: ¿Diez años cantando mal un estribillo y no pensás cambiar? Llega Letra a Medida. No te corregimos a vos: corregimos la canción. Llamamos al artista, le explicamos con calma que está equivocado y, si insiste, le cantamos tu versión por teléfono hasta que dude. El primero aguantó una semana. Anoche llamó llorando, loco: ya no se acuerda cómo iba y pide que se la mandes por audio.
- Después: `skipping-album-skits/fake_ad` · h2: ¿Te salteás los interludios y después no entendés por qué el rapero llora en la pista siete? Probá Resumidor de Skits: un pibe escucha todo y te lo cuenta en tres puteadas. Lo usé con un disco de dos horas. Informe: «Un audio de la abuela, un tiroteo de juguete y seis minutos buscando el micrófono». Ahora escucho solamente el resumen, loco, y es lo mejor del disco.

**`13C86G`**

- Antes: `y2k-things/nostalgia` · h2: Extraño el zumbido del Messenger. Te temblaba toda la pantalla y sabías que alguien te quería, o que estaba re aburrido. Yo ponía de estado versos de canciones tristes para que ella me preguntara qué me pasaba. Tres semanas, cambiando de verso cada noche, con emoticón de lluvia. Por fin una tarde me zumbó la ventana. Era ella. Escribió: «Esa letra está mal».
- Después: `autograph-on-the-wrong-thing/confession` · h2: Confieso: en un boliche me crucé a un cantante famoso y no tenía papel. Le pedí que me firmara la nalga. Firmó re prolijo, con rúbrica. Llegué a casa y la piba con la que salgo preguntó de quién era ese nombre. Me refregué con una esponja de metal y no salió. Ahora somos tres en la cama, loco, y el autógrafo es el único que a ella la hace suspirar.

**`2G0Z6P`**

- Antes: `misheard-lyrics/fake_ad` · h3: ¿Tú cantas la letra a tu manera? Llegó Subtítulo Honesto: proyecta en la pared lo que de verdad te sale. / h1: No la letra oficial. La tuya, sin piedad. / h3: Lo montamos en tu karaoke de «Gasolina». / h1: Diablo. ¿Qué salió en la pared? / h3: «Dame más mandarina», en letras gigantes. / h1: Pues la gente la coreó. / h3: La coreó to'l bar. Hoy la cantan en Ponce, en Aguadilla y en el aeropuerto. / h1: Y el señor de las frutas de la esquina ya me mandó un contrato de regalías.
- Después: `skipping-album-skits/nostalgia` · h3: Yo a los veinte me tragaba completos los discos de reguetón con el skit del teléfono antes del perreo. / h1: Un tipo diciendo «oye, ¿dónde tú estás, qué tienes puesto?». / h3: Y la muchacha contestando bajito, súper bellaca. / h1: En casa había que bajarle el volumen o te botaban. / h3: Yo lo ponía con audífonos, a oscuras. / h1: ¿Pa' llegar al coro? / h3: Pa' estudiar el skit, mi amor. Ese era mi curso. / h1: ¿Y aprendiste algo? / h3: A contestar el teléfono así. Mi jefa todavía no se recupera.

### neighbors-learn-loop (4)

**`RXB727`**

- Antes: `song-on-repeat-neighbors/ranking` · h3: Ranking de quién se sabe mi temón favorito sin haberlo pedido. Tres: el cartero. / h1: Dos tiene que ser la vecina. / h3: Dos, la vecina. Y uno, la cotorra del tercer piso. / h1: ¿La canta? / h3: Con las segundas voces. / h1: Esa cotorra tiene futuro. / h3: Ayer la arrancó antes de que yo le diera play. / h1: Te quitó la primicia. / h3: Y ahora la dueña de la cotorra dice que el temón es de ellas y que quiere regalías.
- Después: `filming-the-whole-concert/would_you_rather` · h3: ¿Qué prefieres: grabar el concierto entero, o besarte con el de al lado sin pruebas? / h1: Las dos. Grabo y beso. / h3: Una mano pal celular y la otra pa' agarrarlo. / h1: Y una pal trago. / h3: Son tres manos, mi amor. / h1: La tercera la presta el de atrás, que es un caballero. / h3: Pues subiste el video: hora y media de una nuca calva. / h1: ¿Y el beso no se ve? / h3: [pause] Se oye clarito. Pero el que te besa es el dueño de la nuca.

**`9SN1DC`**

- Antes: `song-on-repeat-neighbors/hot_take` · h1: Está llamando un tipo que asegura que, después de doscientas vueltas, una canción es legalmente suya. / h2: Tiene lógica, posta. A la vuelta ciento cincuenta ya la sentís hija. / h1: Así que le mandó carta al artista pa' cobrar su parte. / h2: ¿Y contestó? / h1: El artista no. El vecino. / h2: ¿Qué quiere el vecino? / h1: Derechos de coautor. Él puso los golpes en la pared, justito en cada coro. / h2: Che, esos golpes quedan re bien. / h1: Tanto que ahora son dúo. Ensayan los jueves, con la pared en el medio.
- Después: `crowd-sings-louder/call_in` · h1: Llama un tipo que cantó tan duro en un concierto que la novia le pidió un break. / h2: ¿Del concierto o de la relación? / h1: De las dos cosas. / h2: Drástica la piba. / h1: Él estaba cantando la parte romántica, mirando a los ojos. / h2: Qué lindo gesto. / h1: A los ojos de la muchacha de adelante. / h2: Ah, pará, ahí tiene razón. / h1: Dice que la de adelante tenía mejor segunda voz. / h2: ¿Y hoy con quién anda? / h1: Con la de adelante. Ensayan en un motel porque la acústica, según él, es brutal.

**`NS06MD`**

- Antes: `bizarrap-session-request/ranking` · h2: Simulador de Sesión con Bizarrap, para que sepas si sobrevivís en la silla. Prueba uno: rimar con «colectivo» sin trabarte. Prueba dos: mirar a la cámara con gafas sin tentarte. Y la tres, la más brava: que la silla giratoria no dé la vuelta entera en mitad de la barra. Yo la fallé. Hice cuatro vueltas, grabé el estribillo mirando la pared y el pibe de atrás la sacó como remix.
- Después: `wedding-playlist-politics/fake_ad` · h2: [excited] ¿La tía quiere salsa, el novio quiere trap y vos querés irte con la dama de honor? Llega DJ Chantaje: suena lo que pague el último. Una señora puso cien y fueron seis boleros seguidos. El novio puso doscientos y volvió el trap. Yo puse un fernet y mi número: salió una balada, me sacó la dama de honor, y el DJ me facturó la pista, la hora y cada beso.

**`2BF46Q`**

- Antes: `song-on-repeat-neighbors/fake_ad` · h3: ¿Llevas doscientas vueltas al mismo temón y el vecino sospecha? Llegó Disfraz de Canción. / h1: Cada cincuenta repeticiones le cambiamos un instrumentito. / h3: El vecino cree que es música nueva y tú sigues en lo tuyo. / h1: Yo lo contraté. En la vuelta cien ya tenía flauta. / h3: ¿Y en la doscientas? / h1: Dos gallos, un acordeón y un señor hablando de colchones. / h3: ¿Se quejó el vecino? / h1: Está vendiendo boletos en su balcón. Vienen guaguas desde Ponce y yo no puedo apagarlo.
- Después: `festival-survival/roast` · h3: Este hombre fue a un festival y a la primera hora ya había perdido al grupo. / h1: Ellos se perdieron. / h3: Terminaste en la carpa de unos alemanes, embarrado hasta las cejas. / h1: Gente muy amable. / h3: Te pintaron un unicornio en la nalga. / h1: Arte de festival. / h3: Le tiraste foto y se la mandaste al jefe. / h1: Pa' pedirle el lunes. / h3: Te lo dio. / h1: ¿Tú ves? Gestión. / h3: El lunes y to's los demás, mi amor.

### phone-battery (4)

**`WD82E8`**

- Antes: `airplane-mode-weekend/would_you_rather` · h1: ¿Qué prefieres: un finde entero en modo avión o un finde con el celular al uno por ciento? / h2: Modo avión, posta. Ya lo hice: me puse la almohadita en el cuello, apagué la luz y le pedí maní a todos. / h1: Broder, el modo avión es un botón del teléfono. / h2: Ah. Con razón el vecino no me quería traer la mantita. / h1: ¿Y el cinturón que le pusiste al sofá? / h2: [pause] Esperá que aterrice y te contesto.
- Después: `ai-chatbot-life-advice/would_you_rather` · h1: Escoge: el mensaje pa' tu ex te lo redacta la inteligencia artificial, o tu pana borracho. / h2: El borracho. Por lo menos se acuerda de ella. / h1: Yo probé la máquina. Le pedí sonar maduro. / h2: ¿Y qué te escribió? / h1: «Entiendo tu dolor. Aquí tienes cinco pasos para sanar». / h2: Re frío. / h1: Lo mandé así, con los numeritos. / h2: ¿Y contestó? / h1: Su inteligencia artificial. Dice que ella está ocupada, pero que la mía le parece interesante. / h2: [pause] Che, ¿las máquinas están saliendo? / h1: Desde el martes. Y a nosotros nos tienen bloqueados.

**`KZVV5K`**

- Antes: `phone-at-two-percent/call_in` · h1: Tenemos a Tatiana, de Arecibo, al dos por ciento. Habla rápido. / h2: Dice que el único con el cable correcto es un señor en la fila. / h1: Que se lo pida. / h2: Se lo presta si ella escucha la historia del cable. / h1: Uno por ciento, Tatiana. / h2: El cable es del dos mil doce, vivió en tres casas y tuvo un adaptador. / h1: ¡Cuelga y corre! / h2: Se cayó la llamada. Pará, entra otra. / h1: ¿Tatiana? / h2: [pause] El señor. Desde el celular de ella, ya cargadito, y quiere seguir con lo del adaptador.
- Después: `dating-app-radius-at-work/hot_take` · h1: Veredicto: la app de citas a un kilómetro del trabajo es la forma más eficiente de amar. / h2: Hasta que te aparece el de recursos humanos. / h1: Con foto en la playa. Muy profesional. / h2: ¿Y le diste que sí? / h1: Pa' tener buen expediente. / h2: ¿Y a la contadora, a doscientos metros, que busca algo casual? / h1: Ahí estaba mi aumento. / h2: Boricua, la que te firma las vacaciones puso «sin dramas». / h1: [pause] Hicimos match. Ahora, pa' pedir un viernes libre, tengo que quedarme a dormir el jueves.

**`R7XB67`**

- Antes: `phone-at-two-percent/confession` · h1: Confieso algo: con dos por ciento me pongo a ver videos largos, por la adrenalina. / h3: Eso es un deporte extremo. / h1: El martes vi medio documental de ballenas y se me apagó. / h3: Yo te confieso una peor: llevo un cargador en la cartera y nunca te lo ofrezco. / h1: ¿Desde cuándo? / h3: Desde el verano. Me encanta verte sudar. / h1: Pues confieso la última. Ese cargador es mío. Te lo presté «por una horita».
- Después: `bedroom-inflatable-mattress/confession` · h1: Confieso: me enredé con alguien en un colchón inflable con un hoyito. / h3: ¿Y no lo parcharon? / h1: Nadie quiso parar. Los dos fingimos que estar bajito era moda. / h3: ¿Cuánto bajó? / h1: A la media hora estábamos en la losa, envueltos en plástico. / h3: Pues yo confieso: ese hoyito se lo hice yo. / h1: ¿Cómo que tú? / h3: Ese colchón es mío. Se lo presté pa' las visitas. / h1: ¿Y el hoyo cuándo fue? / h3: Un sábado anterior. Ese colchón tiene más historial que tú, mi amor.

**`50JZYN`**

- Antes: `phone-at-two-percent/nostalgia` · h1: Mi primer celular aguantaba la carga hasta la quincena. Hoy, con dos por ciento, un señor en la parada me prestó el cable exacto. Un ángel. El problema es que el cable era cortito, así que me quedé pegado a él, y empezó a contarme su vida en orden. A los veinte minutos íbamos por kínder. Llegué a cien, desconecté con cariño, y me miró serio: «¿Te vas? Falta la intermedia».
- Después: `street-food-after-la-placita/nostalgia` · h1: Me acuerdo de salir de La Placita a las cuatro con cinco pesos. El pinchero era psicólogo: «¿Con salsa o con ex?». Una noche pedí ex. Me dio dos pinchos, me prestó su celular y la llamamos. Contestó otro. El pinchero colgó, me dio la tercera brocheta gratis y me citó pa'l viernes. Llevo diez años en terapia de pincho, broder. Cobra por sesión y la salsa va aparte.

### same-outfit (4)

**`QR6ZCD`**

- Antes: `matching-outfits/mock_news` · h3: Noticia de última hora: dos señores llegan a la misma boda con la misma camisa de palmeras. / h1: Este reportaje lo auspicia Camisa de Emergencia: un sobrecito de bolsillo que se infla en una camisa nueva en tres segundos. / h3: Testigos aseguran que uno la activó en plena ceremonia. / h1: Se infló brutal. Parecía un salvavidas. / h3: El hombre salió flotando dos mesas y aterrizó en el bizcocho. / h1: Resultado: ya nadie habla de las palmeras. / h3: [pause] El novio, que era el de la otra camisa, pide que le devuelvan el bizcocho.
- Después: `coat-check-wrong-pocket/fake_ad` · h3: ¿Te fuiste de la disco con el abrigo de un desconocido y su vida entera en el bolsillo? / h1: Llegó Bolsillo Falso: le metemos a tu jacket pruebas de que eres interesante. / h3: ¿Como cuáles? / h1: Un boleto a Tokio, un número escrito con labial y la llave de un yate. / h3: ¿Y la gente se lo cree? / h1: El premium trae un anillo, pa' que crean que dejaste una boda a mitad. / h3: Lo probé. El muchacho revisó mi chaqueta y me buscó por las redes. / h1: ¿Y cayó? / h3: [pause] Cayó su esposa. El anillo era de él, mi vida. Revisen sus proveedores.

**`W0FC66`**

- Antes: `matching-outfits/confession` · h2: Confieso: le copio los outfits al boricua. De ahí salió mi marca, Gemelo Sin Querer, que te avisa qué se puso tu pana. El viernes llegué con su misma gorra, su misma cadena y su misma cara de sorpresa. Quise cobrarle derechos de coincidencia. El tipo ya me estaba esperando con mi buzo puesto, mis auris colgando y un acento argentino que, posta, le sale mejor que a mí.
- Después: `employee-discount-paycheck/fake_ad` · h2: Laburá en la tienda que amás con Sueldo Circular: cobrás, comprás con descuento de empleado y devolvés toda la plata antes de salir. Primer mes estrené tres camperas y debo el alquiler. Segundo mes me ascendieron a cliente. El plan premium te deja dormir en el probador. Anoche la gerente me encontró ahí en calzoncillos, con las tres camperas puestas, y me cobró la estadía. Con descuento.

**`0JP27V`**

- Antes: `matching-outfits/call_in` · h1: «¡Que se lo quite él!». Así entró la llamada: una señora y un señor en el supermercado con el mismo conjunto turquesa. / h2: Un clásico. ¿Quién llegó primero? / h1: Ella, por las frutas. Él, por los detergentes. / h2: Por antigüedad gana la señora. / h1: Él alega que el suyo tiene franja dorada. / h2: Ah, pará. La franja es jerarquía. / h1: El gerente, pa' acabar la pelea, les prestó a los dos el uniforme de la tienda. / h2: Joya. Resuelto. / h1: Llevan hora y media empacando compra, discutiendo a quién le queda mejor el chaleco.
- Después: `birthday-table-deposit/would_you_rather` · h1: Escoge: pagas tú todo el depósito de la mesa, o le cobras al corillo uno por uno. / h2: Pago. Cobrar es perder amigos. / h1: Pagaste en marzo y no has cobrado. / h2: Porque soy buena gente. / h1: Porque la que cumplía era la que te gusta. / h2: Una inversión sentimental. / h1: ¿Y cómo va la inversión? / h2: Se fue con el que llevó el bizcocho. / h1: [excited] ¿El del bizcocho de supermercado? / h2: De supermercado, boricua. Y se sacaron la foto sentados en mi mesa.

**`PCYZB1`**

- Antes: `mean-girls-rules/roast` · h3: ¿Tu pana repite la misma camisa toda la semana? Como en Mean Girls: los miércoles, rosado. Llegó Miércoles Rosa, una camisa rosada que te llega a la casa cada semana. / h1: Yo me suscribí. Ahora tengo una sola camisa, rosada, y me la pongo de lunes a lunes. / h3: Miércoles Rosa. No cambia a tu pana, pero por lo menos ahora combina con algo.
- Después: `bond-gadgets/fake_ad` · h3: ¿Quieres salir del motel sin que te vea nadie, como agente secreto? / h1: Presentamos Gafas Cero Cero Chisme: detectan a tu titi a tres cuadras. / h3: Y el reloj lanza una cortina de humo. / h1: Lo estrené el viernes. Me envolvió completo. / h3: ¿Te escapaste? / h1: Sonó la alarma de fuego y salió to'l motel en toalla. / h3: Incluida tu prima. / h1: Con su profesor de salsa. / h3: Gafas Cero Cero Chisme: no te esconden, pero ahora tienes con qué negociar.

### too-many-alarms (4)

**`PJ2FSV`**

- Antes: `seven-alarms/would_you_rather` · h3: Joshuan, de Lajas, pregunta: «¿Siete alarmas o un gallo?». Gallo, mi vida. Me prestaron uno. A las cuatro y media cantó, yo le pedí cinco minutitos y negociamos como adultos. Le gustó la almohada. Probó el mahón corto, la sábana fresca, el abanico. Hoy nos levantamos los dos a las once, él con antifaz, y su dueño anda por Lajas sin despertador, preguntando quién le dañó el gallo.
- Después: `double-date-breakup/call_in` · h3: Me escribe Joshuan, de Lajas: fue a una cita doble y la otra parejita terminó en el carro. Igual pidieron el menú degustación. Ella llora entre el pulpo y el postre, y Joshuan, tan caballero, la abraza y le seca el rímel. Su novia pidió un taxi y se fue con el otro, que ya estaba soltero. Joshuan escribe desde el plato siete: la cuenta le llegó a él.

**`2CSG61`**

- Antes: `seven-alarms/hot_take` · h2: En línea, Kenia, de Aibonito. Dice que posponer la alarma es entrenamiento mental. / h1: ¿Entrenamiento de qué? / h2: De decisiones. Toma siete antes de levantarse. / h1: La apoyo. Yo tomo catorce. / h2: Y asegura que con esa disciplina puede dirigir cualquier empresa. / h1: ¿La contrataron? / h2: La echaron enseguida, por llegar tarde. / h1: Diablo. ¿Y qué dijo ella? / h2: [pause] Que le den cinco minutitos para procesarlo.
- Después: `hangover-with-a-brunch-shift/call_in` · h2: Llama Kenia, de Aibonito: atiende el brunch con una resaca atroz y la mesa cuatro la reconoció. / h1: ¿De dónde? / h2: Anoche les sirvió tequila de rodillas, arriba de la barra. / h1: ¿Y qué le piden hoy? / h2: Que repita el especial. Con las rodillas. / h1: Diablo. ¿Y le dejan propina? / h2: Pusieron veinte pesos arriba de la servilleta. / h1: ¿Y ella qué hizo? / h2: [pause] Pidió cincuenta. El gerente la ascendió a espectáculo y la mesa cuatro ya reservó el domingo.

**`802XBB`**

- Antes: `seven-alarms/fake_ad` · h2: ¿Siete alarmas y seguís planchado? Llega Despertador Chusma. / h3: La primera vez que la pospones, lee en voz alta lo último que buscaste. / h2: La segunda, lee el mensaje que escribiste anoche y no mandaste. / h3: Con esa se levanta cualquiera de un brinco. / h2: ¿Lo probaste? / h3: Lo probé. Le puse voz de locutor romántico y dormí como nunca. / h2: Pará, la idea era que te diera vergüenza. / h3: Sonaba tan bonito que me convencí, estiré el dedo dormida y mandé el borrador. / h2: Uh. ¿Y el pibe? / h3: Contestó. Estamos desvelados los tres: él, yo y el despertador opinando.
- Después: `confession-fake-alarm/hot_take` · h2: Opinión: programar una llamada de rescate en la primera cita es de cobardes. Yo me voy de frente. / h3: Tú te fuiste por la ventana del baño la semana pasada. / h2: Era planta baja. / h3: Y dejaste la billetera en la mesa. / h2: Estrategia, para tener excusa de volver. / h3: ¿Y volviste? / h2: Volví. Ya la había usado. / h3: ¿Cuánto? / h2: [pause] La cena, un taxi y una cita con el siguiente. Me dejó el recibo y la propina anotada.

**`KXJR5Y`**

- Antes: `sunday-nap-confusion/would_you_rather` · h2: Elegí: despertar de la siesta a las ocho sin saber qué día es, o dormir de corrido hasta el lunes. / h3: Hasta el lunes. Así me salto la tristeza del domingo. / h2: Te suena la alarma de las siete y seguís en ropa de fiesta. / h3: Pues llego en ropa de fiesta. / h2: Con la marca de la almohada en la cara. / h3: Maquillaje de autor. / h2: Y roncando en la reunión. / h3: Un sonido envolvente. Me van a dar aumento, argentino, ya lo estoy sintiendo.
- Después: `hangover-with-a-brunch-shift/would_you_rather` · h2: Elegí tu brunch con resaca: atender a tu ex, o a tu futura suegra. / h3: A la suegra. Esa no me ha visto borracha. / h2: Anoche te vio. Estaba en la misma disco, perreando con el plomero. / h3: [excited] ¿La mamá de él? / h2: Y hoy pide mimosas en tu mesa. / h3: Se las sirvo con sonrisa y un «qué rico el plomero». / h2: Te va a extorsionar. / h3: Empate de secretos, argentino. / h2: No, porque ya le contó a tu novio que vos bailaste con la jarra. / h3: Pues la mimosa le sale a veinte, y sin champán.

### bail-when-shows (3)

**`HY467K`**

- Antes: `too-fast-to-dance/hot_take` · h1: Veredicto: no existe canción demasiado rápida pa' bailar. Existe gente floja. / h3: Tu primo Juancho intentó bailar drum and bass en la boda. / h1: Juancho es un atleta. / h3: Tenía un pie en el ritmo y el otro pidiendo ayuda. / h1: Eso es técnica. / h3: A los cuarenta segundos le gritó al DJ que la bajara. ¿Y tú qué hiciste? / h1: Pedí que la subieran y salí a enseñarle. / h3: Y duraste once segundos. El resto de la canción la bailaste sentado, moviendo una ceja.
- Después: `crying-in-the-car/roast` · h1: La boricua llora en el carro y dice que son las alergias. / h3: Son las alergias. Santurce está en flor. / h1: Tienes una balada de Ricardo Arjona en repetición y el rímel por la barbilla. / h3: Esa es de limpieza facial. / h1: Ayer te vi estacionada frente al motel donde te dejaron plantada. / h3: Estaba esperando un delivery. / h1: ¿De qué? / h3: De la dignidad. Dicen que está en camino desde marzo.

**`JAVR1V`**

- Antes: `too-fast-to-dance/fake_ad` · h3: Jomarie, de Trujillo Alto, quiere frenar a su primo, que baila drum and bass como si fuera una obligación. / h2: Para eso tenemos las Medias Velcro: se pega a la alfombra y listo. / h3: Las probó. Ahora baila de la cintura pa’ arriba, el doble de rápido. / h2: Sumale la campera de velcro. / h3: Quedó pegado a la pared. / h2: Joya. Problema resuelto. / h3: Jomarie dice que está moviendo las cejas tan rápido que ya despegó un cuadro.
- Después: `dj-request-hell/call_in` · h3: Jomarie, de Trujillo Alto, le pidió al DJ de una boda la misma canción cinco veces. / h2: ¿Cuál canción? / h3: La que le dedicaba el novio. El de la boda. / h2: Uh. ¿Es el ex? / h3: Desde hace tres semanas. Él se saltó la parte de avisarle. / h2: Zarpado. ¿Y el DJ? / h3: A la quinta agarró el micrófono: «Pa' Jomarie, y pa' que la novia vaya sabiendo». / h2: Pará, ¿por qué haría eso? / h3: Es el ex de la novia. Terminaron la noche tres solteros bailando y un bizcocho sin cortar.

**`642ASX`**

- Antes: `too-fast-to-dance/roast` · h1: Vi el video del argentino bailando perico ripiao y pensé que estaba en cámara rápida. / h3: La música sí. Él iba como quien hace fila en el banco. / h2: Es una estrategia. Bailo a la mitad de la velocidad y lo disfruto el doble. / h1: Se acabó el merengue, pusieron tres temas más y tú seguías en el primero. / h3: Cuando entró la balada estabas dando brinquitos como un loco. / h2: Claro, ahí recién me llegaba la parte rápida. / h1: Hay una señora esperando desde el sábado la vuelta que le prometiste. / h2: Decile que ya sale. Calculá que le llega en junio.
- Después: `crowd-sings-louder/roast` · h1: En el concierto el argentino cantó tan duro que el artista se quitó el audífono pa' mirarlo. / h3: Y le hizo señas de que bajara. / h2: Era una invitación a subir. / h1: Fue a buscarte seguridad. / h2: A escoltarme al escenario. / h3: Te escoltaron al estacionamiento, sin camisa y todavía en el coro. / h1: ¿Y la camisa? / h2: Se la tiré a la tarima en la parte emotiva. / h3: Pues la tiene puesta el guitarrista. / h2: [pause] ¿Ven? Estoy entrando a la banda por partes.

### birthday-restaurant (3)

**`703MCW`**

- Antes: `restaurant-birthday-song/roast` · h2: En su cumple, cantaron los mozos y ella puso cara de «ay, no me lo esperaba». / h3: No me lo esperaba. / h1: Hiciste tú la reserva. Escribiste: «Cumpleañera, con sombrero grande». / h3: Pa' que saliera bonito. / h2: Y pediste que repitieran el coro, porque no te salió la lágrima. / h3: La primera toma quedó seca. / h1: La segunda también. / h3: En la tercera lloré real. Fue cuando llegó la cuenta y vi que me tocaba.
- Después: `birthday-table-deposit/roast` · h2: Depósito de la mesa de cumpleaños: trescientos pesos. El grupo se partió en tres. / h3: Yo puse lo mío. / h1: Tú pusiste un corazón y una foto de tus uñas. / h2: Y vos, boricua, de golpe no sabés leer. / h1: Es que el mensaje era largo. / h3: Eran cinco palabras: «Paguen o no entran, cabrones». / h1: Pues yo pagué por tres panas. / h2: ¿Cuáles panas? / h1: Los que me juraron que me invitan al after. / h3: Habla claro, ¿y dónde están? / h1: En la mesa de al lado, brindando con mi depósito.

**`VS6GJ8`**

- Antes: `restaurant-birthday-song/ranking` · h1: «¡Que se pare, que se pare!». Los meseros se equivocaron de mesa y me rodearon con sombrero, palmas y bizcocho. Mi cumpleaños es en julio. ¿Qué hice? Soplé la vela, me aguanté las lágrimas y di un discurso. El verdadero cumpleañero me miraba desde la mesa tres, sin na'. Yo, triunfante. Hasta que llegó la cuenta, con el bizcocho de ocho pisos, y desde la mesa tres me gritaron: «¡Felicidades!».
- Después: `bouncer-recognizes-work-badge/confession` · h1: Me toca hablar claro: los sábados trabajo de portero en Santurce. Chaleco negro y cara de funcionario. El viernes llegó el jefe de mi otro trabajo, en zapatos de oficina. «Con ese calzado no, caballero». Me reconoció y se puso blanco. Le dije: «El lunes me aprueba la gasolina y entra descalzo». Entró descalzo y bailando como pato. El lunes me aprobó la gasolina, el peaje y un masaje.

**`QF51YQ`**

- Antes: `restaurant-birthday-song/would_you_rather` · h2: Elegí: que te canten diez mozos, o el cocinero solo, mirándote fijo, sin aplaudir. / h1: Los diez mozos, pa' poder pararme y cantar más duro que ellos. / h2: Es tu cumpleaños, boricua. / h1: Con más razón. ¿Quién canta mi canción mejor que yo? / h2: Casi todos. / h1: La semana pasada les robé el coro y la mesa del fondo me tiró propina. / h2: ¿Y los mozos? / h1: Ofendidos. El sábado me contrataron pa' cantarle a otros, y a esos yo les subo un tono.
- Después: `work-trial-unpaid-shift/would_you_rather` · h2: Elegí: una semana de prueba sin paga en un restorán, o en un motel. / h1: En el motel. Se ve más descansado. / h2: Te toca cambiar sábanas y avisar cuando se acaba la hora. / h1: ¿Y se puede escuchar? / h2: Es obligatorio, para calcular. / h1: ¿Y si no terminan? / h2: Golpeás y decís «caballero, su tiempo». / h1: A mí me tocaron la puerta el martes. / h2: Pará, ¿vos eras cliente? / h1: En mi descanso. Era semana de prueba y yo quería probarlo to'.

### failed-diet (3)

**`615TDQ`**

- Antes: `cheat-day-to-cheat-week/would_you_rather` · h1: Escoge: te subes a la báscula ahora, o me cuentas tu semana. / h2: La semana. Arranqué la dieta el lunes. / h1: ¿Y el martes? / h2: Cumpleaños. / h1: ¿Miércoles? / h2: Las sobras del cumpleaños. No se tira comida. / h1: ¿Jueves? / h2: Una alcapurria que estaba solita. / h1: Y hoy viernes, ¿empiezas otra vez? / h2: Obvio, hoy sí. / h1: ¿A qué hora? / h2: Después de la tripleta, pa' llegar con fuerzas.
- Después: `washed-hand-stamp/would_you_rather` · h1: Escoge: se te borra el sello de la disco, o te sale estampado en la frente. / h2: En la frente. Ya me pasó: me dormí encima de la mano. / h1: ¿Y quisiste volver a entrar? / h2: El patovica me miró la frente y dijo que el sello estaba al revés. / h1: ¿Y qué hiciste? / h2: La vertical en la vereda, con los bolsillos cayéndose. / h1: Diablo. ¿Entraste? / h2: Cargado por el patovica, cabeza abajo, saludando a mi ex.

**`8BYGBS`**

- Antes: `diet-day-pizza/nostalgia` · h2: Me acuerdo del primer día de mi dieta. Justo cayó una pizza en la cabina. / h1: La pedí yo, pa’ celebrarte. / h2: Y me la pusiste abajo de la nariz. / h1: Pa’ que entrenaras el carácter. / h2: Aguanté una banda. Cuarenta minutos mirando la caja. / h1: Y de repente te vimos con queso en una ceja. / h2: Fui a olerla y me tropecé. / h1: ¿Con las ocho porciones? / h2: Igual sigo a dieta. Esa fue la despedida. / h1: Eso fue en abril.
- Después: `locker-room-towel-mixup/nostalgia` · h2: Me acuerdo de mi primer gimnasio, a los veinte: agarré una toalla que no era la mía. / h1: Y te secaste la cara con orgullo. / h2: Estaba tibia, húmeda, con olor a tipo que hace piernas. / h1: Eso te marca de por vida. / h2: Después apareció el dueño: un ropero, en pelotas, buscándola. / h1: ¿Y tú? / h2: Se la devolví dobladita, como en hotel. / h1: ¿Y te perdonó? / h2: Me dijo que la lave y la lleve limpia a su casa. / h1: ¿Se la llevaste? / h2: Todos los sábados, desde hace seis años. Ya le lavo también los calzoncillos.

**`JDC1YK`**

- Antes: `diet-day-pizza/ranking` · h3: Tengo el ranking de excusas pa' comer pizza el primer día de dieta. Tercera, la del argentino: «Es masa finita, casi aire». / h2: Aire con muzzarella. Comprobado. / h3: Segunda, la del boricua: «Yo le quito el queso». / h1: Y se lo quité. / h3: Y te lo comiste aparte, enrolladito. / h1: Eso ya es otra comida. / h3: Primera, la mía: pedirla con brócoli. / h2: ¿Eso es excusa? / h3: Es compañía. El brócoli sigue en la caja, solito, haciendo dieta por mí.
- Después: `confession-secret-storage-unit/roast` · h3: Descubrí que el boricua paga un depósito hace dos años. / h1: Es un archivo. / h2: ¿De qué cosas? / h3: Tres cajas de peluches y una silla. / h1: Una silla muy importante. / h2: ¿Importante por qué? / h3: Dice que en esa silla se le declaró a cuatro personas distintas. / h2: Uh. Una silla con antecedentes. / h1: Funciona. No la puedo botar. / h3: Pues ayer te la cogí prestada. / h1: [excited] ¿Pa' qué? / h3: [pause] Pa' probarla. Funciona brutal. Ahora la quiero con custodia compartida.

### fake-delay (3)

**`8150DV`**

- Antes: `award-show-moments/confession` · h3: Confieso: tengo un discurso de premio ensayado desde la escuela. / h1: ¿Pa’ cuál premio? / h3: El que caiga. / h1: Tíralo. / h3: «No me lo esperaba. Primero, a mi gata, que nunca creyó en mí…». / h1: Te dejo terminar, pero… / h3: Ahí. Eso es lo que ensayo: seguir cuando me quitan el micrófono. / h1: ¿Y con quién practicas? / h3: [pause] Contigo. Llevas dos años interrumpiéndome sin cobrar.
- Después: `award-show-moments/would_you_rather` · h3: ¿Tú qué aguantas mejor: que te arrebaten el micrófono como a Taylor en el dos mil nueve, o dar un discurso de una hora? / h1: Una hora. Yo tengo gente que agradecer. / h3: Al barbero, al que te presta el cargador y a la señora de los bacalaítos. / h1: Y a mis tres ex. / h3: ¿A las ex pa' qué? / h1: Pa' que me vean con el premio. / h3: Pues a la segunda sube una, te quita el micro y dice «te dejo terminar, pero primero mis tres mensualidades». / h1: Diablo. ¿Y el público? / h3: De pie, pidiéndote recibo.

**`NZEZCF`**

- Antes: `directing-the-olympic-opening/mock_news` · h1: Móvil desde la línea: una oyente propone que cada delegación olímpica entre saludando como en fiesta de familia. / h3: ¿Con beso y to'? / h1: A cada persona del estadio, una por una, sin saltarse a nadie. / h3: Hay ochenta mil. / h1: Ella sacó la cuenta: el primer país termina de saludar pa'l verano que viene. / h3: ¿Y los otros doscientos? / h1: Esperan afuera con la neverita. / h3: ¿Y las competencias cuándo? / h1: Después de la despedida, que en su casa dura el doble.
- Después: `edible-movie-plot/call_in` · h1: En la línea, un oyente que se comió una gomita y lleva tres horas viendo una película buenísima. / h3: ¿De qué trata? / h1: De un pollo que da vueltas solo en la oscuridad. / h3: Mi amor, ¿tiene sonido? / h1: Un zumbidito. / h3: ¿Y subtítulos? / h1: Un relojito en la esquina que va bajando. / h3: Ay, no. ¿Está mirando el microondas? / h1: Y acaba de aplaudir. Dice que el pollo tuvo un final brutal. / h3: Que no lo apague, que ahora quiero ver la secuela.

**`4FRMC7`**

- Antes: `too-many-subscriptions/call_in` · h1: Llama un muchacho que paga una plataforma hace dos años por una sola serie. La serie se acabó. / h2: ¿Y por qué sigue, loco? / h1: Le da pena darse de baja. Dice que se tenían cariño. / h2: Re sano. ¿La plataforma le dice algo? / h1: Le mandó mensaje: «No hay temporada nueva, pero aquí estamos». / h2: Uh. ¿Y él? / h1: Contestó «yo también» y pagó el año por adelantado. / h2: ¿Se están casando? / h1: Todavía no. Ella pidió la contraseña de su otra plataforma.
- Después: `life-hacks-that-fail/would_you_rather` · h1: Escoge truco viral: pasta de dientes pa' el chupón, o hielo en la cara pa' la juma. / h2: Pasta en el chupón. Ya la probé en Palermo. / h1: ¿Y se borró? / h2: Quedó blanco, mentolado y más grande. / h1: ¿Y tu pareja? / h2: Preguntó por qué mi cuello huele a dentista. / h1: Yo probé el hielo: metí la cara en la neverita del after. / h2: ¿Y se te fue la resaca? / h1: Se me pegó la lengua a una cerveza. Entré a sala de emergencia con la lata puesta.

### family-chat (3)

**`9FMJCW`**

- Antes: `latin-dub-openings/ranking` · h2: Ranking de openings del doblaje latino. Tercero, «Pokémon». Segundo, «Caballeros del Zodiaco». / h1: Y primero, «Cha-La Head-Cha-La», sin discusión. / h2: La canto entera, como la grabó Ricardo Silva. / h1: Dale, sin mirar. / h2: «El cielo resplandece…», y después viene… chala, chala, chalita. / h1: Esa parte no existe. / h2: En mi casa existía. / h1: Con razón en tu grupo familiar te tienen guardado como «Chalita».
- Después: `gta-cheat-codes/hot_take` · h2: El mejor truco de «GTA» para la vida adulta es el de la plata. No se discute. / h1: Mentira. El de bajar las estrellas de búsqueda. / h2: ¿Para qué querés ese? / h1: Pa' cuando salgo del motel y me ve la prima de mi novia. / h2: Seis estrellas, helicóptero y todo. / h1: Tecleo el código y ella me saluda como si na'. / h2: ¿Y si te olvidás la combinación? / h1: La hice anoche, nervioso, broder. Me salió el tanque. [pause] Salí del motel en tanque y ahora me vio to'l barrio.

**`Y4QQHG`**

- Antes: `family-group-chat/mock_news` · h2: Informan desde el grupo familiar: el tío del pulgar cambió de reacción. / h1: No puede ser. / h2: A las nueve y cuarto le puso un corazón a una foto de sopa. / h1: Esa familia no duerme hoy. / h2: Su esposa exige explicaciones. La sopa no era de ella. / h1: ¿De quién era la sopa? / h2: De la señora que agregaron por error en abril y manda flores todas las mañanas. / h1: ¿El tío ha hecho declaraciones? / h2: Una sola, hace un minuto. Un pulgar.
- Después: `breakup-streaming-profiles/mock_news` · h2: Último momento: dos ex siguen compartiendo cuenta de series seis meses después de cortar. / h1: Ninguno quiere perder su historial. / h2: Ella le llenó el perfil a él con documentales de «cómo saber si sos tóxico». / h1: Y él le dejó su serie en pausa justo encima del spoiler. / h2: Los vecinos reportan gritos a las dos. / h1: Ahora ella arrancó a ver novelas turcas de ciento veinte capítulos. / h2: Eso ya es declaración de guerra. / h1: El algoritmo la juntó con la novia nueva de él, que ve las mismas. Están saliendo las dos y la cuenta la sigue pagando el tipo.

**`NTYFMB`**

- Antes: `family-group-chat/call_in` · h3: Audio de Xiomy, de Toa Alta: por error la hicieron administradora del chat de la familia. Primera medida: prohibió las flores de buenos días. A las ocho había tres titis ofendidas, un primo traficando rosas por privado y la abuela fundando otro grupo, «Flores Libres», con cuatrocientos miembros. Xiomy lleva desde el martes pidiendo entrar. La tienen en lista de espera.
- Después: `walk-of-shame-dog-disguise/mock_news` · h3: Última hora desde Condado: reportan a una mujer en lentejuelas paseando un chihuahua a las siete. El chihuahua no es suyo. Testigos aseguran que lo cogió en casa de un muchacho pa' disimular la noche. El perro, indignado, se plantó frente a la panadería y no camina sin su quesito. Ella lleva cuarenta minutos negociando. Y la titi del muchacho acaba de pasar y saludó al perro por su nombre.

### family-dance-uncle (3)

**`WYZSYV`**

- Antes: `wedding-dance-floor-uncle/roast` · h3: Mi compañero boricua dice que él no es el tío que se adueña de la pista. Que él es joven y tiene estilo. El sábado, en la boda, se amarró la corbata en la frente, armó el trencito, le quitó el micrófono al DJ y cerró bailando salsa con la novia, la suegra y una mata. [pause] El primo que grabó subió el video y le puso de título «Tío». Ya va por diez mil vistas.
- Después: `dating-app-radius-at-work/confession` · h3: Confieso: en el turno pongo la app de citas a un kilómetro. El jueves me salió el compañero que no podía cubrirme porque estaba «malísimo»: foto sin camisa, un piso más abajo, hace dos minutos. Le escribí: «O me cubres el viernes o el jefe ve ese abdomen de enfermo». Me cubrió. Y el abdomen entró en la negociación. Ahora le da fiebre to' los jueves en mi casa.

**`WRQ853`**

- Antes: `wedding-dance-floor-uncle/would_you_rather` · h2: Boda sin papelones: te cubrimos contra el tío que baila o contra el primo que graba. Elegí uno. / h1: El primo. Lo que él graba se queda en internet pa' siempre. / h2: Joya, le ponemos una gorra delante del lente. / h1: ¿Y el tío? / h2: Ese queda suelto. / h1: Suelto no. ¿Cuánto cuesta cubrir los dos? / h2: Imposible, loco. Son la misma persona. / h1: [pause] ¿El tío se graba solito? / h2: Con el brazo estirado, mientras hace el trencito.
- Después: `reggaeton-song-and-the-ex/fake_ad` · h2: ¿Suena la canción que te dedicó tu ex justo cuando estás perreando con otra? / h1: Llegó Tapón Bellaco: unos auriculares que cambian ese tema por un jingle de salchichas. / h2: Los usé en Santurce. Perreé bárbaro. / h1: Al ritmo de salchichas. / h2: Mi ex me vio feliz y creyó que la superé. / h1: Éxito total. / h2: Vino a felicitarme y le canté el jingle en la oreja. / h1: ¿Y se fue ofendida? / h2: Se enamoró de nuevo, che. Me escribe cada vez que ve un pancho.

**`M2BCET`**

- Antes: `wedding-dance-floor-uncle/hot_take` · h2: Mi postura: el tío que se adueña de la pista es el único profesional en una boda. El DJ cobra por horas, el fotógrafo se cansa, los novios se van. Él sigue. En la última, prendieron las luces, subieron las sillas y quedó solo, haciendo el pasito con la escoba. El primo, filmando. Y el de seguridad, que ha visto mil fiestas, se sacó la gorra y le preguntó si daba clases los lunes.
- Después: `chargeback-for-bottle-service/confession` · h2: Me hago cargo: puse el servicio de botella en mi tarjeta y al otro día quise desconocerlo. Llamé al banco indignado: «Me clonaron». La señora me mandó el video: yo, parado en el sillón, gritando «¡invito yo, la vida es una, traé la que tiene bengalas!». Y mi firma, en el brazo del mozo. Le pedí perdón al banco, loco. Me dio un descubierto y el número del mozo.

### food-fridge-thief (3)

**`1TWYFV`**

- Antes: `the-rock-cheat-meals/ranking` · h2: ¿Tu comida trampa no impresiona a nadie? Probá Torre Titánica, inspirada en los pancakes que The Rock se come en su día libre. Ranking de clientes. Tercero, ella: probó una orillita y subió la foto. Segundo, el boricua: se comió la torre y pidió otra pa' la foto. Y primero, yo: la armé, la fotografié y la comí cuatro días, frío, parado, con la heladera abierta.
- Después: `celebrity-fragrance/fake_ad` · h2: Si Cristiano tiene perfume, yo también. Llegó Resaca Pour Homme: notas de fernet, sábana ajena y pizza fría a las nueve de la mañana. Un rocío y todos saben que anoche la pasaste bárbaro. La edición limitada trae un fondo de ex furiosa. Me lo puse para una entrevista, loco. El jefe cerró los ojos, olió hondo, preguntó dónde era la fiesta y se fue conmigo antes de firmar.

**`1D2WCD`**

- Antes: `fridge-food-thief/mock_news` · h1: Boletín de la nevera: desapareció un pastelillo con etiqueta «BORICUA, NO TOCAR». En la escena, una nota: «Estaba brutal. Atentamente, el boricua de mañana». Los peritos confirman que la letra es mía, la fecha es de mañana y las faltas de ortografía también. Estoy muy molesto con ese tipo. Pero como ya sé que estaba brutal, voy a ir calentando el aceite.
- Después: `resaca-en-la-marquesina/mock_news` · h1: Boletín desde una marquesina en Guaynabo: hombre con resaca amanece en la silla donde juró que se iba temprano. A las siete, el vecino prendió la hidrolavadora. El afectado intentó negociar con la manguera y quedó empapado, en calzoncillos y con un tatuaje de calcomanía que dice «Wanda». La tal Wanda declara desde la cocina que ya hizo desayuno y que nadie se va. Fin del boletín.

**`T3YMC0`**

- Antes: `fridge-food-thief/call_in` · h3: Una oficinista deja notitas en su almuerzo, y el ladrón se las está contestando. / h2: ¿Cómo que le contesta? / h3: Con reseña. «Arroz, tres estrellas. Faltó sal». / h2: Re atrevido. ¿Y ella qué hizo? / h3: Se lo tomó personal. Cambió la receta. / h2: ¿Funcionó? / h3: «Mucho mejor. Cuatro estrellas. Extrañé un postre». / h2: Decime que no le está haciendo postre. / h3: Flan casero, con caramelo extra. Dice que de esta semana no pasan las cinco estrellas.
- Después: `employee-discount-paycheck/roast` · h3: El argentino cogió un trabajo en una tienda de tenis na' más por el descuento. / h2: Cuarenta por ciento. Una locura. / h3: Llegó tu primer cheque y saliste debiendo. / h2: Es inversión. / h3: Compraste el mismo par en tres colores y uno talla de mujer. / h2: Para regalar. / h3: Pa' la gerente, que te tiene babeando. / h2: ¿Y se lo di o no? / h3: [pause] Se lo diste con recibo de cambio. Lo cambió y con los chavos invitó al muchacho del almacén.

### holiday-sleep (3)

**`W9PBA9`**

- Antes: `road-trip-first-asleep/ranking` · h3: Ranking de dormidos en un viaje por la isla. Tercera: yo, que cierro los ojos en Caguas y los abro en Ponce preguntando si ya llegamos. Segundo: el argentino, que ronca antes de que prendan el carro, y ronca con acento. Y primero: el boricua, que jura que no se duerme porque él es el que va guiando. [pause] Mi amor, guiaba yo. Tú ibas atrás agarrado al volante de juguete de tu sobrino.
- Después: `gummy-at-board-game-night/mock_news` · h3: Atención desde Cupey: noche de juegos con gomitas de las que pegan. Van tres horas explicando las reglas. El banquero pregunta si los billetitos pagan la luz. Dos se casaron en la estación de tren y otro llora de verdad en la cárcel del tablero. Nadie llama a nadie porque nadie se acuerda cómo se desbloquea un celular. Les informa su reportera, desde adentro del hotel rojo. Cabe bien rico.

**`WN064R`**

- Antes: `road-trip-first-asleep/roast` · h3: Llamada de Dianelys, de Lajas: su novio se duerme antes de salir de la marquesina. / h2: Yo respeto el descanso ajeno. / h3: Porque te dormiste en la fila de la gasolinera. / h2: Fue una pausa técnica. / h3: Con la boca abierta y una papita pegada al labio. / h2: La estaba guardando pa' después. / h3: Dianelys, copia nuestro método: a él le ponemos un audio que suena igualito a su jefe. / h2: Pará. ¿Ese era un audio? ¡Yo pedí disculpas y prometí llegar temprano!
- Después: `weed-smell-at-open-house/call_in` · h3: Dianelys, de Lajas, fue a ver un apartamento y desde el ascensor olía a pasto. / h2: ¿Césped recién cortado? / h3: Del otro, argentino. El corredor jura que es incienso del inquilino anterior. / h2: Qué incienso zarpado. / h3: Ella preguntó por el baño y de ahí salió un señor comiendo cereal directo de la caja. / h2: ¿El inquilino anterior? / h3: El corredor. Dijo «yo soy el incienso» y se acostó en el piso. / h2: ¿Y ella qué hizo? / h3: Firmó el contrato. Lleva dos días con él, mirando cómo brilla la nevera.

**`DG0D8V`**

- Antes: `road-trip-first-asleep/would_you_rather` · h1: Tres panas llaman bajito: el cuarto se quedó dormido antes de que arrancara el carro. / h3: ¿Lo despiertan o le pintan un bigote? / h1: Peor. Nunca arrancaron. Siguen en la marquesina haciendo ruidos de carretera. / h3: ¿Cómo que ruidos? / h1: Uno sopla como viento, otro mece el carro y la otra grita «¡peaje!» cada media hora. / h3: ¿Y el dormido se lo cree? / h1: Abrió un ojo, preguntó por dónde iban y le contestaron «por Salinas». / h3: Ay, bendito. ¿Y volvió a dormirse? / h1: Ya quisieran. Ahora exige parar a comer mariscos, y están buscando quién se los lleve a la marquesina.
- Después: `pisco-sour-birthday-karaoke/call_in` · h1: Llama Renzo desde Barranco, en Lima: se anotó al karaoke con el nombre de su ex, pa' pasar de incógnito. / h3: ¿Y le funcionó? / h1: El animador es primo de ella. / h3: Ay, qué horror. ¿Qué hizo el primo? / h1: Lo anunció así: «Con ustedes, la ex, versión barba». / h3: ¿Cuántos piscos llevaba ese hombre? / h1: Siete. Cantó una de despecho de rodillas. / h3: ¿Y el primo? / h1: Transmitiendo en vivo pa' la tía. / h3: Que corte la transmisión. / h1: Tarde. Ella entró al bar y exigió que se la cante de nuevo, afinado.

### house-food-order (3)

**`P228ND`**

- Antes: `booth-food-order-whatever/hot_take` · h2: Yo defiendo el «lo que sea». No es indecisión, es confianza en el otro. Ahora, la confianza tiene límites. Sushi no, que está frío. Pizza no, que ayer. Empanadas, sí, pero las de la esquina de mi casa en Lanús. China sí, pero sin arroz, sin salsa y que no sea china. Y el postre, que sea sorpresa, siempre que sea flan. Mirá, vos pedí lo que sea. Posta. Sos libre.
- Después: `confession-bought-own-drink/confession` · h2: Confieso: en el boliche me mando un trago a mí mismo para parecer deseado. Le doy propina doble al barman para que señale a una piba misteriosa al fondo. El sábado el tipo señaló a una de verdad. La mina miró el trago, me miró, vino y dijo: «Yo no te mandé nada, pero si estás pagando...». Tres tragos, dos tacos y un taxi después, ni me preguntó el nombre. La fantasía sale carísima, loco.

**`PXFSJP`**

- Antes: `booth-food-order-whatever/confession` · h1: «¿Chino?». «No». «¿Pizza?». «Anoche». «¿Y qué tú quieres?». «Lo que sea». Si ese soy yo, y en esta cabina lo soy, existe Caja Cerrada: te llega una comida sorpresa, sellada, sin devolución. Yo la pedí. La miré, la olí por la esquinita y la veté. Sin abrirla, broder. Eso ya no es ser mañoso, eso es talento. La caja lleva ahí desde el jueves y tampoco le gusto yo.
- Después: `washed-hand-stamp/fake_ad` · h1: Pa' los que salen a fumar y vuelven sin sello: llegó Sello Eterno, un tatuaje de la disco que no se borra ni con gasolina. Yo me lo hice. Entré gratis to' los fines. El lío es que la disco cerró y ahora es una ferretería. Me dejan pasar igual, broder. Perreo entre los martillos, el guardia me saluda, y el domingo me vendieron un taladro con descuento de VIP.

**`TYFHFN`**

- Antes: `booth-food-order-whatever/call_in` · h2: Llamada de la pizzería, che. El muchacho quiere confirmar qué pedimos. / h1: Dile que lo que sea. / h2: Ya le dijiste eso ayer. / h1: ¿Y qué trajo? / h2: Una caja vacía con una notita: «Ahí está lo que sea». / h1: Pues hoy dile que nos sorprenda. / h2: Dice que la sorpresa es que hoy tiene hambre él. / h1: ¿Y pidió algo? / h2: Lo que sea. Está esperando que se lo mandemos nosotros.
- Después: `dating-app-radius-at-work/mock_news` · h2: Último momento: alguien puso la app de citas a cien metros en pleno horario de radio. / h1: Qué falta de respeto. ¿Qué le salió? / h2: El guardia, el muchacho de la cafetería y un perfil con gorra negra. / h1: ¿Cómo que gorra negra? / h2: Foto en la cabina y biografía: «Yo soy el alma de esta emisora». / h1: Un hombre brutal. / h2: Boricua, te diste like a vos mismo. / h1: No había nada mejor a cien metros. / h2: Pues hay match. La aplicación ofreció ayuda psicológica.

### karaoke-ban (3)

**`VGP11T`**

- Antes: `karaoke-ban/mock_news` · h3: Última hora: la cabina le prohíbe oficialmente al argentino cantar baladas en karaoke. / h2: Es censura artística. / h3: Testigos aseguran que en la nota alta se activaron las alarmas de dos carros en el estacionamiento. / h2: Eso se llama potencia. / h3: El bar emitió un comunicado: «Puede volver cuando guste, sin micrófono». / h2: ¿Y vos no tenés ninguna prohibida? / h3: Ninguna. Yo canto to' perfecto. / h2: Tengo entendido que en ese mismo bar no te dejan hacer «Libre soy» con tacos arriba de la mesa. / h3: [pause] Eso fue una función benéfica.
- Después: `bedroom-smart-watch/hot_take` · h3: Pa' mí, el que se mete a la cama con el reloj inteligente puesto no quiere amor, quiere estadísticas. / h2: Exagerás. Es para cuidar el corazón. / h3: El tuyo, en plena faena, te felicitó por cerrar el anillo de ejercicio. / h2: Venía atrasado en la semana. Me puse re contento. / h3: Luego preguntó: «Parece que estás en la elíptica. ¿Registro la sesión?». / h2: Le puse que sí, para sumar. / h3: ¿Y cuánto duró ese entrenamiento? / h2: [sighs] Cuatro minutos. Lo anotó como estiramiento.

**`EERNQP`**

- Antes: `karaoke-ban/ranking` · h1: Las canciones que me tienen prohibidas en karaoke. Tercera: «My Heart Will Go On», por treparme a la mesa. / h3: La segunda me la sé. Fue una salsa y duraste el doble que el sonido. / h1: Los dos sopranos se rindieron antes que yo. / h3: ¿Y la primera? / h1: «Cumpleaños feliz». / h3: ¿Eso es de karaoke? / h1: Desde que la canté en versión larga. Cuando acabé, la nena del bizcocho ya había cumplido otro. / h3: Y tú pidiendo que prendieran las velitas nuevas.
- Después: `reggaeton-song-and-the-ex/ranking` · h1: Ranking de canciones peligrosas con la ex en la pista. Tercera: la que bailaron la primera noche. / h3: Segunda: la que ella pide justo cuando te ve pegado a otra. / h1: Y la primera, la que te dedicó y tú no te sabes completa. / h3: Esa la cantaste mal y ella vino a corregirte. / h1: Vino cerquita. / h3: Tan cerquita que tu cita pidió un carro. / h1: [excited] Fue un momento brutal. / h3: Ella terminó el coro, te besó el cuello y pidió que le devuelvas el cargador. / h1: [pause] Nunca me habían cobrado algo tan caliente.

**`4P07VT`**

- Antes: `karaoke-friendship-enders/roast` · h3: Tu karaoke es una falta de respeto. No lees la pantalla. / h1: Yo interpreto. La pantalla es una sugerencia. / h3: En «Bohemian Rhapsody» metiste una estrofa sobre alcapurrias. / h1: Estaba haciendo falta. Esa parte era muy larga. / h3: Y la máquina te dio noventa y ocho. / h1: [excited] ¡Wepa! Ahí tienes al jurado. / h3: Esa máquina no mide afinación. / h1: ¿Y qué mide? / h3: Cuántos vecinos llamaron. Los dos que faltan estaban de vacaciones.
- Después: `super-bowl-halftime-best/roast` · h3: Este hombre vio a Bad Bunny en el medio tiempo y salió convencido de que el próximo es él. / h1: Presencia tengo. / h3: Tienes un parlante metido en un carrito de supermercado. / h1: Es escenografía. / h3: Te trepaste en el techo de la panadería sin camisa. / h1: Había una multitud. / h3: La fila del pan. / h1: Y me gritaban cosas. / h3: «¡Bájate, borracho!». / h1: En inglés suena más internacional. / h3: Te lo gritaron en inglés, mi amor. Eran turistas.

### landlord-tomorrow (3)

**`BY1X41`**

- Antes: `landlord-says-tomorrow/roast` · h2: Llama Brian, de Carolina: el casero le dice «mañana» desde marzo. / h3: Brian, tu casero y el argentino se criaron juntos. / h2: Yo cumplo mis cosas. / h3: Me debes un audífono desde el dos mil veinticuatro. / h2: Mañana te lo traigo. / h3: ¿Ves? Brian, preséntalos, a ver si entre los dos se anulan. / h2: Che, Brian escribe que el casero apareció hoy. / h3: ¡Wepa! ¿Y arregló la ducha? / h2: [pause] No. Le pidió prestado un audífono y quedó en devolverlo mañana.
- Después: `fake-rental-viewing/call_in` · h2: Llama Brian, de Carolina: encontró un depto en Condado por trescientos pesos, pero había que pagar la visita. / h3: Brian, mi vida, eso huele a estafa desde Bayamón. / h2: Pagó. Le mandaron la dirección y era una barra. / h3: Ay, no. / h2: El agente lo recibió con un trago y le dijo que la cocina «viene después». / h3: ¿Y las fotos del apartamento? / h2: Sacadas de un catálogo. El sofá todavía tenía el precio. / h3: Pues que lo denuncie. / h2: No puede. Desde el viernes el agente es él. Ya cobró nueve visitas.

**`96ZADY`**

- Antes: `landlord-says-tomorrow/ranking` · h2: Ranking de excusas de caseros. Tres: «mañana paso». Dos: «el plomero está en un cumpleaños». / h3: ¿Y la primera? / h2: «La gotera le da carácter al departamento». / h3: El mío me dijo que la mía es una fuente decorativa y me subió la renta. / h2: No te creo. / h3: La mata de hongo la cobra como jardín. / h2: ¿Y vos pagaste? / h3: Pagué. Le puse dos pececitos y ahora, cuando él viene a verlos, le cobro entrada.
- Después: `roommate-airbnb-overlap/ranking` · h2: Mi roommate alquila el sofá y armé ranking de hallazgos. Tercero, un alemán en ojotas. / h3: ¿Y segundo? / h2: Una pareja reconciliándose fuerte. / h3: ¿Fuerte cómo? / h2: El sofá quedó con opiniones. / h3: ¿Y el primero? / h2: Yo. Volví en pedo, no reconocí mi cama y me pagué la noche por la aplicación. / h3: Ay, no. ¿Y dejaste reseña? / h2: «Huésped ruidoso. Lloró abrazado a un control remoto». Una estrella. Y el reembolso me lo negué.

**`YW1DKF`**

- Antes: `landlord-says-tomorrow/would_you_rather` · h3: Una muchacha pregunta por teléfono: ¿casero que dice «mañana» pa' siempre, o casero que llega a las seis a arreglar sin avisar? / h2: El del mañana. Con ese por lo menos dormís. / h1: El madrugador, mil veces. Ese hombre resuelve. / h3: Pues a ella le tocó el madrugador. / h1: ¡Bendecida con herramientas! / h3: Esta semana le cambió la puerta, la ducha y el color de la sala. Na' de eso estaba roto. / h2: Che, ¿y la gotera que sí tenía? / h3: Dice que esa la mira mañana.
- Después: `roommate-airbnb-overlap/call_in` · h3: Pregunta Nelsymar, de Manatí: salió del baño en toalla y en su cama había una familia sueca desempacando. / h2: ¿Cómo que sueca? / h3: Cinco. Su roommate alquiló el cuarto mientras ella se depilaba. / h1: Bienvenida internacional. / h3: El papá le preguntó dónde guardan las sábanas limpias. / h2: ¿Y el roommate? / h3: En Culebra, con la plata. / h1: Que los bote a to's. / h3: No puede, la reseña sale a su nombre. / h2: ¿Y entonces? / h1: [pause] Que les cobre el desayuno y lo sirva en la toalla. Eso son cinco estrellas suecas.

### losing-password (3)

**`GN34PX`**

- Antes: `new-password-rules/would_you_rather` · h3: ¿Qué prefieres? ¿Inventarte otra contraseña con mayúscula, símbolo y número, o que alguien se acuerde por ti? / h1: Que se acuerden. Ya voy por «martes dos». / h3: Entonces llegó Llavero Humano: un señor que te sigue a to' lados y se sabe tus claves. / h1: ¿Y sale caro? / h3: Baratísimo. Pero cada vez que le preguntas, la grita. / h1: ¿Delante de la gente? / h3: Ayer en el banco gritó la tuya: «Bomboncito, arroba, noventa y cinco». / h1: [pause] Es noventa y seis. Que la diga bien.
- Después: `debt-reminder-with-emoji/fake_ad` · h3: ¿Tu pana te debe chavos y a cada cobro le pone un corazoncito? / h1: Llegó Cobrador Cariñoso: un tipo enorme que va a su casa y lo abraza hasta que pague. / h3: ¿Abrazando se cobra? / h1: Abrazando, oliéndole el cuello y preguntando dónde están sus ciento cincuenta pesos de amor. / h3: ¿Y si sigue mandando corazones? / h1: Plan premium: se muda con él, le hace desayuno y le dice «mi vida» delante de la novia. / h3: Eso es terrorismo romántico con factura. / h1: Terrorismo no. Anoche cobramos dos deudas y uno nos pidió que no nos fuéramos.

**`GDEKK3`**

- Antes: `new-password-rules/hot_take` · h1: Opinión: las reglas de contraseña son un abuso. Mayúscula, símbolo, número, y que no sea ninguna de las diez anteriores. / h3: Y tu solución fue ponerle mi nombre. / h1: ¿Quién te dijo eso? / h3: El mismo teléfono, que me sugirió guardarla. / h1: Es un nombre fácil de recordar. / h3: ¿Y los numeritos? / h1: El día que nos conocimos. Pa' que veas que me importa. / h3: [pause] Qué detallazo. Pusiste la fecha mal.
- Después: `jealous-of-the-seat-memory/hot_take` · h1: Opinión: si el asiento del carro de tu pareja tiene posición guardada, tienes derecho a saber de quién. / h3: Eso es controlar. El uno puede ser pa' su mamá. / h1: Mami no guía acostada. / h3: ¿Y cómo tú sabes que está acostada? / h1: Apreté el uno y quedé mirando el techo con vista panorámica. / h3: Ay, bendito. ¿Y qué hiciste? / h1: Grabé mi posición en el dos. Que el tipo sufra también. / h3: ¿Y quedaste en el dos, tranquilo? / h1: Me dijo que el dos estaba ocupado. Soy el siete, broder, y el carro tiene tres botones.

**`WKH4KC`**

- Antes: `new-password-rules/mock_news` · h2: Informamos desde la consola: el sistema pide contraseña nueva con mayúscula, número, símbolo y un sentimiento. / h1: Pon «tristeza». / h2: Muy débil. / h1: «TristezaBrutal99», con signo de exclamación. / h2: «Usted ya usó esa tristeza». / h1: Es que la estoy usando desde marzo. / h2: Recomienda algo que no puedas olvidar jamás. / h1: El nombre de mi ex. / h2: «Rechazada. La adivina cualquiera que lo haya oído hablar quince minutos». / h1: [sighs] Hasta la computadora está en el chat del corillo.
- Después: `drunk-tab-mystery/mock_news` · h2: Informamos: peritos analizan la cuenta del bar del boricua. / h1: Soy inocente. / h2: Cargo uno: ocho tragos «para el de seguridad». / h1: Se veía tenso. / h2: Cargo dos: taxi para un tipo disfrazado de banana. / h1: Era el cumpleaños de la banana. / h2: La banana declara que no te conoce. / h1: ¡Malagradecida! / h2: Cargo tres: depósito de alquiler por una cabra. / h1: [pause] Diablo. ¿Y dónde está la cabra? / h2: En tu marquesina, comiéndose el recibo.

### music-wrapped-shame (3)

**`07MFFN`**

- Antes: `music-wrapped-embarrassment/roast` · h2: Se publicó el resumen del año del boricua. Artista número uno: un canal de sonidos de lluvia. / h1: Es pa' concentrarme. / h2: Seiscientas horas. ¿Concentrarte en qué? / h1: En dormirme. / h2: Y la canción más escuchada: «Aguacero en techo de zinc, parte tres». / h1: Porque la parte uno tarda en arrancar. / h2: La app dice que estás en el cero coma uno por ciento de fans de la lluvia en el planeta. / h1: [pause] ¿Y quién me está ganando?
- Después: `drunk-tab-mystery/roast` · h2: Boricua, tu cuenta del sábado dio cuatrocientos ochenta pesos. / h1: Esa barra me asaltó. / h2: Leamos. Tus tragos y una ronda para un señor «por su cumpleaños». / h1: Se veía feliz. / h2: No cumplía años. Celebraba que se divorció. / h1: Eso merece ronda. / h2: Segunda ronda para la ex del señor, que llegó a pelear. / h1: Mediación, broder. / h2: Y el cargo final: un anillo de la maquinita de la entrada. Le pediste casamiento a la ex. / h1: Diablo. ¿Y qué dijo? / h2: Que sí. La fiesta la paga tu tarjeta.

**`J46ZQ8`**

- Antes: `music-wrapped-embarrassment/fake_ad` · h1: [whispers] Si tu resumen del año dice que tu artista número uno es el jingle de una mueblería, no estás solo. / h2: Resumen Con Clase te lo cambia por música re interesante. / h1: Jazz noruego, gaita electrónica y un señor que toca serrucho. / h2: Lo subís, y quedás como un capo. / h1: Yo lo subí. Una muchacha me escribió. / h2: ¿Ves? Éxito total. / h1: Me compró dos taquillas pa’l señor del serrucho. Son cuatro horas, broder. / h2: Letra chica: no hacemos devoluciones, y hay segunda parte.
- Después: `ex-emergency-contact/fake_ad` · h1: [whispers] ¿Tu ex todavía sale como contacto de emergencia en el gimnasio? / h2: Llegó Suplente de Urgencia: una señora seria que atiende como si fuera tu tía. / h1: Yo la contraté. Me quedé atrapado en la prensa y la llamaron. / h2: ¿Y qué contestó? / h1: «Que se levante solo, que ya está grandecito». / h2: Re profesional. / h1: El plan premium incluye a tu ex llorando de fondo, preocupadísima. / h2: ¿Y ese sí funciona? / h1: [pause] Pagué cien lágrimas y llegaron dos. Una era bostezo.

**`DEFSEB`**

- Antes: `music-wrapped-embarrassment/hot_take` · h1: ¡Frena! No publiques el resumen del año. Llama primero a Abogado del Aux, que demuestra que esa canción no la pusiste tú. Mi número uno era la musiquita de espera del banco. Él alegó llamadas largas, presentó facturas y ganamos brutal. La balada quedó limpia, mi nombre también. Lo llamé pa' darle las gracias y me dejó en espera. Adivina con qué musiquita. Ya va pa'l resumen del año que viene.
- Después: `drunk-tab-mystery/fake_ad` · h1: ¡No abras la cuenta del bar sin protección! Llegó Notario de Resaca: un señor serio que lee tus cargos antes que tú. Lo contraté el domingo. Leyó, se quitó los lentes y dijo «siéntese». Había una ronda pa' una despedida de soltera, un mariachi y el alquiler de una moto de agua. La moto está en mi sala, el mariachi también, y el notario me cobra por hora mientras ellos cantan.

### naruto-late (3)

**`KMXWAY`**

- Antes: `naruto-run-when-late/fake_ad` · h2: ¿Corrés como Naruto cuando se te va el bondi? Llegó Ninja Puntual. / h1: ¿Y eso qué hace? / h2: Una mochila que te tira los brazos pa' atrás. No tenés opción de correr normal. / h1: ¿Pero llegas más rápido? / h2: No. Llegás con dignidad. / h1: Yo lo probé pa' alcanzar la guagua en Santurce. / h2: ¿Y qué hizo el chofer? / h1: Me miró fijo, hizo un sello con las manos y desapareció. / h2: [pause] Letra chica: los choferes también vieron la serie.
- Después: `magical-girl-transformation-wait/would_you_rather` · h2: Elegí: que tu levante tarde en vestirse lo que tarda Sailor Moon en transformarse, o que tarde eso en desvestirse. / h1: En desvestirse. Con música, lucecitas y cintas. Brutal. / h2: Un minuto entero y no podés tocar, porque la transformación se respeta. / h1: ¿Y si me adelanto? / h2: Se reinicia desde el principio, con la pose y la frasecita. / h1: Pues me siento y aplaudo. / h2: Y trae tres formas, una por temporada. La última media tarda dos capítulos. / h1: Diablo. Yo me quedé dormido en la segunda y me despertó el villano, que también estaba esperando.

**`WEWHT8`**

- Antes: `naruto-run-when-late/mock_news` · h3: Noticia desde el muelle de Ceiba: abrieron un carril pa' los que corren como Naruto cuando se les va la lancha. / h2: Primer día: cuarenta usuarios, brazos atrás, a las millas, ni un choque. / h1: Y yo llegué primero. Como un cohete, mi gente. / h3: Testigos confirman que le sacó media cuadra al resto. / h2: Y que la lancha todavía estaba ahí, re tranquila. / h1: Exacto. Misión cumplida. / h3: Entonces, ¿por qué estás transmitiendo desde el muelle? / h1: Porque el boleto está en el bolsillo de alante, y bajar los brazos delante de to' el mundo es rendirse.
- Después: `fortnite-emotes-at-parties/hot_take` · h3: Opinión: el que hace un bailecito de «Fortnite» en una boda no vuelve a tener acción jamás. / h2: Es un movimiento clásico. / h1: El «floss» es elegancia pura. / h3: Lo hiciste delante de la dama de honor que te tenía fichado. / h1: Se emocionó. / h3: Se fue con el fotógrafo. / h2: Yo hice el baile default y me fue bárbaro. / h3: ¿Con quién? / h2: Con el abuelo del novio. Quedamos sincronizados. / h1: Eso no cuenta. / h2: Cuenta. El señor me dio plata para el telo y dijo que me lo merecía.

**`YG1R5N`**

- Antes: `naruto-run-when-late/hot_take` · h2: Entra una llamada: dice que correr como Naruto es pura aerodinámica y exige respeto. / h3: ¿Y quién lo certifica? Porque yo veo a un adulto con los brazos atrás. / h1: Yo consulté a un experto: el chofer de la guagua de la ruta de Bayamón. / h3: Habla claro. ¿Qué dijo el profesional? / h1: Que al que corre así lo espera un minuto completo. / h2: ¡Ahí está! Respeto a la técnica, loco. / h1: Dijo que es pa' ver cómo termina. / h3: O sea que no es transporte público. Es función.
- Después: `zelda-breaking-pots/call_in` · h2: Llama alguien furioso: la cita se metió al departamento y le rompió todas las macetas buscando plata. / h3: Como Link. ¿Y qué explicación dio? / h2: Ninguna. Link no habla. / h1: Respetando la tradición. / h3: ¿Y encontró algo? / h2: Cinco pesos y una gomita escondida. / h1: ¿Se la llevó? / h2: Se la comió ahí mismo. / h3: Ay, no. ¿Dónde está ahora? / h2: Tirado en la cocina, hace dos horas, intentando abrir la heladera como si fuera un cofre. / h1: Que alguien le haga la musiquita cuando la abra.

### new-year-broken (3)

**`7YPRS2`**

- Antes: `resolutions-already-broken/would_you_rather` · h1: Yo me adelanté: me puse resoluciones en diciembre. ¿Qué prefieres romper primero, la del gimnasio o la del ex? / h3: La del gimnasio. Esa no me escribe. / h1: La del ex ya la rompiste. / h3: ¿Quién dijo? / h1: Tu estado: «Año nuevo, la misma yo». / h3: Eso es amor propio. / h1: Lo subiste a las tres de la mañana, a un solo contacto. / h3: ¿Y la tuya? ¿No era dejar el pan? / h1: La cumplo al pie de la letra. / h3: Tienes migas de pan sobao hasta en la ceja. / h1: Sobao. Es otra categoría.
- Después: `two-first-dates-one-venue/would_you_rather` · h1: Escoge: tus dos citas llegan juntas, o una a las ocho y la otra a las ocho y cuarto. / h3: Juntas. Se conocen, se caen bien y yo me voy comiendo gratis. / h1: Eso me pasó el viernes. / h3: ¿Y se cayeron bien? / h1: Brutal. A los diez minutos estaban comparando mis mensajes. / h3: ¿Qué les habías escrito? / h1: A las dos: «Tú eres diferente». / h3: Ay, qué papelón. / h1: [pause] Se fueron juntas pa'l motel, felices. La cuenta me la dejaron a mí, con dos flanes.

**`WCM3GE`**

- Antes: `resolutions-already-broken/hot_take` · h1: Opinión: romper un propósito en enero es de principiantes. El profesional lo rompe en diciembre. / h3: ¿Y eso se vende? / h1: Propósito Adelantado. Fallas antes del treinta y uno y arrancas el año descansao. / h3: ¿Cuáles compraste? / h1: Dieta, gimnasio y no escribirle a nadie de madrugada. / h3: ¿Ya rompiste alguno? / h1: Los tres, anoche, en una sola jugada. / h3: Ah, tú eras el del mensaje con la boca llena de lechón, desde el sofá. / h1: Eficiencia.
- Después: `bedroom-shuffle-betrayal/fake_ad` · h1: ¿Se acaba la lista romántica y te entra un anuncio de plantillas ortopédicas en el momento cumbre? / h3: Llegó Playlist Eterna: no termina, no mete anuncios y no juzga. / h1: Yo la puse el viernes. / h3: ¿Y qué tal? / h1: Las primeras dos horas, brutal. En la tercera sonaba música de sala de dentista. / h3: Trae botón de emergencia. / h1: No lo encontramos. Íbamos por polka. / h3: ¿Y pararon? / h1: [pause] Con polka no se para. Ahora ella no quiere otra cosa y ya me compró pantaloncitos con tirantes.

**`YF0GC3`**

- Antes: `resolutions-already-broken/mock_news` · h1: Exclusiva de enero: mi resolución de no comprar ni una gorra más sigue intacta. / h3: Fuentes confirman que llegaste hoy con una nueva. / h1: Es una visera. La ley de la gorra no la cubre. / h3: Testigos dicen que la traes puesta encima de otra, también nueva. / h1: Esa estaba en especial. Dejarla ahí era una falta de respeto. / h3: ¿Y la tercera, la que se asoma por detrás? / h1: Esa es la de la resolución. Mandé a bordar «Ni una gorra más», pa' que no se me olvide.
- Después: `gym-spotter-misread/would_you_rather` · h1: ¿Tú quieres un asistente que se distrae mirando culos, o uno que grita «tú puedes» cuando ya no puedes? / h3: El distraído. Ese no mete presión. / h1: Tienes la barra en el cuello. / h3: Le grito «mira acá» y le doy algo mejor que mirar. / h1: ¿Con la barra en el cuello? / h3: Una tiene recursos. / h1: Yo escojo el motivador. Anoche me gritó «dale, rico, dale» y le metí veinte libras más. / h3: Mi amor, ese no te hablaba a ti. / h1: ¿Y a quién? La barra era mía. / h3: [pause] Al de las sentadillas de atrás. Tú estabas atravesado en un romance.

### screen-time-roast (3)

**`V96VXB`**

- Antes: `screen-time-report/fake_ad` · h1: ¿Te asusta el reporte de pantalla del domingo? Llegó Reporte Maquillado: convierte nueve horas de videítos en «estudios internacionales». / h3: Ay, qué elegante. / h1: Tres horas de gatos pasan a «investigación veterinaria». / h2: ¿Y siete horas viendo historias de cierta chica? / h3: ¿Qué chica? / h2: Una hipotética. / h1: Eso el aparato lo pone como «seguimiento de fuentes». / h3: [pause] La hipotética soy yo. Me sale quién las mira primero, y desde junio sale el mismo. / h2: Reporte Maquillado, mandame dos.
- Después: `roommate-sounds-on-record/roast` · h1: El argentino mandó un audio al grupo quejándose de las paredes finas. / h3: Se oye clarito: «La de al lado grita como cantante de ópera». / h2: Era una observación artística. / h1: Y atrás se oye una voz haciendo tu imitación: «¡Posta, posta, posta, ahí va!». / h3: Es la vecina. Te tiene de memoria desde marzo. / h2: Pará, si desde marzo estoy solo. / h1: [pause] ¿Y entonces a quién le dices «ahí va»? / h2: [sighs] Me doy ánimos, loco. Alguien tiene que apoyar el proyecto.

**`TFK1RR`**

- Antes: `screen-time-report/hot_take` · h3: El reporte de pantalla debería llegar con musiquita suave y sin cifras. El mío dice que vi cuatro horas diarias de gente organizando neveras. Eso es estudio, ¿sabes? Potes transparentes, huevitos en fila, to' etiquetado. Abro la mía: medio limón, una salsa vencida y la lucecita. Saqué la cuenta: al ritmo que voy aprendiendo, la organizo en el dos mil cincuenta y tres.
- Después: `jealous-of-the-seat-memory/ranking` · h3: Ranking de pistas en el asiento del pasajero. Tercera: un pelo larguísimo, color zanahoria. Segunda: la memoria uno, guardada pa' alguien que mide como una nevera. Y primera: llego, el asiento calientito y reclinado a tope, y él jurando que fue el sol. Le dije «ajá», me acomodé, grabé mi posición encima de la uno y dejé una tanga de encaje en la guantera. Que la otra sufra también.

**`Q6EY78`**

- Antes: `screen-time-report/mock_news` · h3: Reporte semanal de pantalla, edición urgente. La aplicación más usada por el boricua fue la linterna: nueve horas y cuarto. Los investigadores sospechaban de un apagón, una cueva o una doble vida. Revisaron las grabaciones, lo siguieron cuarto por cuarto, y ya tienen respuesta oficial: estaba buscando el control de la tele. Se informa que lo tenía guardado en la nevera, al lado del recao.
- Después: `dating-app-pause-breakup/mock_news` · h3: Reporte romántico: una app de citas le mandó a una pareja felizmente exclusiva el correo «¡feliz aniversario de tu primer like!». Adjuntó la galería de perfiles que él rechazó y tres que no rechazó, con fecha de la semana pasada. La pareja está reunida en la sala. Él alega falla del sistema. La app respondió con capturas. Su reportera sigue en vivo porque esa sala es la mía y falta la cuarta foto.

### secret-lyrics-holiday (3)

**`YJBNNS`**

- Antes: `mariah-defrosting/ranking` · h3: Las señales de que llegó la temporada, de menor a mayor. Tercera: el vecino que no bajó las luces en todo el año por fin queda a la moda. Segunda: Mariah Carey sale con su «It's time». Primera: mi compañero boricua probando la nota alta de «All I Want for Christmas Is You» en el baño de la cabina. [pause] Mariah no ha respondido. El perro del guardia, sí, y en el mismo tono.
- Después: `tour-rider-demands/mock_news` · h3: Última hora: se filtró el camerino que exige esta cabina pa' ir de gira. El boricua pide una cama redonda, tres botellas de ron y un señor que le diga «tú eres brutal» cada diez minutos. El argentino exige faso orgánico y una toalla que huela a su ex. Fuentes aseguran que la productora aceptó todo menos lo mío: un masajista lindo. Así que me voy de gira con la toalla.

**`CB42A7`**

- Antes: `mariah-defrosting/hot_take` · h2: En línea, Edgardo, de Bayamón, que entró gritando. Dice que «All I Want for Christmas Is You» debería estar prohibida hasta el veinte de diciembre. / h3: Edgardo, ¿tú trabajas en una tienda? / h2: En una tienda. Desde octubre. / h1: Ahora to' se entiende. Estudios de esta cabina: un empleado la oye cuatrocientas veces antes del primer lechón. / h3: Y a la cuatrocientas una ya le salen las notas altas solitas. / h2: Edgardo dice que eso es mentira, que él está perfec… [excited] ¡iiiiiii! / h1: Veredicto: Edgardo, ya estás descongelado.
- Después: `sample-surprise/call_in` · h2: En línea, Edgardo, de Bayamón: estaba en la cama con la novia, suena su perreo favorito y ella salta: «¡Esa es la canción de mi mamá!». / h3: Uy. ¿Tiene sample? / h2: De una balada vieja, entera, con la voz de la señora. / h1: Y ahí se apagó la bellaquera. / h3: Edgardo, mi vida, cambia la canción. / h2: La cambió. La siguiente también samplea a la señora. / h1: ¿Qué carrera tuvo esa mujer? / h2: Coros en media isla. Y ahora está en la puerta del cuarto haciendo las armonías.

**`B9WTJ8`**

- Antes: `mariah-defrosting/would_you_rather` · h2: Elegí: «All I Want for Christmas Is You» en repetición hasta enero, o silencio total en la cabina. / h3: La de Mariah, con lucecitas y gorrito. / h1: Silencio. Mil veces silencio. / h2: El silencio te incluye a vos, boricua. Sin cantar, sin comentar. / h1: [sighs] Pues Mariah. / h3: ¿Qué pasó con tus principios? / h1: Que encima de ella yo hago la voz, le subo el agudo y nadie nota el cambio. / h2: Lo notaron los vecinos, el perro y la señora del quinto. / h1: Porque la mía es mejor, y alguien tenía que pedir mi autógrafo.
- Después: `festival-survival/would_you_rather` · h2: Festival en el desierto: ¿perdés al grupo, o perdés los pantalones? / h3: Los pantalones. Una siempre lleva traje de baño. / h1: El grupo. Los panas pesan mucho. / h2: Boricua, ya perdiste las dos cosas en marzo. / h1: Fue el calor. / h3: Te encontramos en la carpa de primeros auxilios cantándole a un cactus. / h1: El cactus tenía buen feeling. / h2: ¿Y vos con quién amaneciste? / h3: Con el que reparte agua. Hidratadísima. / h1: ¿Y mis pantalones? / h2: Los tiene puestos el cactus y no los quiere devolver.

### traffic-lane (3)

**`NCTD5J`**

- Antes: `lane-changer-in-traffic/would_you_rather` · h2: Elegí: vas de pasajera con el que cambia de carril cada cinco segundos, o con el que va a cuarenta por la izquierda. / h3: El lento. Con ese me da tiempo de maquillarme, contestar y arrepentirme. / h2: El otro es pura adrenalina. / h3: El otro llega a la misma luz que to' el mundo, con mi estómago en el asiento de atrás. / h2: El tuyo no llega nunca. ¿Cómo lo aguantás? / h3: Ya llevo un mes saliendo con él. / h2: ¿Y cómo va la cosa? / h3: Despacito. Todavía no ha puesto la direccional pa' darme un beso.
- Después: `jealous-of-the-seat-memory/would_you_rather` · h2: Elegí: el asiento del auto de tu pareja guarda otra posición, o el parlante se conecta solo a otro celular. / h3: La posición. Con la música sí que no juego. / h2: ¿Y si en la pantalla sale «celular de Yadira»? / h3: Le conecto el mío encima. / h2: Ayer me dio un aventón y arrancó solita una lista: «Pa' Yadira, de noche». / h3: [excited] ¿Y qué sonaba? / h2: Baladas de los noventa. / h3: Ah, pues tranquila. / h2: Y un audio de él pidiéndole que ponga la tercera, que es «la de ustedes».

**`W3EEGE`**

- Antes: `lane-changer-in-traffic/hot_take` · h2: Defiendo al que cambia de carril cada cinco segundos, y traigo pruebas. En el tapón del puente cambié setenta y dos veces, con la señal puesta, re prolijo. Quemé media hora y tres canciones. Hice la cuenta al llegar: avancé exactamente medio auto. Y ese medio auto, loco, resulta que era la mitad de adelante del mío, que quedó mal estacionado desde la mañana.
- Después: `gym-spotter-misread/confession` · h2: Me hago cargo: el que me asiste en el banco me gusta, así que entiendo todo al revés a propósito. Él grita «¡dejá la barra!» y yo meto una repetición más, para que me agarre. Y me agarró. De las axilas, de la cintura, con noventa kilos en el pecho, y me dijo al oído «sos un pelotudo». Che, hacía meses que nadie me hablaba tan cerquita. Mañana pongo cien.

**`3TFEMZ`**

- Antes: `lane-changer-in-traffic/nostalgia` · h3: En el dos mil dieciséis había un muchacho en un carrito rojo, en el tapón de Hato Rey, cambiando de carril cada cinco segundos. / h2: Ese existe en todos lados. En Buenos Aires maneja un taxi. / h3: Cuarenta minutos así. Cortando gente, sin señal, metiéndose a la brava. / h2: Decime que por lo menos llegó antes que alguien. / h3: Al mismo semáforo que yo. A mí me dio tiempo de pintarme los labios. / h2: Le habrás dicho algo. / h3: Bajé el cristal y le dije: «Mira quién llegó». Salimos tres meses. / h2: ¡Pará! ¿Y por qué cortaron? / h3: [pause] Tampoco ahí se sabía quedar en un solo carril.
- Después: `date-mistakes-the-valet/nostalgia` · h3: A los veintidós, en mi primera cena fina, le tiré las llaves a un muchacho de chaqueta con botones dorados. / h2: El del valet. / h3: Era un mariachi. / h2: Pará. / h3: Se montó con el trompetista y el guitarrón y arrancó mi carro. / h2: ¿Y tu cita? / h3: Se fue detrás porque le gustó la voz. / h2: ¿Recuperaste el auto? / h3: A las cinco, con pétalos y olor a tequila. / h2: ¿Y la cita? / h3: Adentro, con sombrerote, haciendo la segunda voz y sin pantalones.

### turn-signal-pr (3)

**`92ZDWC`**

- Antes: `puerto-rico-driving-rules/ranking` · h1: Ranking de las leyes sagradas de guiar en Puerto Rico. Tercera: la señal de doblar es un adorno. Segunda: un pitazo corto es «¡dímelo!» y uno largo es «dímelo, pero desde tu casa». Y primera: si alguien te deja pasar, levantas la mano. Si no la levantas, ese señor te sigue hasta tu casa pa' que la levantes. [pause] A mí me siguió el lunes. Todavía está en la sala.
- Después: `coat-check-wrong-pocket/nostalgia` · h1: Extraño los guardarropas de disco en Isla Verde. Una noche me dieron la jacket de otro: en el bolsillo venían dos condones, una receta pa' hongos, un recibo de motel por tres horas y una foto mía perreando, con un corazoncito. La devolví al otro día. Salió el dueño, un tipo de dos metros, revisó el bolsillo y preguntó, bien serio: «¿Por qué hay un solo condón?».

**`PBNQZW`**

- Antes: `puerto-rico-driving-rules/would_you_rather` · h2: ¿Qué preferís: que te corten sin señal, o uno que pone la direccional y no dobla jamás? / h1: El segundo. Ahí por lo menos hay esperanza. / h2: Hoy seguí a un señor con la lucecita prendida desde Caguas. / h1: ¿Y dobló? / h2: Cuarenta minutos después, en su casa. Me bajé a preguntarle. / h1: Ese es mi tío Cheo. La tiene prendida desde Acción de Gracias. / h2: Pará. ¿Y pa' qué? / h1: [pause] Pa' que lo sigan. Cocina pa' ocho y vive solo.
- Después: `ex-keeps-the-spare-key/would_you_rather` · h2: ¿Qué preferís? ¿Que tu ex te devuelva la llave en una bolsita de regalo, o que no la devuelva nunca? / h1: Que no. Pa' tener emoción en las noches. / h2: Ayer le pediste la bolsita llorando. / h1: Porque anoche entró. / h2: ¿Entró? ¿A qué? / h1: A usar la lavadora. Yo encuero en el sofá y ella doblando mis medias. / h2: Pará, ¿y no le dijiste nada? / h1: Le pregunté si volvía. Dijo: «Por el suavizante, sí. Por eso que tienes ahí, no». / h2: [pause] ¿Y por qué compraste dos galones? / h1: Fe.

**`HW2ZZJ`**

- Antes: `puerto-rico-driving-rules/fake_ad` · h2: Estrené Copiloto Criollo, el parlante que te enseña a manejar en la isla. Pongo la señal para doblar… / h1: ¡Quítala, broder! Vas a confundir a la gente. / h2: Llego a la luz verde y el de adelante no arranca. / h1: Está saludando a un primo. Eso se respeta. / h2: ¿Cuánto tarda un saludo? / h1: Lo que dure el cuento. Hoy trae divorcio. / h2: ¿Y si le pito? / h1: Un pitazo es insulto, dos es saludo y tres es que quieres saber del divorcio. / h2: Le toqué tres. [pause] Estoy sentado en su carro, loco, y ya me puse del lado de ella.
- Después: `weed-smell-at-open-house/mock_news` · h2: Informe inmobiliario: abrieron para visitas un apartamento en Río Piedras y el olor a porro llegó a la avenida. / h1: El corredor insiste en que es incienso de lavanda. / h2: Testigos aseguran que el incienso tenía hambre y pidió pizza. / h1: Ya llegaron cuarenta interesados. / h2: ¿A ver el apartamento? / h1: A respirar. La fila va por la panadería. / h2: Un señor dejó depósito sin mirar la cocina. / h1: ¿Cuál cocina? / h2: No tiene. Pero el señor lleva dos horas friendo huevos ahí igual.

### unasked-playlist (3)

**`TCPMNM`**

- Antes: `everything-except/fake_ad` · h2: ¿Tenés un pana que «escucha de todo menos reggaetón»? Llegó Detector de Perreo. / h1: Se lo pones cerquita, y si mueve el pie, pita. / h2: Lo probamos con tu tío, el rockero. / h1: Mi tío Papo jura que solo oye rock en inglés. / h2: Pitó a los cuatro segundos. Estaba perreando con la escoba. / h1: Él dice que barría. / h2: ¿En cuclillas y mordiéndose el labio? / h1: [pause] Esa casa quedó limpísima, broder.
- Después: `boy-bands-vs-girl-groups/hot_take` · h2: Veredicto: una boy band le gana a cualquier grupo de chicas porque trae cinco opciones. / h1: Las Spice Girls traen carácter. Cada una te deja distinto. / h2: Vos querés que te deje la Spice que sea. / h1: Con la Picante me caso mañana. / h2: Y con los Backstreet Boys, ¿cuál? / h1: Ninguno. [pause] Bueno, el rubio, pero na' más por el pelo. / h2: Te vi cantando «I Want It That Way» arriba de la cama, en toalla, señalando el póster. / h1: Ensayaba, broder. Uno tiene que saber qué hacer si Nick toca la puerta.

**`PMK6M4`**

- Antes: `everything-except/would_you_rather` · h2: Elegí: una semana escuchando literalmente de todo, o una semana sin tu parlante. / h1: De todo. Yo soy un hombre abierto. / h2: Joya. Arrancamos con polka, seguimos con gaita escocesa y cerramos con serrucho. / h1: Un momento. Yo escucho de to', menos eso. / h2: Entonces, sin parlante. / h1: Perfecto, porque tengo el de repuesto. / h2: Sin parlante es sin sonido, boricua. / h1: Ah. [pause] Pues súbele al serrucho.
- Después: `tour-rider-demands/would_you_rather` · h2: Elegí un capricho de camerino: una bañera de champán, o alguien que te seque con la toalla. / h1: El secador humano. Pa' no resbalarme. / h2: Van Halen pedía los M&M's sin los marrones. / h1: Eso es de principiante. Yo pido los marrones na' más, y que me los den en la boca. / h2: ¿Y si el promotor dice que no? / h1: Le hago rebaja: que me los dé él. / h2: Zarpado. ¿Aceptó? / h1: [pause] Con anillo. Llevamos tres fechas y ya no sé si es gira o luna de miel.

**`8JAT6H`**

- Antes: `everything-except/mock_news` · h3: Noticia comercial: abrió el Examen «Escucho de To'», pa' comprobar si es verdad. / h1: Le ponemos bachata, cumbia, metal, jazz y un tema de flauta. / h3: Y anotamos cada vez que dice «bueno, menos esto». / h1: ¿Hay resultados? / h3: De cada diez que escuchan de to', once se saltan la flauta. / h1: ¿Cómo que once? / h3: Uno que ni estaba haciendo el examen pidió que la quitaran desde el estacionamiento. / h1: Ese fui yo. Y la flauta me debe una disculpa.
- Después: `karaoke-friendship-enders/mock_news` · h3: Última hora: abrió un karaoke con seguro contra amistades rotas. / h1: Si cantas completa la ópera de «Bohemian Rhapsody», te cubre la terapia. / h3: También cubre el rapidito de «Despacito». / h1: Yo lo estrené. / h3: Testigos confirman que dos panas se bloquearon antes del coro. / h1: El seguro les pagó a los dos. / h3: Letra pequeña: la póliza se anula si el cantante se quita la camisa. / h1: Con razón me cobraron a mí hasta el vidrio de la barra.

### wifi-relatives (3)

**`33EKA9`**

- Antes: `relatives-wifi-password/call_in` · h1: Tengo en línea a una Brenda desesperada, en Hatillo. Dos horas en casa de la abuela tratando de conectarse al wifi. / h3: ¿Y la abuela qué dice? / h1: Que la clave está debajo del aparato. / h2: Fácil. Que la copie. / h1: Cuarenta caracteres, con la letra borrada. No se sabe si es una O o un cero. / h3: Brenda, mi vida, pídele ayuda. / h1: La abuela se la dictó dos veces y las dos fueron distintas. / h2: Posta, yo me rindo y gasto mis datos. / h1: Brenda dice que la abuela cambió la clave anoche. [pause] La nueva es «ven más seguido». / h3: Ay, no. Brenda, quédate a comer.
- Después: `sex-toy-delivery-mazes/call_in` · h1: Llama Brenda, de Hatillo: le dejaron un paquete discretísimo que no es suyo y vibra desde el lunes. / h3: Ay, Brenda. ¿Tú lo abriste? / h1: Y puso la foto en el chat del condominio pa' encontrar a la dueña. / h2: Re detective. / h1: El presidente de la junta pidió medidas, por si era de su casa. / h3: ¿Y era? / h1: De él y de tres señoras más. Llevan dos horas peleando por el color. / h2: ¿Y mientras tanto quién lo guarda? / h1: Brenda, hasta que aparezcan las pruebas. / h3: ¿Y cómo lo guarda, mi vida? / h1: [pause] Dice que ya le cambió las pilas dos veces.

**`SEV14R`**

- Antes: `relatives-wifi-password/roast` · h3: Este hombre entró a casa de mi tía y, antes de decir buenas, saludó al router. / h2: Es el más importante de la casa. / h3: Se agachó con linterna a leer los cuarenta caracteres en voz alta. / h2: Había una zeta que parecía un dos. / h3: Media hora probando combinaciones. / h2: Y entré, che. Lo logré. / h3: Entraste al wifi del vecino. Navegaste de gratis la tarde entera. / h2: ¿Y el tipo se enteró? / h3: Cambió la clave y la puso en voseo, pa' que la entiendas: «Andate a tu casa».
- Después: `previa-con-el-ex/would_you_rather` · h3: Llegas a la previa y tu ex vive ahí con el nuevo. ¿Te vas, o te quedas a caer bien? / h2: Me quedo y me hago pana de él. / h3: Pa' darle celos. / h2: Para que sufra. Le cuento que ella ronca como una moto. / h3: ¿Y él qué dice? / h2: Que ahora ronca peor. / h3: Uy. ¿Y tú? / h2: Le pasé mi truco de la almohada. / h3: ¿Y cómo terminó la previa? / h2: Él y yo en el balcón brindando, y ella sola adentro. Ya tenemos grupo de apoyo.

**`M0PZHJ`**

- Antes: `relatives-wifi-password/ranking` · h2: Ranking de claves de wifi en casa ajena. Tercera: la del papelito en el router, con cuarenta caracteres. / h1: Con una letra que parece número. Brutal. / h2: Segunda: el nombre del perro, pero con signos y una arroba en la mitad. / h1: Hay que preguntarle al perro. ¿Y la primera? / h2: La que no existe. Te la dictan seria, la escribís cuatro veces y nunca entra. / h1: ¿Cómo que no existe? / h2: El router está desenchufado desde agosto. Nadie quería decirlo, por respeto.
- Después: `fake-rental-viewing/ranking` · h2: Ranking de alquileres truchos. Tercero: la foto del sillón todavía tiene la etiqueta de la mueblería. / h1: Segundo: «vista al mar» y es un póster. / h2: Primero: pagás para visitar y te mandan al baño de una estación de servicio. / h1: Yo fui a ese. / h2: ¿Y qué hiciste? / h1: Lo alquilé. / h2: Boricua, ¿vivís en el baño de una gasolinera? / h1: Tiene espejo grande. / h2: ¿Y privacidad? / h1: [pause] Ninguna. Pero to' el que toca la puerta pregunta si estoy bien. Nunca me habían querido tanto.

### wrong-delivery (3)

**`QJXPCN`**

- Antes: `delivery-driver-circles/call_in` · h1: Cristian, de Guaynabo, lleva veinte minutos viendo en el mapita a su repartidor dar vueltas en la rotonda. / h3: ¿Está perdido? / h1: Cristian salió en chancletas a rescatarlo. / h3: ¿Lo alcanzó? / h1: Ahora en el mapa hay dos muñequitos dando vueltas. / h3: Ay, Cristian. / h1: Dice que el muchacho busca la salida y él busca las papitas. / h3: ¿Y dónde están las papitas? / h1: [pause] Se las va comiendo el repartidor. Dice que tantas vueltas dan hambre.
- Después: `chinchorreo-reparto-de-gasolina/hot_take` · h1: Veredicto: el que no pone pa' la gasolina del chinchorreo pierde el derecho a las alcapurrias. / h3: Tú no pusiste. / h1: Puse presencia. / h3: Y te ofreciste a cobrarle a to' el mundo desde el asiento de alante. / h1: Alguien tenía que administrar. / h3: Cobraste veinte por cabeza. Éramos cinco. / h1: Hay gastos de gestión. / h3: La gasolina fueron treinta. / h1: Pues queda un fondo pa' la próxima. / h3: Quedaba. [pause] Lo invertiste en un anillo pa' la señora de la fritura, que ya está pidiendo fecha.

**`T5N5KE`**

- Antes: `moving-day-friend/confession` · h3: Hablo claro: cuando un pana se muda, yo llego temprano y me escondo en el carro hasta que suba el sofá. / h2: Pará. ¿Un carrito gris, a la vuelta de la esquina? / h3: ¿Cómo tú sabes? / h2: Estaba estacionado atrás, con el asiento reclinado. / h1: O sea que el sábado yo me mudé solo y ustedes estaban ahí. / h3: Apoyándote con la mirada. / h2: Yo casi me bajo en el tercer viaje. / h1: ¿Casi? / h2: Tocaba recibir las papitas del delivery. / h1: ¿Y dónde se las comieron, si se puede saber? / h3: En tu sofá nuevo, mientras bajabas a buscar la nevera. Está comodísimo.
- Después: `afterparty-host-goes-to-bed/confession` · h3: Confieso: hice un after en casa y a las dos me fui a dormir. / h2: Te fuiste a dormir con la llave del baño en el bolsillo. / h1: Veintitrés personas sin baño. / h3: Había matas en el balcón. / h2: Las matas quedaron irreconocibles. / h1: Yo me quedé a limpiar. / h2: Te quedaste en la bañera con una desconocida. / h1: Era la vecina buscando hielo. / h3: ¿Y encontró? / h2: Hielo, un boricua y excusa para volver el sábado. / h3: Pues el sábado el after es en casa de ella y yo me acuesto en su cama.

**`MHVKM4`**

- Antes: `delivery-driver-circles/confession` · h3: Pedí una sopa y vi en el mapita al repartidor dando vueltas por mi cuadra. Me puse a hacerle barra. / h1: ¿Desde el balcón? / h3: Con cartel. A la quinta vuelta le puse nombre. A la décima le tenía una playlist. / h1: ¿Y él cómo se llama de verdad? / h3: Ni idea. Pa' mí es Wilfredito y es un luchador. / h1: Por fin llegó, supongo. / h3: Llegó, entregó y se fue. Me dio un vacío horrible. / h1: Se te pasa comiendo. / h3: Pedí otra. Van siete sopas en la nevera y la cuadra nunca se había sentido tan acompañada.
- Después: `sex-toy-delivery-mazes/confession` · h3: Me toca confesar: abrí un paquete discreto que no era mío. / h1: Eso es delito, mi pana. / h3: Venía a nombre del señor del segundo. Y era un juguetito bien sofisticado. / h1: Devuélvelo. / h3: Ya lo estrené. Con mucho respeto. / h1: [excited] ¡Diablo! ¿Y ahora? / h3: Le compré uno igual y se lo dejé en la puerta, envueltito. / h1: Caso resuelto. / h3: Me escribió. Que al nuevo le faltan sus tres velocidades guardadas. / h1: ¿Y cómo sabes cuáles eran? / h3: Las copié al mío. El señor tiene un gusto brutal.

### aux-hostage (2)

**`CKQ7B1`**

- Antes: `aux-cord-control/call_in` · h2: Problema de pareja en Naranjito: Lizmarie dice que en el auto del novio nadie puede tocar el cable de la música. / h1: Respeto pa'l caballero. / h2: Pone el mismo disco desde la escuela superior. / h1: Un hombre fiel. / h2: Y cuando ella agarra el cable, él frena en la orilla de la carretera hasta que lo suelte. / h1: Seguridad vial. / h2: ¿Vos lo estás defendiendo? / h1: Pa' mí es ley: el que paga la gasolina pone la música. / h2: Lizmarie aclara que la gasolina la paga ella. / h1: [pause] Ah, pues que lo deje a él en la orilla.
- Después: `landlord-showing-during-breakup/call_in` · h2: Llama Lizmarie, de Naranjito: estaba botando al novio y justo llegó el casero a mostrar el departamento. / h1: Ay, no. ¿Y pararon la pelea? / h2: Qué va. Le gritaba «¡infiel!» y a la parejita de visita le decía «el clóset es amplísimo, miren». / h1: Eso es una profesional. / h2: La señora abrió el clóset para comprobarlo y salió la vecina del segundo, en toalla. / h1: [excited] ¡Amplísimo de verdad! / h2: Preguntaron si la vecina venía incluida en la renta. / h1: ¿Y Lizmarie? / h2: Que sí, por trescientos más. Y que al novio se lo llevan gratis.

**`ZDGGZP`**

- Antes: `aux-cord-control/fake_ad` · h3: Presentamos Aux Democrático: cada canción de la cabina se decide por voto, con tres botones. Nadie impone na'. Lo estrenamos el lunes. El boricua pidió perreo, el argentino, trap, y yo, una balada con bajo. Empate. Repetimos. Empate. Nombramos comisión, se aprobó un reglamento y hubo receso pa' merendar. Llevamos cuatro días y la cabina nunca ha sonado tan respetuosa. No suena na'.
- Después: `bedroom-shuffle-betrayal/ranking` · h3: Ranking de traiciones del shuffle en pleno romance. Tercera: un audio del entrenador gritando «una más, tú puedes». Segunda: el jingle de una compañía de préstamos, completo. Primera: un pódcast de estafadores describiendo a un tipo con el mismo lunar del que tengo encima. Mi gente, frené en seco, le miré el lunar y le pedí dos referencias. Siguió, pero con mi cartera debajo de la almohada.

### blowing-cartridge (2)

**`N3538Y`**

- Antes: `blowing-into-the-cartridge/roast` · h2: ¿Prestaste tu tarjeta de memoria en el dos mil cinco y nunca volvió? Rescate Ocho Megas entra de noche y te la trae. Un cliente la recuperó ayer: sus ochenta horas, borradas. Adentro hay tres carreras del que se la llevó, un equipo llamado «Los Capos» y, en el banco, un jugador con la cara del cliente. Lleva veinte años sentado. No lo ponen ni los últimos cinco minutos.
- Después: `rgb-gaming-setup/fake_ad` · h2: ¿Tu setup tiene más luces que un boliche y jugás al solitario? Probá Silla Seductora: sillón gamer de cuero, luces violetas y un parlantito que susurra «qué jugador». La armé para impresionar una cita. Entró, vio las luces, me sentó en el piso, puso música y se puso a jugar ella. Va por el nivel noventa y yo le llevo fernet. Che, soy el soporte técnico más feliz del barrio.

**`TJK86B`**

- Antes: `blowing-into-the-cartridge/nostalgia` · h2: De pibe aprendí que si algo no anda, se le sopla. Cartucho trabado, soplido. Consola rara, soplido. Nunca lo solté. Ayer se cayó el wifi del edificio, bajé en pantuflas, abrí la caja, soplé con el alma y volvió. Aplausos. Hoy hay fila en mi puerta: la heladera de la vecina, un ventilador, el auto del encargado. Cobro por soplido, loco. Y el ventilador me pidió que no pare.
- Después: `tetris-long-piece/nostalgia` · h2: Me acuerdo del «Tetris» en el cíber a las tres, rogando por la pieza larga. Nunca caía. De grande, en el telo, me pasó igual: todo armado, todo encajando, faltaba la pieza larga en el momento justo. Y me salió un cuadradito, loco. La piba me miró, me dio una palmadita en la espalda y apretó «reintentar». Le dije que dale, pero que me quedaba una sola vida.

### captain-blue-shell (2)

**`D08EPR`**

- Antes: `mario-kart-blue-shell/ranking` · h1: Hay tres clases de gente en «Mario Kart». Tercera: la que le echa la culpa al control. / h3: Segunda: el que escoge la pista del arcoíris y se cae él primero. / h1: Y la peor: la que juega mirando la pantalla del otro. / h3: Esa soy yo, y lo hago con respeto. / h1: ¡Con razón nos caemos por el mismo barranco! / h3: Si te tiras tú, ¿qué quieres que haga? / h2: Yo miro las pantallas de los dos y sigo en la salida, loco. Es una novela buenísima.
- Después: `among-us-in-the-booth/hot_take` · h1: Veredicto: alguien en esta cabina es el impostor de los condones. / h3: ¿Cuáles condones? / h1: Había una caja de doce. Quedan tres. / h2: Yo voto por la boricua. Llegó caminando raro. / h3: Hice piernas. / h1: ¿Con quién tú hiciste piernas? / h3: Con el entrenador. / h2: Reunión de emergencia, loco. / h3: Yo acuso al argentino: huele a lubricante de fresa. / h1: [excited] ¡Expulsado! / h2: [pause] Fue un malentendido. Me lo puse de crema para las manos toda la tarde.

**`0SR3ES`**

- Antes: `mario-kart-blue-shell/roast` · h3: Anoche este señor le gritó «abusador» a un caparazón azul de Mario Kart. / h1: Yo iba primero hasta la última vuelta, limpiecito, y llega esa cosa. / h3: Ibas primero contra tus primitas. La mayor tiene siete. / h1: Hay que enseñarles a perder. / h3: ¿Y quién pidió la revancha en Rainbow Road pa' vengarse? / h1: Yo. / h3: Y te caíste tantas veces que la de cinco te preguntó si querías que ella guiara. / h1: [sighs] Le di el control. Quedamos segundos.
- Después: `minecraft-first-build/hot_take` · h3: Opinión: el que construye una cama pa' dos en «Minecraft» el primer día está desesperado. / h1: Es visión de futuro. / h3: La pegaste a la pared de mi casa. / h1: Pa' cuidarte de los creepers. / h3: El creeper eres tú: te acercas y explota algo. / h1: Eso es química. / h3: Es dinamita, mi amor. / h1: Pues construye tú. / h3: Te construí una cárcel con tu nombre. / h1: ¿Con cama? / h3: Una de madera. Visita conyugal los viernes, si te portas bien.

### cold-fries (2)

**`SNQQF4`**

- Antes: `cold-delivery-fries/hot_take` · h1: Opinión: las papitas del delivery llegan frías porque to' el mundo vive demasiado lejos. / h3: Tú vives arriba del restaurante. / h1: Segundo piso. Es otra zona climática. / h3: Y pides por la aplicación. / h1: Pa' apoyar al repartidor. / h3: El repartidor es tu vecino. Te toca la pared. / h1: Eso es servicio puerta a puerta. / h3: Y aun así te llegan frías, porque le abres a la media hora. Estabas escogiendo qué ver mientras comías.
- Después: `afterparty-host-goes-to-bed/hot_take` · h1: Opinión: el que invita al after y se acuesta primero es un genio del mal. / h3: Es un irresponsable. Deja veinte personas en su sala sin hielo. / h1: Deja veinte personas fregando sin saberlo. / h3: Y a uno buscando condones en la gaveta de los cubiertos. / h1: ¿Encontró? / h3: Tres tenedores, una foto del ex y un recibo de pañales. / h1: Diablo. ¿Y cuándo se enteraron de que el dueño roncaba? / h3: A las siete, cuando salió en pantaloncillos preguntando quiénes éramos. / h1: Era mi casa. Y todavía no me acuerdo de nadie.

**`WWV0DS`**

- Antes: `cold-delivery-fries/call_in` · h1: Hoy la queja viene del otro lado del timbre: llama un repartidor, picao. / h3: Cuente, caballero, que aquí se le escucha. / h1: Jura que las papitas salen de la freidora gritando de calientes. / h3: ¿Y dónde se enfrían? / h1: En la puerta, mientras el cliente busca el pantalón. / h3: Eso es una exageración. / h1: Menciona a una que grita «¡bajo ya!» y baja a los quince minutos, maquillada. / h3: Qué falta de respeto. Eran diez. / h1: Con pestañas postizas. / h3: Una sola. La otra se me cayó en el ketchup.
- Después: `work-trial-unpaid-shift/call_in` · h1: Llama un muchacho en turno de prueba sin paga en un bar de Santurce. Va por la tercera semana. / h3: ¿Tres semanas gratis, mi amor? / h1: Cierra el local, cuenta el inventario y entrena al nuevo. / h3: ¿Y el nuevo cobra? / h1: El nuevo está en prueba también. / h3: Eso es una pirámide de gente pelá. / h1: Y él ya es el gerente. / h3: ¿Gerente sin sueldo? / h1: Con llave y to'. / h3: Pues que se cobre en botellas. / h1: [pause] Ya lo hizo. Llama acostado debajo de la barra, con la llave en el calzoncillo.

### disappearing-socks (2)

**`83WNXB`**

- Antes: `washing-machine-socks/nostalgia` · h3: Hay un señor emocionado en la línea. Extraña la lavadora de dos tubos que tenían en su marquesina. / h2: ¿La que caminaba solita cuando exprimía? Una leyenda. / h3: Esa. Cada semana desaparecía una media y en su casa le echaban la culpa al perro. / h2: Pobre bicho. / h3: El día que la botaron la abrieron. Adentro había ciento doce medias. / h2: Pará. ¿Y el perro? / h3: Le pidieron perdón con un bistec. / h2: ¿Y a él qué le quedó de todo eso? / h3: Cada domingo le echa una media sola a la lavadora nueva, pa' que no pase hambre.
- Después: `debt-reminder-with-emoji/call_in` · h3: Tengo a Yahaira, de Ciales: una pana le debe seiscientos y a cada cobro le manda una carita llorando. / h2: Re sensible la deudora. / h3: Ayer Yahaira le puso: «O pagas, o cuento lo de la despedida». / h2: Uh. ¿Qué pasó en la despedida? / h3: Un stripper, un extintor y el futuro suegro. / h2: ¿Y pagó? / h3: Contestó con una foto: Yahaira abrazada al extintor. / h2: Empate técnico. / h3: Ahora Yahaira le debe doscientos a ella, y le manda caritas llorando.

**`APA6DT`**

- Antes: `washing-machine-socks/roast` · h3: Este hombre llegó con una media de dinosaurios y otra que dice «Boda de Karen». / h2: Es una decisión de estilo, che. / h1: Broder, tú no conoces a ninguna Karen. / h2: La media estaba en la lavandería, sola, mirándome. / h3: Y te la llevaste. Eso es secuestro de recuerdo. / h1: La tal Karen está en la línea. Dice que fue su boda y quiere la media. / h2: Que me mande la otra. Una pareja no se separa. / h3: Eso no lo dijiste ni en tus mejores relaciones. / h2: Ninguna combinaba tan bien con el dinosaurio.
- Después: `roommate-airbnb-overlap/roast` · h3: El boricua puso a alquilar el cuarto de su roommate sin decirle na'. / h1: Economía colaborativa. / h2: El roommate soy yo. / h3: Y te metieron una pareja recién casada en la cama. / h2: Con pétalos y todo, che. / h1: Yo les puse velitas. Cinco estrellas. / h3: ¿Y dónde durmió el argentino? / h2: En la bañera, escuchando la luna de miel. / h1: Lo anuncié como «música en vivo». / h2: ¿Por mis ronquidos? / h1: Por tu llanto. La pareja dijo que fue lo más romántico del viaje.

### ex-texts (2)

**`PK8KBK`**

- Antes: `ex-texts-hey/fake_ad` · h2: ¡Soltá ese celular! Son las dos de la mañana y te entró un «hola». / h1: Diablo, broder. Ya iba por «hola, bella». / h2: Para eso está Don Boleta: un señor responde por vos, hablando nada más de la factura de la luz. / h1: ¿Y cómo suena eso? / h2: «Hola. Me vino altísima. ¿Vos dejaste el termotanque prendido?» / h1: Con eso se muere cualquier romance. / h2: Garantizado. Salvo en un caso. / h1: ¿Cuál? / h2: Que tu ex tenga paneles solares. Llevan desde las dos y media comparando consumos, re enamorados.
- Después: `ex-at-the-dog-park/hot_take` · h2: Mi postura: si tu ex aparece en el parque con pareja nueva, tu perro tiene que bancarte. / h1: Los perros no toman partido. / h2: Tienen la obligación de mearle las zapatillas al nuevo. / h1: El tuyo corrió a lamerle la cara a ella. / h2: Es diplomático. / h1: Le llevó la pelota, hizo el truco y se le acostó encima. / h2: Bueno, pero al nuevo lo ignoró. / h1: Al nuevo le trajo tu chancleta. / h2: [pause] Se la llevaron. El perro ahora tiene dos casas y yo una sola chancleta.

**`9KTGS8`**

- Antes: `ex-texts-hey/mock_news` · h1: Última hora: a las dos y siete entró un «hola» al celular de alguien en esta cabina. El afectado declara que no sabe quién es, que ni se acuerda y que eso quedó muy atrás. La prensa exigió ver la pantalla. Se informa que el contacto está guardado como «NO CONTESTAR», con tres corazones, foto en la playa y tono de llamada propio. El afectado no hará más declaraciones: está escribiendo.
- Después: `ex-emergency-contact/mock_news` · h1: Flash: un gimnasio de Bayamón llama a la ex de un cliente porque dejó las llaves. La señora llega en mascarilla facial, con novio nuevo, y se lleva las llaves, el batido y la membresía. El afectado alega que ella era solo contacto de emergencia. Ella alega que la emergencia es que él todavía usa su contraseña de las series. El instructor, que oyó to', ya le pidió el número a ella.

### grandma-restaurant (2)

**`4WHMEV`**

- Antes: `nobody-cooks-like-grandma/hot_take` · h3: Opinión: ningún restaurante puede anunciar «como el de la abuela» si el servicio no regaña. Fui a uno, probé el arroz y esperé. Na'. Pedí agua, na'. Llamé al muchacho y le rogué un «come más, que no has comido na'». Me miró, miró el plato y soltó bajito: «¿Y el novio pa' cuándo?». Me dio un escalofrío bellísimo. Dejé propina doble y volví el domingo con ropa de estar en casa.
- Después: `finish-line-cramp/confession` · h3: ¡La pantorrilla, la pantorrilla! Así gritó mi muchacho en plena recta final. Yo pensé que era emoción y aceleré. Me tuvo que dirigir desde la cama: «El ungüento, la gaveta de abajo... ¡esa no, esa es mi caja de recuerdos!». Adentro, fotos de la ex, un mechón de pelo y una media. [pause] Le puse el ungüento, bien generosa, donde no era. El calambre ya es el menor de sus problemas.

**`FXPGRK`**

- Antes: `nobody-cooks-like-grandma/mock_news` · h3: Noticia desde un restaurante de Ponce: pa' lograr el sabor, contrataron a una abuela de verdad. Primer problema: no mide na', echa «hasta que se vea bien». Segundo: al que deja habichuelas no le trae la cuenta, le trae más. Y tercero: cierra la cocina a las dos pa' ver su novela y manda a to' el mundo a fregar. Local lleno, mi gente. Hay lista de espera pa' coger la esponja.
- Después: `street-food-after-la-placita/ranking` · h3: Ranking de amistades a la salida de La Placita cuando queda un solo pincho. Tercera: la que dice «ni tengo hambre» mirándolo fijo. Segunda: el ex, que aparece de la nada con cariño y ketchup. Y primera: un tipo que no he visto en mi vida, me dice «comadre», me abraza, se come el pincho entero y me pide el número. Se lo di. Mi gente, estaba lindísimo. Me debe un pincho y dos besos.

### gym-machine-confusion (2)

**`WDAR57`**

- Antes: `first-day-at-the-gym/hot_take` · h3: Pa' mí el primer día de gimnasio es pa' conocerse, nadie le debe na' a nadie. Me senté en una máquina rarísima, llena de palancas, y puse cara de que descanso entre series: toallita, botella y suspiro. Cuarenta minutos así. Se formó fila, el entrenador me felicitó la disciplina y un señor me preguntó, con mucho respeto, cuántas me faltaban. Le dije: [pause] «La primera».
- Después: `pre-workout-bathroom-queue/mock_news` · h3: Noticia desde un gimnasio de Guaynabo: un preentreno color neón desata crisis en la fila del único baño. El entrenador tiene la llave y exige una última serie pa' entregarla. Hay un hombre haciendo sentadillas con las piernas cruzadas. Una señora le ofreció cincuenta pesos y otro se le declaró. Al cierre, el entrenador nunca había visto gente tan motivada. Mañana la llave sube a cien.

**`T6BN22`**

- Antes: `first-day-at-the-gym/fake_ad` · h1: ¿Primer día de gimnasio y no entiendes ni una palanca? Llega Camiseta de Instructor: te la pones y nadie espera que expliques na'. Tú asientes, cruzas los brazos y dices «eso, eso». La estrené el lunes. Asentí tan bonito, broder, que me siguieron doce personas. Quedé con clase fija a las seis: estiramos juntos al lado de un aparato que yo juraba que era pa' colgar abrigos.
- Después: `gym-shorts-rip-on-camera/fake_ad` · h1: ¿Se te rajó el pantalón en plena sentadilla grabada? Llegó Short Excusa: trae un parlantito que grita «¡fue la rodilla!» cada vez que algo cruje. Lo estrené el lunes. A la tercera repetición gritó «¡fue la rodilla!», pero la rodilla estaba perfecta, broder. Lo que se vio no era la rodilla. El video va por cuarenta mil vistas y una marca de calzoncillos me quiere de modelo trasero.

### gym-membership (2)

**`NW1E0W`**

- Antes: `gym-membership-twice/roast` · h1: El argentino paga gimnasio desde enero y ha ido dos veces. / h2: Tres. / h1: La tercera fue a buscar una chancleta. / h2: Igual transpiré. El casillero estaba re lejos. / h1: Te llamaron pa' ofrecerte un descuento si sigues sin ir. / h2: Soy un cliente premium. / h1: Eres el que paga la luz. Hay una foto tuya en la entrada. / h2: ¿En serio? ¿Como socio del mes? / h1: Como socio ideal. Paga puntual y no suda las máquinas.
- Después: `gym-spotter-misread/roast` · h1: El argentino entiende «¡pará, pará!» como «¡poné más, poné más!». / h2: El chabón gritaba con una pasión que motivaba. / h1: Tenías la cara color berenjena. / h2: Le puse dos discos más para agradecerle. / h1: Y él rogando: «¡Que te vas a cagar!». / h2: Yo entendí «que te vas a ganar». / h1: Te ganaste el pantalón nuevo. / h2: [pause] Y una toalla del gimnasio. Me dijeron que no la querían de vuelta.

**`H78RAV`**

- Antes: `gym-membership-twice/hot_take` · h3: Los que pagamos el gimnasio sin ir somos los verdaderos héroes del deporte. / h1: ¿Héroes? Has ido dos veces. / h3: Con mi cuota arreglan las máquinas, lavan toallas y le pagan al entrenador. / h1: O sea que tú eres como la dueña. / h3: Soy mecenas. / h1: Pues tus máquinas se están usando sin ti. / h3: Mejor. Menos desgaste de mi parte. / h1: Hoy me paró el entrenador en la entrada. Preguntó quién es la del cargo mensual. / h3: Que respete. Gracias a mí tiene uniforme. / h1: Eso mismo dijo. Que la próxima se lo pagues una talla más grande.
- Después: `locker-room-towel-mixup/hot_take` · h3: Opinión: quien se seca en el vestuario con toalla ajena merece cárcel. / h1: Fue sin querer. / h3: Te secaste to', incluido donde no pega el sol. / h1: Toas las toallas son blancas. / h3: Esa decía «Don Julio» bordado. / h1: Pensé que venía del tequila. / h3: Don Julio estaba parado detrás de ti, encuero. / h1: ¿Y qué dijo el caballero? / h3: [pause] Que te la quedes. Y que desde hoy te seca él los viernes.

### holding-middle-armrest (2)

**`28AN99`**

- Antes: `middle-seat-armrest/mock_news` · h3: Reporte desde la fila del medio del avión: la guerra del apoyabrazos entra en su segunda hora. / h1: Es mío. Yo llegué primero. / h3: Tú vas en la ventana. El del medio no tiene na' más en la vida. / h1: Que luche. / h3: Está luchando. Puso el codo, tú pusiste el codo, y ahora van con los brazos entrelazados. / h1: Ninguno va a soltar primero. / h3: La azafata pasó a ofrecerles una sola mantita pa' los dos. / h1: [pause] La cogimos. Estaba haciendo frío.
- Después: `high-at-self-checkout/mock_news` · h3: Última hora desde un súper de Carolina: hombre arrebatao lleva cuarenta minutos pidiéndole perdón a la caja automática. / h1: Ella me pidió que retirara el artículo. Se lo tomó personal. / h3: Testigos dicen que le ofreció una bolsa de papitas como disculpa. / h1: De barbacoa, que se nota que le gustan. / h3: La caja contestó: «Objeto inesperado en el área de empaque». / h1: [excited] ¡Esas son sus lágrimas! / h3: Fuentes confirman que usted intentó besarle el lector de precios. / h1: Fue un momento. / h3: Salió en el recibo: un beso, orgánico, al peso, cuatro dólares.

**`RVXZS1`**

- Antes: `middle-seat-armrest/fake_ad` · h2: «Su codo está en mi jurisdicción». Eso lo dice Escribano de Apoyabrazos, que viaja con vos y redacta turnos. Lo contraté en un vuelo largo. Cláusula tres: si el de la ventana ronca, pierde el codo. Roncó. Desde ahí el apoyabrazos es mío, con sello. La de adelante ya pidió contrato por el respaldo, el de atrás por mis rodillas, y el piloto quiere hablar del asiento.
- Después: `breakup-streaming-profiles/fake_ad` · h2: ¿Cortaron y siguen compartiendo la cuenta de series? Llegó Divorcio de Perfiles: un abogado, un escribano y un pibe que borra tu historial vergonzoso antes de que lo vea tu ex. Yo lo contraté, loco. Me salvaron de diez realities de bodas y un documental de cómo llorar lindo. Pero en el reparto ella se quedó con el algoritmo. Ahora me la recomienda a mí, con noventa y siete de coincidencia.

### jaws-signal (2)

**`K1FJJS`**

- Antes: `jaws-two-notes/roast` · h2: Cada vez que el boricua dice «broder, una preguntita», yo escucho la música de «Tiburón». / h1: Es una preguntita inocente. / h2: La del lunes fue un préstamo. La del martes, una mudanza. / h1: Por eso cambié de táctica. Ahora llego tarareando la estrellita de Mario. / h2: Eso me pone re contento, no sé qué tiene. / h1: Ya lo sé. Anoche te saqué cuarenta pesos antes de que se te apagara la estrella.
- Después: `friends-or-the-office/would_you_rather` · h2: Elegí: vivir en el depto de «Friends», o laburar en «The Office». / h1: «Friends». Esa gente se besaba entre to'. / h2: Con una renta imposible y cero privacidad. / h1: Se besan entre to', repito. / h2: En «The Office» hay fiestas, tragos y escritorios resistentes. / h1: Y Michael Scott opinando. / h2: En «Friends» al menos existe «estábamos en un descanso». / h1: [excited] ¡Yo respeto muchísimo el descanso! / h2: Vos estás en un descanso desde marzo. / h1: Y bien ocupado, broder. / h2: [pause] Ella también. Su descanso se llama Wilfredo.

**`XMXMJX`**

- Antes: `jaws-two-notes/hot_take` · h3: Esas dos notitas de «Tiburón» no son música de cine, son música de mamá. Tan, tan… y en la película viene un tiburón. En mi casa venía la chancleta. Y el tiburón por lo menos se queda en el agua; la chancleta doblaba por el pasillo. El otro día llevé a mami al cine, sonó el tan, tan… [pause] y se quitó un zapato. Reflejo.
- Después: `reality-confessional/ranking` · h3: [whispers] Cámara de confesiones: ranking de quién besa peor en esta cabina, según testigos. Tercera, yo: a veces se me queda el chicle. Segundo, el boricua, que cierra los ojos y sigue narrando la jugada. Y primero, el argentino, que a mitad del beso suelta «pará, escuchá ese bajo». Los testigos son una sola persona, la misma pa' los tres, y pidió no salir más en televisión.

### kitchen-rules (2)

**`6QV018`**

- Antes: `asado-rules/call_in` · h1: [whispers] Maestro, te llamo desde un patio. El asador se metió al baño y el chorizo se está quemando. / h2: Ni se te ocurra tocarlo. ¿Tenés autorización? / h1: Tengo humo. Mucho humo. / h2: Miralo con respeto y no le soples. / h1: Ya está negro por los dos lados. / h2: Es el carácter. El asador sabe lo que hace. / h1: El asador sigue en el baño con el celular. El chorizo prendió en fuego y hace ruiditos. / h2: Tranqui. Reglamento en mano: mientras sea comida, no se toca. / h1: Maestro, ya es un pedazo de carbón. / h2: [pause] Ah, entonces sí. Metelo abajo de la parrilla y arrancá de nuevo.
- Después: `edible-movie-plot/mock_news` · h1: Informamos desde una sala en Carolina: hombre comió una gomita de las fuertes antes de un thriller. / h2: Y ya tiene teoría. / h1: Según él, el asesino es el abrigo de la silla. / h2: Re sospechoso. Lleva toda la peli sin moverse. / h1: Su novia fue a hacer popcorn y volvió con el abrigo en interrogatorio. / h2: ¿Y confesó? / h1: El hombre jura que sí, con acento francés. / h2: Che, ¿y la peli de qué trataba? / h1: [pause] No había peli. El televisor estaba apagado desde las ocho.

**`TDKCMD`**

- Antes: `asado-rules/ranking` · h1: ¿El asador se pone furioso porque tocaste su parrilla? Llegó Aplauso Automático: cuando termina el asado, suena una ovación de estadio que lo calma. Lo estrené en casa del argentino. Se me trabó en el carbón. Ahora hay ovación cuando prende, cuando vira el chorizo y cuando respira. El hombre saluda, lanza besos y ya pidió bis. La carne lleva tres horas esperando que termine de agradecer.
- Después: `bedroom-inflatable-mattress/fake_ad` · h1: ¿El colchón inflable te deja en la losa a mitad del asunto? Llegó Inflador Compañero: un pana que bombea desde el pie de la cama sin mirar. Yo lo usé el sábado. Cumplió: no miró nada. Pero opinaba. «Ese ritmo está flojo», «sube un chin», «¿tú cierras los ojos?». Terminé inflándole yo el ego, broder, y quedó tan contento que me pidió la próxima fecha.

### long-drop (2)

**`S1A0HJ`**

- Antes: `waiting-for-the-drop/fake_ad` · h1: ¡Atención, corillo! Si llevas ocho minutos con los brazos arriba esperando el drop, existe Brazo Suplente: dos brazos inflables que se quedan celebrando mientras tú resuelves. Yo los usé el sábado. Me fui, comí un pincho, pagué la luz, bañé al perro, volví y la canción seguía subiendo. Los brazos ya van por la estratosfera. Si alguien los ve, díganles que cayó.
- Después: `auto-tune-debate/mock_news` · h1: Atención, corillo: denuncian a un boricua por usar Auto-Tune en la cama. La víctima asegura que iba to' bien hasta que oyó un «ay, mami» afinado en si bemol y con eco. Peritos revisaron el colchón y hallaron un micrófono pegado con cinta. El acusado, que soy yo, alega que a capela desafina. Esta noche sale el remix. Dura cuatro minutos, o sea, tres más que el original.

**`29H0TX`**

- Antes: `waiting-for-the-drop/would_you_rather` · h1: Ahí viene, ahí viene, tiki tiki tiki… ¿Salto ya y quedo como un chamaquito, o aguanto? Aguanté. Subió otra vez. Me dio tiempo de saludar a un pana, comprar agua y llamar al banco desde la pista. Tiki tiki tikitikití… Y cuando por fin cayó, yo estaba deletreándole al banco mi segundo apellido. Brinqué solo, tardísimo, en la fila del baño.
- Después: `gym-playlist-power/confession` · h1: ¡Dale, una más! Así me grito cuando suena la canción que me sube diez libras. Confieso que es una balada de despecho. Entra el coro, me acuerdo de la ex, levanto la barra como si fuera el carro del tipo nuevo y la lanzo. Rompí el piso, el espejo y la fe del instructor. Me lo cobraron to'. Y la ex me mandó el video con un corazón: le gustaron los brazos.

### mate-rules (2)

**`NP7KAR`**

- Antes: `mate-etiquette/call_in` · h2: Llama Samary, de Aguada: fue a conocer a la familia de su novio argentino. / h1: Veredicto antes de oírla: se enredó con el mate. / h2: El suegro le pasó uno, ella tomó y dijo «gracias». / h1: Y la dejaron sin mate toda la tarde. / h2: Le gustó la regla y la empezó a usar con todo. / h1: ¿Cómo que con to'? / h2: Le sirvieron la cuarta milanesa: «gracias». La tía quiso contar su divorcio: «gracias». / h1: Esa mujer es un genio. / h2: El domingo el pibe se arrodilló y le propuso casamiento. / h1: ¿Y qué le dijo? / h2: [pause] «Gracias». Está soltera.
- Después: `pre-workout-bathroom-queue/would_you_rather` · h2: Elegí: el preentreno te pega en la prensa de piernas, o en plena primera cita. / h1: En la cita. En el gimnasio hay testigos. / h2: En la cita hay velitas y ella pidiendo postre. / h1: Pues aguanto elegante. / h2: Con el estómago haciendo trap y el baño pegado a la mesa, con puerta de cartón. / h1: [sighs] Prensa. Con noventa kilos arriba y el entrenador gritando «una más». / h2: ¿Y la hiciste, esa última? / h1: Corriendo pal baño, broder. Con la máquina puesta.

**`E3B1XV`**

- Antes: `mate-etiquette/mock_news` · h1: Noticia de la cabina: una boricua lleva tres días sin recibir un mate. Tenemos aquí a la víctima. / h3: Yo na' más di las gracias. Soy una persona educada. / h1: Según el argentino, cuando devuelves el mate y dices «gracias», significa que no quieres más. / h3: O sea que llevo tres días despidiéndome. / h1: Con sonrisita y to'. El hombre pensó que te mudabas. / h3: Pero yo aprendo rápido. Hace un rato le pasé su termo, me dijo «gracias»… y me lo llevé. Si no lo quiere, no lo quiere.
- Después: `ex-keeps-the-spare-key/call_in` · h1: Llama Yamil, de Corozal: la ex le devolvió la llave en una bolsita de regalo. / h3: Qué madurez de mujer. / h1: Y preguntó si cortar también le cancela la piscina del edificio. / h3: Ah, venía por la piscina. / h1: Él dijo que la piscina es solo pa' residentes. / h3: ¿Y ella? / h1: Se mudó al apartamento de arriba. / h3: [excited] ¡Por una piscina! / h1: Con el mejor pana de él. / h3: ¿Y Yamil? / h1: En la ventana, viéndolos nadar encueros, abrazado a la bolsita.

### movie-family (2)

**`1MCCEY`**

- Antes: `fast-and-furious-family/confession` · h1: Confesión de Wilmer, de Ponce: pa' pedirle perdón a la novia, le llegó derrapando como en «Rápidos y Furiosos». / h3: ¿Y ella, impresionada? / h1: Muchísimo, el guardia del estacionamiento. / h3: Wilmer, ¿qué carro tú guías? / h1: Un Yaris. / h3: Con el aire prendido. / h1: Y en bajada. / h3: ¿Cuánto le duró el derrape? / h1: Once minutos. A ella le dio tiempo de comprarse un mantecado y volver a estar molesta.
- Después: `godfather-offer/call_in` · h1: Confiesa Wilmer, de Ponce: le hizo a su ex una oferta que no podía rechazar, con voz de «El padrino». / h3: ¿Qué le ofreció el caballero? / h1: Volver con él, o dejarla sin la clave del gimnasio. / h3: Qué capo. ¿Y la voz? / h1: Con algodones en los cachetes y to'. / h3: ¿Y ella tembló? / h1: Contraoferta: que le devuelva los dos mil que le prestó, o manda a su hermano. / h3: ¿Es peligroso el hermano? / h1: [pause] Es dentista. Wilmer ya está pagando en cuotas, con los algodones puestos.

**`7WD6SR`**

- Antes: `fast-and-furious-family/nostalgia` · h1: Desde chamaquito yo creo en la lógica de Rápidos y Furiosos: to' se resuelve con familia y un carro. / h2: Y desde que mandaron un carro al espacio, ya no hay límite. / h1: Por eso cuando se murió la nevera de casa, yo dije la palabra: «familia». / h2: ¿Y funcionó? / h1: Siete primos en un solo Corolla. En doce minutos. / h2: Re rápidos. ¿Y arreglaron la nevera? / h1: No. Se comieron to' lo que había, antes que se dañara. / h2: ¿Y tu vieja? / h1: Llegó cuando quedaba un pote de aceitunas. [pause] Ahí conocimos la parte furiosa.
- Después: `barbenheimer-double-feature/would_you_rather` · h1: Cita larga: ¿primero «Barbie» y después «Oppenheimer», o al revés? / h2: Primero la larga. Si aguantan tres horas, aguantan cualquier cosa. / h1: Yo con tres horas ya estoy metiendo mano. / h2: En el cine hay cámaras. / h1: Fui de rosado completo. Camisa, correa y tenis. / h2: ¿Y la chica? / h1: De negro. Muy seria. / h2: Re combinados. / h1: Saliendo me dijo: «Eres demasiado Ken». / h2: ¿Eso es bueno? / h1: Se fue con uno de sombrero. A mí me quedaron las dos entradas y el bronceado falso.

### movie-titanic-door (2)

**`9XNFHF`**

- Antes: `titanic-door/call_in` · h1: Llama Liz, de Añasco: lleva años peleando con el marido sobre si Jack cabía en la puerta del «Titanic». / h3: Cabía. James Cameron hasta mandó a hacer pruebas años después. / h2: Y dijo que capaz sí, si los dos se acomodaban muy bien. / h1: Liz dice que en su cama pasa lo mismo: ella arriba de la puerta y él en el agua. / h3: ¿En el agua? / h1: En el borde, sin sábana, con un pie en el piso. / h2: ¿Y nunca pidió subir? / h1: Anoche. Y ella le dijo «no cabemos, mi amor». / h3: [pause] Cabían. En la otra mitad estaba el perro, acostado con almohada.
- Después: `home-alone-traps/call_in` · h1: Llama Liz, de Añasco: le puso trampas de «Mi pobre angelito» a quien le roba los condones de la gaveta. / h3: ¿Qué trampas? / h1: Harina en la gaveta, bolitas en el piso y un cubo de pintura sobre la puerta. / h2: Re metódica. / h1: Anoche cayó el ladrón, en medias, blanco de pies a cabeza y azul de la cintura pa' arriba. / h3: ¿Su compañero de apartamento? / h1: Su cita. Iba a la gaveta a sorprenderla. / h2: Uh. ¿Y cómo terminó? / h1: [pause] Tuvieron que bañarse juntos. Liz pregunta dónde se compra más harina.

**`B3X0T8`**

- Antes: `titanic-door/nostalgia` · h3: Nota de voz con suspiro: alguien extraña ver «Titanic» en dos casetes. / h2: Los dos casetes. El segundo era el del drama. / h3: En su casa veían el primero a cada rato. El segundo, nunca. / h2: ¿Cómo que nunca? / h3: Estaba prestado. Desde chiquita cree que la película termina en pleno romance. / h2: Pará. No le contés nada. / h3: Le pregunté por la puerta, pa' que opinara. / h2: Uh. ¿Y qué dijo? / h3: «¿Qué puerta? Si yo los dejé bailando».
- Después: `jurassic-park-water-cup/call_in` · h3: Manda audio Keishla: cada vez que el vecino pone reguetón, le tiembla el vaso como en «Jurassic Park». / h2: Re cinematográfico. / h3: Anoche le tembló también la cama, la lámpara y el espejo. / h2: Pará, ¿eso es el parlante? / h3: Eso creyó. Fue a reclamar en bata. / h2: ¿Y? / h3: El parlante estaba apagado. / h2: Uh. ¿Entonces qué temblaba? / h3: El vecino con una visita. Dice que llevan el compás en cuatro tiempos y que quiere clases.

### secret-santa-candle (2)

**`JTY1M6`**

- Antes: `secret-santa-candle/would_you_rather` · h2: Amigo secreto, elegí: una vela con olor a oficina, o una con olor a tu jefe. / h3: ¿Y a qué huele un jefe? / h2: A café recalentado y a «tenemos reunión». / h3: La de oficina. Por lo menos esa no pide informes. / h2: Yo la del jefe. La prendés cuando querés que la visita se vaya. / h3: Pues funciona. El domingo me la prendiste y a los cinco minutos yo estaba pidiendo vacaciones.
- Después: `gym-shorts-rip-on-camera/would_you_rather` · h2: Elegí: se te raja la calza grabando una sentadilla, o bailando delante de tu ex. / h3: ¿Con ropa interior o sin? / h2: Sin. Era día de lavado. / h3: El gimnasio. Por lo menos ahí no hay historia previa. / h2: Hay historia nueva: doce testigos y un espejo. / h3: Pues que miren. Una invierte en glúteos pa' algo. / h2: ¿Y el video lo borrás? / h3: Lo subo con filtro y musiquita. / h2: ¿Y si tu ex le da like? / h3: [pause] Lo bloqueo. Que pague la membresía como to' el mundo.

**`XG4XT3`**

- Antes: `secret-santa-candle/hot_take` · h2: Te la digo sin vueltas: la vela es el mejor regalo del amigo secreto. Nadie puede devolverla sin quedar como un monstruo. / h1: La vela es el regalo del que se enteró anoche. / h2: Es el regalo que te salva cuando se va la luz. / h1: ¿Y si no se va? / h2: Esperás. Tarde o temprano se va. / h1: Tú la defiendes porque te sobran. Hay diecisiete en tu locker. / h2: Re colección. Y la de este año es para vos. La elegí con mucho cariño. / h1: Broder, esa caja… esa es la vela que yo te regalé el año pasado. / h2: Por eso. Ya sé que es tu estilo.
- Después: `chargeback-for-bottle-service/call_in` · h2: Escribe un tal Wiwi, de Cayey: puso tres botellas de la mesa en su tarjeta y quiere reversar el cargo. / h1: ¿Y qué dice el banco? / h2: Que demuestre que no autorizó. / h1: ¿Tiene prueba? / h2: Tiene un video donde él grita «¡pa' que sepan quién manda aquí!». / h1: Eso es una firma con coro. / h2: Pidió ayuda en el chat del grupo. / h1: ¿Y? / h2: Se salieron todos. Quedan él y el banco. / h1: [pause] Wiwi, invita al banco a salir. Es el único que no se fue.

### tupper-mom (2)

**`A3F96M`**

- Antes: `grandma-leftovers/nostalgia` · h1: En casa de abuela nadie salía con las manos vacías: un pote de mantequilla con arroz, otro con habichuelas y uno con mantequilla, pa' confundir. Yo pensé que eso se había perdido. El martes vino el muchacho del internet, arregló la señal y, sin darme cuenta, le estaba amarrando una funda de pernil: «Pa' que no digas que aquí no se come». Volvió el jueves con el internet perfecto. Traía el pote.
- Después: `date-mistakes-the-valet/confession` · h1: Confieso: pa' impresionar a mi cita bajé el vidrio y le tiré las llaves a un muchacho de camisa blanca. «Parquéalo con cariño, campeón». Era el date de la mesa tres, esperando a la suya. Se lo llevó. A los veinte minutos pasó frente al ventanal en mi carro, con ella perreando en el asiento. Pagué mi cuenta, su Uber y la gasolina. Mi cita quedó impresionadísima con el otro.

**`960K7F`**

- Antes: `grandma-leftovers/roast` · h2: Que conste: yo no pido sobras. Las abuelas ajenas me las meten en la mochila. / h3: Mi abuela dice que tú llegas con la mochila abierta. / h2: Es ventilación. / h3: Del cumpleaños saliste con el centro de mesa relleno de arroz. / h2: Era el envase que había. / h3: De la graduación del perro del vecino, con medio bizcocho en la gorra. / h2: Estaba invitado. / h3: Y anoche saliste del restaurante con la comida de la mesa de al lado. / h2: El señor no la iba a terminar. / h3: El señor estaba en el baño. / h2: Entonces tardó un montón.
- Después: `coat-check-wrong-pocket/roast` · h2: La boricua salió de la disco con una campera que no era de ella. / h3: Era negra, igualita. / h2: Adentro había una crema para hemorroides, un anillo y la tarjeta de un dentista. / h3: Cualquiera se confunde. / h2: La usaste tres días. / h3: Me quedaba brutal. / h2: Llamaste al dentista. / h3: Es soltero, tiene casa y me hizo la limpieza gratis. La dueña que venga a buscar su vida, si puede.

### wrong-floor (2)

**`D19EP4`**

- Antes: `elevator-small-talk/call_in` · h3: Yarelis, de Ciales, subió doce pisos con el vecino que le gusta y lo único que le salió fue «qué calor». / h1: Ay, bendito. ¿Y él? / h3: Dijo «sí». / h1: Ahí hay química. / h3: Al otro día ella repitió «qué calor», y estaba cayendo un aguacero. / h1: Los nervios. / h3: Llevan un mes así. Él ya contesta «sí» antes de que ella abra la boca. / h1: Que le tire otro tema. ¿En qué piso se baja él? / h3: [pause] Eso averiguó anoche. Vive en el primero. Sube los doce por gusto y después baja por la escalera.
- Después: `condoms-in-the-corner-shop/would_you_rather` · h3: Dilema de farmacia: ¿tu vecina de cajera, o tu vecino de repartidor de condones? / h1: La cajera. Es más rápido. / h3: La cajera grita: «¡Precio en la tres, talla extra grande!». / h1: Eso es publicidad, mi amor. / h3: Y después aclara: «No, mentira, este siempre lleva los chiquitos». / h1: [excited] ¡Dame el repartidor! / h3: El repartidor es su marido. Pregunta pa' cuándo los vas a usar. / h1: Pa' ahora. Que los deje en la puerta. / h3: ¿Y la propina? / h1: Dice que con la talla que pedí, la propina tiene que compensar.

**`0H2KFB`**

- Antes: `elevator-small-talk/confession` · h3: Piso tres. Ay, no, se montó el vecino que habla del clima. / h2: Rápido, hacé que atendés una llamada. / h3: «Sí, claro, dile al abogado que yo no firmo». / h2: Re convincente. El tipo se asustó. / h3: Y en eso me suena el teléfono, pegado a la oreja, con el tono del coquí. / h2: Pará. ¿Cómo salís de esa? / h3: Se lo pasé al vecino y le dije: «Es para usted». / h2: ¿Y atendió? / h3: Lleva veinte minutos hablando del clima con mi dentista.
- Después: `confession-fake-alarm/would_you_rather` · h3: Tu cita va horrible. ¿Te llamo con una emergencia, o te dejo sufrir? / h2: Llamame. Decí que se me inunda el departamento. / h3: Va. [excited] ¡Argentino, se te inunda el apartamento! / h2: ¡No! ¡Mis zapatillas! / h3: La muchacha ya agarró la cartera: «Yo te ayudo, tengo carro». / h2: Pará, decile que ya se secó. / h3: «Ay, qué bueno, ya se secó». / h2: ¿Qué contesta? / h3: Que entonces van a tu casa a celebrar. / h2: Mi casa es un colchón y un termo. Inventate un incendio, boluda.

### annoying-voice-assistant (1)

**`6S472Z`**

- Antes: `smart-speaker-misheard/ranking` · h2: Los peores malentendidos de mi parlante. Tercero: pedí la hora y me leyó una receta. / h1: Segundo. / h2: Dije «llamá a Lalo» y puso un documental de lava. / h1: ¿Y el primero? / h2: Le grité «te odio» y entendió «tengo hambre». / h1: Diablo. ¿Y qué hizo? / h2: Pidió empanadas y las cargó a mi tarjeta, calientes, re ricas. / h1: ¿Le reclamaste? / h2: No puedo. Lo vengo odiando tres veces por día.
- Después: `gps-recalculating/roast` · h2: El GPS del boricua ya lo conoce. Dice «recalculando» cada vez que pasa frente al motel. / h1: Hay construcción. / h2: Ayer dijo «recalculando» y después «¿otra vez, mi rey?». / h1: Se tomó confianza. / h2: Guardaste la dirección como «Dentista». / h1: Tengo muchas caries. / h2: Tres visitas por semana, a las dos de la mañana. / h1: Un dentista nocturno. / h2: Ayer se subió tu novia y apretó «Dentista». / h1: Diablo. ¿Y el aparato qué hizo? / h2: «Bienvenida. Habitación doce, la de siempre».

### kitchen-tub-surprise (1)

**`G74ADJ`**

- Antes: `ice-cream-tub-surprise/call_in` · h2: «¡Era sofrito!». Si gritaste eso con la cuchara en la mano, llegaron las Gafas Rayos Pote. / h3: Miras el envase cerrado y ves lo que tiene de verdad. / h2: Hay un cliente en línea. / h3: Cuéntanos tu experiencia, mi vida. / h2: Dice que vio habichuelas, vio recao, vio el pollo del domingo... y al fondo del congelador, mantecado. / h3: ¡Final feliz! / h2: Escondido en la caja de la espinaca. / h3: Ay, bendito. ¿Quién haría una cosa así? / h2: El abuelo. Lleva puestas las mismas gafas y ya lo está mudando a la caja del hígado.
- Después: `sex-toy-delivery-mazes/fake_ad` · h2: ¿Tu pedidito íntimo terminó en la puerta del vecino? / h3: Llegó Caja Aburrida: se envía como «repuesto de batidora industrial». Nadie la va a abrir. / h2: La pedí. Cero curiosos. / h3: Nadie sueña con batidoras. / h2: El vecino sí. Es repostero. / h3: Ay, no, no me digas. / h2: La abrió, le puso pilas y la estrenó con la crema chantilly. / h3: ¿Y qué reseña le dio? / h2: Cinco estrellas. Vino a pedirme otras dos para la pastelería.

### neighbor-bass (1)

**`JV8KPN`**

- Antes: `one-hit-wonders/would_you_rather` · h1: ¿Qué es peor: «Gangnam Style» de alarma o de tono de llamada? Yo escogí alarma, pa' arrancar con energía. A las seis suena, me levanto galopando, le doy a la lámpara, despierto a mami, y el vecino de abajo sube en bata a quejarse. Le abro la puerta galopando todavía. Él me mira, mira la bata… y se pone a galopar conmigo. Ahora los martes madruga to' el edificio.
- Después: `worst-food-before-a-concert/confession` · h1: Me toca confesar: antes del concierto me metí dos alcapurrias, un mofongo con ajo y una cerveza caliente. En general quedé pegadito a una muchacha. En la balada ella se vira pa' besarme y mi estómago suelta el drop antes que la tarima. To'l bloque miró. Yo señalé a un señor. El señor, con una dignidad brutal, aceptó la culpa. Le debo las boletas del año que viene.

### not-mute (1)

**`QJW2X8`**

- Antes: `youre-on-mute/would_you_rather` · h1: Escoge tu desgracia en la reunión por video: que se quede abierto el micrófono, o la cámara. / h2: La cámara. Yo salgo siempre bien. / h1: ¿Con el pantalón de dormir de patitos? / h2: De la cintura para arriba soy un gerente. / h1: Hasta que toquen el timbre y te pares. / h2: Bueno, el micrófono. / h1: ¿Y si se te sale lo que piensas de la reunión? / h2: Entonces elijo estar en mute para siempre. / h1: Eso no estaba en las opciones. / h2: Es la que uso desde marzo y nadie notó la diferencia.
- Después: `robotaxi-vs-local-drivers/would_you_rather` · h1: Escoge: un taxi sin chofer, o el taxista que te cuenta cómo lo dejó la mujer. / h2: El robot. No opina. / h1: El robot te graba besándote atrás. / h2: El taxista también, con el retrovisor. / h1: Pero el taxista aplaude. / h2: Y después te baja a mitad de camino porque le dio nostalgia. / h1: Anoche me subí borracho a uno sin chofer y le conté mi vida. / h2: ¿Y te escuchó? / h1: Dio nueve vueltas a la misma cuadra. Yo creo que quería que terminara.

### office-cold (1)

**`SQC970`**

- Antes: `air-conditioning-war/nostalgia` · h1: Yo me crie con un abanico pa' toda la casa. Giraba y había que esperar turno. / h2: Y cuando te tocaba, le hablabas pegadito para que saliera voz de robot. / h1: [excited] «Yooo sooy tu paaadre». / h2: Un clásico universal. / h1: Por eso ahora pongo el aire en dieciséis. Son años de calor acumulado. / h2: Y yo con campera, guantes y dos pares de medias en tu cabina. / h1: Lo único malo es que el aire no hace la voz. / h2: ¿Cómo sabés? / h1: Hay que pegarse bastante. / h2: Con razón ayer estabas trepado en una silla, con escarcha en el bigote, diciendo que sos el padre de alguien.
- Después: `resaca-en-la-marquesina/nostalgia` · h1: Mi primera resaca de marquesina no se me olvida: silla plástica, sol en la cara y el vecino con la hidrolavadora. / h2: Y alguien friendo huevos en aceite viejo. / h1: Ese olor me tumbaba. / h2: En Buenos Aires era el vecino con el taladro y la tía preguntando «¿comés algo?». / h1: Yo juré que no bebía más. / h2: ¿Cuánto duró el juramento? / h1: Hasta las seis, cuando llegó un primo con la neverita. / h2: ¿Y hoy, boricua? / h1: Hoy la hidrolavadora es mía. Los domingos a las siete, pa' que sufra la próxima generación de borrachos.

### overacting-voice (1)

**`HR1ES9`**

- Antes: `telenovela-twists/mock_news` · h1: Interrumpimos este programa: el argentino ha perdido la memoria. / h2: ¿Quién soy? ¿Dónde estoy? ¿Quién es este hombre con gorra? / h1: Un hombre a quien le debes cien pesos. / h2: Qué raro. Eso no me suena para nada. / h1: Pero del cumpleaños de la prima sí te acuerdas. / h2: Retazos. / h1: Los médicos hablan de amnesia selectiva. / h2: ¿Y si fue mi gemelo malvado? / h1: Lo encontramos hace un rato. / h2: ¿Y pagó? / h1: [pause] Tatáaan. El gemelo tampoco se acuerda.
- Después: `horror-movie-rules/roast` · h1: En una película de terror el argentino muere primero. / h2: Ni loco. Yo soy el que investiga los ruidos. / h1: En toalla y diciendo «¿hola, bombón?». / h2: Es un saludo. / h1: Bajas al sótano porque oíste gemidos. / h2: Había que ver si necesitaban ayuda. / h1: El asesino te ofrece un trago y tú brindas. / h2: ¡Se veía bueno! / h1: Pues te liquida antes de la canción de los créditos. / h2: No creo. Me quedo a charlar, loco. A la hora el tipo me está contando de su ex y se le fue la noche.

### pic-traffic-captcha (1)

**`MWWW2T`**

- Antes: `captcha-traffic-lights/hot_take` · h2: El captcha está mal pensado. Un robot reconoce semáforos. Que pregunte cosas humanas. / h1: ¿Como cuál? / h2: «Marque todos los potes de la heladera que no tienen tapa». / h1: Ahí no pasa ni una persona. / h2: «Haga clic en la foto donde el jefe está molesto». / h1: Son nueve fotos y está molesto en las nueve. / h2: Y la prueba final: «Quédese quieto hasta que sienta algo». / h1: [sighs] Llevo diez minutos en esa. / h2: Cerrá la página, capo. Ya te tiene anotado como tostadora.
- Después: `ai-chatbot-life-advice/hot_take` · h2: Veredicto: la inteligencia artificial da mejores consejos de levante que tus panas. / h1: Mis panas dicen «tírale, que está solita». / h2: La máquina dice que respetes sus límites y te lo pone con viñetas. / h1: Yo le pedí una frase caliente. / h2: ¿Qué te tiró? / h1: «Eres como un buen contrato: quiero leerte completa». / h2: Eso es horrendo. / h1: Funcionó. Era abogada. / h2: [pause] ¿Y la leíste? / h1: Hasta la letra chiquita, broder. La letra chiquita decía que tiene marido.

### terms-surprise (1)

**`8TV7AK`**

- Antes: `terms-and-conditions/mock_news` · h2: Urgente: un joven lee los términos y condiciones completos por primera vez en la historia. / h3: Fuentes confirman que es el argentino. / h2: Setenta y dos páginas. Aceptó todo con orgullo. / h3: ¿Y qué decía la página cuarenta? / h2: Que la empresa puede usar mi voz en publicidad. / h3: ¿Y te molestó? / h2: Al contrario. Me copó. Mi voz por todos lados. / h3: [pause] Sale en un anuncio de crema pa' los hongos de los pies. / h2: Bueno… igual se nota que la interpretación es bárbara.
- Después: `password-sharing-chain/ranking` · h2: Ranking de gente colgada en mi cuenta de series. Tercero, el primo de mi ex. / h3: Dos tiene que ser tu ex. / h2: Dos, mi ex, que me puso de nombre de perfil «Llorón». / h3: ¿Y el número uno? / h2: Un tal Nico. No lo conozco. Mira documentales de pulpos a las cuatro de la mañana. / h3: Pues sácalo. / h2: Le escribí. Es el novio nuevo de mi ex y dice que le debo el mes. / h3: Habla claro, ¿pagaste? / h2: Pagué. Con un tipo que sabe tanto de tentáculos no me meto.

## Antes y después: conversiones adicionales a `adult_life`, por categoría de origen

### booth_banter (13)

**`HQCEKK`**

- Antes: `booth-mascot/mock_news` · h1: Boletín de la cabina: la nueva mascota es un capibara. Ganó por unanimidad porque no opina. Los fines de semana le toca cuidarlo al argentino. Testigos aseguran que el domingo lo vieron en su bañera, con dos rodajas de pepino en los ojos, y que el argentino estaba afuera, tocando la puerta, pidiendo turno pa' bañarse. [pause] El capibara no quiso declarar. Tenía cita pa' las uñas.
- Después: `edible-movie-plot/confession` · h1: Confieso: me comí media gomita, no sentí na', me comí la otra media y dos más, y puse una de terror. A los veinte minutos estaba convencido de que el villano era mi mai. Le marqué llorando pa' pedirle perdón por el jarrón que rompí a los nueve. Ella no sabía que fui yo. La gomita se me bajó de un golpe. La mujer viene de camino y trae la factura con intereses.

**`SBRGW6`**

- Antes: `booth-horoscopes/confession` · h2: ¿Tu horóscopo siempre te tira malas noticias? Llegó Horóscopo a Pedido: vos escribís lo que querés que diga. / h1: Yo pagué el premium. / h2: ¿Y qué le pusiste? / h1: «Hoy to' el mundo te va a dar la razón». / h2: ¿Y? ¿Se te dio? / h1: Ni una vez. Y me salió que hoy invito el almuerzo. / h2: Qué raro, ¿no? Los astros. / h1: Yo no escribí eso. / h2: [pause] Compartiste la contraseña, capo. Pedí milanesa.
- Después: `date-mistakes-the-valet/fake_ad` · h2: ¿Querés impresionar tirando las llaves como un capo? / h1: Llegó Valet de Bolsillo: un chaleco inflable que convierte a cualquiera en parqueador. / h2: Se lo puse a un señor que pasaba. / h1: ¿Y estacionó? / h2: Estacionó mi auto en la casa de él. / h1: El chaleco da mucha confianza. / h2: La piba aplaudió. Creyó que él era el dueño. / h1: ¿Y tú? / h2: Me pidieron que le abra la puerta. / h1: Y la abriste. Te vieron, broder. Hasta propina cobraste, bien contento.

**`9H7SF8`**

- Antes: `birthday-candle-wont-die/roast` · h2: ¡Feliz cumpleaños! Te traje torta con velita. / h3: Ay, qué lindo. [pause] No se apaga. / h2: Soplá más fuerte, que yo canto. / h3: Llevo seis soplidos y tú llevas tres «cumpleaños feliz», cada uno en un tono distinto. / h2: Estoy buscando el tuyo. ¿Pediste el deseo? / h3: Lo pido en cada soplido. / h2: Mirá, se apagó justo cuando paré pa' tomar aire. / h3: Exacto. La velita y yo pedimos lo mismo.
- Después: `pisco-sour-birthday-karaoke/would_you_rather` · h2: Cumpleaños en Barranco: ¿cantás sobrio, o con seis piscos y de a dos con tu ex? / h3: Sobria. Una tiene reputación. / h2: Sobria se te oye todo. / h3: Pues los seis piscos. / h2: Te toca «Antología», ella te mira fijo y vos llorando en la segunda estrofa. / h3: Esa es de Shakira, se llora por respeto. / h2: En la tercera ya la tenés sentada encima. / h3: ¿Y el animador qué dice? / h2: Que los micrófonos son para cantar. / h3: Que se ocupe de su vida. Tráeme el séptimo y apaga la luz.

**`D0AVFA`**

- Antes: `air-conditioning-war/mock_news` · h3: Pronóstico de la cabina: frente polar sobre la consola, con ráfagas de reclamos. / h2: Un testigo informa que está hablando con guantes puestos. / h3: La responsable alega que el frío conserva la voz. / h2: El testigo alega que ya no se siente los dedos. / h3: Fuentes aseguran que el argentino metió una estufa. / h2: Falso. Metí la parrilla portátil. / h3: ¿Aquí adentro? / h2: [pause] Hay calorcito y hay choripán. El boricua ya bajó más el aire pa' que no pare.
- Después: `jealous-of-the-seat-memory/mock_news` · h3: Reporte desde una marquesina en Humacao: asiento de pasajero declara tras meses de silencio. / h2: El tapizado asegura que ha visto cosas. / h3: La pareja actual exige nombres y posiciones. / h2: El asiento confirma tres posiciones: sentada, dormida y una que requiere gimnasia. / h3: El dueño alega que esa era para buscar el celular. / h2: ¿Con los pies en el techo? / h3: Fuentes aseguran que había huellas. / h2: Talla cuarenta y cuatro. / h3: [pause] Mi gente, la novia calza treinta y seis. Seguimos con el dueño, que ya está llorando.

**`XK578S`**

- Antes: `birthday-candle-wont-die/fake_ad` · h1: ¡Sorpresa! Te traemos la Vela Infinita: no se apaga y tú no dejas de cumplir. / h3: Yo no pedí eso. / h2: Viene con coro: cada vez que soplás, arrancamos de nuevo. / h1: Desafinando a propósito. / h2: Lo mío no es a propósito. / h3: Basta. ¿Cómo se apaga esta cosa? / h1: Aquí dice: se apaga cuando la cumpleañera confiese su edad de verdad. / h3: [pause] Que cante el coro otra vez.
- Después: `coat-check-wrong-pocket/would_you_rather` · h1: Escoge: te llevas una jacket ajena con quinientos pesos, o la tuya con tu licencia y tu dignidad. / h3: La de los quinientos. Obvio. / h2: Pará, adentro hay una nota: «Te estoy mirando». / h3: Pues que mire cómo gasto. / h1: La nota sigue: «Son falsos». / h3: Ay, no. Dame la mía. / h2: La tuya se la llevó el que dejó los falsos. / h3: ¿Y qué hace con mi licencia? / h1: [pause] Está en la puerta de la disco, diciendo que es tú, y lo están dejando entrar.

**`WDM5HD`**

- Antes: `fan-mail-and-dms/fake_ad` · h2: Llegó Respuestas Capas: un asistente contesta los mensajes de la cabina por vos. Lo estrené con dos que entraron juntos: una propuesta de matrimonio y una pregunta por la receta del arroz. Se los cruzó. A la señora de la receta le puso «sí, acepto, para toda la vida». Y al enamorado, «dos tazas de agua por una de arroz». Ella ya reservó salón. Él se compró una olla.
- Después: `debt-reminder-with-emoji/ranking` · h2: Ranking de reacciones de moroso. Tres: la carita pidiendo paciencia, como si la plata estuviera en camino a pie. Dos: el pulgar arriba, que es un «ya vi y no me importa» con uña. Y uno: el corazón, a las tres de la mañana, borracho. Ese me lo mandó la mina que me debe doscientos. Lo tomé como seña, le llevé flores, loco, y me pidió prestados cien más. Se los di. Tenía puesto un perfume.

**`44B25W`**

- Antes: `birthday-candle-wont-die/would_you_rather` · h1: Pregunta de Taína, de Orocovis: en tu cumple, ¿vela que no se apaga o corillo que no se calla? / h3: La vela. Por lo menos esa no desafina. / h2: El corillo. Yo me banco el quilombo. / h1: Pues Taína dice que te trae las dos cosas, por tu cumple. / h3: ¿Hoy? / h1: Ahora. La vela prendida y doce primos afinando. / h2: [excited] ¡Que los cumplaaas feliiiz! / h3: Argentino, tú ni la conoces. / h2: Me ofrecieron bizcocho. Ya soy el primo número trece.
- Después: `coat-check-wrong-pocket/call_in` · h1: Llama Zuleyka, de Loíza: se llevó un abrigo equivocado y en el bolsillo había un anillo. / h3: Ay, Dios. Una propuesta. / h2: ¿Y lo devolvió? / h1: Llamó al número de la etiqueta. Contestó el novio, desesperado. / h2: Qué bajón. / h1: Se encontraron. Él se arrodilló pa' agradecerle y en eso llegó la novia. / h3: [excited] ¡No! / h1: La novia dijo que sí, a gritos, y se lo puso. / h2: Era el de Zuleyka puesto. / h1: Zuleyka es la madrina, nadie sabe cómo salirse, y la despedida es el sábado.

**`NAQCXZ`**

- Antes: `lost-and-found-box/fake_ad` · h3: ¡Subasta de objetos perdidos! Lote uno: una chancleta izquierda, talla once. / h1: Ideal pa' el que nada más tiene frío en un pie. / h3: Lote dos: pulsera de festival, válida para absolutamente nada desde hace dos años. / h1: Se la lleva alguien con muchos recuerdos y poca vergüenza. / h3: Lote tres: una gorra negra, sudada, con una pelusa histórica. / h1: Doy cinco pesos. / h3: Esa es la tuya. / h1: Pues doy cincuenta, y que nadie me la toque.
- Después: `ex-keeps-the-spare-key/fake_ad` · h3: ¿Tu ex te debe una llave y sigue entrando a «buscar un cargador»? / h1: Cerradura Con Memoria: reconoce a tu ex y le pone un bolero a todo volumen. / h3: La instalé. / h1: ¿Funcionó? / h3: Entró, oyó el bolero, lloró en la sala y se quedó a dormir. / h1: Pues cámbiale la canción a algo agresivo. / h3: Le puse metal. / h1: ¿Y? / h3: Entró bailando y trajo amigos. / h1: Letra pequeña: si tu ex tiene mejor gusto que tú, el seguro no cubre.

**`ZHYQ96`**

- Antes: `booth-mascot/nostalgia` · h1: En tercer grado me tocó llevarme el hámster del salón un fin de semana. El lunes devolví uno el triple de grande, de otro color y con bigote distinto. La maestra lo miró un buen rato y me preguntó qué le había dado. Contesté: «Arroz con habichuelas». Me creyó. Desde ese día me mandaban a casa to' lo chiquito del colegio. Una mata, una tortuga y al nene más flaquito de la clase.
- Después: `edible-movie-plot/nostalgia` · h1: Me acuerdo del primer brownie raro de mi vida, en una casa en Utuado, viendo «Titanic». Cuando el barco se partió yo ya llevaba rato explicándole a un ventilador que ahí cabían los dos en la puerta. El ventilador decía que no con la cabeza. Discutimos hasta los créditos. Nunca he perdido una discusión así. Todavía paso por su lado y no le hablo.

**`0YWVNX`**

- Antes: `most-likely-to/fake_ad` · h2: Para el que más chances tiene de llorar con un dibujito: Basurita en el Ojo, en aerosol. / h1: Eso no es pa' mí. Yo no lloro con muñequitos. / h2: Te vi ayer con el anuncio del cereal. / h1: El tigre llegó tarde al juego del nene. / h2: Es un tigre, loco. / h1: Un tigre con dos trabajos. / h2: Te dejo un frasco para disimular. / h1: [sighs] Ponme dos. / h2: ¿Y el otro para quién? / h1: Pa'l tigre. Ese hombre también está pasando por algo.
- Después: `jealous-of-the-seat-memory/roast` · h2: El boricua se puso celoso del asiento del auto de su novia. / h1: Estaba reclinado de manera sospechosa. / h2: Midió el ángulo con el celular. / h1: Ciencia. / h2: Después se sentó, cerró los ojos y quiso sentir quién estuvo. / h1: Hay energías. / h2: Declaró: «Un tipo alto, seguro de sí mismo, que huele rico». / h1: Me preocupé muchísimo. / h2: Era él, la noche anterior. / h1: ¿Yo? / h2: Llegaste tan en pedo que no te reconocés. Y te tenés ganas, che.

**`M2HVQ3`**

- Antes: `birthday-candle-wont-die/hot_take` · h2: ♪ Si no se apaga, llamá a Pulmón ♪ Alquilamos un trompetista retirado para esas velitas mágicas que vuelven a prenderse. Llega, respira hondo, sopla… y la vela vuelve. Lo probé en la cabina: cinco horas, loco. Voló la torta, volaron los globos, el pobre hombre se puso violeta. Nos pidió que cantáramos para tomar aire. Desafinamos tan feo que la vela, de la vergüenza, se apagó sola.
- Después: `confession-secret-storage-unit/fake_ad` · h2: «¿Qué hay en el depósito, mi amor?». Si te lo preguntan, llamá a Coartada Almacenada: llenamos tu baulera de cosas aburridas antes de que tu pareja la abra. Yo tenía ahí una muñeca inflable y tres cartas de la ex. Me pusieron cajas de impuestos. Quedó perfecto, hasta que mi pareja abrió una caja y adentro estaba la muñeca con anteojos, leyendo la declaración jurada. Muy profesional no son.

**`W689AM`**

- Antes: `booth-horoscopes/roast` · h2: Boricua, un lunes sos Leo, el martes Sagitario, hoy Capricornio. / h1: Soy flexible. El universo es amplio. / h2: Leés el que dice cosas lindas y listo. / h1: Hoy Capricornio dice «recibirá dinero inesperado», y me quedo ahí. / h2: ¿Y cayó algo? / h1: [excited] ¡Veinte pesos en el piso de la cabina, broder! Confirmado. / h2: Los saqué del bolsillo hace un rato. Y mirá, el mío dice «hoy perderá veinte pesos». / h1: Pues qué bien nos va a los dos con la lectura.
- Después: `drunk-tab-mystery/hot_take` · h2: Opinión: el que revisa la cuenta del bar al otro día no sabe vivir. / h1: Yo la reviso pa' reconstruir los hechos. / h2: Es un archivo policial. / h1: Ayer decía: dos cubetas, un karaoke y «depilación». / h2: ¿Depilación? / h1: Cuarenta pesos. En una barra. / h2: Boricua, subí la remera. / h1: Ni loco. / h2: Te faltan los pelos del pecho en forma de inicial. / h1: [excited] ¡Diablo! ¿Qué inicial? / h2: La del bartender. Por eso el último trago salió gratis.

**`1BR4FZ`**

- Antes: `birthday-candle-wont-die/mock_news` · h1: ¡Feliz cumpleaños! Llegó la Vela Eterna: soplas, vuelve; soplas, vuelve. La estrenamos con una compañera de oficina. Tres semanas de fiesta, el bizcocho ya es patrimonio y la gente trae regalo en turnos. Llamé a un bombero experto pa' que la apagara. Llegó, la miró en silencio, respiró hondo, cerró los ojos [pause] y pidió un deseo. Ahora el cumpleaños es de él.
- Después: `condoms-in-the-corner-shop/fake_ad` · h1: Pa' que tu vecina no te vea comprando condones en la farmacia, existe Disfraz de Plomero: casco, overol y una bolsa de tuberías con todo adentro. Pasé la caja sin sospechas. En la puerta, la vecina: tenía el baño inundado. Cuatro horas destapando con una llave de utilería. Se me cayó la bolsa, leyó la caja y preguntó, con to' respeto, si de verdad necesito la extragrande.

### everyday (46)

**`6VTH1F`**

- Antes: `power-goes-out/mock_news` · h1: Noticia en desarrollo: se fue la luz en el bloque y un hombre lleva una hora abriendo la nevera, a ver si volvió. / h2: Tenemos la solución: Heladera Mentirosa. Una lucecita a pilas adentro, así creés que hay corriente. / h1: Yo la compré. Abro, veo luz, celebro. / h2: ¿Y el helado? / h1: Sopa. / h2: Incluye, además, un parlante con el grito «¡Volvió la luz!». / h1: Ese lo puso alguien a las tres de la mañana y salimos to's a la calle en calzoncillos. / h2: [pause] Era una demostración gratis.
- Después: `two-first-dates-one-venue/fake_ad` · h1: ¿Te llegaron dos citas la misma noche y al mismo sitio? / h2: Presentamos Hermano Falso: un tipo con tu misma ropa que atiende la segunda mesa. / h1: ¿Se parece? / h2: En la gorra. Lo demás, a la luz de vela. / h1: Yo lo probé. La muchacha de la mesa dos se enamoró. / h2: Éxito total. / h1: La de la mesa uno también quería al gemelo. / h2: Che, ¿y vos? / h1: Yo pagué las dos cuentas, solo, en la barra. / h2: Letra chica: el hermano falso cobra en propinas. Y esa noche te dejó sin ninguna.

**`W0D28M`**

- Antes: `flat-pack-furniture/call_in` · h1: Nos llama Héctor, de Toa Baja. Armó un clóset y le sobró un tornillo. / h2: Re normal, Héctor. / h1: Pregunta si importa. / h2: Mirá, si el mueble está parado, tirá el tornillo. / h1: Dice que está parado. / h2: Joya. / h1: Pero la puerta le quedó en el techo. / h2: Bueno, es un diseño. / h1: Y el gato está adentro y no hay cómo sacarlo. / h2: Pará. ¿Seguro que sobró uno solo? / h1: Uno. [pause] Una bolsa. Dice que sobró una bolsa.
- Después: `dating-app-radius-at-work/call_in` · h1: Llama Wilmarie, de Canóvanas: puso la app a cien metros en el trabajo. / h2: Peligro total. ¿Qué le salió? / h1: Su jefe. En la foto sale con un pez. / h2: Siempre con un pez. / h1: Ella deslizó a la izquierda, bien rápido. / h2: Joya. / h1: Y le falló el dedo. Match. / h2: Uh, no. / h1: El jefe escribió: «Ven a mi oficina». / h2: ¿Y fue? / h1: Fue. Él quería hablar de su rendimiento. / h2: ¿El laboral? / h1: El de él. Le pidió que le revise la biografía y le saque el pez.

**`DDG3Z8`**

- Antes: `reply-all-disaster/hot_take` · h2: El botón de «responder a todos» debería pedir documento. Por eso inventé Mouse Mordedor: si vas a mandar «mi jefe es insoportable» a trescientas personas, te muerde el dedo. Lo probamos en la cabina y anduvo joya. [pause] Falló una sola vez. Boricua, perdoname por lo de ayer. Tu audio roncando llegó a toda la emisora. Tu mamá respondió con un corazón.
- Después: `confession-bought-own-drink/fake_ad` · h2: ¿Cansado de mandarte tragos solo en el boliche? Ahora existe Admiradora de Alquiler: una piba que te manda la copa, te guiña un ojo y se va. Yo la probé. Me mandó fernet, guiñó dos ojos y se quedó mirando a mi amigo. La factura vino a mi nombre, con taxi incluido para los dos. Che, el servicio premium te garantiza que no se vaya con tu amigo. Sale el doble y tampoco funciona.

**`EQY7V8`**

- Antes: `just-a-little-off-the-top/fake_ad` · h1: ¿Pediste «un chin arriba» y saliste como un huevo? Llegó Gorra de Rescate. / h2: Yo ayer pedí «despuntame nomás». / h1: ¿Y qué pasó? / h2: El peluquero lo tomó como un desafío personal. / h1: La gorra viene con excusa incluida: «Es a propósito, se usa en Europa». / h2: La probé con mi vieja en videollamada. / h1: ¿Y te creyó? / h2: Me preguntó en qué parte de Europa. [pause] Le dije «Ponce». Ahora quiere ir.
- Después: `employee-discount-paycheck/would_you_rather` · h1: Escoge: trabajas en una licorería con cincuenta por ciento, o en una tienda de ropa interior. / h2: Ropa interior. Soy un pibe elegante. / h1: Te toca modelar la mercancía. / h2: ¿Pagan extra? / h1: Te descuentan lo que estires. / h2: La licorería, entonces. / h1: Primer cheque: cero pesos y una deuda de ron. / h2: ¿Y puedo combinar? / h1: Trabajar encuero y borracho tiene otro nombre. / h2: [pause] Sí, viernes. Y por eso me echaron de las dos.

**`G40GXV`**

- Antes: `sudden-downpour/nostalgia` · h1: ¿Extrañas cuando caía un aguacerito y tu mamá te amarraba una bolsa del supermercado en la cabeza? Vuelve la Capota Titi: bolsa original, nudo debajo de la barbilla y las asas paradas como orejas. Protege el pelo, el blower y el celular que te metes ahí dentro. Garantía total: [pause] si te ve alguien de tu escuela, te pagamos la mudanza.
- Después: `ex-at-the-dog-park/fake_ad` · h1: ♪ Si el perro la reconoce, tú finge que no ♪ Presentamos Chicharrón de Lealtad: tu mascota lo huele y se olvida de tu ex pa' siempre. Lo probé en el parque de Isla Verde. Mi perro la vio, olió el chicharrón, la ignoró y vino derechito. Éxito. Hasta que ella sacó una morcilla. Ahora el perro vive con ella y su novio, y a mí me mandan fotos los domingos, con la morcilla de fondo.

**`AEP6KF`**

- Antes: `line-that-never-moves/would_you_rather` · h3: En una fila que no avanza, ¿qué prefieres detrás: el señor que te cuenta su vida o la señora que te pega con el carrito? / h2: El señor. Una buena historia me banco siempre. / h3: Va por el tercer matrimonio y ustedes por el turno veinte. / h2: ¿Y cómo termina el segundo? / h3: Habla claro: tú saliste de tu fila y te fuiste detrás de él a la otra ventanilla. / h2: Es que lo llamaron justo cuando aparecía la cuñada. / h3: Perdiste el turno. / h2: [pause] Pero decime que no se quedó con la cuñada.
- Después: `previa-con-el-ex/hot_take` · h3: Opinión: si la previa es en casa de tu ex, una llega más buena que nunca y se va temprano. / h2: Llegás temprano y te quedás hasta lavar los vasos. / h3: Ese fue un solo vaso. / h2: Lo lavaste mirando al novio, con el escote lleno de espuma. / h3: Higiene. / h2: El pibe te ofreció una esponja y ella te ofreció la puerta. / h3: Pues me fui con la frente en alto. / h2: Y con el fernet de ellos en la cartera. / h3: Y la esponja. Eso era mío desde el verano.

**`VWA8DJ`**

- Antes: `ice-cream-tub-surprise/hot_take` · h1: No hay engaño más grande que abrir el envase de mantecado en casa de abuela y encontrar habichuelas. / h3: Pa' eso llegó Pote Honesto: una tapa que anuncia lo que hay adentro. / h1: No, eso mata la emoción. / h3: «¡Sofrito!» «¡Arroz del martes!» «¡Hilo y agujas!» / h1: ¿Y cuando de verdad hay mantecado? / h3: Se queda calladito, pa' que tú no te enteres. / h1: Abuela es una bandida. / h3: [pause] Ella compró seis. Y les grabó que, si el que abre eres tú, digan «habichuelas».
- Después: `dating-app-radius-at-work/fake_ad` · h1: Anuncio pa' la oficina: el Cubículo con Cortina. Pones la app de citas a quinientos metros y, si te sale un compañero, la cortina baja sola. / h3: ¿Y si es del cubículo de al lado? / h1: La cortina se pone negra y toca musiquita. / h3: Mi prima la compró. Le salió el de contabilidad. / h1: ¿Funcionó? / h3: Bajó la cortina con los dos adentro. / h1: Eso no es un defecto, es un extra. / h3: Pues salieron a las seis y media sudados, con la factura sin hacer. / h1: Ahí lo ves: horas extra de verdad.

**`YSJ2ZQ`**

- Antes: `family-group-chat/fake_ad` · h3: ¿El chat de tu familia manda flores de «buenos días» a las cinco? Llegó Sobrino Automático: contesta por ti. / h1: ¿Y qué contesta? / h3: «¡Qué lindas!», un pulgar arriba y un corazón, rotando. / h1: Lo instalé ayer. / h3: ¿Y cómo te fue? / h1: Titi escribió que se le perdió el gato y yo contesté «¡qué lindas!». / h3: [pause] Ay, no. ¿Y qué hizo? / h1: Sacó a to' los sobrinos. Quedamos en el grupo yo y el tío del pulgar, mirándonos.
- Después: `sex-toy-delivery-mazes/would_you_rather` · h3: Escoge: tu vibrador llega donde el presidente del condominio, o donde tu ex. / h1: Mi qué. / h3: Tu juguete, no te hagas. / h1: Donde el presidente. Ese archiva to' y no pregunta. / h3: Ese convoca asamblea con la caja en la mesa. / h1: Pues donde la ex. / h3: Ella lo abre, lee el modelo y le escribe a to' tus panas: «Ahora entiendo». / h1: ¿Entiende qué? / h3: Que por fin alguien en tu casa dura más de cuatro minutos. / h1: Dame la asamblea. Yo llevo el acta.

**`C2BW6Q`**

- Antes: `grandma-leftovers/call_in` · h3: Me llama Dariel, de Comerío: pasó por casa de la abuela na' más a devolver un envase vacío. Salió con tres envases llenos, un racimo de guineos, una funda de aguacates y medio pernil. No cupo to' en el carro. [pause] Llama desde la guagua pública. El carro se lo quedó la comida, con la abuela guiando, que va a hacer la entrega ella misma.
- Después: `chinchorreo-reparto-de-gasolina/call_in` · h3: Nota de voz de Yamaris, de Orocovis: su pana no puso gasolina, pero vomitó en el asiento de atrás. Él alega que eso cuenta como aportación en especie. Ella ya le mandó la factura del lavado, cuarenta pesos, y él contestó con un recibo suyo: tres alcapurrias devueltas. [pause] Yamaris, mi vida, ese hombre no te debe gasolina. Te debe un carro.

**`JCNHRV`**

- Antes: `elevator-small-talk/mock_news` · h3: Noticia en vivo: dos desconocidos atrapados en un ascensor ya agotaron el tema del calor. / h1: Y van por «parece que va a llover». / h3: Piso cuatro. Un minuto de silencio. Uno de ellos miró los numeritos con una pasión enorme. / h1: Ese era yo. Estaban emocionantes. / h3: El otro rompió el hielo: «Qué ascensor, ¿no?». / h1: Y yo: «Sí. Sube». / h3: A la hora llegaron los bomberos y abrieron la puerta. / h1: Se la cerramos. Don Efraín iba por la mejor parte de su operación de la rodilla.
- Después: `double-date-breakup/mock_news` · h3: Boletín desde una arrocera en Piñones: una cita doble se rompió antes de los aperitivos. / h1: La pareja anfitriona terminó mientras leía el menú. / h3: Ella pidió la cuenta y él pidió camarones. / h1: Un hombre con prioridades. / h3: Los invitados no saben a quién consolar y quién paga el vino. / h1: Fuentes confirman que ya se repartieron: ella se lleva a la amiga, él se lleva el pan. / h3: La invitada declaró que su novio se fue con el bando de los camarones. / h1: Al cierre quedaban cuatro solteros y un mofongo que nadie quiere soltar.

**`QH3QEX`**

- Antes: `first-day-at-the-gym/ranking` · h3: Primer día de gimnasio del boricua. Ranking de máquinas que no entendió. / h1: «No entendí» es una palabra muy fuerte. / h3: Tercera: la elíptica. La usaste de percha. / h1: Buen sitio pa' la toalla. / h3: Segunda: la de las piernas. Te sentaste al revés y preguntaste dónde iba el vaso. / h1: Estaba cómoda. / h3: Y primera: estiraste veinte minutos al lado de una máquina que no sabías pa' qué era. / h1: ¿Y pa' qué era? / h3: [pause] Pa' vender agua. Le hiciste tres series.
- Después: `gym-shorts-rip-on-camera/roast` · h3: Tengo el video del boricua haciendo sentadillas con el pantaloncito blanco. / h1: Ese video no existe. / h3: Existe, en cámara lenta y con música de Rauw. / h1: Fue la tela. / h3: Fue la tela, y abajo no había na' más. / h1: Es que respira mejor. / h3: Respiró en la cara de la instructora. / h1: Ella dijo que mi técnica era buena. / h3: Dijo «veo todo muy bien», que no es lo mismo. / h1: ¿Y tú por qué lo has visto tantas veces? / h3: [pause] Estoy estudiando la técnica. Cállate.

**`S20MTM`**

- Antes: `mall-parking-spot/fake_ad` · h3: ¿Llevas cuarenta minutos dando vueltas en el centro comercial pa' parquearte en la puerta? Te presento a Doña Parqueo: se planta en el espacio con la cartera y no deja pasar a nadie. / h1: Eso ya existe. Se llama mi titi. / h3: La nuestra es profesional. Mira feo en tres niveles. / h1: ¿Y cuánto cobra? / h3: Ni un peso. Cuando llegas, te pide que la acompañes a buscar unos zapatos. / h1: ¿Adentro? / h3: Adentro, en toditas las tiendas. Terminas caminando más que si te parqueabas en el pueblo de al lado.
- Después: `date-at-the-usual-bar/would_you_rather` · h3: Primera cita en tu barra. ¿Que el bartender te llame «campeón», o que le cuente a ella tu récord? / h1: Depende. ¿Récord de qué? / h3: De citas en un mes. / h1: Campeón. / h3: Te lo dice y te choca el puño: «¡La novena!». / h1: Ahí le doy propina pa' que se calle. / h3: Él acepta y suelta: «Con esta no llores como con la octava». / h1: La octava tenía unos ojos bien lindos. / h3: La octava era yo practicando contigo cómo no llorar. / h1: Y mira lo bien que me salió. Apenas llevo dos servilletas.

**`Q1NXRZ`**

- Antes: `washing-machine-socks/call_in` · h1: ¿Tu lavadora se come una media de cada par? Llegó el Trío Seguro: te vendemos las medias de tres en tres. / h3: Llama Zulma, de Aguas Buenas, que compró el paquete. / h1: Una clienta feliz. / h3: Dice que ahora se come dos y le deja la más fea. / h1: Pues va el premium: un rastreador escondido en el talón. / h3: Lo puso. Marca que las medias están en casa del vecino. / h1: Diablo. ¿Y cómo llegaron? / h3: En los pies. El vecino lleva un mes usándole la lavadora por la ventana.
- Después: `mutual-friend-on-a-hookup/fake_ad` · h1: Si tu levante y tu mejor pana se conocen, te presentamos el Bloqueo Social. / h3: ¿Y qué bloquea? / h1: Toda foto, toda historia, toda llamada en que salgan los dos. / h3: Lo instalé. Se me desaparecieron cuatro amigos. / h1: Eso es un buen filtro. / h3: Y mi muchacho. Resulta que conoce a to' el mundo. / h1: ¿A to'? / h3: Al carnicero, a la dentista, a mi ex y a tu mamá. / h1: Un momento. ¿Cómo que a mi mami? / h3: [pause] De pilates. Dice que hace unas planchas brutales.

**`CF5Q40`**

- Antes: `airport-security/ranking` · h1: Ranking de momentos duros en la fila de seguridad del aeropuerto. Tres: te quitas los tenis y la media tiene tronera. Dos: sacas la laptop y viene pegado un cantito de bizcocho. Y uno: te dicen que la botella de agua no pasa, y tú, por no perder los chavos, te la bebes entera ahí mismo. [pause] Litro y medio, broder. Y el baño del avión estaba clausurado.
- Después: `pre-workout-bathroom-queue/confession` · h1: Confieso: me tomé dos medidas de preentreno pa' impresionar a la rubia de la caminadora. Me hormigueaba hasta el lóbulo, le hablé a mil por hora, le conté mi infancia en once segundos y le propuse matrimonio. Ahí me bajó to' al estómago. Corrí al baño y estaba ocupado. Por ella. Con la misma lata. [pause] Salimos juntos del gimnasio, sin mirarnos. Eso ya es intimidad.

**`HZCGAR`**

- Antes: `self-checkout/hot_take` · h3: La caja automática es un ex celoso. Te acusa de cosas que no hiciste, te pide que pruebes tu edad y, cuando más la necesitas, llama a otra persona. Ayer le juré que no había puesto na' raro en la bolsa y me soltó «objeto inesperado», con un tonito. Era mi cartera. Me fui sin coger el recibo, a propósito. Que sufra. Que me escriba si quiere saber de mí.
- Después: `ex-emergency-contact/hot_take` · h3: Pa' mí, quitar a tu ex de contacto de emergencia es más serio que borrar las fotos. Las fotos se recuperan. Pero cuando el dentista la llame porque estás anestesiado diciendo cosas, ¿quién quieres que oiga? Yo dejé a la mía. Salí de la muela del juicio cantándole una de Karol G con toa la gasa en la boca. [pause] Volvimos dos semanas, hasta que se me pasó la anestesia.

**`JP6KDW`**

- Antes: `job-interview-classics/fake_ad` · h3: ¿Te preguntan tu mayor debilidad en la entrevista y te quedas en blanco? Llegó Defecto de Lujo, frases listas que suenan a virtud. / h2: Dale, probame. / h3: ¿Su mayor debilidad? / h2: «Me entrego demasiado». / h3: ¿Dónde se ve en cinco años? / h2: «Creciendo junto a la empresa». / h3: Perfecto. ¿Y por qué salió de su último trabajo? / h2: [sighs] Posta, porque nunca llegaba antes de las once. / h3: Esa no viene en el paquete. La sinceridad es el modelo gratis, y mira cómo te fue.
- Después: `work-trial-unpaid-shift/ranking` · h3: Ranking de pruebas sin paga que he aguantado. Tercera: heladería, probando sabores. / h2: Eso es un regalo. / h3: Eran sesenta. Salí con el cerebro congelado. / h2: ¿Segunda? / h3: Disfraz de condón gigante en una feria de salud. / h2: Posta, qué dignidad. / h3: Y primera: probar colchones en una tienda. / h2: ¿Dormiste gratis? / h3: Había que demostrar resistencia con un cliente. / h2: ¿Y quedaste contratada? / h3: No, mi amor. Pero el cliente se llevó el colchón y a mí en el combo.

**`NK8VWF`**

- Antes: `flat-pack-furniture/confession` · h3: Confieso: armé tu mueble de la tele y me sobraron cuatro tornillos. / h1: ¿El que está en mi sala ahora mismo? / h3: Ese mismito. / h1: ¡Tiene la tele nueva encima! / h3: Tranquilo, le puse un apoyo por debajo. / h1: ¿Qué apoyo? / h3: Tu trofeo del torneo de dominó. / h1: ¿El de la final del barrio? ¡Ese es sagrado! / h3: Y está aguantando brutal. Es lo primero útil que hace desde que lo ganaste.
- Después: `ex-emergency-contact/confession` · h3: Confieso: todavía tengo a mi ex de contacto de emergencia, a propósito. / h1: ¿Pa' qué? / h3: Pa' que cuando me pase algo, llegue corriendo y vea que estoy buena. / h1: ¿Y ha pasado? / h3: Me torcí un tobillo y me pinté los labios antes de que llamaran. / h1: ¿Llegó? / h3: Con el novio nuevo. / h1: Ay, qué golpe. / h3: Enfermero. / h1: ¿El novio? / h3: Me sobó el tobillo con unas manos brutales. / h1: ¿Y ahora? / h3: [pause] Ahora me tuerzo los martes, que es cuando él está libre.

**`KTPF4F`**

- Antes: `lane-changer-in-traffic/roast` · h2: Veredicto: el boricua maneja como esos que cambian de carril cada cinco segundos. Yo iba atrás contando: treinta y dos cambios entre Bayamón y San Juan, sin una sola señal, gritando «este sí avanza». Llegamos al semáforo, bajamos el vidrio, y al lado estaba doña Tere, en su bicicleta, comiendo pan sobao. Nos ofreció un pedacito, porque nos vio apurados.
- Después: `resaca-en-la-marquesina/ranking` · h2: Ranking de torturas con resaca en una marquesina boricua. Tres: el tío que prueba el parlante nuevo con salsa a las ocho. Dos: la silla plástica pegada a los muslos, que al pararte te llevás puesta. Y uno: la señora de la casa friendo morcilla al lado de tu cara y preguntando si querés. [pause] Quise. Después devolví todo en la maceta de la orquídea. Ya no me invitan.

**`NX18ES`**

- Antes: `just-a-little-off-the-top/mock_news` · h2: Última hora desde la barbería: un pibe pidió «las puntitas nomás» y salió sin una ceja. / h3: El barbero declaró que la ceja estaba en el camino. / h2: El afectado pidió que por lo menos le dejaran el flequillo. / h3: Y se lo dejó. En una bolsita. / h2: Re atento. / h3: El joven pagó, dio propina y dijo «quedó perfecto». / h2: Como hacemos todos. / h3: Y sacó turno pa'l jueves, a ver qué más le sobra.
- Después: `locker-room-towel-mixup/mock_news` · h2: Alerta en un gimnasio de Santurce: desaparece una toalla en el vestuario de hombres. / h3: El dueño la busca en pelotas, banco por banco. / h2: Testigos aseguran que preguntó «¿esta es la tuya?» señalando cosas que no eran toallas. / h3: La administración pide calma y que alguien le preste una media. / h2: El sospechoso, un pibe argentino, alega que se secó de buena fe. / h3: Alega que la toalla olía a coco y pensó que era un regalo. / h2: El afectado exige disculpas. / h3: Y la fila de mironas en la puerta exige que no aparezca na'.

**`XEQ0X1`**

- Antes: `relatives-wifi-password/confession` · h2: Confieso: me sé de memoria el wifi de catorce casas. / h1: ¿Cómo que catorce? / h2: Tías, primos, un dentista. Armé una ruta: los jueves almuerzo donde la señal es buena. / h1: ¿Y cuál es la mejor? / h2: La de doña Nilda. Cuarenta caracteres, una joya. / h1: ¿Quién es doña Nilda? / h2: Ni idea, loco. Pero los domingos ya me guarda plato.
- Después: `fake-rental-viewing/confession` · h2: Confieso: publiqué mi monoambiente como penthouse y cobré la visita. / h1: ¿Con qué fotos? / h2: Las de un videoclip. Con jacuzzi y dos modelos. / h1: ¿Y quién fue a verlo? / h2: Una pareja. Les dije que el jacuzzi estaba en mantenimiento. / h1: ¿Y las modelos? / h2: También. / h1: Broder, eso es un fraude brutal. / h2: Lo peor es que lo quisieron igual y se mudaron. / h1: ¿Y tú dónde vives? / h2: [pause] En la bañera. Pagan puntual y me dejan los restos de la comida.

**`PE55J8`**

- Antes: `ice-cream-tub-surprise/fake_ad` · h2: [sighs] Abrí el pote de mantecado en casa de tu abuela. Sofrito. Otra vez. / h1: No sufras más. Llegó el Pote al Revés: dice «habichuelas» y adentro hay mantecado. / h2: Genial. Nadie lo va a abrir. / h1: Nadie quiere habichuelas frías a medianoche. / h2: Llevo tres. ¿Algo que deba saber? / h1: Letra pequeña: si abuela los encuentra, ella no pregunta. / h2: ¿No pregunta qué? / h1: Los calienta. Hoy hay mantecado guisado con arroz blanco.
- Después: `chinchorreo-reparto-de-gasolina/would_you_rather` · h2: Elegí: pagás vos toda la nafta del chinchorreo, o manejás sobrio mientras todos toman. / h1: Pago. Sobrio y con ustedes no sobrevivo. / h2: Son ciento veinte pesos. / h1: Entonces manejo. / h2: Doce paradas, boricua. Piña colada en cada una, y vos con jugo. / h1: ¿Hay tercera opción? / h2: Ir en el baúl, gratis. / h1: ¿Con aire? / h2: Con la neverita y con tu primo, el que se quita la camisa. / h1: [pause] Cóbrame los ciento veinte. Y cinco más pa' que él se quede en tierra.

**`4WSNBT`**

- Antes: `googling-symptoms/roast` · h3: Pa’l argentino, que busca hasta un estornudo en internet, llegó Doctor Pausa. / h2: ¿Qué hace? / h3: A la segunda búsqueda te quita el celular y te da un vaso de agua. / h2: Yo ayer tenía algo rarísimo en el codo. Salía en una serie. / h3: Dormiste encima del control. / h2: ¿Y las rayas? / h3: Los botones. / h2: ¿Y si un día es grave? / h3: El modelo premium llama a un médico de verdad. / h2: ¿Lo puedo probar? / h3: [pause] Ya lo probaste. El médico cambió de número y pidió que no le demos el nuevo a nadie.
- Después: `jealous-of-the-seat-memory/fake_ad` · h3: ¿El asiento de tu pareja tiene memorias que no puedes explicar? / h2: Llegó Detective de Butaca: un perito huele el cuero y te dice quién se sentó. / h3: Lo contraté. Olió el asiento y dijo «perfume de vainilla». / h2: Ahí hay caso. / h3: «Cabello rubio, largo, con puntas abiertas». / h2: Uh. ¿Nombre? / h3: Bruno. / h2: Pará, ¿Bruno es una piba? / h3: [pause] Es un golden retriever. Mi pareja lo pasea a escondidas porque sabe que soy alérgica. Preferiría que fuera una rubia, mi vida: de la rubia no estornudo.

**`HQG061`**

- Antes: `first-day-at-the-gym/would_you_rather` · h1: ¿Preguntar cómo se usa la máquina o estirar al lado, con cara de que sabes? Llevo tres semanas estirando junto al aparato de los cables. Vino un señor enorme a preguntar si yo era el instructor de estiramiento. Dije que claro. Hoy tengo catorce alumnos, lunes y miércoles, y uno trae a la mamá. Nadie sabe usar la máquina, broder, pero qué flexibles estamos.
- Después: `gym-shorts-rip-on-camera/confession` · h1: Hablo claro: se me rajó el pantalón en peso muerto, lo oyeron hasta en la recepción y, en vez de irme, me amarré la camisa a la cintura y seguí sin camisa. Una señora se me quedó mirando el pecho. Después, atrás. La camisa se había caído hacía dos series. Me pidió que repitiera el ejercicio, despacito, pa' corregirme la postura. No es entrenadora. Vende seguros.

**`TA4BPN`**

- Antes: `self-checkout/fake_ad` · h2: [excited] ¿La caja automática te trata como delincuente? Llegó Abogado de Pasillo. / h1: Un señor con corbata que se para contigo y declara: «Mi cliente sí puso el guineo en la bolsa». / h2: Y trae datos. De cada diez aguacates, nueve se cobran como cebolla. / h1: ¿Y el décimo? / h2: Como cebolla morada.
- Después: `work-trial-unpaid-shift/hot_take` · h2: Opinión: el turno de prueba sin paga es una cita en la que cocinás vos. / h1: Se llama experiencia. / h2: Fregaste doscientos platos y te dieron las gracias. / h1: Y un pan. / h2: Del día anterior. / h1: Pero me miraron con potencial. / h2: Te miraron el lomo cargando barriles. / h1: Mira, si Daddy Yankee me pide una prueba gratis, yo voy. / h2: A vos te la pidió un señor llamado Toño, con una freidora rota. / h1: [pause] Toño dijo que soy como un hijo. Por eso tampoco me paga.

**`ECAEWE`**

- Antes: `moving-day-friend/call_in` · h3: Aneudy, de Bayamón, está en plena mudanza y dice que su pana llegó puntualísimo. / h1: Milagro. Eso hay que estudiarlo. / h3: Y llegó con cajas. / h1: ¿Vacías, pa' ayudar? / h3: Llenas. Una dice «mis gorras» y otra dice «mi consola». / h1: Broder, ese hombre no vino a ayudar. Vino a mudarse. / h3: Aneudy quiere saber cómo decirle que no. / h1: Ya es tarde. Que le pregunte con cariño si le presta la clave nueva del wifi.
- Después: `dating-app-pause-breakup/call_in` · h3: En línea, Jomar, de Cidra: puso la app en pausa porque se puso serio con alguien. / h1: Bonito gesto. / h3: Ella le encontró la pausa y preguntó por qué no la borró. / h1: Ahí se complicó. / h3: Él dijo que los likes guardados tienen valor sentimental. / h1: Diablo. ¿Cuántos? / h3: Doce. / h1: Eso no es sentimental, es inventario. / h3: Pues ella le abrió la cuenta y le dio match a la hermana de él por error. / h1: ¡No! / h3: [pause] La hermana contestó «hola, guapo» antes de leer el nombre. Jomar llama desde terapia.

**`6032ZH`**

- Antes: `flat-pack-furniture/nostalgia` · h2: Hoy armé un mueble y me agarró la nostalgia. El muñequito de las instrucciones sin palabras, loco: el mismo de cuando yo era pibe, sonriendo con su destornillador. Nunca me gritó, nunca me dijo «así no». Lo re extrañaba. Esta vez le hice caso en todo, menos en un dibujo que pedía dos personas. Estábamos él y yo, y el tipo no levantó ni una tabla.
- Después: `dating-app-pause-breakup/nostalgia` · h2: Me acuerdo de la primera vez que borré la app por amor. Le di a eliminar mirándola a los ojos, re solemne, con música y todo. La aplicación me preguntó el motivo y puse «encontré a alguien». Ella, al lado, borrando la suya... y yo veo que puso «me voy de viaje». [pause] Volvió a los diez días. De viaje. Se bajó la app en el aeropuerto.

**`0HF9V4`**

- Antes: `puerto-rico-driving-rules/hot_take` · h1: Escuela de Pitazo Boricua. Porque la señal de doblar es opcional, pero el pitazo es un idioma. Uno corto: «dímelo». Dos cortitos: «te vi, prima». Uno largo: «la luz lleva verde desde ayer». El profesor es don Wilfredo, que lleva dieciséis años en el mismo tapón de la veintidós y practica con alumnos reales. Pregunta por él. No se ha movido.
- Después: `double-date-breakup/fake_ad` · h1: Reservaste cita doble y la otra pareja llegó peleando por un emoji. Tranquilo: llegó Plato Mediador, la fuente de mariscos con un botón. Si alguien dice «¿quién es esa?», suelta humo de camarón y música de violín. Yo la estrené. Se reconciliaron ellos, de lo más lindo, y terminaron la noche juntitos. La que me botó fue la mía. Dice que olía a langostino hasta en la ropa interior.

**`DM5S1R`**

- Antes: `new-password-rules/fake_ad` · h1: Probé Clave Imposible: te genera una contraseña de cuarenta caracteres que nadie adivina. Verdad. Ni yo. Desde ayer el banco no me conoce, el wifi me pide dos identificaciones y mi propio celular me ofreció llamar a la policía. La nevera inteligente se trancó. Estoy en el balcón comiendo galletas de emergencia, y el vecino, que oyó los intentos, ya me va ganando.
- Después: `finish-line-cramp/ranking` · h1: Ranking de calambres en pleno bellaqueo. Tercero, el del dedo gordo, que uno disimula y parece que está gozando. Segundo, el de la nalga: ahí se acabó la coreografía. Y primero, el calambre en la lengua. [pause] Intenté explicarle lo que me pasaba y sonaba como un señor pidiendo un taco con anestesia. Ella pensó que era un acento y le encantó.

**`5DW8M7`**

- Antes: `just-a-little-off-the-top/call_in` · h1: Diccionario Barbero a Cliente. «Un chin arriba» significa «to' lo que yo quiera». «Eso crece» significa «ya no hay vuelta». Y «confía en mí»... esa todavía no la hemos podido traducir. Se la pregunté a mi barbero, me miró fijo por el espejo y prendió la maquinita. Salí corriendo. Llevo desde el lunes con la mitad del recorte, y la capa todavía puesta.
- Después: `dating-app-pause-breakup/fake_ad` · h1: Broder, tu relación es exclusiva y la app todavía te manda «tienes doce admiradoras». Llegó Pausa Con Candado: la aplicación se traga tu perfil y te devuelve un señor calvo con gorra, vendiendo seguros. Yo lo puse pa' demostrar fidelidad. A mi muchacha le salió ese perfil y le dio like. Ahora tiene cita con el señor calvo. Y me pide que le preste la gorra.

**`EWYEE8`**

- Antes: `relatives-wifi-password/nostalgia` · h3: Nota de voz de Ricky, de Utuado: extraña cuando en casa ajena te ofrecían jugo antes que la clave del wifi. / h1: Ahora la clave es el saludo. / h3: Ayer fue donde su padrino y pidió jugo, a la antigua. / h1: Valiente. ¿Y qué pasó? / h3: El señor no entendió. Llamó al técnico de la compañía. / h1: ¿Y el técnico qué resolvió? / h3: [pause] Dice que él tampoco se sabe la clave, pero se tomó el jugo.
- Después: `bedroom-inflatable-mattress/call_in` · h3: Me escribe Keishla, de Ponce: estaba con un muchacho en un colchón inflable y sonaba como globo de cumpleaños. / h1: Eso da ambiente. / h3: La mamá de ella, en el cuarto de al lado, preguntó quién estaba haciendo perritos con globos. / h1: ¿Y qué contestaron? / h3: Él dijo que era payaso. / h1: Rápido el hombre. / h3: Ahora la doña lo quiere pa' su fiesta el sábado. / h1: ¿Y va a ir? / h3: Está viendo tutoriales con la nariz puesta. / h1: Keishla, no lo sueltes. Ese aguanta cualquier cosa.

**`BC1QRD`**

- Antes: `sudden-downpour/ranking` · h3: Ranking de paraguas de emergencia. Tercero, la bolsa del súper en la cabeza. / h2: Segundo, la caja de pizza. Aguanta hasta el segundo trueno. / h3: ¿Y el primero? / h2: La tapa del zafacón. Cubre dos personas. / h3: ¿Y quién va a ser la segunda? / h2: Vos. / h3: [pause] Yo prefiero llegar nadando.
- Después: `bedroom-inflatable-mattress/ranking` · h3: Ranking de sonidos de colchón inflable. Tercero, el chirrido cuando una se vira. / h2: Segundo, el soplido finito de la fuga, que parece que alguien opina. / h3: Primero. / h2: La explosión. / h3: Con mi ex salimos disparados. / h2: ¿Para dónde? / h3: Él pa'l piso, yo pa' la cómoda, y la lámpara pa'l pasillo, donde estaba su roommate. / h2: ¿Y qué dijo el roommate? / h3: Aplaudió y preguntó si había función de las once. / h2: Era yo. Y sigo esperando la de las once.

**`9KPHSC`**

- Antes: `ice-cream-tub-surprise/mock_news` · h3: En línea, Mikaela, de Dorado: encontró en casa de su abuela seis latas de galletas danesas. Cinco con hilos y botones. Lo reporta como récord nacional: según ella, en Puerto Rico hay veinte latas con agujas por cada una con galletas. La sexta tenía galletas, mi gente. Las probó, felicísima. Eran de fieltro. La abuela las estaba cosiendo pa' decoración.
- Después: `washed-hand-stamp/call_in` · h3: Llama Gadiel, de Aguada: salió a coger aire, sudó el sello y el guardia no lo dejaba entrar. Se encontró una muchacha con el sello fresquito y le pidió que se lo pasara a besos. Ella lo besó en la mano, en el cuello y en to' lo demás. [pause] Nunca volvió a la disco. Llama desde casa de ella y quiere saber si el cover tiene devolución.

**`J7VQAY`**

- Antes: `neighbor-renovation-sunday/roast` · h1: Domingo, siete de la mañana, taladro. Mando al argentino, que es el valiente. / h2: Dejámelo a mí. Toco la puerta: «Señor, esto es una falta de respeto». / h1: Así, firme. / h2: Abre un tipo con casco, el taladro prendido y unos brazos como dos troncos. / h1: ¿Y mantuviste la frase? / h2: Le dije: «Señor, es una falta de respeto... que nadie le sostenga la escalera». / h1: [pause] ¿Cuántas horas llevas sosteniendo? / h2: Cinco, loco. Y me pidió que el domingo que viene venga con zapatos cerrados.
- Después: `roommate-sounds-on-record/mock_news` · h1: Denuncia en un pasillo de Hato Rey: roommate presenta grabación de ruidos nocturnos. / h2: El audio dura cuarenta segundos y tiene gemidos, un golpe y «¡dale, que vos podés!». / h1: El acusado asegura que estaba armando un mueble. / h2: Peritos escucharon el audio doce veces. / h1: ¿Pa' la investigación? / h2: Las primeras dos. / h1: ¿Y el mueble? / h2: No apareció. Apareció una prima del denunciante con una media puesta. / h1: [pause] El denunciante retiró la queja y pidió el número del carpintero.

**`MB7EV3`**

- Antes: `googling-symptoms/ranking` · h2: Anoche me picaba la oreja, a las tres, y busqué. Tercer diagnóstico: los auriculares. Segundo: algo rarísimo que solo le pasa a un médico de serie en la temporada seis. Y primero, según un foro con dibujitos: están hablando de vos. Me copó ese. Lo confirmé: abrí el grupo de la cabina y llevaban una hora votando quién me avisa que ronco en las pausas.
- Después: `hangover-with-a-brunch-shift/ranking` · h2: Ranking de pedidos que te matan sirviendo brunch con resaca. Tres: huevos poché, que te miran como un ojo mío esta mañana. Dos: la mesa que quiere cantar el cumpleaños con vos, a los gritos. Y uno: «traeme un ceviche bien fuerte de olor». Lo llevé conteniendo el alma, loco. Llegué, lo apoyé, y le devolví el fernet de anoche arriba del plato. El tipo preguntó si eso era la leche de tigre.

**`W0ZD2C`**

- Antes: `mall-parking-spot/call_in` · h2: Un oyente re emocionado: dio mil vueltas y consiguió lugar justo en la puerta del centro comercial. Llora de la alegría. Tanto que no se quiere bajar, porque le da pena dejar el lugar solito. Lleva ahí desde las doce. Pidió el almuerzo a la ventanilla, a los que esperan les dice que sigan... y lo que venía a comprar, lo pidió en línea, a la tienda que tiene enfrente.
- Después: `date-mistakes-the-valet/call_in` · h2: Nos escribe Nahuel, de Quilmes: le tiró las llaves a un tipo de chaleco para impresionar a su cita. El tipo las agarró, dijo «gracias, rey» y se fue manejando. No había valet en ese lugar. Era una parrilla de barrio. [pause] Y la piba, fascinada: «Qué generoso, regalaste el auto». Nahuel no se anima a decirle la verdad. Van cuatro citas en colectivo y ella cree que es millonario con conciencia.

**`39DF5T`**

- Antes: `airport-security/hot_take` · h2: El que pasa la seguridad del aeropuerto sin olvidarse nada merece medalla olímpica. / h1: Cuélgamela. El martes la pasé perfecto. / h2: A ver. ¿Cinturón? / h1: Afuera antes de que lo pidieran. / h2: ¿Computadora aparte? ¿Botella vacía? / h1: To'. Salí como un profesional, con los tenis puestos y la frente en alto. / h2: Qué capo. ¿Y la mochila? / h1: [pause] ¿Qué mochila?
- Después: `gym-spotter-misread/hot_take` · h2: Sostengo que en el gimnasio todo grito del que te asiste es amor. / h1: A mí me gritaron «¡quítate, animal!». / h2: Apodo cariñoso. / h1: Se me venía la barra encima. / h2: Te estaba cuidando, che. / h1: Era el de la máquina de al lado. Yo le senté en la toalla. / h2: ¿Y qué entendiste? / h1: «Quédate, animal». Y me quedé, flexionando. / h2: ¿Cómo terminó? / h1: Me levantó él a mí. Tres series. Nunca me había sentido tan liviano.

**`NBGEYB`**

- Antes: `self-checkout/mock_news` · h3: Reportan desde un supermercado de Carolina: la caja automática lleva tres horas gritando «objeto inesperado en el área de empaque». / h1: El gerente le quitó la bolsa, la balanza y hasta la lamparita. / h3: Sigue gritando. / h1: Llamaron a un técnico y lo declaró inesperado a él también. / h3: Fuentes confirman que ya acusó a una señora, a un bebé y a una piña. / h1: La piña sí se veía rara. / h3: Los clientes salen en puntitas, sin comprar, pa' que no los señale. / h1: Balance del día: cero robos y cero ventas. La gerencia la está evaluando pa' supervisora.
- Después: `high-at-self-checkout/roast` · h3: Cuenta lo de la farmacia, que llegaste con los ojos como dos guindas. / h1: Fui por chicles. / h3: Escaneaste un pote de crema pa' hemorroides cuatro veces porque te gustó el pitido. / h1: Tenía buen tono. / h3: Se prendió la lucecita y vino la empleada. / h1: A felicitarme. / h3: A preguntarte si el caso era tan grave. / h1: ¿Y qué dije? / h3: Que era pa' un amigo, y gritaste mi nombre completo. / h1: Te lo llevé envuelto. De nada.

**`4TF0R4`**

- Antes: `sudden-downpour/would_you_rather` · h2: Se largó el aguacero. Elegí: una bolsa en la cabeza o dos en los pies. / h1: En los pies. Los tenis primero. / h2: ¿Y el peinado? / h1: El pelo se seca. El tenis queda traumatizado. / h2: O sea que vas a tu cita caminando como pingüino. / h1: Un pingüino con tenis impecables. / h2: Y haciendo fru-fru en cada paso. La piba te va a preguntar por las bolsas. / h1: Pues escojo una tercera: que me carguen hasta la puerta. / h2: Joya. ¿Y quién? / h1: Tú. Y las bolsas te las pones tú.
- Después: `street-food-after-la-placita/would_you_rather` · h2: Salís de La Placita muerto de hambre. ¿Elegís un perro caliente con todo, o tu dignidad? / h1: Con to'. La dignidad no trae papitas. / h2: Con todo es con piña, maíz y salsa rosa chorreando hasta el codo. / h1: Dámelo doble. / h2: Y justo pasa la piba que venías persiguiendo toda la noche. / h1: La saludo con la boca llena. / h2: Le escupís un grano de maíz en el escote. / h1: Y se lo quito con respeto. / h2: ¿Y ella? / h1: [pause] Me quitó el perro caliente, me dio un beso y se fue con el perro.

**`Y7AQH8`**

- Antes: `family-group-chat/confession` · h1: Voy a decir la verdad: yo fabrico las imágenes de «buenos días» con rosas que brillan. Paquete Rocío: veinte flores, un gatito con lazo y una taza que echa corazones. Empecé pa' reírme del chat de la familia. Me levanto a las cinco, escojo la rosa según el ánimo y le doy a enviar con el corazón en la boca. Si a las seis nadie contestó «bendecido lunes», no desayuno.
- Después: `date-at-the-usual-bar/fake_ad` · h1: «¿Lo mismo que con la del jueves?». Si tu bartender dijo eso con tu cita al lado, necesitas Bar Sin Memoria: le ponemos al tipo una cara de que te ve por primera vez. Yo lo contraté. Ni me saludó. Me cobró entrada, me sentó junto al baño y a mi cita le dio un trago con su número. El sábado ella volvió por él. Y él, sin memoria ninguna, le preguntó qué me había visto.

**`MM1QVC`**

- Antes: `elevator-small-talk/nostalgia` · h3: Extraño cuando una apretaba to' los pisos del ascensor justo antes de bajarse. / h1: Y dejaba al próximo con quince paradas de regalo. / h3: Quince puertas abriendo y cerrando. Qué maldad más inocente. / h1: Yo era el próximo. Y la pasaba brutal. / h3: ¿Disfrutabas eso? / h1: Quince paradas con un vecino atrapado. Eso es audiencia. / h3: Ay, bendito. Dime que ya lo superaste. / h1: Por eso los aprieto yo, me acomodo en la esquina y arranco: «Qué calor, ¿verdad? Tranquilo, que tenemos tiempo».
- Después: `breakup-streaming-profiles/nostalgia` · h3: Antes, cuando cortabas, devolvías un abrigo y se acababa. / h1: Ahora tienes que hacer custodia de contraseñas. / h3: Yo extraño tirar una caja con sus cosas por el balcón. / h1: Yo recibí esa caja. En la cabeza. / h3: Tenía cariño. / h1: Tenía una plancha. / h3: Y ahora tú sigues viendo series en el perfil de tu ex de dos mil diecinueve. / h1: Ella no ha cambiado la clave. / h3: Porque ella se casó y la usa el marido. / h1: Con razón me sale pura pesca. Y ya me tiene enganchado.

**`WDDJJE`**

- Antes: `neighbor-renovation-sunday/ranking` · h3: Ranking de crueldades del vecino que remodela el domingo a las siete. Tercera: el martillo. Es feo, pero tiene ritmo y una puede soñar que es dembow. Segunda: el taladro, que entra por la almohada y sale por las muelas. Y la primera, la más sucia: que pare. Diez minutitos de silencio. Una se confía, abraza la sábana, empieza un sueño bonito… y prende la sierra.
- Después: `roommate-sounds-on-record/ranking` · h3: Ranking de ruidos de roommate que he grabado sin querer. Tercero: cantando Shakira en el inodoro, con coreografía. Segundo: negociando con su propia entrepierna antes de una cita. Y primero: gimiendo mi nombre. Mi gente, me paralicé, le subí al audio y era él peleando con un frasco de pepinillos que bautizó como yo. Dice que ninguno de los dos se deja abrir.

**`FA4FRK`**

- Antes: `mall-parking-spot/confession` · h2: Lo reconozco: cuando consigo lugar en la puerta del shopping, no entro. Prendo la reversa, un auto pone la señal, se ilusiona... y la apago. Lo hice tres horas, con una actuación bárbara: miraba el espejo, acomodaba el asiento, suspiraba. Se juntaron seis esperando. Uno aplaudió. Cerró el shopping, me fui sin las medias que iba a comprar, y mañana vuelvo con función doble.
- Después: `debt-reminder-with-emoji/confession` · h2: Me toca blanquear: debo plata y contesto cada cobro con un corazón. Tres meses así. El flaco me escribía «pagame», y yo, corazoncito. «Hablo en serio», corazón con fueguito. La semana pasada me puso «yo también, hace rato», y ahora estamos saliendo. [pause] La deuda sigue igual, pero cada vez que la menciona le digo que está arruinando la magia.

**`4A6RZE`**

- Antes: `airport-security/fake_ad` · h3: ¿Te toca quitarte los zapatos en seguridad y la media tiene ventana? Llegó Pie Presentable: te entregan un par nuevo en plena fila. Lo pedí de apuro. Llegaron unas medias de hombre, talla cuarenta y seis, con campanitas. Pasé arrastrando, sonando, con el perro del aeropuerto fascinado detrás. Ya embarcamos juntos. Él pidió ventana.
- Después: `washed-hand-stamp/confession` · h3: Confieso: salí de la disco, me dormí con la mano en la cara y amanecí con el sello en la mejilla. Así fui a trabajar. Mi jefa lo miró, lo leyó al revés y me dijo, bajito: «Yo también estuve». Enseñó el cuello. Mismo sello. [pause] No hablamos del tema, pero desde ese lunes me aprueba to' los viernes libres y yo no pregunto quién le puso la cara ahí.

**`2EF4RQ`**

- Antes: `moving-day-friend/nostalgia` · h1: Antes uno ayudaba a mudarse por una pizza y un refresco de dos litros. Qué época. / h3: Qué época pa' ti. Yo cargué tu nevera por la escalera. / h1: Vinieron ocho. Se sentaban en las cajas, cantaban, subían de a poquito. / h3: Habla claro. Éramos ocho en la foto y solo dos cargando. / h1: Porque seis creyeron que era un cumpleaños. / h3: ¿Y por qué iban a creer eso? / h1: [pause] Porque la invitación tenía globitos y decía «traigan regalo, y ropa cómoda».
- Después: `birthday-table-deposit/nostalgia` · h1: A los veintiuno pagué mi primer depósito de mesa. Me sentí Don Omar. / h3: Te sentaron al lado de la máquina de hielo. / h1: Era VIP con ventilación. / h3: Y la botella llegó con bengalas. / h1: La mejor noche de mi vida. / h3: Las bengalas prendieron el mantel. / h1: Fue un efecto. / h3: Y el depósito se fue en el mantel, el extintor y la ceja del cumpleañero. / h1: El cumpleañero era yo. / h3: [pause] Por eso en las fotos de esa época sales sorprendido de un solo lado.

**`1QWCMK`**

- Antes: `flat-pack-furniture/ranking` · h2: Lo que sobra al armar un mueble. Tercero: un tornillito simpático. / h3: Normal. Se guarda en un potecito eterno. / h2: Segundo: una tabla larga, muy importante, que nadie sabe dónde iba. / h3: Eso ya preocupa. ¿Y el primero? / h2: Yo. Me quedé adentro del ropero. / h3: [laughs] ¿Cómo que adentro? ¿Y cuánto llevas ahí? / h2: Te estoy hablando desde acá, con las instrucciones en la oscuridad.
- Después: `birthday-table-deposit/ranking` · h2: Ranking de excusas para no poner el depósito. Tercera: «te lo paso el lunes». / h3: Clásica. El lunes no existe. / h2: Segunda: «yo no voy a tomar». / h3: Y después se bebe hasta el florero. / h2: Primera: «ya puse mi presencia, que es el regalo». / h3: Esa te la oí a ti. / h2: Y funcionó. / h3: Te pusimos de adorno en el centro de la mesa. / h2: Me re bancaron. / h3: [pause] Con una bengala en cada mano hasta que juntaste los treinta pesos en propinas.

**`W5CCXK`**

- Antes: `new-password-rules/call_in` · h2: Línea abierta, che. Un pibe atrapado desde el jueves en la pantalla de «cree una contraseña». / h1: ¿Qué le pide ahora? / h2: Una mayúscula, un número, un símbolo y que no se parezca a las diez anteriores. / h1: Dile que ponga «incorrecta». Así, cuando la olvide, la máquina se la recuerda. / h2: Genio. La probó recién. / h1: ¿Y entró? / h2: Le salió: «Su contraseña es incorrecta. Elija otra».
- Después: `finish-line-cramp/mock_news` · h2: Último momento desde Cupey: un pibe quedó acalambrado en pleno final. / h1: ¿En qué posición lo encontraron? / h2: Una pata en el espaldar, la otra pidiendo auxilio. / h1: ¿Y la pareja? / h2: Declara que ella iba en lo mejor y no pensaba frenar por una pantorrilla. / h1: Profesionalismo. / h2: Le estiraba la pierna con una mano y seguía en lo suyo. / h1: ¿El herido tiene algo que decir? / h2: Que gritó «¡ay, ay, ay!» y ella lo tomó como crítica positiva. / h1: Cinco estrellas y muletas.

### food_travel (18)

**`EMXX59`**

- Antes: `chopsticks-first-time/hot_take` · h2: Opinión firme: pedir tenedor en un sushi es rendirse. Anoche estuve cuarenta minutos peleando con un solo roll. El mozo me trajo palitos con gomita, de los de nene, y los rechacé con la frente bien alta. Esperé que se diera vuelta, me lo comí con la mano y volví a poner cara de palitos. Si el mozo no lo vio, yo sé usar palitos.
- Después: `confession-fake-alarm/confession` · h2: Me confieso: le pedí a un amigo que me llamara en la cita con la excusa de que se inundaba mi casa. La cita iba tan bien que cuando sonó el celular dije «dejá que se inunde». Mi amigo, que es re metódico, fue igual, entró y abrió la canilla para que no quedara de mentiroso. [pause] Tengo el sillón flotando, la piba se mudó conmigo y él quiere que le pague el servicio.

**`NGBEKC`**

- Antes: `rental-house-rules/hot_take` · h2: Las casas de alquiler en la playa tienen más reglas que el colegio. Sacá la basura, lavá las sábanas, regá la mata, saludá a la iguana. Y arriba te cobran limpieza. Este finde barrí, trapeé y le pinté una pared al dueño pa' que no me cobrara nada. [pause] Me cobró la pintura. Y agregó una regla nueva: «El huésped argentino termina la segunda mano».
- Después: `fake-rental-viewing/hot_take` · h2: Opinión firme: el que cobra por mostrarte un departamento que no existe es un artista. Te vende vista al mar, balcón y portero, desde la vereda de una panadería. Yo pagué treinta mil pesos por uno así, y mientras el tipo me describía la cocina, la vi. Entendés, la vi. Pedí mármol. Me cobró extra por el mármol imaginario. Y lo pagué, porque ya le había puesto cortinas.

**`V75155`**

- Antes: `hotel-minibar/call_in` · h2: ¿Le tenés pánico al minibar del hotel? Llegó Patovica de Heladerita: se sienta encima y no te deja tocar nada. / h1: Llama Yadira, de Naguabo, que lo contrató en Orlando. / h2: ¿Cómo le fue? / h1: Durmió tranquila. No tocó ni un maní. / h2: Joya. Producto impecable. / h1: Al otro día el sensor marcó que el señor pesa lo mismo que toa la mercancía. Le cobraron el minibar completo. / h2: Pará. ¿Y lo pagó? / h1: [pause] Lo pagó y se llevó al señor. Ahora lo tiene sentado encima de la nevera en Naguabo.
- Después: `high-at-self-checkout/fake_ad` · h2: ¿Vas arrebatado a hacer las compras? Probá Escolta de Pasillo. / h1: Llama Yadira, que ya lo contrató. / h2: Che, Yadira, ¿qué tal salió? / h1: Dice que el escolta le quitó dieciocho bolsas de papitas. / h2: Buen trabajo. / h1: Y la sacó del pasillo de helados cuando se acostó a abrazar uno. / h2: Re profesional. / h1: El problema fue en la caja. / h2: ¿La caja automática? / h1: [pause] El escolta escaneó a Yadira por error. Salió como pechuga en oferta y se la llevó un señor.

**`9823SR`**

- Antes: `breakfast-debates/fake_ad` · h3: Llama Nicole, de Guaynabo. Compró el Árbitro de Desayuno, un aparatito que decide si va primero el cereal o la leche. / h2: El cereal. No hace falta aparato. / h3: El aparato dijo leche. / h2: Está roto. / h3: Eso gritó el marido. El aparato le sacó tarjeta amarilla. / h2: Re parcial. ¿Hay forma de convencerlo? / h3: Letra pequeña: el árbitro le da la razón al que haga los pancakes. / h2: ¿Y los hizo el marido? / h3: Los está haciendo ahora, descalzo, a las nueve de la noche, pa' que le quiten la tarjeta.
- Después: `gummy-at-board-game-night/call_in` · h3: Llama Alondra, de Gurabo: noche de dominó y gomitas. Su abuelo se comió la bolsa creyendo que eran para la tos. / h2: No. ¿Cómo está? / h3: Ganando. / h2: ¿Ganando? / h3: Lleva once partidas, dice que ve las fichas por detrás. / h2: Re peligroso ese señor. / h3: Ya les quitó la renta, el carro y los tenis a dos nietos. / h2: ¿Y qué quiere Alondra? / h3: Saber cuánto dura el efecto. / h2: Unas horas. / h3: [pause] Dice el abuelo que mandes la dirección de la tienda, que mañana hay torneo.

**`E8R990`**

- Antes: `chopsticks-first-time/mock_news` · h1: ¿Te da pena pedir tenedor en un japonés? Llegó Palillo Secreto: parecen palillos, aprietas un botón y sale tenedor. Noticia de última hora: el argentino lo estrenó en Condado y quiso lucirse comiendo con una mano. Apretó el botón equivocado, salió un sacacorchos, y ahora en el restaurante lo creen experto en vinos. Ya le dieron delantal y turno de sábado.
- Después: `gummy-at-board-game-night/fake_ad` · h1: ¿La noche de juegos pierde sentido cuando las gomitas pegan? Llegó Árbitro Sobrio: un señor que se sienta en la mesa y repite las reglas sin juzgar. Lo llevé el sábado. Explicó el juego once veces, un santo. A la doce se comió una gomita creyendo que era un dulce. Ahora está bajo la mesa abraza'o al dado y nos cobra horas extra en billetitos. El banquero, bien ido, le pagó doble.

**`FNTXSV`**

- Antes: `airport-food-prices/nostalgia` · h1: De chamaquito, pa' ir a Orlando, en casa metían pernil en aluminio en el bulto. To' el avión olía a Navidad y yo me tapaba la cara. Ayer pagué diecinueve pesos por un sándwich frío en el aeropuerto. Lo miré, lo envolví en aluminio, lo metí en el bulto y me paseé por la fila oliéndolo. No huele a na'. Estoy reclamando reembolso por falta de infancia.
- Después: `employee-discount-paycheck/mock_news` · h1: Informamos desde Plaza Las Américas: empleado de tienda de gorras cobra su quincena en gorras. El joven alega que el descuento era demasiado bueno. Su casero declara que no acepta viseras. La novia asegura que ya van dos veces que él se deja una puesta en plena intimidad, con la etiqueta, pa' devolverla. [pause] Gerencia confirma que no admite el cambio. Está sudada.

**`5ZB7TJ`**

- Antes: `rental-house-rules/mock_news` · h1: Última hora desde Rincón: una familia alquiló casa de playa por un finde y el reglamento tiene noventa y dos páginas. Regla seis: la toalla blanca se mira, no se toca. Regla cuarenta: si el coquí canta, usted contesta. Llevan desde el viernes leyendo en el balcón. Hoy les toca entregar. Dicen que la casa se ve preciosa por la ventana y que adentro debe estar brutal.
- Después: `roommate-airbnb-overlap/mock_news` · h1: Flash desde Río Piedras: roommate alquila el apartamento completo, incluyendo a la persona que estaba durmiendo. El anuncio decía «ambiente auténtico con boricua incluido». Los huéspedes, tres alemanes, le toman fotos y le piden que diga «wepa». El afectado alega que no le consultaron. Alega, además, que le dejaron propina. Al cierre estaba en pantaloncillos, cobrando el selfi a cinco.

**`WZTW4H`**

- Antes: `hotel-minibar/ranking` · h3: Ranking de miedos de hotel. Tercero: que la llave no abra. Segundo: la toalla en forma de cisne, que no sé si se usa o se alimenta. Y primero: la neverita con sensor. Levanté unas almendras pa' ver el precio y cayó el cargo. Las puse. Otro cargo. Les pedí perdón, las acomodé bonito. Salí del hotel debiendo catorce bolsas y con un hambre que no te cuento.
- Después: `walk-of-shame-dog-disguise/confession` · h3: Confieso: pa' disimular la vuelta a casa, le cogí el perro a un muchacho sin avisarle. Iba yo en tacones, con la pantalla del celular rota y un gran danés que pesa más que mi dignidad. Me arrastró por to' Miramar, delante de mi ex, mi dentista y la fila del brunch. [pause] El muchacho me puso denuncia por robo. La retiró cuando le ofrecí devolverle el perro el sábado en la noche, con desayuno.

**`QW7MWQ`**

- Antes: `dish-nobody-eats/fake_ad` · h2: ¿Tu familia deja intacta la ensalada de coditos? Presentamos el Comensal Fantasma, una cuchara que deja huella para que parezca que gustó. / h1: La estrené en casa de titi. / h2: Incluye grabación de «mmm, qué cosa». / h1: Puse la grabación en repetición. / h2: ¿Y se sintió feliz la señora? / h1: Felicísima. Lloró de la emoción. / h2: Joya. Cliente satisfecho. / h1: [pause] Este año hizo tres bandejas y nos puso nombre en cada una.
- Después: `bedroom-shuffle-betrayal/roast` · h2: Boricua, tu lista para la cama se llama «bellaqueo premium». / h1: Curada con amor. / h2: La segunda canción es la narración de un juego de los Cangrejeros. / h1: Se coló. / h2: La quinta, una clase de inglés. «Repeat after me». / h1: Ella repitió. / h2: La octava sos vos, grabado, diciéndote que sos un tigre. / h1: Afirmaciones. / h2: ¿Y la piba qué hizo? / h1: Rugió. Y luego me pidió que le pase la octava, que ella también quiere sentirse así.

**`7C1582`**

- Antes: `gas-station-stop/nostalgia` · h3: Pa' mí la parada en la gasolinera era un parque de diversiones. De chiquita me daban un peso y yo cuarenta minutos frente a los dulces, sufriendo, pa' escoger siempre el mismo chicle. Ayer paré en el mismo sitio, adulta, con tarjeta y to'. Cuarenta y cinco minutos, fila detrás, el argentino pegado al pito del carro. Y salí con el chicle. Que conste: ahora fue una decisión madura.
- Después: `condoms-in-the-corner-shop/nostalgia` · h3: A los veintiuno, comprar condones en el colmado era una misión. Una pedía pan, leche, una vela, pilas, y al final, bajitico, «y eso». Don Cheo gritaba hacia atrás: «¡Mami, de qué talla es eso!». Salía la doña con el delantal a opinar. Todavía paso por ahí y ella me pregunta si me funcionaron. Del dos mil veinte pa' acá. Le doy el reporte porque me fía.

**`TA9CTE`**

- Antes: `airport-food-prices/would_you_rather` · h1: En el aeropuerto me tocó escoger: agua de siete pesos o la fuente de chorrito triste. La fuente, obvio. Aprieto y el chorrito sube medio centímetro. Pa' beber hay que besarla. Veinte minutos besando metal, con fila detrás. Una señora me tomó foto. Un nene preguntó si era mi novia. Perdí el vuelo y ahora la fuente y yo tenemos que hablar.
- Después: `street-food-after-la-placita/confession` · h1: Hablo claro: saliendo de La Placita me enamoré de una señora que vendía alcapurrias. Le dije cosas lindísimas, le canté de Tito El Bambino y le propuse vivir juntos entre el aceite. Ella me miró, me puso la servilleta en el pecho y me cobró la alcapurria. Dos veces. Pagué dos veces, broder. Volví al otro día sobrio, a aclarar las cosas. Estaba todavía más linda y me cobró tres.

**`D9BNKR`**

- Antes: `all-inclusive-buffet/nostalgia` · h1: De chamaquito fui a un todo incluido en Rincón. La pulsera no me la quité en to' el año. / h2: ¿Para qué, loco? Si ya te habías ido. / h1: Pa' que la gente supiera que yo era de comida ilimitada. / h2: ¿Y alguien se lo creyó? / h1: Todavía me la pongo. Ayer fui a la panadería y levanté la muñeca bien orgulloso. / h2: ¿Y te dieron algo? / h1: Un señor pensó que me había escapado del hospital y me llevó de vuelta. [pause] Comí gelatina brutal.
- Después: `washed-hand-stamp/nostalgia` · h1: Me acuerdo de lamer el sello de un pana pa' pasármelo a la mano y entrar gratis. / h2: Qué asco, boricua. ¿Funcionaba? / h1: Salía al revés, pero de noche nadie lee. / h2: ¿Y el pana? / h1: Sudado, mano salada, sabor a ron y llavero. / h2: ¿Cuántos fines? / h1: Un verano entero. El pana ya me la ofrecía solo. / h2: Pará, eso ya es una relación. / h1: Me escribió ayer. Que abrieron una disco nueva y que él tiene la mano lista.

**`W3DC8T`**

- Antes: `gas-station-stop/would_you_rather` · h2: «¡Señor, lleva cuarenta minutos mirando las papitas!». Si te gritan eso, ¿qué preferís: seguir sufriendo o llamar a Pana Express? / h3: Pana Express entra corriendo, agarra tres bolsas sin mirar y te saca cargado hasta el carro. / h2: Lo probé. Me sacó con pistachos. / h3: ¿Y te gustaron? / h2: Odio los pistachos. Pero qué libertad, che. Cero decisiones, cero angustia, kilómetros por delante. / h3: Mira qué maduro. Te felicito. / h2: [pause] Pegá la vuelta. Había unas de limón y no las estoy superando.
- Después: `weed-smell-at-open-house/fake_ad` · h2: Si vas a mostrar tu departamento y huele a faso hasta en el timbre, llegó Incienso Inocente. / h3: ¿Huele a qué? / h2: A abuelita horneando galletas. / h3: Suena bien. / h2: Lo usé. Los visitantes entraron y pidieron galletas. / h3: ¿Tenías? / h2: De las especiales, en la mesa. / h3: No me digas que se las comieron. / h2: Los tres. Y el corredor. / h3: ¿Y alquilaron? / h2: Llevan dos días adentro mirando el techo y no quieren firmar por no moverse.

**`VA7NWD`**

- Antes: `chopsticks-first-time/ranking` · h2: Instituto Pinza Fina: tres niveles para no volver a pedir tenedor. / h1: Uno, el rollito. Dos, un granito de arroz solito. / h2: Tres, el examen final: gelatina en movimiento. / h1: Yo me gradué con honores, y lo digo con humildad. / h2: Se le subió el diploma a la cabeza, che. / h1: Ahora to' con palitos. El mofongo, las llaves, el control de la tele. / h2: ¿Y la sopa del mediodía? / h1: Ahí está, progresando. / h2: Son las seis de la tarde. / h1: [sighs] Está fría, broder. Pero con una elegancia que no te explico.
- Después: `bedroom-smart-watch/fake_ad` · h2: ¿Tu reloj inteligente te felicita en el momento menos indicado? / h1: Llega Pulsera Discreta: reemplaza el «¡meta alcanzada!» por un aplauso suave. / h2: La usé el viernes. / h1: ¿Cuántos aplausos? / h2: Ninguno. Hubo silencio. / h1: Eso es que no llegaste a la meta. / h2: La pulsera pidió disculpas en mi nombre. / h1: Ay, bendito. ¿Y ella? / h2: Ella tenía su propio reloj. Sonaba como cancha llena. / h1: ¿En plena acción? / h2: [pause] No. Cuando yo me dormí, loco. Metas alcanzadas, tres seguidas.

**`DKA5YC`**

- Antes: `rental-house-rules/ranking` · h1: Reglas de casa alquilada que me han hecho temblar. Tercera: «Prohibido freír pescado». / h2: Cruel, pero se entiende. / h1: Segunda: «No mover el cuadro del delfín». / h2: El delfín manda. ¿Y la primera? / h1: «Al salir, deje la casa más feliz de como la encontró». / h2: ¿Y qué hiciste, boricua? / h1: Le dejé un chiste buenísimo pegado en la nevera. / h2: ¿Te puso cinco estrellas? / h1: Me cobró limpieza profunda por el chiste.
- Después: `roommate-airbnb-overlap/would_you_rather` · h1: Escoge: tu roommate alquila tu cama a una pareja en luna de miel, o a un grupo de despedida de soltero. / h2: La pareja. Son dos. / h1: Dos que no paran. / h2: ¿Y la despedida? / h1: Doce, un muñeco inflable y una máquina de espuma. / h2: La despedida, loco. Por lo menos me invitan. / h1: Te invitan a limpiar. / h2: ¿El muñeco lo limpio también? / h1: Ese se queda a vivir. Ya firmó. / h2: ¿Paga la renta? Porque el otro roommate sos vos y debés tres meses.

**`B5Y3Y8`**

- Antes: `photographing-every-plate/nostalgia` · h3: ¿Tú te acuerdas de retratar la comida con rollo? La foto salía una semana después. / h2: Y la mitad era el dedo del que la sacó. / h3: Una pensaba bien antes de gastar una en un flan. / h2: Yo revelé un rollo viejo ayer. Apareció la pizza de mi cumpleaños de ocho. / h3: Ay, qué lindo recuerdo. / h2: Me dio tanta hambre que le mandé la foto a la pizzería: «Quiero esta». / h3: ¿Y qué te llegó? / h2: El repartidor, con el dedo adelante, preguntando si así estaba bien.
- Después: `bedroom-shuffle-betrayal/nostalgia` · h3: ¿Te acuerdas de poner un CD quemado pa' ponerse romántico? / h2: Con marcador: «pa' la noche, volumen tres». / h3: Y en la pista siete siempre había una sorpresa. / h2: El mío tenía el opening de Dragon Ball. / h3: Ay, no. ¿En qué momento entró? / h2: En el mejor. La piba gritó «¡cha-la, head-cha-la!». / h3: ¿Y pararon? / h2: Cantamos los dos, en bolas, con el puño arriba. / h3: Eso no es una traición. Eso es pa' casarse.

**`30S1YT`**

- Antes: `breakfast-debates/nostalgia` · h1: ¿Extrañas el cereal de sábado frente a los muñequitos? Llegó Sábado Retro: pijama, plato hondo y tele cuadrada. / h3: Con la cajita pa' leerle la parte de atrás veinte veces. / h1: Y el juguete en el fondo, que hay que meter la mano completa. / h3: Yo lo contraté. La mano, hasta el codo, sin pena. / h1: ¿Qué te salió? / h3: Un papelito. / h1: ¿Premio? / h3: La factura. A mi nombre, mi vida, con interés desde el dos mil tres.
- Después: `edible-movie-plot/fake_ad` · h1: ¿Comiste gomita y ahora crees que la película te está hablando a ti? / h3: Presentamos Subtítulos de Rescate: abajo de la pantalla dice «no eres tú, es el actor». / h1: Lo probé. El actor dijo «sé lo que hiciste». / h3: ¿Y el subtítulo? / h1: «No eres tú, es el actor». / h3: ¿Te calmaste? / h1: Hasta que añadió: «Pero lo del jueves sí fuiste tú». / h3: Ay, no. ¿Qué pasó el jueves? / h1: [excited] ¡Yo qué sé! / h3: [pause] Los subtítulos premium los escribe tu ex, mi amor. Revisa la letra pequeña.

**`29R7XP`**

- Antes: `all-inclusive-buffet/would_you_rather` · h2: Elegí en el todo incluido: cinco platos chiquitos o uno solo, pero gigante. / h1: Cinco. Uno en cada mano, dos en los antebrazos y el quinto en la cabeza. / h2: ¿Y la bebida? / h1: La amarro a la pulsera. / h2: ¿Cómo caminás así? / h1: Despacito, haciendo equilibrio, saludando con las cejas. / h2: Re circense. / h1: El hotel me vio y me puso en el show de las nueve. / h2: ¿Ya cobrás? / h1: Me pagan en postres. Tengo que equilibrarlos también.
- Después: `drunk-tab-mystery/would_you_rather` · h2: Elegí: la cuenta del bar dice cien tequilas, o dice una sola cosa: «pony». / h1: Los tequilas. Eso tiene explicación. / h2: La explicación es que invitaste a todo el local. / h1: ¿Y el pony cuánto? / h2: Dos horas de alquiler. / h1: Está barato. / h2: ¿Elegís el pony? / h1: Quiero saber si lo monté. / h2: El video muestra al pony llevándote a casa de tu ex. / h1: [pause] Ese animal sabe cosas. Págale la propina antes de que hable.

### hypothetical (25)

**`Q5E816`**

- Antes: `born-in-another-decade/call_in` · h3: Audio de Wilnelia, de Caguas. Dice que nació en la década equivocada, que lo de ella eran los ochenta: casete, maquinitas y teléfono con cordón. / h1: La apoyo. Antes tú llamabas a una casa y te contestaba el papá. Eso formaba carácter. / h3: Ella quiere sentarse al lado del radio, con el dedo puesto en «grabar», esperando su canción. / h1: Tres horas ahí. Y cuando por fin sale, el locutor hablando encima. Pura cultura. / h3: Y se despide: «Porfa, avísenme por WhatsApp a qué hora la van a poner, que yo no estoy pa' esperar».
- Después: `reggaeton-song-and-the-ex/call_in` · h3: Audio de Wilnelia, de Caguas: estaba perreando y sonó la canción que le dedicó el ex. Él apareció al lado, con el novio nuevo de ella. / h1: ¿Cómo que con? / h3: Son panas del gimnasio. / h1: Eso es una emboscada. / h3: Los dos la querían bailar. Wilnelia propuso un turno cada coro. / h1: Justo. / h3: En el segundo coro ya estaban bailando ellos. / h1: ¿Juntitos? / h3: Pegaditos, y ella aguantando las carteras. / h1: Wilnelia, esa canción ya no es tuya. Pide regalías y vete pa' casa.

**`HFTXZ7`**

- Antes: `mars-colony-jobs/nostalgia` · h1: ¿Extrañas cuando en tu calle se conocía to' el mundo? Llegó Marte Marquesina. Una colonia pa' tres: el argentino cuida el agua, ella manda y yo pongo la música. Sin señal, sin tapón, sin vecinos, y una silla plástica por persona, como donde abuela. [pause] Hasta que tocan la puerta. Es doña Luisa, la de la esquina, que se pagó el cohete pa' saber quién más se había mudado.
- Después: `landlord-showing-during-breakup/fake_ad` · h1: Estás terminando con tu pareja y el casero llega con inquilinos. Llegó Pelea Amueblada: un actor con corbata convierte tus gritos en recorrido. «¡Y noten cómo resuena la sala!», «¡el clóset aguanta portazos!». Yo lo contraté. La pareja visitante quedó enamorada, firmó el mismo día y el casero me subió la renta por «ambiente dramático». Ahora vienen los viernes a vernos pelear.

**`TW0B4Q`**

- Antes: `animal-sidekick/mock_news` · h3: Reporte animal desde la cabina: ya cada cual tiene compañero. El boricua pidió una cotorra, que repite todo el día «una canción más y me voy». El argentino adoptó un mapache que le registra la mochila. Yo escogí una gata que juzga en silencio. Testigos aseguran que anoche los tres se reunieron. [pause] La cotorra ya confesó: vienen por el control de la música.
- Después: `weed-smell-at-open-house/confession` · h3: Confieso: fumé antes de mostrar el apartamento de mi tía. Pa' tapar el olor prendí cinco velas de vainilla, rocié perfume y freí ajo. Llegó una pareja y dijo que olía a heladería italiana quemada. Les dio un hambre brutal. Terminamos los tres en el piso comiendo galletas con salsa de pizza. Mi tía llegó a las dos horas. La pareja ya no quiere alquilar. Quiere adoptarme.

**`F1CEG9`**

- Antes: `musical-theater-rules/would_you_rather` · h1: Mañana se habla cantando, por ley. ¿Qué prefieres: pelear con tu mamá cantando o pedir en el servicarro cantando? / h3: Depende. ¿Quién pone la pista? / h1: Pista Express, el parlante que te acompaña: balada pa' pedir perdón, salsa pa' reclamar y redoble pa' pedir papitas. / h3: Pues peleo. Con coro y segunda voz. ¿Tú? / h1: El servicarro. Ahí yo me luzco. / h3: Ya te luciste. Anoche le cantaste un bolero al muchacho pa' que te regalara salsa de ajo. / h1: Y me la dio. / h3: Te dio cinco potecitos. Pa' que arrancaras.
- Después: `afterparty-host-goes-to-bed/fake_ad` · h1: ¿Montaste el after y a las dos te quieres acostar? / h3: Llegó Anfitrión Inflable: se parece a ti, brinda solo y no abre el cuarto. / h1: Yo lo estrené el sábado. / h3: Cuéntalo. / h1: Dormí como un angelito. A las ocho salí y el inflable estaba rodeado. / h3: ¿Rodeado de qué? / h1: De gente que lo quería más que a mí. / h3: Ay, qué fuerte. / h1: Mi pana le pidió consejos. Mi crush le dio un beso. / h3: A mí también, mi amor. Besa brutal. Y no ronca.

**`0E7N1E`**

- Antes: `dinosaurs-never-died/ranking` · h3: Si los dinosaurios siguieran vivos, ranking de quién sufre más en el servicarro. Tercero, el T. rex, que con esos bracitos no alcanza la ventanilla. / h2: Segundo, el cuellilargo: pide desde la otra cuadra y no oye el total. / h3: Y primero, el que va atrás en la fila. / h2: Pobre gente. / h3: El sábado hubo uno que se puso a pitarle al T. rex porque tardaba escogiendo salsa. / h2: Un impaciente. / h3: El T. rex se viró con toditos los dientes y tú le pediste disculpas en voseo, en inglés y en señas.
- Después: `ex-keeps-the-spare-key/roast` · h3: El boricua le dio copia de la llave a to' sus ex. / h2: ¿A todas? / h3: Tiene más llaveros en la calle que una ferretería. / h2: ¿Y vos cómo sabés? / h3: El sábado llegaron tres a la vez y se pusieron de acuerdo. / h2: ¿Para matarlo? / h3: Pa' hacer horario. Lunes una, jueves otra. / h2: ¿Y él? / h3: Contento, hasta que vio que le dejaron los viernes pa' limpiar. / h2: Pasame el calendario, que quedó libre el domingo y yo banco un horario.

**`N51QKS`**

- Antes: `cartoon-physics/nostalgia` · h3: Yo me acuerdo del Coyote pintando un túnel en la piedra, y el Correcaminos pasaba pa'l otro lado como si na'. / h2: Y el Coyote iba atrás y se estampaba. De pibe me pareció re injusto. / h3: Es que el que pinta la mentira no la puede usar. / h2: Yo probé. Pinté una puerta en la pared de mi pieza con témpera. / h3: ¿Pa' qué? / h2: Pa' salir sin pasar por el living. / h3: ¿Y pasaste? / h2: Yo no. [pause] Pero de madrugada salió por ahí el Correcaminos, me hizo «bip, bip» en la cara y me vació la heladera.
- Después: `ex-at-the-dog-park/roast` · h3: El argentino vio a su ex en el parque con el nuevo y se puso a hacer lagartijas. / h2: Era mi rutina. / h3: Sin camisa, al lado del bebedero de los perros. / h2: Hidratación cerca. / h3: Un labrador se te montó en la espalda. / h2: Sumaba peso. / h3: Y se puso romántico. / h2: Eso lo editamos. / h3: Tu ex lo grabó completo y el nuevo le puso música de Feid. / h2: ¿Y quedó bien, por lo menos? / h3: El perro, brutal. Ya tiene página. Tú sales de colchón.

**`8YMMT3`**

- Antes: `world-record-attempt/fake_ad` · h1: Atención: acabo de romper el récord mundial de más gorras puestas un jueves, en esta silla, por un hombre de mi nombre. / h2: Ese récord no existe. / h1: Existe desde que le pagué a Récord Casero. Te inventan la categoría a la medida. / h2: A ver la mía. / h1: Argentino que más tiempo habla sin decir «re». / h2: Re fácil. / h1: Dos décimas de segundo. Igual te mandan la copa: es la marca más baja de la historia.
- Después: `weed-smell-at-open-house/would_you_rather` · h1: Escoge: muestras un apartamento que huele a mota, o uno que huele a que alguien acaba de tener sexo. / h2: Mota. Es más fácil de explicar. / h1: Los interesados son dos abuelitos. / h2: Entonces la otra, que ellos no se acuerdan. / h1: La señora olfatea y mira al marido. / h2: Uh. / h1: Preguntan si el cuarto tiene pestillo. / h2: ¿Y vos qué hacés? / h1: Les doy media hora y me voy a comprar hielo. Firmaron por dos años.

**`W60NC5`**

- Antes: `dragon-in-an-apartment/confession` · h2: Confieso: en el monoambiente tengo un Charmander de peluche. / h3: Ay, qué ternura. / h2: Con camita, nombre y una velita atrás, para la cola. / h3: ¿Prendida? / h2: Si no, se siente menos que los otros. / h3: ¿Cuáles otros? ¿Y qué pasó? / h2: Anoche la cortina quedó media chamuscada y vino el casero a preguntar. / h3: ¿Qué le dijiste? / h2: [pause] Que ya está por evolucionar y que con Charizard conviene sacar los muebles.
- Después: `confession-secret-storage-unit/confession` · h2: Confieso: alquilo una baulera para esconder las zapatillas que le juré a mi pareja que no compraba. / h3: ¿Cuántas? / h2: Treinta y ocho pares. / h3: Habla claro, eso es otro apartamento. / h2: Tiene sillón, ventilador y una heladerita. / h3: ¿Tú duermes ahí? / h2: Los martes, cuando digo que voy al estudio. / h3: Pues yo confieso: mi baulera es la de al lado. / h2: Pará. ¿Y los ronquidos que escucho? / h3: No son ronquidos, mi vida. Pero gracias por no tocar nunca.

**`2F0Z5J`**

- Antes: `horse-sized-duck/hot_take` · h3: Opinión: los cien caballitos son facilísimos. Por eso vendo Pastito Portátil: tiras un puñado y hacen fila. / h1: Yo compré dos bolsas. / h3: ¿Y qué tal? / h1: Vinieron los cien. Después vinieron los primos. / h3: Pa’ eso va el modelo familiar, con puentecito pa’ que crucen al patio ajeno. / h1: ¿Y pa’l pato gigante qué tienes? / h3: Una silla, pa’ que te sientes a hablar con él. / h1: ¿Hablando se calma? / h3: No se sabe. Empezó a contar lo del divorcio el martes y no ha soltado al cliente.
- Después: `bouncer-recognizes-work-badge/fake_ad` · h3: ¿El portero de la disco es tu cliente del banco y te quiere devolver el favor? / h1: Antifaz Corporativo: te cubre la cara y te deja puesta la corbata, pa' que no sospeche. / h3: Lo probé. Me tapaba la cara entera. / h1: Perfecto. / h3: La corbata tenía mi nombre del gafete. / h1: Un detallito. / h3: El portero me gritó «¡gerente!» y no me dejó pasar. / h1: ¿Porque le negaste el préstamo? / h3: Dos veces. / h1: [pause] Entonces el antifaz no era el problema. Devuelvan la lista de intereses.

**`P0V43V`**

- Antes: `accent-swap/fake_ad` · h3: Che, ¿querés sonar como tu compañero sin viajar? Probá el parche Acento Prestado. / h1: ¿Y a ti qué te pasó? / h3: Me puse el parche argentino. Mirá cómo muevo las manitos. Re práctico. / h1: Pégame el boricua. / h3: Tú ya eres boricua. / h1: Pues quiero ser boricua doble. / h3: Pará, que no está testeado. / h1: [excited] ¡Acho, wepa, acho, brutal, acho, acho, ach, ach! / h3: Se trabó. Eso no lo cubre la garantía.
- Después: `double-date-breakup/would_you_rather` · h3: Escoge: la pareja de la cita doble rompe en la mesa, o se reconcilia ahí mismo. / h1: Que rompan. Sobran camarones. / h3: Rompen, y ella se pone a llorar en tu hombro. / h1: Soy un caballero. / h3: Tu pareja te está mirando. / h1: Soy un caballero mirando pa'l techo. / h3: Pues la reconciliación: se besan encima del flan. / h1: ¿Del mío? / h3: Del tuyo, con lengua. / h1: [pause] Que rompan to's. Yo me llevo el flan a otra mesa y a mi pareja si cabe.

**`1KRGEQ`**

- Antes: `one-food-forever/roast` · h1: Si ella tuviera que comer una sola cosa pa’ siempre, escoge mantecado. / h3: De parcha. Sin pensarlo. / h2: A la semana estás re harta. / h3: Mira quién habla. Escogiste alfajor y llevas to’ el día mirando mi pizza. / h1: Yo sí escogí bien: bufé. / h2: Un bufé no es una comida. / h1: Es una comida con opciones. / h3: Tú, con bufé y to’, ibas a estar velando el plato del lado. / h1: ¿Y tú piensas terminarte esa pizza?
- Después: `afterparty-host-goes-to-bed/would_you_rather` · h1: Escoge: tu anfitrión se acuesta a las dos, o se queda despierto enseñando fotos de sus vacaciones. / h3: Que se acueste. Yo me hago dueña de la casa. / h2: Las fotos. Capaz hay alguna en bolas. / h1: Son cuatrocientas, todas de pies en la arena. / h2: Igual me quedo. / h3: Mientras tanto yo le uso el jacuzzi. / h1: No tiene jacuzzi. / h3: ¿Y dónde me metí? / h2: En la nevera de playa grande, con las cervezas. / h1: El anfitrión soy yo. Mañana esas cervezas las pagan los dos.

**`V4FFC6`**

- Antes: `celebrity-roommate/mock_news` · h2: Noticia de convivencia: un pibe de Rosario alquiló una pieza con un chef famoso de la tele. / h1: Comida brutal gratis. / h2: El chef le puso nota a su huevo frito. / h1: ¿Cuánto sacó? / h2: Dos. Y lo anunció delante de las visitas. / h1: Qué bochorno. / h2: Fuentes aseguran que el pibe practicó tres meses de madrugada. / h1: ¿Mejoró? / h2: Tanto que ahora él le pone nota al chef. El famoso se mudó con la sartén y sin despedirse.
- Después: `bouncer-recognizes-work-badge/mock_news` · h2: Escándalo en la puerta de un boliche: patovica reconoce a su jefe de oficina en la fila. / h1: ¿Lo dejó pasar? / h2: Le pidió documento tres veces. / h1: Eso es rencor. / h2: Después, aumento de sueldo. / h1: ¿Ahí, en la fila? / h2: Testigos vieron al jefe firmando en la espalda de una piba. / h1: ¿Y la piba? / h2: Pidió su porcentaje. / h1: Fin del boletín. La piba ya es la gerente de los dos.

**`A4RRS1`**

- Antes: `robot-replaces-a-host/call_in` · h3: Kiara, de Lajas, preguntó si un robot podría hacer mi turno. Lo probamos. Primero leyó los mensajes completos, hasta un «jajajaja» letra por letra. Después se puso a coquetear con el microondas de la cabina, que le contestó pitando y prendiendo la lucecita. Kiara, el robot está contentísimo. La que está dolida soy yo, que ese microondas me juró que ese pitido era na' más pa' mí.
- Después: `mutual-friend-on-a-hookup/call_in` · h3: Me escribe Natacha, de Fajardo: su mejor amigo y su levante resultaron conocerse porque comparten barbero. El barbero, que es una tumba abierta, ya les contó a los dos que ella pide que le dejen puestas las medias de rayas. [pause] Natacha, mi vida, el problema no son los panas. Es que ahora hay lista de espera en la barbería pa' oír el próximo capítulo, y tu abuelo cogió turno.

**`YD4P6Z`**

- Antes: `useless-superpower/confession` · h3: Confieso mi superpoder inútil: sé qué canción viene cuando ya empezó. / h2: El mío es peor. Encuentro cualquier cosa perdida, pero justo después de comprar la nueva. / h3: Eso te pasó una vez. / h2: Lo anoté. Cien por ciento de efectividad. Tengo nueve controles remotos. / h3: ¿Y las llaves de tu casa? / h2: Aparecieron ayer. [pause] Diez minutos después de que se fue el cerrajero.
- Después: `two-first-dates-one-venue/roast` · h3: Cuenta lo del jueves, que reservaste dos citas en la misma pizzería. / h2: Fue un error de calendario. / h3: Les dijiste lo mismo a las dos: «Pedí lo que quieras, bombón». / h2: Soy coherente. / h3: Y pediste una pizza mitad y mitad, pa' llevarla de mesa en mesa. / h2: Optimización. / h3: Se te cayó la mitad de ella en la falda de la otra. / h2: ¿Y a vos quién te contó todo? / h3: [pause] Yo era la mesera. Y me debes la propina de dos mesas y el quitamanchas.

**`PSYZT1`**

- Antes: `famous-guest-at-family-dinner/hot_take` · h1: Mi postura: el único invitado famoso que sirve pa' una cena familiar es uno de la NBA. No pa' la foto. Pa' bajar el caldero grande que está arriba del gabinete desde el dos mil doce. Lo reciben, lo miden, le dan un beso, y a la media hora está cambiando bombillas, limpiando el abanico de techo y colgando cortinas. Se fue sin comer, con una lista pa'l sábado.
- Después: `bouncer-recognizes-work-badge/hot_take` · h1: Pa' mí, el portero que te conoce del trabajo debería dejarte entrar gratis y con trago. Es compañerismo. El mío me vio en chancletas, me reconoció del banco y me soltó: «Caballero, con esas fachas no se aprueba na'». Mi propia frase, broder, la de cuando él pidió el préstamo. Me hizo esperar tres horas. Le ofrecí mejorar los intereses y me dejó entrar con una sola chancleta.

**`KCPVQK`**

- Antes: `mars-colony-jobs/ranking` · h1: Repartí los trabajos en Marte, de menos a más peligroso. Tercero, ella, administradora: se queda con las llaves. Segundo, el argentino, agricultor: mira la tierra roja y dice que está perfecta pa' una cancha. Y el puesto de mayor riesgo, el mío: avisarle al argentino que el cohete de regreso va lleno con mis tenis.
- Después: `ex-keeps-the-spare-key/mock_news` · h1: Última hora: la ex de un muchacho de Carolina devolvió la llave y se quedó con la copia, la copia de la copia y el control del portón. El afectado la encontró el martes en su sofá viendo la final de la NBA con su pai. Su pai alega que ella es mejor compañía. El muchacho ofreció cambiar la cerradura. El pai ofreció cambiar de hijo. Seguimos en vivo.

**`HNXPZ4`**

- Antes: `living-in-a-video-game/fake_ad` · h1: Vive una semana dentro de un videojuego, con tutorial incluido. / h3: Yo fui. Un señor en la entrada me repetía lo mismo. / h1: Es el vendedor. Muy atento. / h3: «Bienvenida, viajera». Cuarenta veces. / h1: ¿Le compraste algo? / h3: Una espada y dos pociones. Y salí con la costumbre: ahora entro así a la panadería. / h1: ¿Y la panadera qué hace? / h3: [pause] Me contesta «bienvenida, viajera». Ella fue la semana pasada y todavía no se le quita.
- Después: `confession-bought-own-drink/would_you_rather` · h1: Escoge: te mandas un trago a ti misma y te descubren, o te lo manda tu mai por pena. / h3: Que me descubran. Con la cabeza en alto. / h1: Te descubre el que te gusta. / h3: Le digo que es pa' calentar. / h1: Tu mai te lo manda con servilleta: «Péinate». / h3: ¿Mi mai está en la disco? / h1: En la barra, con un muchacho de veinticinco que le paga a ella. / h3: [excited] ¿Y a ella sí le pagan? / h1: Cuatro tragos. / h3: Pues que me mande uno de esos, pero con número de teléfono.

**`HYSS2X`**

- Antes: `dinosaurs-never-died/call_in` · h3: Me mandó un audio la muchacha del servicarro: tiene un T. rex en la ventanilla desde las diez y no alcanza la bolsa, por los bracitos. Le extendieron la comida con un palo de escoba. No encontraba la cartera y dejó de garantía el carro de atrás. Y ahora no se quiere ir. Abrió la cajita feliz, mi gente, y le salió de juguete un dinosaurio chiquito. Dice que ya está cansado de los estereotipos.
- Después: `two-first-dates-one-venue/call_in` · h3: Tengo en línea a Josniel, de Arecibo: citó a dos muchachas en la misma barra y la reserva lo delató. Corrió a esconderse en el baño de mujeres. Allí estaban las dos, compartiendo lápiz labial. Ahora salen juntas, él es el chofer y las espera en el carro con la calefacción puesta. En Arecibo. Con noventa grados. Josniel, mi amor, prende el aire y arranca.

**`P73909`**

- Antes: `world-record-attempt/hot_take` · h2: Un récord de silencio vale más que cualquier medalla, y hoy rompo uno: el de más tiempo sin decir «re». Cronómetro. Arranco. Vengo bárbaro. Cinco segundos y ni uno. Diez. Lo tengo dominadísimo, che, sumamente tranquilo. Veinte segundos. No me tiembla nada. Treinta. Quiero agradecer a mi gente, porque sin ellos no llegaba. Posta, estoy re emocionado. [sighs] Otra vez de cero.
- Después: `chargeback-for-bottle-service/ranking` · h2: Ranking de excusas para desconocer una botella en el banco. Tres: «me clonaron la tarjeta». Todos la usan, no emociona. Dos: «fue mi gemelo», que hay que bancarla con un gemelo. Y uno, la que usé yo: «Señorita, yo no consumo cosas con bengala». Me mandó la foto: yo con la bengala en la bragueta, haciendo de torta de cumpleaños. [sighs] Pagué la botella y la cremita para la quemadura.

**`YF93SP`**

- Antes: `teleport-to-last-meal/nostalgia` · h3: ¡Atención, nostálgicos! Teletransporte Sobremesa: te comes un antojito y te devuelve al último sitio donde lo probaste. / h2: Yo me comí una galletita de animalitos, de las de la escuela. / h3: Ay, qué ternura. ¿Y dónde caíste? / h2: En un pupitre de segundo grado, con las rodillas en el mentón. / h3: ¿Estaba la maestra? / h2: Igualita. Me miró, ni preguntó nada, y me pidió la tarea. / h3: ¿Se la diste? / h2: No la hice en su momento y no la iba a hacer hoy, che. Quedé castigado hasta las cinco.
- Después: `walk-of-shame-dog-disguise/fake_ad` · h3: Para el regreso de las siete en lentejuelas: Perrito Coartada, se alquila por hora. / h2: ¿Camina rápido? / h3: Camina lento, huele cada poste y tarda lo que tarda una reputación. / h2: Lo alquilé. / h3: ¿Cómo te fue? / h2: Joya hasta el semáforo. / h3: ¿Y qué pasó ahí? / h2: Se sentó frente al boliche de donde venía y empezó a aullar tu nombre. / h3: ¿Mi nombre? / h2: Es que anoche estuviste vos adentro con él, boluda. El perro tiene memoria y poca discreción.

**`PQRY4V`**

- Antes: `invisible-for-a-day/fake_ad` · h2: ¿Soñás con ser invisible para escapar de todos? Te vendemos Modo Fantasma: nadie te ve, nadie te escribe, nadie te pide mudanzas. Yo lo estrené un sábado entero. Paz total, che. Me acosté a las siete, comí parado, no saludé a nadie. A la media hora ya estaba haciendo ruiditos con las ollas, preguntando a los gritos si alguien me había notado la ausencia. Pedí la devolución.
- Después: `pisco-sour-birthday-karaoke/fake_ad` · h2: Cumpleaños en Barranco, tres piscos y tu ex en la sala. No cantes con tu cara: usá Bigote de Gala, el disfraz oficial del karaoke despechado. Lo llevé puesto. Canté «Amiga mía» entera sin que nadie me reconociera. Hasta que el bigote se despegó en el agudo y cayó en el trago de ella. Se lo tomó, loco. Con pelo y todo. Y pidió otro. Ahora no sé si volvimos o la intoxiqué.

**`CDQB5Y`**

- Antes: `horse-sized-duck/mock_news` · h2: Último momento desde la granja: los cien caballitos se rindieron antes de pelear. Vieron venir al boricua con zapatos de charol y exigieron árbitro, descanso, merienda y una rampa pequeña. A esta hora siguen negociando el tema de las sillitas. El pato gigante, que esperaba turno desde la mañana, miró el reloj, agarró sus cosas y se fue, porque mañana madruga.
- Después: `ex-at-the-dog-park/mock_news` · h2: Urgente desde un parque en Palermo: un caniche abandona a su dueño al ver a la ex. El perro cruzó cuarenta metros, ignoró una salchicha y se tiró panza arriba a los pies de ella. El dueño asegura que no le molesta, llorando abrazado a la correa. La nueva pareja de la señora declara que el caniche ya le ocupó su lado de la cama. El dueño pidió que le den la misma atención.

**`ED0BHP`**

- Antes: `one-app-forever/ranking` · h1: [sighs] Una sola aplicación pa' toda la vida. Pensé en la música, en el mapa, en la cámara. Me quedé con la linterna, por práctico. No puedo llamar a nadie, pero encuentro lo que sea. Primera noche, debajo del sofá: un control, dos medias y la factura de la renta que yo daba por perdida. Con fecha. Cambio de aplicación. Dame la de las frutitas, que a esas no les debo na'.
- Después: `mutual-friend-on-a-hookup/confession` · h1: Me toca hablar: tenía un levante secreto, guardada como «Dentista». Un día, en pleno asunto, suenan los dos celulares: mi mejor pana, videollamada grupal. Contesté sin querer. Él nos miró bien y preguntó por qué mi dentista tiene puesta su camiseta de la suerte. Resulta que en el celular de ella, él también sale como «Dentista». Esto ya es una clínica, broder, y yo soy el paciente.

**`B39W8H`**

- Antes: `celebrity-roommate/would_you_rather` · h1: Escoge compañero de apartamento: un cantante de ópera o un gurú de la limpieza de esos de internet. Yo cogí el gurú. Lunes, me dobló las medias. Martes, me dobló las camisas por colores. Miércoles, dobló el sofá, el parlante y la pizza de anoche en tercios. El jueves amanecí en la gaveta, en forma de rollito, con una etiqueta que decía: «¿Este muchacho te da alegría?».
- Después: `hangover-with-a-brunch-shift/nostalgia` · h1: Extraño mi primer brunch de mesero, con resaca de ron y ajustando el delantal en la guagua. Cargaba la bandeja temblando como flan. Una doña pidió tostadas francesas y yo oí «tostadas, Francis», y salí gritando por un tal Francis. Apareció un Francis. Era el esposo de otra. Se sentó con la doña. Todavía salen juntos y yo no he visto ni una propina por Cupido.

**`81MMAE`**

- Antes: `alien-asks-for-one-song/hot_take` · h3: Mi teoría: si un marciano pide una canción de los humanos, no le mandes la mejor. Mándale la que lo haga irse. / h2: Una estrategia re militar. ¿Cuál? / h1: Ya la probé: le puse mi alarma del lunes. / h3: ¿Y qué hizo el visitante? / h1: Estiró un tentáculo, apretó «posponer» y se acomodó. / h2: Es de los nuestros, che. / h1: Lleva siete posposiciones. La nave llega tarde a la invasión.
- Después: `sex-toy-delivery-mazes/hot_take` · h3: Opinión: un paquete íntimo con nombre falso es de cobardes. Yo pongo el mío y completo. / h2: Re valiente. El cartero ya te saluda con sonrisa. / h1: Yo pido a nombre del argentino. / h2: ¿Perdón? / h3: Por eso te llegó una cosa de tres motores. / h2: Creí que era un regalo. / h1: ¿Y la devolviste? / h2: Primero quería asegurarme de que funcionaba. Llevo un mes asegurándome.
