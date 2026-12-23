# Trollvei 84 by @matthewabides

A rally stage in the rain (RallyBench), by [@matthewabides](https://x.com/matthewabides). In the words of its credits, it was "made
with Claude, the AI model of Anthropic: first a film in Blender, then this game from the film."

**It is their work. We changed nothing in it, and they have not endorsed this project.**

- Play it on their page: <https://rallybenchbymatthewabides.xyz>
- Their repository: <https://github.com/matthewthedude/rallybench>. The folder `game/` here is its commit
  `5f73c30930bde20717edef58f6a1ce7ecf2f580c`, every file unchanged.
- Licence, in their words: "Code: MIT. Models, textures, sound data and pictures: CC BY 4.0. Scans of bark, stone and
  forest floor and the sky come from Poly Haven and are free for everybody (CC0)". The full texts are in
  [LICENSE](game/LICENSE), [CREDITS.md](game/CREDITS.md) and [licences.txt](game/public/licences.txt).

## Make it a program

**Build the Ignis runtime first**: there is no download of it yet, and building it takes hours and about 100 GB
([browser/README.md](../../browser/README.md)). You also need Node 22.18 or newer for their build, and the `ignis` tool:
[What you need](../../docs/START.md#what-you-need) says how to get it. Then start in this folder:

```sh
cd game
npm ci
npm run build
cd ..
ignis build game/dist --game ignis.game.json
```

The program is `dist/v1/windows/trollvei-84.exe`, on macOS `dist/v1/macos/trollvei-84.app`. It opens on the game's
menu. `dist/v1/trollvei-84.swbn` is the same game for a player who has Ignis. The game is about 220 MB; the program
carries its own browser with it.

The first build writes `trollvei-84.secret`, the signing key of your copy: keep it if you give the program to anyone.
If your Ignis has another version than `runtime` in `ignis.game.json`, the tool says so: write your version there.

## What is different in a program

- The tool works on a copy of `game/dist` and says what it did: it moves the one script written inside `index.html`
  into a file and adds a Trusted Types policy. Their files stay as they are.
- The board with the best times of the world is off. A program talks only to the servers that `ignis.game.json` names,
  and the game asks for its board at an address beside itself. Your own times are kept.
