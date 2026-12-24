# Your first hour with Ignis

Ignis is an engine for 3D web games. Your game is an ordinary folder of HTML, JavaScript and files. We test it
in Chrome 159; it is written for every browser with WebGPU. The Ignis runtime, a browser made from Chromium for games,
adds hardware ray query and an upscaler where the computer has them, and turns the folder into a program of its own.

## What you need

- [Rust](https://rustup.rs) 1.98 or newer (`rustup update`). On macOS also Apple's command line tools
  (`xcode-select --install`), on Windows the C++ build tools that Rust asks for.
- The `ignis` tool on your PATH. In the folder of this repository: `cargo install --locked --path tool/build --bin ignis`.
- For steps 5 and 6 the Ignis runtime. **There is no download yet**; building it takes hours and about 100 GB
  (`browser/README.md`). On macOS move the finished `Ignis.app` to `/Applications`. On Windows set `IGNIS_BROWSER` to
  `ignis.exe` in the folder `Ignis` that the build leaves, for example
  `$env:IGNIS_BROWSER = "C:\ignis\Ignis\ignis.exe"`.
- Without the runtime you can do steps 1 to 4 in Chrome: set `IGNIS_BROWSER` to it first, on macOS
  `export IGNIS_BROWSER="/Applications/Google Chrome.app"`, in PowerShell
  `$env:IGNIS_BROWSER = "C:\Program Files\Google\Chrome\Application\chrome.exe"`.
- JavaScript, and a little 3D.

The commands are the same on macOS and Windows where nothing else is said.

## You already have a three.js game

A folder with an `index.html` (an import map is fine), or the `dist/` of your Vite build:

```sh
ignis check my-game     # what would not work, with the file and the line
ignis run my-game       # play it under the rules of a program
ignis build my-game     # your program, in my-game-ignis/dist/
```

Your files are not changed. If the page takes three.js from a CDN, add `--fetch` to these commands: it is
downloaded once into your program. `PACKAGING.md` says what the tool fits and what it cannot. Otherwise start here:

## 1. A new game

```sh
ignis new my-game
ignis check my-game
```
```text
a new game in my-game
ok: nothing found that would fail in a sealed package
```

| File | What it is |
|---|---|
| `web/index.html` | the page |
| `web/game.js` | the scene, walking, collecting: start here |
| `web/figure.js` | the character, made of boxes |
| `web/sound.js` | sounds made in code |
| `web/save.js` | the saved game |
| `web/kit/` | the graphics library that draws the scene (`web/kit/README.md`) |
| `ignis.game.json`, `icon.png` | name, id, version, icon |

There is no build step: the browser loads the files as they are.

## 2. Play it, change it

```sh
ignis run my-game
```

The browser opens with the game. Walk with WASD or the arrow keys and collect the lamps (a click or a key starts
the sound). The terminal shows what the page says:

```text
ignis run: http://127.0.0.1:8390/
Save a file to load the game again.
start 1, lamps 0
ray query: yes
```

The last part of that line says what your computer gave the game. Without hardware ray tracing it says
`ray query: no`, and the game looks a little different but plays the same.

Now open `web/game.js`, change the colour of the walls from `[0.7, 0.25, 0.15]` to `[0.15, 0.6, 0.2]` and save.
The terminal says `reload`, the walls are green, and the start number went up: the game saved and came back.

Make a mistake on purpose: add the line `oops();` at the end of `web/game.js` and save.

```text
reload
ReferenceError: oops is not defined
```

Remove the line. `Ctrl+C` in the terminal ends `ignis run`.

## 3. The same files in another browser

Close the game's browser window first. On macOS:

```sh
ignis run my-game --browser "/Applications/Google Chrome.app"
```

On Windows: `--browser "C:\Program Files\Google\Chrome\Application\chrome.exe"`.

```text
ray query: no
```

The game never asks which browser it runs in. It asks what the graphics device can do and uses that
(`GRAPHICS.md`). Any web server can serve `web/` to your players.

## 4. What a program refuses

A game that is built into a program lives under stricter rules than a web page: no script written inside the
page, nothing loaded from another address, no service worker. `ignis run` applies these rules while you work.
`ignis check` reads the files and names the line. Try it: add the line `<script>alert(1)</script>` to
`web/index.html`.

```sh
ignis check my-game
```
```text
web/index.html:12: a sealed game runs no script written inside the page
```

Remove the line again.

## 5. Build your program

```sh
ignis build my-game
```
```text
built com.example.my-game version 1
NEW SIGNING KEY
your program:
to install in the Ignis browser:
```

The first build takes a minute or two more, because it compiles the small program that starts your game.
It takes the runtime on your computer, `IGNIS_BROWSER` or the installed one, and puts it into your program.

**Back up `my-game/my-game.secret` now.** It is the key of your game. Without it you can never update the game,
and your players lose their saves. Do not give it to anybody and do not put it in a public repository.

Start your program. On macOS:

```sh
open my-game/dist/v1/macos/my-game.app
```

On Windows: `my-game\dist\v1\windows\my-game.exe`.

It has its own window and no address bar or developer tools. Close it, open it again: the save is there
(it is a save of its own; the one from `ignis run` belongs to the browser).

## 6. As an installed game

A player who already has Ignis needs only one file, `my-game/dist/v1/my-game.swbn`. On macOS:

```sh
open -na Ignis --args --ignis-install-game="$PWD/my-game/dist/v1/my-game.swbn"
```

On Windows, with the runtime of step 5:

```powershell
& "$env:IGNIS_BROWSER" --ignis-install-game="$PWD\my-game\dist\v1\my-game.swbn"
```

In a Command Prompt (`cmd`) instead of PowerShell:

```bat
"%IGNIS_BROWSER%" --ignis-install-game="%CD%\my-game\dist\v1\my-game.swbn"
```

Ignis shows what the game is and asks before it installs it. The game then has its own window and icon.
To update it, open the newer file the same way, or let Ignis look for new versions by itself: see `PACKAGING.md`.

## Next

- `GRAPHICS.md`: ray query, denoiser, upscaler.
- `PACKAGING.md`: versions, updates, saves, signing.
- `STORES.md`: a build for Steam or the Epic Games Store (in progress).
