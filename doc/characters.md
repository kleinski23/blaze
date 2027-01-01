# Modular characters

One body and one rig, dressed from a wardrobe of swappable parts: a cel-shaded chibi with a big round head, layered hair, a drawn face and an ink outline.

![Design sheet](../design/characters-sheet.png)

![The wider wardrobe: hippie outfits, accessories, boots and the rest](../design/characters-wardrobe.png)

![Ten hairstyles from the front, three quarters, the side and behind](../design/characters-hair.png)

![Every beard and moustache from the front, three quarters and the side](../design/characters-beards.png)

![The 14 trades: fishers, cooks and keepers](../design/characters-trades.png)

![The football players, and one of them in every club's strip](../design/characters-footballers.png)

![The villagers, from the exported file under plain lighting](../design/characters-cast.png)

## State

- Done: the farmer, 59 villagers (12 of them football players), and the wardrobe below, exported to both GLBs. The new farmer is now the default; the old one is kept behind a switch.
- Checked: the exported files were loaded back into Blender, dressed from `cast.json`, and rendered in idle, walk, run, water, till, chop, fish, swim, crawl, music and joint poses with their tools. Every clip, bone, tool and part name the asset tests ask for is there.
- Checked in the game (browser build, WebGL 2, 22 December 2026): the farmer standing and walking, Marisol and Sol up close with their speech, and others from further off. No errors from the game about them. On 23 December, at the new size: sitting on the garden and swing benches, climbing the water tower and coming down, and the hoe, watering can, seeds and trowel, axe, hand weeding and basket, sitting in a boat, and casting the rod from it. The farmer is lifted slightly on the ladder (`RUNG_LIFT` in `src/farm/scenery.rs`), because the rungs did not shrink. `cargo test`: 432 passed in the game and 6 in the library, 1 ignored.
- **Not checked:** the other villagers up close in the game, the farmer's swim and crawl clips there, sitting on the camp and park benches, and the native game past its start screen. On the PC used (integrated AMD graphics, 512 MB) it runs out of graphics memory entering the farm, with the old characters too.
- **Speed:** each person is joined into one mesh for each paint finish, which took the draws at the start point from 2,918 to 1,646. On the integrated graphics tried it made no measurable difference to frame time. See [the measurement](farm-performance.md#integrated-graphics-2026-12-23).
- **In the game the outline and painted shading show, the two-step cel light does not.** Characters use Bevy's smooth standard material; `grain.wesl` has a `toon` step, but `grain.rs` skips skinned meshes. The pictures on the sheet light the models in two steps.

## Files

| File | Role |
| --- | --- |
| `scripts/model-people.py` | Builds every part in code, skins it, exports both GLBs, renders pictures |
| `src/character/fill.rs`, `assets/shaders/folk.wesl` | Lifts the shaded side of the farmer and villagers so faces read |
| `scripts/hair-locks.npz` | 271 KB of hair locks, cut from the VRoid Project's HairSample_Male and HairSample_Female (CC0), which the hairstyles are arranged from |
| `scripts/hair-shine.png`, `scripts/blush.png` | The painted sheen on hair and the soft edge of a blush; both go into the GLBs |
| `assets/farm/people/cast.json` | Who wears what, colours, position, facing, lines |
| `assets/farm/people/player.glb` | New farmer: the parts they wear, tools, 25 clips |
| `assets/farm/people/villagers.glb` | Every part some villager wears, `idle` and `walk` only, no tools. `--villagers` rebuilds only this |
| `assets/farm/people/stances.glb` | How villagers stand, fidget, wave, talk and walk: bone turns only, no meshes. `--stances` rebuilds only this, from `scripts/stances.py` |
| `assets/farm/store/wardrobe.glb` | Every part the store sells: see [store.md](store.md). `--store` rebuilds only this |
| `assets/farm/people/creator.json` | What a player can choose for their farmer: builds, skins, colours, and the parts of every choice |
| `assets/farm/people/creator/` | A picture of each choice, 176 px. `--creator` renders them again |
| `src/character/creator.rs` | The farmer on the character page: camera, light, backdrop (`camp.jpg`), turning |
| `assets/farm/ui/creator.js`, `farmer.js`, `farmer-rules.js` | The page's choices; keeping the farmer and telling the game; the rules, without the page |
| `src/character/villagers.rs` | Spawn, dress (parts nobody wears are removed, not hidden), tint, idle, turn and speak; asset tests |
| `src/character/join.rs` | Joins what each person wears into one mesh for each finish: villagers once, when dressed; the farmer again after each change of clothes. A new kind of paint finish costs everyone who wears it a draw, a new colour does not |
| `src/character/animate.rs` | `rig()` picks the farmer model; skips villager rigs |

## Run

```powershell
blender -b --factory-startup --python-exit-code 1 -P scripts/model-people.py
blender -b --factory-startup --python-exit-code 1 -P scripts/model-people.py -- --only-preview target/people farmer
blender -b --factory-startup --python-exit-code 1 -P scripts/model-people.py -- --sheet target/people
blender -b --factory-startup --python-exit-code 1 -P scripts/model-people.py -- --wardrobe target/people
cargo test --locked --bins
cargo run --locked
```

The first rebuilds the models, the second only renders the named characters, the third only renders the design sheet and the fourth only the wardrobe sheet. `--closeups FOLDER hair` renders every part of a slot, or one part by name, on the farmer's head (hair from four sides). Add `--all-parts` to the first to put the whole wardrobe in both files (large); by default they carry only what `cast.json` names, so **rerun it after changing anyone's `parts`**. For the old farmer set `ORCHARD_FARMER=old`, or add `?farmer=old` in the browser. Made with Blender 4.5.18 LTS; the pictures use EEVEE and need a graphics driver.

## Wardrobe

| Slot | Parts |
| --- | --- |
| `body` | `head arms` (neck, ears, arms), always worn |
| `head` | `soft round sharp square heart`: the face shape |
| `eyes` | `round lash doll cat gentle keen sleepy narrow wide star dot happy rest wink` |
| `nose` | `button small pointed round broad long` |
| `brows` | `soft bold stern worried thin bushy flat short` |
| `mouth` | `smile smirk flat frown laugh oh grin cat pout` |
| `cheeks` | `blush rosy freckles mole scar` |
| `hair`, from the user's sheet | `swept` (short messy) `bob girlbob layers long ponytail bun pigtails sidebraid halfup curly wavy` |
| `hair`, more | `short sidepart bowl quiff slick curtain buzz spiky wolf manbun pixie wavybob hime hightail braids lowbun buns`; `cropped tucked` for under hats |
| `hat` | `straw cap beanie beret bow bucket bandana flowers cowboy witch tophat toque kasa headband slouch`; trades `souwester skipper boater diner mask`; football `sweatband`; hippie `floppy sunhat newsboy crochethat daisychain beadband headwrap butterflies circlet`; hemp `leafcap leafbucket leafcrown`; winter `santa antlers earmuffs` |
| `face` | `glasses readers shades earrings rounds monocle pipe`; hippie `heartshades bigshades daisyshades hoops leafrings petals`; beards `beard longbeard shortbeard forkbeard braidbeard chops goatee vandyke`; moustaches `moustache handlebar walrus chevron pencil horseshoe` |
| `top` | `tee striped tank shirt blouse sailor sweater hoodie jacket dress vest coat flannel raincoat kimono poncho labcoat chef`; hemp `leaftee`; hippie `fringevest bellblouse peacetee flowerrobe smock afghan`; winter `holidayknit puffer santacoat auroracoat overcoat peacoat parka mackinaw` |
| `top`, hippie dresses (no `bottom`) | `sunmaxi tiedye prairie peasant modmini patchwork crochet mandala kaftan wrapdress hempdress lace moondress pinafore` |
| `bottom` | `trousers jeans shorts overalls leggings skirt longskirt cargo joggers bells wide`; hippie `patchbells sunskirt cutoffs harem fringeskirt stripeflares` |
| `shoes` | `boots sneakers wellies loafers sandals flipflops slides gladiators geta clogs cowboy tallboots hikers maryjanes`; hippie boots `gogo fringeboots moccasins platforms grannyboots chelsea daisyboots patchboots slouchboots combats` |
| `extra` | `apron scarf satchel backpack tie gloves toolbelt basket lantern can guitar`; hippie `lovebeads peacechain crystal garland choker bangles coinbelt fringebag shawl`; hemp `leafchain budjar planter tote`; winter `giftpack`; football `football armband wristbands medal` and, put on by a club, `keepers`; trades `rod catch net airtank ladle pan sausages gelato stethoscope wrench books skateboard binoculars palette butcher` |

A character needs one each of `head`, `nose`, `eyes`, `brows`, `mouth` (a beard with `face.walrus` can stand in for the mouth), `hair`, `top` and `shoes`, and a `bottom` unless the top is `top.dress` or one of the hippie dresses. Any beard goes with any moustache, one of each at most. Use `hair.cropped` or `hair.tucked` under hats. `long`, `lowbun` and `braids` also fit under `floppy`, `sunhat` and `crochethat`. `bow flowers headband leafcrown daisychain beadband butterflies circlet` go with any hair; `headwrap` wants hair that lies flat, such as `bun`. Necklaces sit best on tops without a shirt collar. `top.blouse` is slim enough for under `top.coat`; `top.vest` goes over `top.shirt`.

## Football clubs

`clubs` in `cast.json` holds each club's strip: `parts` (a shirt and a crest), `colors`, and the `keeper`'s colours. A villager with a `club` and a `number` is put in it. **To move a player to another team, change `club`**; their number and boots stay theirs. Number 1 is the keeper and wears the keeper's shirt. `kitted` does this in the game (`villagers.rs`) and in the model script, so change both together.

To give a club a new strip, choose one of the shirts `top.clubplain clubchevron clubstripes clubhoops clubhalves clubsash`, a crest `crest.flame tower anchor cog peak`, and the colours `top` (cloth), `accent` (pattern), `trim` (number, collar, cuffs), `bottom` and `sole`. Then rebuild with `--villagers`. Players' own `parts` leave out `top`, `bottom` and `shoes`. `number.1` to `number.11` all exist.

A club's `squad` lists everybody who may play a match in its strip, those who start first and at least four plus a keeper. Those who are not villagers are under `footballers`. A player who can join Blaze has an `offer` (what they say when willing), `blaze` (what they say afterwards, the first line as thanks) and a `gift`, and has to be in Blaze's `squad`, for the portrait. `short`, `tag` and `color` are for the match's captions. After any change to a squad or a look rebuild with `--football` and run `scripts/render-football-portraits.py` in Blender and then in Python.

`--only-preview FOLDER petra --club blaze` shows a player in any club's strip.

## Builds and stances

Each villager in `cast.json` names a `build` and a `stance`. `builds`, at the top of the file, says how big each is and which bones are longer or thicker; a bone's children grow with it, so `Foot` and `Neck` undo what they should not take on. `grow` in `villagers.rs` applies it, and `Build::lift` keeps the feet on the ground. Stances are posed in `scripts/stances.py`. Each build also names a `walk` and the `moves` its people do now and then as they stand; a villager with full hands or a wide hat has `moves` of their own. All of them are clips in `scripts/stances.py` (`WALKS`, `MOVES`).

Villagers wave as the farmer comes near, then talk with their hands as they speak. `gaze` turns their heads to a farmer within `WATCH`, or at times to a neighbour. In Low graphics they hold their stance still, and do none of this. Beyond `AFAR` from the farmer `doze` stops their bones, which is what most of a villager costs.

Now and then each takes a short walk in a straight line, within `ROAM` of their spot in `cast.json`, and stops when the farmer comes near. The football captain stays by the pitch. `STRIDE` in `villagers.rs` must match `STEP` and `GROUNDED` in `stances.py`, or feet slide. How long a walk takes is read from its clip.

`--only-preview` shows both. Give it a full path: Blender may read a relative one from the root of the drive.

What someone carries is fixed to the left hand, or to the chest or hips. `ladle gelato pan palette` are made for the `carry` stance: they stand up, or lie level, when the forearm is raised. Give their wearers, and anyone with `rod catch wrench books`, `moves` that leave the left hand alone: `scratch` and `shade`.

## The player's own farmer

Browser only. The character page saves the choices in `localStorage` under `orchard-farmer` (`orchard-farmer-dev` with `?dev`), apart from the farm's save. Without it, or when every choice is the first one, the farmer is the one in `player.glb` as before.

The page writes `data-look` (parts, colours, bones) and `data-head` (the head and build, for football) on `<html>`, and `look.rs` dresses the farmer. The parts come from `villagers.glb`, which the farm loads anyway, and from `football.glb` in a match. Store clothes go over the made ones, and a hat that covers the hair swaps it for the style's `underHat`.

To add a choice: put it in `creator.json`, run the model script with `--villagers`, `--football` and `--creator`, then `node --test desktop/farmer.test.cjs`, which checks that every part and picture is there. Keep existing ids, or saved farmers lose that choice.

## Rules that keep it working

- **Skeleton:** the script takes bones, clips and tools from `assets/farm/supplier-rig.glb` and does not move them. Keep the `mixamorig:`, `Tool_` and `Tip_` names. Rerun the script if that file changes.
- **Parts:** a function marked `@part("slot.name")`. The dot matters: `villagers.rs` treats dotted node names as parts.
- **Colours a character can set:** `skin hair eyes lips blush top trim bottom shoes sole hat band accent leather metal lace`. Hair is painted darker than its colour, so choose one lighter than the result you want.
- **Hair** is arranged from the artist's locks: `group("M" or "F", ...)` picks them, `put` places them, and `tress` and `sheet_of` add new locks of the same make. `undercap` closes the scalp. `rounded` gives hair and head the shading of a soft ball, so light falls cleanly on them.
- **Pictures on materials:** `hair` and `blush` multiply a picture by the character's colour. Keep that order in `material`, or the export loses the colour or the clear edge.
- **Head:** `CROWN` and `FACES` hold widths and depths by height; `SCULPT` is the relief of the face, measured from the VRoid Project's Base_Female model (CC0). From the side the head is about as deep as it is wide. `warp` fits the hair to it, so change them together.
- **Beards and moustaches** are each one form made by `brushed`: thin where it leaves the skin, its lower edge drawn to a few points, with fine lines on it. `mane` makes a beard, `sweep` a moustache of two swept halves and `droop` one combed down over the lip. Don't build them from many separate locks; at this size that looks messy and stuck on. New ones go in `WHISKERS`, for their shading.
- **Ink:** `Mesh.add(ink=...)` sets the outline's width; 0 leaves it off. It is a copy of the part pushed outward and turned inside out, so the `ink` material must stay single sided.
- **Face pieces** are flat shapes drawn with `fill` and `stroke` and laid on the head. Each needs its own `lift`, or it flickers against or sinks into the one below.
- **Cloth** made with `fuse` melts overlapping closed shapes into one skin and gives back a `Cloth`. Lay seams (`crease`), thread (`stitches`), pockets (`pocket`) and patches (`patch`) on that; they take their weights from it, so they move with it.
- **Prints** (`decal`, `daisy`, `sunburst`, `hemp_print` and the like) are laid on a `Cloth` point by point, so they follow its folds. Keep each on one face of the cloth; across a sharp edge they distort.
- **Skirts** come from `gown` and `swing`, which share weights between both legs. `bare_legs` closes them inside.
- **Export:** `thinned` drops the faces a piece can do without, and stops where its surface would stray more than 1.5 mm from the full one (hair 6 mm, shoes 2.5 mm). It leaves alone faces, bare skin, small details, and cloth that lies over another layer, such as a skirt over its lining. Shading is taken from the full surface. `--full` skips it, to compare. `outline` thins the ink copy further and leaves it off the linings of skirts, where it would show through in motion; `pack` stores tints and weights in smaller numbers. Bevy 0.20.1 widens both on loading.
- **Coats** are cut straight on `COAT` by `coat_body`, with a split front. Don't give a coat the pleated flare of `pleat`: it reads as a dress.
- **Belts and hems:** a top is either tucked in (`low=1.012`) or worn over the belt (`over=True`, `over_belt`); anything between lets the belt show through.
- **Coordinates in the script:** Z up, the character faces -Y, left is +X.
- **cast.json** is compiled into the game (`include_str!`). Rebuild after editing. Changes to `player` also need the model script.
- `at` is x, z in game metres. `face` is degrees from south.
- **Size:** the models are 2.04 m tall in Blender and drawn at `SIZE` (0.78, in `src/character.rs`), which makes them about 1.59 m: two-thirds of a lamp post. Walking speed on the ground is unchanged; heights, reach and step rate follow `SIZE`.

## Limits

- `villagers.glb` holds the clothes of all 59 villagers and every club: counting shared parts once, in 40.6 MB. `player.glb` is 5.6 MB. `football.glb` is 13.9 MB with every club's strip, half of it the heads and hair a player can choose. Every visitor downloads every villager's clothes. The build to share sends them gzipped: about 20 MB for `villagers.glb` and 2.5 MB for `player.glb`.
- A bag strap crosses the print on `top.tee`.
- Expressions are parts chosen in `cast.json`; nothing changes them during play yet, and nobody blinks.
- The head is larger than the old farmer's. Check hats and hair against doorways, and big arm swings against the head.
- Give a villager a spot with open ground around it; a test checks they can walk from it. The stroll's steps are short because knees show through the short stiff skirts (`apron`, `coat`) at full stride. There are no schedules, quests or trading.
- The workspace's outfit choices do not apply to the new farmer, who is now the default.
