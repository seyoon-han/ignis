// Runs in a page or worker without the game tier and proves that nothing of this can be seen or used there.
'use strict';
const NEW_GLOBALS = ['GPUAccelerationStructure', 'GPUAccelerationStructureFlag', 'GPUAccelerationStructureGeometryFlag', 'GPUUpscaler'];
const NEW_MEMBERS = { GPUDevice: ['createAccelerationStructure', 'createUpscaler', 'getUpscalerSupport'], GPUCommandEncoder: ['buildAccelerationStructure', 'copyBufferToAccelerationStructureTransforms', 'upscale'], GPUQueue: ['writeAccelerationStructureInstances'] };
async function testAbsent(gpu, report, where = 'page') {
  const check = (name, ok, got) => report.check(`${where}: ${name}`, ok, got);
  for (const n of NEW_GLOBALS) check(n, !(n in globalThis));
  for (const [i, names] of Object.entries(NEW_MEMBERS)) for (const n of names) check(`${i}.${n}`, globalThis[i] && !(n in globalThis[i].prototype));
  check('GPUBufferUsage.ACCELERATION_STRUCTURE_INPUT', !('ACCELERATION_STRUCTURE_INPUT' in GPUBufferUsage) && !Object.getOwnPropertyNames(GPUBufferUsage).includes('ACCELERATION_STRUCTURE_INPUT'));
  const device = await openDevice(gpu), adapter = await gpu.requestAdapter({ powerPreference: 'high-performance' });
  for (const f of [RAY_QUERY, UPSCALE, DENOISE]) {
    check(`${f} is not offered`, !adapter.features.has(f));
    let got; try { (await (await gpu.requestAdapter({ powerPreference: 'high-performance' })).requestDevice({ requiredFeatures: [f] })).destroy(); got = 'granted'; } catch (e) { got = e.name; }
    check(`${f} is refused`, got === 'TypeError', got);
  }
  const invalid = async (name, fn) => { device.pushErrorScope('validation'); fn(); const e = await device.popErrorScope(); check(name, e instanceof GPUValidationError, e?.message?.slice(0, 160) ?? 'no error'); };
  await invalid('buffer usage 2048', () => device.createBuffer({ size: 64, usage: 2048 }));
  await invalid('WGSL enable', () => device.createShaderModule({ code: 'enable chromium_experimental_ray_query;' }));
  let read = false; // a dictionary member that does not exist is never looked at
  await invalid('bind group layout entry', () => device.createBindGroupLayout({ entries: [{ binding: 0, visibility: 4, get accelerationStructure() { read = true; return {}; } }] }));
  check('the layout member is not read', !read);
  check('no errors', !device.problems.length && !device.gone, { problems: device.problems, lost: device.gone }); device.destroy();
}
