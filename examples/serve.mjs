// node examples/serve.mjs [port]: a web server for this repository, for this computer only.
import fs from 'node:fs'; import http from 'node:http'; import path from 'node:path'; import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..'), port = +(process.argv[2] ?? 8080);
const types = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.mjs': 'text/javascript', '.wgsl': 'text/plain; charset=utf-8', '.json': 'application/json', '.wasm': 'application/wasm', '.png': 'image/png', '.jpg': 'image/jpeg' };

http.createServer((request, answer) => {
  const no = (code) => { answer.writeHead(code); answer.end(String(code)); };
  let file;
  try { file = path.join(root, decodeURIComponent(new URL(request.url, 'http://x').pathname)); } catch { return no(400); }
  if (file !== root && !file.startsWith(root + path.sep)) return no(403);
  try { if (fs.statSync(file).isDirectory()) { if (!request.url.split('?')[0].endsWith('/')) { answer.writeHead(301, { Location: request.url + '/' }); return answer.end(); } file = path.join(file, 'index.html'); } } catch { return no(404); }
  const stream = fs.createReadStream(file);
  stream.on('error', () => no(404));
  stream.on('open', () => { answer.writeHead(200, { 'Content-Type': types[path.extname(file)] ?? 'application/octet-stream', 'Cache-Control': 'no-cache' }); stream.pipe(answer); });
}).listen(port, '127.0.0.1', () => console.log(['lamplighter', 'lamps', 'square'].map((name) => `http://127.0.0.1:${port}/examples/${name}/`).join('\n')));
