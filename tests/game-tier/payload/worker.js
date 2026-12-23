importScripts('probe.js');
const nested = new URLSearchParams(location.search).get('nested');
if (nested) { const w = new Worker('worker.js'); w.onmessage = (e) => postMessage(e.data); } else probe().then(postMessage);
