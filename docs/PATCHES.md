# What the runtime changes in Chromium

The runtime is Chromium 159.0.8154.113 with the patches in `browser/patches`: Chromium itself, Dawn (its WebGPU) and one for
BoringSSL. `series` in each folder names them in the order in which they are applied; the numbers have gaps.

The rule behind them: new code goes into new files, files of Chromium get a few lines. Ordinary web pages get no new
interface from it. Games get more: a game that is installed or built into a program, and the folder of a developer under
`ignis run`.

## Chromium

| Patch | What it does, and why |
|---|---|
| 0001 game tier | Experimental WebGPU features (ray query, resource tables) for games only. Without it they could only be switched on for every website at once |
| 0002 game app | A signed game package runs in its own window; no developer tools, remote debugging or extensions inside |
| 0003 DLSS preload | On a PC with an NVIDIA card the graphics process loads NVIDIA's two libraries from the browser's own folder before its sandbox closes |
| 0004 ray query and upscale | The names and checks for both in JavaScript, and the way to the graphics process |
| 0005 app lockdown | A stand-alone game starts with fixed settings: start switches, environment and policies that would weaken it are refused. It has a profile of its own, and a list of games that may no longer start, signed by whoever made the build (`make-trust.py`). It never runs its network process without a sandbox |
| 0008 canvas output | An installed app may offer a picture to other programs on Windows, for example to a streaming program (Spout), after the person agreed. The browser shows a sign while it does |
| 0009 strong graphics card | On a computer with two graphics cards a game runs on the strong one |
| 0010 MetalFX | macOS: the graphics process may use Apple's network for upscaling from inside its sandbox |
| 0011 upscaler kind | A page can read which kind of upscaler it got |
| 0014 own product | Our name, icon, profile folder, registry entries and update address, all from one file (`chrome/app/theme/ignis/BRANDING`). No usage statistics, no field trials. What Chromium leaves to Google's servers to switch on has a fixed value here, among it the network sandbox on Windows. Memory that the browser's own main thread has freed is held back until its task is done, which makes some attacks harder; Chromium does this for the last 512 KB only. Pages and the graphics process are left out, as in Chromium: with them a large game started 0.6 to 1.2 s later, and about every second and a half one picture took four times as long |
| 0015, 0019 big games | A game package carries a signed table of hashes: a game of any size starts at once and each part is checked when it is read, instead of the whole file first. An install that shares its disk space with the package. A repair that can be done any number of times |
| 0017 agent side | When a program drives the browser (MCP, DevTools), the browser itself asks the person before something that cannot be undone, in a window that the program cannot press. Input names the document it is meant for. Packaged games are not reachable |
| 0018 upscale truth | `getUpscalerSupport()` says before a game asks what it will get. What NVIDIA's driver had to compile is kept for the next start, in a store that only the browser writes |
| 0020 steady present | A game that fills the screen draws in step with the display: on macOS from the display's own clock, on Windows without a queue of finished pictures, so the mouse is not late |
| 0023 game saves | A stand-alone game ends only when its saves are on the disk |
| 0024 fast start | A packaged game is checked without a hidden page; driver, shaders and NVIDIA's answer are prepared while the program starts; games have a shader cache of their own (256 MB) |
| 0025 busy computer | Windows: helper threads of a game keep normal priority, so that it closes at once also when every core is busy |
| 0026 install (Windows) | Install, update, repair and removal without administrator rights. The update server only chooses the signed package, not how it is run; an older installer is not started. Three files of Microsoft's C++ runtime lie beside AMD's library, which does not load without them. When an administrator has installed for everybody and another person removes it, the entry of the uninstaller in that administrator's own part of the registry stays; it does nothing |
| 0027 install (macOS) | One script signs updater, browser and disk image; updates refuse older versions; a removal script |
| 0028 saves stay | No part of the browser deletes the saves of a game by itself: not a full disk, not a damaged file, not a file that another program holds |
| 0029 fast math | A game may ask for faster, less exact shader arithmetic: `createShaderModule({ code, strictMath: false })`. Off by default, because some shaders then draw something wrong |
| 0030 fair compiler | Windows: at most six threads compile shaders in the background, and they no longer go before the page's own thread. In the rally game at 4K on a computer with 8 processor threads (L40S), late pictures cost 181 to 256 ms after the start instead of 883 to 1865 ms (our own builds before and after this patch, 23 December). The price: while other programs keep every processor busy, a game starts about 9 % later |
| 0031 game updates | An installed game is replaced only by a file that was read whole and found good; the version before comes back if the new one is damaged. A game that does not start says why |
| 0032 short line | Windows, with 0020: while the graphics card cannot keep up, one picture waits for the display instead of three |
| 0033 own name | Texts of Chromium that name the product get our name, in all languages; the Chromium project and its authors keep theirs |
| 0034 honest UI | No Chrome logo, and no switch or promise for Google services that this build does not have |
| 0035 install, part two | Windows: installed games come back after the browser was removed and installed again; "About" asks our updater |
| 0036 start page | A new tab shows the installed games and the sites you often visit, from your own computer; no server is asked |
| 0037 start page 2 | Each game's card has a menu: play, desktop shortcut, details with the publisher, remove. The window that removes a game says that its saves go too |
| 0038 program name | The program is `ignis.exe` on Windows, not `chrome.exe`: graphics drivers know the large browsers by the names of their files and treat them differently |
| 0039 only the game | The window of a stand-alone game shows nothing of a browser: no menu button, no address, no context menu, no offer to translate or to keep passwords. Keys belong to the game, and no notice about leaving full screen covers it. The ways out always work, also when the game has locked the keyboard: Esc held down, F11 and Alt+F4, on macOS Control+Command+F and Command+Q. While a game starts, its window shows no light placeholder of a browser. On macOS the first menu says Hide and Quit with the name of the game, full screen by key shows no title strip, a page handed over from another device is not opened, and the key for the cookies of a game is a keychain item of its own. A game that is installed in the browser keeps its menu and the notice |
| 0040 the name of the game | The window of a stand-alone game bears the name from `ignis.game.json`, whatever its page calls itself. On Windows the taskbar shows that name and the icon of the game, one button for each game, and a pin starts the game. When the runtime inside a finished game is started by itself, it starts the game and never opens a browser; if it cannot, it says so and ends with exit code 173 |
| 0041 ask when needed | macOS. A new program asked its player twice about notifications on the very first start, as every Chromium does. Now macOS asks when a page or game first shows a notification |
| 0042 screen stays on | The screen stays on while somebody plays a stand-alone game, also with a gamepad and without touching mouse or keyboard. It may go dark again when nothing was pressed or moved for 15 minutes, when another program is in front, and while the computer is locked. The browser and a game installed in it behave as before |
| 0043 shops | A finished game can ask the shop it came from, Steam or the Epic Games Store, through one built-in module, `ignis:shop`: the player's language, a ticket for your own server, achievements, a room for friends. The shop's library runs in a process of its own and never in the browser, and a website does not know the module. Built and tested with libraries that we wrote in the place of the shops' own, not yet with the real shops: [STORES.md](STORES.md) |
| 0044 game settings | Three settings of `ignis.game.json` for a finished game: start in full screen, a window of fixed size, and graphics as a website has them. The browser reads the last one in the signed package, so no start switch gives a game more. A game finds its window as the player left it. When its page leaves full screen, the window does too |
| 0045 leave nothing behind | A finished game writes nothing into the player's registry and nothing into the preferences of an installed Ignis, and takes the entry of its sandbox away when it ends. What stays is listed in [PACKAGING.md](PACKAGING.md#what-stays-on-the-players-computer) |

## Dawn

| Patch | What it does |
|---|---|
| 0001 to 0004 ray query | Acceleration structures and ray query for WebGPU: the interface and the shader language, Direct3D 12, Metal, the description. |
| 0005 | Warnings that Chromium's build treats as errors |
| 0010, 0011 upscale | One interface for upscaling (`createUpscaler`) and MetalFX on macOS |
| 0012, 0013 | DLSS super resolution and ray reconstruction on NVIDIA RTX cards, Direct3D 12; asked only when a game wants it |
| 0014 | FSR on other cards with Direct3D 12, a filter of our own where there is nothing else |
| 0015, 0018 | Repairs found by fuzzing; instances with a scale of zero |
| 0016 | Resource tables in compute shaders on Metal |
| 0017, 0019, 0021 | Dawn's part of 0018 and 0024 above; MetalFX compiles its first scaler beside the game instead of in front of it |
| 0022 | When the library of the graphics card's maker cannot be loaded, the page and the console say which one and why |

BoringSSL 0001 turns bits with one instruction in SHA-512, so that the efficiency cores of a Mac check a package faster.

## What is not there

- **No service of Google works:** no sign-in, no sync, no translation, and **no warning about dangerous sites** (Safe Browsing
  needs a key and a server of whoever makes the build: `BRANDING` has a place for them).
- **No updates by themselves.** The updater is in, but nobody runs a server for it yet. A browser without security updates is
  no browser for your bank: use it for games.
- **A release needs values that only you have.** The keys for updates and for the list of blocked games are your own
  (`browser/build/cup_key_tool.py`, `make_crx3.py`, `make-trust.py`). Set `MAC_TEAM_ID` in `BRANDING` to your Apple Team ID: the
  signing script of 0027 refuses a release without it, and a macOS updater that was built without it takes a disk image of another
  signer and only notes that in its log.
- Codecs with patents (H.264, AAC) are switched on in the build scripts. Whoever gives out such a build answers for the licences.

## Another version of Chromium

`browser/build/build.py` names the commits. Change them there, run `check`, and repair the patches that no longer apply:
most of the work is in the few lines inside Chromium's own files.
