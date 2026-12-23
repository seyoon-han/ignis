# ignis-mcp

Lets an agent use a Chromium browser, and the web games in it, over the Model Context Protocol. A program of its own, outside the browser:
it talks MCP to the agent (HTTP on 127.0.0.1, or stdio) and DevTools to the browser over a pipe. Off until you start it and add an agent.
It does not work on a sealed game, whose DevTools are closed, and does not look for another way in.

## Use
```
cargo build --release
ignis-mcp agent add ann --scopes look,act,debug     # prints the agent's token once; a running server knows it at once (and forgets a removed one at once)
ignis-mcp http                                       # http://127.0.0.1:9321/mcp, header "Authorization: Bearer TOKEN"
ignis-mcp stdio --agent ann                          # or: the agent's program starts it
```
`ignis-mcp` alone lists all options. Settings, the browser's profile, downloads and `log.txt` (who used which tool when, no contents) are in `~/.ignis-mcp`.

## What holds
- **Agents** have a token each and a space each: own cookies, own tabs. Scopes: `look`, `act`, `debug`. `--site` keeps the tabs of an agent on named sites; what it does not hold is below. `--profile` lets it open tabs in your profile (it still does not see yours). "Your profile" is the one of the browser that ignis-mcp starts, kept in its folder: Chrome does not allow DevTools on your everyday profile.
- **You are asked** when a site gets text from the agent for the first time, before every upload and download, and before a page tool that the site itself calls consequential. In **the Ignis browser** (patch 0017, with a screen) the browser asks you itself, in its own window on the window of that tab (`Ignis.ask`): no program of an agent, gateway or auto-approve can press its buttons, and no page or DevTools command can. Everywhere else (stock Chrome, a headless browser) the question reaches you through the agent's program (MCP elicitation), which could answer it for you: `--ask-os` puts it in a dialog of the operating system instead. That holds against the agent's program, not against somebody who can run programs or press keys as you. `--ask-sites` also asks before the agent goes to a site for the first time (an address can carry text). A no counts for five minutes (in the Ignis browser: after two noes for the same site and kind it says no without asking, until it is restarted).
- **Page text** comes inside `<<page NAME from SITE ...>> ... <<end NAME>>`, with a new random name in every answer. The site is what the browser says, not the page.
- In the Ignis browser, `press`, `type`, `click`, `drag`, `scroll` and `game_input` name the document they mean (`loaderId`), and the browser checks it at the moment it hands the key or click on; a page that swaps the document in between gets nothing. Pages in an agent's space do not read or write your system clipboard, and a sealed game's tabs and windows cannot be listed or reached through the pipe. Stock Chrome has none of this; the server asks (`Ignis.getStatus`) and uses the old ways there.
- `debug` can run any script in a page, so it can also send data wherever that page can. Give it for your own games, not for browsing.

## What does not hold
- **`--site` is about where a tab goes, not about what a page loads.** A page load in the tab itself, redirects included, is looked at before it is sent, and one to another site is stopped. Not stopped: frames, pictures, scripts and `fetch` of the allowed page that go to other sites, and perhaps the first request of a window that the page opens by itself: the tools do not work in that window, but the address may be out already. A page you allow can therefore still pass on what the agent typed into it.
- **Over stdio the agent's program starts ignis-mcp**, so it chooses the options, the folder of the settings (`--home`), the browser and the environment. What an agent may do there holds only as far as you trust the program that starts it. Where that matters, start `ignis-mcp http` yourself. Over stdio no token is asked for.
- **The tokens lie in plain text** in `~/.ignis-mcp/agents.json`, which only your user can read (mode 0600; on Windows also the system and administrators). A program that runs as you can read them.

## Code
| File | Holds |
|---|---|
| `src/mcp.rs`, `http.rs`, `stdio.rs` | the protocol: 2026-07-28, and 2025-11-25 / 2025-06-18 with a handshake |
| `src/cdp.rs`, `space.rs` | the DevTools pipe; browser, spaces, tabs, events |
| `src/page.rs`, `tools.rs`, `picture.rs`, `game.rs`, `trace.rs` | the tools |
| `src/ask.rs` | the question to the person, in the browser's own window (`Ignis.ask`), when the browser has it |
| `src/mark.rs`, `config.rs` | marks around page text; agents and tokens |
| `src/js/` | scripts that run in pages: `gpu.js` watches WebGPU, `capture.js` records one frame, `input.js` stands in for pointer lock and gamepad |

## Proof
`cd prove && npm install`, then with `CHROME=` (a Chrome 159) and `IGNIS_MCP=` (the program):
`node all.mjs` (everything, about a minute; `SKIP=cost` leaves out the timing part, which needs a real graphics card; the part `agent-side` runs only in a browser with the Ignis patch and says so: `HEADED=1` adds the window that asks and the clipboard; the check of `--ask-os` needs a program built with `--features test-ask`, in which a program answers instead of you: never use that build for anything else), `node play.mjs FOLDER` (plays a game through the server), `node mutants.mjs EMPTY_FOLDER` (removes one defence at a time and checks that `all.mjs` notices).
