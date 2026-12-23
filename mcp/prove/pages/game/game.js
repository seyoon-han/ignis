// A small WebGPU game used to try ignis-mcp: a yard of boxes, first person.
// WASD moves, the mouse looks (click the picture first: pointer lock), a gamepad does both.
// ?draws=N makes N separate draw calls a frame, ?churn=N makes N new buffers and bind groups a frame.
// window.frameCost holds the script time of the last frames in ms, to see what watching costs.
const q = new URLSearchParams(location.search);
const DRAWS = +(q.get('draws') ?? 40), CHURN = +(q.get('churn') ?? 0), BOXES = 4000, frameCost = window.frameCost = [];
const canvas = document.getElementById('view'), hud = document.getElementById('hud');

const SHADE = /* wgsl */`
struct Cam { m: mat4x4f, time: f32 }
@group(0) @binding(0) var<uniform> cam: Cam;
@group(0) @binding(1) var<storage, read> boxes: array<vec4f>;
struct V { @builtin(position) p: vec4f, @location(0) n: vec3f, @location(1) tint: f32 }
@vertex fn vs(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> V {
  let face = v / 6u; let k = v % 6u;
  let uv = array(vec2f(-1,-1), vec2f(1,-1), vec2f(1,1), vec2f(-1,-1), vec2f(1,1), vec2f(-1,1))[k];
  let s = select(1.0, -1.0, (face & 1u) == 1u); let axis = face / 2u;
  var p = vec3f(s, uv); if (axis == 1u) { p = vec3f(uv.x, s, uv.y); } if (axis == 2u) { p = vec3f(uv, s); }
  var n = vec3f(s, 0, 0); if (axis == 1u) { n = vec3f(0, s, 0); } if (axis == 2u) { n = vec3f(0, 0, s); }
  let b = boxes[i];
  return V(cam.m * vec4f(p * b.w + b.xyz, 1), n, fract(f32(i) * 0.618));
}
@fragment fn fs(v: V) -> @location(0) vec4f {
  let light = 0.35 + 0.65 * max(dot(normalize(v.n), normalize(vec3f(0.5, 1, 0.3))), 0.0);
  return vec4f(mix(vec3f(0.2, 0.45, 0.8), vec3f(0.9, 0.6, 0.2), v.tint) * light, 1);
}`;
const BOB = /* wgsl */`
struct Cam { m: mat4x4f, time: f32 }
@group(0) @binding(0) var<uniform> cam: Cam;
@group(0) @binding(1) var<storage, read_write> boxes: array<vec4f>;
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3u) {
  if (id.x < arrayLength(&boxes)) { boxes[id.x].y = 0.4 * sin(cam.time + f32(id.x)); }
}`;

const adapter = await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' });
const device = await adapter.requestDevice({ label: 'yard device' });
const ctx = canvas.getContext('webgpu'), format = navigator.gpu.getPreferredCanvasFormat();
ctx.configure({ device, format, alphaMode: 'opaque' });
const cam = device.createBuffer({ label: 'camera', size: 80, usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST });
const boxes = device.createBuffer({ label: 'boxes', size: BOXES * 16, usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_DST });
const init = new Float32Array(BOXES * 4); let seed = 7;
const rnd = () => (seed = seed * 16807 % 2147483647) / 2147483647;
for (let i = 0; i < BOXES; i++) init.set([rnd() * 160 - 80, 0, rnd() * 160 - 80, 0.3 + rnd() * 0.6], i * 4);
device.queue.writeBuffer(boxes, 0, init);
const depth = device.createTexture({ label: 'depth', size: [1920, 1080], format: 'depth24plus', usage: GPUTextureUsage.RENDER_ATTACHMENT });
const shade = device.createShaderModule({ label: 'shade', code: SHADE });
const draw = await device.createRenderPipelineAsync({ label: 'boxes', layout: 'auto', vertex: { module: shade }, fragment: { module: shade, targets: [{ format }] }, primitive: { cullMode: 'none' }, depthStencil: { format: 'depth24plus', depthWriteEnabled: true, depthCompare: 'less' } });
const bob = device.createComputePipeline({ label: 'bob', layout: 'auto', compute: { module: device.createShaderModule({ label: 'bob', code: BOB }) } });
const entries = [{ binding: 0, resource: { buffer: cam } }, { binding: 1, resource: { buffer: boxes } }];
const drawGroup = device.createBindGroup({ layout: draw.getBindGroupLayout(0), entries });
const bobGroup = device.createBindGroup({ layout: bob.getBindGroupLayout(0), entries });

const churnLayout = device.createBindGroupLayout({ entries: [{ binding: 0, visibility: GPUShaderStage.VERTEX, buffer: {} }] });
const me = { x: 0, z: 30, yaw: 0, pitch: 0 }, held = new Set();
addEventListener('keydown', e => held.add(e.code)); addEventListener('keyup', e => held.delete(e.code));
canvas.addEventListener('click', () => canvas.requestPointerLock());
document.addEventListener('mousemove', e => { if (document.pointerLockElement === canvas) { me.yaw += e.movementX * 0.002; me.pitch = Math.max(-1.4, Math.min(1.4, me.pitch - e.movementY * 0.002)); } });

function camera(t) {
  const f = 1 / Math.tan(0.6), a = 1920 / 1080, n = 0.1, F = 300, cy = Math.cos(me.yaw), sy = Math.sin(me.yaw), cp = Math.cos(me.pitch), sp = Math.sin(me.pitch);
  const r = [cy, 0, sy], fwd = [sy * cp, sp, -cy * cp], u = [r[1] * -fwd[2] - r[2] * -fwd[1], r[2] * -fwd[0] - r[0] * -fwd[2], r[0] * -fwd[1] - r[1] * -fwd[0]].map(v => -v);
  const p = [me.x, 2, me.z], d = v => -(v[0] * p[0] + v[1] * p[1] + v[2] * p[2]);
  const k = F / (n - F), A = f / a, zf = -d(fwd);
  return new Float32Array([A * r[0], f * u[0], -fwd[0] * k, fwd[0], A * r[1], f * u[1], -fwd[1] * k, fwd[1], A * r[2], f * u[2], -fwd[2] * k, fwd[2], A * d(r), f * d(u), k * zf + k * n, -zf, t / 1000, 0, 0, 0]);
}
if (q.has('spike')) setInterval(() => { const t = performance.now(); while (performance.now() - t < 60); }, 300); // a game that stutters
let last = performance.now(), n = 0;
function frame(t) {
  const begin = performance.now();
  const dt = Math.min(0.1, (t - last) / 1000); globalThis.lost = (globalThis.lost ?? 0) + (t - last) / 1000 - dt; last = t; // lost: seconds the computer stood still
  let ax = 0, az = 0;
  if (held.has('KeyW')) az += 1; if (held.has('KeyS')) az -= 1; if (held.has('KeyD')) ax += 1; if (held.has('KeyA')) ax -= 1;
  for (const g of navigator.getGamepads()) if (g?.connected) { const z = v => Math.abs(v) < 0.1 ? 0 : v; ax += z(g.axes[0]); az -= z(g.axes[1]); me.yaw += z(g.axes[2] ?? 0) * 2 * dt; }
  const v = 8 * dt; me.x += (Math.cos(me.yaw) * ax + Math.sin(me.yaw) * az) * v; me.z += (Math.sin(me.yaw) * ax - Math.cos(me.yaw) * az) * v;
  device.queue.writeBuffer(cam, 0, camera(t));
  for (let i = 0; i < CHURN; i++) { const b = device.createBuffer({ size: 256, usage: GPUBufferUsage.UNIFORM }); device.createBindGroup({ layout: churnLayout, entries: [{ binding: 0, resource: { buffer: b } }] }); b.destroy(); }
  const enc = device.createCommandEncoder({ label: 'frame' });
  const c = enc.beginComputePass({ label: 'bob' }); c.setPipeline(bob); c.setBindGroup(0, bobGroup); c.dispatchWorkgroups(Math.ceil(BOXES / 64)); c.end();
  const p = enc.beginRenderPass({ label: 'main', colorAttachments: [{ view: ctx.getCurrentTexture().createView(), loadOp: 'clear', storeOp: 'store', clearValue: [0.05, 0.06, 0.1, 1] }], depthStencilAttachment: { view: depth.createView(), depthLoadOp: 'clear', depthStoreOp: 'discard', depthClearValue: 1 } });
  p.setPipeline(draw); p.setBindGroup(0, drawGroup);
  const each = BOXES / DRAWS; for (let i = 0; i < DRAWS; i++) p.draw(36, Math.ceil(each), 0, Math.floor(i * each));
  p.end(); device.queue.submit([enc.finish()]);
  if (++n % 6 === 0) hud.textContent = `x ${me.x.toFixed(2)} z ${me.z.toFixed(2)} yaw ${me.yaw.toFixed(3)} pitch ${me.pitch.toFixed(3)}`;
  frameCost.push(performance.now() - begin); if (frameCost.length > 240) frameCost.shift();
  requestAnimationFrame(frame);
}
requestAnimationFrame(frame);
