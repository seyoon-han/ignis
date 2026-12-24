# Speed beside Chrome and Edge

On a strong PC with an RTX 5090, a game runs about as fast in Ignis as in Chrome and Edge, and Edge starts most smoothly. On a computer with 8 processor threads, a game stutters much less in Ignis while it loads: it loses 3 to 7 times less time. That computer was one rented server with an L40S, not a usual gaming PC. We have not measured an ordinary PC with 8 threads.

Every value is the median (lowest–highest) of several runs, on 24 December 2026. "The same" means that the ranges overlap, or that the difference is no larger than between Ignis and itself.

## PC with an RTX 5090

| RTX 5090 | Ignis | Chrome 159 | Edge 159 | Result for Ignis |
|---|---|---|---|---|
| Rally game, 3840×2160: frames per second | 169 (168–170) | 167 (166–167) | 167 (166–167) | 1 % higher than Chrome and Edge ² |
| Rally game, 2560×1440: frames per second | 282 (270–282) | 270 (266–280) | 270 (268–280) | the same |
| three.js light sample, 3840×2160: frames per second | 414 (412–418) | 413 (412–414) | 413 (412–416) | the same |
| Rally game, 3840×2160: from opening the page to the first frame, s | 7.14 (7.04–7.20) | 6.98 (6.81–7.10) | 7.43 (7.42–7.54) | the same as Chrome, 4 % earlier than Edge |
| Rally game, 3840×2160: time lost to stutter, ms | 219 (193–239) | 258 (236–273) | 181 (168–214) | the same |
| Rally game, 2560×1440: time lost to stutter, ms | 502 (442–565) | 605 (588–662) | 384 (367–408) | 17 % less than Chrome, 31 % more than Edge |
| Rally game, 3840×2160: frames over 20 ms in one run | 6 (5–8) | 7 (6–9) | 5 (3–6) | the same |
| Rally game, 3840×2160: slowest 1 % of the frames, ms | 17.1 (15.1–20.3) | 16.9 (16.0–21.9) | 13.0 (12.0–14.4) | the same as Chrome, 32 % longer than Edge |

<sub>² We have not tested whether the file name makes this difference. See "The file name" below.</sub>

- The first frame comes 0.16 s later than in Chrome (median). The ranges overlap, so the table says "the same". We do not know the reason yet.
- Nobody will notice the 1 % more frames per second.

## Rented server with an L40S and 8 processor threads

| L40S | Ignis | Chrome 159 | Edge 159 | Result for Ignis |
|---|---|---|---|---|
| Rally game, 3840×2160: frames per second | 112 (110–114) | 102 (101–102) | 102 (100–102) | 10 % higher than Chrome, 11 % higher than Edge ¹ |
| Rally game, 2560×1440: frames per second while Ignis is still compiling | 155 (153–158) | 178 (177–183) | 173 (173–184) | 13 % lower than Chrome, 10 % lower than Edge |
| Rally game, 2560×1440, after loading: frames per second | 184 (180–187) | 174 (171–177) | 173 (173–175) | 6 % higher than Chrome, 7 % higher than Edge ¹ |
| three.js light sample, 3840×2160: frames per second | 256 (249–257) | 242 (239–252) | 240 (239–246) | the same as Chrome, 6 % higher than Edge ² |
| Rally game, 3840×2160: from opening the page to the first frame, s | 20.85 (20.61–20.99) | 20.74 (20.52–20.80) | 21.38 (21.23–21.56) | the same as Chrome, 2 % earlier than Edge |
| Rally game, 3840×2160: time lost to stutter, ms | 274 (249–299) | 1687 (919–1784) | 1788 (1002–2164) | 6.2 times less than Chrome, 6.5 times less than Edge |
| Rally game, 2560×1440, 3000 frames: time lost to stutter, ms | 531 (487–571) | 2134 (1779–2465) | 1833 (1381–2406) | 4.0 times less than Chrome, 3.5 times less than Edge |
| Rally game, 3840×2160: frames over 20 ms in one run | 7 (4–7) | 14 (12–21) | 16 (14–19) | half as many as Chrome, less than half as many as Edge |
| Rally game, 3840×2160: slowest 1 % of the frames, ms | 16.8 (14.1–18.6) | 34.4 (30.4–43.1) | 45.2 (29.3–45.3) | 51 % shorter than Chrome, 63 % shorter than Edge |

<sub>¹ The file name makes this difference, not our work. See the next section. ² We have not tested whether the file name makes this difference, too.</sub>

## The file name

We gave each browser the file name of the other and measured again on the server, 3 runs each. The frame rate follows the name in both directions. We think that the driver of the card treats programs by their names. The stutter does not follow the name.

| L40S, name test | Ignis | Ignis as `chrome.exe` | Chrome | Chrome as `ignis.exe` |
|---|---|---|---|---|
| Rally game, 3840×2160: frames per second | 112 (111–113) | 101 (100–101) | 101 (100–102) | 110 (110–111) |
| Rally game, 2560×1440, after loading: frames per second | 183 (182–185) | 172 (172–173) | 174 (173–174) | 183 (179–183) |
| Rally game, 3840×2160: time lost to stutter, ms | 261 (246–283) | 253 (238–278) | 1142 (1034–1755) | 1139 (917–1284) |
| Rally game, 2560×1440, 3000 frames: time lost to stutter, ms | 572 (499–594) | 450 (450–450) | 2120 (1791–2225) | 1904 (1588–2076) |
| Rally game, 3840×2160: frames over 20 ms in one run | 6 (6–6) | 7 (6–7) | 18 (15–27) | 20 (15–21) |
| Rally game, 3840×2160: slowest 1 % of the frames, ms | 15.8 (15.6–17.9) | 17.7 (16.6–17.9) | 40.8 (33.2–41.1) | 42.7 (38.2–44.4) |

One run of Ignis as `chrome.exe` at 2560×1440 was left out by the rule given below, so those two values stand on 2 runs.

## Why Ignis stutters less there

- Ignis compiles shaders at a lower priority than the game's own work, and on at most six threads at once ([patches](PATCHES.md) 0024 and 0030).
- The price is in the second row of the server's table. With 8 threads this work takes longer, and until it is done Ignis makes fewer frames per second at 2560×1440.
- Without these changes Ignis stuttered about as much as Chrome. An earlier build (without the memory protection described below), with our changes to the start of a game switched off, lost 1657 ms (1313–1929) in runs of 3000 frames, and 539 ms (511–557) with them. Chrome lost 1690 ms (1583–1732) beside it.

## Memory protection

Chromium can keep freed memory back for a moment, which makes some attacks harder. In Ignis only the browser's own process does that. Pages and the graphics process do not: there it made games start later and now and then one frame took much longer. Leaving it out there repaired a slow start and some long frames of our own. It is not why Ignis stutters less than Chrome on the server: it did so before, too.

Google Chrome covers the browser process in all 10 new profiles we looked at, the graphics process in 1, and pages in none. This compares one protection, not the security of the browsers.

## How we measured

- **Game.** [RallyBench: Trollvei 84](https://github.com/matthewthedude/rallybench) by Matthew Abides, quality "ultra". The sample is [`webgpu_postprocessing_ssgi`](https://github.com/mrdoob/three.js/blob/r188/examples/webgpu_postprocessing_ssgi.html) of three.js r188.
- **What a frame is.** The game's files are unchanged. We add a script that starts the next frame as soon as the last one is done, without waiting for the screen, and notes the time in the page. The game draws at the size given, in a small window (1280×760). So a frame here is the moment when the page's code was done, not a frame on the screen.
- **First start.** Every run is a first start with empty browser caches. We have not measured a second start. The driver of the card has a cache of its own. We did not empty it, and one run of each browser that does not count came first.
- **Computers.** PC: Core i9-14900K, 64 GB, GeForce RTX 5090 (driver 617.42), Windows 11 Pro, Edge 159.0.4402.72. Server: 8 threads of an AMD EPYC 7R13, 64 GB, L40S (driver 621.40), Windows Server 2025, Edge 159.0.4402.78. The two versions of Edge differ. On both: Google Chrome 159.0.8154.113 and an Ignis preview on Chromium 159.0.8154.113.
- **Settings.** All browsers got the same switches and a new copy of a profile for every run. Chrome's and Edge's profile had fetched the settings that Google and Microsoft switch on over the network. Ignis does not fetch such settings.
- **Runs.** 5 on the PC (4 for the sample) and 3 on the server (5 for the runs of 3000 frames), in mixed order. Ignis ran twice as often, as a check against itself. A run lasts 2 to 10 seconds after the first frame, one of 3000 frames 17 to 20.
- **Left out.** One Ignis run (PC, 2560×1440), because another program was working. The rule for that was set before.
- **What is counted.** Frames per second: frames 460 to 760 of a run; "after loading": frames 1501 to 3000. Stutter: the whole run, 760 frames, or 3000 where the table says so. Time lost is what late frames (more than 1.8 times the median) took beyond the median. "Slowest 1 %" is the 99th percentile: one frame in a hundred takes longer.
- **Changed on the way.** After seeing part of the numbers we changed the stutter rows to count the whole run. On the PC this made Ignis look worse. On the server it made its lead in time lost smaller, and its long frames and its slowest 1 % look better.
- **Limits.** These are pages in the browser, not finished programs, and one game on two computers. This says nothing about other games, AMD or Intel cards, other GeForce cards, or macOS.

## Repeat it

The scripts that made these tables are in [`tests/speed`](../tests/speed/README.md), for Windows and a card of NVIDIA. For a quick look, the game has a tool of its own (Node 22.18 or newer). In a copy of the game run `npm install` and `npm run dev`. In a second window set the variable `CHROME` to the program file of the browser and run:

```
node tools/bench.mjs hz=500 s=10 to=700 scale=1 quality=ultra "more=&w=3840&h=2160"
```

It counts differently, so compare the browsers with each other, not with our tables. On the server it showed a much smaller difference than our table, in 2 runs each: Ignis 94.4 and 94.0, Chrome 91.9 and 90.5, Edge 88.6 and 88.8 frames per second.
