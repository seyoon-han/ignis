// import { createKit } from './kit/index.js'
import { Kit } from './kit.js';
export { quat, compose } from './math.js'; export { KitError } from './errors.js'; export { clear as clearCache, size as cacheSize } from './cache.js';
export const createKit = (opts) => Kit.create(opts);
export { record, warm, guard, saveList, loadList } from './warm.js'; // a game's own pipelines, made before play (README, "Making it fast")
