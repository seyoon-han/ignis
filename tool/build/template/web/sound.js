// Sound made by the game, so that the template needs no sound files. Browsers start audio only after
// the player did something: wake() is called on the first key.
let context;

function tone(from, to, seconds, loud, type = 'sine') {
  if (context?.state !== 'running') return;
  const t = context.currentTime, o = context.createOscillator(), g = context.createGain();
  o.type = type;
  o.frequency.setValueAtTime(from, t);
  o.frequency.exponentialRampToValueAtTime(to, t + seconds);
  g.gain.setValueAtTime(loud, t);
  g.gain.exponentialRampToValueAtTime(0.001, t + seconds);
  o.connect(g).connect(context.destination);
  o.start(t);
  o.stop(t + seconds);
}

export const sound = {
  wake() { context ??= new AudioContext(); if (context.state === 'suspended') context.resume(); },
  step() { tone(140, 60, 0.09, 0.15, 'triangle'); },
  found() { tone(520, 1040, 0.25, 0.2); },
};
