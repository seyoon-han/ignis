// The browser's upscaler (feature temporal-upscale: DLSS, FSR, MetalFX or a built-in filter) and its denoiser (temporal-denoise). Interface: gpu_upscaler.idl of the runtime (patch 0004).
// Rules that are easy to get wrong (the browser checks them):
//   - the denoiser is another `mode` of the upscaler, not only more formats, and its images go into `guides: { ... }`
//   - without minInputSize the input size is fixed; macOS takes no changing input size together with "denoise"
//   - jitter is how far the GEOMETRY moved, in input pixels, +x right, +y down. The kit moves the sample point by P.jitterNow, so the geometry moves the other way.
//   - depth is reversed (1 near, 0 far) with an infinite far plane; motion is previous minus current position in input pixels. The kit's guide images already are.
const FORMATS = { diffuseAlbedo: 'rgba16float', specularAlbedo: 'rgba16float', normalRoughness: 'rgba16float', specularHitDistance: 'r32float' };
const pair = (s) => [s.width, s.height];
export class Upscaler {
  constructor(kit) { this.kit = kit; this.up = null; this.denoise = false; this.mode = 'none'; }
  // denoise: false for a route whose picture has no noise
  async init(w, h, { denoise = true } = {}) {
    const g = this.kit.gpu, d = g.device; if (!g.upscale || typeof d.createUpscaler !== 'function') return false; const outputSize = [w, h], low = [Math.ceil(w / 2), Math.ceil(h / 2)]; let refused = null;
    const fs = this.kit.inputScale, fixed = fs ? [Math.max(16, Math.round(w * fs)), Math.max(16, Math.round(h * fs))] : null, order = !fs ? ['quality', 'balanced', 'performance'] : fs > 0.95 ? ['native-aa', 'quality', 'balanced', 'performance'] : fs > 0.62 ? ['quality', 'balanced', 'performance'] : fs > 0.54 ? ['balanced', 'performance', 'quality'] : ['performance', 'balanced', 'quality']; /* a fixed size inside asks for the vendor's mode nearest to it */
    for (const mode of denoise && g.denoise ? ['denoise', 'super-resolution'] : ['super-resolution']) for (const quality of order) {
      const support = await d.getUpscalerSupport({ mode, outputSize, quality }); if (!support.supported) continue;
      const formats = mode === 'denoise' ? Object.fromEntries(Object.entries(FORMATS).map(([k, f]) => [k + 'Format', f])) : {}, best = pair(support.recommendedInputSize);
      for (const sizes of fixed ? [{ maxInputSize: fixed }] : [{ minInputSize: low, maxInputSize: outputSize }, { maxInputSize: best }]) {
        if (mode === 'denoise' && sizes.maxInputSize.some((size, i) => size < low[i])) continue;
        try { this.up = await d.createUpscaler({ label: 'ignis kit', mode, quality, outputSize, ...sizes, ...formats, reactiveMaskFormat: 'r8unorm' }); } catch (e) { refused = e; continue; }
        this.denoise = mode === 'denoise'; this.mode = this.up.kind ?? this.up.effectiveMode; this.quality = quality; this.max = sizes.maxInputSize; this.min = sizes.minInputSize ?? this.max; this.best = best;
        if (refused && denoise && g.denoise && !this.denoise) {
          // A known limit (no range of input sizes with that denoiser), not a fault of the game.
          if (/minInputSize is not equal to maxInputSize/.test(refused.message)) console.info("[kit] the graphics device's denoiser takes one input size only; the kit's own denoiser is used");
          else this.kit._problem('the denoiser was refused (' + refused.message + '); the own denoiser is used');
        }
        return true; } }
    if (refused) throw refused; return false; }
  // input size for a render scale of the output, within what this upscaler takes
  inputFor(scale) { return [0, 1].map((i) => Math.max(this.min[i], Math.min(this.max[i], Math.round((i ? this.kit.h : this.kit.w) * scale)))); }
  run(enc, P, { dt, reset, view }) { const g = P.guides, args = { color: P.comp, depth: g.depth, motion: g.motion, output: P.up, jitter: [-P.jitterNow[0], -P.jitterNow[1]], frameTimeMs: Math.max(0.1, dt * 1000), reset: !!reset, inputSize: [P.w, P.h], ...this.told(enc, P, dt, view),
      camera: { worldToView: Array.from(view.view), viewToClip: Array.from(view.proj), depthNear: view.proj[14], depthFar: 0, fovY: 2 * Math.atan(1 / view.proj[5]) } };
    args.reactiveMask = P.blend.maskFor(enc, P.blended); if (this.denoise) args.guides = Object.fromEntries(Object.keys(FORMATS).map((k) => [k, g[k]]));
    this.kit.timer.around(enc, 'native upscale', () => enc.upscale(this.up, args)); return P.up; }
  // the exposure for the vendor: what the tone curve will multiply the picture by. MetalFX's denoiser is another matter: the higher the exposure, the more it cuts off rare bright samples. Told the real one, a room by day loses a fifth of its light;
  // told nothing (it takes 1), still a tenth, and its walls are cloudy. Told 2^-4 the room's light is as the path tracer has it, but the edge of the sun on the floor smears: 2^-2.75 by day. At night 2^-2 is best in rooms and 1 outdoors, or lamps glow over the picture. opts.tellExposure: false: nothing, a number: always 2^number
  told(enc, P, dt, view) { const t = this.kit.opts.tellExposure, X = P.exposure; if (t === false) return {}; if (typeof t === 'number') return { exposure: X.fixed(t) }; if (!(this.denoise && this.kit.gpu.info?.vendor === 'apple')) return { exposure: X.texture(enc) };
    const v = view.view, eye = [0, 1, 2].map((r) => -(v[r * 4] * v[12] + v[r * 4 + 1] * v[13] + v[r * 4 + 2] * v[14])), room = P.S.portals.some((p) => p.room && eye.every((x, i) => x > p.room.min[i] && x < p.room.max[i])), l = X.info?.world ?? -7, want = room ? -2 - 0.75 * Math.min(1, Math.max(0, (l + 8) / 2)) : 0;
    this.at = this.at === undefined || Math.abs(want - this.at) < 0.06 ? want : this.at + (want - this.at) * Math.min(1, dt / 0.25); return this.at === 0 ? {} : { exposure: X.fixed(Math.round(this.at * 8) / 8) }; }
  destroy() { this.up?.destroy(); this.up = null; }
}
