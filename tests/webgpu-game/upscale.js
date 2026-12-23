// Upscales a small image and checks the size and that the pixels are there.
'use strict';
async function testUpscale(gpu, report) {
  const IN = 64, OUT = 128, FRAMES = 8, size = [OUT, OUT];
  // The names have to be there also where the backend has no upscaler.
  if (gpu && typeof GPUUpscaler === 'undefined') throw new Skip('no GPUUpscaler: a page without the game tier');
  { const plain = await openDevice(gpu), s = await plain.getUpscalerSupport({ outputSize: size });
    report.check('not supported without the feature', s.supported === false && !('effectiveMode' in s) && !('recommendedInputSize' in s), s); plain.destroy(); }
  const device = await openDevice(gpu, [UPSCALE]);
  const support = await device.getUpscalerSupport({ outputSize: size, quality: 'performance' });
  report.check('support', support.supported && support.effectiveMode === 'temporal' && support.recommendedInputSize?.width === IN && support.recommendedInputSize?.height === IN, support);
  report.check('no support for a tiny output', (await device.getUpscalerSupport({ outputSize: [8, 8] })).supported === false);
  const upscaler = await device.createUpscaler({ label: 'view', maxInputSize: [IN, IN], outputSize: size, quality: 'performance' });
  report.check('object', upscaler instanceof GPUUpscaler && upscaler.label === 'view' && upscaler.effectiveMode === 'temporal' && upscaler.recommendedInputSize().width === IN, upscaler.recommendedInputSize());

  if (!globalThis.NO_BLINK) report.check('kind', ['learned', 'temporal', 'spatial'].includes(upscaler.kind), upscaler.kind);
  const T = GPUTextureUsage, texture = (format, usage, s) => device.createTexture({ size: s, format, usage });
  const color = texture('rgba16float', T.TEXTURE_BINDING | T.COPY_DST, [IN, IN]), depth = texture('r32float', T.TEXTURE_BINDING | T.COPY_DST, [IN, IN]), motion = texture('rg16float', T.TEXTURE_BINDING | T.COPY_DST, [IN, IN]);
  const output = texture('rgba16float', T.TEXTURE_BINDING | T.STORAGE_BINDING | T.COPY_SRC, size);
  // Red grows to the right and green grows down. Blue is constant.
  const pixels = new Float16Array(IN * IN * 4); for (let i = 0; i < IN * IN; i++) pixels.set([(i % IN + 0.5) / IN, (Math.floor(i / IN) + 0.5) / IN, 0.5, 1], i * 4);
  device.queue.writeTexture({ texture: color }, pixels, { bytesPerRow: IN * 8 }, [IN, IN]);
  device.queue.writeTexture({ texture: depth }, new Float32Array(IN * IN).fill(0.5), { bytesPerRow: IN * 4 }, [IN, IN]); // `motion` stays zero
  for (let k = 0; k < FRAMES; k++) { // no jitter: the image is smooth and does not move
    const e = device.createCommandEncoder(); e.upscale(upscaler, { color, depth, motion, output, jitter: [0, 0], frameTimeMs: 16, reset: k === 0 }); device.queue.submit([e.finish()]);
  }
  const row = Math.ceil(OUT * 8 / 256) * 256, copy = device.createBuffer({ size: row * OUT, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.COPY_SRC }), e = device.createCommandEncoder();
  e.copyTextureToBuffer({ texture: output }, { buffer: copy, bytesPerRow: row }, size); device.queue.submit([e.finish()]);
  const got = new Float16Array(await readBuffer(device, copy, row * OUT)); let empty = 0, worst = 0;
  for (let y = 0; y < OUT; y++) for (let x = 0; x < OUT; x++) {
    const p = got.subarray(y * row / 2 + x * 4, y * row / 2 + x * 4 + 3); if (!(p[0] + p[1] + p[2] > 0)) empty++;
    [(x + 0.5) / OUT, (y + 0.5) / OUT, 0.5].forEach((w, c) => { const d = Math.abs(w - p[c]); worst = Math.max(worst, Number.isFinite(d) ? d : 1e9); });
  }
  report.check('every output pixel is written', empty === 0, { empty, of: OUT * OUT });
  report.check('the image is the same', worst < 0.1, { worst });
  upscaler.destroy(); upscaler.destroy();
  report.check('no errors', !device.problems.length && !device.gone, { problems: device.problems, lost: device.gone });
  device.destroy();
}
