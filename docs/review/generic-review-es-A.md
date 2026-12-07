# Revisión de genéricos es, parte A

Fecha: 2026-12-06. Rama `content/generic-review-es-A`. Archivos revisados: los primeros 55 de `content/generic/es` (de `back_to_music.json` a `baseline-63376003efbc-ids.json`), 967 segmentos en `draft`. Se reescribieron 259 (19 de ellos station ID) y no se creó ni borró ningún segmento. Cambió solo `text` y los textos de los turnos, y `content/station/es/station.json` (`slogans`).

`radio validate` pasa («Content validation passed») y `content/coverage.json` no cambió.

## Conteo por motivo

Un segmento puede entrar en más de un motivo, por eso la suma pasa de 259.

| Motivo | Segmentos |
| --- | --- |
| 1. Etiqueta de origen entre hosts («boricua», «argentino») y «Martillo» | 139 |
| 2. Mensaje de oyente sin canal («Audio de…», «Mensaje de…», «Me escribe…»), ahora WhatsApp con remitente | 62 |
| 3. Historia inventada contada como anécdota propia, ahora hipótesis, ranking del oyente o mensaje de oyente | 40 |
| 4. Escena atada a un momento (año nuevo, «hoy es jueves», «son las cuatro de la tarde») | 14 |
| 5. Premisa que necesitaba una segunda escucha (Notario de Resaca) | 1 |
| 6. Remate de emergencia de baño | 10 |
| 7. Fuera de carácter (Zero confesando algo triste sin exagerar) | 0 (revisé todas las líneas de Zero con llanto o tristeza; son exageraciones o bromas) |
| 8. Nombres no hablables (`//`, `..`, `?`) | 0 (no había casos en estos archivos) |
| Station ID reescritos | 19 de 55 (el nombre de la emisora o el de un host, a veces con juego con «sobredosis») |
| Slogans nuevos en `station.json` | 4 (Fogón, Zero, Bambú y los tres juntos) |

«Martillo» no aparecía en estos archivos. Se dejaron como estaban los segmentos que no tenían ningún problema de la lista, y los productos o cursos con «boricua» en el nombre («Academia de Marcha Boricua», «Boricua en Siete Días»), que no son una forma de dirigirse a un host.

## Criterios que apliqué

- Etiqueta de origen: se cambió por Fogón, Zero o Bambú, por una palabra del léxico del host («loco», «che», «broder») o por nada. Los nombres se reparten; no aparecen en cada intercambio.
- Mensajes de oyente: «Nos llegó un audio de WhatsApp de…», «Llegó un WhatsApp de…», «una nota de voz por WhatsApp de…», con variaciones.
- Anécdotas largas inventadas: se mezclaron cuatro encuadres (mensaje de oyente, «Imagínate…», «Piensa en…/Pensá en…», «Plan pa'…», segunda persona sin introducción). Las bromas cortas de autoburla y los anuncios absurdos de producto se dejaron como estaban.
- Remates de baño: se cambió el remate, no el tono. El humor adulto, sexual o de drogas de los textos se mantiene.
- Station ID: se mantuvo `{station}` en la mayoría; los reescritos dicen «Fogón», «Zero», «Bambú» o «Sobredosis FM» en la voz de cada host.

## Doce ejemplos

### 2. Mensaje de oyente sin canal (`...Q5E816`)

Se nombra el canal y el remitente desde la primera frase.

Antes:

> 3: Audio de Wilnelia, de Caguas: estaba perreando y sonó la canción que le dedicó el ex. Él apareció al lado, con el novio nuevo de ella.
> 1: ¿Cómo que con?
> 3: Son panas del gimnasio.
> 1: Eso es una emboscada.
> 3: Los dos la querían bailar. Wilnelia propuso un turno cada coro.
> 1: Justo.
> 3: En el segundo coro ya estaban bailando ellos.
> 1: ¿Juntitos?
> 3: Pegaditos, y ella aguantando las carteras.
> 1: Wilnelia, esa canción ya no es tuya. Pide regalías y vete pa' casa.

Después:

> 3: Nos llegó un audio de WhatsApp de Wilnelia, de Caguas: estaba perreando y sonó la canción que le dedicó el ex. Él apareció al lado, con el novio nuevo de ella.
> 1: ¿Cómo que con?
> 3: Son panas del gimnasio.
> 1: Eso es una emboscada.
> 3: Los dos la querían bailar. Wilnelia propuso un turno cada coro.
> 1: Justo.
> 3: En el segundo coro ya estaban bailando ellos.
> 1: ¿Juntitos?
> 3: Pegaditos, y ella aguantando las carteras.
> 1: Wilnelia, esa canción ya no es tuya. Pide regalías y vete pa' casa.

### 1. Etiqueta de origen (`...SM17X5`)

«el argentino» pasa a ser Zero.

Antes:

> 3: La pantalla gigante enfocó al argentino pa' bailar y puso cara de estatua.
> 2: Tengo una imagen. No bailo porque una cámara me lo pida.
> 1: La dignidad le duró como cuatro segundos.
> 3: Al quinto estaba trepado en el asiento, girando la camiseta.
> 2: Fue el tema, no fui yo.
> 1: Y cuando la cámara se mudó pa' otra sección, tú te mudaste con ella.
> 3: Se metió en la toma de dos abuelitos que se iban a besar.
> 2: Les faltaba energía. Los estaba ayudando.
> 1: Te sacó seguridad.
> 2: Bailando, loco. Y la cámara nos siguió hasta el estacionamiento. Valió la entrada.

Después:

> 3: La pantalla gigante enfocó a Zero pa' bailar y puso cara de estatua.
> 2: Tengo una imagen. No bailo porque una cámara me lo pida.
> 1: La dignidad le duró como cuatro segundos.
> 3: Al quinto estaba trepado en el asiento, girando la camiseta.
> 2: Fue el tema, no fui yo.
> 1: Y cuando la cámara se mudó pa' otra sección, tú te mudaste con ella.
> 3: Se metió en la toma de dos abuelitos que se iban a besar.
> 2: Les faltaba energía. Los estaba ayudando.
> 1: Te sacó seguridad.
> 2: Bailando, loco. Y la cámara nos siguió hasta el estacionamiento. Valió la entrada.

### 1 y 4. Etiqueta de origen y día fijo (`...PH48AK`)

«argentino» sale del diálogo, y «el viernes / hoy es jueves» pasa a «hace seis días».

Antes:

> 3: Tú no tienes cargador, argentino. Tienes un mapa mental de enchufes ajenos.
> 2: Es conocimiento del territorio.
> 3: La panadería, la farmacia, el baño del cine y el de la oficina de correos.
> 2: Ese de correos carga una locura.
> 3: Y en mi casa usaste el del microondas.
> 2: Estaba desocupado.
> 3: Estaba cocinando mi arroz, argentino.
> 2: Un momento nomás, para subir de dos a ocho.
> 3: Lo dejaste desconectado el viernes. Hoy es jueves, y ese arroz ya pidió vecindad.

Después:

> 3: Tú no tienes cargador, Zero. Tienes un mapa mental de enchufes ajenos.
> 2: Es conocimiento del territorio.
> 3: La panadería, la farmacia, el baño del cine y el de la oficina de correos.
> 2: Ese de correos carga una locura.
> 3: Y en mi casa usaste el del microondas.
> 2: Estaba desocupado.
> 3: Estaba cocinando mi arroz.
> 2: Un momento nomás, para subir de dos a ocho.
> 3: Lo dejaste desconectado hace seis días, y ese arroz ya pidió vecindad.

### 1 y 4. Etiqueta de origen y «anoche» (`...4G8AMS`)

Los dos hosts se nombran y la premiación ya no cae en una noche concreta.

Antes:

> 3: Última hora desde la cabina. En la premiación de anoche, el argentino ganó «Mejor freestyle en la ducha». Subió a dar las gracias y mi compañero le quitó el micrófono, como Kanye con Taylor en el dos mil nueve: «Te dejo terminar, pero mi abuela canta mejor que tú». La abuela estaba en primera fila. Se paró a aplaudir. Desde la alfombra roja, su corresponsal.

Después:

> 3: Última hora desde la cabina. En la premiación, Zero ganó «Mejor freestyle en la ducha». Subió a dar las gracias y Fogón le quitó el micrófono, como Kanye con Taylor en el dos mil nueve: «Te dejo terminar, pero mi abuela canta mejor que tú». La abuela estaba en primera fila. Se paró a aplaudir. Desde la alfombra roja, su corresponsal.

### 3. Historia inventada como anécdota propia (`...ZDGGZP`)

El ranking pasa a ser del oyente («Imagínate tu ranking…»).

Antes:

> 3: Ranking de traiciones del shuffle en pleno romance. Tercera: un audio del entrenador gritando «una más, tú puedes». Segunda: el jingle de una compañía de préstamos, completo. Primera: un pódcast de estafadores describiendo a un tipo con el mismo lunar del que tengo encima. Mi gente, frené en seco, le miré el lunar y le pedí dos referencias. Siguió, pero con mi cartera debajo de la almohada.

Después:

> 3: Imagínate tu ranking de traiciones del shuffle en pleno romance. Tercera: un audio del entrenador gritando «una más, tú puedes». Segunda: el jingle de unos préstamos. Primera: un pódcast de estafadores describiendo a un tipo con el mismo lunar de la persona que tienes al lado. Frenas en seco, le miras el lunar y le pides dos referencias. Sigue, pero con tu cartera debajo de la almohada.

### 3. Historia inventada como anécdota propia (`...3NW25P`)

Se vuelve hipótesis dirigida al oyente; la sesión con Bizarrap y el dentista quedan igual.

Antes:

> 3: Ahí va mi secreto: hace dos años tengo lista mi sesión con Bizarrap. Cuatro minutos contra mi dentista de la infancia. Barras sobre el flúor sabor a chicle, la lámpara en la cara y el «no te va a doler». La ensayo con el cepillo de micrófono. El lunes tenía cita y se me salió el coro con la boca abierta. El dentista de ahora es el hijo. Se quitó los guantes y pidió estudio pa' la réplica.

Después:

> 3: Imagínate que llevas dos años preparando tu sesión con Bizarrap: cuatro minutos contra tu dentista de la infancia. Barras sobre el flúor sabor a chicle, la lámpara en la cara y el «no te va a doler». La ensayas con el cepillo de micrófono. Un lunes tienes cita y se te sale el coro con la boca abierta. El dentista de ahora es el hijo. Se quita los guantes y pide estudio pa' la réplica.

### 3 y 2. Historia propia larga (`...YGY55A`)

La confesión de las medias la hace un oyente por WhatsApp.

Antes:

> 1: Rrrrras. ¡Escuchen esa cinta, mi gente! ¿Qué habrá en la caja? ¡Unas medias! Y una tarjeta: «Pa' ti, campeón, porque te lo mereces». [sighs] La escribí yo. El martes. Admito que me mando paquetes pa' tener algo que abrir. Y me emociono de verdad, broder, como si no supiera. Lo único que me dañó el momento fue la segunda tarjeta, también mía: «Devuélvelas, que no hay chavos».

Después:

> 1: Rrrrras. ¡Escuchen esa cinta, mi gente! ¿Qué habrá en la caja? ¡Unas medias! Y una tarjeta: «Pa' ti, campeón, porque te lo mereces». [sighs] Nos llegó un WhatsApp de un oyente: la tarjeta la escribió él mismo. Se manda paquetes pa' tener algo que abrir y se emociona como si no supiera. Lo único que le dañó el momento fue la segunda tarjeta, también suya: «Devuélvelas, que no hay chavos».

### 4. Escena atada a una fecha (`...3D09RG`)

«Este treinta y uno» pasa a «algún treinta y uno», que suena cualquier día del año.

Antes:

> 1: ¿No sabes qué hacer este treinta y uno? El Kit de Fin de Año trae las tres costumbres que sí funcionan. En tercer lugar, las doce uvas. En segundo, la maleta pa' darle la vuelta a la cuadra. Y en primer lugar, el cubo de agua pa' tirar por la ventana a las doce. Advertencia: no nos hacemos responsables si el vecino de abajo iba saliendo.

Después:

> 1: Si algún treinta y uno no sabes qué hacer, llegó el Kit de Fin de Año con las tres costumbres que sí funcionan. En tercer lugar, las doce uvas. En segundo, la maleta pa' darle la vuelta a la cuadra. Y en primer lugar, el cubo de agua pa' tirar por la ventana a las doce. Advertencia: no nos hacemos responsables si el vecino de abajo iba saliendo.

### 5. Premisa que no se entendió (`...DEFSEB`)

Ahora se dice primero qué hace el Notario de Resaca (lee el recibo del bar en voz alta, cargo por cargo).

Antes:

> 1: ¡No abras la cuenta del bar sin protección! Llegó Notario de Resaca: un señor serio que lee tus cargos antes que tú. Lo contraté el domingo. Leyó, se quitó los lentes y dijo «siéntese». Había una ronda pa' una despedida de soltera, un mariachi y el alquiler de una moto de agua. La moto está en mi sala, el mariachi también, y el notario me cobra por hora mientras ellos cantan.

Después:

> 1: Si amaneces con resaca y te da miedo mirar la cuenta del bar, llegó Notario de Resaca: un señor serio que va a tu casa y te lee el recibo en voz alta, cargo por cargo. Lo contraté. Leyó, se quitó los lentes y dijo «siéntese». Había una ronda pa' una despedida de soltera, un mariachi y una moto de agua. La moto está en mi sala, el mariachi también, y el notario me cobra por hora mientras cantan.

### 6. Remate de emergencia de baño (`...NP7KAR`)

El preentreno sigue pegando, pero el remate es otro: sigue corriendo con la máquina puesta.

Antes:

> 2: Elegí: el preentreno te pega en la prensa de piernas, o en plena primera cita.
> 1: En la cita. En el gimnasio hay testigos.
> 2: En la cita hay velitas y ella pidiendo postre.
> 1: Pues aguanto elegante.
> 2: Con el estómago haciendo trap y el baño pegado a la mesa, con puerta de cartón.
> 1: [sighs] Prensa. Con noventa kilos arriba y el entrenador gritando «una más».
> 2: ¿Y la hiciste, esa última?
> 1: Corriendo pal baño, broder. Con la máquina puesta.

Después:

> 2: Elegí: el preentreno te pega en la prensa de piernas, o en plena primera cita.
> 1: En la cita. En el gimnasio hay testigos.
> 2: En la cita hay velitas y ella pidiendo postre.
> 1: Pues aguanto elegante.
> 2: Con el corazón haciendo trap y las manos temblando sobre la copa.
> 1: [sighs] Prensa. Con noventa kilos arriba y el entrenador gritando «una más».
> 2: ¿Y la hiciste, esa última?
> 1: Hice diez más, broder. Y me pasé de largo: terminé corriendo por la autopista con la máquina puesta.

### 1 y 6. Etiqueta de origen y remate de baño (`...C963X8`)

El papel que faltaba en el baño pasa a ser pan en la cocina; el remate (te llevé pan) conserva el timing.

Antes:

> 3: El argentino habla como subida de electrónica: «y entonces, y entonces, y entonces...».
> 2: Eso se llama suspenso.
> 3: Ayer te tardaste once minutos en decirme que no quedaba papel en el baño.
> 2: Había que construir la tensión.
> 3: La tensión se construyó. La que estaba adentro era yo.
> 2: Pero cuando solté el final, fue tremendo.
> 3: Dilo ya, pues. ¿Cuál fue el final?
> 2: Y entonces... [excited] ¡te llevé servilletas!

Después:

> 3: Zero habla como subida de electrónica: «y entonces, y entonces, y entonces...».
> 2: Eso se llama suspenso.
> 3: Ayer te tardaste once minutos en decirme que no quedaba pan en la cocina.
> 2: Había que construir la tensión.
> 3: La tensión se construyó. La que tenía hambre era yo.
> 2: Pero cuando solté el final, fue tremendo.
> 3: Dilo ya, pues. ¿Cuál fue el final?
> 2: Y entonces... [excited] ¡te llevé pan!

### 6. Remate de baño (`...1YPMCF`)

El baño portátil sale; el remate de «la gente se abre sola» pasa a ser el aliento de ajo.

Antes:

> 1: ¿Vas pa'l concierto y a las seis te metiste un mofongo con ajo, tres alcapurrias y un batido? Llegó Suplente de Fila: un señor te guarda el sitio mientras tú resuelves en el baño portátil. Te grita por la puerta qué canción están tocando. Y cuando vuelvas no tienes que empujar: con ese ajo, la gente se abre solita. Primera fila garantizada.

Después:

> 1: ¿Vas pa'l concierto y a las seis te metiste un mofongo con ajo, tres alcapurrias y un batido? Llegó Suplente de Fila: un señor te guarda el sitio mientras vas a buscar el cargador. Te grita qué canción están tocando. Y cuando vuelvas no tienes que empujar: con ese aliento de ajo, la gente se abre solita. Primera fila garantizada.

### Station ID (`...XXND1D`)

Un ID de Fogón que dice el nombre de la emisora (Sobredosis FM) en vez del marcador.

Antes:

> 1: {station}. Aquí no damos el clima ni el tráfico. Pa' eso tienes ventana.

Después:

> 1: Sobredosis FM. Aquí no damos el clima ni el tráfico. Pa' eso tienes ventana.

### Station ID (`...MNYAMY`)

Un ID de Fogón que se nombra a sí mismo y manda a buscarlo en la emisora.

Antes:

> 1: Cuando pregunten quién tiene el aux, tú di {station}. Que me llamen.

Después:

> 1: Cuando pregunten quién tiene el aux, di «Fogón». Y que lo busquen en {station}.

## Slogans nuevos (`content/station/es/station.json`)

- «Fogón al micro. {station}: el parlante es chico y la sobredosis, de música. Acho, no pidas menos.»
- «Zero en {station}. Dosis alta de base, cero frenos. Escuchá y después me decís si fue mucho.»
- «Bambú, ¿sabes? {station} es la sobredosis que sí te recomiendo. Pero no se lo cuentes al médico.»
- «{station}, con Fogón, Zero y Bambú. Tres voces, una sobredosis y ninguna receta.»
