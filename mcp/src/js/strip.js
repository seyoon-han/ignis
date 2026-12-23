// On our own empty page: puts frames side by side, with the time of each.
async (frames, box, max, png) => {
  const load = async d => createImageBitmap(new Blob([Uint8Array.from(atob(d), c => c.charCodeAt(0))]));
  const first = await load(frames[0][1]), cut = box ? [box[0] * first.width, box[1] * first.height, box[2] * first.width, box[3] * first.height] : [0, 0, first.width, first.height];
  const cols = Math.min(frames.length, frames.length <= 3 ? frames.length : 4), rows = Math.ceil(frames.length / cols), w = Math.round(max / cols), h = Math.round(w * cut[3] / cut[2]);
  const c = new OffscreenCanvas(w * cols, h * rows), x = c.getContext('2d'); x.font = '14px monospace'; x.textBaseline = 'top';
  for (const [i, [ms, d]] of frames.entries()) {
    const b = await load(d), X = i % cols * w, Y = Math.floor(i / cols) * h; x.drawImage(b, ...cut, X, Y, w - 2, h - 2);
    const t = Math.round(ms) + ' ms'; x.fillStyle = '#000c'; x.fillRect(X, Y, x.measureText(t).width + 8, 20); x.fillStyle = '#fff'; x.fillText(t, X + 4, Y + 3);
  }
  const b = new Uint8Array(await (await c.convertToBlob({ type: png ? 'image/png' : 'image/jpeg', quality: 0.85 })).arrayBuffer());
  let s = ''; for (let i = 0; i < b.length; i += 32768) s += String.fromCharCode(...b.subarray(i, i + 32768));
  return { data: btoa(s), w: c.width, h: c.height };
}
