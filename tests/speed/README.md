# Speed beside other browsers

The scripts behind the tables of [docs/SPEED.md](../../docs/SPEED.md), as we ran them. We took out only what served other tests of ours.
They need Windows 11 or Windows Server, a card of NVIDIA (`nvidia-smi` gives its state), Node 22.18, and Python 3.

`run.mjs` starts one browser after the other, each with a profile of its own, and serves the page on `127.0.0.1`. Into the page it
puts a script (`inject.js` for the game, `inject-page.js` for the three.js sample) that starts the next frame as soon as the last one
is done and notes the time of each. It also notes how much other programs worked meanwhile. At the end of a run it closes the
processes that have its profile in their command line, and no others.

## 1. The pages

```sh
git clone https://github.com/matthewthedude/rallybench game      # or examples/rallybench/game of this repository
cd game && npm install && npx vite build && cd ..
git clone --depth 1 --branch r188 https://github.com/mrdoob/three.js three
```

Make a folder `pages`: the game's `dist` as `pages/orig`, and of three.js the folders `build` and `examples` in `pages/three`.

## 2. The browsers

Chrome and Edge fetch settings from their makers and switch features on with them. A new profile does not have them yet:

```sh
node trials.mjs fetch "C:\Program Files\Google\Chrome\Application\chrome.exe" C:\speed\new 1 120
node trials.mjs slim C:\speed\new\p1 C:\speed\chrome-profile
```

The first line opens the browser for two minutes and closes it again; do it twice, because the settings count from the next start on.
Fetch them on the computer that you measure: Edge did not take them over from another one. The same for Edge, with a folder of its own.

## 3. The list of runs, and the runs

```sh
python3 jobs-final.py "ignis=C:\ignis\ignis.exe;chrome=C:\...\chrome.exe|C:\speed\chrome-profile;edge=C:\...\msedge.exe|C:\speed\edge-profile" 1-5 1-4 0 1 jobs.json
node run.mjs C:\speed\pages jobs.json results 8931
python3 table.py results
```

The numbers after the browsers: rounds of the game, rounds of the sample, rounds of the runs of 3000 frames (`0`: none), and the seed of
the order. Ignis stands twice in the list, as a check against itself. The first run of each browser does not count: the driver of the card keeps
shaders of its own. Leave the computer alone meanwhile, and keep its screen on.

`table.py` prints the median, the lowest and the highest value of every row. "The same" means that the ranges overlap, or that the difference is
no larger than between Ignis and itself. It names the runs that it left out: those in which another program used more than 3 seconds of processor time.
