# BevyHorde

Run Orchard Farm with `cargo run --locked`. The tested Windows setup uses Rust 1.99.1 (MSVC), Visual Studio Build Tools with the C++ workload, and Bevy 0.20.1. [Bevy setup guide](https://bevy.org/learn/quick-start/getting-started/setup/)

Choose **Sign in locally**, then **Farmer** to load the farm and the outfit selected in the workspace. The first visit each UTC day shows the current farm day, beds ready to harvest, and eggs waiting in the coop.

The farm is bordered by higher and lower ground: hills and hollows to the west, a ravine crossed by one plank bridge in the north-west with a mesa beyond it (walk up its east ramp), and three large islands far out at sea to sail to. Far to the north-west, over the bridge, lies a large pond with lotus and fish, and a hidden timber jetty on its far bank, where rarer fish bite.

| Key | Action |
| --- | --- |
| W, A, S, D | Walk; hold Shift to run while stamina lasts |
| T | Sit down or stand up; beside any bench, chair or couch, sit on it; beside a bed, lie down |
| Z | Crawl or stand up |
| 1–5 while sitting, indoors or out | Listen to music, lie back, or smoke a joint, bong or gravity bong (a rolled joint or cured plants first; refills stamina) |
| Backpack weed or joint | Roll a joint from the weed, or smoke a joint |
| X | Climb the water tower ladder, or head back down (W and S also steer) |
| / or Bike | Ride or dismount outdoors. Use the controls beside Bike to change frame, paint and basket. While riding, press `\` for the next frame, comma for paint or period for a basket. Shift + `\` buys the next gear upgrade for all bikes (3-speed for 10 coins, then 7-speed for 25). Rebuild the bikes with `blender -b --factory-startup -P scripts/model-bike.py` |
| R | Switch between the default 3.15× wider view and the original close view |
| Arrow keys | Select a garden bed |
| Click or tap | Walk to the marked tile. On a bed, use what you hold; a farming tool with nothing to do there does the bed's next chore instead (clear, till, water or pick). On a tree, shop, tower, beacon or boat, walk over and use it. The hex is green when a click will work and red when it will not |
| E | Walk over and use what you hold on the selected bed |
| I | Open Backpack, Character, Skills and Quests. Use the arrow keys to switch tabs and Esc to close. |
| Enter | Chat |
| 1–0 in the browser | Hold the item in that slot of the visible item row. Use the up/down buttons to switch rows and + to add an empty row. Click an empty slot to assign an item; right-click a slot or press Shift+F10 to change it. Rows save locally. |
| 1, 2, 3 on native desktop | Hold the hoe, watering can or basket |
| 4–9, 0, - on native desktop | Hold seeds: Blue Dream, Acapulco Gold, Purple Haze, Sour Diesel, Strawberry Cough, OG Kush, Cedar Haze, Hang Krarok |
| = | Hold an irrigator bought at the stand |
| Y / J | Hold wildflowers / a hedge bought at the stand |
| F at the farmhouse door | Go inside, or back outside |
| E or L indoors | Open or close the workshop catalogue |
| [ and ] in the workshop | Take the previous or next room piece |
| , and . in the workshop | Take the previous or next farm piece to carry outside |
| G, H in the workshop | Change the floor or the walls |
| R, X, Esc in the workshop | Turn what is in hand, put it away, or step back |
| L outdoors | Arrange the farm grounds: tap a decoration to move it |
| N | End the day by the farmhouse door |
| F | Pick fruit near its tree. On the boat, beside the sea or at the pond, hold to cast, press to hook, hold to reel |
| F at the campfire | Cook a fish from the basket: E grills it, Q makes soup (uses one water). Tap Flip or Stir, then Serve, or press Space at each prompt. Missed steps finish automatically at lower quality. Cooked dishes sell for more; a good one fills stamina, and you sit down to eat it (walk off to stop) |
| B | Board or moor at Lantern Harbour or the southern marina |
| U | Cycle A1–A9 while ashore at the dock. New farms start with A2. |
| L | Decorate the moored boat. ↑/↓ choose a category, ←/→ preview, Delete resets the category, Enter applies all changes and Esc cancels. |
| V | Dive from the boat or the water's edge, or climb back up near the ladder |
| M | Trade beside the farmhouse or at the west greenhouse |
| F at the water tower west of the greenhouse | Refill the watering can |
| C / G / H | Buy a chicken, feed the flock, or collect eggs at the coop north of the garden |
| 1–8, X | At the greenhouse, buy seeds or sell the basket. At the shop, X sells finished products. |
| P outside the stand menu | Build mode. A preview follows the pointer, green where it fits and red where it does not. Click to place, drag to lay a straight line, R or the wheel to turn, right-click to remove. [ and ] or the bar choose the piece; P finishes. The bar’s pictures come from `blender -b --factory-startup --python-exit-code 1 -P scripts/render-build-icons.py`. The bottom-right **Build** button opens the same bar on the outdoor decorations, and the temporary **Remove decor** button beside it holds the take-down tool: click unwanted decorations one at a time, then click it again to finish. |
| Q, Z, J | At the stand, cycle strains, seal a zip-lock or fill a jar |
| Click or tap a sign, or press F2 nearby | Rename it in a small nonblocking box with up to 24 printable ASCII characters. Enter saves, Esc cancels and a blank name restores the original. Leave placement mode first. |
| F3 | Show or hide the performance monitor: live game FPS, frame time, 1% low FPS and canvas resolution. It can also be switched on in Settings or for a page load with `?stats` (`?stats=off` hides it), and the choice is remembered. |
| B | At the stand, preview shop designs or return to trading |
| ↑ / ↓, ← / → | In Shop display, switch display and browse designs |
| Enter, Delete, Esc | Buy and place the preview, put away a decoration, or cancel |

**Getting high.** Smoking fills the highness meter, which wears off over up to five minutes (a joint is two, a gravity bong three and a half) and resets overnight. Each strain lends a perk until you are sober, and different perks stack: Acapulco Gold, OG Kush and Cedar Haze make stamina last longer; Sour Diesel and Strawberry Cough quicken your feet; Blue Dream, Purple Haze and Hang Krarok widen how far you see. On foot, the farm beyond your sight is soft and slightly pale; turn that off with Soft surroundings in Settings.

The farmhouse is a large, square-tiled workshop with an open floor. Click to walk, scroll to zoom and drag with the middle mouse button while zoomed in to pan. Choose **Build mode** or press **E** or **L** anywhere inside to open the catalogue: floor and wall finishes, furniture for the room, and a tab of pieces for the farm grounds. A room piece covers whole tiles and turns a quarter at a time, so beds, cabinets and tables line up with the floor instead of straddling hexes. Small things can stand on tables, dressers, counters and chests. The **Rooms** tab splits the room up: walls, screens and doorways go on the line between tiles nearest the pointer, and the next length stays in hand until **X**. Sunken lounges are let into the floor, with steps at the front and a bench to sit on anywhere along the back and sides. Choosing an outdoor piece leaves it in your hands: take it outside and set it on the lawn, in the orchard or along the shore. Press **L** outside to arrange what is already standing, **R** to turn it, **X** to put it back and **Delete** to put it away. Outside, decorations stand on the same hexes as the ground and turn a sixth at a time. Picket fences and cedar fences join every neighbouring fence of their own kind. Decorations block the farmer, so keep the paths and doorways clear.

Each day starts in golden afternoon light, then slides into dusk after a few minutes, when the campfire and path lanterns light the way. Dirt paths lead from the yard to the house, stand, greenhouse, drying station, water tower, dock and both landings. **Time of day** in Settings holds the sky at sunrise, morning, noon, afternoon, sunset, evening, night or midnight; **Auto** lets the day run. Natively, set `ORCHARD_TIME` to 1–8.

The camping ground sweeps south from the fire toward the west path, leaving an open swept-earth plot for a house below the south bench. The old oak stands out west past the greenhouse, clear of the camera's view of the camp. A tent, cushioned benches, picnic things, a woodpile and five kinds of light pole stand about the fire; move or remove them like any decoration, or add more from the **Camp** tab. Fairy lights string themselves from each pole to its two nearest neighbours and light the night. The camp pieces are modelled by `scripts/model-camp.py`.

Settings offers ten pastel colour grades for the world, each shown with its palette; **Original** is the game as drawn. Natively, set `ORCHARD_GRADE` to 1–10.

Follow the coast road or the pond walk south past the fields to the town square. The 18 town buildings are exteriors. `scripts/model-town.py` builds them; every `Lit window` pane in the game is drawn as glass by day and lamplit from dusk in `grain.wesl`. Signs are lettered in Averia Serif Libre (`src/farm/lettering-licence.txt`). Sign names and local face positions live in `src/farm/signs.json`. Each row contains the default text, X, Y, Z, width, height and finish. Keep lettering out of the GLBs. Shop textures come from `doc/art-reference/shop-finishes`. The west streets include the pub, general store, hospital, tool house, goods seller, mayor's house, police station, church and museum. Rebuild them and the fountain with `blender -b --factory-startup --python-exit-code 1 -P scripts/model-town.py`.

In the web game, the top-right clock counts down to night. Use **Radar** to switch the dial to the trail map and back. At the farmhouse door, press **N** or select **End day** for the day's card: what you did, and what is waiting tomorrow. **Go to bed** starts the next morning and **Stay up** returns to the farm. On desktop without the web HUD, press **Enter** or **Esc**.

Each day has its own weather: clear, breezy, rain or morning mist (`src/weather.rs`). The day-end card gives tomorrow's. The first three days are dry, and every third day is breezy. It sets the height of the sea, the wind in your sail and the light, and a drizzle wets the ground and soaks tilled or planted beds. Boats ride the same waves the water draws, and hulls and the fishing float stir real ripples (`src/farm/ripples.rs`).

Follow the orchard lane south to the field or north-west over the bridge to the lily pond. Press F at the bank to fill the watering can. Place cedar fences (2 coins) and solar lanterns (6) on empty, unmulched tiles. A solar battery (18) powers adjacent LED bars (16) overnight. Crops touching a powered bar when they ripen earn 2 extra coins at harvest. Greenhouses bought before still add one plant to each adjacent bed, up to four per bed; new ones are no longer sold.

Past the town square, through the timber gate, the south meadow adds 24 by 12 tiles of wild land to clear and farm. Berry bushes grow in patches about the farm and wild mushrooms at the foot of trees.

The south field has 20 by 20 tiles plus two clear rings for building. Three sites are reserved for raised planters. On overgrown tiles, work the ground to remove weeds, tall grass, thickets, rocks, logs or stumps. Thickets block the way, so clear into a patch from its edge. Trees leave stumps after the first swing. Each clearing step gives 1 XP and adds wood (tree 4, stump 2, log 3), stone (rock 3) or fiber (thicket 3, tall grass 2, weeds 1) to the backpack. Materials stay there when you sell. Once clear, till it with the hoe, plant it with a seed pouch and water it with the can. A full can waters 20 beds. Soil holds moisture from 0 to 100%; a crop grows overnight at 50% or more and otherwise waits. A night takes 60%, less 5% for each planted neighbour. An irrigator (25 coins, **O** at the stand) soaks the six beds around it every morning; lift it with the hoe. Strawberry Cough, OG Kush and Hang Krarok need three watered nights, the others two. A seed can take as one plant or a bunch of up to four, and every plant picked goes in the basket. The farm stand also builds up to three raised planter beds (30 coins each, **P** at the stand), which carry one more plant than the garden. Fruit grows back each day.

Wildflowers (8 coins, **F** at the stand) and hedges (12, **H**) stay where they are planted until the hoe lifts them. A crop beside flowers yields one more. Every third day is breezy and dries soil 20% further unless a hedge is beside it. Three of one strain that all touch lose half as much each night. Join 6 crops, flowers and hedges into one patch and butterflies come back. A patch of 18 with at least 4 flowers and 4 hedges restores the Hedgerow Meadow, and its hares stay for good.

Open the trail map to find Stone Terrace west of the garden and Lantern Cape to the north. Press **F** beside the shelter or lighthouse for a Cedar Haze or Hang Krarok seed once each day.

Rebuild the orchard trees with `blender -b --factory-startup --python-exit-code 1 -P scripts/model-nature.py -- apple-tree pear-tree`.

**Farm zones.** Build mode tints the farmland (beds and field fixtures) amber and the two lanes around it blue, where fences, lamps and structures go. The trash turns a bed back to grass; a click also pulls its crop, and Undo restores it. Farm-tab structures help beds within three hexes (windmill six): rain barrel and trough water them; hay bales, cold frame and wheelbarrow slow drying; beehive, compost, pumpkins and tool rack add a plant; scarecrow, birdhouse, churns, cart and firewood raise the sale price.

**Breeding.** Go into the big greenhouse and press **F** at the table. Put two strains in the pots and up to two things in the dishes, breed them, and lift the bell in the morning. There is a chance of one of eleven strains no shop sells. It is higher for the pairs that favour one, and grows with every night without one. The rest of the time you get seeds of both parents and perhaps a stronger line. The strains you have bred stand along the top of the table.

**Orders and trust.** Two to four villagers want something at any time. The journal lists what, for whom and where they live. Stand beside them with it and press **F**. They pay half as much again as the stand, and the town trusts you more. Trust brings more orders, new people asking and pieces of the story, kept in the **Quests** tab. Nothing runs out: an order left a week makes way for another. Winning at football also earns trust, once a day. From six in the evening two neighbours walk over to the campfire (not in Low graphics). Who asks, and for what, is in `src/farm/errands.rs`.

**Water pipes.** Build mode’s **Water** tab lays pipe under the ground: click the gold hexes by the water tower, move, and click again; the run follows the pointer and carries on from each click until you right-click or click the same hex twice. Dragging lays a single run. The blue view shows what the water reaches, and dug or planted beds inside it stay watered. Pipe with no unbroken way back to the tower shows grey and carries nothing; right-click or the trash button lifts a length. The tower stands west of the field; the build bar’s arrow picks it up and sets it down anywhere off the beds. The button beside the tab upgrades the tower: level 1 reaches 1 hex each side along 150 lengths, level 2 (120 coins, Farming 2) 2 hexes and 300, level 3 (320 coins, Farming 4) 3 hexes and 500.

In the **House** tab, build upwards with the up and down arrow buttons (or **+**, **-**, Page Up, Page Down): an upper floor goes over a floor, an upper wall beside an upper floor, and stairs take two squares with an upper floor where they land. They come plain, with a banister, carpeted or floating, and placing one design on another swaps it. Walk up them; the storey above comes away while you are under it. Taking a floor down takes everything resting on it.

In **Build mode → House**, select **Foundation**. Click for a 3 × 3 cottage or drag between opposite corners for a custom size (2 × 2 through 6 × 10, either way). It uses the selected walls, roof and roof shape, with a plank floor and a south-facing door. Drag a corner to resize before adding fittings or changing individual pieces. Undo restores the previous footprint and materials.

In **Build mode**, choose a ground surface and **Road**. Click the start and end on dry ground, move to bend the road, then click to finish. Roads over water dug with the Water brush form timber bridges. Cross the middle of a straight picket fence run to create a gate. Removing the road restores the fence.

Build mode also offers a farm gate, iron gate, moon gate, stone arch, vine pergola, hedge arch, garden arch, garden door and clipped hedge ball. The gates and arches are walked through between their posts; the garden door is solid. The **Farm** tab also places hay bales, a beehive, compost bin, rain barrel, tool rack, milk churns, firewood, a pumpkin patch, windmill, produce cart, water trough and birdhouse; **Garden** adds a fountain, koi pond, flower bed, lavender, rose obelisk, tulip tub, toadstools and gazebo. These and the remade garden pieces come from `scripts/model-garden.py`, built by the same command. Rebuild these and the cedar fence, solar lantern, solar battery and LED bar with `blender -b --factory-startup --python-exit-code 1 -P scripts/model-fixtures.py`.

The workshop’s Outdoors catalogue includes hedges in 1×1, 1×2, 1×3 and 1×5 sizes, plus oak, pine and young-tree variants. Rotate and place them on the farm or in town; the full hedge length must fit. Existing saved trees stay as planted. Original town trees stay protected; trees you plant in town can be moved or removed. New towns mix oak, pine and orchard trees. Pond banks have taller, broader grass, with softer patches of longer grass in town.

Rebuild the town foliage from the two original downloads in `../BevyHorde-archive/glb` (kept outside the game assets so they stay out of the build) with these commands from the project root. The first two commands write intermediate meshes to the Cargo target directory.

```sh
blender -b --factory-startup --python-exit-code 1 -P scripts/reduce-tripo.py -- "../BevyHorde-archive/glb/oak tree 3d model.glb" target/oak-source.glb 72000 1024 3.5
blender -b --factory-startup --python-exit-code 1 -P scripts/reduce-tripo.py -- "../BevyHorde-archive/glb/green hedge 3d model.glb" target/hedge-source.glb 26000 1024 0.98
blender -b --factory-startup --python-exit-code 1 -P scripts/fit-town-foliage.py
blender -b --factory-startup --python-exit-code 1 -P scripts/model-nature.py -- pine-tree
```

Then render its catalogue pictures with `blender -b --factory-startup --python-exit-code 1 -P scripts/render-build-icons.py -- hedge-1x1 hedge-1x2 hedge-1x3 hedge-1x5 oak-tree pine-tree young-oak young-pine`. Asset provenance and scale are in `assets/farm/nature-manifest.json`.


Townsfolk and the new farmer (`?farmer=old` brings back the old one) are described in [doc/characters.md](doc/characters.md).

The eleven specimen finds in `assets/farm/wild` are textured Tripo plants, shrunk with `scripts/reduce-tripo.py` (12,000 triangles, 1024 px, 0.66–0.72 m tall).

Rebuild the regional crop models with `blender -b --factory-startup --python-exit-code 1 -P scripts/model-cannabis.py -- assets/farm/crops --variety filipino --variety hang-krarok`.

Inspect the [Lantern sailboat](http://127.0.0.1:8037/workspace/?model=lantern-outrigger#library) in the workspace. Rebuild the farmhouse, Thyme shop, greenhouse, water tower, lighthouse, terrace, coop and sailboat with `blender -b --factory-startup --python-exit-code 1 -P scripts/model-buildings.py`; append `-- farmhouse lighthouse` to rebuild only some.

Click any boat at Lantern Harbour or the southern marina to walk over and board, or press **B** beside its berth. Borrowed boats return to their own berths when moored. Tap **W** or **S** to step between reverse, stop, rowing, half sail and full sail. The setting holds until you change it. Hold **A/D**, or drag the wheel, to steer and press **Space** (the anchor) to stop; press it again once nearly stopped to drop anchor. The boat has weight: she gathers way slowly, swings on after you ease the helm, drifts through turns and glides before she stops. Seas are calm in the harbour and roll higher offshore. All nine boats carry wind-driven sails. Use **L** at the main dock to change the sailcloth. The wind indicator points where the air is going. Row or tack when facing into the wind. The browser also has helm buttons.

Hold **F** to wind up a throw and let go to cast; a longer hold reaches farther and favours rarer fish. The float dips twice before the true bite. Click or press **F** to hook, then hold the mouse or **F** to reel and let go before the line snaps: the ring turns red when the fish pulls. Point at the water while winding up to choose where the float lands.

Forty-eight species range from Common to Legendary, each weighed on landing and priced by size. The bag holds them until you sell the basket, and the save keeps a count and the heaviest of each. Fish anywhere there is water. What bites depends on how far out you are: the shore on foot, coastal water within 25 m of the port, offshore to 50 m, then deep water with the biggest fish. After 12 catches in a day bites come slower until tomorrow, drizzle favours the rarer fish, and lost fish do not count. Species, odds and weights are in `src/farm/species.rs`; `scripts/model-catch.py` builds their models. Run `python scripts/cut-catch-art.py` to rebuild the catch portraits and inventory sheet from the freshwater, reef and ocean 4×4 sheets in `assets/farm/icons/`. Follow the port bearing home and press **B** to moor. The backpack's **Fishing** tab (**I**, then the fish) shows the fishing level under its progress bar; totals for fish landed, species found, the basket, and the biggest and rarest catch; a species library shelved by rarity that filters to caught or missing fish, giving each fish's best weight and record day, or where an uncaught one lives; and 21 achievements, the three closest first, worked out from the saved journal so earlier catches count.

Press **V** to dive from the boat or from the water's edge. Use WASD to swim, or click the sand. Press **F** near a fan shell, sea glass or kelp, or click it, to pick it up. New ones wash in each morning. In **Decorate shop**, press **T** to trade one shell and one sea glass for a decoration. Press **K** to hold mulch (one fiber first, then kelp) and use it on a tilled bed, which then keeps its moisture through one night. Fish scatter from you and from clicks in the water. Follow the boat ladder bearing, then press **V** near it to climb aboard.

The shop beside the farmhouse sells joints, packs and jars. Growing supplies and seed purchases are at the west greenhouse. At the shop, pack one plant in a zip-lock for 1 extra coin or two of the same strain in a jar for 3 extra coins. Packing is optional. Bags and jars save with the farm. Selling the basket pays for packed and loose crops, fruit, fish and eggs.

**Shop display** previews 30 storefronts and 50 decorations at five fixed positions. Thyme is free. Other storefronts cost 18 coins. Flowers cost 4, pots 3, posters 5, neon signs 8 and accents 6. Owned items are free to reinstall. Each occupied decoration slot adds 10% to the basket, rounded down after combining bonuses. Meet the daily customer's request for 3 extra coins on the first qualifying sale that day. The greenhouse shares the same shop, wallet and customer. The workshop catalogue is separate: it decorates the farmhouse and the farm grounds for free.

Save version 22 remembers the room and the decorations standing on the farm, and the selected boat with each hull’s paint, trim, sailcloth, bow ornament and garland. Keep the palette and decoration order in `src/farm/boats.rs` and the shop and decoration arrays in `web/workspace/shop-catalog.json` stable because save IDs use their positions. Rebuild both game targets after changing the catalog. A save from before version 21 keeps its farm, shop, boat and chests, and starts the new square-tiled farmhouse and the grounds empty. Grounds saved on the old square grid move to the nearest free hexes.

**Moving buildings:** press **L** outdoors, click the greenhouse, nursery, drying station or Stone Terrace, then click where it should stand. The patch under it turns green where it fits, and its path follows.

**Terrace steps** (Stone Terrace): after the day’s free seed, **F** sows the selected seed on a step. No watering; two nights later **F** takes four buds. **U** adds a step for coins once your farm level allows it, up to three.

**Nursery** (west of the greenhouse): press **F** there, or click it, to sow one of the selected seed. After one night, collect three. Beside it you can build it bigger (two then four trays, at farm levels 2 and 3), paint the roof and frame, and buy add-ons; the keys are **U**, **C**, **G** and **H**. Tilling and planting each earn 1 XP. Harvests earn 1 XP per plant, and sales earn 1 XP per 4 coins.

**Drying shed** (west of the house): press **F** there, or click it, to hang every loose plant. After one night, collect it and sell it for half as much again. Cured plants cannot be packed.

The potting and tool shed replaces the old terrace shelter; its daily seed reward and growing steps still work as before.

The coop has an extended fenced run with a dust bath and perch. Owned hens wander and peck inside it. The coop holds three hens. A hen costs 9 coins and its daily feed costs 1 coin. Each hen you feed lays one egg overnight. Collect eggs from the coop and sell them at the farm stand for 5 coins each.

Gold refills to 999,999 after purchases and on load. Sales can take the balance higher.

The day, all 573 ground plots and up to three planters, daily fruit picks, basket, coins, seeds, dive finds, and coop progress autosave after each change. In the browser, reopen the same preview address in the same browser profile to continue. On Windows, the save is stored in `%LOCALAPPDATA%\BevyHorde\orchard-farm.json`. Reload starts the farmer in the yard with the boat moored.

### Tools and skills

The main HUD artwork lives in `assets/farm/ui/sol-luna`. Use this set for HUD frames, bars and slots, including `selected.webp` for the held skill bar slot. Reuse its artwork before adding assets elsewhere; specialized panels can retain their existing skins.

The paper shop, seed catalogue and nursery use the shared generated panels in `assets/farm/ui/generated/market/`; `PROMPT.md` records their imagegen prompts and slice measurements. Browser layouts live in `assets/farm/ui/paper.css`, native counters in `src/farm/hud/counter.rs`, and the native nursery card in `src/farm/hud/panel.rs`. Keep both builds together. `node scripts/test-market-hud.cjs` checks three viewport widths, both system themes, keyboard commands, disabled tending and transparent assets with the renderer stubbed; it uses the same Playwright and Chrome environment overrides as `scripts/test-camp-power.cjs`. Review screenshots are written to `target/hud-review/`.

Ember Market opens on the clothing catalogue with the first matching item selected. Its generated cloth ledger and canvas player badge live beside the market panels. The badge is shared by the browser and native HUD; choosing another native badge frame still works. The browser HUD check also exercises marketplace tabs, empty wardrobes, item previews, test-currency purchases and keyboard navigation. On the desktop, `src/farm/store.rs` holds the same rules, `src/farm/hud/store.rs` draws the ledger and `src/farm/hud/store_dyes.rs` puts the dyed pictures together. Two things differ there: the capsule machine is a picture rather than a model, and the best clothes pick from a wider set of colours rather than any colour. Top-ups are test money in every build.

The farmer page is `assets/farm/ui/creator.js` in the browser, and `src/character/farmer.rs` with `src/character/creator/page.rs` on the desktop. Both read `assets/farm/people/creator.json`, so a new choice there shows in both. Each build keeps its own farmer and store.

Marketplace thumbnails and capsule artwork use `assets/farm/store/items-atlas-v1.webp`, generated as an 8×8 sheet of all 55 base items with nine spare cells. The transparent PNG, stable item-to-cell map and generation prompts are alongside it as `items-atlas-v1.png`, `items-atlas.json` and `items-atlas-PROMPT.md`. Keep that mapping stable if the catalogue is reordered. Selected-item and wardrobe previews still show the wearable models, dyes and upgrades; missing atlas artwork falls back to those renders. `scripts/test-market-hud.cjs` checks all occupied/spare cells and the fallback path.

The **Football** filter includes original France, Brazil and Argentina home-colour kits, with matching socks and boots sold in the Shoes slot so they can be mixed with other outfits. Rebuild the wearable wardrobe with `blender -b --factory-startup --python-exit-code 1 -P scripts/model-people.py -- --store`. Render just the new items with `blender -b --factory-startup --python-exit-code 1 -P scripts/render-store.py -- france-kit brazil-kit argentina-kit france-cleats brazil-cleats argentina-cleats`; repeat with `--dyes` before the item IDs for their custom-colour previews. These use the game's existing rigged football parts; previews and worn clothing share the same geometry.

Upgrade the hoe, watering can, basket and rod on the Skills tab: Wooden, Copper, Steel, then Iron, for 40, 120 and 320 coins. Hoe, can and basket need Farming level 2, 3 and 4, and reach 2, 4 and 7 beds. The rod needs the same Fishing levels, and brings bites sooner with less line strain.

### Ember Market

The flame button in the web game opens a store of outfits, hats and other clothes, for looks only: open capsules with published odds, buy items outright, and wear them. Coins cannot be bought with real money yet. See [the store](doc/store.md).

### Kickabout

Blaze Valley is set in 1998. Goal replays play on a pocket video player. Master controls match sounds including footsteps, tackles, kicks and cheers. Music controls the soundtrack separately.

Rafi, the football captain, stands by the small court on the shore road, at the east end of town. Press **F** beside them, or click them, to play five a side on the village pitch against a town team. The farm waits while you play, though its clock runs on, and leaving brings you back to the court. The first to three goals wins, or whoever leads after a minute and a half. After each goal comes a slow replay, which **Enter** skips. Choose Easy, Normal, Hard or Legend before kick-off, or change it from the pause card (**Esc**), which is also where you leave.

| | Arrow keys | WASD |
| --- | --- | --- |
| Pass; without the ball, hold to press | **S** | **J** |
| Through ball; without the ball, slide tackle | **W** | **U** |
| Hold to shoot, let go on gold; without the ball, poke it away | **D** | **K** |
| Lob; without the ball, change player | **A** | **L** |
| Spin past somebody | **F** | **I** |
| Knuckleball: tap while holding shoot | **F** | **I** |
| Volley or header: hold shoot under a lob | **D** | **K** |
| Bicycle kick: the same, and tap | **F** | **I** |
| Dash | **Space** | **Space** |
| Taunt; after a goal, another celebration | **T** | **T** |

Call a teammate forward with **R** (arrow-key layout) or **Q** (WASD). The match card offers Season, three practice drills, Free kicks and Two players. Season and Two players are matches against the clubs of the valley, which count in its league. Each club has its own tactics. Controls can be remapped from the match card, alongside aim assist, motion and effects options. Gamepads use the left stick, A pass, B shoot, X through/slide, Y lob/switch, LB trick, RB dash, L3 call run and Start pause. In local co-op, Player 1 uses WASD; Player 2 uses arrows and Num0–7. Practice does not grant farm trust.

Choose **Free kicks** for five marked-corner goals from ten attempts in 90 seconds. Positions and walls change after every kick; some walls jump. On the web, choose Normal, Curve or Low power and aim before charging. The flight guide shows the bend, the marked scoring zone, your aim point and likely wall contact. Hold and release Shoot for power, then tap Shoot once more as the foot reaches the ball: the final highlighted part of the contact bar produces a knuckleball after a clean release. Early, late or scuffed attempts keep the selected shot. Lob and Through still select Curve and Low power (**L/U** with WASD; **A/W** with arrows). The low shot also works in regular matches. Easy through Legend changes the keeper. The challenge keeps its own best score.

Up and down move the star while aiming. The clock waits at kick-off until you move. A dash can barge the ball off somebody. A taunt held to its end with a rival close by earns quick boots, but lose the ball during it and you are sent flying. Run over what lies on the pitch: a burning next shot, quicker boots, frost for the other side, or a giant keeper. The town team can take them too. Add `?play=football` to the game's web address to go straight there without the farm.

The court is `src/football/court.rs`, and `src/aside.rs` hides the farm meanwhile. The rules are in `src/football/play.rs`, apart from all drawing, with the AI and its levels in `play/mind.rs` the power-ups in `play/power.rs`, and the dash, taunts and celebrations in `play/show.rs`. `replay.rs` keeps the last few seconds and shows the goal again. The moves, except the farm's own idle and walk, are posed in `scripts/football.py`; rebuild them and the kit with `blender -b --factory-startup --python-exit-code 1 -P scripts/model-people.py -- --football`.

### Developer mode

`cargo run --locked -- --dev`, or add `?dev` to the game's web address. It has its own save, so the real farm is untouched: 999,999 coins, every tool at Iron, top levels, full stock, rolled joints of every strain in the backpack (smoke as many as you like), no tiring and no snapped lines.

Everyday check: `pwsh -File scripts/check.ps1` (Windows PowerShell works too) tidies, lints and tests. Quick web build: `scripts/build-web.ps1 -Quick`, which the workspace launcher uses; leave `-Quick` off for a build to share, which also gets small copies of the models and the game to download (`scripts/pack-web.mjs`, needs Node).

Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, and `cargo build --locked` to check the prototype. Install the `rustfmt` and `clippy` Rustup components if your toolchain is missing them. See the [task tracker](doc/task.md) for remaining release work.

## Browser

Install the WebAssembly target and the CLI version that matches `Cargo.lock`, then build and serve the generated files from the project root. This uses PowerShell 7 and Python 3. [Bevy WebAssembly workflow](https://docs.rs/crate/bevy/0.20.1/source/examples/README.md)

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
pwsh -File scripts/build-web.ps1
python -m http.server 8000 --bind 127.0.0.1 --directory target/web
```

Add `-WebGpu` to the build script for a WebGPU build in `target/web-gpu`. Setting up on a Mac: [Mac setup](doc/mac-setup.md).

Open [the local farm](http://127.0.0.1:8000) in a browser with WebGL 2. Click the farm or press Tab to focus it. The browser also provides buttons for the tools and farm actions.

On Windows, run `Orchard Farm Workspace.cmd` or `pwsh -File scripts/start-workspace.ps1` to open Blaze Workspace. The launcher uses Node.js 22.12 or newer with npm and Python, installs the pinned desktop dependencies on first use, and serves the workspace on port 8037. It rebuilds the web game when the source, Cargo manifest, lockfile or game HTML is newer than the WebAssembly build.

**Home → Character & prop production** opens running local tools in your browser. Install [H3 Designer](https://github.com/ukr8b3g-cmyk/H3-Character-Sheet-Designer) under ComfyUI’s `custom_nodes`, copy its workflows into `user/default/workflows`, and install the matching model files. Start ComfyUI on port 8188. For [TRELLIS Studio](https://github.com/yoslo59/TRELLIS-Studio), verify the setup checksum, run Check this PC and select a compatible profile. Start Studio on port 7860. Transfer cropped views manually and use **Check GLB in Library** to preview an export without changing game files.

- **Tripo** opens the Studio website in the existing persistent Chromium profile. Use **Asset brief** to view or copy the saved brief. **Prompt composer** builds asset-sheet prompts for buildings, interiors, outdoor sets, trees, weeds, crops, cannabis, boats, building materials and decorations, with editable built-in or custom styles and collections, live preview and a one-piece mode for individual prompts. Its edits save in the browser profile, and the command palette lists it as **Tripo prompt composer**. Download GLBs through Studio and open them in **Library** to orbit the model and inspect its inventory.
- **Assets** shows structures, presses, irrigation and wind power. Drag the canvas to pan, scroll to zoom, and drag models to rearrange them for this session. Select a model to inspect or download it in Library. **Characters** keeps the original concept art. Rebuild the twelve textured GLBs and previews with `blender -b --factory-startup --python-exit-code 1 -P scripts/model-upgrades.py`.

In **Library → Player**, swap head, hair and clothing on one body. The base download includes all variants. Use unit scale to equip a node and zero scale to hide it. Keep jacket sleeves and shoe pairs together. Attach new items at `Slot_Headgear`, `Slot_Hand_L`, `Slot_Hand_R` or `Slot_Wings` in metres. Rebuild the shared head library with `blender -b --factory-startup --python-exit-code 1 -P scripts/model-supplier.py`, then run `blender -b --factory-startup --python-exit-code 1 -P scripts/model-field-player.py` for the unrigged `assets/farm/supplier-field.glb`. The fit and material assignments depend on the specific Tripo export in `doc/art-reference/supplier/orchard-male-parts.glb`. Use `web/workspace/player-parts.js` for clothing combinations and the alternate layers under each item. The older starter files remain available for compatibility. The game and the Library preview use `assets/farm/supplier-rig.glb`: the textured Tripo character (`orchard-male-textured.glb`) on the Tripo rig (`orchard-male-animated.glb`; the game reads the clips in the order listed in `src/character/animate.rs`; `scripts/rig-player.py` retargets the Mixamo motion capture in `doc/art-reference/mixamo/clips` for every clip through `scripts/mixamo.py`, builds the hand tools and repairs Tripo’s skin weights. Mixamo allows these clips inside a game but not passing on the raw files, so they are never committed and git ignores `doc/art-reference/mixamo`), plus the clothing options above borrowing its weights. Each head and hair pairing is its own Tripo model in `doc/art-reference/supplier/heads/`; shrink a new export with `blender -b -P scripts/reduce-tripo.py -- <in.glb> <out.glb> 6000 1024`. Rebuild the game player with `blender -b -P scripts/rig-player.py`; first put your own copy of the raw clips back in `doc/art-reference/mixamo/clips`, or download them from [mixamo.com](https://www.mixamo.com) as “FBX Binary, Without Skin, 30 fps”. The game wears the outfit last picked in Library: restart the desktop game or reload the browser game to see a change. Only the desktop workspace can set the desktop game’s outfit.
- **Library → Tripo export inbox** lists completed GLBs downloaded through the embedded Studio website. **Compare with coop** opens the export beside the current coop. The files stay in the desktop workspace’s local app data and remain available after restart.
- **Library → Compare chicken coop** loads the game’s coop beside a local GLB. Both panes share orbit, zoom and wireframe. **Gameplay scale** uses the farm’s orthographic framing and keeps both models at their authored sizes.
- **Assets → Boats** shows nine playable hulls and both original concept sheets. Select a hull to inspect or download its GLB. Rebuild with `blender -b --factory-startup --python-exit-code 1 -P scripts/model-boats.py`. Append `-- boat-a2` for one hull.
- **Assets → Steampunk** adds twelve models for lighting, automatic watering, climate control and growing structures. Rebuild them with `blender -b --factory-startup --python-exit-code 1 -P scripts/model-steampunk.py`.
- **Assets → Shops** compares nineteen dispensary exteriors. Search for `dispensary` in Library to inspect or download them. Rebuild the models and previews with `blender -b --factory-startup --python-exit-code 1 -P scripts/model-shops.py`. Append `-- harbor bramble brassworks grove` to rebuild the four newest shops.
- **Assets → Decor** groups 50 standalone GLBs into flowers, pots, posters, neon signs and shop accents. Pick a category, then select a piece to open it in Library. Rebuild with `blender -b --factory-startup --python-exit-code 1 -P scripts/model-ornaments.py`. Append `-- decor-flowers-01` to rebuild one model.
- **Assets → Gothic** includes stained-glass conservatories, chapels and castle entrances. Rebuild the nine GLBs and previews with `blender -b --factory-startup --python-exit-code 1 -P scripts/model-gothic.py`.
- [Workspace guidelines](doc/workspace-guidelines.md): saving map prototypes, modular hedges and the next editor priorities.
- **Town Editor** → **Land → Planting area** places rectangular playable fields. Select a field to move it or change Width and Depth; duplicate or delete it with undo. **Save map** downloads `town.json`; **File → Open** resumes it. **Market town** puts 21 buildings, stalls and public seating inland to the west, away from the farm. Maps allow up to 100 planting areas totalling 10,000 m² inside the current world; this is bounded expansion, not an infinite world. Changing field layouts can reset prototype crops. Older maps retain the original planting layout until saved through the editor.
- **Module Lab** saves named maps in this browser. Choose a layout, biome, seed and size (18-36 by 11-24), then **Generate**. In **Inspect**, drag to orbit or click a module. **Draw** grows hills, **Raise** and **Lower** step by one level and **Erase** flattens terrain. Drag in 3D or Map and undo per stroke. Seeded Wave Function Collapse (`web/workspace/wfc.js`) fits rock, turf and air vertically and limits slopes to one step. Water, landmarks and roads stay level. Biome rules live in `web/workspace/biomes.js`. JSON includes `levels` and `models` grids (model paths relative to `assets/farm` without the GLB extension). Maps are workspace previews only.
- **Tripo → Asset brief → 2D art** includes dialogue portraits, inventory icons and drops. **Draft in Agents** opens an unsent request in the desktop workspace.
- **Agents** provides saved local chats with the installed Codex or Claude Code CLI, rooted at this game’s folder. Codex chats can attach an image and respond to command and file-change approval requests. Stop interrupts the current response; send another message to continue the chat. Open **Terminal** to sign in or troubleshoot. Claude's non-interactive CLI cannot accept approval requests in chat. With the Tripo tab open, agents can inspect the page and request approval to interact with controls, the canvas, or attach workspace images. See [the upgrade plan](doc/agent-workspace-plan.md) for remaining work.
- In the Tripo export inbox, **Copy path** copies a downloaded model’s local path for an agent to inspect or integrate.
- **Commands** or **Ctrl+K** opens the workspace palette. Search for a tool or action, use the arrow keys to select it, and press Enter. The agent terminal keeps its native key bindings.

The [browser workspace](http://127.0.0.1:8037/workspace/) provides the Game Design Document, layouts and model catalog. Use the desktop launcher for the embedded Studio session and agent terminals. Run `node --test desktop/layout.test.cjs` to check the seeded layouts.

### Camp power setup

In Build → Solar, place an array (40/90/180 coins), a charge controller (15),
and a battery bank (25/55/110). The controller must share an edge with the
array and the bank; corners do not connect. Leads connect automatically.
The Solar tab provides Panel → Controller → Battery selection buttons, the next
setup step, battery percentage, generation in watts,
connected demand and the number of circuits supplying power. Expand **Power
status** for each circuit’s charge, capacity, generation, load, estimated runtime
and a hint about charging or shortages. Disconnected panels and banks are called
out separately. A torch shortcut provides starter lighting without electricity.
Gold leads show the connections between touching equipment. Amber outlines
show installed but unpowered coverage; teal shows available supply.

Arrays produce 180/360/720 W at clear midday, falling toward zero at sunrise
and sunset (6 AM–8 PM on the farm clock), with reduced output under clouds
or an eclipse. Banks store
600/1200/2400 Wh and provide 2/4/6-tile cable coverage. New banks start empty.
Direct generation supplies connected loads first; surplus charges batteries
at 90% efficiency, with 95% discharge efficiency. Batteries stop supplying
loads when depleted and recharge to 10% before restarting an undersupplied
circuit. Larger panel tiers increase generation; bank tiers increase storage
and cable reach. Multiple banks on one circuit share its output, and a shared
panel is counted once. Separate circuits keep their charge separate. A load
in overlapping coverage auto-connects to the first installed circuit.

Plot LEDs draw 8 W. Powered farm lamp, pump and fan bonuses and solar
pumps/dryers also draw energy. Build → Lights offers a 6 W solar path light
(12 coins) that switches on after dusk when its circuit has power. Torches
(5 coins), tiki torches and camp oil lanterns work without this network.
Standalone plot solar batteries retain their existing self-contained behavior.

Save version 24 keeps battery identity and charge through reloads and moves;
undo also restores a removed battery’s charge during the session.
Older saves retain their layouts but start banks empty. Sleeping deducts the
remaining night's load; it never awards skipped daytime generation. The game
clock compresses hours into seconds, and closed games do not generate energy.
Panel orientation, tree shade and explicit cable routing are future work.
Rebuild the new models and icons with `scripts/model-camp-power.py` (Pillow
for icons; no Blender required).

Solar validation: run `cargo test --bin bevy-horde solar` for the simulation and
save/load checks. `node scripts/test-camp-power.cjs` checks setup selection, live
circuit status, keyboard focus and desktop/mobile layout with a stub renderer;
it requires Playwright and Chromium (`PLAYWRIGHT_MODULE` and
`BROWSER_EXECUTABLE_PATH` can select existing installations). Set
`SOLAR_SCREENSHOT_DIR` to retain its layout captures.

The illustrated solar HUD uses the generated walnut/brass
workshop atlas in `assets/farm/ui/generated/camp-hud/`. The exact image prompt
is saved beside it in `PROMPT.md`. `assets/farm/ui/workshops.css` applies it to
live panels; text and meters remain native DOM controls.

The breeding table is a picture rendered in Blender by
`scripts/render-breeding-table.py`, in a wide and an upright version, with the
plants, bell and cloth as pieces of their own in `assets/farm/breeding/`.
`assets/farm/ui/bench.js` lays them out from the state the game sends. The same
script makes the model that stands in the greenhouse. The browser HUD test also
checks choosing, dragging, breeding, the waiting state and the phone layout.
