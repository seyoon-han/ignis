// check.mjs <out dir> <stock|patched>: compares every context with what the rule says.
import fs from 'node:fs'; const [,, dir, kind] = process.argv; const L = 'http://127.0.0.1'; let bad = 0, n = 0;
// Of the three extra features Dawn has one on Apple's graphics, the resource table: many draws in one call is switched off there (crbug.com/393183837), and those processors take no time stamps inside a pass.
const wanted = (ua) => (/Macintosh/.test(ua) ? 1 : 3);
const NEVER = new Set(['data worker', 'sandboxed frame', 'shared worker']);
for (const arm of ['listed', 'unlisted', 'noswitch', 'forged', 'global']) {
  let j; try { j = JSON.parse(fs.readFileSync(`${dir}/r-${arm}.json`)); } catch { console.log(`BAD  ${arm}: no result`); bad++; continue; }
  const want = wanted(j.ua); console.log(`\n${arm}: top page ${j.top.replace(/:\d+$/, '')}, ${j.ms} ms`);
  for (const [k, r] of Object.entries(j.got)) { n++;
    const listed = (j.top.startsWith(L) ? !k.includes('other-site') : k.includes('other-site')) && !NEVER.has(k);
    const tier = arm === 'global' || (kind === 'patched' && listed && (arm === 'listed' || arm === 'unlisted'));
    const offered = r.offered?.length ?? -1, granted = Object.values(r.forced ?? {}).filter((x) => x === 'granted').length, works = r.works ? Object.values(r.works) : [];
    const names = arm === 'forged' || tier; // names may show without the feature, never the reverse
    if (kind === 'stock' && tier && offered === want && granted === want && /not supported in Compute passes on Metal/.test(r.lost ?? '')) { console.log(`ok   ${k.padEnd(28)} given, and upstream cannot use it on Metal`); continue; }
    const ok = r.gpu && !r.error && !(r.errors?.length) && (tier ? offered === want && granted === want && works.length === want && works.every(Boolean) && r.works.table : offered === 0 && granted === 0) && (r.names.mdi === names) && (r.names.table === names);
    if (!ok) bad++; console.log(`${ok ? 'ok  ' : 'BAD '} ${k.padEnd(28)} expected ${tier ? 'yes' : 'no '} | offered ${offered} granted ${granted} works ${JSON.stringify(r.works ?? {})} names ${JSON.stringify(r.names ?? {})}${r.error || r.errors?.length ? ' ERR ' + (r.error || r.errors[0]) : ''}`); }
}
console.log(`\n${n} contexts, ${bad} wrong`); process.exit(bad ? 1 : 0);
