<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/banner-dark.jpg">
    <img src="docs/assets/banner-light.jpg" alt="Ignis. Build your game with web technology. Release it as a program of its own.">
  </picture>
</h1>

**English** | [한국어](README.ko.md) | [日本語](README.ja.md) | [简体中文](README.zh.md) | [हिन्दी](README.hi.md) | [Español](README.es.md) | [Français](README.fr.md) | [Deutsch](README.de.md)

Your coding agent can already write a whole game in JavaScript. Ignis turns that folder into a program for Windows and macOS, with a window, an icon and saves of its own.

<a href="docs/assets/app.mp4"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/hero.jpg"><source type="image/avif" srcset="docs/assets/app.avif"><img src="docs/assets/app.webp" width="100%" alt="A Windows desktop. The icon &quot;Trollvei 84&quot; is double-clicked, and a rally game opens in a window of its own: its name in the title bar, its icon in the taskbar. The car drives through a wet autumn forest, first in the window and then on the whole screen, seen from the driver's seat and from behind. At the end the window is closed and the desktop is empty again."></picture></a>

<sub>[RallyBench: Trollvei 84](https://github.com/matthewthedude/rallybench) by [Matthew Abides](https://x.com/matthewabides), made with Claude Opus, as a Windows program built with Ignis. The film is a recording of the screen of a rented Windows machine with an NVIDIA L40S. The sound, the waits and parts of the drive are cut out, and a script moves the mouse and presses the keys ([download the film](https://github.com/seyoon-han/ignis/raw/main/docs/assets/app.mp4)). The game is their work, not ours ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)).</sub>

One person and a coding agent made this game for the browser and published it on 22 December 2026. Its author [writes](https://github.com/matthewthedude/rallybench#how-it-was-made):

> Everything here was made by Claude Opus, Anthropic's AI model, working in Claude Code and directed by Matthew Abides: the film, the renderer, the physics, the sound, the letters of the menu. There is no game engine behind it.

We changed none of its files. `ignis build` made the program in the film. The author has no part in Ignis and has not endorsed it.

**[Play it in your browser](https://rallybenchbymatthewabides.xyz)**, on the author's own page, or **[make the program yourself](examples/rallybench/)**.

<a href="docs/assets/person-moving.mp4"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/person.jpg"><source type="image/avif" srcset="docs/assets/person-moving.avif"><img src="docs/assets/person-moving.webp" width="100%" alt="A digital woman with short dark curls and freckles, in a grey knitted sweater, in warm light from a window. She turns her head from the side towards us and blinks twice, and her curls follow."></picture></a>

<sub>A digital person in motion, rendered in a trial build of our browser ([download the film in 1440p](https://github.com/seyoon-han/ignis/raw/main/docs/assets/person-moving.mp4), 7 MB). Every frame is as the page drew it, saved one at a time. Run live on an RTX 5090, the page kept 60 frames a second at 2560×1440 after one short hitch at the start. This is an experiment: neither DLSS 5 nor the drawing of her skin, eyes and hair is in this preview.</sub>

> [!IMPORTANT]
> **This is a preview.** Making a game and playing it in Chrome takes minutes. Turning it into a program needs our runtime, and there is no download yet: you build it once from source (about 100 GB of disk, 32 GB of memory, several hours). The runtime does not update itself yet and gives no warning about phishing sites, so use it for your games and not as your everyday browser.

This project keeps growing, and we are looking for people who want to build it with us: [Join us](#join-us).

## Why the web

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/way-dark.svg">
  <img src="docs/assets/way-light.svg" alt="A drawing. Your coding agent writes and plays your game folder. The command ignis build makes of it a web page, a Windows program and a macOS program: these work today. Steam and the Epic Games Store are in progress. Linux and Steam Deck are planned.">
</picture></p>

Coding agents already write whole games in three.js. The big engines were made for people who work by hand in an editor, and a small team whose agent writes the code does not need most of that. What such a team is missing is the last part: a way to turn the folder into something it can release. That is what Ignis is for. We make it for small and mid-sized studios and independent developers.

This is our view, from our own work. The reasons are easy to check:

- The whole game is text in one folder, next to its models and sounds. An agent can read and change all of it.
- Save a file and the running game loads again.
- The agent can start the game, look at it, press keys and read the errors [by itself](#let-your-agent-play-it).
- You choose the library: three.js, Babylon.js, PlayCanvas, our kit, or none.
- One folder serves the web, Windows and macOS. There is no second code base.
- Ignis is free under the BSD licence and takes no share of your sales. Your game stays an ordinary web folder that you can take elsewhere.

## Start in Chrome

You need [Rust](https://rustup.rs), the compiler tools it asks for, and Chrome. In a copy of this repository (about 235 MB to download, nearly all of it the rally game):

```sh
cargo install --locked --path tool/build --bin ignis
ignis new my-game
ignis run my-game --browser "/Applications/Google Chrome.app"
```

On Windows the browser is `"C:\Program Files\Google\Chrome\Application\chrome.exe"`. You get a small 3D scene to walk through. Change `my-game/web/game.js`, save, and it loads again; errors show in the terminal. Or tell your agent what to build in that folder.

The step from folder to program needs the runtime. You build it from Chromium with [our patches](docs/PATCHES.md), and [`browser/build`](browser/README.md) has one command for that. We have gone the whole way from an empty folder once, on Linux, building for Windows. That took 20 minutes with 96 processor threads; expect several hours on an ordinary PC. We have not done it on Windows itself or on a Mac yet, so tell us where it stops. After that, [your first hour](docs/START.md) goes on to an installed game.

## Let your agent play it

`ignis-mcp` is a small server for the Model Context Protocol. With it an agent opens your game in Chrome or in Ignis, takes pictures, presses keys, moves a locked mouse or a gamepad, reads the console, and looks into a frame: passes, draw calls, shaders. It works today on Windows and macOS.

One real session: the agent was asked to turn the start project into a walled garden in the evening, with lanterns that light up when the player reaches them. It wrote the code, opened the game and walked to the first lantern with the keys. Its own pictures showed that the evening was too bright and that slabs of the path lay inside each other, so it repaired both. Then it walked to the other lanterns, read `lamps 5 of 5` on the page, and made a macOS program with `ignis build`. [The whole record](docs/agent-session.txt).

The server is off until you start it. Each agent has a token of its own and sees only its own tabs, and it cannot look into a finished, sealed game. 115 checks pass on macOS and 110 on Windows; of 19 attacks by hostile pages, none gets through. [How to set it up](mcp/README.md).

## What a web game lacks against a native build

| The gap | What Ignis does | State |
|---|---|---|
| Anyone can change the files | Signs them into one package. Every part is checked before its first use, also while the game runs. The files can still be read. | ✅ Works today |
| A tab in somebody's browser | Makes a program with its own window, icon and name, for Windows and macOS | ✅ Works today |
| Saves go when the browser is cleaned | Gives each program its own data folder. Saves stay when a new version comes. In 96 cases of locked files, damaged files and full disks, the runtime deleted none. | ✅ Works today |
| Every upload changes the game under the player | For players who have Ignis: installs the game in versions, checks the whole file first, and goes back to the version before if the new one is damaged. 53 checks on Windows and 47 on macOS, with real windows. | ✅ Works today |
| No hardware ray tracing, no upscaler | Adds both to WebGPU: ray queries in your shaders, and DLSS or MetalFX behind one call | ✅ Works today, [tested on few cards](#graphics) |
| A blank screen while shaders compile | The kit starts with simpler light and changes over once, when the rest is ready | ✅ Works today |
| No way into a shop | Writes the folder and the scripts for an upload to Steam or Epic | 🚧 In progress: [never tried with a real account](#shops) |
| No shop login, achievements or friends | One small set of calls in JavaScript for both shops: login, achievements, inviting friends into a room | 🚧 In progress: [tested with stand-ins, not yet with the real shops](#shops) |
| Multiplayer on a WebSocket: one lost packet holds up the rest | Rooms for web games, encrypted, over UDP. Your game server decides what is true. | 🔒 [Works in our builds](#multiplayer-and-the-security-module), private |
| No anti-cheat | An optional security module: checks the game before and while it runs, and answers your game server | 🔒 [Works in our builds on Windows](#multiplayer-and-the-security-module), private |

✅ *Works today*: the code is here and passed our tests. Some of those tests still run only on our own machines. Programs, installed games, ray queries and upscalers need the runtime. 🔒 *Works in our builds*: it runs and passed our tests there, but it is not in the preview and its code is not public; you can ask to try it. 🚧 *In progress*: code exists, but it is not in the preview or not proven.

## Why not Electron?

If you need a window around a web page, or Steam achievements this month, use Electron. It is mature and has plugins for that.

Ignis changes the browser engine itself. Your shaders get hardware ray queries, and DLSS or MetalFX is one call in WebGPU. The rest of the table you could put together by hand; here one command signs the package, gives the program its own data folder and closes the developer tools, and an agent can play the game while you build it. The price today is that you build the runtime yourself.

## A program of its own

```sh
ignis build my-game
```

This makes two things: a program that carries the runtime, and one small file for players who already have Ignis. Tested on x64 Windows (Windows Server, the graphics also on Windows 11) and on Apple silicon with macOS 27.

One folder, two ways: the rally game at the top of this page is a [web page](https://rallybenchbymatthewabides.xyz) for everybody with a browser, and from the same files a Windows program with its own window, icon and place in the taskbar. [The steps](examples/rallybench/). While somebody plays such a program, the screen stays on, also when only a gamepad is used.

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/seal-dark.svg">
  <img src="docs/assets/seal-light.svg" alt="Four steps. You sign with a key that only you hold. At the start the launcher checks the runtime. While the game runs, each part is checked before its first use. If a part was changed, the runtime ends the game.">
</picture></p>

**What sealed means.** The game's files are signed with a key that only you hold. The launcher checks the runtime at the start. The runtime checks each part of the game before its first use and ends the game if a part was changed. There is no address bar, no developer tools and no extensions. On each system we tried 25 start options, environment values and policies that work on an ordinary app window; none has an effect on a sealed game. The game reaches only the servers you list (WebRTC is not limited by that list).

**What it does not mean.** Your files are not hidden: a person with the program can read them. Each part is checked once, before its first use, and memory is not checked. The computer belongs to the player, so decide on your server what counts, such as scores, money and items.

A program is large, because it carries a browser engine: about 600 MB on disk on Windows and 380 MB on macOS. You build the Windows program on Windows and the macOS program on a Mac, and you sign both with your own certificates. A program keeps the engine it was built with until you build it again. [Versions, saves and signing](docs/PACKAGING.md).

<img src="docs/assets/updates.png" alt="Three message windows: Update Lamp Hunt from 1 to 2? Version 23 of Field Lamp was damaged, version 22 is back, with your saves. Broken Lamp could not start, try again.">

<sub>What a player of an installed game sees on Windows: a new version, a version that turned out damaged, and a game that does not start. A program of its own is updated by you or by the shop.</sub>

### Does my game have to use your networking?

No. `fetch`, `WebSocket` and WebRTC work as in any browser. In a finished game, `fetch` and `WebSocket` reach the servers you list in `ignis.game.json`; WebRTC is not limited by that list. Our rooms and the security module are separate, optional parts for games that want them.

### Can my game load things online, or must everything be inside?

It can load things. Your code is inside the program and is checked. Models, textures, music and data can also come from the servers you list, if those servers allow it (CORS); what comes from there is not checked by the seal. The player sees only your game: no address bar, no tabs, no developer tools.

Loading the game's code itself from a server is not offered today. [What else a sealed game cannot do](docs/PACKAGING.md#what-a-sealed-game-cannot-do).

### With three.js

Give `ignis build` your folder as it is. A page with an import map needs no bundler, and the folder that Vite writes works too. We packed official three.js examples (release 181) without changing a line: one with addons, one with a Draco model, one with KTX2 textures and Meshopt geometry, and one that draws with `WebGPURenderer`. With a Vite build and two other import maps that makes seven pages. As programs they start, draw, and keep the save in the next version: 77 checks on Windows, with the network shut, and 63 on macOS.

- If the import map points at another server, the build stops and says so: add `--fetch`. The scripts are downloaded once into your program, and a hash of each is recorded. It takes only scripts: put decoders into your folder, and models and textures too if they do not come from a server in your list.
- `MeshoptDecoder.useWorkers()` and other workers made from text do not work in a sealed game. Leave that call out.

Your game does not get ray tracing or an upscaler by itself. You call them from your own WebGPU code, or draw with our kit. An adapter for three.js is [wanted](CONTRIBUTING.md#where-we-look-for-people).

### With another engine

If your engine already gives you the native build you need, keep it. Ignis is for the game that exists only for the web, and for the next one.

| Engine | Web exports we packed |
|---|---|
| Unity | Without compression, Gzip, Gzip with fallback, Brotli, PWA template, WebGPU |
| Godot 4 | With threads, without threads, PWA |
| three.js, PlayCanvas | Vite |
| Babylon.js | webpack |

These twelve went through `ignis build`. For Unity's Gzip, Brotli, PWA and WebGPU kinds we first changed a few lines of a public export; the others needed no other step. As programs they start, draw, save, and keep the save in the next version: 142 checks on Windows, with the network shut, and 118 on macOS. As ordinary pages, 45 public demos of ten engines ran in the runtime on both systems. Not tested: Unreal Engine, Construct, and a real gamepad in these exports.

## Shops

`ignis build my-game --channel steam` writes the upload folder, `app_build.vdf` and the depot scripts, set so that a first run uploads nothing. We have not tried it with a real Steam account. If you have an app there and would try it with us, [tell us](CONTRIBUTING.md#game-developers). For other shops you have an ordinary folder on Windows and an `.app` on macOS.

**Steam and Epic, in progress.** Your game asks one module for the shop: who is playing (a ticket that your server checks), achievements, the language, and inviting friends into a room. The same lines of code work in both shops, and on a website the module simply says that there is no shop. The shop's library runs in a small process of its own, so a crash there does not end the game. All of this passed our tests on Windows and macOS with stand-ins that we wrote for the shops' libraries. No real shop has seen it yet. The overlay is not drawn over the game. What a shop asks of you, the calls and the upload: [docs/STORES.md](docs/STORES.md).

## Multiplayer and the security module

Both run today in our own builds of Ignis; neither is in the preview. Their code is not public, because details would help people who attack games. We give them to a few selected studios first. To try one, [fill in this form](../../issues/new?template=modules.yml).

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/play-dark.svg">
  <img src="docs/assets/play-light.svg" alt="Players on Windows and macOS talk to your game server over encrypted UDP, a player in a browser over WebSocket. The server gets what each player pressed, decides what happens and tells everybody. The security module, an optional part, gives the server a signed answer about a player.">
</picture></p>

**Multiplayer.** Rooms for web games, on Windows and macOS. Pages send what the player pressed, and your game server decides what happens; a start project in TypeScript shows how. In Ignis the traffic is encrypted UDP; in other browsers the same game code plays over WebSocket. We tested the engine alone on an emulated network, with 200 moving objects and with 25 ms delay and 5 % lost packets on each half of the way: 99 of 100 positions were at most 119 ms old. With 200 test clients in one room, all were back about 9 s after a restart of the server. Still to come: logins in finished games, which today can only join a server that is open to everybody, and real players on real internet lines.

**Security module (anti-cheat).** It checks every file of the program before the start, watches the running game for changed code and foreign programs, and gives your game server a signed answer about a player who connects. On Windows it can also prove with the PC's security chip how the PC was started. Nothing of it keeps running when the game is closed. On the one Windows 11 PC we measured, with a test server on the same PC, a game starts 0.3 to 0.4 s later, the module takes under half a percent of one processor core, and in 100 normal starts no honest player was refused. But on 24 December a new test found a fault: in some situations an honest game is ended after about 30 seconds; the repair is in test. On macOS it is not joined to the browser yet. No program on a player's computer can stop every cheater, and somebody with full control of their own PC can still get past this one: what counts has to be decided on the game's server.

[What both parts do, how we measured, and what is still missing](docs/MODULES.md).

Apart from these two parts, everything here is open, and your game runs without them. We develop the security module with selected people.

We plan to use the security-focused models of OpenAI and Anthropic in the security work. That is our plan; neither company takes part in the project. We are looking for people with experience in defending software. If you are good at this, we would be glad to hear from you: [how to join](CONTRIBUTING.md#the-private-security-work).

## Graphics

<img src="docs/assets/room.jpg" alt="A sunlit room: a marble bust, books, a camera, glasses and a bowl of fruit on a wooden table">

<sub>Path traced by the kit in an unchanged Chrome 159 on a Mac. Models, textures and sky: Poly Haven.</sub>

The kit is JavaScript modules and shaders: no build step, no dependencies. You do not have to use it.

```js
import { createKit, quat } from './kit/index.js';
const kit = await createKit({ canvas, quality: 'auto' });  // looks at the browser and the card
const world = await kit.load('level.glb');                 // glTF 2.0
const crate = world.add('crate', { rotation: quat.fromAxisAngle([0, 1, 0], 1), scale: 1.2 });
kit.sky = { hdr: 'sky.hdr', sun: { direction: [-0.5, -0.6, -0.4], strength: 1 } };
kit.camera.set({ position: [0, 1.7, 5], target: [0, 1, 0], fov: 60 });
function tick(t) {
  crate.position = [Math.sin(t / 1000), 0, 2]; kit.frame(1 / 60); requestAnimationFrame(tick);
}
requestAnimationFrame(tick);
```

Hardware ray queries and the upscalers exist only in the runtime, and only for games. Without them the kit takes other ways, so the same files run in a browser that has WebGPU. We tested the kit in Chrome 159; Safari, Edge and Firefox are [open tasks](CONTRIBUTING.md#first-tasks).

| Technique | Where | State |
|---|---|---|
| Ray queries for your own WGSL shaders | Runtime, Windows and macOS | ✅ Works today |
| DLSS super resolution and ray reconstruction (SDK 310.9.16) | Runtime, NVIDIA RTX on Windows | ✅ Works today |
| MetalFX upscaler (from macOS 14.4) and denoiser (from macOS 26); tested on macOS 27 | Runtime, Apple silicon | ✅ Works today |
| FSR 3.1.6 | Runtime, other cards on Windows | 🚧 In progress: runs with nothing else installed, but never tried on an AMD or Intel card |
| Path traced light, in compute shaders or with the card's ray tracing hardware | WebGPU; hardware in the runtime | ✅ Works today |
| Distance field light, for cards that cannot trace enough rays | WebGPU | ✅ Works today |
| Raster with sun and lamp shadows and a grid of light probes | WebGPU | ✅ Works today |
| Our own denoiser and temporal upscaler | WebGPU | ✅ Works today |
| Cluster level of detail for scanned meshes, tried with two billion triangles counting every copy | WebGPU | ✅ Works today |
| Skinned characters, blend shapes, clip blending, particles, glass, cut-outs | WebGPU | ✅ Works today |
| Skin, eyes and strand hair | WebGPU | 🚧 In progress, not in the preview |

Cards we have tested: RTX 5090, L40S, Apple M5 Max and M2 Max. DLSS 5: an experiment, not in the patches of this preview. 88 checks send wrong and dangerous calls to the ray queries and the upscaler: the page gets an error, and nothing crashes.

<img src="docs/assets/upscale.jpg" alt="The same table twice. Left: drawn at 2560 by 1440 with our own denoiser. Right: drawn at 1280 by 720 and rebuilt with DLSS ray reconstruction.">

<sub>One moving scene in the runtime, on an RTX 5090. Left: 2560x1440 traced, our own denoiser. Right: 1280x720 traced, DLSS ray reconstruction.</sub>

### People

The kit draws characters from glTF files: skinned meshes with a skeleton, blend shapes for the face, animation clips and textures. It keeps the four strongest bones of each point and refuses a mesh with more than 512 blend shapes.

**MetaHuman.** Exported as glTF by Unreal Engine or Blender, a MetaHuman consists of these same parts, so the kit should draw it. We have not tried such an export yet. The strand hair, the logic of the face rig and the layered skin and eye materials do not come along. Want to be the first? It is [task 9](CONTRIBUTING.md#first-tasks). MetaHuman is a product of Epic Games; this project has no connection with them.

## Is a game faster or slower in Ignis?

On a strong PC with an RTX 5090, a game runs about as fast in Ignis as in Chrome and Edge, and Edge starts most smoothly. On a computer with 8 processor threads, a game stutters much less in Ignis while it loads. That computer was one rented server with an L40S, not a usual gaming PC. We have not measured an ordinary PC with 8 threads.

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/speed-dark.svg">
  <img src="docs/assets/speed-light.svg" alt="Bars for Ignis, Chrome and Edge on two computers. On the PC with an RTX 5090 the frames per second are about the same, and Edge loses the least time to stutter. On the server with 8 threads Ignis loses far less time to stutter than both, and makes fewer frames per second while it compiles shaders. The figures are in docs/SPEED.md.">
</picture></p>

<details>
<summary>The figures as a table</summary>

| Computer | What | Ignis | Chrome 159 | Edge 159 | Result for Ignis |
|---|---|---|---|---|---|
| RTX 5090 | Rally game, 3840×2160: frames per second | 169 (168-170) | 167 (166-167) | 167 (166-167) | 1 % higher than Chrome and Edge ² |
| RTX 5090 | Rally game, 2560×1440: frames per second | 282 (270-282) | 270 (266-280) | 270 (268-280) | the same |
| RTX 5090 | Rally game, 3840×2160: from opening the page to the first frame, s | 7.14 (7.04-7.20) | 6.98 (6.81-7.10) | 7.43 (7.42-7.54) | the same as Chrome, 4 % earlier than Edge |
| RTX 5090 | Rally game, 2560×1440: time lost to stutter, ms | 502 (442-565) | 605 (588-662) | 384 (367-408) | 17 % less than Chrome, 31 % more than Edge |
| RTX 5090 | Rally game, 3840×2160: slowest 1 % of the frames, ms | 17.1 (15.1-20.3) | 16.9 (16.0-21.9) | 13.0 (12.0-14.4) | the same as Chrome, 32 % longer than Edge |
| L40S | Rally game, 3840×2160: frames per second | 112 (110-114) | 102 (101-102) | 102 (100-102) | 10 % higher than Chrome, 11 % higher than Edge ¹ |
| L40S | Rally game, 2560×1440: frames per second while Ignis is still compiling | 155 (153-158) | 178 (177-183) | 173 (173-184) | 13 % lower than Chrome, 10 % lower than Edge |
| L40S | Rally game, 3840×2160: time lost to stutter, ms | 274 (249-299) | 1687 (919-1784) | 1788 (1002-2164) | 6.2 times less than Chrome, 6.5 times less than Edge |

</details>

<sub>¹ The file name makes this difference, not our work: when we measured again with the names exchanged, Ignis named `chrome.exe` made 101 frames per second, as many as Chrome in the same test, and Chrome named `ignis.exe` made 110. ² We have not tested whether the file name makes this difference, too.</sub>

- **Why it stutters less on the server:** Ignis compiles shaders at a lower priority than the game's own work, on at most six threads. With 8 threads this takes longer, and until it is done Ignis makes fewer frames per second at 2560×1440.
- **First frame:** on the PC it comes 0.16 s later than in Chrome (median). The ranges overlap, and we do not know the reason yet.
- **How we measured:** the game is [RallyBench: Trollvei 84](https://github.com/matthewthedude/rallybench) by Matthew Abides, its files unchanged. A script starts the next frame as soon as the last one is done, so a frame here is not a frame on the screen. Every run is a first start with empty browser caches; we have not measured a second start. After seeing part of the numbers we changed the stutter rows to count the whole run.
- Median (lowest-highest) of 5 runs on the PC and 3 on the server, Ignis twice as many, on 24 December 2026. "The same" means that the ranges overlap. Chrome 159.0.8154.113, Edge 159.0.4402.72 on the PC and 159.0.4402.78 on the server, an Ignis preview on Chromium 159.0.8154.113.
- This is a page in the browser, one game, two computers. It says nothing about AMD or Intel cards, or macOS. All rows, the conditions and what we gave up: [docs/SPEED.md](docs/SPEED.md).

## What is missing, and what comes next

Next, in an order that can change:

1. A signed runtime to download, with security updates.
2. A first real upload to Steam and to Epic, with login, achievements and friends. The overlay comes after that.
3. Linux and Steam Deck.

Places we know of where a finished game still shows our name: on Windows its program file is called `ignis.exe`, as the Details tab of Task Manager says. On a Mac its helper processes are called "Ignis Helper" in Activity Monitor. If the files of a game are so damaged that its name cannot be read, the message about it is titled "Ignis".

Also missing: tests on AMD and Intel cards, builds signed with real Windows and Apple certificates, phones and consoles. Installed games update by themselves on Windows; on a Mac we have proven the parts, not yet the whole way. Many of our tests are written for our own machines and are not in this repository yet.

## Join us

We are a small team, and the lists above show where we need help. We look for:

- game developers who pack a real game and tell us what breaks
- people who know graphics, Chromium, Windows, macOS, Rust or networking
- people who write clearly
- people with experience in defending software, for the private security work

[CONTRIBUTING.md](CONTRIBUTING.md) has first tasks that need none of our machines. A report that a game does not run is a contribution: [there is a form for it](../../issues/new?template=game.yml).

Found a security hole? Please [report it in private](SECURITY.md).

## How it is built

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/how-dark.svg">
  <img src="docs/assets/how-light.svg" alt="Your coding agent writes and plays your game folder. The ignis tool makes of it a web version, an installed game and a program. The kit is inside the game, the runtime under the installed game and the program. Multiplayer and the security module are private, optional parts.">
</picture></p>

| Folder | What it is |
|---|---|
| [`kit/`](kit/README.md) | The graphics kit: JavaScript and WGSL |
| [`tool/`](tool/README.md) | The `ignis` command and the launcher: Rust |
| [`mcp/`](mcp/README.md) | The server for agents: Rust |
| [`browser/`](browser/README.md) | The runtime: [patches](docs/PATCHES.md) for Chromium 159 and the build script |
| [`examples/`](examples/README.md), [`tests/`](tests/README.md) | The rally game by Matthew Abides, small examples of ours; pages that test the runtime |
| [`docs/`](docs/START.md) | [First hour](docs/START.md), [graphics](docs/GRAPHICS.md), [packaging](docs/PACKAGING.md), [shops](docs/STORES.md), [patches](docs/PATCHES.md), [speed](docs/SPEED.md) |

## Licence

[BSD 3-Clause](LICENSE) for our own work. The game in [`examples/rallybench/game/`](examples/rallybench/README.md) belongs to Matthew Abides and keeps its own licences. The patches change Chromium, which has licences of its own. DLSS, FSR and MetalFX belong to NVIDIA, AMD and Apple and are not part of this repository; the build script fetches the first two.
