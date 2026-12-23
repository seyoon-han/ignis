// OPFS cache for cooked meshes, textures and skies. Entries are one file each: [u32 header length][JSON header][binary sections]. Every failure means "not cached".
const DIR = 'ignis-kit-v1';
let dirP = null; const dir = () => dirP ||= (async () => { try { return await (await navigator.storage.getDirectory()).getDirectoryHandle(DIR, { create: true }); } catch { return null; } })();
export async function sha256(...parts) { let n = 0; for (const p of parts) n += p.byteLength; const all = new Uint8Array(n); let o = 0; for (const p of parts) { all.set(new Uint8Array(p.buffer ?? p, p.byteOffset ?? 0, p.byteLength), o); o += p.byteLength; } return [...new Uint8Array(await crypto.subtle.digest('SHA-256', all))].map((x) => x.toString(16).padStart(2, '0')).join(''); }
// sections: ArrayBufferView[]; header: JSON-able
export async function put(key, header, sections) {
  try { const d = await dir(); if (!d) return false; const h = new TextEncoder().encode(JSON.stringify({ ...header, _sec: sections.map((s) => s.byteLength) })), pad = (4 - ((4 + h.length) & 3)) & 3; const f = await d.getFileHandle(key, { create: true }), w = await f.createWritable(); /* the file appears whole when close() returns */ await w.write(new Uint32Array([h.length + pad]));
    await w.write(h); if (pad) await w.write(new Uint8Array(pad).fill(32)); for (const s of sections) { await w.write(s); const p = (4 - (s.byteLength & 3)) & 3; if (p) await w.write(new Uint8Array(p)); } await w.close(); return true; } catch { return false; } }
export async function get(key) {
  try { const d = await dir(); if (!d) return null; const f = await (await d.getFileHandle(key)).getFile(), buf = await f.arrayBuffer(); if (buf.byteLength < 8) return null; const hl = new Uint32Array(buf, 0, 1)[0]; if (4 + hl > buf.byteLength) return null; const header = JSON.parse(new TextDecoder().decode(new Uint8Array(buf, 4, hl)));
    let o = 4 + hl; const sections = header._sec.map((n) => { const s = new Uint8Array(buf, o, n); o += (n + 3) & ~3; return s; }); if (o > buf.byteLength) return null; return { header, sections, buffer: buf }; } catch { return null; } }
export async function clear() { try { await (await navigator.storage.getDirectory()).removeEntry(DIR, { recursive: true }); dirP = null; return true; } catch { return false; } }
export async function size() { try { const d = await dir(); let n = 0; for await (const [, h] of d.entries()) if (h.kind === 'file') n += (await h.getFile()).size; return n; } catch { return 0; } }
