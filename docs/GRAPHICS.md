# Graphics: ray query, denoiser, upscaler

Your game is ordinary WebGPU. Ignis adds three things to it. Ask for them by feature, use what you get, and keep
a way for computers that give you nothing: the same files then run in other browsers.

## When each is there

| Feature name | What it gives you | There when |
|---|---|---|
| `chromium-experimental-ray-query` | rays against your triangles, inside your own shaders | the card or chip can trace rays through Direct3D 12 or Metal |
| `temporal-upscale` | draw fewer pixels, show a sharp picture | Ignis has an upscaler for the card |
| `temporal-denoise` | clean a noisy ray traced picture while upscaling it | the card and system have such a denoiser |

Only your **game** gets them: a built program with `"graphics": "game"` in `ignis.game.json`, a game installed in Ignis, and
your folder under `ignis run` unless its `ignis.game.json` says otherwise. An ordinary website does not, in Ignis or elsewhere.
These interfaces are young and may still change.

## What falls back to what

`ignis new` uses the graphics library in `web/kit/`, which does this by itself.

| Without | The library does |
|---|---|
| hardware ray query | traces the rays in a compute shader (`rays`), or takes a lighter way of lighting: `field` (distance field) or `plain` (raster, shadow maps, light probes). It measures the card and picks one: `kit.route` |
| the denoiser | uses its own denoiser, written in shaders |
| the upscaler | makes a smaller picture larger over several frames, in a shader |

The first picture is drawn with `plain`, whose shaders are ready first; the rest is made while the game runs and
fades in once. `await kit.full` waits for it. Then see what you got: `kit.info.hwRayQuery`, `kit.stats.upscaler`,
`kit.stats.denoiser`, `kit.route`.

## A room lit from outside

<p>
<img src="assets/public-room-day.jpg" width="49%" alt="A room by day: sun falls through a window and a door onto the floor and a wooden chest. The rest of the room, with a red wall, a table, a shelf and a barrel, is lit by light that comes back from the walls.">
<img src="assets/public-room-dusk.jpg" width="49%" alt="The same room at dusk: the low sun throws two orange patches onto the walls, a ball on the shelf glows, and the room is dark and warm.">
</p>

Drawn by the kit in Ignis at 2560×1440, with ray query and DLSS, on a server with an L40S. Models: Poly Haven.

Tell the kit where the windows and doors are (`kit.portals`), and leave the exposure to it: `kit/README.md`, "Rooms and exposure".

## Example: ask, then use what you got

```js
const adapter = await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' });
const extra = ['chromium-experimental-ray-query', 'temporal-upscale', 'temporal-denoise'];
const device = await adapter.requestDevice({ requiredFeatures: extra.filter((f) => adapter.features.has(f)) });

const rayQuery = device.features.has('chromium-experimental-ray-query');
const upscaler = device.features.has('temporal-upscale');
const denoiser = device.features.has('temporal-denoise');
console.log(`ray query: ${rayQuery}, upscaler: ${upscaler}, denoiser: ${denoiser}`);
```

Never decide by the browser's name.

## If you write your own renderer

**Ray query.** `device.createAccelerationStructure({ type: 'bottom-level' | 'top-level', ... })` and
`encoder.buildAccelerationStructure(...)`; in WGSL, `enable chromium_experimental_ray_query;`, then
`rayQueryInitialize`, `rayQueryProceed`, `rayQueryGetCommittedIntersection`.

**Upscaler.** `device.getUpscalerSupport({ mode, outputSize, quality })`, then `device.createUpscaler(...)`
and, each frame, `encoder.upscale(upscaler, { color, depth, motion, output, jitter, frameTimeMs, reset })`.

- `maxInputSize` without `minInputSize` means one fixed input size.
- Your input textures have exactly the size `maxInputSize`. To change the resolution while the game runs, give
  a `minInputSize` too, draw into a part of the textures and pass that part as `inputSize`.
- `jitter` is between -0.5 and 0.5 input pixels.
- With the denoiser (`mode: 'denoise'`), some systems (macOS) take one input size only. Creating an upscaler
  with a range then fails: catch it, and use one size or your own denoiser.
- The very first `createUpscaler` on a computer can take several seconds, later ones less, and pictures can stand still
  meanwhile. Create it behind your loading screen. It can also fail, for the denoiser above all (a damaged driver, no
  memory left): catch the error and go on without it.

## What a frame costs

Measure your own scene: `kit.stats` gives the time of the graphics card, in all (`gpuMs`) and for each pass (`passes`). With
`quality: 'auto'`, the default, the kit draws fewer pixels to hold the frame time. Try the weakest computer you want to
support.
