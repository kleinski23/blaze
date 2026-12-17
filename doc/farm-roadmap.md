# Farming simulator roadmap

BevyHorde is moving to an original 3D farming sim for Windows and browsers. The first setting is a small orchard homestead with a farmhouse, a kitchen garden, and a path to the farm gate. [Coral Island’s official trailer](https://www.youtube.com/watch?v=JAMq-0or9pE) is a visual reference for daylight, foliage, and the angled view of a working farm.

## 1. Playable farm plot · Complete

- Add one 3 × 3 garden beside the farmhouse. Use the existing Bevy character movement, camera, and meter-based grid.
- Give the farmer a hoe, seed pouch, and watering can. Highlight the reachable tile. Allow the player to till soil, sow radishes, water planted tiles, and harvest mature crops.
- Let the player end the day at the farmhouse. Watered crops advance one growth stage overnight and soil dries for the next morning. Harvested radishes go into a basket.
- The built slice includes radishes, beans, and tomatoes, plus apple and pear trees. Fish for perch at the east dock or from the sailboat. Board, sail with the movement keys, and return to the dock to moor.
- Verified all three crop harvests across day progression in Chrome, including orchard picking, fishing, sailing, and mooring.

## 2. Farm art benchmark

**Complete.**

- The farmer uses a folded-sleeve linen shirt, stitched canvas vest, indigo trousers, boots, and a woven field hat on the existing locomotion rig.
- The farmhouse has packed plaster and cedar textures, individual roof tiles, and a stone arch around its boarded door. Apple and pear trees use distinct branching and canopy silhouettes.
- Reviewed the scene at gameplay zoom and replayed planting, overnight growth, harvesting, fishing, sailing, and mooring in Chrome. The Windows build passed.

## 3. Farm persistence and progression

- Save and reload is complete. Autosave preserves the day, all nine beds, daily fruit picks, and basket. Verified a Chrome refresh followed by continued crop growth and harvest.
- The farm stand sells the basket and stocks radish, bean, and tomato seeds. Coins and seeds autosave with the farm. Older saves receive the starter wallet and seed pouch without losing their crops or basket. Verified the buy, grow, harvest, sell, and refresh loop in Chrome.
- The chicken coop holds up to three hens. Buy and feed them at the coop, collect eggs the next day, and sell eggs at the farm stand. Ownership, feeding, nest eggs, and basket eggs autosave.
- Revisit town content and co-op after the first livestock loop.

## 4. Water activities

- The shoreline expansion is complete. Sail to Reed Inlet for perch, Lantern Shoal for mackerel, and Oyster Rocks for snapper. The route panel shows bearings and distance to each spot and back to the farm dock. Catches and charted spots autosave.
- The larger sailboat anchors at Lantern Shoal for shallow-water diving. Swim through Lantern Reef for a fan shell, sea glass, and a sand dollar. Follow the ladder bearing to climb aboard and sail back to the farm. Reef finds autosave with the basket.
