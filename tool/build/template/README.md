# __NAME__

    ignis run .      play it and change it: it loads again when you save, errors show in the terminal
    ignis check .    what would not work once it is a program
    ignis build .    a program for this computer, in dist/

The game is `web/`. `web/kit/` is the graphics library that draws it (`web/kit/README.md`); leave it as it is.
`web/` is also a website: any web server can show it. Login, achievements and invitations of Steam or Epic: `web/kit/shop.js`,
which also says when there is no shop.
`ignis.game.json` holds name, id, version and icon.

The first build writes a `.secret` file: the key of your game. Back it up and keep it private. Without
it you can never update the game, and your players lose their saves. Commit `ignis.app-id` and
`ignis.builds`.
