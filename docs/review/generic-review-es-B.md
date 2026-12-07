# Revisión de borradores genéricos es, parte B

Rama `content/generic-review-es-B`. Alcance: `content/generic/es/` archivos `files[55:]` (los 55 archivos `baseline-*` desde `baseline-63376003efbc.json` más `bit`, `dialogue`, `just_played`, `late_night`, `morning`, `next_up` y `station_id`). Se leyeron los 743 segmentos en `draft`; se reescribieron 209 y los otros 534 se dejaron tal cual. Solo cambiaron `text` y los textos de `turns`; ids, `kind`, personas, `targets`, `fits`, `tags` y `status` siguen igual.

## Conteo por motivo

Un segmento puede caer en más de un motivo, así que la suma supera 209.

| Motivo | Segmentos |
| --- | --- |
| 1. Dirigirse por etiqueta de origen («boricua», «argentino», «la boricua») | 105 |
| 2. Mensaje de oyente sin canal ni remitente claros | 74 |
| 3. Historia o ranking inventado como vivencia propia | 25 |
| 4. Escena atada a un momento real | 3 |
| 5. Premisa que pide una segunda escucha | 0 |
| 6. Remate de emergencia de baño | 5 |
| 7. Carácter (confesión triste dicha en serio) | 2 |
| 8. Nombres no hablables (`//`, `..`, `?`) | 0 |
| Station IDs reescritos (de 65 borradores) | 21 |

Notas:

- Motivo 1: se cambió a «Fogón», «Zero» o «Bambú», o se quitó la etiqueta. No quedan «boricua»/«argentino» como apelativo ni como referencia a un host. «Hablar boricua» o «pido en argentino» (acento) se dejaron porque hablan del dialecto, no de un host. No había «Martillo» en este lote.
- Motivo 2: el canal se varió («Nos llegó un WhatsApp de…», «Entró una nota de voz por WhatsApp de…», «Nos mandaron un audio por WhatsApp, de…», «Cayó un WhatsApp de…»). Las llamadas en vivo («Llama Brenda, de Hatillo») se dejaron: ya dicen que es una llamada.
- Motivo 3: unos pasaron a mensaje de un oyente, otros a hipótesis en segunda persona («Imagínate…», «Piensa en tu ranking…») y no todos arrancan igual. Los autogolpes rápidos dentro de un intercambio obviamente chistoso se dejaron.
- Motivo 4: «diez segundos pa'l año nuevo» (STQS91), «Treinta y uno, dan las doce» (S0SMQ3, ahora hipótesis) y «resumen del año… hasta enero» (QQAW97).
- Motivo 5: no encontré otra premisa que necesitara una segunda escucha (el «Notario de Resaca» no está en este lote).
- Motivo 6: el preentreno con remate en el baño (CF5Q40, ahora boda en la caminadora), la fila del único baño (WDAR57, ahora fila de la pesa), el «ir al baño» como remate (5TA83P) y baño/inodoro como escenario en 0TETYP y WDDJJE.
- Motivo 8: ningún título o artista con `//`, `..` o `?` interno.
- Station IDs: 21 de 65 usan «Sobredosis FM» o el nombre del host (Fogón, Zero, Bambú) o juegan con «sobredosis»/«dosis»/«receta». Los otros 44 siguen con `{station}`.
- Algunos textos crecieron al añadir el canal y pasaron los 400 caracteres del validador; se recortaron 27 sin cambiar el chiste. Ese recorte no cuenta como motivo.

## Doce ejemplos antes / después

### 1 · Dirigirse por etiqueta de origen (`…EBJN91`, dialogue)

Antes:

> h2: Boricua, llevaste a otra cita al mismo bar de siempre. Contá.
>
> h1: Es mi barra. Ahí me tratan como familia.
>
> h2: Justamente. El bartender le sirvió a la piba sin preguntar.
>
> h1: Un detallazo.
>
> h2: El trago de la del martes. Con la pajita rosada y todo.
>
> h1: Ella es alérgica a la fresa, broder.
>
> h2: ¿Y vos qué hiciste?
>
> h1: Le guiñé el ojo pa' que improvisara.
>
> h2: Improvisó bárbaro: «¿Lo de siempre, jefe? ¿Ella se va en taxi a las once y usted pide nachos llorando?».

Después:

> h2: Fogón, llevaste a otra cita al mismo bar de siempre. Contá.
>
> h1: Es mi barra. Ahí me tratan como familia.
>
> h2: Justamente. El bartender le sirvió a la piba sin preguntar.
>
> h1: Un detallazo.
>
> h2: El trago de la del martes. Con la pajita rosada y todo.
>
> h1: Ella es alérgica a la fresa, broder.
>
> h2: ¿Y vos qué hiciste?
>
> h1: Le guiñé el ojo pa' que improvisara.
>
> h2: Improvisó bárbaro: «¿Lo de siempre, jefe? ¿Ella se va en taxi a las once y usted pide nachos llorando?».

### 1 · Dirigirse por etiqueta de origen (`…ENV3GW`, dialogue)

Antes:

> h1: Argentino, ¿es verdad que tú tienes «Shrek» en un disco rayado desde chamaquito?
>
> h2: Re verdad. Se traba en la parte de las cebollas.
>
> h1: «Las cebollas tienen capas». ¿Ahí mismo?
>
> h2: Una hora repitiendo «capas, capas, capas».
>
> h1: Diablo. ¿Y lo dejabas?
>
> h2: Mi hermana creía que era una película sobre un ogro que insiste mucho.
>
> h1: Pero ¿tú sabes cómo termina?
>
> h2: Para mí no termina. Shrek sigue ahí, explicándole la cebolla al Burro, sin casarse.

Después:

> h1: Zero, ¿es verdad que tú tienes «Shrek» en un disco rayado desde chamaquito?
>
> h2: Re verdad. Se traba en la parte de las cebollas.
>
> h1: «Las cebollas tienen capas». ¿Ahí mismo?
>
> h2: Una hora repitiendo «capas, capas, capas».
>
> h1: Diablo. ¿Y lo dejabas?
>
> h2: Mi hermana creía que era una película sobre un ogro que insiste mucho.
>
> h1: Pero ¿tú sabes cómo termina?
>
> h2: Para mí no termina. Shrek sigue ahí, explicándole la cebolla al Burro, sin casarse.

### 2 · Mensaje de oyente sin canal (`…9NDTNS`, bit)

Antes:

> Audio de Paola, de Mayagüez. Lleva desde las diez en la fila virtual de unas taquillas. Iba por el número ochenta mil… cincuenta mil… doce… y ahí su abuela desconectó el wifi pa' enchufar la plancha del pelo. [pause] Paola, volviste a empezar. Y la señora que compró en primera fila, con el pelo lacio, bellísima… es tu abuela. Desde su propio celular.

Después:

> Nos llegó un audio de WhatsApp de Paola, de Mayagüez. Lleva desde las diez en la fila virtual de unas taquillas. Iba por el número ochenta mil… cincuenta mil… doce… y ahí su abuela desconectó el wifi pa' enchufar la plancha del pelo. [pause] Paola, volviste a empezar. Y la señora que compró en primera fila, con el pelo lacio, bellísima… es tu abuela. Desde su propio celular.

### 2 · Mensaje de oyente sin canal (variando el canal) (`…5WZX4M`, bit)

Antes:

> Entra un audio nostálgico: se aprendió «Aserejé» enterita en el dos mil dos y hoy la cantó en un restaurante, con coreografía, a todo pulmón. El mesero, serio, tomó apuntes, preguntó si la quería con arroz y se fue a la cocina. A los veinte minutos le sirvieron un pescado entero. Resulta que el hombre oyó un pedido, y en ese local no se admiten devoluciones.

Después:

> Entró una nota de voz por WhatsApp de Gladys, de Bayamón: se aprendió «Aserejé» enterita en el dos mil dos y hoy la cantó en un restaurante, con coreografía, a todo pulmón. El mesero tomó apuntes, preguntó si la quería con arroz y se fue a la cocina. A los veinte minutos le sirvieron un pescado entero. El hombre oyó un pedido, y ahí no se admiten devoluciones.

### 3 · Historia inventada como recuerdo propio (`…92ZDWC`, bit)

Antes:

> Extraño los guardarropas de disco en Isla Verde. Una noche me dieron la jacket de otro: en el bolsillo venían dos condones, una receta pa' hongos, un recibo de motel por tres horas y una foto mía perreando, con un corazoncito. La devolví al otro día. Salió el dueño, un tipo de dos metros, revisó el bolsillo y preguntó, bien serio: «¿Por qué hay un solo condón?».

Después:

> Imagínate que dejas tu jacket en el guardarropa de una disco en Isla Verde y te devuelven la de otro. En el bolsillo vienen dos condones, una receta pa' hongos, un recibo de motel por tres horas y una foto tuya perreando, con un corazoncito. Al otro día la devuelves. Sale el dueño, un tipo de dos metros, revisa el bolsillo y pregunta, bien serio: «¿Por qué hay un solo condón?».

### 3 · Historia inventada como recuerdo propio (`…50JZYN`, bit)

Antes:

> Me acuerdo de salir de La Placita a las cuatro con cinco pesos. El pinchero era psicólogo: «¿Con salsa o con ex?». Una noche pedí ex. Me dio dos pinchos, me prestó su celular y la llamamos. Contestó otro. El pinchero colgó, me dio la tercera brocheta gratis y me citó pa'l viernes. Llevo diez años en terapia de pincho, broder. Cobra por sesión y la salsa va aparte.

Después:

> Imagínate salir de La Placita a las cuatro con cinco pesos. El pinchero es psicólogo: «¿Con salsa o con ex?». Una noche pides ex. Te da dos pinchos, te presta su celular y la llaman. Contesta otro. El pinchero cuelga, te da la tercera brocheta gratis y te cita pa'l viernes. Llevas diez años en terapia de pincho, broder. Cobra por sesión y la salsa va aparte.

### 3 y 2 · Anécdota propia pasa a mensaje de WhatsApp (`…HPNFJ2`, bit)

Antes:

> Dos de la mañana, vibra el celular: «hola». Un año sin saber de él. Tenía dos opciones: contestar «¿quién es?» o mandarle una foto brutal. Me levanté, me bañé, me maquillé, estrené outfit y me tiré cuarenta fotos. Mandé la mejor a las cinco y diez. [pause] Contestó: «Perdón, mami, era pa' la del gas».

Después:

> Nos llegó una nota de voz de WhatsApp de Maribel, de Mayagüez: «Dos de la mañana, vibra el celular: “hola”. Un año sin saber de él. Tenía dos opciones: contestar “¿quién es?” o mandarle una foto brutal. Me levanté, me bañé, me maquillé, estrené outfit y me tiré cuarenta fotos. Mandé la mejor a las cinco y diez». [pause] Y él contestó: «Perdón, mami, era pa' la del gas».

### 4 · Escena atada a un momento (`…STQS91`, dialogue)

Antes:

> h1: Faltan diez segundos pa'l año nuevo y tú en el sofá, sin aire pa' levantarte.
>
> h3: Contrata Maletero Exprés: un atleta le da la vuelta a la cuadra con tu maleta.
>
> h1: ¿Y los viajes del año caen pa' mí o pa'l atleta?
>
> h3: Letra pequeña: caen pa' quien sude.
>
> h1: Con razón. Yo lo contraté el año pasado.
>
> h3: ¿Y viajaste mucho?
>
> h1: Él sí. Me manda saludos desde Tokio, Bogotá y Madrid, con mi maleta.
>
> h3: ¿Y tú?
>
> h1: Yo fui dos veces a la farmacia. [pause] Este año corro yo, aunque sea gateando.

Después:

> h1: Tienes la maleta en la puerta, el taxi pitando y cero aire pa' cargarla.
>
> h3: Contrata Maletero Exprés: un atleta le da la vuelta a la cuadra con tu maleta.
>
> h1: ¿Y los viajes del año caen pa' mí o pa'l atleta?
>
> h3: Letra pequeña: caen pa' quien sude.
>
> h1: Con razón. Yo lo contraté el año pasado.
>
> h3: ¿Y viajaste mucho?
>
> h1: Él sí. Me manda saludos desde Tokio, Bogotá y Madrid, con mi maleta.
>
> h3: ¿Y tú?
>
> h1: Yo fui dos veces a la farmacia. [pause] Este año corro yo, aunque sea gateando.

### 6 · Remate de emergencia de baño (`…CF5Q40`, bit)

Antes:

> Confieso: me tomé dos medidas de preentreno pa' impresionar a la rubia de la caminadora. Me hormigueaba hasta el lóbulo, le hablé a mil por hora, le conté mi infancia en once segundos y le propuse matrimonio. Ahí me bajó to' al estómago. Corrí al baño y estaba ocupado. Por ella. Con la misma lata. [pause] Salimos juntos del gimnasio, sin mirarnos. Eso ya es intimidad.

Después:

> Imagínate que te tomas dos medidas de preentreno pa' impresionar a la rubia de la caminadora. Te hormiguea hasta el lóbulo, le hablas a mil por hora, le cuentas tu infancia en once segundos y le propones matrimonio. Ella, con la misma lata encima, dice que sí y que la boda es ya. [pause] Se casan en la caminadora, a dieciocho kilómetros por hora. Llevan tres horas de luna de miel y no se pueden bajar.

### 7 · Confesión triste dicha en serio (`…8XD1F1`, bit)

Antes:

> Mi postura es firme: con Bing Bong no se llora. Mira, ahí viene la parte. Tranquilo, corillo, soy un adulto. Es un muñeco de algodón de azúcar en «Intensa-Mente». Está en el cohete. Se está bajando. [sighs] ¿Quién picó cebolla? Aquí no hay cocina. ¿Quién abrió la ventana? No hay ventana. Está bien, es alergia. Al algodón de azúcar, a los cohetes y a que nadie me haya abrazado todavía.

Después:

> Mi postura es firme: con Bing Bong no se llora. Mira, ahí viene la parte. Tranquilo, corillo, soy un adulto. Es un muñeco de algodón de azúcar en «Intensa-Mente». Está en el cohete. Se está bajando. [sighs] ¿Quién picó cebolla? Aquí no hay cocina. ¿Quién abrió la ventana? No hay ventana. Está bien, es alergia. Al algodón de azúcar, a los cohetes y a que nadie me pase un pañuelo.

### Station ID con nombre de emisora y host (`…Z8GKG2`, station_id)

Antes:

> Lo cogiste en el sitio bueno. Estás oyendo {station}.

Después:

> Lo cogiste en el sitio bueno. Estás oyendo Sobredosis FM, y la dosis la receto yo, Fogón.

### Station ID con juego sobre la marca (`…64ZCV4`, station_id)

Antes:

> Si te preguntan qué escuchás, deletreales {station}. Bueno, decíselo normal.

Después:

> Si te preguntan qué escuchás, deciles Sobredosis FM. Y si ponen cara rara, decí que es recetada.
