#!/bin/bash
# finished.sh <Ignis.app> <work folder of finished-prep.sh>   on a Mac, in a session with a screen. A finished game of
# that build, opened as a player opens it: the menu bar, the Dock name, keys and a right click of a browser, Command+W,
# Command+Q, and the engine inside the game opened by itself. The terminal needs the Accessibility permission. Screenshots and the menu bar go to $OUT (<work>/out).
# The finished game keeps a key in the login keychain ('First Light Safe Storage'; a build from before that used
# 'Ignis Safe Storage'). The test removes both, and ends macOS's password window if one opens. An Ignis that you use
# keeps your saved passwords under 'Ignis Safe Storage', so on a Mac that has that key the test stops before it
# touches anything (FORGET_IGNIS_KEY=1 runs it all the same).
set -u; APP=$(cd "$1" && pwd); C=$(cd "$2" && pwd); H=$(cd "$(dirname "$0")" && pwd); O=${OUT:-$C/out}; mkdir -p "$O"; V=159.0.8154.113; G=$C/game
[ "${FORGET_IGNIS_KEY:-}" = 1 ] || ! security find-generic-password -s 'Ignis Safe Storage' > /dev/null 2>&1 || { echo "this Mac has a key 'Ignis Safe Storage', which the test removes: not started (FORGET_IGNIS_KEY=1 runs it all the same)"; exit 5; }
forget() { for k in 'Ignis Safe Storage' 'First Light Safe Storage'; do while security delete-generic-password -s "$k" > /dev/null 2>&1; do :; done; done; }
[ -z "$(pgrep -u "$(id -u)" -x SecurityAgent)" ] || { echo 'a password window of somebody else is open: not started'; exit 5; }
swiftc -O "$H/menu.swift" -o "$C/menu" || exit 2
cd "$G" && rm -rf "runtimes/$V/macos/files/Ignis.app" v1 && cp -Rc "$APP" "runtimes/$V/macos/files/" && "$C/t/release/ignis" build --web web --game ignis.game.json --runtimes runtimes --advisories advisories.json --target macos --channel direct --out v1 --launcher-macos "$C/l/release/ignis-launcher" > v1.txt || { cat v1.txt; exit 3; }
game=$G/v1/macos/first-light.app; prog=$game/Contents/Frameworks/Ignis.app/Contents/MacOS/Ignis
# A profile that an earlier run left has the page of that run under the same version number: the game would refuse.
id=$(grep -o 'app id: .*' "$G/v1.txt" | awk '{print $3}' | cut -c1-32); rm -rf "$HOME/Library/Application Support/Ignis Games/${id:?}"
forget; : > "$O/asked.txt"; ( while sleep 2; do for p in $(pgrep -u "$(id -u)" -x SecurityAgent); do echo "password window cancelled (pid $p)" >> "$O/asked.txt"; kill -9 "$p"; done; done ) & guard=$!
had=; [ -d "$HOME/Library/Application Support/Ignis Games" ] && had=1
# A stand-in for the key of an installed Ignis, made here under its name: the game may neither read it (macOS would ask
# for a password) nor change it. This Mac has no real one, or the script has stopped above.
stamp() { security find-generic-password -s "$1" -a "$2" 2>/dev/null | grep -E '"(cdat|mdat)"'; }
security add-generic-password -s 'Ignis Safe Storage' -a Ignis -w s5-stand-in || exit 3; theirs=$(stamp 'Ignis Safe Storage' Ignis)
# The test ends processes by force: macOS would then ask over the next start whether to reopen windows.
bid=$(defaults read "$APP/Contents/Info" CFBundleIdentifier); defaults write "$bid" ApplePersistenceIgnoreState -bool YES
end() { for p in $(pgrep -f "^$G/"); do kill "$p" 2>/dev/null; done; sleep 1; for p in $(pgrep -f "^$G/"); do kill -9 "$p" 2>/dev/null; done; kill "$guard" 2>/dev/null; forget; defaults delete "$bid" ApplePersistenceIgnoreState 2>/dev/null
  [ -n "$had" ] || rm -rf "$HOME/Library/Application Support/Ignis Games"; }; trap end EXIT
bad=0; row() { if [ "$2" = 0 ]; then echo "ok   $1${3:+ - $3}"; else echo "FAIL $1${3:+ - $3}"; bad=$((bad + 1)); fi; }
# The engine's own process: with the game's switch (a game), or without it (opened by itself).
engines() { ps -ax -o pid=,command= | grep -F "$prog" | grep -vF -e --type= | grep -vF 'grep -F'; }
running() { engines | grep -F -e --ignis-app= | awk '{print $1; exit}'; }
bare() { engines | grep -vF -e --ignis-app= | awk '{print $1; exit}'; }
start() { open -n "${1:-$game}"; pid=; n=; for i in $(seq 60); do pid=$(running); [ -n "$pid" ] && n=$("$C/menu" windows $pid 2>/dev/null) && [ "${n:-0}" -ge 1 ] && break; sleep 0.5; done; sleep 4; [ -n "$pid" ] && [ "${n:-0}" -ge 1 ]; }
stop() { for p in $(pgrep -f "^$G/"); do kill "$p" 2>/dev/null; done; sleep 3; for p in $(pgrep -f "^$G/"); do kill -9 "$p" 2>/dev/null; done; }
"$C/menu" dismiss 1 > /dev/null 2>&1
start; row 'the finished game starts and has a window' $? "windows ${n:-none}"; [ -n "$pid" ] || exit 1
aid=$(engines | grep -o -- '--ignis-app-id=[a-z0-9]*' | head -1 | cut -d= -f2)
mine=$(stamp 'First Light Safe Storage' "$aid"); [ -n "$mine" ]; row "the game keeps its key in an item of its own" $? "account '$aid'"
stop; start || row 'the game starts a second time' 1
[ "$(stamp 'First Light Safe Storage' "$aid")" = "$mine" ] && [ ! -s "$O/asked.txt" ]; row 'a second start finds that item again, with no password window' $?
[ "$(stamp 'Ignis Safe Storage' Ignis)" = "$theirs" ] && [ "$(security find-generic-password -s 'Ignis Safe Storage' -a Ignis -w 2>/dev/null)" = s5-stand-in ] && [ ! -s "$O/asked.txt" ]
row "an installed Ignis's key (a stand-in) is neither read nor changed by the game" $?
said=$("$C/menu" title $pid); [ "$said" = 'First Light' ]; row "the window says the game's name, not what its page calls itself" $? "it says '$said'"
"$C/menu" bar $pid > "$O/bar.txt" 2>&1; screencapture -x "$O/game.png" 2>/dev/null
# The names that macOS takes from the engine's own bundle are a known fault: they are reported and not counted.
first=$(head -1 "$O/bar.txt" | cut -d: -f1); dock=$("$C/menu" name $pid)
case $first in Ignis) echo "open the first menu bears the game's name - known fault: it says 'Ignis'; Dock and Force Quit: '$dock'" ;;
*) [ "$first" = 'First Light' ]; row "the first menu bears the game's name" $? "it says '$first'; Dock and Force Quit: '$dock'" ;; esac
[ "$(wc -l < "$O/bar.txt" | tr -d ' ')" = 4 ]; row 'the menu bar is the program, Edit, View and Window' $? "$(cut -d: -f1 < "$O/bar.txt" | tr '\n' ',')"
! grep -q 'in your browser' "$O/bar.txt"; row 'no menu says what the page calls itself' $?
found=$(sed -E 's/(서비스|Services) \[[^]]*\]//; s/(모두 확대\/축소|Zoom All)//g; s/^((창|Window):.*)\| (확대|Zoom) \|/\1|/' "$O/bar.txt" | grep -oiE 'Settings|Preferences|About|History|Bookmark|Developer|Find|Reload|Zoom In|Print|Downloads|Extensions|Task Manager|New Tab|New Window|Open Location|설정|정보|방문 기록|북마크|개발자|찾기|새로고침|확대|인쇄|다운로드|확장|작업 관리자|종료하기 전 경고|Warn Before Quitting' | sort -u | tr '\n' ','); [ -z "$found" ]; row 'nothing of a browser is named in it' $? "$found"
# The first menu's own entries, without the Services submenu: "Hide" and "Quit" carry the game's name.
own=$(head -1 "$O/bar.txt" | sed -E 's/^[^:]*: //; s/(서비스|Services) \[[^]]*\]//')
case $first in Ignis) ;; *) [ "$(echo "$own" | grep -o 'First Light' | wc -l | tr -d ' ')" -ge 2 ] && ! echo "$own" | grep -q Ignis; row "Hide and Quit in the first menu name the game" $? "$own" ;; esac
"$C/menu" shown $pid > "$O/shown.txt"; base=$(wc -l < "$O/shown.txt" | tr -d ' '); echo "     on the screen: $(tr '\n' ';' < "$O/shown.txt")"
still() { sleep 1.2; kill -0 $pid 2>/dev/null && [ "$("$C/menu" windows $pid 2>/dev/null)" = 1 ] && [ "$("$C/menu" shown $pid | wc -l | tr -d ' ')" = "$base" ]; row "$1 opens and closes nothing" $? "$("$C/menu" shown $pid 2>/dev/null | tr '\n' ';')"; }
"$C/menu" key $pid 17 cmd; still 'Command+T'; "$C/menu" key $pid 45 cmd; still 'Command+N'; "$C/menu" key $pid 37 cmd; still 'Command+L'; "$C/menu" key $pid 122; still 'F1'
"$C/menu" key $pid 43 cmd; still 'Command+comma'; "$C/menu" key $pid 16 cmd; still 'Command+Y'; "$C/menu" key $pid 34 cmd alt; still 'Command+Option+I'
click=$("$C/menu" rightclick $pid); echo "     right click: $click"; case $click in clicked*) still 'a right click' ;; *) row 'a right click could be made' 1 "$click" ;; esac
"$C/menu" key $pid 13 cmd; sleep 2; kill -0 $pid 2>/dev/null && [ "$("$C/menu" windows $pid 2>/dev/null)" = 1 ]; w=$?; row 'Command+W leaves the game as it is' $w "$(kill -0 $pid 2>/dev/null && echo "running, windows $("$C/menu" windows $pid)" || echo 'the game ended')"
if [ $w != 0 ]; then for p in $(pgrep -f "^$G/"); do kill "$p" 2>/dev/null; done; sleep 3; start || row 'the game starts again' 1; fi
# Over a finished game nothing says how to leave full screen, and every way out still leads out. A notice would be a
# window of its own.
"$C/menu" key $pid 35; sleep 1; n=$("$C/menu" shown $pid | wc -l | tr -d ' '); screencapture -x "$O/pointer.png" 2>/dev/null
[ "$n" = "$base" ]; row 'pointer lock: no notice' $? "windows on the screen $n, before $base"; "$C/menu" key $pid 53; sleep 1
full() { "$C/menu" full $pid; }; into() { "$C/menu" click $pid > /dev/null; sleep 3; }
into; f=$(full); k=$("$C/menu" small $pid); "$C/menu" shown $pid > "$O/full-windows.txt"; screencapture -x "$O/full.png" 2>/dev/null
[ "$f" = yes ] && [ "$k" = 0 ]; row 'full screen with the keyboard locked: no notice stands over the game' $? "full screen $f, small windows $k, all: $(tr '\n' ';' < "$O/full-windows.txt")"
"$C/menu" key $pid 53; sleep 1.5; [ "$(full)" = yes ]; row "a short Esc is the game's" $?
"$C/menu" hold $pid 53 3; sleep 1.5; [ "$(full)" = no ]; row 'Esc held leads out' $?
# Control+Command+F and Command+Q, with the keyboard locked and not, in the window and in full screen. "l" makes the
# page lock the keyboard where it is; a click takes the screen and the keyboard. The page takes every key.
fkey() { "$C/menu" key $pid 3 ctrl cmd; sleep 2.5; }
fkey; w=$(full); screencapture -x "$O/full-key.png" 2>/dev/null; e=$("$C/menu" edges $pid "$O/full-key.png"); fkey; [ "$w" = yes ] && [ "$(full)" = no ]; row 'Control+Command+F into full screen and out again, keyboard not locked' $? "full screen after the first: $w"
[ "$e" = filled ]; row 'in full screen by key the page fills the screen' $? "$e"
"$C/menu" key $pid 37; sleep 1; fkey; w=$(full); [ "$w" = yes ]; row 'Control+Command+F into full screen, keyboard locked' $?
fkey; [ "$w" = yes ] && [ "$(full)" = no ]; row 'Control+Command+F out of full screen, keyboard locked' $?
into; w=$(full); fkey; [ "$w" = yes ] && [ "$(full)" = no ]; row "Control+Command+F out of the game's own full screen with its keyboard lock" $? "was full screen $w"
for c in 'in the window, keyboard not locked:' 'in full screen, keyboard not locked:f' 'in the window, keyboard locked:l' "in the game's own full screen with its keyboard lock:c"; do
  stop; start || { row "the game starts again for Command+Q ${c%:*}" 1; continue; }
  case ${c##*:} in f) fkey ;; l) "$C/menu" key $pid 37; sleep 1 ;; c) into ;; esac
  state="full screen $(full)"; "$C/menu" key $pid 12 cmd; for i in $(seq 20); do kill -0 $pid 2>/dev/null || break; sleep 0.5; done; sleep 2
  [ -z "$(pgrep -f "^$G/")" ]; row "Command+Q ends it, ${c%:*}" $? "$state"
done
# A double click on the engine inside the game (and a Dock icon that was kept of it) opens the game, never a browser.
engine=$game/Contents/Frameworks/Ignis.app
start "$engine"; s=$?; by=$([ -n "$pid" ] && ps -o command= -p $(ps -o ppid= -p $pid))
[ $s = 0 ] && [ -z "$(bare)" ] && case $by in "$game/Contents/MacOS/"*) true ;; *) false ;; esac
row 'the engine inside, opened by itself, starts the game' $? "windows ${n:-none}, started by '${by##*/}'"; stop
own=$game/Contents/MacOS/first-light; mv "$own" "$C/launcher.aside"
open -n "$engine"; sleep 6; pid=$(bare); screencapture -x "$O/no-launcher.png" 2>/dev/null
[ -n "$pid" ] && [ "$("$C/menu" windows $pid 2>/dev/null)" = 0 ] && [ -z "$(running)" ]
row 'with no launcher the engine inside says why, and opens no browser' $? "$([ -n "$pid" ] && echo "waiting with its message, windows $("$C/menu" windows $pid)" || echo 'it ended without a message') (see no-launcher.png)"
"$C/menu" dismiss 1 > /dev/null 2>&1; stop; mv "$C/launcher.aside" "$own"
[ -s "$O/asked.txt" ] && row 'macOS asked for no password' 1
echo "bad: $bad"; exit $bad
