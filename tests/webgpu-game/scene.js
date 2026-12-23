// Two triangles that form a square from -0.5 to 0.5 in the plane z = 0, and a compute shader that traces a grid of
// parallel rays against them.
'use strict';
const GRID = 32, CUSTOM = 0x123456, RAY_Z = -3;
const SQUARE = new Float32Array([-0.5, -0.5, 0, 0.5, -0.5, 0, 0.5, 0.5, 0, /**/ -0.5, -0.5, 0, 0.5, 0.5, 0, -0.5, 0.5, 0]);
// No ray may start on an edge or on the diagonal, so x and y are shifted by different amounts.
const rayX = (i) => (i + 0.5) / GRID * 2 - 1 + 0.004, rayY = (i) => (i + 0.5) / GRID * 2 - 1 - 0.007;
const TRACE = `enable chromium_experimental_ray_query;
@group(0) @binding(0) var tlas : acceleration_structure;
@group(0) @binding(1) var<storage, read_write> result : array<vec4f>;
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id : vec3u) {
  let p = (vec2f(id.xy) + 0.5) / ${GRID}.0 * 2.0 - 1.0 + vec2f(0.004, -0.007);
  var rq : ray_query;
  rayQueryInitialize(&rq, tlas, RayDesc(0u, 0xFFu, 0.0, 100.0, vec3f(p, ${RAY_Z}.0), vec3f(0.0, 0.0, 1.0)));
  while (rayQueryProceed(&rq)) {}
  let hit = rayQueryGetCommittedIntersection(&rq);
  result[id.y * ${GRID}u + id.x] = select(vec4f(0.0, -1.0, -1.0, -1.0), vec4f(1.0, hit.t, f32(hit.primitive_index), f32(hit.instance_custom_data)), hit.kind != 0u);
}`;

// One 64 byte instance record. `move` is the translation.
function instanceRecord({ move = [0, 0, 0], blas = 0, custom = CUSTOM, mask = 0xff, reserved = 0 } = {}) {
  const b = new ArrayBuffer(64), f = new Float32Array(b), u = new Uint32Array(b);
  f.set([1, 0, 0, move[0], 0, 1, 0, move[1], 0, 0, 1, move[2]]); u.set([blas, ((mask << 24) | custom) >>> 0, 0, reserved], 12);
  return new Uint8Array(b);
}

const TRIANGLES = { type: 'triangles', flags: 1, vertexFormat: 'float32x3', maxVertexCount: 6, maxPrimitiveCount: 2 };
const bottomLevel = (device, more = {}) => device.createAccelerationStructure({ type: 'bottom-level', geometries: [TRIANGLES], ...more });
const topLevel = (device, more = {}) => device.createAccelerationStructure({ type: 'top-level', maxInstanceCount: 4, ...more });
const inputBuffer = (device, more = 0) => bufferWith(device, SQUARE, GPUBufferUsage.ACCELERATION_STRUCTURE_INPUT | more);
const triangleData = (vertexBuffer, more = {}) => ({ vertexBuffer, vertexCount: 6, primitiveCount: 2, ...more });

function makeScene(device) {
  const vertices = inputBuffer(device), blas = bottomLevel(device, { label: 'square' }), tlas = topLevel(device, { label: 'world' });
  device.queue.writeAccelerationStructureInstances(tlas, 0, [blas], instanceRecord());
  const e = device.createCommandEncoder();
  e.buildAccelerationStructure({ destination: blas, geometries: [triangleData(vertices)] });
  e.buildAccelerationStructure({ destination: tlas, instanceCount: 1 });
  device.queue.submit([e.finish()]);
  return { vertices, blas, tlas };
}

function makeTracer(device, { auto = false } = {}) {
  const module = device.createShaderModule({ code: TRACE }), result = device.createBuffer({ size: GRID * GRID * 16, usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_SRC });
  const layout = auto ? null : device.createBindGroupLayout({ entries: [{ binding: 0, visibility: GPUShaderStage.COMPUTE, accelerationStructure: {} }, { binding: 1, visibility: GPUShaderStage.COMPUTE, buffer: { type: 'storage' } }] });
  const pipeline = device.createComputePipeline({ layout: auto ? 'auto' : device.createPipelineLayout({ bindGroupLayouts: [layout] }), compute: { module } });
  const encode = (tlas, before) => {
    const group = device.createBindGroup({ layout: layout || pipeline.getBindGroupLayout(0), entries: [{ binding: 0, resource: tlas }, { binding: 1, resource: { buffer: result } }] });
    const e = device.createCommandEncoder(); before?.(e);
    const p = e.beginComputePass(); p.setPipeline(pipeline); p.setBindGroup(0, group); p.dispatchWorkgroups(GRID / 8, GRID / 8); p.end(); return e.finish();
  };
  return { layout, result, encode, trace: async (tlas, before) => { device.queue.submit([encode(tlas, before)]); return new Float32Array(await readBuffer(device, result, GRID * GRID * 16)); } };
}

// What the CPU says the same rays hit when the square is moved. Returns the number of hits and the wrong rays.
function compareTrace(got, { move = [0, 0, 0], custom = CUSTOM, empty = false } = {}) {
  let hits = 0, wrong = 0, first = null;
  for (let j = 0; j < GRID; j++) for (let i = 0; i < GRID; i++) {
    const x = rayX(i) - move[0], y = rayY(j) - move[1], hit = !empty && Math.abs(x) < 0.5 && Math.abs(y) < 0.5;
    const want = hit ? [1, move[2] - RAY_Z, x > y ? 0 : 1, custom] : [0, -1, -1, -1], have = [...got.subarray((j * GRID + i) * 4, (j * GRID + i) * 4 + 4)];
    if (hit) hits++;
    if (want.some((w, k) => !(Math.abs(w - have[k]) <= 1e-4))) { wrong++; first ??= { ray: [i, j], want, have }; }
  }
  return { rays: GRID * GRID, hits, wrong, first };
}
