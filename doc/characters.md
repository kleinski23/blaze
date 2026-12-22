# Characters: the new farmer and the villagers

Both are built from one set of parts on the game's existing skeleton, so every clip and tool works on them. The style aims at soft, rounded, warm-coloured farming-game people with big eyes.

**Not yet looked at.** The models were generated headless and checked by their data and by tests only. Nobody has seen them rendered or in the running game. Expect to adjust shapes, and check clipping while walking, sitting, crawling and holding tools.

## Try it

The five villagers are in the game. The farmer keeps the old model unless asked:

- Browser: add `?farmer=new` to the address.
- Native: set `ORCHARD_FARMER=new`.

Villagers turn to you within 3 m. Within 1.6 m they say a line in the speech bubble (browser only; a desktop run shows no bubble). Marisol is by the west greenhouse, Bram on the quay, and Nia, Theo and Ines in the town square.

The workspace's outfit choices apply to the old model only. The new farmer's outfit is `player` in the cast file.

## Change a character

Edit [cast.json](../assets/farm/people/cast.json): `parts`, `colors`, `at` (x, z), `face` (degrees from south) and `lines`. Colours are named: `skin hair eyes lips blush top trim bottom shoes sole hat band accent`.

- **Villagers:** rebuild the game. Nothing else.
- **The farmer's parts or colours:** rerun the model script too.
- **A new villager:** add an entry, then run `cargo test --bins`. It fails if they stand inside something or name a part that does not exist.

## Add a costume or item

Add a function to [model-people.py](../scripts/model-people.py) with `@part("slot.name")`, name it in `cast.json`, then run:

```bash
blender -b --factory-startup --python-exit-code 1 -P scripts/model-people.py
```

Append `-- --preview <folder>` to render every character from the front, side and back. Rendering needs a machine whose graphics Blender supports.

Parts now: `hair.short swept bob bun curly`, `hat.straw cap beanie`, `face.glasses beard`, `top.tee shirt dress vest coat`, `bottom.trousers shorts skirt`, `shoes.boots sneakers`, `extra.apron scarf satchel`. Every character needs shoes, a top, and a bottom unless the top is the dress.

## Blender

The script reads `supplier-rig.glb` and writes `people/player.glb` and `people/villagers.glb`. It ran with Blender 4.5.18 LTS, the last official build for Intel Macs. On the Intel Mac used here the app window crashes while starting its Metal graphics; only headless model building worked.
