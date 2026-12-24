// The shop that the game came from: Steam, the Epic Games Store, or none.
//   import { shop } from './kit/shop.js';
//   shop.name                       'steam', 'epic' or 'none'
//   shop.language                   'ko', 'pt-BR' ... as the player set it in the shop, or null
//   shop.problem                    why the shop does not work now, though this build is made for one; null: no problem
//   await shop.ticket()             { shop, ticket }: your own server asks the shop who this is, and logs the player in
//   await shop.unlock('first_win')  a name from "achievements" in ignis.game.json; may be sent again
//   shop.setRoom('K7QF-2M')         friends may join this room (1 to 64 of A-Z a-z 0-9 - _); null: no more
//   shop.addEventListener('join', (e) => e.room)      a friend's invitation was accepted, perhaps before the start
//   shop.addEventListener('overlay', (e) => e.open)   the shop's window opened or closed: pause, mute
// ticket() answers in 12 seconds at most, unlock() in 12 seconds from its turn on, or they fail with a ShopError: `code` is
// 'none' (no shop in this build, or its library cannot be used), 'offline', 'refused' or 'busy' (more than 8 tickets at
// once; achievements wait for their turn). Catch it: a game must work without all of them.
// shop.problem is null or one of these words, as of the last answer. Tell the player: nobody else does.
//   'files'         the shop's files in the game's folder were changed: "Let your shop repair the game."
//   'library'       the shop's library cannot be used on this computer, or it crashed: "Start the game again."
//   'not-running'   the shop's program is not running, or it did not start the game: "Start the game from your shop."
//   'no-answer'     the shop does not answer: "The shop does not answer at the moment."
// With 'files', and when the library fails before it said a word, shop.name is 'none'.
//
// A finished game has the module "ignis:shop" in the program itself. Everywhere else, on a website or in `ignis run`, there is no
// shop: the same names are there and say so.

class NoShopError extends Error {
  constructor(code) {
    super('There is no shop.');
    this.name = 'ShopError';
    this.code = code;
  }
}

class NoShop extends EventTarget {
  get name() { return 'none'; }
  get language() { return null; }
  get problem() { return null; }
  async ticket() { throw new NoShopError('none'); }
  async unlock(achievement) { throw new NoShopError('none'); }
  setRoom(room) {
    if (room !== null && (typeof room !== 'string' || !/^(?!-$)[A-Za-z0-9_-]{1,64}$/.test(room))) {
      throw new TypeError('A room is 1 to 64 of A-Z a-z 0-9 - _, or null.');
    }
  }
}

const none = { shop: new NoShop(), ShopError: NoShopError };
// The name is unknown to every other browser, so it is asked for only where it can be. Bundlers leave it as it is.
export const { shop, ShopError } = globalThis.location?.protocol === 'isolated-app:'
  ? await import(/* @vite-ignore */ /* webpackIgnore: true */ 'ignis:shop').catch(() => none)
  : none;
