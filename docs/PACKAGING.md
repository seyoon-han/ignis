# Packaging: from your folder to your players

## Three ways

| Way | What you give out | What the player needs | A new version reaches them |
|---|---|---|---|
| Web page | the folder `web/`, on your server | a browser with WebGPU, if the game draws with the kit | when you upload it |
| Installed game | one file, `<program>.swbn` | Ignis | open the newer file, or by itself (proven on Windows; on a Mac only in parts), see Versions |
| Program | `windows/` or `macos/<program>.app` | nothing else | when you give them the new program |

`ignis build my-game` makes the last two at once, in `my-game/dist/v<version>/`, with `build-report.json`,
which lists every file and what is still left for you to do. It builds for the system it runs on: run it once
on Windows and once on macOS.

## You have a finished web export

Point the tool at the folder your engine or bundler wrote (the one with `index.html`). Nothing to change first:

```sh
ignis run my-export       # play it in Ignis
ignis build my-export     # make the program and the installable file
```

Everything the tool makes goes into **`my-export-ignis/`** beside it: the settings (`ignis.game.json`), the icon,
the signing key and `dist/`. Name and icon are taken from your site's web app manifest where it has one; else the
name comes from your page's title and the icon is one to replace. Keep that folder and back up the key. Your export
folder is never written to.

To keep the settings somewhere else (beside a project that you do not want to touch, say), name the file:
`ignis build game/dist --game ignis.game.json`. The key and `dist/` then go beside that file, and a `.gitignore` for them if that folder has none.

**The next release:** export into the same folder again, raise `version` in `my-export-ignis/ignis.game.json`, and
run `ignis build my-export`. Players keep their saves.

What the tool fits, on a copy, and prints as `fitted:` lines: script written inside the page moves into files, an
import map is resolved into the files that import, the decoder workers of three.js become files, functions that a
decoder makes from text become ordinary functions, and a Trusted Types policy is added that lets your game's own
script addresses and HTML through. No rule of the seal is loosened. If something cannot be fitted, the build stops and says what to do.

A script, style sheet or font from a CDN stops the build: put the file into the export and point at it. So does an
export made to lie in a folder of a web server (`/my-game/...` addresses): export with relative addresses.

### three.js without a build step

A folder with an `index.html`, an import map and your modules works as it is:

```html
<script type="importmap">
{ "imports": { "three": "./build/three.module.js", "three/addons/": "./jsm/" } }
</script>
```

- A sealed game runs no script written inside a page, and an import map is one. The tool points every `import`
  of your files at its file, in the copy, and takes the map out. The map may also lie in a file
  (`<script type="importmap" src="map.json">`), and it may use `scopes`. An `import()` whose name is put together
  while the game runs is resolved by a small script that the tool adds.
- With `node_modules` beside your page, give the project folder itself: the tool takes the packages that your
  files name.
- A map that points at another server (unpkg, jsdelivr, esm.sh) stops the build, since a sealed game loads no
  script from elsewhere. Either put those files into the folder and point the map at them, or build with
  `ignis build my-game --fetch`: the scripts are downloaded once into the program, `fetched.json` in
  `my-game-ignis/` records the SHA-256 of each, and later builds use exactly those bytes, without a network.
  `run` and `check` take `--fetch` too. Only scripts that are imported are fetched, not models or decoders that
  your code loads from another server while it runs.
- `DRACOLoader`, `KTX2Loader` and `MeshoptDecoder`: see below.

### Unity

- Unity 2020 or newer, WebGL 2 or WebGPU. We tried the default template.
- Every **Compression Format** (Brotli, Gzip, Disabled), with or without **Decompression Fallback**. The tool
  unpacks the files (there is no web server to label them) and, with the fallback, makes the loader load the
  framework from its own address. A loader it does not know stops the build.
- The PWA template's service worker is not registered; all files are on the disk already.
- Files in `Application.persistentDataPath` stay across versions; `PlayerPrefs` use the same storage.

### Godot

- Godot 4, with or without **Thread Support**, with or without **Progressive Web App** (its service worker is not
  needed: a sealed game has the two headers it would add).
- The page may have another name than `index.html`.
- `user://` stays across versions.

### Vite, webpack: three.js, Babylon.js, PlayCanvas

- Give the built folder (`dist/`), not the project. Vite's default `base` is fine.
- three.js `DRACOLoader`, `KTX2Loader` and `MeshoptDecoder` work, with their decoder files in your export (three.js
  ships them in `examples/jsm/libs/`; with a bundler copy them into `public/` and set `setDecoderPath` or
  `setTranscoderPath` to them). The two loaders build a worker from text while the game runs, which a sealed game
  refuses; the tool writes the same workers as files of the game. The KTX2 transcoder also makes two functions
  from text; in the copy they are ordinary functions that do the same. `MeshoptDecoder.useWorkers()` does not
  work: leave that call out.
- Not working in a sealed game: other workers made from a `blob:` address, and decoders that a library takes from
  a CDN while it runs (Babylon.js does by default). `ignis check` names both; give the library a local copy where
  it offers that.

## ignis.game.json

What `ignis new my-game` writes:

```json
{
  "format": 1,
  "id": "com.example.my-game",
  "name": "My Game",
  "version": 1,
  "display_version": "1.0.0",
  "icon": "icon.png",
  "runtime": "159.0.8154.113",
  "window": { "width": 1280, "height": 720 },
  "graphics": "game",
  "servers": [],
  "guard": "signed"
}
```

| Field | Meaning |
|---|---|
| `id` | yours, like a domain name backwards. The last part names your program and your key file |
| `name` | what players see: in the title bar, the taskbar, Task Manager, the Dock and the Mac's menu bar. 1 to 60 characters, none of `\ / : * ? " < >` or the vertical bar; for quotation marks use “ ” or ' |
| `display_version` | the version that players see |
| `version` | a whole number; the computer compares only this |
| `icon` | a square PNG, 256, 512 or 1024 pixels |
| `runtime` | the version of Ignis your program carries |
| `window` | `width`, `height`. Read but without effect so far: `mode` (`fullscreen`) and `resizable` (`false`). The game opens in a window that can be resized; F11 or the page itself (`requestFullscreen()` after a click) makes it full screen |
| `graphics` | `game`: the game has ray query and the upscaler (`GRAPHICS.md`). `standard` is meant to leave them out, but has no effect so far |
| `update` | optional: where your newest `update.json` lies, like `"https://dl.example.com/my-game/update.json"` (see Versions) |
| `servers` | the only addresses your game may reach, like `"https://api.example.com"` |
| `guard` | `signed`: your files are protected against changes, not against reading |

## Versions

Raise `version` for every release, change `display_version` as you like, and build:

```sh
ignis build my-game
```
```text
built com.example.my-game version 2
```

One version number stands for one set of files. The tool will not write over `dist/v2`, and a changed package
under a number that a player already has is not taken. Commit `ignis.app-id` and `ignis.builds` with your game.

**An installed game** is updated in one of two ways. Saves, permissions and shortcuts stay in both.

- The player opens the newer `.swbn`. Ignis asks "Update My Game from 1 to 2?". A game that is open is not closed:
  it is updated when the player closes it. An older file is refused. (`version` is what the player sees here.)
- By itself, if `ignis.game.json` has `update`. Ignis then reads that file about once a day and when it starts,
  loads the new package in the background and installs it when the game is not open. `ignis build` writes the file:
  put `dist/v2/my-game.swbn` into the folder of that address first, then `dist/v2/update.json`. The file holds the
  version, the size and the SHA-256 of the package; a package that differs, or that is not signed with your game's
  key, is not taken. Serve both over `https`, without a login. Build with `update` from the first release on:
  players of a build without it have to open the next file themselves. A load that is cut off goes on where it
  stopped if your server knows ranges (most do). After three failures in a row the game tells the player once.

Ignis reads all of a file before it changes anything, so a damaged download never replaces a game that works. The
version before stays on the disk until the new one has been played for half a minute, and comes back with the saves if
the new one turns out to be damaged: leave room for two versions. To repair a game, the player opens the file of the
installed version again.

**A program** never asks for updates: give your players the new program, or let your store do it.

## Saves

- Save with `localStorage` or IndexedDB, as on the web. A program keeps its saves when the player gets a new
  version of it.
- A program has its own data folder, under `Ignis Games` in the user's application data. An installed game keeps
  its saves in the player's Ignis. The two are separate: a player who changes from one to the other starts fresh.
- Put a format number into your save, and read the old formats (the new game in `web/save.js` shows how).
- Save when something happens, not only at the end: a computer can lose power at any moment.
- Cookies are kept encrypted. On a Mac the key for them lies in the player's keychain as “<name of the game> Safe
  Storage”, so a game that gets a new `name` starts with empty cookies. Saves in `localStorage` and IndexedDB stay.
- `ignis run` has saves of its own, in `my-game/.ignis/`. Delete that folder to start fresh.

## Signing: two signatures

1. **Your game's key** (the tool does this). The first build makes `<program>.secret`. It signs the package, and
   its public half is your game's id. **Back it up, and keep it out of version control.** Without it you cannot
   update your game, and your players lose their saves.
2. **Your program's signature for the operating system** (you do this). On Windows, sign `<program>.exe` with your
   code signing certificate. On macOS, sign the whole app with your Developer ID and have it notarized. Without it,
   other people's computers warn about your program or refuse to start it.

`ignis build` writes the game's name and icon into its own copy of the runtime. A Mac runtime that you have signed
already has to be signed again after that: add `--sign-macos IDENTITY` with the same identity, or the copy keeps its
name. A Windows runtime that is signed already keeps its name in any case, because the change would break the signature.
So sign after the build, not before it.

## When the browser gets a security fix

A program carries the browser it was built with (on disk about 380 MB on macOS, 600 MB on Windows). Install the new Ignis, set
`runtime` to its version, raise `version`, build, and give your players the new program. Watch the age of what you
ship: an old browser with a known hole is a risk for your players.

## What a sealed game cannot do

"Sealed" means an installed game or a program. `ignis run` applies the same rules to the page, and `ignis check`
names the lines that break them.

- Run script written inside the page, script from another address, or code made from text (`eval`). An import map is resolved when you build (see above); none is read while the game runs.
- Start a worker or set `innerHTML` without a Trusted Types policy (`web/game.js` of a new game shows one).
- Use a service worker. All files are on the disk already.
- Reach an address that is not in `servers`. (WebRTC is not limited by this list.)
- Load from a listed server that does not allow it. Pictures, music, data and WebSockets from `servers` work, but the
  server must agree, as for any page of another address: with `Access-Control-Allow-Origin` (and `crossOrigin = "anonymous"`
  on a picture or a sound), or, for a picture or a sound that you only show or play, with
  `Cross-Origin-Resource-Policy: cross-origin`. What comes from a server is not checked by the seal.
- Use camera, microphone, location or notifications. Shared memory, game pads, full screen, sound without a
  click, keyboard layout, wake lock and writing to the clipboard work. A program of its own also keeps the screen on by
  itself while somebody plays, until nothing was pressed or moved for 15 minutes.
- Show developer tools, extensions or an address bar. Log what you need for a bug report onto the screen.
- Hold more than about 8,000 files. A file is read whole each time it is asked for, so cut large data into parts:
  the tool warns above 64 MB and refuses above 2 GB.

## What sealing does not do

A sealed game is more work to change than a web page: changed files are refused, and so are the usual switches and
tools for looking inside. It is no lock. The computer belongs to the player, and a player who puts in the work can
still read and change a running game. Decide on your server what counts, such as scores, money and items.
