// The saved game. localStorage is enough for small saves; use IndexedDB or the origin private file
// system (navigator.storage) for large ones. Keep old saves readable: a new version of the game finds
// what the old one wrote.
const fresh = () => ({ format: 1, x: 0, z: 0, facing: 0, found: [], starts: 0 });

export function load() {
  try {
    const old = JSON.parse(localStorage.getItem('save'));
    return old?.format === 1 ? { ...fresh(), ...old } : fresh();
  } catch {
    return fresh();
  }
}

export function store(save) {
  localStorage.setItem('save', JSON.stringify(save));
}
