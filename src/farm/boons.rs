//! What the farm's structures do for the beds around them.

use std::collections::HashSet;

use super::*;

/// Soaks tilled beds each morning.
pub(super) const WATER: u8 = 1;
/// Halves what a night takes out of the soil.
pub(super) const DAMP: u8 = 2;
/// One more plant when the crop ripens.
pub(super) const YIELD: u8 = 4;
/// Two extra coins a plant.
pub(super) const PREMIUM: u8 = 8;
/// Shelters the bed from the breeze.
pub(super) const SHELTER: u8 = 16;

/// The family and tier of a piece that comes in three, such as `tide-2`.
pub(super) fn tiered(key: &str) -> Option<(&str, u8)> {
    let (family, tier) = key.rsplit_once('-')?;
    let tier = tier.parse().ok().filter(|tier| (1..=3).contains(tier))?;
    Some((family, tier))
}

/// A machine or hall does more, or reaches further, with every tier.
fn of_tier(family: &str, tier: u8) -> Option<(u8, u8, &'static str)> {
    let at = usize::from(tier - 1);
    Some(match family {
        "water" => [
            (WATER, 2, "Waters beds within 2 tiles each morning."),
            (WATER, 3, "Waters beds within 3 tiles each morning."),
            (WATER, 4, "Waters beds within 4 tiles each morning."),
        ][at],
        "tide" => [
            (WATER, 3, "Waters beds within 3 tiles each morning."),
            (WATER, 5, "Waters beds within 5 tiles each morning."),
            (WATER, 7, "Waters beds within 7 tiles each morning."),
        ][at],
        "mill" => [
            (WATER, 4, "Waters beds within 4 tiles each morning."),
            (WATER, 6, "Waters beds within 6 tiles each morning."),
            (WATER, 8, "Waters beds within 8 tiles each morning."),
        ][at],
        "lumen" | "press" => [
            (PREMIUM, 2, "Crops within 2 tiles sell for more."),
            (PREMIUM, 3, "Crops within 3 tiles sell for more."),
            (PREMIUM, 4, "Crops within 4 tiles sell for more."),
        ][at],
        "draft" => [
            (YIELD, 2, "Crops within 2 tiles ripen with one more plant."),
            (YIELD, 3, "Crops within 3 tiles ripen with one more plant."),
            (YIELD, 4, "Crops within 4 tiles ripen with one more plant."),
        ][at],
        // Panels and banks look after no bed themselves: they carry power.
        "array" => [
            (0, 3, "180 W array. Connect a controller and battery bank."),
            (0, 4, "360 W array. Connect a controller and battery bank."),
            (0, 6, "720 W array. Connect a controller and battery bank."),
        ][at],
        "bank" => [
            (0, 2, "600 Wh bank, with 2-tile cable coverage."),
            (0, 4, "1200 Wh bank, with 4-tile cable coverage."),
            (0, 6, "2400 Wh bank, with 6-tile cable coverage."),
        ][at],
        "sunpump" => [
            (WATER, 3, "Waters beds within 3 tiles each morning."),
            (WATER, 5, "Waters beds within 5 tiles each morning."),
            (WATER, 7, "Waters beds within 7 tiles each morning."),
        ][at],
        "sundryer" => [
            (PREMIUM, 3, "Crops within 3 tiles sell for more."),
            (PREMIUM, 4, "Crops within 4 tiles sell for more."),
            (PREMIUM, 5, "Crops within 5 tiles sell for more."),
        ][at],
        "house" => [
            (DAMP, 2, "Beds within 2 tiles dry half as fast."),
            (
                DAMP | SHELTER,
                3,
                "Beds within 3 tiles stay damp and sheltered.",
            ),
            (
                DAMP | SHELTER | YIELD,
                3,
                "Beds within 3 tiles stay damp and yield more.",
            ),
        ][at],
        "atrium" => [
            (YIELD, 2, "Crops within 2 tiles ripen with one more plant."),
            (
                YIELD | DAMP,
                3,
                "Beds within 3 tiles stay damp and yield more.",
            ),
            (
                YIELD | DAMP | PREMIUM,
                4,
                "Beds within 4 tiles stay damp, yield and sell more.",
            ),
        ][at],
        "cloister" => [
            (
                SHELTER | DAMP,
                2,
                "Beds within 2 tiles stay damp and sheltered.",
            ),
            (
                SHELTER | DAMP,
                3,
                "Beds within 3 tiles stay damp and sheltered.",
            ),
            (
                SHELTER | DAMP,
                4,
                "Beds within 4 tiles stay damp and sheltered.",
            ),
        ][at],
        _ => return None,
    })
}

/// What a structure of the yard does, how many tiles from itself, and how to say so.
pub(super) fn of(key: &str) -> Option<(u8, u8, &'static str)> {
    if let Some((family, tier)) = tiered(key) {
        return of_tier(family, tier);
    }
    Some(match key {
        "rain-barrel" | "water-trough" => (WATER, 3, "Waters beds within 3 tiles each morning."),
        "windmill" => (WATER, 6, "Waters beds within 6 tiles each morning."),
        "hay-bales" | "cold-frame" | "wheelbarrow" => {
            (DAMP, 3, "Beds within 3 tiles dry half as fast.")
        }
        "beehive" | "compost-bin" | "pumpkin-patch" | "tool-rack" => {
            (YIELD, 3, "Crops within 3 tiles ripen with one more plant.")
        }
        "scarecrow" | "birdhouse" | "milk-churns" | "farm-cart" | "firewood-stack" => {
            (PREMIUM, 3, "Crops within 3 tiles sell for more.")
        }
        _ => return None,
    })
}

/// How much further a lamp, pump or fan reaches on solar power.
const BOOST: u8 = 2;

/// Every tile within `reach` steps of `cells`.
pub(super) fn around(cells: Vec<IVec2>, reach: u8) -> HashSet<IVec2> {
    let mut seen: HashSet<IVec2> = cells.iter().copied().collect();
    let mut edge = cells;
    for _ in 0..reach {
        edge = edge
            .into_iter()
            .flat_map(|cell| grid::around(cell).into_iter())
            .filter(|cell| seen.insert(*cell))
            .collect();
    }
    seen
}

/// Physical leads only bridge neighbouring edges, never diagonal corners.
pub(super) fn touching(a: yard::Piece, b: yard::Piece) -> bool {
    a.cells().any(|left| {
        b.cells().any(|right| {
            let delta = (left - right).abs();
            delta.x + delta.y == 1
        })
    })
}

impl Farm {
    /// A small off-grid kit: panel -> controller -> battery. Leads auto-connect
    /// between side-adjacent footprints; the bank's range is the load cable budget.
    /// Banks store energy, so they never act as wireless repeaters.
    pub(super) fn solar_cells(&self) -> HashSet<IVec2> {
        let mut assigned = std::collections::HashMap::new();
        for circuit in self.solar_circuits() {
            let online = circuit
                .banks
                .iter()
                .any(|bank| self.solar_live.online.contains(&bank.power_id));
            for cell in circuit.coverage {
                assigned.entry(cell).or_insert(online);
            }
        }
        assigned
            .into_iter()
            .filter_map(|(cell, online)| online.then_some(cell))
            .collect()
    }

    pub(super) fn solar_status(&self) -> &'static str {
        let circuits = self.solar_circuits();
        if circuits.iter().any(|c| !c.panels.is_empty()) {
            "Solar connected: batteries charge in daylight and supply lights and machines. New banks start empty."
        } else if circuits.iter().any(|c| {
            c.banks
                .iter()
                .any(|b| self.solar_live.online.contains(&b.power_id))
        }) {
            "Battery supply only: reconnect an array to recharge."
        } else if !self
            .yard
            .pieces()
            .any(|p| matches!(tiered(p.item.entry().key), Some(("array", _))))
        {
            "1/3: Buy and place a solar array. Torches work without electricity."
        } else if !self.yard.pieces().any(|controller| {
            controller.item.entry().key == "solar-controller"
                && self.yard.pieces().any(|panel| {
                    matches!(tiered(panel.item.entry().key), Some(("array", _)))
                        && touching(panel, controller)
                })
        }) {
            "2/3: Place a charge controller directly beside the array. Edges must touch."
        } else {
            "3/3: Place a battery bank directly beside that controller, then put loads within the bank's range."
        }
    }

    /// The benefits each bed has, from what stands around it. They do not stack.
    pub(super) fn boons(&self) -> Vec<u8> {
        let mut boons = vec![0; super::bed_count()];
        let mut spread = |cells: Vec<IVec2>, reach: u8, boon: u8| {
            for bed in around(cells, reach).into_iter().filter_map(bed_at) {
                boons[bed] |= boon;
            }
        };
        let circuits = self.solar_circuits();
        let supplied = |cells: &[IVec2]| {
            circuits
                .iter()
                .find(|c| cells.iter().any(|cell| c.coverage.contains(cell)))
                .is_some_and(|c| {
                    c.banks
                        .iter()
                        .any(|b| self.solar_live.online.contains(&b.power_id))
                })
        };
        for piece in self.yard.pieces() {
            let key = piece.item.entry().key;
            let Some((boon, mut reach, _)) = of(key) else {
                continue;
            };
            let cells: Vec<IVec2> = piece.cells().collect();
            if matches!(tiered(key), Some(("sunpump" | "sundryer", _))) && !supplied(&cells) {
                continue;
            }
            if matches!(tiered(key), Some(("lumen" | "tide" | "draft", _))) && supplied(&cells) {
                reach += BOOST;
            }
            spread(cells, reach, boon);
        }
        for (bed, plot) in self.plots.iter().enumerate() {
            match plot.fixture {
                Some(build::Kit::Fence) => spread(vec![plot_cell(bed)], 1, SHELTER),
                Some(build::Kit::Lantern) => spread(vec![plot_cell(bed)], 1, PREMIUM),
                _ => (),
            }
        }
        for plot in 0..plots::COUNT {
            let gives = [DAMP, WATER, YIELD]
                .into_iter()
                .take(self.tiers.get(plot).into());
            let gives = gives.fold(0, |all, boon| all | boon);
            for bed in plots::beds(plot) {
                boons[bed] |= gives;
            }
        }
        boons
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_structure_looks_after_the_beds_within_reach() {
        let mut farm = Farm::default();
        farm.plots[0].fixture = Some(build::Kit::Lantern);
        let boons = farm.boons();
        let near = neighbours(0).next().unwrap();
        assert_eq!(boons[near] & PREMIUM, PREMIUM);
        assert_eq!(boons[BEDS - 1], 0);
    }

    #[test]
    fn solar_power_spreads_through_banks_and_lights_the_leds() {
        let item = |key: &str| {
            (0..)
                .map_while(yard::Item::at)
                .find(|item| item.entry().key == key)
                .unwrap()
        };
        let mut farm = Farm::default();
        farm.yard = yard::Yard::default();
        let bed = plot_cell(0);
        let led = 0;
        assert!(!farm.powered(led));
        let far = bed + IVec2::X * 5;
        farm.yard.add(yard::Piece::new(item("array-1"), far, 0));
        assert!(!farm.powered(led), "panels need a controller and storage");
        farm.yard
            .add(yard::Piece::new(item("bank-3"), far - IVec2::X * 2, 2));
        assert!(
            !farm.powered(led),
            "a battery cannot relay power on its own"
        );
        farm.yard.add(yard::Piece::new(
            item("solar-controller"),
            far - IVec2::X,
            0,
        ));
        farm.advance_solar(1.0, 1.0, false);
        assert!(farm.powered(led), "a charged complete kit supplies the LED");
        let saved = serde_json::to_string(&farm.yard).unwrap();
        farm.yard = serde_json::from_str(&saved).unwrap();
        assert!(farm.powered(led), "connections survive saving and loading");
        let controller = farm
            .yard
            .pieces()
            .find(|p| p.item.entry().key == "solar-controller")
            .unwrap();
        farm.yard.remove(controller);
        assert!(
            !farm.powered(led),
            "removing the controller disconnects loads"
        );
    }

    #[test]
    fn solar_setup_requires_edges_and_reports_each_step() {
        let mut farm = Farm::default();
        farm.yard = yard::Yard::default();
        let piece = |key, cell| {
            let item = (0..)
                .map_while(yard::Item::at)
                .find(|p| p.entry().key == key)
                .unwrap();
            yard::Piece::new(item, cell, 0)
        };
        let start = IVec2::new(-30, -30);
        assert!(farm.solar_status().starts_with("1/3"));
        farm.yard.add(piece("array-1", start));
        assert!(farm.solar_status().starts_with("2/3"));
        let diagonal = piece("solar-controller", start + IVec2::ONE);
        farm.yard.add(diagonal);
        assert!(farm.solar_status().starts_with("2/3"));
        farm.yard.remove(diagonal);
        farm.yard.add(piece("solar-controller", start + IVec2::X));
        assert!(farm.solar_status().starts_with("3/3"));
        farm.yard.add(piece("bank-1", start + IVec2::X * 2));
        assert!(farm.solar_status().starts_with("Solar connected"));
        farm.advance_solar(1.0, 1.0, false);
        let power = farm.solar_cells();
        assert!(power.contains(&(start + IVec2::X * 4)));
        assert!(!power.contains(&(start + IVec2::X * 5)));
        farm.yard.add(piece("bank-1", start + IVec2::X * 4));
        assert!(
            !farm.solar_cells().contains(&(start + IVec2::X * 5)),
            "banks never extend power by relaying"
        );
    }

    #[test]
    fn solar_equipment_needs_a_supply_and_bank_tier_limits_coverage() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Farm::default());
        {
            let mut farm = app.world_mut().resource_mut::<Farm>();
            farm.yard = yard::Yard::default();
            let piece = |key, cell| {
                let item = (0..)
                    .map_while(yard::Item::at)
                    .find(|p| p.entry().key == key)
                    .unwrap();
                yard::Piece::new(item, cell, 0)
            };
            let start = plot_cell(0);
            farm.yard.add(piece("sunpump-1", start));
            assert_eq!(farm.boons()[0] & WATER, 0);
            farm.yard.add(piece("array-1", start - IVec2::X * 4));
            farm.yard
                .add(piece("solar-controller", start - IVec2::X * 3));
            farm.yard.add(piece("bank-3", start - IVec2::X * 2));
            farm.advance_solar(1.0, 1.0, false);
            assert_eq!(farm.boons()[0] & WATER, WATER);
            assert!(
                !farm.solar_cells().contains(&(start + IVec2::X * 6)),
                "the bank tier limits cable coverage"
            );
        }
        app.update();
        assert_eq!(app.world().resource::<Farm>().boons()[0] & WATER, WATER);
    }

    #[test]
    fn a_higher_tier_reaches_further_and_replaces_the_lower_one() {
        let reach = |key| of(key).unwrap().1;
        assert!(reach("tide-1") < reach("tide-2") && reach("tide-2") < reach("tide-3"));
        assert_eq!(of("gate-2"), None);
        let item = |key: &str| {
            (0..)
                .map_while(yard::Item::at)
                .find(|item| item.entry().key == key)
                .unwrap()
        };
        let cell = IVec2::new(-20, 40);
        let mut yard = yard::Yard::default();
        yard.add(yard::Piece::new(item("tide-2"), cell, 0));
        let higher = yard::Piece::new(item("tide-3"), cell, 0);
        assert_eq!(
            yard.upgraded(higher).map(|old| old.item),
            Some(item("tide-2"))
        );
        let lower = yard::Piece::new(item("tide-1"), cell, 0);
        assert_eq!(yard.upgraded(lower), None);
    }
}

#[cfg(test)]
mod zone_tests {
    use super::super::builder::Choice;
    use super::*;

    #[test]
    fn the_trash_returns_a_bed_to_grass_and_undo_brings_it_back() {
        let mut farm = Farm::default();
        farm.plots[0].obstacle = None;
        farm.plots[0].tilled = true;
        farm.toggle_build();
        farm.choose(Choice::Clear);
        farm.take_down(plot_cell(0), false);
        assert!(farm.plots[0].bare && !farm.plots[0].tilled);
        farm.undo();
        assert!(!farm.plots[0].bare && farm.plots[0].tilled);
    }

    #[test]
    fn the_lanes_run_outside_the_beds() {
        let lanes = build::lanes();
        assert!(!lanes.is_empty());
        assert!(lanes.iter().all(|cell| bed_at(*cell).is_none()));
    }
}
