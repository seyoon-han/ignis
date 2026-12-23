# The `ignis` tool

A web game goes in, a program for Windows or macOS comes out. How to use it: `docs/START.md` and `docs/PACKAGING.md`.

    cargo install --locked --path tool/build --bin ignis     # from the root of the repository
    ignis help

| Folder | What |
|---|---|
| `build/` | the command `ignis`; `template/` is the game that `ignis new` writes. The files of `kit/` are built into the program |
| `record/` | the manifest `ignis.game.json`, the list of runtime files, and `app.ignis`, the signed record of what a program may start |
| `launcher/` | the program a player starts. It checks the record, the package and the runtime's files, makes the start options and the environment itself, and starts the runtime. `app-switches.json` lists every option it may give |
| `pack/` | what tool and launcher share: signed blocks (Ed25519), hashes, safe file names; no cryptography of our own |
| `example/` | a game that counts its starts, and `demo.sh` |
| `prove/` | installs and plays packages in a real Chromium |

## What comes out

    windows/                             <program>.exe, game/, runtime/
    macos/<program>.app/Contents/        MacOS/, Resources/game/, Frameworks/ (the runtime)
      game folder:  game.swbn            the game: a signed web bundle, as Chromium's isolated web apps use it
                    app.ignis            the signed record
    steam/                               scripts for an upload with SteamPipe. Not tried with a real Steam account yet
    launcher-src/                        the source of the launcher for this game, to compile and sign yourself
    build-report.json                    every file with size and hash, warnings, what is still to do

`game.swbn` carries a signed table of hashes, one for each part of the file (`build/src/blocks.rs`). The Ignis runtime
starts a game of any size without reading it first and checks each part when it is read. Stock Chromium ignores the table
and checks the whole file. `ignis build` puts the files of the start together at the front; `"start"` in `ignis.game.json` may
be a list: `["index.html", "game.wasm", "level1.pak"]`.

## The key of a game

The first build writes `<program>.secret` and `ignis.app-id`. The public half of the key is the id of the game. **Without the
key nobody can update the game, and players lose their saves**: back it up and keep it out of version control. Commit
`ignis.app-id` and `ignis.builds`: the tool then notices a missing key and a version number that is used twice.

## What it protects, and what not

- The launcher checks the package's signature and the runtime's files at the start. The runtime checks every part of the game
  before its first use, and ends the game if a part was changed. Nobody can change a game and pass it on as yours without your key.
- The files are signed, not encrypted: whoever has the package can read them.
- The launcher checks files when the game starts. A program with the player's rights can change them afterwards, and can
  read and write the memory of the game. Decide on your server what counts.
- The search for forgotten secrets in your files finds accidents. It does not look into compressed files.

## Proof

    cargo test --manifest-path tool/Cargo.toml      # end_to_end.rs needs macOS
    cd tool && mkdir w && bash example/demo.sh target/release w         # macOS: build, sign, start, wrong order of signing
    node prove/prove.mjs --browser <Chrome for Testing 159> --ignis target/release/ignis --work p

`prove.mjs` installs packages in a stock Chrome of the same version, plays them, updates them and tries damaged ones. It needs
Node and `openssl` in the path (on Windows the one that comes with Git).
