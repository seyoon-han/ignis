# Contributing

Thank you for looking. You do not need our machines, our permission or a big plan: a clear report is as welcome as code.

## Where to begin

| You have | Begin with |
|---|---|
| Ten minutes and Chrome | Run `node examples/serve.mjs` and play `examples/lamplighter/` and `examples/lamps/`. Tell us if one does not run: [form](../../issues/new?template=game.yml) |
| A finished web game or export | `ignis check`, then `ignis run`. Send us the first line that makes no sense to you |
| Rust | `tool/` and `mcp/`: both build in minutes |
| WebGPU or JavaScript | `kit/`: no build step, change a file and load the page again |
| A strong computer and patience | The runtime: about 100 GB of free disk, 32 GB of memory and several hours for the first build |

## Build it

```sh
cargo install --locked --path tool/build --bin ignis   # the command
cargo test --manifest-path tool/Cargo.toml
cargo build --release --manifest-path mcp/Cargo.toml   # the server for agents
python3 browser/build/build.py --work DIR all          # the runtime, Windows or macOS
```

`python3 browser/build/build.py --work DIR check` only asks whether all patches still apply. The build script is new. It has gone the whole way from an empty folder once, on Linux, building for Windows. Tell us where it stops on yours, above all on Windows itself or on a Mac. The pages that test the runtime are described in [`tests/`](tests/README.md).

## First tasks

Each of these comes from our own list of open points. Say in an issue that you are taking one, so that two people do not do the same work. The sizes are our guess: S is an evening, M a few evenings, L a week or more.

| | Task | Size | Done when | You need |
|---|---|---|---|---|
| 1 | Run `examples/lamplighter/` and `examples/lamps/` in Safari, Edge and Firefox. | S | An issue names version, system, card, what the corner of `lamps` says (light, upscaler, denoiser), and has a picture of each. | A browser |
| 2 | Load a file with lights and cameras. `kit/gltf.js` skips `KHR_lights_punctual` and the cameras of a file. | M | A game gets both from `kit.load`, and a test scene with a lamp and a camera of its own shows it. | JavaScript |
| 3 | Clear coat. The reader leaves out `KHR_materials_clearcoat`. Raster first, then the traced routes; `kit/gltf.js`, `kit/wgsl/`. | L | A coated ball shows a sharp highlight over a rough one with `plain`, `field` and `rays`. | WebGPU |
| 4 | Smoke casts a shadow on the raster route but not on the traced ones; `kit/particles.js`, `kit/wgsl/`. | M | The chimney in `examples/square/` has a shadow on the roof with `plain`, `field` and `rays`. | WebGPU |
| 5 | A sealed game runs no worker made from a `blob:` address. `tool/build/src/loaders.rs` writes the Draco and KTX2 workers of three.js into files; `MeshoptDecoder.useWorkers()` still needs the same. | M | A three.js page that calls it runs as a program. | Rust |
| 6 | `ignis run` finds the runtime by itself, but for any other browser you type the path; `tool/build/src/browser.rs`. | S | `ignis run` without a runtime names the browsers it found, on Linux too, and a test covers it. | Rust |
| 7 | A second starting game: `ignis new --template three`; `tool/build/template/`. | M | The new game passes `ignis check` and starts with `ignis run`. | three.js, some Rust |
| 8 | Play a packed Unity or Godot export with a real gamepad. We have only tested pretended ones. | S | An issue names gamepad, engine, system, and which buttons and sticks arrive. | A gamepad |
| 9 | Export a character from MetaHuman or another tool as glTF and load it with `kit.load`. | S | `docs/GRAPHICS.md` has a table of what arrives and what is missing. | Unreal Engine or Blender |
| 10 | Write down how to add `ignis-mcp` to the agent program you use, from an empty computer. | S | Somebody else follows `mcp/README.md` and their agent takes a picture of a game. | An agent program |
| 11 | The questions a player sees when a game is updated are in English in every language; `browser/patches/chromium/0031-game-updates.patch`, the `<message>` lines. | S | Your language has all of them, read by a second person who speaks it. | A language you speak well |
| 12 | Run `tests/webgpu-game/upscale.html` in the runtime on an AMD or Intel card. FSR is built in, but we have no such card. | S, after the build | The page's answer and a picture are in an issue. | The card, and a build of the runtime |

## Where we look for people

**Graphics.** Traced light with few rays, denoising, characters, and ways to use the upscaler from three.js, Babylon.js or PlayCanvas.

**Chromium.** Moving the patches to each new version, making them smaller, and bringing to upstream what upstream wants.

**Windows and macOS.** Installers, signing and notarization, windows and full screen, updates.

**Rust.** The tool, the launcher and the server for agents.

**Networking.** Rooms for web games on real, bad connections. This part is private for now: say hello in an issue, and we give you a private way to talk.

**Documentation.** Everything a person reads in the first hour, in any language.

<a id="game-developers"></a>
**Game developers.** Pack a game you know well and tell us where it breaks. We especially look for somebody with a Steam app of their own who will try the upload folder with us.

## The private security work

The security module is meant to defend game developers and their players against cheating. Its details would help attackers, so a small group develops it in private. Everything else in this repository stays open. The group only does defence.

**Who we look for.** People with experience in one of these: how Windows or macOS work inside, reverse engineering for defence, exploit mitigation, the security of protocols. A list of employers is not needed. Work that we can read is.

**How it goes.**

1. *Public work first.* A few changes, reviews or good reports in this repository, or defensive work of yours that is public elsewhere.
2. *A conversation.* What you like to work on, what you want to stay out of, how much time you have.
3. *Agreed rules, in writing.* What stays private, how holes are reported, what happens when somebody leaves. Work against other people's games or systems without their permission is not part of this.
4. *Least access.* You see what your task needs, and more when a task needs more.

It is not a paid position today, and we may say no. We will tell you so.

**How to say hello.** Use the [form for the security group](../../issues/new?template=security-group.yml). It is public: everybody can see that you apply. So it asks for nothing sensitive: no holes, no tools, no employer's secrets. If you would rather not show that you apply, just say hello in any issue. After the first contact we give you a private way to talk.

We plan to use the security-focused models of OpenAI and Anthropic in this work. That is our plan; neither company takes part in the project.

## Changes

- One change, one pull request. Say what was wrong, what you did, and how you tried it.
- A change in behaviour of the tool, the server for agents or the runtime comes with a test that fails without it.
- The kit has no automatic test here yet. Show a change with two pictures of `examples/square/`, before and after, from the same place, and name browser, system and card. If something moves, a short film is better.
- The kit has no dependencies and no build step, and stays that way.
- A number in a text says on which machine and how it was measured. We do not publish speed comparisons with other browsers or engines.
- We try to answer a pull request within two weeks.
- Used an agent to write it? Fine, so do we. You have read it, you have run it, and you answer for it.
- New files come under the [licence of the project](LICENSE). Do not add code or pictures you may not give away.

Be kind: [how we treat each other](CODE_OF_CONDUCT.md). Found a hole? Not here: [SECURITY.md](SECURITY.md).
