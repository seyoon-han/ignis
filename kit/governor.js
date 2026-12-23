// Example governor: holds the picture rate by changing one number. Call tick() once per finished picture and hand `quality` to the page before the next one.
// gpuMs: time the card spent on a finished picture (timestamp-query), 0 if unknown. gapMs: time since the picture before.
// Down at once and as far as the overload asks for; up in small steps after a long calm. A step up that fails doubles the wait, so it does not swing.
export function createGovernor({ target = 1000 / 60, use = 0.85, step = 0.25, calm = 90 } = {}) {
  const budget = target * use, last = [];
  let quality = 3, quiet = 0, wait = calm, rest = 0, sinceUp = 1e9;
  return {
    get quality() { return quality; },
    tick(gpuMs, gapMs) {
      sinceUp++;
      if (rest > 0) { rest--; return quality; } // pictures already on their way still show the old level
      const late = gapMs > 1.4 * target; // without a GPU timer only a late picture tells that it was too much
      last.push(gpuMs > 0 ? gpuMs : late ? gapMs : 0.6 * budget); if (last.length > 5) last.shift();
      const load = [...last].sort((a, b) => a - b)[last.length >> 1] / budget; // median of five: one hiccup changes nothing
      if (last.length === 5 && load > 1 && quality > 0) {
        if (sinceUp < 240) wait = Math.min(wait * 2, 3600);
        quality = Math.max(0, quality - Math.min(1.5, Math.max(step, 2.5 * (load - 1))));
        quiet = 0; rest = 4; last.length = 0;
      } else if (load < 0.8) {
        if (++quiet >= wait && quality < 3) { quality = Math.min(3, quality + step); quiet = 0; rest = 4; last.length = 0; sinceUp = 0; }
        if (sinceUp > 1200) wait = calm;
      } else quiet = Math.max(0, quiet - 2); // not a reset: an idle card lowers its clock, and single pictures then look slow
      return quality;
    },
  };
}
