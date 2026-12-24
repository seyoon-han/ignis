# Tests

| What | How |
|---|---|
| The `ignis` tool, the launcher, the package format | `cargo test --manifest-path tool/Cargo.toml` (some tests need macOS and its `codesign`) |
| Packages in a real browser | `tool/README.md`, "Proof" |
| The server for agents | `mcp/README.md`, "Proof" |
| Ray query, upscaler and the game tier of the runtime | `node tests/run.mjs <program of the browser>` |
| Speed beside Chrome and Edge | [`tests/speed`](speed/README.md) |
| The runtime's C++ | `python3 browser/build/build.py --work DIR build unit_tests content_unittests components_unittests gpu_unittests`, then start them with `--gtest_filter='*Ignis*'` |

`tests/run.mjs` opens every page of `tests/webgpu-game` and the five ways of `tests/game-tier` in a browser of its own, with a
new profile each, and compares the answers. It needs Node, a screen and a graphics card. On macOS the program is inside the app:

```sh
node tests/run.mjs /Applications/Ignis.app/Contents/MacOS/Ignis
node tests/run.mjs "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --stock
```

`--stock` is for a browser without the patches: there no page may get anything of the game tier. `--upscale skip` says that this
computer has no upscaler; a skip that nobody announced counts as wrong. `--only NAME` runs the ones with NAME in their name.

| Page | Asks |
|---|---|
| `rayquery` | Structures of triangles, rays, hits, updates, and what must be refused |
| `hostile`, `hostile-upscaler` | Wrong and dangerous calls: an error for the page, never a crash |
| `upscale` | Every size and kind the upscaler says it can do |
| `shader-math` | `strictMath: false` reaches the compiler, and only then |
| `absent` | A page without the game tier finds nothing, also in a worker |
| `game-tier` | The same page as a game, from another address, without the switch, with a forged switch, and with Chromium's own switch for everybody; frames and workers of each |
