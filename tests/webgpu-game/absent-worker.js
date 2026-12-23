importScripts('common.js', 'absent.js'); runTest('absent worker', (r) => testAbsent(navigator.gpu, r, 'worker')).then(postMessage);
