# Ember Market

The store sells clothes for the farmer, for looks only. Players spend **Embers** (the premium coin) on capsules or on an item outright. It is separate from the farm's own gold.

## State

- Done: the panel (Capsules, Shop, Wardrobe, Top up), 49 items, seventeen of them a winter and Christmas set and ten worn on the back, balances, saving, odds and guarantees, and dressing the farmer.
- Checked on 22 December 2026: all the Rust tests, the rules in `desktop/store.test.cjs`, and the browser build, where each of the first 24 items was worn in the farm and a capsule bought and opened. Walking, running, sitting, undressing and reloading were tried in bought clothes. On 23 December the winter coats and jackets were rendered standing, walking and running, and most of them worn in the farm.
- **Not checked:** how the sounds sound, and the store on a real phone.
- **Not built:** real payments. See below.

## Files

| File | Role |
| --- | --- |
| `assets/farm/store/catalog.json` | Coin names, prices, odds, guarantees, packs and items. Most changes need only this file |
| `assets/farm/store/*.webp` | Pictures: items from `scripts/render-store.py`; coins, packs, capsules and the machine from `scripts/model-capsule.py` |
| `assets/farm/store/machine.glb` | The capsule machine with its two clips, `pull` and `open`, from `scripts/model-capsule.py` |
| `assets/farm/ui/capsule-machine.js` | Draws the machine in the panel: the tumbling capsules, light and sparks |
| `assets/farm/ui/farm-rest.js` | Stops the farm's frames while the store covers it, so the machine runs smoothly on a slow graphics chip. The farm stands still, as in a hidden tab |
| `assets/farm/ui/store-rules.js` | The rules, with no page in them |
| `assets/farm/ui/store.js`, `store.css` | The panel |
| `assets/farm/ui/store-dyes.js` | Draws the picture of an item in the colours it was dyed |
| `assets/farm/store/<item>-dye.webp` | What that is drawn from: the farmer with the item's areas black, then each area alone in white. Fetched only for an item being dyed or worn dyed in the wardrobe |
| `assets/farm/store/prints/*.png` | One repeat of each print, white on black, from `scripts/draw-prints.py`. Used by the panel and the game |
| `assets/farm/store/<item>-print.webp` | Where each point of the item's cloth lies on a print, for the panel's pictures |
| `assets/farm/store/<item>-<design>.webp` | A legendary in one of its upgrades, with a `-dye` and sometimes a `-print` of its own |
| `assets/farm/store/wardrobe.glb` | The clothes themselves, from `scripts/model-people.py`. Fetched only once someone wears something bought |
| `src/character/look.rs` | Puts the clothes on the farmer |

## Rules

| | Common | Rare | Epic | Legendary |
| --- | --- | --- | --- | --- |
| Odds for each capsule | 70% | 22% | 6.5% | 1.5% |
| Price in Embers | 120 | 300 | 800 | 1,800 |
| A repeat gives, in Threads | 5 | 15 | 50 | 150 |
| Price in Threads | 60 | 150 | 400 | 900 |

One capsule costs 100 Embers, ten cost 900. Ten in a row always hold a Rare or better, and sixty a Legendary. The odds, the guarantees and how near they are all show in the panel. Every item can be bought without a capsule. A change is saved before it is shown, so closing the page cannot lose or repeat a capsule.

## The machine

It is worked by the buttons, or by hand: click its handle to open one capsule, then click the capsule. By then the prize is already chosen and saved, so the show can be skipped or closed at any moment. The capsule takes the colour of the best rarity inside. With reduced motion on, the prize shows at once. Without WebGL 2 a picture of the machine stands in, and everything else works.

To change the model or its clips, edit `scripts/model-capsule.py` and run it. Add `-- --no-pictures` or `-- --only-pictures` to do half. The page finds the parts by name, so keep their names.

```powershell
blender -b --factory-startup --python-exit-code 1 -P scripts/model-capsule.py
```

## Changing things

- **Dyes:** `dyes` in the catalogue, by name. After changing a model or an item's `areas`, make its dye layers again with `--dyes`.
- **Coin name:** `coin` in the catalogue. The panel's title follows it.
- **New item:** add it to `items`. `covers` marks a hat that needs short hair under it, and `set` puts it under one of the `sets`, which have a button of their own in the shop. `areas` names the paints a player can dye, and each needs a first colour in `colors`. Then rebuild the clothes and make its picture and its dye layers:

```powershell
blender -b --factory-startup --python-exit-code 1 -P scripts/model-people.py -- --store
blender -b --factory-startup --python-exit-code 1 -P scripts/render-store.py -- new-item-id
blender -b --factory-startup --python-exit-code 1 -P scripts/render-store.py -- --dyes new-item-id
blender -b --factory-startup --python-exit-code 1 -P scripts/render-store.py -- --prints new-item-id
```

- **Backs:** the `back` slot holds packs, wings and the guitar, and puts the farmer's satchel away. A new wing starts from `Wing` in `model-people.py`: its tips follow the arms a little, so it stirs as the farmer walks. Leave the ink off a wide, thin sheet (`membrane`), or it shows through the panes.
- An item can move to another slot: whoever wears it keeps it on.
- Never reuse or rename an item's `id`: saves hold it.
- **See the panel without building the game:** `python scripts/serve-page.py`, then remove `hidden` from `#farm-ui` in the browser's tools.

## Dyeing

Anything owned can be dyed in the Wardrobe, one area at a time, as often as the player likes and at no cost. There are 24 dyes. A rarity with `anyColor` (Legendary) also takes any colour at all. The save keeps only the areas that differ from the item's first colours, under `dyes`; saves from before that still open. The Shop always shows the first colours. The game needs nothing new for this: `look()` sends it the dyed colours in place of the first ones.

## Prints

Cloth named in an item's `prints` takes any of the twelve prints in `prints`, each in a colour of its own, from the same **Customize** panel as the dyes and just as free. Leave out cloth with a pattern already modelled into it, such as the beanie's.

`cloth_places` in `model-people.py` rolls each sleeve, leg and body out flat and writes where every corner lies on the print into `wardrobe.glb`. One repeat is 22 cm, so that it can be read from the game's camera. A corner must get the same place from every face that shares it, or the file grows by half. The game draws each print once in its two colours (`printed` in `look.rs`) and lays it on the cloth.

A new print is a function in `scripts/draw-prints.py` and a name in the catalogue. After changing `cloth_places`, rebuild the clothes and make the pictures again with `--prints`.

## Upgrades

Every legendary has two further designs, bought with Threads in the Wardrobe one after the other: **Kindled** (150) makes some of its paints shine, and **Radiant** (300) adds pieces to it. A design can be looked at before it is bought, and a player can go back to an earlier one. Prices are under `designs`. Each item's `upgrades` list what a design adds: `glow`, how brightly a paint shines, and `parts`, the pieces (`plus.*` in `model-people.py`). Dyes and prints carry over.

The save keeps prints under `prints` and upgrades under `designs`; saves from before them still open.

## How the farmer is dressed

The panel writes what to hide and what to wear, as JSON, to `data-look` on the page, over the [farmer the player made](characters.md#the-players-own-farmer). The game loads `wardrobe.glb` out of sight, moves the wanted parts to the farmer, ties them to the farmer's bones by name and removes the rest. Both models have the same 65 bones in the same rest pose, so nothing has to be made twice. It does not work with `?farmer=old` or natively.

## Before taking real money

On this computer and with `?dev`, the packs add Embers for free. Everywhere else their buttons are off. Balances are in the browser's storage, where a player can edit them, so payments need these first:

1. Accounts and a server that owns balances and items, and opens the capsules itself.
2. A payment provider whose confirmed webhook, not the browser, adds the Embers, once for each payment. Handle refunds. Ask the provider first about the cannabis theme and paid random items.
3. Legal advice for each country sold to. Paid random items are restricted or banned in some places, and app stores require published odds. Decide on an age limit and spending limits.
