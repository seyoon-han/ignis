#!/bin/bash
# The whole way on a Mac: placeholder runtime, build, launcher, ad-hoc signatures, start, wrong signing order.
# Usage: demo.sh FOLDER_WITH_ignis_AND_fake-runtime EMPTY_WORK_DIR
# Needs cargo in PATH. Exit code 0 only if every step behaved.
set -u
here=$(cd "$(dirname "$0")" && pwd); bin=$(cd "$1" && pwd); cd "$2" || exit 2
[ -z "$(ls -A)" ] || { echo "work folder is not empty"; exit 2; }
work=$(pwd -P); bad=0
ok() { echo "== $1"; shift; "$@" > step.log 2>&1 && sed "s#$work#WORK#g;s#$HOME#HOME#g;s#$(id -un)#USER#g" step.log || { sed "s#$work#WORK#g;s#$HOME#HOME#g;s#$(id -un)#USER#g" step.log; echo "   ^^ SHOULD HAVE WORKED"; bad=1; }; }
no() { echo "== $1"; shift; "$@" > step.log 2>&1 && { echo "   ^^ SHOULD HAVE BEEN REFUSED"; bad=1; }; sed "s#$work#WORK#g;s#$HOME#HOME#g;s#$(id -un)#USER#g" step.log; }

v=159.0.8154.113
app=runtimes/$v/macos/files/Runtime.app/Contents
mkdir -p "$app/MacOS" runtimes/$v/windows/files
cp "$bin/fake-runtime" "$app/MacOS/Runtime"
cat > "$app/Info.plist" <<X
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>CFBundleExecutable</key><string>Runtime</string><key>CFBundleIdentifier</key>
<string>org.example.runtime</string><key>CFBundlePackageType</key><string>APPL</string></dict></plist>
X
echo "placeholder, not a program" > runtimes/$v/windows/files/runtime.exe
meta() { echo "{\"version\":\"$v\",\"platform\":\"$1\",\"program\":\"$2\",\"released\":\"2026-12-17\",\"min_os\":\"$3\",\"placeholder\":true}" > runtimes/$v/$1/runtime.json; }
meta macos Runtime.app/Contents/MacOS/Runtime 12.0
meta windows runtime.exe 10.0

cp -R "$here/web" "$here/icon.png" "$here/ignis.game.json" .
build() { "$bin/ignis" build --web web --game ignis.game.json --runtimes runtimes --advisories "$here/advisories.json" "$@"; }
run() { "$1/macos/first-light.app/Contents/MacOS/first-light" --no-sandbox --remote-debugging-port=9222; [ $? = 7 ]; } # 7: the fake runtime ran
sign() { codesign -s - -o runtime -f "$@"; }

ok "1. sign the runtime (stands for the studio's own Developer ID)" sign "$app/.."
ok "2. first build: a new key, no launcher yet" build --out first
export IGNIS_LAUNCHER_TEST=1 CARGO_TARGET_DIR=$work/target
ok "3. compile the launcher" cargo build -q --release --locked --offline --manifest-path first/launcher-src/Cargo.toml
ok "4. second build, with the launcher" build --out second --target macos --launcher-macos target/release/ignis-launcher
ok "5. sign the finished app from the outside" sign second/macos/first-light.app
ok "   the signature is good at every level" codesign --verify --deep --strict --verbose=1 second/macos/first-light.app
ok "6. start it with hostile switches: they do not arrive" run second
cp -R second third
# Two ad-hoc signatures with the same options are the same bytes. A real one contains the time, so it never
# is; the extra option stands for that.
ok "wrong order: sign again with --deep, which also signs the runtime" sign --deep -o runtime,hard third/macos/first-light.app
no "   the launcher refuses the changed runtime" run third
[ $bad = 0 ] && echo "ALL STEPS AS EXPECTED" || echo "SOMETHING WENT WRONG"
exit $bad
