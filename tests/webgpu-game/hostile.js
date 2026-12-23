// Hostile calls. Every one has to throw or give a validation error, and the device has to stay usable.
'use strict';
const HUGE = 0xffffffff, FAR = Number.MAX_SAFE_INTEGER;
// [name, 'throw' | 'invalid', function]. 'throw' is a TypeError, also as a rejected promise.
function rayQueryCases(c) {
  const { device: d, other, vertices, blas, tlas, tracer, B } = c, write = (...a) => d.queue.writeAccelerationStructureInstances(...a), one = instanceRecord();
  const encode = (f, submit) => { const e = d.createCommandEncoder(); f(e); const b = e.finish(); if (submit) d.queue.submit([b]); };
  const build = (destination, data, more) => encode((e) => e.buildAccelerationStructure({ destination, geometries: data ? [data] : [], ...more }));
  const move = (...a) => encode((e) => e.copyBufferToAccelerationStructureTransforms(...a));
  const indexed = () => bottomLevel(d, { geometries: [{ ...TRIANGLES, indexFormat: 'uint32' }] });
  return [
    // Wrong types.
    ['create: no descriptor', 'throw', () => d.createAccelerationStructure()],
    ['create: unknown type', 'throw', () => bottomLevel(d, { type: 'sideways' })],
    ['create: unknown vertex format', 'throw', () => bottomLevel(d, { geometries: [{ ...TRIANGLES, vertexFormat: 'float64x3' }] })],
    ['create: geometries is a number', 'throw', () => bottomLevel(d, { geometries: 7 })],
    ['build: a buffer as destination', 'throw', () => build(vertices, triangleData(vertices))],
    ['build: a structure as vertex buffer', 'throw', () => build(blas, triangleData(tlas))],
    ['build: unknown mode', 'throw', () => build(blas, triangleData(vertices), { mode: 'rebuild' })],
    ['write: null in the list', 'throw', () => write(tlas, 0, [blas, null], one)],
    ['write: data is an array', 'throw', () => write(tlas, 0, [blas], [1, 2, 3])],
    ['bind group: a prototype object', 'throw', () => d.createBindGroup({ layout: tracer.layout, entries: [{ binding: 0, resource: GPUAccelerationStructure.prototype }] })],
    ['type getter on another object', 'throw', () => Object.getOwnPropertyDescriptor(GPUAccelerationStructure.prototype, 'type').get.call(vertices)],
    // Out of range numbers.
    ['create: negative count', 'throw', () => topLevel(d, { maxInstanceCount: -1 })],
    ['create: count of 2^32', 'throw', () => topLevel(d, { maxInstanceCount: 2 ** 32 })],
    ['build: offset of 2^64', 'throw', () => build(blas, triangleData(vertices, { vertexOffset: 2 ** 64 }))],
    ['build: NaN offset', 'throw', () => build(blas, triangleData(vertices, { vertexOffset: NaN }))],
    // Huge counts and sizes.
    ['create: huge instance count', 'invalid', () => topLevel(d, { maxInstanceCount: HUGE })],
    ['create: huge triangle count', 'invalid', () => bottomLevel(d, { geometries: [{ ...TRIANGLES, maxVertexCount: HUGE, maxPrimitiveCount: HUGE }] })],
    ['create: the sum of the counts overflows', 'invalid', () => bottomLevel(d, { geometries: [TRIANGLES, { ...TRIANGLES, maxPrimitiveCount: HUGE }] })],
    ['build: huge vertex count', 'invalid', () => build(blas, triangleData(vertices, { vertexCount: HUGE, primitiveCount: HUGE }))],
    ['build: offset far outside', 'invalid', () => build(blas, triangleData(vertices, { vertexOffset: FAR - 3 }))],
    ['build: huge stride', 'invalid', () => build(blas, triangleData(vertices, { vertexStride: FAR - 3 }))],
    ['build: one vertex outside', 'invalid', () => build(blas, triangleData(vertices, { vertexOffset: 4 }))],
    ['build: indices outside', 'invalid', () => build(indexed(), triangleData(vertices, { indexBuffer: vertices, indexOffset: 64 }))],
    ['build: huge instance count', 'invalid', () => build(tlas, null, { instanceCount: HUGE })],
    ['write: first instance far outside', 'invalid', () => write(tlas, HUGE, [blas], one)],
    ['write: one instance outside', 'invalid', () => write(tlas, 4, [blas], one)],
    ['write: 64 MB of instances', 'invalid', () => write(tlas, 0, [blas], new ArrayBuffer(1 << 26))],
    ['transforms: huge counts', 'invalid', () => move(c.storage, 0, tlas, HUGE, HUGE)],
    ['transforms: offset far outside', 'invalid', () => move(c.storage, FAR - 15, tlas, 0, 1)],
    // Wrong but well formed.
    ['create: no geometry', 'invalid', () => bottomLevel(d, { geometries: [] })],
    ['create: unknown flags', 'invalid', () => bottomLevel(d, { flags: 0x80000000 })],
    ['create: top level with geometry', 'invalid', () => topLevel(d, { geometries: [TRIANGLES] })],
    ['build: no buffer', 'invalid', () => build(blas, { vertexCount: 6, primitiveCount: 2 })],
    ['build: buffer without the usage', 'invalid', () => build(blas, triangleData(c.storage))],
    ['build: update that was not allowed', 'invalid', () => build(blas, triangleData(vertices), { mode: 'update' })],
    ['build: inside a pass', 'invalid', () => encode((e) => { e.beginComputePass(); e.buildAccelerationStructure({ destination: blas, geometries: [triangleData(vertices)] }); })],
    ['buffer: usage together with uniform', 'invalid', () => d.createBuffer({ size: 64, usage: B.ACCELERATION_STRUCTURE_INPUT | B.UNIFORM })],
    ['write: 63 bytes', 'invalid', () => write(tlas, 0, [blas], one.subarray(0, 63))],
    ['write: index outside the list', 'invalid', () => write(tlas, 0, [blas], instanceRecord({ blas: 1 }))],
    ['write: index into an empty list', 'invalid', () => write(tlas, 0, [], one)],
    ['write: reserved word', 'invalid', () => write(tlas, 0, [blas], instanceRecord({ reserved: 1 }))],
    ['write: a top level as instance', 'invalid', () => write(tlas, 0, [tlas], one)],
    ['write: into a bottom level', 'invalid', () => write(blas, 0, [blas], one)],
    ['layout: two kinds in one entry', 'invalid', () => d.createBindGroupLayout({ entries: [{ binding: 0, visibility: 4, accelerationStructure: {}, buffer: {} }] })],
    ['bind group: a bottom level', 'invalid', () => d.createBindGroup({ layout: tracer.layout, entries: [{ binding: 0, resource: blas }, { binding: 1, resource: { buffer: tracer.result } }] })],
    ['bind group: a buffer as structure', 'invalid', () => d.createBindGroup({ layout: tracer.layout, entries: [{ binding: 0, resource: { buffer: tracer.result } }, { binding: 1, resource: { buffer: tracer.result } }] })],
    ['bind group: a structure as buffer', 'invalid', () => d.createBindGroup({ layout: tracer.layout, entries: [{ binding: 0, resource: tlas }, { binding: 1, resource: tlas }] })],
    // Invalid and destroyed objects.
    ['build: an invalid structure', 'invalid', () => build(c.broken, triangleData(vertices))],
    ['build: a destroyed structure', 'invalid', () => encode((e) => e.buildAccelerationStructure({ destination: c.deadBlas, geometries: [triangleData(vertices)] }), true)],
    ['build: a destroyed buffer', 'invalid', () => encode((e) => e.buildAccelerationStructure({ destination: blas, geometries: [triangleData(c.deadBuffer)] }), true)],
    ['write: into a destroyed structure', 'invalid', () => write(c.deadTlas, 0, [blas], one)],
    ['write: a destroyed structure as instance', 'invalid', () => write(tlas, 0, [c.deadBlas], one)],
    ['trace: a destroyed structure', 'invalid', () => d.queue.submit([tracer.encode(c.deadTlas)])],
    ['trace: an instance was destroyed', 'invalid', () => d.queue.submit([tracer.encode(c.orphan)])],
    // Two devices.
    ['build: structure of another device', 'invalid', () => build(other.blas, triangleData(vertices))],
    ['build: buffer of another device', 'invalid', () => build(blas, triangleData(other.vertices))],
    ['write: structure of another device', 'invalid', () => write(other.tlas, 0, [blas], one)],
    ['write: instance of another device', 'invalid', () => write(tlas, 0, [other.blas], one)],
    ['bind group: structure of another device', 'invalid', () => d.createBindGroup({ layout: tracer.layout, entries: [{ binding: 0, resource: other.tlas }, { binding: 1, resource: { buffer: tracer.result } }] })],
  ];
}

function upscalerCases(c) {
  const { device: d, other } = c, make = (more) => d.createUpscaler({ maxInputSize: [64, 64], outputSize: [128, 128], ...more });
  const T = GPUTextureUsage, t = (format, size, usage) => d.createTexture({ format, size: [size, size], usage });
  const inputs = { color: t('rgba16float', 64, T.TEXTURE_BINDING), depth: t('r32float', 64, T.TEXTURE_BINDING), motion: t('rg16float', 64, T.TEXTURE_BINDING), output: t('rgba16float', 128, T.STORAGE_BINDING), jitter: [0, 0], frameTimeMs: 16 };
  const upscale = (u, more) => { const e = d.createCommandEncoder(); e.upscale(u, { ...inputs, ...more }); d.queue.submit([e.finish()]); }, matrix = Array(16).fill(0);
  const all = [
    ['upscaler: no sizes', 'throw', () => d.createUpscaler({})], ['upscaler: unknown quality', 'throw', () => make({ quality: 'best' })], ['upscaler: unknown format', 'throw', () => make({ colorFormat: 'rgb' })],
    ['upscaler: size of 2^32', 'throw', () => make({ outputSize: [2 ** 32, 64] })], ['upscaler: layers', 'throw', () => make({ outputSize: [128, 128, 2] })], ['support: layers', 'throw', () => d.getUpscalerSupport({ outputSize: [128, 128, 2] })],
    ['upscaler: huge output', 'reject', () => make({ outputSize: [HUGE, HUGE] })], ['upscaler: size zero', 'reject', () => make({ outputSize: [0, 0], maxInputSize: [0, 0] })], ['upscaler: minimum above maximum', 'reject', () => make({ minInputSize: [100, 100] })],
    ['upscaler: depth format as color', 'reject', () => make({ colorFormat: 'depth32float' })], ['upscaler: guides without denoise', 'reject', () => make({ diffuseAlbedoFormat: 'rgba16float' })],
    ['upscale: a texture as upscaler', 'throw', () => upscale(inputs.color)], ['upscale: nothing as upscaler', 'throw', () => upscale(null)], ['upscale: null input', 'throw', () => upscale(c.upscaler, { color: null })], ['upscale: short jitter', 'throw', () => upscale(c.upscaler, { jitter: [0] })],
    ['upscale: short matrix', 'throw', () => upscale(c.upscaler, { camera: { worldToView: matrix, viewToClip: matrix.slice(1) } })], ['upscale: NaN in a matrix', 'throw', () => upscale(c.upscaler, { camera: { worldToView: matrix, viewToClip: matrix.with(3, NaN) } })],
    ['upscale: jitter of 9 pixels', 'invalid', () => upscale(c.upscaler, { jitter: [9, 9] })], ['upscale: output is an input', 'invalid', () => upscale(c.upscaler, { output: inputs.color })], ['upscale: huge input size', 'invalid', () => upscale(c.upscaler, { inputSize: [HUGE, HUGE] })],
    ['upscale: a destroyed upscaler', 'invalid', () => upscale(c.deadUpscaler)], ['upscale: upscaler of another device', 'invalid', () => upscale(other.upscaler)],
  ];
  // A failed creation gives no object, so without the feature there is nothing to call upscale() with.
  return c.upscaler ? all : all.filter(([name]) => !name.startsWith('upscale:') || name.includes('a texture as'));
}

async function runCases(d, cases, report) {
  for (const [name, want, fn] of cases) {
    // dawn.node aborts on some wrong types, and older ones cannot copy transforms.
    if (globalThis.NO_BLINK && (want === 'throw' || (name.startsWith('transforms') && !GPUCommandEncoder.prototype.copyBufferToAccelerationStructureTransforms))) continue;
    let thrown = null; d.pushErrorScope('out-of-memory'); d.pushErrorScope('internal'); d.pushErrorScope('validation');
    try { await fn(); } catch (e) { thrown = e; }
    const [invalid, internal, memory] = await Promise.all([d.popErrorScope(), d.popErrorScope(), d.popErrorScope()]), got = thrown ? `${thrown.name}: ${thrown.message}` : (invalid || internal || memory)?.message ?? 'nothing happened';
    report.check(name, !internal && !memory && (want === 'throw' ? thrown instanceof TypeError && !invalid : want === 'reject' && !globalThis.NO_BLINK ? thrown?.name === 'OperationError' && thrown.message && !invalid : !thrown && invalid), got.slice(0, 200));
    if (d.gone) throw new Error(`device lost after "${name}": ${d.gone}`);
  }
}

async function testHostile(gpu, report) {
  const device = await openDevice(gpu, [RAY_QUERY]), second = await openDevice(gpu, [RAY_QUERY]), scene = makeScene(device), tracer = makeTracer(device), B = GPUBufferUsage;
  const c = { device, tracer, B, ...scene, storage: bufferWith(device, SQUARE, B.STORAGE), other: makeScene(second), deadBlas: bottomLevel(device), deadTlas: topLevel(device), deadBuffer: inputBuffer(device) };
  // A structure whose only instance is destroyed after the build.
  const lost = makeScene(device); c.orphan = lost.tlas; lost.blas.destroy(); for (const o of [c.deadBlas, c.deadTlas, c.deadBuffer]) { o.destroy(); o.destroy?.(); }
  device.pushErrorScope('validation'); c.broken = bottomLevel(device, { geometries: [] }); await device.popErrorScope();
  await runCases(device, rayQueryCases(c), report);
  // Nothing above may have changed the scene.
  const after = compareTrace(await tracer.trace(scene.tlas)); report.check('the device still traces', after.wrong === 0 && after.hits > 0, after);
  report.check('no errors outside the scopes', !device.problems.length && !second.problems.length && !second.gone, { problems: [...device.problems, ...second.problems], lost: second.gone });
  device.destroy(); second.destroy();
}

async function testHostileUpscaler(gpu, report) {
  if (gpu && typeof GPUUpscaler === 'undefined') throw new Skip('no GPUUpscaler: a page without the game tier');
  const adapter = await gpu?.requestAdapter({ powerPreference: 'high-performance' }), features = adapter?.features.has(UPSCALE) ? [UPSCALE] : [], device = await openDevice(gpu, features), second = await openDevice(gpu, features);
  const make = async (d) => { d.pushErrorScope('validation'); let u = null, e = null; try { u = await d.createUpscaler({ maxInputSize: [64, 64], outputSize: [128, 128] }); } catch (x) { e = x; } const scope = await d.popErrorScope(); if (globalThis.NO_BLINK) e ??= scope;
    report.check('upscaler: valid only with the feature', !e === features.length > 0 && (globalThis.NO_BLINK || !scope), (e ?? scope)?.message.slice(0, 160)); return e && !globalThis.NO_BLINK ? null : u; };
  const c = { device, upscaler: await make(device), deadUpscaler: await make(device), other: { upscaler: await make(second) } }; c.deadUpscaler?.destroy();
  await runCases(device, upscalerCases(c), report);
  const b = await readBuffer(device, bufferWith(device, new Uint32Array([42]), GPUBufferUsage.COPY_SRC), 4);
  report.check('the device still works', new Uint32Array(b)[0] === 42 && !device.gone); report.check('no errors outside the scopes', !device.problems.length && !second.problems.length, [...device.problems, ...second.problems]);
  device.destroy(); second.destroy();
}
