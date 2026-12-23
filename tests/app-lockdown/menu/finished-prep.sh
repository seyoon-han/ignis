#!/bin/bash
# finished-prep.sh <folder of the packaging tool> <an Ignis.app> <work folder>   builds the packaging tool and the
# launcher of its example game, once; finished.sh then makes a finished game of any build in a few seconds. Needs cargo.
set -eu; T=$(cd "$1" && pwd); A=$(cd "$2" && pwd); mkdir -p "$3"; C=$(cd "$3" && pwd); export CARGO_TARGET_DIR=$C/t
(cd "$T" && cargo build --release 2>&1 | tail -2)
ex=$T/example; V=159.0.8154.113; G=$C/game; rm -rf "$G"; mkdir -p "$G/runtimes/$V/macos/files"; cd "$G"
cp -Rc "$A" "runtimes/$V/macos/files/Ignis.app"; cp -R "$ex/web" web; cp "$ex/icon.png" "$ex/ignis.game.json" "$ex/advisories.json" .
# A page's title as a page on the web has it, beginning with the game's name, and another one after 2 s.
echo '<script src="t.js"></script>' >> web/index.html
# And a page that takes the whole screen and the keyboard on a click, the pointer on "p", and never gives a key back.
cat > web/t.js <<'JS'
const was = localStorage.getItem('s5save'); localStorage.setItem('s5save', 'kept'); if (was) localStorage.setItem('s5read', 'read-' + was);
document.documentElement.style.cssText = 'box-sizing:border-box;height:100vh;margin:0;border-top:12px solid #f0f;border-bottom:12px solid #0ff';
document.title = 'First Light: x in your browser'; setTimeout(() => { document.title = 'First Light, still in your browser'; }, 2000);
addEventListener('click', async () => { if (!document.fullscreenElement) { await document.documentElement.requestFullscreen(); await navigator.keyboard.lock(); } });
addEventListener('keydown', e => { if (e.key === 'p') document.body.requestPointerLock(); if (e.key === 'l') navigator.keyboard.lock(); e.preventDefault(); }, true);
addEventListener('keyup', e => e.preventDefault(), true);
JS
printf '{"version":"%s","platform":"macos","program":"Ignis.app/Contents/MacOS/Ignis","released":"2026-12-22","min_os":"12.0"}\n' $V > "runtimes/$V/macos/runtime.json"
"$C/t/release/ignis" build --web web --game ignis.game.json --runtimes runtimes --advisories advisories.json --target macos --channel direct --out source > source.txt
IGNIS_LAUNCHER_TEST=1 cargo build -q --release --locked --manifest-path source/launcher-src/Cargo.toml --target-dir "$C/l"
ls -l "$C/l/release/ignis-launcher" "$C/t/release/ignis" | cut -c25-
