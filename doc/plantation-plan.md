# Plantation plan

Status: design only, nothing implemented. Builds on the existing farm in [farm-roadmap.md](farm-roadmap.md); art direction stays in [art-style.md](art-style.md).

## Goal

Turn the farm into a working outdoor plantation the player upgrades plot by plot, then moves indoors: field, hoop tunnels, greenhouse, indoor grow, lab. Every upgrade must be visible in the 3D scene.

## References

All in `art-reference/plantation/`.

| File | Shows | Use for |
|---|---|---|
| [1.webp](art-reference/plantation/1.webp) | Aerial: black ground fabric, round-canopy rows, dirt road, red pickup with trailer, pickers, bins | Field layout, fabric tile, haul loop, workers |
| [2.webp](art-reference/plantation/2.webp) | Ground level: concrete paths, drip lines, plot signs, sensor station, researcher | Plot signs, drip lines, sensor post, lab tone |
| [3.webp](art-reference/plantation/3.webp) | Aerial: row of white tunnels beside the field, forest edge, black fence | Greenhouse segments, site fencing |
| [4.webp](art-reference/plantation/4.webp) | White hoop frames over rows, bagged covers, metal-roof shed | Hoop tunnel (cover on/off), seasonal covers |
| [5.webp](art-reference/plantation/5.webp) | Dense rows with trellis netting, workers between rows | Trellis, tall-plant rows, picker animation |
| [6.webp](art-reference/plantation/6.webp) | White plastic mulch strips, cages, bare cracked soil | Mulch tile, cages, dry-soil look |

## Plot upgrade slots

Each plot is one grid cell with five slots. A slot holds one level at a time.

| Slot | Levels | Effect |
|---|---|---|
| Ground | Bare soil, black fabric, white mulch | Weeds, moisture held, yield |
| Water | Hand-water, hose, drip line, timer and sensor | Removes the daily water chore |
| Support | None, cage, trellis netting | Fewer broken branches, taller plants, more yield |
| Cover | Open, bug netting, hoop tunnel, greenhouse | Pests, rain, wind; extends the season |
| Monitoring | None, plot sign, sensor station | Shows plot stats, fewer surprises |

Costs, yields and numbers are TBD; tune in the first playtest.

## Progression ladder

1. **Outdoor field:** dirt road, fabric, drip lines, trellis.
2. **Hoop tunnels:** plastic over rows.
3. **Greenhouse row:** white tunnels.
4. **Indoor grow:** lights, HVAC, CO2 control.
5. **Lab:** clones, genetics, sensors, automation.

Outdoor stays after going indoor: cheap bulk. Indoor is premium and controlled.

## Systems

- **Season clock:** outdoor plants grow only in season; hoops and greenhouses extend it. This is the reason to go indoor.
- **Threats:** pests, mold from rain, heat, wind, theft. Each upgrade answers one threat.
- **Workers:** hire pickers, then give them the truck and trailer for a plot-to-shed haul loop along the dirt road.
- **Harvest chain:** cut, dry, trim, cure, sell. Drying room and packing shed are the first indoor spaces.
- **Quality tiers:** plot setup sets quality, quality sets price.
- **Genetics:** strains with traits (heat-resistant, fast, high-yield). Gives indoor and lab a purpose.
- **Land:** buy adjacent parcels with different soil and water access.

## Milestones

1. **Plot grid:** upgrade slots on a plot, Ground and Water levels, visible change per level.
2. **Support and cover:** cages, trellis, bug netting, hoop tunnel with cover on/off.
3. **Season and threats:** season clock, pests and weather tied to upgrades.
4. **Workers and haul:** pickers, truck and trailer loop, drying and packing shed.
5. **Greenhouse:** first enclosed space, season extension.
6. **Indoor and lab:** lights, climate, genetics.

Done for each milestone: playable in Windows and Chrome builds, upgrades visibly change the scene, existing farm loop still works.

## Assets needed

Modular, one style, per [art-style.md](art-style.md). Generate with the workspace Tripo (images free, models 25 credits each; see memory note on the Tripo workflow). Reuse before generating.

- Ground: fabric tile, white mulch strip
- Water: drip line, hose, timer box
- Support: plant cage, trellis netting section
- Cover: bug netting, hoop frame, plastic cover (on and off), greenhouse segment
- Monitoring: plot sign, sensor post
- Site: dirt road tile, black fence, metal-roof shed
- Vehicles: pickup truck, flatbed trailer
- Plants: several growth stages, round-canopy and tall trellised variants
- Characters: picker variant, researcher variant on the existing rig

## Decisions

- **Crop:** the plantation is a cannabis plantation in the game; the farm game is about growing it. Plants are the main crop, not an add-on to the orchard crops. The orchard, garden and fishing stay as side activities.
- **Players:** this plan covers farm progression only. Co-op is parked; ideas are in [coop-ideas-parked.md](coop-ideas-parked.md).
- **Attention meter:** dropped. No raid or heat system.
- **Location (default, not yet confirmed):** the plantation sits beyond the orchard, reached by a dirt road from the farm gate, like the road in reference 1. The dock stays on the water side, far from the field. Confirm against [world-space.md](world-space.md) when placing it.

## Open questions

- Plantation location: confirm the default above.
- Strain system: how many strains at launch, and how traits combine.

## HUD notes

Follow the approved HUD look (see `ui-reference.webp`): small HUDs, no action buttons, walnut frame for cards. Plot upgrades are picked from a card, not text buttons.
