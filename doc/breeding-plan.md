# Breeding, strains and plant looks

Status: partly built; see [Built](#built). What is marked **New** below is the original design, and where the two differ the build is right. Builds on [tower-expansion.md](tower-expansion.md) (lab, gear cards, tower) and [multiplayer.md](multiplayer.md).

## Goals

1. Crossing two strains can produce a **new strain** (A + B = C), not only a better line of the mother.
2. Every strain has a **rarity tier**, and a child's tier depends on its parents, so the rare ones take several generations.
3. The developer adds a strain, a recipe, a holiday strain or a rarity effect by **editing data files**, with no Rust change.
4. Rarity and specialty are **visible on the plant**: a glance at a bed tells you what is growing.
5. The rules are deterministic and server-ready, so the same lab can later run online. See [Online rules](#online-rules).

## Built

Rules in `src/farm/lab.rs`, strains in `assets/farm/packs/base/strains.json` (`bred`: rarity and favoured parents).

- Two different strains, one seed each, and up to two of kelp (Speed), shell (Yield), egg (Potency), wildflowers (+2 seeds) and sea glass (+10% chance). One night, one cross at a time.
- Chance of a bred strain: 6%, or 25% for a pair that favours one, plus up to 12 for the parents' lines, plus 5 for each cross since the last one, up to 80%. It is shown on the button.
- A favoured pair gives its strain. Any other gives a surprise at most one tier above the better parent, sooner one not bred yet.
- Without one: 2 seeds of each parent, and the weaker line may gain. A line never gets worse.
- The result is fixed by day and parents, so reloading cannot change it.
- A favoured pair not yet found makes the bell glow in its rarity's colour.

## What existed before

- Eight strains, a Rust `Crop` enum and a `STRAINS` table in `src/farm.rs`. Saves store the enum's snake_case names (`radish`, `bean`, `tomato`, `tide_citrus`, `berry_hollow`, `pine_ridge`, `filipino`, `hang_krarok`). Those names must keep loading.
- A lab (`src/farm/lab.rs`): one seed of mother and donor, a craft minigame scored 0 to 100, one night, then 3 seeds of the **mother** and a chance of a better trait grade. Below 30 the pollen spoils.
- Per-strain traits **Yield, Speed, Potency**, each 0 to 4 (shown I to V). The lab's `Traits::rarity()` labels a line by trait total: Common 0-2, Uncommon 3-5, Rare 6-8, Heirloom 9-12.
- Plants render as `assets/farm/crops/<model>-<seedling|young|flowering>.glb` (`src/farm/planting.rs`). Effects hooks already present in `src/farm/effects.rs`: a four-pointed `spark` wink over ripe beds, per-strain `buds` petal colours, and a `Popping` pulse.
- **Wild finds** (`src/farm/wild.rs`): 19 varieties found growing in the world, each with a rarity from the shared `Rarity` enum in `src/farm/species.rs` (Common, Uncommon, Rare, Epic, Legendary), a plant count and a first-find bonus. Eight are one per strain and wear that strain's plant. **Eleven are specimens with a model of their own** in `assets/farm/wild/`; each still gives seeds of one of the eight strains. Saves count finds by position, so new varieties are added to the end only.
- There is **no** A + B = C. Crossing Blue Dream with Purple Haze still gives Blue Dream seeds.

## Two separate ideas: tier and traits

| Idea | Belongs to | Changes when | Example |
| --- | --- | --- | --- |
| **Tier** | The strain | You discover a new strain | Twilight Dream is Uncommon |
| **Traits** | Your line of that strain | You keep crossing | Your Twilight Dream is Yield III, Speed I, Potency IV |

Today rarity is derived from traits. **New:** rarity is a property of the strain, and traits measure how good your line of it is. A Common strain bred to max traits is still Common but a strong Common.

## Rarity tiers (New)

Every number here is a placeholder for the first playtest and lives in data, not code.

The first five names are the game's existing `Rarity` enum, shared with fish and wild finds, so one rarity language runs through the whole game. Mythic is new, and the old trait-based label "Heirloom" is retired.

| Tier | Colour | Typical source | Chance per cross |
| --- | --- | --- | --- |
| Common | Grey-green | Sold at the stand | n/a |
| Uncommon | Green | Cross of two Commons | 25% |
| Rare | Blue | Cross of two Uncommons | 10-15% |
| Epic | Purple | Cross of two Rares | 3-5% |
| Legendary | Gold | Mutation from two Epics | 0.5% |
| Mythic | Prismatic | Mutation from two Legendaries | 0.005%, with a pity counter |
| Event | Per event | A holiday or season window | Set per strain |

The wild specimens already fit this: Pale Laurel, Teal Lantern, Honey Crown and Lemon Grove are Rare; Ember Marigold, Orchid Dusk, Firecracker and Glacier are Epic; Royal Violet, Midnight Indigo and Ruby Thistle are Legendary. They can become the first bred-strain *looks* (see below) with little new art.

At 0.005% a player needs about 20,000 crosses on average, so Mythic needs a **pity counter**: each failed top-tier cross raises the next chance until one lands. In an online game the same low rate suits a server-wide jackpot, since many players share the odds.

## How a cross resolves (New)

1. **Spend** one seed of each parent, then the craft minigame sets a `score` (0-100). Below 30 the pollen spoils, as today.
2. **Wait** one farm night. Timers use the farm day, never the clock.
3. **Roll**, in this order, from a seed made of the cross ID, the day and the parents:
   1. **Recipe.** Look up (A, B) in the recipe table, in either order. A hit gives its child with `chance`, raised by the craft score and the parents' potency.
   2. **Mutation.** If no recipe hit, a small chance of an unlisted strain from the mutation pool one tier above the higher parent.
   3. **Improvement.** Otherwise the mother's seeds with a possible trait upgrade, as now.
4. **Collect** gives **3 seeds of the result**. The first time a strain is made it is added to the **strain index** and named in the message. Parents are not returned.
5. The child's traits start from either parent's trait per slot, with a chance of one grade better, as `child()` does today.

Seeds are how breeding pays out: a new strain is only real once you plant it and grow it. Keep a seed of it, because recipes use seeds as parents.

## Content packs (New)

Looks, strains and recipes are the game's core content, so they ship as **packs**. The base game is the pack `base`; a holiday event, a themed expansion or a paid DLC is another pack in the same format. Nothing in the engine knows which pack a strain came from.

```
assets/farm/packs/<pack_id>/
  pack.ron        id, name, version, schema, depends, entitlement, languages
  strains.ron     strains this pack adds
  recipes.ron     recipes this pack adds
  looks.ron       looks this pack adds or overrides
  models/         <model>-<seedling|young|flowering>.glb
  icons/          item and index icons
  text/en.ron     display names and descriptions, by key
```

Rules that keep this safe to extend:

- **Namespaced IDs.** Every ID is `pack:name`, such as `base:twilight_dream` or `winter25:frost_crown`. Two packs can never collide. The eight starter strains keep their old save names through an alias table.
- **Load order never matters.** Nothing is stored by position. Saves hold IDs, so adding, removing or reordering packs cannot shift anyone's data.
- **Schema versions.** Each file declares a `schema` number. A newer game reads older packs, and a pack from a newer game that the client cannot read is skipped with a warning, not a crash.
- **Dependencies.** A pack may require another (a DLC that extends `base`, or another DLC). A missing dependency disables only that pack.
- **Entitlement.** A pack names the entitlement that unlocks it. Free packs have none. Payment and distribution are out of scope here, and the pack boundary is where a store check would plug in later.
- **Missing packs keep their data.** If a save holds a strain from a pack the player no longer has, the entry stays in the save as a locked placeholder. It is never deleted, and it returns when the pack does.
- **Overrides.** A pack may restyle an existing look (a winter reskin of `base` strains) by naming it in `overrides`, applied only while the pack is on.

## Looks: an open system (New)

A look is data that says what a plant gets. The set of effect kinds is **open**: the engine has a registry of effect kinds, and a look lists the kinds it wants with their parameters. Adding a new kind of effect is one Rust handler registered under a name. Every existing look keeps working, and a look that names a kind the client does not know is ignored with a warning, so a newer pack never breaks an older client.

```ron
"twilight": (
  extends: "base:tier_epic",              // inherit a tier's defaults, then change them
  applies_to: Strain,                      // Strain, Specimen, Tree, Flower, Item, ...
  stages: [Flowering],                     // which growth stages get the effects
  when: (night: true, weather: Any, season: Any),
  effects: [
    ("tint",     (slot: "leaf", color: "3a2f6b")),
    ("emissive", (slot: "bud",  color: "b48cff", pulse: 0.6)),
    ("flecks",   (kind: "firefly", rate: 2.0)),
  ],
  quality: (low: ["tint"], medium: ["tint", "emissive"], high: "all"),
  cost: 2,                                 // budget points, see below
)
```

What makes it expandable:

- **`applies_to`.** Looks are not only for strains. The same system dresses wild specimens, trees, flowers, harvested buds, joints and inventory icons, so a future plant type needs no new system, only a new `applies_to` value.
- **`extends`.** A look inherits from another, usually the tier default, and overrides only what differs. A holiday pack can restyle every Epic by overriding one tier look.
- **`when` conditions.** Effects can depend on night, weather, season or a calendar date. The condition list is itself open and uses the same registry idea.
- **`stages`.** An aura belongs on the flowering stage, not on a seedling.
- **Quality levels.** Each look says which effects survive on low and medium settings, so phones and the web build stay playable. Settings also offer **Reduced effects** and **Reduce flashing** switches.
- **Budget.** Each effect has a cost. The engine keeps a per-frame budget (active flecks, glowing materials) and drops the lowest-cost effects first when it is exceeded. A DLC cannot sink the frame rate.
- **Effect kinds shipped first:** `tint`, `emissive`, `aura`, `flecks`, `sparkle`. Likely later: `sway` (wind response), `trail`, `sound`, `shader` (a named material from `assets/shaders`), `swap_model`.


Each pack carries these files (the base game's are in `assets/farm/packs/base/`), loaded at startup. Strains are identified by a **text ID**, never an enum slot.

`strains.ron` (JSON works equally well):

```ron
(
  id: "base:twilight_dream",
  name: "Twilight Dream",
  tier: Uncommon,
  days: 2,
  bunch: (2, 3),
  perk: WiderView,
  look: "twilight",          // key into looks.ron
  available: Always,          // or Window(start: "12-01", end: "12-31")
  hidden: false,              // true: not shown in the index until discovered
)
```

`recipes.ron`:

```ron
(parents: ("base:blue_dream", "base:purple_haze"), child: "base:twilight_dream", chance: 25)
```

Rules the loader enforces, with a clear error naming the line:

- Every recipe parent and child exists; a child is never a parent of itself.
- A recipe's child tier is no more than one above its higher parent, unless it is marked `mutation`.
- Every strain has a `look` and all three growth-stage models, or falls back to a tinted shared model.

**Holiday and themed strains** are packs with an `available` window. `available` limits when a strain can be *produced*. Once discovered it stays in the player's index and can be replanted all year. An event is a data bundle: its strains, its recipes and its `look`, all enabled by a date window. A Halloween strain is three data lines and a look, with no code.

**Save change.** Save the discovered strain IDs, per-strain traits keyed by ID, and seed counts keyed by ID. The eight current IDs stay as they are, and a version number lets old saves migrate with nothing lost. Today most code indexes arrays by `Crop::COUNT`; moving to a registry is the main refactor and goes first.

## Plant looks: showing rarity and specialty (New)

How a strain looks comes from `looks.ron`, one entry per look, so a look can change without touching its model. See [Looks: an open system](#looks-an-open-system-new) for the format. A look combines up to five layers, from cheapest to most work. Pick as many as the strain deserves.

| Layer | What it does | Needs new art? |
| --- | --- | --- |
| 1. **Tint** | Recolours the leaf or bud material of a shared model | No |
| 2. **Emissive** | Makes buds or leaf veins glow, optionally pulsing or only at night | No |
| 3. **Tier aura** | A ground ring and a rising sparkle in the tier colour, from the existing `spark` and `Flecks` | No |
| 4. **Ambient flecks** | Fireflies, snow, petals, embers or bats drifting around the plant | No |
| 5. **Own model** | A distinct `<model>-<stage>.glb` | Yes |

Example:

```ron
"twilight": (
  tint: ("leaf", "3a2f6b"),
  emissive: ("bud", "b48cff", pulse: 0.6, night_only: true),
  flecks: ("firefly", rate: 2.0),
)
```

**Tier decides the default effects**, so the player learns the language: Common has none, Uncommon a faint tint, Rare a blue pulse, Epic a purple aura with sparkle, Legendary a gold aura and rising motes, Mythic a slow prismatic shimmer. A strain can add its own on top.

**Cost control.** Effects must be batched: one shared material per tint, one shared mesh for each fleck type, and a cap on active flecks per frame. Run [farm-performance.md](farm-performance.md) before and after, because frame time is already above target in the overview.

### Editing the models

Plant models come from two scripts, run from the repository root:

```bash
blender -b --factory-startup --python-exit-code 1 -P scripts/model-crops.py
```

- `scripts/model-crops.py` builds seedling and young stages and thins the flowering Tripo models. Leaf colours are the `LEAF` table at the top of the file. `filipino` and `hang-krarok` flowering stages come from `scripts/model-cannabis.py`.
- To **restyle** an existing plant, change its `LEAF` entry or its `look`. To make a **variant** of one, copy its row and set a new tint, which gives a new strain with no new model.
- To add a **new plant model**, shrink a Tripo export with `blender -b -P scripts/reduce-tripo.py -- <in.glb> <out.glb> 6000 1024`, then add its three stage files named `<model>-<stage>.glb` under `assets/farm/crops/`.
- A **look preview** in the workspace Library, listing every strain with its tier and effects side by side, would make this much faster. It is a worthwhile early tool.

## Gaps and risks found in the current code

Checked against the repository. Each needs a decision or work before the feature is safe to ship.

1. **The wild-finds save breaks when a variety is added.** `every_variety` in `src/farm/wild.rs` accepts a stored list of length 8 or exactly the current `COUNT` and rejects anything else. Adding a 20th variety makes every existing 19-entry save fail to load. The "only add to the end" comment is not enough; finds must be stored by ID.
2. **The rarity scale is shared with fish, and adding Mythic would crash it.** `Rarity::odds()` in `src/farm/species.rs` indexes a fixed array of five. A sixth variant indexes out of range for fish. Either extend `odds()` and the fishing code (`angler.rs`) in the same change, or give strains their own tier type that maps to `Rarity`.
3. **Strain lists are hard-coded in many places.** `Crop::` appears about 150 times (149 by count), and `Crop::COUNT` sizes arrays in 42 places across the farm, market, save, effects, drying, high and wild modules. The registry change is large and touches saves, which is why it comes first and ships with no gameplay change.
4. **The web HUD is separate.** `web/index.html` has eight fixed seed buttons with their own hotkeys (4-9, 0, -) and eight buy buttons. Many strains need a scrolling seed list and a picker, and the lab's cycle button (`after()`) must become a picker of owned seeds. The hotbar and stand need the same.
5. **Smoking perks are tied to the enum.** `high.rs` gives each strain a perk by `Crop`. The `perk` field in the data file replaces it.
6. **Traits belong to the strain, not the seed.** Today `lab.lines[crop]` stores one trait set per strain and seeds are plain counts. A player cannot hold two different Blue Dream lines, and nothing can be traded. For trading and for online play, traits should travel with a **seed lot**. This is the largest design decision here.
7. **Rolls are predictable.** `child()` hashes the day and parent indices, all public. A modified client could compute outcomes ahead and start a cross only on a good day, and two labs with the same parents on the same day give identical results. Online, the roll needs a server-side secret salt and a per-cross counter. Offline, add the cross counter so repeated crosses differ.
8. **Hashing must be stable.** Hashing text IDs with Rust's default hasher is not stable between versions or platforms. Use a fixed function (FNV-1a or similar) so a save's rolls reproduce everywhere.
9. **Items need icons.** Every strain needs an inventory icon and a harvested-flower look. Icons come from hand-cut atlases (`scripts/slice-generated-item-atlases.py`), which does not scale. Generate a default icon from the look's tint and tier colour, and let artists override it.
10. **Colour alone cannot carry rarity.** Players with colour blindness need a shape or label too. Each tier gets a distinct icon shape and a text label.
11. **Flashing effects.** Pulses and prismatic shimmer need a rate cap (three flashes per second at most) and the Reduce flashing setting.
12. **Reachability.** A bad recipe set can leave a strain impossible to make, or create loops. A build-time check (`cargo test`) must prove every non-starter strain has at least one route from the starters, every ID resolves, and every tier is reachable.
13. **Economy.** Potency adds coins per plant sold, and rare strains plus traits may break shop prices. Set a sell-price curve per tier in data and test the best case against farming income before launch.
14. **Download size.** Every strain is three models. DLC packs must load on demand so the browser build does not grow for players who do not have them.
15. **Models without art.** A recipe whose child has no models would show nothing. The loader falls back to a tinted shared model, which is also the quick way to prototype a strain.
16. **Localisation.** Names and descriptions are text keys in the pack, not strings in code.


Design the lab so a server can own it later (see [multiplayer.md](multiplayer.md)):

- **Pure rules module.** Cross resolution, trait inheritance, tier lookup and pity live in one function with no Bevy types.
- **Deterministic randomness.** The roll seed is derived from stable inputs, so a result can be replayed and verified. The client never picks the outcome.
- **Idempotent actions.** "Start cross" and "Collect" carry an action ID and sequence number, so a retry or reconnect cannot duplicate seeds.
- **Ownership as data.** A strain record has an ID, parents, tier and discoverer. First-discoverer credit and server-wide discovery counts are possible later.
- **Pity and event windows run on server time** online, and on the farm day offline.

## Build order

1. **Strain registry and IDs.** Move the eight strains to data keyed by text ID, and keep every old save loading. No gameplay change. This is the risky step and it comes first, with save-migration tests built from real old saves. Split in two:
   - **1a. Done.** `assets/farm/packs/base/strains.json` holds the eight strains (ID, legacy name, name, model, days, bunch, seed price, perk), read and validated by `src/farm/strain.rs`. IDs are `base:blue_dream`, `base:acapulco_gold`, `base:purple_haze`, `base:sour_diesel`, `base:strawberry_cough`, `base:og_kush`, `base:cedar_haze` and `base:hang_krarok`. Saves (now version 25) write every per-strain table, the wild finds, the lab's lines and each bed's crop **by ID**; the old lists and the old names (`radish`, `bean`, ...) still read, a save from a build with more strains skips what it lacks, and a real version-23 save is kept as a test fixture. Risk 1 is fixed. Wild varieties have permanent IDs too.
   - **1b. To do.** The code still names the eight strains through the `Crop` enum and sizes arrays with `Crop::COUNT` (risk 3), so adding a ninth strain still needs code. 1b replaces them with a registry handle and growable tables, and moves the web HUD's eight seed buttons, the hotbar keys, the icon atlas order and the effect colours to data.
2. **Packs.** Namespaced IDs, manifest, schema versions, the `base` pack, the loader's validation and the reachability test (risk 12).
3. **Tier as strain data,** with the `Rarity` decision from risk 2.
4. **Recipes, strain index and the lab picker UI** (risk 4), with the cross counter and stable hash (risks 7 and 8).
5. **Mutation and pity.**
6. **Looks engine:** the effect registry and layers `tint`, `emissive`, `aura`, with quality levels, budget and the accessibility settings (risks 10 and 11). Benchmark.
7. **Seed lots** with traits attached (risk 6), once the design is chosen.
8. **First event pack,** to prove the pack path end to end, followed by flecks, own models and the workspace look preview.

## Open questions

- How many tiers? Six plus Event is a proposal: the five existing names plus a new Mythic.
- Should a wild specimen (for example Ember Marigold) be the *same* thing as a bred strain, with its own seeds and recipes, or stay a find that gives seeds of an existing strain? Merging them is the natural direction.
- Is a recipe child guaranteed after the first discovery, or always a chance?
- Do bred strains get their own models, or tinted variants first? Own models are the largest art cost.
- The eleven wild specimens already have models and rarity. Confirm these are the "upgrade plants" meant.
