importScripts('probe.js'); onconnect = (e) => probe().then((r) => e.ports[0].postMessage(r));
