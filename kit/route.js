// Which way to light the world on this card. Measured with a test scene (a yard, 1920 x 1080 output, lowest quality = half size inside with the kit's own upscaler, night, the dearer light): milliseconds times the speed of the card in the kit's own speed test (kit.calibration.tflops).
// A card's milliseconds for another size and speed follow from it: ms = WORK * pixels / speed. The best route whose lowest quality fits into 85 % of a picture's time is taken; quality then rises as far as the time allows, and a route that cannot hold its time is left again (kit.js, _watchRoute).
export const WORK = { rays: 87, field: 90, plain: 17 }; // teraflop/s times ms at 1080p; field is no cheaper than rays on the M5 Max, so it is only the next step when rays misses its time
const HD = 1920 * 1080;
// How small the picture may get inside before it is enlarged: half the output up to 1080p, less on denser screens (a third from 2880 x 1620 on), where a pixel is smaller to the eye.
export const lowestScale = (w, h, min) => min ?? Math.min(0.5, Math.max(1 / 3, 0.5 * Math.sqrt(HD / Math.max(w * h, 1))));
export const routeMs = (route, speed, w = 1920, h = 1080, min) => WORK[route] * (w * h * lowestScale(w, h, min) ** 2 / (HD / 4)) / Math.max(speed, 0.01);
export function pickRoute({ hw = false, speed = null, w = 1920, h = 1080, minScale, targetMs = 1000 / 60 }) {
  if (hw || speed === null) return 'rays'; // hardware rays; or a card without an answer: _watchRoute steps down if needed
  return ['rays', 'field'].find((r) => routeMs(r, speed, w, h, minScale) <= 0.85 * targetMs) || 'plain'; }
