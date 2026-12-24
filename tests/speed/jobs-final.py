#!/usr/bin/env python3
"""jobs-final.py 'ignis=exe;chrome=exe|profile;edge=exe|profile' <rounds a-b of the game> <rounds a-b of the sample> <rounds a-b of the long runs> <seed> <out.json> [--stills]
The table of docs/SPEED.md: arms ignisA and ignisB are the same build; Chrome and Edge get a new copy of a profile that has fetched its settings. Order by chance inside each round."""
import contextlib, io, json, os, random, runpy, sys
A = sys.argv[1:]; P = dict(p.split('=', 1) for p in A[0].split(';')); sys.argv = ['x', 'chrome=x;ignis=x;edge=x', '0', '0', '1', os.devnull]
with contextlib.redirect_stdout(io.StringIO()): m = runpy.run_path(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'jobs.py'))
B = {}
for arm, k in (('ignisA', 'ignis'), ('ignisB', 'ignis'), ('chrome', 'chrome'), ('edge', 'edge')): exe, *prof = P[k].split('|'); B[arm] = {'exe': exe, 'args': m['SW'], **({'profile': prof[0]} if prof else {})}
game, page, arms, three, R = m['game'], m['page'], list(B), ['ignisA', 'chrome', 'edge'], random.Random(int(A[4]))
def long(a, n): g = game(a, '1440', n); return {**g, 'id': 'long-1440-%s-%d' % (a, n), 'q': g['q'].replace('n=759', 'n=3000'), 'limit': 110}
span = lambda s: range(int(s.split('-')[0]), int(s.split('-')[1]) + 1) if s != '0' else range(0)
G, S, L = map(span, A[1:4]); jobs = [{**game(a, '4k', 0), 'id': 'warm-game-' + a} for a in three] + [{**page(a, 0), 'id': 'warm-ssgi-' + a} for a in three if len(S)]
X = {x.split(':')[0]: x.split(':')[1].split('+') for x in A if x.startswith(('edge:', 'chrome:'))}   # more rounds of one browser, e.g. edge:6-8+5-6 (game, sample), mixed into the last rounds
more = [game(a, s, n) for a, v in X.items() for n in span(v[0]) for s in m['SIZE']] + [page(a, n) for a, v in X.items() if len(v) > 1 for n in span(v[1])]; R.shuffle(more); N = sorted({*G, *S, *L})
for n in sorted({*G, *S, *L}): r = [game(a, s, n) for a in arms for s in m['SIZE'] if n in G] + [page(a, n) for a in arms if n in S] + [long(a, n) for a in arms if n in L]; r += more[N.index(n)::len(N)]; R.shuffle(r); jobs += r
if '--stills' in A: jobs += [j for j in [{'id': 'still-' + a, 'browser': a, 'mode': 'seq', 'q': m['GAME'] + 'mb=0&' + m['SIZE']['1440'] + '&at=420', 'limit': 100} for a in arms] + [{'id': 'stillssgi-' + a, 'browser': a, 'mode': 'seq', 'page': 'three/examples/webgpu_postprocessing_ssgi.html', 'q': m['SIZE']['1440'] + '&at=420', 'limit': 70} for a in arms]]
json.dump({'browsers': B, 'jobs': jobs}, open(A[5], 'w'), indent=1); print(len(jobs), 'jobs')
