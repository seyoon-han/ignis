// At 1080p, quality 0 (half-size input), GPU milliseconds measured with a test scene (a yard)
// times the matching kit.calibration.tflops. The NVIDIA values use the slower
// median of day and night. The general fallback uses the M5 Max with headroom.
export const WORK = { rays: 87, field: 90, plain: 17 };
const BLACKWELL_SOFTWARE = { rays: 88, field: 50, plain: 8 };
const LOVELACE_SOFTWARE = { rays: 63, field: 73, plain: 25 };
const HARDWARE = { rays: 11, field: 28, plain: 8 };
const LOVELACE_HARDWARE = { rays: 19, field: 25, plain: 25 };
const HD = 1920 * 1080;
// How small the picture may get inside before it is enlarged: half the output up to 1080p, less on denser screens (a third from 2880 x 1620 on), where a pixel is smaller to the eye.
export const lowestScale = (w, h, min) => min ?? Math.min(0.5, Math.max(1 / 3, 0.5 * Math.sqrt(HD / Math.max(w * h, 1))));
export const routeMs = (route, speed, w = 1920, h = 1080, min, work = WORK) => work[route] * (w * h * lowestScale(w, h, min) ** 2 / (HD / 4)) / Math.max(speed, 0.01);
export function pickRoute({ hw = false, architecture, speed = null, w = 1920, h = 1080, minScale, targetMs = 1000 / 60 }) {
  if (speed === null) return 'rays'; // _watchRoute measures the actual scene and steps down if needed
  const software = architecture === 'blackwell' ? BLACKWELL_SOFTWARE : WORK;
  const work = architecture === 'lovelace' ? (hw ? LOVELACE_HARDWARE : LOVELACE_SOFTWARE) : (hw ? HARDWARE : software);
  return ['rays', 'field'].find((route) => routeMs(route, speed, w, h, minScale, work) <= 0.85 * targetMs) || 'plain';
}
