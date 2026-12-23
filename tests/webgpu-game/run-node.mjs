// node run-node.mjs <path to dawn.node> [test ...]: runs the same tests on Dawn without a browser. This checks the test
// code and Dawn, not Blink: dawn.node has its own bindings and today no upscaler,
// and the calls that have to throw are left out. Prints one JSON per test.
// WARP=1 uses the software adapter of Windows, for a machine whose GPU is busy.
import { createRequire } from 'node:module'; import fs from 'node:fs'; import vm from 'node:vm'; import path from 'node:path';
const [,, file, ...names] = process.argv, here = import.meta.dirname, { create, globals } = createRequire(import.meta.url)(path.resolve(file));
Object.assign(globalThis, globals, { NO_BLINK: true }); // Dawn in Node has the calls but not these names.
const name = (o, k, v) => { if (!(k in o)) Object.defineProperty(o, k, { value: v }); };
name(GPUBufferUsage, 'ACCELERATION_STRUCTURE_INPUT', 2048); name(globalThis, 'GPUAccelerationStructureFlag', { ALLOW_UPDATE: 1, PREFER_FAST_TRACE: 2, PREFER_FAST_BUILD: 4, LOW_MEMORY: 8 });
const gpu = create(['enable-dawn-features=allow_unsafe_apis', ...(process.platform === 'win32' ? ['backend=d3d12'] : [])]);
if (process.env.WARP) { const ask = gpu.requestAdapter.bind(gpu); gpu.requestAdapter = () => ask({ forceFallbackAdapter: true }); }
const src = ['common.js', 'scene.js', 'rayquery.js', 'upscale.js', 'hostile.js'].map((f) => fs.readFileSync(path.join(here, f), 'utf8').replace("'use strict';", '')).join('\n');
const api = vm.runInThisContext(`(() => { ${src}\nreturn { runTest, rayquery: testRayQuery, upscale: testUpscale, hostile: testHostile, 'hostile-upscaler': testHostileUpscaler }; })()`);
let bad = 0;
for (const n of names.length ? names : ['rayquery', 'hostile']) { const r = await api.runTest(n, (report) => api[n](gpu, report)); if (r.status === 'fail') bad++; console.log(JSON.stringify(r)); }
process.exit(bad ? 1 : 0);
