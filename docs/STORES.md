# How a game gets onto Steam or the Epic Games Store

`ignis build` makes the folder that a shop wants, and the script that uploads it. The rest is between you and the
shop: an account, a store page, a review.

**In progress.** This part is built and tested with stand-in libraries, and with the shops' own libraries without an
account; not yet with a real shop. Plan time of your own for the first try, and tell us what you find
([CONTRIBUTING.md](../CONTRIBUTING.md#game-developers)).

**What we have not tried.** We have no app in either shop yet. Everything below was tested on Windows and macOS with
libraries that we wrote in the place of Steam's and Epic's; two windows of one finished game on Windows only. Their
own libraries also ran, but without a shop and without a player: the game starts, gets the answer `offline` or
`refused`, and closes. No real login, no real achievement and no real upload has run. The shops' overlays do not show
over the game. Also not tried: Steam's DRM wrapper (it changes the program that you signed), Steam Cloud (a save is a
browser profile, not one file), Family Sharing (let your server compare `ownersteamid` with `steamid`), and a shop's
library that floods the game with messages.

## What it costs

| | Steam | Epic Games Store |
|---|---|---|
| Fee | USD 100 for each game [1] | USD 100 for each product, plus local tax [2] |
| Paid back | after USD 1,000 of revenue [1] | after USD 1,000 of revenue [2] |
| Before the first release | 21 days after the fee [3]; the "coming soon" page is public for two weeks [3] | trader check, tax form and payout account take up to two weeks [2] |
| Review | store page 3 to 5 business days [4]; then the build, 1 to 5 days [3] | 2 or more days [5] |
| Who | a person or a company | an adult with an organisation of the type "Enterprise" [2] |

Read on 23 and 24 December 2026 at: [1] `partner.steamgames.com/doc/gettingstarted/appfee`, [2]
`dev.epicgames.com/docs/epic-games-store`, "Manage your organization" and "Onboarding", [3]
`…/doc/gettingstarted/onboarding`, [4] `…/doc/store/releasing`, [5] `dev.epicgames.com/docs/epic-games-store`, "Submit
for final review". Prices and times change: look there. Ignis takes nothing.

## In your game

Your game says the same thing to every shop. `web/kit/shop.js` is in every new project; a finished web export copies
the one file.

```js
import { shop } from './kit/shop.js';

shop.name;                                  // 'steam', 'epic' or 'none'
shop.language;                              // the language set in the shop, or null
shop.problem;                               // why the shop does not work now, or null
shop.setRoom('K7QF-2M');                    // friends may join this room
shop.addEventListener('join', (e) => enter(e.room));

const noShop = (e) => console.log(e.code);  // the game goes on without it
shop.unlock('first_win').catch(noShop);     // an achievement; may be sent again
shop.ticket().then((t) => login(t.ticket), noShop);   // to your server, see below
```

**A game must run without a shop:** both shops start games without a network, and the same folder still works as a
website. So catch the errors of `ticket()` and `unlock()`, as above. Their `code`: `none` (there is no shop: the build
was made without one, or its library cannot be used), `offline` (the shop does not answer), `refused`, or `busy`, only
for `ticket()`: more than 8 questions at once, also for some seconds after a reload, while those of the page before
are still open. `unlock()` waits for its turn, so a game may send its whole list at every start. An answer takes at
most 12 seconds from its turn on; never let the start of the game wait for it.

**Tell the player when the shop does not work.** The game starts all the same, and no window of ours says that nobody
hears of the achievements. `shop.problem` is `null` or one of four words, as of the last answer:

| `shop.problem` | What happened | What the game may say |
|---|---|---|
| `files` | a file in the shop's folder is changed, missing or foreign | "Let your shop repair the game." |
| `library` | the shop's library cannot be used on this computer, or it crashed | "Start the game again." |
| `not-running` | the shop's program is not running, or it did not start the game | "Start the game from your shop." |
| `no-answer` | the shop does not answer, or it has no network | "The shop does not answer at the moment." |

With `files`, and when the library fails before it said a word, `shop.name` is `none` as well.

**Rooms and invitations.** Each window of the game has its own room; the shop shows the one that was set last and is
still open. An invitation goes to a window that has listened to `join`, and waits until a listener reads `e.room`,
also over a change of the page. Only the newest one waits. A window whose only `join` listener was a `once` still
counts as listening: with two windows, keep one listener in the window that should get the friends.

If the shop's library crashes, the game goes on, and from then on `ticket()` and `unlock()` fail at once. The library
runs in a second process of your program, so the Task Manager shows the program twice. One line in
`ignis-crashes.txt`, in the game's folder under `%LOCALAPPDATA%\Ignis Games` (macOS: `~/Library/Application
Support/Ignis Games`), says which library ended and how. Ask a player for this file; it holds no login and no ticket.

**Who is the player?** Send the ticket to your own server and ask the shop there. Steam: `AuthenticateUserTicket` with
your publisher key and the identity `ignis-game`. Epic: check the signature of the ID token with Epic's public keys,
then the client, sandbox and deployment in it. Then give the player your own login. Never believe a name or a number
that the game itself sends, and never put a publisher key into the game.

**Friends.** Show the room code on the screen as well. Epic wants the same way to a friend in every shop, and a code
is one that works everywhere.

## In ignis.game.json

```json
"achievements": ["first_win"],
"steam": { "app_id": 1234560, "depots": { "windows": 1234561, "macos": 1234562 } },
"epic": {
  "organization": "o-…", "product": "…", "artifacts": { "windows": "…" },
  "login": { "client": "…", "client_secret": "…", "sandboxes": [ { "sandbox": "…", "deployment": "…" } ] }
}
```

Only achievements in this list can be unlocked: make the same names in the shop. `client_secret` is Epic's word for a
value that ships in every game; take a client with the policy for games ("GameClient"), never one for a trusted
server.

## Build and upload

Download the shop's SDK with your account. The tool copies one library out of it into your build, and Ignis brings
none. It refuses a file that is for another system or too old. Without the library the game runs, but `shop.name` is
`none`.

| | Steam | Epic Games Store |
|---|---|---|
| Build | `ignis build my-game --channel steam --shop-library sdk/redistributable_bin/win64/steam_api64.dll` | `ignis build my-game --channel epic --shop-library SDK/Bin/EOSSDK-Win64-Shipping.dll` |
| Sign | `windows/<program>.exe` with your own certificate | the same |
| First run, uploads nothing | `steamcmd +login <account> +run_app_build <full path>/steam/app_build.vdf +quit` | `epic\upload-windows.ps1 <BuildPatchTool.exe>`: lists the builds that Epic has |
| Upload | take the line `Preview` out of `steam/app_build.vdf`, run it again | the same script with the word `upload` |
| Reaches players | when you set the build live on Steam's site | when you move it on in the Developer Portal |

macOS: build on a Mac with your own identity (`--sign-macos`), sign and notarize the app, then upload. Epic treats
Windows and macOS as two products of one game.

Raise `version` for every upload. The shop updates the game, and the saves stay.

A player whose files were changed reads what to do: let the shop repair the game (Steam: "Verify integrity of game
files"), and if that does not help, delete the file that the message names. A changed or foreign file in `shop\` stops
only the shop: the game runs, `shop.problem` is `files`, and `ignis-crashes.txt` says which file.

Started as administrator, or by a shop that runs as administrator, the game keeps those rights, like any other game.

## Before you send it to review

- Start it from the shop, not from the folder. Start it without a network. Start it from a folder with a space and
  letters outside the Latin alphabet.
- **Epic, before your first submission:** the game is a small program that starts the runtime from the same folder.
  Epic allows several processes on request; ask them first.
- `ignis run` always says `none`. A mistake in the name of an achievement shows only in the build for the shop:
  `refused`.
- Epic wants achievements if your game has five or more on another shop, and online play across all PC shops.
- Say in the review notes how a reviewer gets into an online game.
- Do not promise the overlay on the store page.
