function () {
  return { named: this.length, largest: this.map(o => o.format ? { label: String(o.label).slice(0, 80), size: [o.width, o.height, o.depthOrArrayLayers], format: o.format, mips: o.mipLevelCount, samples: o.sampleCount } : { label: String(o.label).slice(0, 80), bytes: o.size }).sort((a, b) => (b.bytes ?? b.size[0] * b.size[1]) - (a.bytes ?? a.size[0] * a.size[1])).slice(0, 12) };
}
