# The runtime

A browser made from Chromium 159.0.8154.113 for games: `patches/` and the script that builds it. What each patch does and what
the result can not do: `docs/PATCHES.md`. **You do not need any of this to make a game**; the kit and `ignis run` work in Chrome.

    python3 browser/build/build.py --work ~/ignis-browser all

| Step | What it does |
|---|---|
| `fetch` | depot_tools, Chromium at one commit without its history, and the programs it is built with |
| `vendor` | Windows: NVIDIA DLSS 310.9.16 and AMD FidelityFX 2.4.0 from their makers' own repositories, compared with the hashes in `build/upscaler-files.txt`. Their licences are theirs: read them before you give a build to others |
| `check` | do all patches apply? Changes nothing |
| `patch` | writes the patched files; a file that is right already is not touched, so it is not compiled again |
| `args` | `args.gn`, your own key for the list of blocked games (`build/make-trust.py`), `gn gen` |
| `build` | the browser: `chromium/src/out/Ignis/Ignis.app` or `ignis.exe`. It starts from there |
| `folder` | `Ignis` in your `--work` folder: the browser as an installer would lay it out. `ignis run` and `ignis build` take it from there: set `IGNIS_BROWSER` to `Ignis/Ignis.app` or `Ignis\ignis.exe` in it |

`all` runs them in this order, except `check`, which it does not need. After a change in `patches/`, run `patch` and `build`.

## What you need

- About 100 GB of free disk, 32 GB of memory (64 is better), Python 3.9 or newer, Git. The first build is about 22 hours of work for
  one processor thread: 14 minutes with 96 at once, several hours on a PC. With `--thin-lto`, as for a release, longer.
- One whole run from an empty folder is on record: on Linux, building for Windows, 20 minutes with 96 threads, 44 GB in the `--work`
  folder without the compilers of the system. On Windows itself and on a Mac nobody has done it yet from this repository.
- **macOS on Apple silicon:** Xcode with the macOS 27 SDK, and its Metal toolchain (`xcodebuild -downloadComponent MetalToolchain`).
  We build with Xcode 27.2.
- **Windows 11, x64:** Visual Studio 2026 or 2022 with "Desktop development with C++" and "C++ ATL", and the Windows SDK
  10.0.28000 with its Debugging Tools; long paths switched on. The folder `--work` on an NTFS disk with a short path, `C:\ignis` for
  example. `python` instead of `python3`.
- Chromium's own pages about [macOS](https://chromium.googlesource.com/chromium/src/+/main/docs/mac_build_instructions.md) and
  [Windows](https://chromium.googlesource.com/chromium/src/+/main/docs/windows_build_instructions.md) say more.

## Before you give a build to anybody

It is a development build: the update keys are placeholders and the update address is an example, so it **never updates itself**.
A browser with a known hole is a danger for whoever uses it. `chrome/app/theme/ignis/README.md` (it comes with patch 0014) says what
a release needs: names, your own update server and keys, and a signature that Windows and macOS accept. Please do not call it
Ignis if you changed it.
