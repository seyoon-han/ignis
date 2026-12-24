# Multiplayer and the security module

Two optional parts of Ignis are not in this repository: rooms for multiplayer games, and a security module against
cheating. Both run today in our own builds of Ignis; neither is in the preview. Their source and their details stay
private, because details would help people who attack games. This page says what each part does for your game, what we
have measured, and what is still missing. Your game runs without them.

| | Multiplayer | Security module |
|---|---|---|
| State | Works in our builds for Windows 11 and macOS | Works in our build for Windows 11. On macOS the module passes its own tests, but it is not joined to the browser yet |
| In your game | One import in the page. The rules of your game run on your server; a start project in TypeScript shows both | Nothing in the page. We pack your game with the module for you, until the `ignis` tool has a setting for it |
| On your side | Three small programs: our room server, your game's server, and a page that gives out tickets. The start project starts all three | Your game server asks the module's server about each player who connects. During the tests we set that server up with you |
| On the player's side | Nothing to install. A website asks the player once for each server; a finished game does not ask | A Windows service that runs only while the game is open |
| Without it | `fetch`, `WebSocket` and WebRTC work as in any browser | The program is still [sealed](PACKAGING.md): signed files, checked at the start and before use |

## Multiplayer

**What it does**

- **Your server decides.** Pages send what the player pressed; the server moves everybody and tells each page the result.
  The start project works this way from the first line. Rooms, joining, leaving and coming back are done for you.
- **UDP inside Ignis**, so a lost packet does not hold up the ones after it. In other browsers the same game code plays
  over WebSocket. For ranked play, keep the two kinds of players apart.
- **Encrypted, with tickets.** On a website each player joins with a signed ticket from your server. A ticket opens one
  session, and you can take it back. You can ban a player from one game or from all of yours.
- **Apart from the page.** In Ignis the connection runs in a process of its own. The keys are never in the memory of the
  page, and neither is the ticket when Ignis fetches it, as in the start project.
- **Players come back.** After a lost connection, or a reload in the same tab, a player who returns soon is the same
  player in the same place.
- **Matches can be recorded** on the server.

**What we measured**

| | Result | How |
|---|---|---|
| Age of the positions that a page gets, 200 moving objects, 31 updates a second | 99 of 100 at most 119 ms | The engine alone, without the browser, on a Mac with M5 Max. Emulated network: 25 ms delay and 5 % lost packets from player to server, and again from server to player |
| Data for 200 moving objects | about 200 KB a second to each player | The same Mac, no lost packets |
| Reload of the page | back in the same place after 0.3 s | In the browser on macOS, server on the same computer |
| Restart of the server with 200 players in one room | all back after about 9 s | Test programs, not people; WebSocket, 25 ms delay each way |
| Damaged messages between page, browser and engine | 19 million, no fault found since the repairs | Automatic tests on macOS |

A room has 16 places unless you set another number.

**What is missing**

- **Tickets in finished games.** A finished game can only join a server that is open to everybody today: no login, and no
  ban of a player by name. Websites have both. This comes next.
- Real players on real internet lines: until now the network was emulated.
- The room server on Linux. We have run it on macOS and Windows.
- An independent security review, the encryption included.
- Several players on one screen, voice, matchmaking, and hosting.

## The security module

**What it does**

- **Before the start** it checks every file of the program. If a byte was changed, or a file is missing or too many, the
  game does not start.
- **While the game runs** it watches for changed code and foreign programs in the game.
- **Your game server gets a signed answer** about a player who connects: is this game protected or not. If the protection
  is stopped, the session ends. On Windows you can also ban a device.
- **On Windows it can prove how the PC was started**, with the PC's security chip (TPM 2.0). You choose whether your game
  asks for that.
- **It leaves the player's computer alone.** It checks the game and the system it runs on, and does not search the
  player's files. It has no driver of its own, and nothing of it keeps running when the game is closed.

What it can prove differs between Windows and macOS; we go through that with you first.

**What we measured**, on one Windows 11 PC with an RTX 5090, with a small test server on the same PC in place of the
module's own:

| | Result |
|---|---|
| Longer start of the game | 0.3 to 0.4 s |
| While playing | under half a percent of one processor core, 27 MB of memory |
| Pictures per second, ray traced at 2560x1440 | 60 with and without it, the limit of the screen. The graphics card's time for a picture, about 9 ms, changed by less than 0.5 ms |
| Honest players | none refused and none thrown out, in 100 starts of a small game and 30 minutes of a ray traced one. On 24 December a new test found a fault: in some situations an honest game is ended after about 30 seconds; the repair is in test |

**What it does not do.** No program on a player's computer can stop every cheater, and this one does not either. Somebody
with full control of their own PC can still get past it, and so can a camera that looks at the screen, a second computer or
a special mouse. Decide on your server what counts: hits, scores, money and items.

**What is missing**

- The browser together with the module's own server, over the internet. Each has been tested, but not yet together.
- More kinds of PCs: the numbers above come from one.
- macOS together with the browser.
- Both parts together in one game, and the signed answer for games that play over WebSocket.
- A finished installer for the module, file dialogs and crash reports in protected games.
- A review by people outside the project, and a finished release.

## How to try them

We give both parts to a few selected studios first, and set them up together with you. Plan a test with real players
before you count on them for ranked play. Tell us about your game with
[this form](../../../issues/new?template=modules.yml). The form is public, so please write nothing secret in it; if you
would rather not show that you ask, just say hello in any issue. After that we give you a private way to talk, and we
check who asks. We have not set a price or terms.

Do you want to work on them? For the security module see
[how to join](../CONTRIBUTING.md#the-private-security-work); for networking say hello in an issue.
