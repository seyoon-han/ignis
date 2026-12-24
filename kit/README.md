# kit: photoreal light for a web game, ten lines

ES modules, no build, no dependencies. Serve the whole `kit/` folder (the `.wgsl` files and the worker are loaded next to the `.js`). Tested in Chrome 159; written for every browser with WebGPU. The Ignis runtime adds ray query, upscaler and denoiser.

```js
import { createKit, quat } from './kit/index.js';
const kit = await createKit({ canvas, quality: 'auto' });         // picks the route for this browser and card
const world = await kit.load('level.glb');                        // glTF 2.0
const crate = world.add('crate', { position: [1, 0, 2], rotation: quat.fromAxisAngle([0, 1, 0], 1), scale: 1.2 });
kit.sky = { hdr: 'sky.hdr', sun: { direction: [-0.5, -0.6, -0.4], strength: 1 } };
kit.camera.set({ position: [0, 1.7, 5], target: [0, 1, 0], fov: 60 });
function tick(t) { crate.position = [Math.sin(t / 1000), 0, 2]; kit.frame(1 / 60); requestAnimationFrame(tick); }
requestAnimationFrame(tick);
```

## Calls

| Call | What it does |
|---|---|
| `createKit({ canvas, quality, route, autoResize, textureSize, cache, targetMs, upscale, denoise, lodError })` | Starts the kit. `quality`: `'auto'` or 0 to 3. `route`: `'auto'`, `'rays'`, `'field'`, `'plain'`; `'auto'` takes `rays` on a card with hardware rays; on others it measures the card for a few milliseconds and takes the best route whose lowest quality fits into the time of a picture (`route.js`). It returns before everything is made, see "The first picture"; with a named route it returns when that route can draw. `autoResize` (default on): the picture follows the canvas' CSS size times the pixel ratio. `textureSize` (2048): side of every texture layer. `cache:false`: no OPFS. `minScale` (0.5, on screens denser than 1080p down to a third): the smallest size inside before enlarging. `lodError`: pixels of error for cluster LOD (1). `upscale:false`, `denoise:false`: do not use the browser's. |
| `kit.load(url \| ArrayBuffer \| Uint8Array, { asTemplates, lodMin, lodRayError })` | Reads a glTF/GLB in a worker. Nodes of the default scene are the level (baked into one ray structure). Other nodes with a name (or `extras: { add: true }`) can be added by name; `asTemplates: true` makes every node a template and no level. Returns a world. Cooked meshes and textures are kept in OPFS. Meshes of `lodMin` triangles or more (100000) get cluster LOD (see below); `lodRayError` is the allowed error of the stand-in in the light, as a fraction of the mesh radius (0.004, never below 1 cm or above 10 cm; negative: exact triangles). |
| `kit.addMesh(name, { positions, normals, uvs, indices, material })` | A mesh made by the game (typed arrays); resolves to a world that can `add(name)` (await it). `material`: `{ base, roughness, metal, emissive, glass, cutout, blend, opacity, textures: { base, normal, metalRough, emissive } }` (urls). `cutout: 0.5` cuts where the alpha of the base picture is lower; `blend: true` lets the background through by that alpha times `opacity`. |
| `world.add(name, { position, rotation, scale, glow, hidden, on })` | A copy of a template. `on`: a bone or another object that carries it; position, rotation and scale are then relative to that. Rotation is a quaternion `[x, y, z, w]` (`quat.fromAxisAngle`, `quat.fromEuler`). `glow` scales its emission, also for light on other objects. `hidden: true`: camera rays do not see it, shadows and reflections do (for objects that another module draws). |
| `obj.position`, `.rotation`, `.scale`, `.glow`, `.hidden`, `.visible` | Change them any time; the kit reads them in `frame()`. `obj.remove()` takes the object out. `obj.matrix`: where it is now. |
| `obj.play(clip, { loop, speed, fade, weight, from, time, then })` | Plays a clip of the file; the one before fades out in `fade` seconds (0.2). `loop: false`: once, then `then` (a clip name or a function), or it holds the last pose. `from: 'spine'`: only this bone and what hangs on it, over the rest (wave while walking). `obj.clips`: `[{ name, duration, extras }]`; `obj.playing`: `[{ clip, time, weight, loop }]`. |
| `obj.blend({ Walk: 0.3, Run: 0.7 }, { sync, fade, speed, from })` | Several clips at once by share. `sync` (on): they keep step, however long each is. Call it every picture with new shares if you like. `obj.stop(fade, from)` ends clips. |
| `obj.bone(name)` | A bone. Read `position`, `rotation`, `scale` (relative to its parent), `worldPosition`, `matrix`. Set `position`, `rotation` or `scale` to hold it there, `extra` (a quaternion) to turn it on top of the clip (a head that looks at you); `release()` gives it back to the clip. `obj.bones`: the names. |
| `obj.morph(name, value)` | A morph target, 0 to 1 (`obj.morphs`: the names). It stays until you set it again and goes before the clip. |
| `world.actors` | Objects of the level itself that have clips or a skin, by name. |
| `kit.particles(kind, { position, direction, color, alpha, rate, life, size, speed, spread, wind, gravity, drag, turbulence, radius, max, warm, on })` | Smoke, dust or sparks (`kind`); each value has a default for its kind (`PARTICLES` in `particles.js`). `on` as above, `warm`: seconds that have already passed. The emitter has the same fields to change, `count`, `burst(n)`, `stop()` (what is there lives on), `start()`, `remove()`. |
| `world.names`, `world.warnings`, `world.textures.done()` | Names that can be added, notes from loading, a promise for all textures (they stream in; flat colour until then). |
| `kit.sky = { hdr, sun: { direction, strength, color }, intensity, tint }` | Radiance `.hdr` (equirectangular). `sun.direction` is the way light travels. The sun disc in the picture is taken out and becomes the analytic sun; `strength` multiplies it. `intensity` and `tint` scale the sky and may change every picture (day and night). `await kit.skyReady`. A sun disc in a photographed sky is easily two to four times too strong for its sky, and shade turns nearly black: on flat ground the sun should bring 6 to 11 times the light of the sky at noon in clear air, about 5 times at sunset. Set `intensity` and `strength` for the whole scene, never for one object. A picture whose sun has 29 times the light of its sky: `kit.sky.intensity = 3; kit.sky.sun.strength = 1;` by day, and through dusk `kit.sky.intensity = 0.015 + 2.985 * day ** 1.4; kit.sky.sun.strength = up;`, where `day` falls from 1 to 0 while the sun goes from 14° above the horizon to 3° below it, and `up` within its last degree. |
| `kit.camera.set({ position, target, fov, up })` | Vertical field of view in degrees. |
| `kit.post = { exposure, bias, range, adapt, bloom, vignette, tone }` | `exposure`: `'auto'` (default; the eye follows the light: fast into the bright, slowly into the dark, night stays darker than day) or a number of stops. `bias`: stops on top. `range` `[-6, 9]`: limits of `'auto'`. `adapt` `[0.35, 0.6]`: seconds into the bright and into the dark. `tone`: 4 (default) keeps the hue of bright colours, 1 is AgX. Change single fields; a new object without `exposure` means `'auto'`. |
| `kit.exposure` | The stops in use now (read only), a few pictures late with `'auto'`. |
| `kit.frame(dt)` | One picture. Objects may move, appear and go. Returns true when it drew one: false in the first moments, until there is something to draw with, and while a lost device is being rebuilt. |
| `await kit.full`, `kit.isFull` | The route chosen for this card and the browser's upscaler have taken over (resolves to the name of the route). Before that, at a first start, the picture comes from `plain`. |
| `kit.route`, `await kit.useRoute(name, { fade })` | Read or change the route while the game runs, no reload. The last picture dissolves into the new one (`fade`: seconds, 0.5; 0 = at once). `rays`: path traced light (hardware rays, or the software tree). `field`: distance-field light. `plain`: raster, sun and lamp shadows, sky light, and bounce light from a grid of 16 x 8 x 16 probes, 1 m apart, around the camera. |
| `kit.quality` | `'auto'` holds the display's frame time by picture size and bounces; a number fixes it. |
| `kit.resize(w, h)` | Sets the picture size and turns `autoResize` off. |
| `kit.before(stage, fn)`, `kit.after(stage, fn)` | Hooks. Stages: `frame` (only `before`: ahead of everything, for who moves objects every picture), `geometry`, `light`, `compose`, `upscale` (only `after`: the picture at output size, before bloom and the tone curve; what is drawn there is in no history), `post`. `fn(pass)` gets `{ encoder, device, size, outputSize, view, color, depth, motion, normalRoughness, diffuseAlbedo, specularAlbedo, diffuseLight, specularLight, lightDirection, gbuffer }`. Textures marked "guide" exist after `await kit.requestGuides()`. Returns a function that removes the hook. |
| `await kit.setInputScale(s)` | A fixed size inside, as a share of the output's width and height (0.5: 720p for 1440p); `null`: the quality decides. Resolves to the size when the upscaler for it is there. |
| `kit.stats` | `route, size, outputSize, quality, gpuMs, frameMs (median, p95), passes (ms each), rays (estimated), triangles, instances, memory, textures, upscaler, denoiser, calibration (null when hardware rays made it unnecessary), bodies (count, moving, treesRebuilt), particles, blended`. |
| `kit.problems`, `kit.onproblem` | Notes that are not errors (dropped triangles, a texture that did not decode). |
| `kit.reset()` | Forget the history (after a cut). |
| `kit.destroy()` | Free everything. |

## Things that live

```js
const people = await kit.load('person.glb', { asTemplates: true });            // a body is a template: add as many as you like
const ann = people.add('person', { position: [0, 0, 2] }).play('Walk');
const sword = things.add('sword', { on: ann.bone('hand.R') });                 // follows the hand
ann.play('Wave', { loop: false, from: 'spine' }); ann.morph('smile', 1);
const smoke = kit.particles('smoke', { position: [4, 6, 0], wind: [0.5, 0.5, 0] });
```

- One compute pass moves the corners of all bodies (skin and morph targets); every route draws from those, with the last picture's corners for the motion vectors. A body that does not change costs nothing.
- `rays`: each body has its own tree or hardware structure, updated in every picture in which it moves. When the tree of a body got slow (another pose than it was made for) a worker makes a new one. `field`: boxes on the bones stand in for a body in the field (soft light and shadow); sun rays and reflections see the real triangles. `plain`: bodies are in the sun's shadow maps.
- Cut-outs are cut in the picture, in shadows, rays and the field. Mip levels keep the share of the picture that is solid, so a tree does not get thin far away.
- Blended surfaces and particles are drawn last, sorted from far to near (at most 20,000 puffs per emitter). They get sun with shadow and the light of the place (traced on `rays` and `field`), fade where they meet a wall and are marked for the upscaler (`reactiveMask`). A blended surface also shows in reflections and throws a part of a shadow on `rays` and `field`; particles do not (see below).
- Panes are sorted as wholes: two large ones that cut through each other show a wrong order at the cut; split them.

## Rooms and exposure

```js
kit.portals = [{ o: [1.9, 1.0, -2.5], u: [0, 0, 1.6], v: [0, 1.2, 0], n: [-1, 0, 0], room: { min: [-3, 0, -3], max: [1.9, 2.8, 3] } }];   // a window: corner, two edges, the way into the room, the room it opens
```

- **Name the openings of a room** (windows, doors, at most four; `room` = the box of the room) if light comes in there. Then 1024 places on which the sun falls through them become small lamps (`sun-points.js`), and half of the first bounce looks for the openings. A room lit by a sun patch goes from 92 % black pixels to 23 %, with the same mean. MetalFX needs this, else walls are cloudy; it costs little on an M5 Max and nothing outdoors. With DLSS nobody sees a difference and it costs 0.9 ms on an L40S, so it is on for Apple's cards only; `createKit({ pipeline: { sunPatch: true } })` (or `false`) decides for all.
- **Name every door and window.** What is not named costs the room about 13 % of its bounced daylight (3 % at dusk): behind the first bounce the paths ask for the sun only where a named opening lies on the way. The sun on what the picture shows directly stays. With more than four openings, or for a room you cannot describe, the kit asks everywhere (`createKit({ pipeline: { askSun: true } })`; more than four: by itself).
- **Name inner doors, too, with the box of the room behind them.** Where the sun points are on, a path in a room with light of its own (an opening to the outside, or a lamp in it) ends after the fourth bounce, and its last surface stands for the rest; a corridor lit from the next room only keeps the long paths. By night with lamps all paths keep their length. Measured in the example room against a path tracer with up to 32 bounces: 1.5 % too dark by day, 2.5 % at dusk with lamps, 1 % by night, no wall more than 4 %. **Very bright rooms stay too dark**, because single bright dots are cut off (`clamp`): with every wall at 0.88 it is 10 % by day and at dusk (28 % and 11 % before this rule) and 17 % by night, with one red wall and a white floor 5 to 8 %. Both rules together took our test picture (the room at dusk, 1440p from 1280x720, M5 Max) from 17.4 to 16.2 ms with the end after the third bounce; the final form, with the fourth, has not been measured alone yet. On NVIDIA's cards, where the sun points are off, only the rule above works: the same picture to the bit, and no gain on an L40S or an RTX 5090.
- **Leave `exposure` at `'auto'`.** It reads the finished picture: world and sky apart; rooms, dusk and night are allowed to be darker than day; bright windows and lamps hold it back. A door takes about a second (`post.adapt = [stops-time into the bright, into the dark]`, seconds, default `[0.35, 0.6]`).
- **`createKit({ tellExposure })`**: what the vendor's upscaler hears. Default: DLSS and FSR the real exposure; MetalFX's denoiser nothing outdoors and 2^-2 to 2^-2.75 while the camera is inside a named room (it cuts off rare bright samples otherwise, and the room loses a tenth of its light and gets clouds on its walls). `false`: nothing; a number: always 2^number.
- **On Apple's cards only** (constants set in `pipeline.js`): glass is followed way by way instead of by lot (`WAYS`, `path.wgsl`, 0.1 to 0.3 ms), glass before the sky is told to MetalFX as a surface (`PANE`, `guides.wgsl`), and faces thinner than a pixel are held to twice the light of their neighbours (`THIN`, `compose.wgsl`). Without them: white dots in lamps and along the edges of boards.

## Big meshes: cluster LOD

A mesh with 100000 triangles or more (scans) is cooked into clusters of at most 124 triangles in a hierarchy; the GPU picks, per frame, the clusters whose error is under about one pixel (`lodError`, pixels, default 1; the governor raises it a little when it must) and draws them with occlusion culling, in all three routes. For `rays` and `field` the light sees a coarser cut of the same hierarchy (error 0.4 % of the mesh radius, 1 to 10 cm), so a shadow can be off by at most that much. Limits: the glTF must use BC-capable textures (all are compressed to BC7/BC5), no cut-outs or blending, no skin or morph targets, no vertex colours, second UV set or emissive texture (such meshes keep all their triangles), nothing behind glass.

## The first picture

On a computer that never ran the game nothing is compiled yet, and the path tracer alone takes one to three seconds. So with `route: 'auto'` the kit draws with what is ready first and changes in the running game:

1. `createKit` returns after a few milliseconds of work of its own. Add meshes, start the game loop.
2. `plain` has small shaders: with them `frame()` begins to draw and returns true.
3. The route for this card, the upscaler and the denoiser are made meanwhile. When all of them are there the picture dissolves into the new one within half a second, once, and `kit.full` resolves.

At later starts the browser has the pipelines and the kit begins with the full picture at once, if that takes no more than a moment longer. If the full route cannot be made, `plain` stays and `kit.problems` says why.

What a game does for it: make meshes with `Promise.all`, not one after the other; show the game at the first `true` of `frame()`, not after `kit.full`. A film or a comparison of pictures should wait for `kit.full`.

## Making it fast

- **The Ignis runtime on an RTX card:** hardware rays, denoiser and upscaler switch on by themselves (`kit.info.hwRayQuery`, `kit.stats.upscaler`, `kit.stats.denoiser`). Measure your own scene: `kit.stats` gives the time of the graphics card, in all and for each pass. Try the weakest computer you want to support.
- **Many textures in one shader** (a resource table): cheap when neighbouring pixels use the same texture. On an M5 Max at 1440p, eight reads from a random texture cost 2.6 to 3.8 ms if every pixel picks its own, and 0.24 ms if every 8x8 tile does. Sort draws and hits by material.
- **Render scale:** native denoising uses at least half the output width and height. The kit's own upscaler can use one-third input from 2880 × 1620 upward. With device timestamps, `kit.stats.passes['native upscale']` reports the native operation's GPU time.
- **Without the browser's upscaler** a smaller picture is made larger over time (`wgsl/taau.wgsl`), with or without the native denoiser. `pipeline: { taau: 0 }` gives the plain filter.
- **Bounce light on `plain`**: `pipeline: { probes: 96 }` probes are renewed per picture (32 rays each); 0 turns them and the lamp shadows off.
- **Pipelines of your own:** never call `createRenderPipeline` during play. On an M5 Max 50 new ones stop the picture of every page for 580 to 650 ms, because they compile on the GPU process's main thread. Use the `Async` calls, or `warm.js`: `record(device)` in development, play every level once, ship `rec.list()`; the player's game calls `await warm(device, list, { onProgress })` before play and `guard(device, set)` after it (longest stop 33 ms). The kit makes its own pipelines with `Async` only.
- **After a cut** call `kit.reset()`, or the old picture shines through for some pictures.

## Errors

`KitError` with `.code` and a message that says what to do ("... is cut: the header says N bytes, only M arrived - download or copy the file again"). A file that fails leaves the kit as it was. A lost device is rebuilt by the kit; `frame()` returns false until it is back. If no route at all can be made, `kit.full` rejects and `frame()` throws the reason.

## What the glTF reader takes and leaves

Takes: triangles (also strips, fans), several primitives and materials, node trees, skins (up to 16 bones per corner are read, the 4 strongest count), morph targets (position, normal), clips (step, linear, cubic; bones, nodes and morph weights), base colour / normal / metal-rough / emissive textures, `alphaMode` MASK and BLEND, vertex colours, second UV set, `KHR_texture_transform`, sparse accessors, `KHR_materials_emissive_strength`, `KHR_materials_transmission` (glass; with `KHR_materials_volume` thickness a solid that refracts, without it a thin sheet), `KHR_materials_ior`. Packed files, all read in the kit's own worker: `KHR_draco_mesh_compression`, `EXT_meshopt_compression` / `KHR_meshopt_compression`, `KHR_texture_basisu` (KTX2: ETC1S and UASTC, or plain BC7 where the card has it).
Leaves: points and lines, occlusion textures as such (the light is traced), cameras and lights of the file, clear coat, sheen and the other material extensions, Draco point clouds, 64-bit numbers and other versions than 2.2. Smoke, dust and sparks are not in the ray structure: on `rays` and `field` they throw no shadow on the ground and do not show in mirrors (`plain` has the shadow).
Interiors: `scenes[i].extras.ignis.portals = [{ o, u, v, n }]` lists openings the sky light comes through (up to 4).

## Steam, Epic, or no shop

`import { shop } from './kit/shop.js'`: name and language of the shop, a ticket for your own server, achievements, friends who join a room. Its first lines list the calls. The same file runs on a website and in `ignis run`, where `shop.name` is `'none'`. It needs nothing else of the kit.

## Example

The folder `examples` of the repository: a game to walk in (made in code) and a town square (from a glTF file).
