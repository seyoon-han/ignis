# Examples

**[rallybench/](rallybench/)** is a whole game: Trollvei 84 by [Matthew Abides](https://x.com/matthewabides), unchanged, with the
steps that make a program of it. It is their work under their own licences; [play it on their page](https://rallybenchbymatthewabides.xyz).

The other three are small ones of ours, ordinary web pages: no build step, nothing to install but Node for the small web server.

    node examples/serve.mjs

Then open one in Chrome (we test in version 159) or in the Ignis runtime:

- http://127.0.0.1:8080/examples/lamplighter/ is a small sample for our kit: five lanterns on a town square want to be lit before
  the night. The figures and the square are glTF files that `node examples/make-models/make.mjs DIR` writes from code in about a
  minute, so you can make your own; the sky is from Poly Haven. To try `ignis build` with it, copy the folder, put `kit/` in it and
  let the first line of `game.js` import `./kit/index.js`.
- http://127.0.0.1:8080/examples/lamps/ is the game that `ignis new` writes: walk with WASD, collect the lamps, the saved
  game comes back. Everything in it is made in code. Start with `game.js`.
- http://127.0.0.1:8080/examples/square/ shows the same square alone: a tree, a chimney that smokes, day and night.
  Drag to look round, wheel to come nearer, `1` `2` `3` to choose how the light is made (`plain`, `field`, `rays`).

These three ask the graphics device what it can do and use that. The first picture comes from simple light, the full one fades in a
moment later; on the very first start of a computer that takes a few seconds, because the shaders are compiled then.
