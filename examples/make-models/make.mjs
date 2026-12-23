// node make.mjs <outdir> [name ...]   writes the content of the example page; no downloads, the same bytes every time.
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { makePerson, PEOPLE } from './person.mjs';
import { makeSquare } from './square.mjs';
import { makeLantern } from './lantern.mjs';

const [out, ...only] = process.argv.slice(2); if (!out) { console.error('use: node make.mjs <outdir> [name ...]'); process.exit(1); } mkdirSync(out, { recursive: true });
const jobs = Object.entries(PEOPLE).map(([f, o]) => [f, (p) => makePerson(p, { ...o, report: process.env.REPORT && f === 'person.glb' })]).concat([['square.glb', makeSquare], ['lantern.glb', makeLantern]]);
let sum = 0; for (const [f, make] of jobs) { if (only.length && !only.some((k) => f === k + '.glb' || f === k)) continue; const r = make(join(out, f)); sum += r.bytes; console.log(`${f}  ${(r.bytes / 1e6).toFixed(2)} MB  ${r.tris} triangles`, r.parts ? JSON.stringify(r.parts) : ''); } console.log(`total ${(sum / 1e6).toFixed(2)} MB`);
