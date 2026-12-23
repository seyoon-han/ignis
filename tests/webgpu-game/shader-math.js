// createShaderModule({ code, strictMath: false }): faster shader math that a game has to ask for (patch 0029). It must reach the compiler in a game, change
// nothing for a game that does not ask, and do nothing at all in a page without the game tier.
'use strict';
const MATH = `@group(0) @binding(0) var<storage, read> i: array<u32>; @group(0) @binding(1) var<storage, read_write> o: array<u32>;
@compute @workgroup_size(1) fn main() {
  let white = bitcast<f32>(i[0]); let nan = bitcast<f32>(i[1]); let inf = bitcast<f32>(i[2]); let big = bitcast<f32>(i[3]); let small = bitcast<f32>(i[4]);
  let v = 1.0 - (white - 1.0) / 7.0; o[0] = u32(ceil(v * 255.0)); // how PlayCanvas packs a colour: 255, or 256 with fast math
  o[1] = select(0u, 1u, nan != nan);                                // finds a NaN: 1
  o[2] = select(1u, 0u, (inf - inf) == 0.0);                        // infinity minus infinity is not 0: 1
  o[3] = bitcast<u32>((small + big) - big);                         // rounds the small number away: 0
}`;
const STRICT = '255,1,1,0';
async function mathResult(device, options) {
  const pipeline = await device.createComputePipelineAsync({ layout: 'auto', compute: { module: device.createShaderModule({ code: MATH, ...options }) } });
  const f = new Float32Array([1, 0, 0, 16777216, 0.25]), bits = new Uint32Array(f.buffer); bits[1] = 0x7fc00000; bits[2] = 0x7f800000;
  const input = bufferWith(device, bits, GPUBufferUsage.STORAGE), result = device.createBuffer({ size: 16, usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_SRC });
  const e = device.createCommandEncoder(), p = e.beginComputePass(); p.setPipeline(pipeline);
  p.setBindGroup(0, device.createBindGroup({ layout: pipeline.getBindGroupLayout(0), entries: [input, result].map((buffer, binding) => ({ binding, resource: { buffer } })) }));
  p.dispatchWorkgroups(1); p.end(); device.queue.submit([e.finish()]); return [...new Uint32Array(await readBuffer(device, result, 16))].join();
}
// Dawn compiles for Direct3D strictly by default and for Metal fast, so what the default gives is known only on Windows.
const ON_WINDOWS = /Windows/.test(navigator.userAgent);
async function testShaderMath(gpu, report, game) {
  const device = await openDevice(gpu), got = {};
  for (const [k, o] of Object.entries({ nothing: {}, strict: { strictMath: true }, fast: { strictMath: false } })) got[k] = await mathResult(device, o);
  if (ON_WINDOWS) report.check('without the option: strict', got.nothing === STRICT, got);
  if (game) { report.check('strictMath: true is strict', got.strict === STRICT, got); report.check('strictMath: false is what Metal does anyway, and other than strict on Windows', ON_WINDOWS ? got.fast !== STRICT : got.fast === got.nothing, got); }
  else report.check('the option does nothing here', got.strict === got.nothing && got.fast === got.nothing, got);
  report.check('no errors', !device.problems.length && !device.gone, { problems: device.problems, lost: device.gone }); device.destroy();
}
