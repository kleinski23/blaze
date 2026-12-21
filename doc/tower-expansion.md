# Breeding lab, gear cards and the tower

Planned. Nothing here is built yet.

## Order of work

1. **Breeding lab** (solo farm)
2. **Gear cards** (solo farm)
3. **Tower** on its own island (solo, then party)
4. **Tower in multiplayer** (server-owned runs and rewards)

Each step is playable on its own. 1 and 2 give the tower its entry ticket and its reason to come home.

## 1. Breeding lab

The detailed design, with strain data files, rarity tiers and plant looks, is in [breeding-plan.md](breeding-plan.md).

A building on the farm, placed like the nursery.

- **Cross:** two strains in, one seed lot out the next morning.
- **Traits:** each strain carries *yield*, *speed* and *potency*, graded I to V. A child takes each trait from either parent, with a small chance of one grade higher.
- **Rarity:** Common, Uncommon, Rare, Heirloom, from the sum of grades.
- **Extracts:** harvest plus materials becomes a tonic. Tonics are what the farmer carries into the tower (heal, shield, damage).

## 2. Gear cards

The equivalent of MMO refining and card slots.

- **Refine:** tools and weapons go +0 to +10. Each step costs coins and materials. Past +4 a failure spends the materials and drops one step at most. The item never breaks, and the odds are shown before confirming.
- **Cards:** a card adds one effect. Gear has 0 to 3 slots by tier. Three copies of a card merge into one stronger card.
- **Farm and tower cards:** farm cards (water reach, sell price) and tower cards (damage, ward) share the slots, so loadout is a choice.

## 3. The tower

An island reached by boat, with one tower in the middle.

- **Entry:** farming level 4, Iron tools, and one brewed tonic.
- **Run:** endless floors, turn the map each floor. Every floor monsters gain health and damage; every 10th floor is a boss.
- **Roguelike:** after each floor pick one of three boons that last for the run. Every 5th floor offers **leave with the loot** or **climb on**. Falling loses the loot not yet banked. Farm gear, cards and strains are never lost.
- **Art:** original tower, monsters and names.

## Rewards

The tower pays in things farming cannot, and feeds farming back.

| Source | Reward |
|---|---|
| Every floor | Refining materials |
| Every 5th floor | A card |
| Every 10th floor (boss) | A tower-only parent strain for the lab |
| First clear of a floor | One-time bonus, so depth beats repeating low floors |
| Every 25th floor | A decoration that shows the depth reached |

A weekly board ranks the highest floor. Its rewards are cosmetic.

## 4. Multiplayer

Follows [multiplayer.md](multiplayer.md): the server owns the run.

- Party of up to four; monsters scale with party size.
- Floor, monsters, boon offers, drops and refine rolls are decided on the server and granted once per run ID.
- Each player gets their own loot. No rolling against friends.
- A disconnected player can rejoin the run; banked loot is already theirs.
- Gear and cards earned solo must be validated or kept apart, because local saves can be edited.

## Before building the tower

- **Combat:** the farm has none. Check what the earlier Horde prototype can lend.
- **Coins:** the farm currently refills to 999,999, so coin costs for refining do not bite. Materials are the real limit.
