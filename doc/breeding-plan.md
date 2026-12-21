# Breeding, strains and plant looks

Status: design only. The lab in `src/farm/lab.rs` exists; everything marked **New** below is not built. Builds on [tower-expansion.md](tower-expansion.md) (lab, gear cards, tower) and [multiplayer.md](multiplayer.md).

## Goals

1. Crossing two strains can produce a **new strain** (A + B = C), not only a better line of the mother.
2. Every strain has a **rarity tier**, and a child's tier depends on its parents, so the rare ones take several generations.
3. The developer adds a strain, a recipe, a holiday strain or a rarity effect by **editing data files**, with no Rust change.
4. Rarity and specialty are **visible on the plant**: a glance at a bed tells you what is growing.
5. The rules are deterministic and server-ready, so the same lab can later run online. See [Online rules](#online-rules).

## What exists today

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

## Data files (New)

Two files under `assets/farm/data/`, loaded at startup. Strains are identified by a **text ID**, never an enum slot.

`strains.ron` (JSON works equally well):

```ron
(
  id: "twilight_dream",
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
(parents: ("coastal_mist", "dusk_bloom"), child: "twilight_dream", chance: 25)
```

Rules the loader enforces, with a clear error naming the line:

- Every recipe parent and child exists; a child is never a parent of itself.
- A recipe's child tier is no more than one above its higher parent, unless it is marked `mutation`.
- Every strain has a `look` and all three growth-stage models, or falls back to a tinted shared model.

**Holiday and themed strains.** `available` limits when a strain can be *produced*. Once discovered it stays in the player's index and can be replanted all year. An event is a data bundle: its strains, its recipes and its `look`, all enabled by a date window. A Halloween strain is three data lines and a look, with no code.

**Save change.** Save the discovered strain IDs, per-strain traits keyed by ID, and seed counts keyed by ID. The eight current IDs stay as they are, and a version number lets old saves migrate with nothing lost. Today most code indexes arrays by `Crop::COUNT`; moving to a registry is the main refactor and goes first.

## Plant looks: showing rarity and specialty (New)

Where a strain looks like something comes from `looks.ron`, one entry per strain, so a look can change without touching its model. A look combines up to five layers, from cheapest to most work. Pick as many as the strain deserves.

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

## Online rules

Design the lab so a server can own it later (see [multiplayer.md](multiplayer.md)):

- **Pure rules module.** Cross resolution, trait inheritance, tier lookup and pity live in one function with no Bevy types.
- **Deterministic randomness.** The roll seed is derived from stable inputs, so a result can be replayed and verified. The client never picks the outcome.
- **Idempotent actions.** "Start cross" and "Collect" carry an action ID and sequence number, so a retry or reconnect cannot duplicate seeds.
- **Ownership as data.** A strain record has an ID, parents, tier and discoverer. First-discoverer credit and server-wide discovery counts are possible later.
- **Pity and event windows run on server time** online, and on the farm day offline.

## Build order

1. **Strain registry.** Move the eight strains to `strains.ron` keyed by text ID; keep saves loading. No gameplay change; this is the risky step and it comes first.
2. **Tier as strain data.** Store tier per strain; keep traits as line quality.
3. **Recipes and strain index.** A + B = C, discovery message, the index tab in the backpack.
4. **Mutation and pity.**
5. **Looks, layers 1-3.** Tint, emissive and tier aura, then benchmark.
6. **Event strains.** Date windows and the first holiday set, to prove the data path.
7. **Looks, layers 4-5** and the workspace look preview.

## Open questions

- How many tiers? Six plus Event is a proposal: the five existing names plus a new Mythic.
- Should a wild specimen (for example Ember Marigold) be the *same* thing as a bred strain, with its own seeds and recipes, or stay a find that gives seeds of an existing strain? Merging them is the natural direction.
- Is a recipe child guaranteed after the first discovery, or always a chance?
- Do bred strains get their own models, or tinted variants first? Own models are the largest art cost.
- The eleven wild specimens already have models and rarity. Confirm these are the "upgrade plants" meant.
