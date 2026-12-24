<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/banner-es-dark.jpg">
    <img src="docs/assets/banner-es-light.jpg" alt="Ignis. Crea tu juego con tecnología web. Publícalo como programa independiente.">
  </picture>
</h1>

[English](README.md) | [한국어](README.ko.md) | [日本語](README.ja.md) | [简体中文](README.zh.md) | [हिन्दी](README.hi.md) | **Español** | [Français](README.fr.md) | [Deutsch](README.de.md)

Tu agente de programación ya puede escribir un juego entero en JavaScript. Ignis convierte esa carpeta en un programa para Windows y macOS, con su propia ventana, su icono y sus partidas guardadas.

<a href="docs/assets/app.mp4"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/hero.jpg"><source type="image/avif" srcset="docs/assets/app.avif"><img src="docs/assets/app.webp" width="100%" alt="Un escritorio de Windows. Con un doble clic en el icono &quot;Trollvei 84&quot; se abre un juego de rally en su propia ventana: su nombre en la barra de título, su icono en la barra de tareas. El coche corre por un bosque otoñal mojado, primero en la ventana y luego a pantalla completa, visto desde el asiento del piloto y desde atrás. Al final se cierra la ventana y el escritorio queda vacío otra vez."></picture></a>

<sub>[RallyBench: Trollvei 84](https://github.com/matthewthedude/rallybench), de [Matthew Abides](https://x.com/matthewabides), hecho con Claude Opus, como programa de Windows creado con Ignis. El video es una grabación de la pantalla de una máquina Windows alquilada con una NVIDIA L40S. Cortamos el sonido, las esperas y partes del recorrido, y un script mueve el ratón y pulsa las teclas ([descargar el video](https://github.com/seyoon-han/ignis/raw/main/docs/assets/app.mp4)). El juego es obra de sus autores, no nuestra ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)).</sub>

Una persona y un agente de programación hicieron este juego para el navegador y lo publicaron el 22 de diciembre de 2026. Su autor [lo cuenta así](https://github.com/matthewthedude/rallybench#how-it-was-made) (traducido del inglés):

> Todo lo que hay aquí lo hizo Claude Opus, el modelo de IA de Anthropic, trabajando en Claude Code y dirigido por Matthew Abides: el video, el renderer, la física, el sonido, las letras del menú. No hay ningún motor de juegos detrás.

No cambiamos ninguno de sus archivos. El programa del video lo creó `ignis build`. El autor no participa en Ignis ni lo ha respaldado.

**[Juégalo en tu navegador](https://rallybenchbymatthewabides.xyz)**, en la página del autor, o **[crea tú el programa](examples/rallybench/)** (en inglés).

<a href="docs/assets/person-moving.mp4"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/person.jpg"><source type="image/avif" srcset="docs/assets/person-moving.avif"><img src="docs/assets/person-moving.webp" width="100%" alt="Una mujer digital de rizos cortos y oscuros, con pecas y un suéter gris de punto, a la luz cálida de una ventana. Gira la cabeza desde un lado hacia nosotros y parpadea dos veces, y los rizos siguen el movimiento."></picture></a>

<sub>Una persona digital en movimiento, renderizada en una versión de prueba de nuestro navegador ([descargar el video en 1440p](https://github.com/seyoon-han/ignis/raw/main/docs/assets/person-moving.mp4), 7 MB). Cada frame está tal como lo dibujó la página, guardado de uno en uno. Ejecutada en tiempo real en una RTX 5090, la página mantuvo 60 frames por segundo a 2560×1440 tras un breve tirón al principio. Es un experimento: ni DLSS 5 ni el código que dibuja la piel, los ojos y el pelo están en esta versión preliminar.</sub>

> [!IMPORTANT]
> **Esto es una versión preliminar.** Hacer un juego y jugarlo en Chrome lleva unos minutos. Para convertirlo en un programa hace falta nuestro runtime, y todavía no hay descarga: lo compilas una vez desde el código fuente (unos 100 GB de disco, 32 GB de memoria, varias horas). El runtime aún no se actualiza solo y no avisa de sitios de phishing, así que úsalo para tus juegos y no como navegador de todos los días.

Este proyecto sigue creciendo y buscamos gente que quiera construirlo con nosotros: [únete al proyecto](#únete-al-proyecto).

## Por qué la web

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/way-es-dark.svg">
  <img src="docs/assets/way-es-light.svg" alt="Un dibujo. Tu agente de programación escribe el juego de tu carpeta y lo juega. Con esa carpeta, el comando ignis build crea una página web, un programa de Windows y un programa de macOS: esto ya funciona. Steam y Epic Games Store están en desarrollo. Linux y Steam Deck están previstos.">
</picture></p>

Los agentes de programación ya escriben juegos enteros en three.js. Los grandes motores se hicieron para gente que trabaja a mano en un editor, y un equipo pequeño cuyo agente escribe el código no necesita la mayor parte de eso. A un equipo así le falta el último paso: una forma de convertir la carpeta en algo que pueda publicar. Para eso está Ignis. Lo hacemos para estudios pequeños y medianos y para desarrolladores independientes.

Es nuestra opinión, a partir de nuestro propio trabajo. Las razones son fáciles de comprobar:

- Todo el juego es texto en una carpeta, junto a sus modelos y sonidos. Un agente puede leerlo y cambiarlo entero.
- Guardas un archivo y el juego en marcha se vuelve a cargar.
- El agente puede abrir el juego, mirarlo, pulsar teclas y leer los errores [por su cuenta](#deja-que-tu-agente-juegue).
- Tú eliges la biblioteca: three.js, Babylon.js, PlayCanvas, nuestro kit o ninguna.
- Una sola carpeta sirve para la web, Windows y macOS. No hay una segunda base de código.
- Ignis es gratis, con licencia BSD, y no se queda con ninguna parte de tus ventas. Tu juego sigue siendo una carpeta web normal que puedes llevarte a otro sitio.

## Empieza en Chrome

Necesitas [Rust](https://rustup.rs), las herramientas de compilación que pide y Chrome. En una copia de este repositorio (unos 235 MB de descarga, casi todo es el juego de rally):

```sh
cargo install --locked --path tool/build --bin ignis
ignis new my-game
ignis run my-game --browser "/Applications/Google Chrome.app"
```

En Windows, el navegador es `"C:\Program Files\Google\Chrome\Application\chrome.exe"`. Se abre una pequeña escena 3D por la que puedes caminar. Cambia `my-game/web/game.js`, guarda y se vuelve a cargar; los errores salen en la terminal. O dile a tu agente qué quieres crear en esa carpeta.

El paso de carpeta a programa necesita el runtime. Se compila a partir de Chromium con [nuestros parches](docs/PATCHES.md), y [`browser/build`](browser/README.md) tiene un comando para eso. Hemos hecho el camino completo desde una carpeta vacía una sola vez, en Linux, compilando para Windows. Tardó 20 minutos con 96 hilos de procesador; en un PC normal, cuenta con varias horas. Todavía no lo hemos hecho en Windows ni en un Mac, así que cuéntanos dónde se atasca. Después, [tu primera hora](docs/START.md) sigue hasta tener un juego instalado.

## Deja que tu agente juegue

`ignis-mcp` es un pequeño servidor para el Model Context Protocol. Con él, un agente abre tu juego en Chrome o en Ignis, hace capturas, pulsa teclas, mueve el ratón con el puntero bloqueado o un gamepad, lee la consola y mira dentro de un frame: pasadas, draw calls, shaders. Ya funciona en Windows y macOS.

Una sesión real: le pedimos al agente que convirtiera el proyecto inicial en un jardín amurallado al anochecer, con faroles que se encienden cuando el jugador llega a ellos. Escribió el código, abrió el juego y caminó con las teclas hasta el primer farol. En sus propias capturas vio que el anochecer era demasiado claro y que había losas del camino metidas unas dentro de otras, y arregló las dos cosas. Luego caminó hasta los demás faroles, leyó `lamps 5 of 5` en la página y creó un programa de macOS con `ignis build`. [El registro completo](docs/agent-session.txt) (en inglés).

El servidor está apagado hasta que lo inicias. Cada agente tiene su propio token y solo ve sus propias pestañas, y no puede mirar dentro de un juego terminado y sellado. Pasan 115 comprobaciones en macOS y 110 en Windows; de 19 ataques desde páginas hostiles, ninguno tiene éxito. [Cómo configurarlo](mcp/README.md).

## Qué le falta a un juego web frente a un build nativo

| Lo que falta | Qué hace Ignis | Estado |
|---|---|---|
| Cualquiera puede cambiar los archivos | Los firma en un solo paquete. Cada parte se comprueba antes de su primer uso, también con el juego en marcha. Los archivos se pueden seguir leyendo. | ✅ Ya funciona |
| Es una pestaña en el navegador de alguien | Crea un programa con su propia ventana, icono y nombre, para Windows y macOS | ✅ Ya funciona |
| Las partidas guardadas se pierden al limpiar el navegador | Da a cada programa su propia carpeta de datos. Las partidas siguen ahí cuando llega una versión nueva. En 96 casos de archivos bloqueados, archivos dañados y discos llenos, el runtime no borró ninguna. | ✅ Ya funciona |
| Cada subida cambia el juego en plena partida | Para jugadores que tienen Ignis: instala el juego por versiones, comprueba antes el archivo entero y vuelve a la versión anterior si la nueva está dañada. 53 comprobaciones en Windows y 47 en macOS, con ventanas reales. | ✅ Ya funciona |
| Sin ray tracing por hardware ni upscaler | Añade las dos cosas a WebGPU: ray queries en tus shaders, y DLSS o MetalFX con una sola llamada | ✅ Ya funciona, [probado en pocas tarjetas](#gráficos) |
| Pantalla vacía mientras compilan los shaders | El kit empieza con una iluminación más simple y cambia una sola vez, cuando el resto está listo | ✅ Ya funciona |
| No hay manera de entrar en una tienda | Escribe la carpeta y los scripts para subir el juego a Steam o Epic | 🚧 En desarrollo: [nunca probado con una cuenta real](#tiendas) |
| Sin inicio de sesión de la tienda, logros ni amigos | Unas pocas llamadas en JavaScript, las mismas para las dos tiendas: inicio de sesión, logros, invitar a amigos a una sala | 🚧 En desarrollo: [probado con sustitutos, todavía no con las tiendas reales](#tiendas) |
| Multijugador sobre WebSocket: un paquete perdido frena a los demás | Salas para juegos web, cifradas, sobre UDP. Tu servidor de juego decide qué es verdad. | 🔒 [Funciona en nuestros builds](#multijugador-y-módulo-de-seguridad), privado |
| Sin anti-cheat | Un módulo de seguridad opcional: comprueba el juego antes de arrancar y mientras corre, y responde a tu servidor de juego | 🔒 [Funciona en nuestros builds de Windows](#multijugador-y-módulo-de-seguridad), privado |

✅ *Ya funciona*: el código está aquí y pasó nuestras pruebas. Algunas de esas pruebas todavía corren solo en nuestras máquinas. Los programas, los juegos instalados, las ray queries y los upscalers necesitan el runtime. 🔒 *Funciona en nuestros builds*: allí corre y pasó nuestras pruebas, pero no está en la versión preliminar y su código no es público; puedes pedirnos probarlo. 🚧 *En desarrollo*: hay código, pero no está en la versión preliminar o no está demostrado.

## ¿Por qué no Electron?

Si necesitas una ventana alrededor de una página web, o logros de Steam este mismo mes, usa Electron. Es un proyecto maduro y tiene plugins para eso.

Ignis cambia el propio motor del navegador. Tus shaders tienen ray queries por hardware, y DLSS o MetalFX es una sola llamada en WebGPU. El resto de la tabla lo podrías montar a mano; aquí un solo comando firma el paquete, da al programa su propia carpeta de datos y desactiva las herramientas de desarrollo, y un agente puede jugar mientras creas el juego. El precio, hoy, es que compilas el runtime por tu cuenta.

## Un programa independiente

```sh
ignis build my-game
```

Esto crea dos cosas: un programa que lleva el runtime dentro y un archivo pequeño para jugadores que ya tienen Ignis. Probado en Windows x64 (Windows Server; los gráficos, también en Windows 11) y en Apple silicon con macOS 27.

Una carpeta, dos caminos: el juego de rally del principio de esta página es una [página web](https://rallybenchbymatthewabides.xyz) para cualquiera que tenga un navegador y, con los mismos archivos, un programa de Windows con su propia ventana, su icono y su lugar en la barra de tareas. [Los pasos](examples/rallybench/). Mientras alguien juega con un programa así, la pantalla no se apaga, tampoco cuando solo se usa un gamepad.

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/seal-es-dark.svg">
  <img src="docs/assets/seal-es-light.svg" alt="Cuatro pasos. Firmas con una clave que solo tienes tú. Al arrancar, el launcher comprueba el runtime. Con el juego en marcha, cada parte se comprueba antes de su primer uso. Si una parte ha cambiado, el runtime cierra el juego.">
</picture></p>

**Qué significa "sellado".** Los archivos del juego se firman con una clave que solo tienes tú. El launcher comprueba el runtime al arrancar. El runtime comprueba cada parte del juego antes de su primer uso y cierra el juego si alguna ha cambiado. No hay barra de direcciones, ni herramientas de desarrollo, ni extensiones. En cada sistema probamos 25 opciones de arranque, variables de entorno y políticas que funcionan en una ventana de aplicación normal; ninguna tiene efecto en un juego sellado. El juego solo se conecta a los servidores que pongas en tu lista (esa lista no limita WebRTC).

**Qué no significa.** Tus archivos no están ocultos: quien tenga el programa puede leerlos. Cada parte se comprueba una vez, antes de su primer uso, y la memoria no se comprueba. La máquina es del jugador, así que decide en tu servidor lo que cuenta, como puntuaciones, dinero y objetos.

Un programa ocupa mucho, porque lleva dentro un motor de navegador: unos 600 MB en disco en Windows y 380 MB en macOS. El programa de Windows se crea en Windows y el de macOS en un Mac, y firmas los dos con tus propios certificados. Un programa conserva el motor con el que se creó hasta que lo vuelvas a crear. [Versiones, partidas guardadas y firma](docs/PACKAGING.md).

<img src="docs/assets/updates.png" alt="Tres ventanas de aviso: ¿Actualizar Lamp Hunt de la versión 1 a la 2? La versión 23 de Field Lamp estaba dañada y ha vuelto la 22, con tus partidas guardadas. Broken Lamp no pudo arrancar, inténtalo de nuevo.">

<sub>Lo que ve en Windows el jugador de un juego instalado: una versión nueva, una versión que resultó dañada y un juego que no arranca. Un programa independiente lo actualizas tú o lo actualiza la tienda.</sub>

### ¿Mi juego tiene que usar la parte de red de Ignis?

No. `fetch`, `WebSocket` y WebRTC funcionan como en cualquier navegador. En un juego terminado, `fetch` y `WebSocket` llegan a los servidores que pongas en `ignis.game.json`; esa lista no limita WebRTC. Nuestras salas y el módulo de seguridad son partes separadas y opcionales para los juegos que las quieran.

### ¿Mi juego puede cargar cosas de internet o tiene que ir todo dentro?

Puede cargar cosas. Tu código va dentro del programa y se comprueba. Los modelos, las texturas, la música y los datos también pueden venir de los servidores de tu lista, si esos servidores lo permiten (CORS); el sellado no comprueba lo que llega de ahí. El jugador solo ve tu juego: ni barra de direcciones, ni pestañas, ni herramientas de desarrollo.

Cargar el propio código del juego desde un servidor no es posible hoy. [Qué más no puede hacer un juego sellado](docs/PACKAGING.md#what-a-sealed-game-cannot-do).

### Con three.js

Pásale tu carpeta a `ignis build` tal como está. Una página con un import map no necesita bundler, y la carpeta que escribe Vite también sirve. Empaquetamos ejemplos oficiales de three.js (versión 181) sin cambiar ni una línea: uno con addons, uno con un modelo Draco, uno con texturas KTX2 y geometría Meshopt, y uno que dibuja con `WebGPURenderer`. Con un build de Vite y otros dos import maps son siete páginas. Como programas arrancan, dibujan y conservan los datos guardados en la versión siguiente: 77 comprobaciones en Windows, con la red cortada, y 63 en macOS.

- Si el import map apunta a otro servidor, el build se detiene y lo dice: añade `--fetch`. Los scripts se descargan una vez a tu programa y se anota un hash de cada uno. Solo descarga scripts: pon los decodificadores en tu carpeta, y también los modelos y las texturas si no vienen de un servidor de tu lista.
- `MeshoptDecoder.useWorkers()` y otros workers creados a partir de texto no funcionan en un juego sellado. Quita esa llamada.

Tu juego no recibe ray tracing ni un upscaler por sí solo. Los llamas desde tu propio código WebGPU o dibujas con nuestro kit. [Buscamos](CONTRIBUTING.md#where-we-look-for-people) un adaptador para three.js.

### Con otro motor

Si tu motor ya te da el build nativo que necesitas, quédate con él. Ignis es para el juego que solo existe en la web, y para el siguiente.

| Motor | Exportaciones web que empaquetamos |
|---|---|
| Unity | Sin compresión, Gzip, Gzip con fallback, Brotli, plantilla PWA, WebGPU |
| Godot 4 | Con hilos, sin hilos, PWA |
| three.js, PlayCanvas | Vite |
| Babylon.js | webpack |

Estas doce pasaron por `ignis build`. En las variantes Gzip, Brotli, PWA y WebGPU de Unity cambiamos antes unas pocas líneas de una exportación pública; las demás no necesitaron ningún otro paso. Como programas arrancan, dibujan, guardan y conservan los datos guardados en la versión siguiente: 142 comprobaciones en Windows, con la red cortada, y 118 en macOS. Como páginas normales, 45 demos públicas de diez motores corrieron en el runtime en los dos sistemas. Sin probar: Unreal Engine, Construct y un gamepad real en estas exportaciones.

## Tiendas

`ignis build my-game --channel steam` escribe la carpeta de subida, `app_build.vdf` y los scripts de los depots, configurados para que la primera ejecución no suba nada. No lo hemos probado con una cuenta real de Steam. Si tienes una app allí y quieres probarlo con nosotros, [escríbenos](CONTRIBUTING.md#game-developers). Para otras tiendas tienes una carpeta normal en Windows y un `.app` en macOS.

**Steam y Epic, en desarrollo.** Tu juego le pide a un solo módulo lo que ofrece la tienda: quién juega (un ticket que tu servidor comprueba), los logros, el idioma e invitar a amigos a una sala. Las mismas líneas de código funcionan en las dos tiendas, y en un sitio web el módulo simplemente dice que no hay tienda. La biblioteca de la tienda corre en un pequeño proceso aparte, así que un crash allí no cierra el juego. Todo esto pasó nuestras pruebas en Windows y macOS con sustitutos de las bibliotecas de las tiendas (mocks) que escribimos nosotros. Ninguna tienda real lo ha visto todavía. El overlay no se dibuja encima del juego. Lo que pide una tienda, las llamadas y la subida: [docs/STORES.md](docs/STORES.md) (en inglés).

## Multijugador y módulo de seguridad

Los dos funcionan hoy en nuestros propios builds de Ignis; ninguno está en la versión preliminar. Su código no es público, porque los detalles ayudarían a quienes atacan juegos. Primero se los damos a unos pocos estudios elegidos. Para probar uno, [rellena este formulario](../../issues/new?template=modules.yml).

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/play-es-dark.svg">
  <img src="docs/assets/play-es-light.svg" alt="Los jugadores en Windows y macOS hablan con tu servidor de juego por UDP cifrado; un jugador en un navegador, por WebSocket. El servidor recibe lo que pulsó cada jugador, decide qué pasa y se lo dice a todos. El módulo de seguridad, una parte opcional, da al servidor una respuesta firmada sobre un jugador.">
</picture></p>

**Multijugador.** Salas para juegos web, en Windows y macOS. Las páginas envían lo que pulsó el jugador y tu servidor de juego decide qué pasa; un proyecto inicial en TypeScript muestra cómo. En Ignis el tráfico es UDP cifrado; en otros navegadores, el mismo código del juego funciona sobre WebSocket. Probamos el motor de red por separado en una red emulada, con 200 objetos en movimiento y con 25 ms de retardo y un 5 % de paquetes perdidos en cada mitad del camino (del jugador al servidor y del servidor al jugador): 99 de cada 100 posiciones tenían como mucho 119 ms de antigüedad. Con 200 clientes de prueba en una sala, todos habían vuelto unos 9 s después de reiniciar el servidor. Todavía faltan el inicio de sesión en juegos terminados, que hoy solo pueden entrar en un servidor abierto a todo el mundo, y las pruebas con jugadores reales en conexiones de internet reales.

**Módulo de seguridad (anti-cheat).** Comprueba todos los archivos del programa antes de arrancar, vigila el juego en marcha por si hay código cambiado o programas ajenos, y da a tu servidor de juego una respuesta firmada sobre el jugador que se conecta. En Windows también puede demostrar, con el chip de seguridad del PC, cómo arrancó el PC. Cuando se cierra el juego, no queda nada suyo en ejecución. En el único PC con Windows 11 que medimos, con un servidor de prueba en el mismo PC, un juego arranca entre 0.3 y 0.4 s más tarde, el módulo usa menos de medio por ciento de un núcleo del procesador y, en 100 arranques normales, no se rechazó a ningún jugador honesto. Pero el 24 de diciembre una prueba nueva encontró un fallo: en algunas situaciones el juego de un jugador honesto se cierra a los 30 segundos más o menos; el arreglo está en pruebas. En macOS todavía no está integrado con el navegador. Ningún programa en la máquina de un jugador puede parar a todos los tramposos, y alguien con control total de su propio PC todavía puede saltarse este: lo que cuenta se tiene que decidir en el servidor del juego.

[Qué hacen las dos partes, cómo medimos y qué falta todavía](docs/MODULES.md).

Aparte de estas dos partes, aquí todo es abierto, y tu juego funciona sin ellas. El módulo de seguridad lo desarrollamos con personas elegidas.

Pensamos usar en el trabajo de seguridad los modelos de OpenAI y Anthropic especializados en seguridad. Es un plan nuestro; ninguna de las dos empresas participa en el proyecto. Buscamos gente con experiencia en seguridad defensiva. Si se te da bien, nos encantará saber de ti: [cómo participar](CONTRIBUTING.md#the-private-security-work).

## Gráficos

<img src="docs/assets/room.jpg" alt="Una habitación soleada: un busto de mármol, libros, una cámara, unas gafas y un frutero sobre una mesa de madera">

<sub>Path tracing del kit en un Chrome 159 sin modificar, en un Mac. Modelos, texturas y cielo: Poly Haven.</sub>

El kit son módulos de JavaScript y shaders: sin paso de build, sin dependencias. No estás obligado a usarlo.

```js
import { createKit, quat } from './kit/index.js';
const kit = await createKit({ canvas, quality: 'auto' });  // mira el navegador y la tarjeta
const world = await kit.load('level.glb');                 // glTF 2.0
const crate = world.add('crate', { rotation: quat.fromAxisAngle([0, 1, 0], 1), scale: 1.2 });
kit.sky = { hdr: 'sky.hdr', sun: { direction: [-0.5, -0.6, -0.4], strength: 1 } };
kit.camera.set({ position: [0, 1.7, 5], target: [0, 1, 0], fov: 60 });
function tick(t) {
  crate.position = [Math.sin(t / 1000), 0, 2]; kit.frame(1 / 60); requestAnimationFrame(tick);
}
requestAnimationFrame(tick);
```

Las ray queries por hardware y los upscalers solo existen en el runtime, y solo para juegos. Sin ellos el kit toma otros caminos, así que los mismos archivos corren en un navegador que tenga WebGPU. Probamos el kit en Chrome 159; Safari, Edge y Firefox son [tareas abiertas](CONTRIBUTING.md#first-tasks).

| Técnica | Dónde | Estado |
|---|---|---|
| Ray queries para tus propios shaders WGSL | Runtime, Windows y macOS | ✅ Ya funciona |
| Super resolution y ray reconstruction de DLSS (SDK 310.9.16) | Runtime, NVIDIA RTX en Windows | ✅ Ya funciona |
| Upscaler (desde macOS 14.4) y denoiser (desde macOS 26) de MetalFX; probados en macOS 27 | Runtime, Apple silicon | ✅ Ya funciona |
| FSR 3.1.6 | Runtime, otras tarjetas en Windows | 🚧 En desarrollo: corre sin instalar nada más, pero nunca se ha probado en una tarjeta AMD o Intel |
| Iluminación con path tracing, en compute shaders o con el hardware de ray tracing de la tarjeta | WebGPU; por hardware, en el runtime | ✅ Ya funciona |
| Iluminación con distance fields, para tarjetas que no pueden trazar suficientes rayos | WebGPU | ✅ Ya funciona |
| Rasterizado con sombras del sol y de lámparas y una cuadrícula de light probes | WebGPU | ✅ Ya funciona |
| Nuestro propio denoiser y upscaler temporal | WebGPU | ✅ Ya funciona |
| Nivel de detalle por clústeres para mallas escaneadas, probado con dos mil millones de triángulos contando cada copia | WebGPU | ✅ Ya funciona |
| Personajes con skinning, blend shapes, mezcla de clips, partículas, vidrio, recortes por alfa (cut-outs) | WebGPU | ✅ Ya funciona |
| Piel, ojos y pelo hebra a hebra | WebGPU | 🚧 En desarrollo, no está en la versión preliminar |

Tarjetas que hemos probado: RTX 5090, L40S, Apple M5 Max y M2 Max. DLSS 5: un experimento, no está en los parches de esta versión preliminar. 88 comprobaciones envían llamadas erróneas y peligrosas a las ray queries y al upscaler: la página recibe un error y no hay ningún crash.

<img src="docs/assets/upscale.jpg" alt="La misma mesa dos veces. Izquierda: dibujada a 2560 por 1440 con nuestro propio denoiser. Derecha: dibujada a 1280 por 720 y reconstruida con ray reconstruction de DLSS.">

<sub>Una escena en movimiento en el runtime, en una RTX 5090. Izquierda: trazada a 2560x1440, con nuestro propio denoiser. Derecha: trazada a 1280x720, con ray reconstruction de DLSS.</sub>

### Personas

El kit dibuja personajes a partir de archivos glTF: mallas con skinning y esqueleto, blend shapes para la cara, clips de animación y texturas. Conserva los cuatro huesos con más peso de cada vértice y rechaza una malla con más de 512 blend shapes.

**MetaHuman.** Exportado como glTF desde Unreal Engine o Blender, un MetaHuman se compone de estas mismas partes, así que el kit debería dibujarlo. Todavía no hemos probado una exportación así. El pelo hebra a hebra, la lógica del rig facial y los materiales por capas de piel y ojos no vienen incluidos. ¿Quieres ser la primera persona en probarlo? Es la [tarea 9](CONTRIBUTING.md#first-tasks). MetaHuman es un producto de Epic Games; este proyecto no tiene ninguna relación con esa empresa.

## ¿Un juego va más rápido o más lento en Ignis?

En un PC potente con una RTX 5090, un juego va más o menos igual de rápido en Ignis que en Chrome y Edge, y Edge es el que arranca con más fluidez. En una máquina con 8 hilos de procesador, un juego da muchos menos tirones (stuttering) en Ignis mientras carga. Esa máquina era un servidor alquilado con una L40S, no un PC de juegos habitual. No hemos medido un PC normal con 8 hilos.

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/speed-es-dark.svg">
  <img src="docs/assets/speed-es-light.svg" alt="Barras de Ignis, Chrome y Edge en dos máquinas. En el PC con una RTX 5090 los frames por segundo son más o menos los mismos, y Edge es el que menos tiempo pierde por tirones. En el servidor con 8 hilos, Ignis pierde mucho menos tiempo por tirones que los otros dos y hace menos frames por segundo mientras compila shaders. Las cifras están en docs/SPEED.md.">
</picture></p>

<details>
<summary>Las cifras en una tabla</summary>

| Máquina | Qué | Ignis | Chrome 159 | Edge 159 | Resultado de Ignis |
|---|---|---|---|---|---|
| RTX 5090 | Juego de rally, 3840×2160: frames por segundo | 169 (168-170) | 167 (166-167) | 167 (166-167) | 1 % más que Chrome y Edge ² |
| RTX 5090 | Juego de rally, 2560×1440: frames por segundo | 282 (270-282) | 270 (266-280) | 270 (268-280) | igual |
| RTX 5090 | Juego de rally, 3840×2160: desde abrir la página hasta el primer frame, s | 7.14 (7.04-7.20) | 6.98 (6.81-7.10) | 7.43 (7.42-7.54) | igual que Chrome, 4 % antes que Edge |
| RTX 5090 | Juego de rally, 2560×1440: tiempo perdido por tirones, ms | 502 (442-565) | 605 (588-662) | 384 (367-408) | 17 % menos que Chrome, 31 % más que Edge |
| RTX 5090 | Juego de rally, 3840×2160: el 1 % de frames más lentos, ms | 17.1 (15.1-20.3) | 16.9 (16.0-21.9) | 13.0 (12.0-14.4) | igual que Chrome, 32 % más largos que en Edge |
| L40S | Juego de rally, 3840×2160: frames por segundo | 112 (110-114) | 102 (101-102) | 102 (100-102) | 10 % más que Chrome, 11 % más que Edge ¹ |
| L40S | Juego de rally, 2560×1440: frames por segundo mientras Ignis todavía compila | 155 (153-158) | 178 (177-183) | 173 (173-184) | 13 % menos que Chrome, 10 % menos que Edge |
| L40S | Juego de rally, 3840×2160: tiempo perdido por tirones, ms | 274 (249-299) | 1687 (919-1784) | 1788 (1002-2164) | 6.2 veces menos que Chrome, 6.5 veces menos que Edge |

</details>

<sub>¹ Esta diferencia la causa el nombre del archivo, no nuestro trabajo: al medir otra vez con los nombres intercambiados, Ignis con el nombre `chrome.exe` hizo 101 frames por segundo, tantos como Chrome en la misma prueba, y Chrome con el nombre `ignis.exe` hizo 110. ² No hemos probado si el nombre del archivo causa también esta diferencia.</sub>

- **Por qué da menos tirones en el servidor:** Ignis compila los shaders con menos prioridad que el trabajo del propio juego, en seis hilos como máximo. Con 8 hilos esto tarda más y, hasta que termina, Ignis hace menos frames por segundo a 2560×1440.
- **Primer frame:** en el PC llega 0.16 s más tarde que en Chrome (mediana). Los rangos se solapan y todavía no sabemos la razón.
- **Cómo medimos:** el juego es [RallyBench: Trollvei 84](https://github.com/matthewthedude/rallybench), de Matthew Abides, con sus archivos sin cambios. Un script empieza el siguiente frame en cuanto termina el anterior, así que un frame aquí no es un frame en la pantalla. Cada ejecución es un primer arranque con las cachés del navegador vacías; no hemos medido un segundo arranque. Después de ver parte de los números cambiamos las filas de tirones para que cuenten la ejecución entera.
- Mediana (mínimo-máximo) de 5 ejecuciones en el PC y 3 en el servidor, el doble con Ignis, el 24 de diciembre de 2026. "Igual" significa que los rangos se solapan. Chrome 159.0.8154.113, Edge 159.0.4402.72 en el PC y 159.0.4402.78 en el servidor, una versión preliminar de Ignis sobre Chromium 159.0.8154.113.
- Esto es una página en el navegador, un juego, dos máquinas. No dice nada de tarjetas AMD o Intel, ni de macOS. Todas las filas, las condiciones y a qué renunciamos: [docs/SPEED.md](docs/SPEED.md).

## Qué falta y qué viene después

Lo siguiente, en un orden que puede cambiar:

1. Un runtime firmado para descargar, con actualizaciones de seguridad.
2. Una primera subida real a Steam y a Epic, con inicio de sesión, logros y amigos. El overlay viene después.
3. Linux y Steam Deck.

Sitios que conocemos donde un juego terminado todavía muestra nuestro nombre: en Windows, el archivo del programa se llama `ignis.exe`, como dice la pestaña Detalles del Administrador de tareas. En un Mac, sus procesos auxiliares se llaman "Ignis Helper" en el Monitor de Actividad. Si los archivos de un juego están tan dañados que no se puede leer su nombre, el aviso lleva el título "Ignis".

También faltan: pruebas en tarjetas AMD e Intel, builds firmados con certificados reales de Windows y Apple, móviles y consolas. Los juegos instalados se actualizan solos en Windows; en un Mac hemos comprobado las partes, todavía no el camino completo. Muchas de nuestras pruebas están escritas para nuestras propias máquinas y aún no están en este repositorio.

## Únete al proyecto

Somos un equipo pequeño, y las listas de arriba muestran dónde necesitamos ayuda. Buscamos:

- desarrolladores de juegos que empaqueten un juego real y nos cuenten qué se rompe
- gente que sepa de gráficos, Chromium, Windows, macOS, Rust o redes
- gente que escriba con claridad
- gente con experiencia en defender software, para el trabajo privado de seguridad

[CONTRIBUTING.md](CONTRIBUTING.md) (en inglés) tiene primeras tareas que no necesitan ninguna de nuestras máquinas. Avisar de que un juego no funciona ya es contribuir: [hay un formulario para eso](../../issues/new?template=game.yml).

¿Encontraste una vulnerabilidad? Por favor, [avísanos en privado](SECURITY.md).

## Cómo está hecho

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/how-es-dark.svg">
  <img src="docs/assets/how-es-light.svg" alt="Tu agente de programación escribe el juego de tu carpeta y lo juega. Con esa carpeta, la herramienta ignis crea una versión web, un juego instalado y un programa. El kit está dentro del juego; el runtime, debajo del juego instalado y del programa. El multijugador y el módulo de seguridad son partes privadas y opcionales.">
</picture></p>

| Carpeta | Qué es |
|---|---|
| [`kit/`](kit/README.md) | El kit gráfico: JavaScript y WGSL |
| [`tool/`](tool/README.md) | El comando `ignis` y el launcher: Rust |
| [`mcp/`](mcp/README.md) | El servidor para agentes: Rust |
| [`browser/`](browser/README.md) | El runtime: [parches](docs/PATCHES.md) para Chromium 159 y el script de compilación |
| [`examples/`](examples/README.md), [`tests/`](tests/README.md) | El juego de rally de Matthew Abides, pequeños ejemplos nuestros; páginas que prueban el runtime |
| [`docs/`](docs/START.md) | [Primera hora](docs/START.md), [gráficos](docs/GRAPHICS.md), [empaquetado](docs/PACKAGING.md), [tiendas](docs/STORES.md), [parches](docs/PATCHES.md), [velocidad](docs/SPEED.md) (todo en inglés) |

## Licencia

[BSD 3-Clause](LICENSE) para nuestro propio trabajo. El juego de [`examples/rallybench/game/`](examples/rallybench/README.md) es de Matthew Abides y conserva sus propias licencias. Los parches cambian Chromium, que tiene sus propias licencias. DLSS, FSR y MetalFX son de NVIDIA, AMD y Apple y no forman parte de este repositorio; el script de compilación descarga los dos primeros.
