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
    for (const mode of denoise && g.denoise ? ['denoise', 'super-resolution'] : ['super-resolution']) for (const quality of ['quality', 'balanced', 'performance']) {
      const support = await d.getUpscalerSupport({ mode, outputSize, quality }); if (!support.supported) continue;
      const formats = mode === 'denoise' ? Object.fromEntries(Object.entries(FORMATS).map(([k, f]) => [k + 'Format', f])) : {}, best = pair(support.recommendedInputSize);
      // Only a range of input sizes: the kit's textures have the output size, and an upscaler of one fixed
      // size wants textures of exactly that size (the picture stayed black, macOS with its denoiser).
      for (const sizes of [{ minInputSize: low, maxInputSize: outputSize }]) {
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
  run(enc, P, { dt, reset, view }) { const g = P.guides, args = { color: P.comp, depth: g.depth, motion: g.motion, output: P.up, jitter: [-P.jitterNow[0], -P.jitterNow[1]], frameTimeMs: Math.max(0.1, dt * 1000), reset: !!reset, inputSize: [P.w, P.h],
      camera: { worldToView: Array.from(view.view), viewToClip: Array.from(view.proj), depthNear: view.proj[14], depthFar: 0, fovY: 2 * Math.atan(1 / view.proj[5]) } };
    args.reactiveMask = P.blend.maskFor(enc, P.blended); if (this.denoise) args.guides = Object.fromEntries(Object.keys(FORMATS).map((k) => [k, g[k]])); enc.upscale(this.up, args); return P.up; }
  destroy() { this.up?.destroy(); this.up = null; }
}
