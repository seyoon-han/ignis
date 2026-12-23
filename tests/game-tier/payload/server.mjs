import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path';
const [,, dir, port, outDir] = process.argv; const T = { '.html': 'text/html', '.mjs': 'text/javascript', '.js': 'text/javascript' };
http.createServer((q, s) => {
  const H = { 'Cross-Origin-Opener-Policy': 'same-origin', 'Cross-Origin-Embedder-Policy': 'require-corp', 'Cross-Origin-Resource-Policy': 'cross-origin', 'Cache-Control': 'no-store' };
  if (q.method === 'POST') { let b = ''; q.on('data', (c) => b += c); q.on('end', () => { const j = JSON.parse(b); fs.writeFileSync(path.join(outDir, `r-${j.label}.json`), JSON.stringify(j, null, 1)); s.writeHead(204, H); s.end(); }); return; }
  const f = path.basename(new URL(q.url, 'http://x').pathname) || 'index.html'; const p = path.join(dir, f);
  if (!fs.existsSync(p)) { s.writeHead(404, H); return s.end(); }
  s.writeHead(200, { ...H, 'Content-Type': T[path.extname(f)] || 'application/octet-stream' }); s.end(fs.readFileSync(p));
}).listen(+port, '127.0.0.1');
