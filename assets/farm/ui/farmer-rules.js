// How a player's farmer is put together from the choices in assets/farm/people/creator.json.
// Nothing here touches the page, so desktop/farmer.test.cjs can check all of it.

const isColor = code => typeof code === 'string' && /^#[0-9a-f]{6}$/.test(code);
const COLORS = ['eyeColor', 'hairColor', 'topColor', 'secondColor', 'bottomColor', 'shoesColor'];

const find = (list, id) => list.find(one => one.id === id);
const picked = (farmer, creator, kind) => find(creator.options[kind], farmer[kind]);

/** A saved farmer. Whatever is missing, or is no longer a choice, goes back to the first farmer's. */
export function readFarmer(saved, creator) {
  const farmer = { ...creator.default };
  if (!saved || typeof saved !== 'object') return farmer;
  for (const kind of Object.keys(creator.options)) if (find(creator.options[kind], saved[kind])) farmer[kind] = saved[kind];
  for (const color of COLORS) if (isColor(saved[color])) farmer[color] = saved[color];
  if (find(creator.builds, saved.build)) farmer.build = saved.build;
  if (creator.skins.some(({ skin }) => skin === saved.skin)) farmer.skin = saved.skin;
  return farmer;
}

export const isFirst = (farmer, creator) => Object.entries(creator.default).every(([key, value]) => farmer[key] === value);

/** Whether the top comes with its own skirt, and leaves no room for anything below it. */
export const isWhole = (farmer, creator) => Boolean(picked(farmer, creator, 'top').whole);

function bodyOf(farmer, creator) {
  const { name, ...skin } = creator.skins.find(({ skin }) => skin === farmer.skin);
  return { ...skin, hair: farmer.hairColor, eyes: farmer.eyeColor };
}

/** What the game has to dress the farmer in, or null for the first farmer, whose model is ready made. */
export function compose(farmer, creator) {
  if (isFirst(farmer, creator)) return null;
  const cast = {};
  for (const kind of Object.keys(creator.options)) {
    if (kind === 'bottom' && isWhole(farmer, creator)) continue;
    const { parts, colors, second } = picked(farmer, creator, kind);
    const paints = {
      top: { ...colors, top: farmer.topColor, ...(second && { [second]: farmer.secondColor }) },
      bottom: { bottom: farmer.bottomColor },
      shoes: { shoes: farmer.shoesColor },
    }[kind] ?? {};
    for (const part of parts) cast[part] = paints;
  }
  return {
    body: bodyOf(farmer, creator), cast, bones: find(creator.builds, farmer.build).bones,
    underHat: picked(farmer, creator, 'hair').underHat, glasses: picked(farmer, creator, 'glasses').parts,
  };
}

/** What shows of them in a football shirt. */
export function headOf(farmer, creator) {
  if (isFirst(farmer, creator)) return null;
  const kinds = ['head', 'eyes', 'brows', 'nose', 'mouth', 'cheeks', 'glasses', 'hair', 'beard'];
  return {
    parts: kinds.flatMap(kind => picked(farmer, creator, kind).parts),
    colors: bodyOf(farmer, creator), bones: find(creator.builds, farmer.build).bones,
  };
}

/** Somebody new. Beards and glasses are for the few. */
export function anyone(creator, random = Math.random) {
  const one = list => list[Math.floor(random() * list.length)];
  const cloth = () => one(Object.values(creator.clothColors));
  const farmer = Object.fromEntries(Object.entries(creator.options).map(([kind, list]) =>
    [kind, ['beard', 'glasses'].includes(kind) && random() < .7 ? 'none' : one(list).id]));
  return {
    ...farmer, build: one(creator.builds).id, skin: one(creator.skins).skin,
    eyeColor: one(Object.values(creator.eyeColors)), hairColor: one(Object.values(creator.hairColors)),
    topColor: cloth(), secondColor: cloth(), bottomColor: cloth(), shoesColor: cloth(),
  };
}
