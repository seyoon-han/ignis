function () {
  const cut = s => String(s ?? '').slice(0, 80);
  return this.slice(0, 8).map(d => {
    const i = d.adapterInfo, limits = {}; for (const k in d.limits) limits[k] = d.limits[k];
    return { label: cut(d.label), card: { vendor: cut(i?.vendor), architecture: cut(i?.architecture), device: cut(i?.device), description: cut(i?.description), software: !!i?.isFallbackAdapter }, features: [...d.features].map(cut).sort(), limits };
  });
}
