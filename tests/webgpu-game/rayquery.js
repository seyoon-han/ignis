// Builds a two-triangle structure, traces it, reads the result back and compares every ray with the CPU.
'use strict';
async function testRayQuery(gpu, report) {
  const device = await openDevice(gpu, [RAY_QUERY]), { blas, tlas } = makeScene(device), tracer = makeTracer(device);
  const same = (name, c, hits = true) => report.check(name, c.wrong === 0 && (c.hits > 0) === hits, c);
  if (!globalThis.NO_BLINK) report.check('attributes', blas.type === 'bottom-level' && tlas.type === 'top-level' && blas.label === 'square' && blas instanceof GPUAccelerationStructure, [blas.type, tlas.type, blas.label]);
  same('trace', compareTrace(await tracer.trace(tlas)));
  same('trace with layout auto', compareTrace(await makeTracer(device, { auto: true }).trace(tlas)));
  same('never built is empty', compareTrace(await tracer.trace(topLevel(device)), { empty: true }), false);

  // Move the instance from the CPU, then from the GPU.
  let move = [0.25, -0.125, 1]; const rebuild = (e) => e.buildAccelerationStructure({ destination: tlas, instanceCount: 1 });
  device.queue.writeAccelerationStructureInstances(tlas, 0, [blas], instanceRecord({ move, custom: 7 }).buffer);
  same('moved by the queue', compareTrace(await tracer.trace(tlas, rebuild), { move, custom: 7 }));
  move = [-0.25, 0.125, 2]; const matrix = bufferWith(device, new Float32Array([1, 0, 0, move[0], 0, 1, 0, move[1], 0, 0, 1, move[2]]), GPUBufferUsage.STORAGE);
  if (!globalThis.NO_BLINK || GPUCommandEncoder.prototype.copyBufferToAccelerationStructureTransforms) same('moved by the GPU', compareTrace(await tracer.trace(tlas, (e) => { e.copyBufferToAccelerationStructureTransforms(matrix, 0, tlas, 0, 1); rebuild(e); }), { move, custom: 7 }));

  // A smaller square after an update in place.
  const moving = bottomLevel(device, { flags: GPUAccelerationStructureFlag.ALLOW_UPDATE | GPUAccelerationStructureFlag.PREFER_FAST_BUILD }), vertices = inputBuffer(device), top = topLevel(device);
  device.queue.writeAccelerationStructureInstances(top, 0, [moving], instanceRecord());
  const build = (mode) => (e) => { e.buildAccelerationStructure({ destination: moving, mode, geometries: [triangleData(vertices)] }); e.buildAccelerationStructure({ destination: top, instanceCount: 1 }); };
  same('before the update', compareTrace(await tracer.trace(top, build('build'))));
  device.queue.writeBuffer(vertices, 0, SQUARE.map((v, i) => i % 3 === 2 ? 5 : v));
  same('after the update', compareTrace(await tracer.trace(top, build('update'))).wrong ? compareTrace(await tracer.trace(top), { move: [0, 0, 5] }) : { wrong: 1, hits: 0, first: 'unchanged' });
  report.check('no errors', !device.problems.length && !device.gone, { problems: device.problems, lost: device.gone });
  device.destroy();
}
