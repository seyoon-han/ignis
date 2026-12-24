#!/usr/bin/env python3
"""table.py <folder with results[,folder]> [public.json] [skip:<part of a path>] [--keep: also the runs that the rule drops]: the values of docs/SPEED.md for every condition and arm; public.json gets the numbers without anything that names a machine."""
import glob, json, re, statistics as S, sys
KEEP = '--keep' in sys.argv; sys.argv = [a for a in sys.argv if a != '--keep']
runs = {}; dropped = []
def window(t, a, b): return [y - x for x, y in zip(t[a - 1:b], t[a:b])]   # t[k - 1] is picture k
def lost(d): m = S.median(d); return sum(x - m for x in d if x > 1.8 * m)
def p99(d): s = sorted(d); return s[min(len(s) - 1, int(len(s) * .99))]
files = sorted(f for d in sys.argv[1].split(',') for f in glob.glob(d + '/*.json')); skip = [x[5:] for x in sys.argv if x.startswith('skip:')]; sys.argv = [x for x in sys.argv if not x.startswith('skip:')]; hid = {}
def key(i): m = re.match(r'(\w+)-(4k|1440)-(\w+)-\d+$', i); return m and (m[1], m[2], re.sub('^ignis[AB]$', 'ignis', m[3]))
for f in files:
    r = json.load(open(f))
    if isinstance(r, dict) and r.get('hidden') is not None and key(r['job']['id']): hid.setdefault(key(r['job']['id']), []).append(r['hidden'])
for f in files:
    r = json.load(open(f))
    if not isinstance(r, dict) or 'job' not in r or any(re.search(x, f) for x in skip): continue
    i = r['job']['id']; m = re.match(r'(game|ssgi|long)-(4k|1440)-(\w+)-(\d+)$', i)
    if not m: continue
    t = r.get('times')
    if not t: dropped.append((i, {k: r.get(k) for k in ('silent', 'timeout', 'late', 'fail', 'seen')})); continue
    o = [x for x in r.get('others', []) if x[0] not in ('MsMpEng', 'System') and x[1] > 3]
    if r.get('hidden') is not None and r['hidden'] > S.median(hid[key(i)]) + 3: o = o + [('a program that ended during the run', r['hidden'], 'usual', S.median(hid[key(i)]))]
    if o: dropped.append((i, 'another program', o)); o = [] if KEEP else o
    if o: continue
    if m[1] == 'long':   # after loading: every pipeline ordered in the background has been answered before picture 1501
        p = [e[1] for e in r['pipes']]; n = sum(x - t[0] <= max(p) - r['first'] for x in t)
        if min(p) <= 0 or n > 1500: dropped.append((i, 'loading ended at picture', n)); continue
        w = window(t, 1501, 3000); g = [x for x in r['gpu'][1500:] if x is not None]; runs.setdefault((m[1], m[2]), {}).setdefault(m[3], []).append(dict(after=1000 * len(w) / sum(w), after1=p99(w), aftercard=S.mean(g), whole=1000 * 2999 / (t[2999] - t[0]), wlost=lost(window(t, 1, 3000)), wslow1=p99(window(t, 1, 3000)), until=n, start=r['loaded'] / 1000)); continue
    d = window(t, 460, 760); g = [x for x in r['gpu'][-300:] if x is not None]
    v = dict(fps=1000 * len(d) / sum(d), card=S.mean(g), slow1=p99(d), start=r['loaded'] / 1000, mhz=r['card']['clock'], watt=r['card']['power'], scan=sum(x[1] for x in r.get('others', []) if x[0] == 'MsMpEng'))
    w = window(t, 1, 760); v['wlost'] = lost(w); v['wslow1'] = p99(w); v['wfps'] = 1000 * len(w) / sum(w)
    if m[2] == '4k': v['long'] = sum(x > 20 for x in window(t, 1, 760)); v['long220'] = sum(x > 20 for x in window(t, 220, 760))
    for n, a, b in (('b250', 60, 310), ('b500', 60, 560), ('one250', 1, 251), ('one500', 1, 501)):
        w = window(t, a, b); v[n + 'fps'] = 1000 * len(w) / sum(w); v[n + 'lost'] = lost(w); v[n + 'gap'] = max(w)
    runs.setdefault((m[1], m[2]), {}).setdefault(m[3], []).append(v)
NAMES = dict(fps='pictures/s, last 300', card='card ms/picture', slow1='slowest 1 % ms', start='start s', b250fps='first 250: pictures/s', b250lost='first 250: time lost ms', b250gap='first 250: longest gap ms', b500fps='first 500: pictures/s', b500lost='first 500: time lost ms', b500gap='first 500: longest gap ms',
             one250fps='1-250: pictures/s', one250lost='1-250: lost', one250gap='1-250: gap', one500fps='1-500: pictures/s', one500lost='1-500: lost', one500gap='1-500: gap', wfps='whole run: pictures/s', wlost='whole run: time lost ms', wslow1='whole run: slowest 1 % ms', long='pictures over 20 ms, whole run', long220='pictures over 20 ms, after picture 220', after='after loading: pictures/s', after1='after loading: slowest 1 %', aftercard='after loading: card ms', whole='all 3000: pictures/s', until='loading ends at picture', mhz='card MHz', watt='card W', scan='virus scanner s')
out = {}
for c, arms in sorted(runs.items()):
    arms['Ignis'] = arms.get('ignisA', []) + arms.get('ignisB', []); print(f"\n== {c[0]} {c[1]}   runs: " + ', '.join(f'{a} {len(v)}' for a, v in arms.items()))
    for k, name in NAMES.items():
        line = f'{name:28}'; q = {}
        for a in ('Ignis', 'chrome', 'edge', 'ignisA', 'ignisB'):
            x = [v[k] for v in arms.get(a, []) if k in v]
            if x: q[a] = [round(S.median(x), 2), round(min(x), 2), round(max(x), 2)]; line += f' {a} {q[a][0]:7.2f} ({q[a][1]:.2f}-{q[a][2]:.2f}) |'
        for b in ('chrome', 'edge'):
            if b in q and 'ignisA' in q and 'ignisB' in q:
                I, B = q['Ignis'], q[b]; apart = I[1] > B[2] or I[2] < B[1]; aa = abs(q['ignisA'][0] - q['ignisB'][0]); real = apart and abs(I[0] - B[0]) > aa
                line += f' vs {b}: ' + (f'{100 * (I[0] / B[0] - 1):+.1f} %' if real and B[0] else 'the same')
        print(line)
        if k not in ('mhz', 'watt', 'scan'): out.setdefault(f'{c[0]} {c[1]}', {})[name] = {a: {'median': v[0], 'lowest': v[1], 'highest': v[2], 'each run': [round(r[k], 2) for r in arms[a] if k in r]} for a, v in q.items() if a != 'Ignis'}
print('\ndropped or without result:', dropped or 'none')
if len(sys.argv) > 2: json.dump(out, open(sys.argv[2], 'w'), indent=1)
