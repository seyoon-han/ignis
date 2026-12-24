#!/usr/bin/env python3
"""jobs.py <folder with chrome/ ignis/ edge/ on the test machine, or name=path ...> <rounds> <rounds of scene C> <seed> <out.json>
Fixed before the first run (2026-12-23): arms, order, windows. Every arm gets the same switches."""
import json, random, sys
base, rounds, extra, seed, out = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]
paths = dict(p.split('=', 1) for p in base.split(';'))
SW = ["--do-not-de-elevate", "--user-data-dir=$PROF", "--no-first-run", "--no-default-browser-check", "--force_high_performance_gpu", "--disable-extensions", "--disable-background-networking", "--disable-backgrounding-occluded-windows",
      "--disable-renderer-backgrounding", "--disable-features=CalculateNativeWinOcclusion", "--disable-frame-rate-limit", "--disable-gpu-vsync", "--enable-webgpu-developer-features", "--window-size=1280,760", "--window-position=0,0", "$URL"]
browsers = {k: {"exe": paths[v], "args": SW} for k, v in (("ignisA", "ignis"), ("ignisB", "ignis"), ("chrome", "chrome"), ("edge", "edge"))}
SIZE = {"4k": "w=3840&h=2160", "1440": "w=2560&h=1440"}; GAME = "auto=1&s=10&step=60&ui=0&audio=0&loop=1&scale=1&quality=ultra&"
def game(arm, size, n): return {"id": f"game-{size}-{arm}-{n}", "browser": arm, "q": GAME + SIZE[size] + "&from=1&n=759", "limit": 100}
def page(arm, n): return {"id": f"ssgi-4k-{arm}-{n}", "browser": arm, "page": "three/examples/webgpu_postprocessing_ssgi.html", "q": SIZE["4k"] + "&n=759", "limit": 70}
R = random.Random(seed); arms = list(browsers); three = ["ignisA", "chrome", "edge"]
jobs = [{**game(a, "4k", 0), "id": "warm-game-" + a} for a in three] + [{**page(a, 0), "id": "warm-ssgi-" + a} for a in three]
for n in range(1, rounds + 1): r = [game(a, s, n) for a in arms for s in SIZE]; R.shuffle(r); jobs += r
for n in range(1, extra + 1): r = [page(a, n) for a in arms]; R.shuffle(r); jobs += r
for a in arms: jobs.append({"id": "still-" + a, "browser": a, "mode": "seq", "q": GAME + "mb=0&" + SIZE["1440"] + "&at=420", "limit": 100})
for a in arms: jobs.append({"id": "stillssgi-" + a, "browser": a, "mode": "seq", "page": "three/examples/webgpu_postprocessing_ssgi.html", "q": SIZE["1440"] + "&at=420", "limit": 70})
json.dump({"browsers": browsers, "jobs": jobs}, open(out, "w"), indent=1); print(len(jobs), "jobs")
