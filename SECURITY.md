# Security

## Report a hole

Please do not open a public issue. Use **Report a vulnerability** on the security tab of this repository ([direct link](https://github.com/seyoon-han/ignis/security/advisories/new)). Only you and the maintainers can read it.

Helpful: what an attacker gets, the version or commit, the system, and steps or a small file that show it. If you are not sure whether it is a hole, report it.

Never send us a key, a password or another person's data.

## What to expect

We are a small team, so this is what we can hold:

- an answer from a person within two weeks
- our view of the problem, and whether we will repair it, within a month
- your name in the notes when it is repaired, if you want that

We ask you to wait with publishing until a repair is out, or 90 days, whichever comes first. We cannot pay rewards.

## In scope

- a sealed game that uses a changed file, or goes on after it met one
- a sealed game that reaches an address that is not on its list (other than over WebRTC, see below), or gets rights its page did not ask for
- a web page that gets something through our patches it should not have: memory of another page, files, ray queries or the upscaler on an ordinary website
- an update that puts another game, an older version or a damaged file in place, or loses saves
- the `ignis` tool or `ignis-mcp` doing something harmful with a hostile project, page or agent
- the signing key ending up in a build

## Not in scope here

- What stands under "Known limits" below, unless you found a way that makes it worse.
- Changing a game on your own computer by changing the runtime's memory or code while it runs. Decide on your server what counts.
- Holes in Chromium itself: [report them to Chromium](https://www.chromium.org/Home/chromium-security/reporting-security-bugs/). Tell us too if one of our patches makes it worse.
- Holes in a game made by somebody else. Tell its makers.

## Known limits of the preview

- A game's files can be read by anybody who has the program. They are signed, not hidden.
- Each part of a game is checked once, before its first use. Memory is not checked.
- WebRTC is not held to the list of servers: a sealed game can reach an address that is not on it that way.
- The tokens of agents lie in plain text in the settings of `ignis-mcp`, which only your user can read. A program that runs as you can read them too.
- The runtime does not update itself for security. When Chromium repairs a hole, a new build of the runtime is needed, and every program that carries the old one has to be built again.
- No warning about phishing or malware sites. Do not use the runtime as your everyday browser.
- There are no signed downloads. If somebody offers you one, it is not from us.

## The private parts

The multiplayer part and the security module are developed in private. If you find a hole in them, report it the same way. Please do not discuss it in public issues.
