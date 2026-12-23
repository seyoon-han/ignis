// In our own script world: the largest canvas of this frame, at its own size, read right after the page drew it.
// `limit`: the most characters (base64) that the answer may have; the picture is made smaller until it fits.
async (png, max, limit) => {
  const all = [...document.querySelectorAll('canvas')].sort((a, b) => b.width * b.height - a.width * a.height), c = all[0];
  if (!c) return null;
  await new Promise(r => { const t = setTimeout(r, 500); requestAnimationFrame(() => { clearTimeout(t); r(); }); });
  const bitmap = await createImageBitmap(c);
  // More than 40 million pixels hardly ever fit into the limit, and only to find that out took 5 to 10 s for 16000 x 16000.
  let k = Math.min(1, max / bitmap.width, Math.sqrt(4e7 / (bitmap.width * bitmap.height))), o, blob;
  for (let tries = 0; tries < 6; tries++) {
    o = new OffscreenCanvas(Math.max(1, Math.round(bitmap.width * k)), Math.max(1, Math.round(bitmap.height * k)));
    o.getContext('2d').drawImage(bitmap, 0, 0, o.width, o.height);
    blob = await o.convertToBlob({ type: png ? 'image/png' : 'image/jpeg', quality: 0.9 });
    const chars = Math.ceil(blob.size / 3) * 4;
    if (chars <= limit) break;
    k *= Math.max(0.05, Math.sqrt(limit / chars) * 0.8);
    blob = null;
  }
  if (!blob) return null;
  const b = new Uint8Array(await blob.arrayBuffer());
  let s = ''; for (let i = 0; i < b.length; i += 32768) s += String.fromCharCode(...b.subarray(i, i + 32768));
  return { data: btoa(s), w: o.width, h: o.height, fullW: c.width, fullH: c.height };
}
