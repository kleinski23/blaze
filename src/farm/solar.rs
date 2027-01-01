//! Low-voltage camp circuits. Watts and watt-hours are real units; time is compressed
//! with the farm clock. Independent circuits never share stored energy.
use super::{Farm, Kit, boons, plot_cell, yard};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashSet};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Storage {
    #[serde(default)]
    next_id: u32,
    /// Milli-watt-hours keep saves deterministic and reject non-finite charge.
    #[serde(default)]
    charge: BTreeMap<u32, u32>,
}

impl Storage {
    /// Undo-only energy stays in memory, not in saves with no matching battery.
    pub(super) fn kept(&self, yard: &yard::Yard) -> Self {
        let ids: BTreeSet<_> = yard
            .pieces()
            .filter(|p| family(*p) == "bank")
            .map(|p| p.power_id)
            .collect();
        Self {
            next_id: self.next_id,
            charge: self
                .charge
                .iter()
                .filter(|(id, _)| ids.contains(id))
                .map(|(id, charge)| (*id, *charge))
                .collect(),
        }
    }
}

#[derive(Default)]
pub(super) struct Live {
    pub(super) online: BTreeSet<u32>,
    generation: u32,
    demand: u32,
    pub(super) night: bool,
    minute: u32,
    meters: BTreeMap<u32, Meter>,
}

#[derive(Default)]
struct Meter {
    generation: u32,
    demand: u32,
    charging: bool,
}

#[derive(Serialize)]
pub(super) struct Report {
    pub(super) stage: u8,
    pub(super) unconnected_banks: usize,
    pub(super) unconnected_panels: usize,
    pub(super) circuits: Vec<CircuitReport>,
}

#[derive(Serialize)]
pub(super) struct CircuitReport {
    id: String,
    panels: usize,
    banks: usize,
    pub(super) percent: u32,
    pub(super) stored_wh: u32,
    pub(super) capacity_wh: u32,
    pub(super) solar_w: u32,
    pub(super) load_w: u32,
    pub(super) state: &'static str,
    pub(super) hint: &'static str,
    pub(super) runtime_minutes: Option<u32>,
}

pub(super) struct Circuit {
    pub(super) banks: Vec<yard::Piece>,
    pub(super) panels: Vec<yard::Piece>,
    pub(super) coverage: HashSet<IVec2>,
}

fn tier(piece: yard::Piece) -> u8 {
    boons::tiered(piece.item.entry().key).map_or(1, |(_, t)| t)
}
fn capacity(bank: yard::Piece) -> u32 {
    [600_000, 1_200_000, 2_400_000][usize::from(tier(bank) - 1)]
}
fn panel_watts(panel: yard::Piece) -> f32 {
    [180.0, 360.0, 720.0][usize::from(tier(panel) - 1)]
}
fn family(piece: yard::Piece) -> &'static str {
    boons::tiered(piece.item.entry().key).map_or(piece.item.entry().key, |(f, _)| f)
}
fn root(parent: &[usize], mut at: usize) -> usize {
    while parent[at] != at {
        at = parent[at];
    }
    at
}

impl Farm {
    pub(super) fn solar_circuits(&self) -> Vec<Circuit> {
        let pieces: Vec<_> = self
            .yard
            .pieces()
            .filter(|p| matches!(family(*p), "array" | "bank" | "solar-controller"))
            .collect();
        let mut parents: Vec<_> = (0..pieces.len()).collect();
        for (i, controller) in pieces
            .iter()
            .enumerate()
            .filter(|(_, p)| family(**p) == "solar-controller")
        {
            for (j, other) in pieces.iter().enumerate() {
                if matches!(family(*other), "array" | "bank")
                    && boons::touching(*controller, *other)
                {
                    let a = root(&parents, i);
                    let b = root(&parents, j);
                    parents[b] = a;
                }
            }
        }
        let mut groups: BTreeMap<usize, Vec<yard::Piece>> = BTreeMap::new();
        for (i, piece) in pieces.into_iter().enumerate() {
            groups.entry(root(&parents, i)).or_default().push(piece);
        }
        let mut circuits: Vec<_> = groups
            .into_values()
            .filter_map(|group| {
                if !group.iter().any(|p| family(*p) == "solar-controller") {
                    return None;
                }
                let banks: Vec<_> = group
                    .iter()
                    .copied()
                    .filter(|p| family(*p) == "bank")
                    .collect();
                if banks.is_empty() {
                    return None;
                }
                let panels: Vec<_> = group
                    .iter()
                    .copied()
                    .filter(|p| family(*p) == "array")
                    .collect();
                let coverage = banks
                    .iter()
                    .flat_map(|bank| {
                        let (_, reach, _) = boons::of(bank.item.entry().key).unwrap();
                        boons::around(bank.cells().collect(), reach)
                    })
                    .collect();
                Some(Circuit {
                    banks,
                    panels,
                    coverage,
                })
            })
            .collect();
        circuits.sort_by_key(|c| c.banks.iter().map(|b| b.power_id).min().unwrap_or(0));
        circuits
    }

    pub(super) fn solar_load_powered(&self, cells: &[IVec2]) -> bool {
        self.solar_circuits()
            .iter()
            .find(|c| cells.iter().any(|cell| c.coverage.contains(cell)))
            .is_some_and(|c| {
                c.banks
                    .iter()
                    .any(|bank| self.solar_live.online.contains(&bank.power_id))
            })
    }

    /// Physical short leads, shown while configuring solar equipment.
    pub(super) fn solar_links(&self) -> Vec<(Vec2, Vec2)> {
        let pieces: Vec<_> = self
            .yard
            .pieces()
            .filter(|p| matches!(family(*p), "array" | "bank" | "solar-controller"))
            .collect();
        pieces
            .iter()
            .filter(|p| family(**p) == "solar-controller")
            .flat_map(|controller| {
                pieces
                    .iter()
                    .filter(move |p| {
                        matches!(family(**p), "array" | "bank") && boons::touching(*controller, **p)
                    })
                    .map(move |p| (controller.centre(), p.centre()))
            })
            .collect()
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn solar_report(&self) -> Report {
        let circuits = self.solar_circuits();
        let stage = if circuits.iter().any(|c| !c.panels.is_empty()) {
            4
        } else if self.yard.pieces().any(|controller| {
            family(controller) == "solar-controller"
                && self
                    .yard
                    .pieces()
                    .any(|p| family(p) == "array" && boons::touching(controller, p))
        }) {
            3
        } else if self.yard.pieces().any(|p| family(p) == "array") {
            2
        } else {
            1
        };
        let unconnected_banks = self
            .yard
            .pieces()
            .filter(|p| family(*p) == "bank" && !circuits.iter().any(|c| c.banks.contains(p)))
            .count();
        let unconnected_panels = self
            .yard
            .pieces()
            .filter(|p| family(*p) == "array" && !circuits.iter().any(|c| c.panels.contains(p)))
            .count();
        let circuits = circuits.iter().enumerate().map(|(index, circuit)| {
            let id = circuit.banks.iter().map(|b| b.power_id).min().unwrap_or(0);
            let empty = Meter::default();
            let meter = self.solar_live.meters.get(&id).unwrap_or(&empty);
            let total: u64 = circuit.banks.iter().map(|b| u64::from(capacity(*b))).sum();
            let stored: u64 = circuit.banks.iter().map(|b| u64::from(*self.solar.charge.get(&b.power_id).unwrap_or(&0))).sum();
            let online = circuit.banks.iter().any(|b| self.solar_live.online.contains(&b.power_id));
            let (state, hint) = if !online && meter.charging {
                ("Charging · loads paused", "Let the battery reach 10%, add an array, or reduce the connected load.")
            } else if !online {
                ("No power", "Wait for daylight to charge. Check the controller connections and reduce load if needed.")
            } else if circuit.panels.is_empty() {
                ("Battery only", "Reconnect an array so this battery can recharge.")
            } else if meter.demand > meter.generation {
                ("On battery", "Stored energy is covering the shortfall. Add storage for a longer night.")
            } else if stored >= total {
                ("Battery full", "Ready for the night. Spare solar output is not stored.")
            } else if meter.charging {
                ("Charging", "Solar is running the equipment and charging the battery.")
            } else {
                ("Ready", "Stored energy is available for lights and farm equipment.")
            };
            let deficit = meter.demand.saturating_sub(meter.generation);
            CircuitReport {
                id: if id == 0 { format!("new-{index}") } else { format!("bank-{id}") },
                panels: circuit.panels.len(), banks: circuit.banks.len(),
                percent: (stored * 100 / total.max(1)) as u32,
                stored_wh: (stored / 1000) as u32, capacity_wh: (total / 1000) as u32,
                solar_w: meter.generation, load_w: meter.demand, state, hint,
                runtime_minutes: (online && deficit > 0).then(|| (stored as f64 * 0.95 * 60.0 / (f64::from(deficit) * 1000.0)) as u32),
            }
        }).collect();
        Report {
            stage,
            unconnected_banks,
            unconnected_panels,
            circuits,
        }
    }

    /// Installed cable coverage, even when an empty battery cannot supply it.
    pub(super) fn solar_coverage(&self) -> HashSet<IVec2> {
        self.solar_circuits()
            .into_iter()
            .flat_map(|c| c.coverage)
            .collect()
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn solar_readout(&self) -> String {
        let banks: Vec<_> = self
            .yard
            .pieces()
            .filter(|p| family(*p) == "bank")
            .collect();
        let capacity: u64 = banks.iter().map(|b| u64::from(capacity(*b))).sum();
        let stored: u64 = banks
            .iter()
            .map(|b| u64::from(*self.solar.charge.get(&b.power_id).unwrap_or(&0)))
            .sum();
        let percent = (stored * 100).checked_div(capacity).unwrap_or(0);
        let circuits = self.solar_circuits();
        let online = circuits
            .iter()
            .filter(|c| {
                c.banks
                    .iter()
                    .any(|b| self.solar_live.online.contains(&b.power_id))
            })
            .count();
        format!(
            "Battery {percent}% · Solar {} W · Load {} W · {online}/{} circuits powered",
            self.solar_live.generation,
            self.solar_live.demand,
            circuits.len()
        )
    }

    /// Sleeping skips the remainder of the night, not the battery bill. No free
    /// daytime generation is awarded for a skipped day or while the game is closed.
    pub(super) fn solar_sleep(&mut self) {
        let minute = self.solar_live.minute;
        let sunrise = crate::world::Daylight::SUNRISE;
        let sunset = crate::world::Daylight::SUNSET;
        let hours = if minute >= sunset {
            (1440 + sunrise - minute.min(1439)) as f32 / 60.0
        } else if minute > 0 && minute < sunrise {
            (sunrise - minute) as f32 / 60.0
        } else {
            (1440 + sunrise - sunset) as f32 / 60.0
        };
        let mut remaining = hours;
        while remaining > 0.0 {
            let step = remaining.min(0.25);
            self.advance_solar(0.0, step, true);
            remaining -= step;
        }
        self.solar_live.minute = crate::world::Daylight::SUNRISE;
        self.solar_live.night = false;
    }

    /// Called once per simulation second. New batteries are empty; moving a battery
    /// keeps its identity and charge. Removed batteries cannot duplicate stored energy.
    pub(super) fn advance_solar(&mut self, sun: f32, hours: f32, night: bool) {
        let reserved = self.solar.charge.keys().copied().collect();
        self.yard.power_ids(&mut self.solar.next_id, &reserved);
        let kept = self.kept_yard();
        let banks: Vec<_> = kept.pieces().filter(|p| family(*p) == "bank").collect();
        let mut retained: BTreeSet<_> = banks.iter().map(|b| b.power_id).collect();
        for (yard, ..) in &self.past {
            retained.extend(
                yard.pieces()
                    .filter(|p| family(*p) == "bank")
                    .map(|p| p.power_id),
            );
        }
        self.solar.charge.retain(|id, _| retained.contains(id));
        for bank in banks {
            let charge = self.solar.charge.entry(bank.power_id).or_default();
            *charge = (*charge).min(capacity(bank));
        }
        let circuits = self.solar_circuits();
        let mut demand = vec![0.0f32; circuits.len()];
        let mut load = |cells: Vec<IVec2>, watts: f32| {
            // Auto-wiring assigns a load once, even when coverage overlaps.
            if let Some(i) = circuits
                .iter()
                .position(|c| cells.iter().any(|cell| c.coverage.contains(cell)))
            {
                demand[i] += watts;
            }
        };
        for (bed, plot) in self.plots.iter().enumerate() {
            if plot.fixture == Some(Kit::Led)
                && !super::neighbours(bed).any(|n| self.plots[n].fixture == Some(Kit::Battery))
            {
                load(vec![plot_cell(bed)], 8.0);
            }
        }
        for piece in self.yard.pieces() {
            let watts = match family(piece) {
                "sunpump" | "tide" => [40.0, 80.0, 140.0][usize::from(tier(piece) - 1)],
                "sundryer" => [25.0, 50.0, 90.0][usize::from(tier(piece) - 1)],
                "draft" => [15.0, 30.0, 50.0][usize::from(tier(piece) - 1)],
                "lumen" => [12.0, 24.0, 48.0][usize::from(tier(piece) - 1)],
                "solar-path-light" if night => 6.0,
                _ => continue,
            };
            load(piece.cells().collect(), watts);
        }
        let mut live = Live {
            night,
            minute: self.solar_live.minute,
            ..default()
        };
        for (circuit, watts) in circuits.iter().zip(demand) {
            let generated =
                circuit.panels.iter().copied().map(panel_watts).sum::<f32>() * sun.clamp(0.0, 1.0);
            let total_capacity: f64 = circuit.banks.iter().map(|b| f64::from(capacity(*b))).sum();
            let stored: f64 = circuit
                .banks
                .iter()
                .map(|b| f64::from(*self.solar.charge.get(&b.power_id).unwrap_or(&0)))
                .sum();
            let hours = f64::from(hours.max(0.0));
            let generated_energy = f64::from(generated) * hours * 1000.0;
            let needed = f64::from(watts) * hours * 1000.0;
            let was_online = circuit
                .banks
                .iter()
                .any(|b| self.solar_live.online.contains(&b.power_id));
            // A depleted system recharges to 10% before restarting heavy loads.
            let reserve = if was_online || generated >= watts {
                0.0
            } else {
                total_capacity * 0.1
            };
            let online = (stored > 0.0 || generated > 0.0)
                && stored * 0.95 + generated_energy >= needed + reserve;
            let net = generated_energy - if online { needed } else { 0.0 };
            let mut remaining = (stored + if net > 0.0 { net * 0.9 } else { net / 0.95 })
                .clamp(0.0, total_capacity);
            let total = remaining;
            for (index, bank) in circuit.banks.iter().enumerate() {
                // Managed banks share a charge level, so disconnecting either bank
                // retains its fair share rather than emptying the last one in a list.
                let share = if index + 1 == circuit.banks.len() {
                    remaining
                } else {
                    (total * f64::from(capacity(*bank)) / total_capacity)
                        .round()
                        .min(remaining)
                };
                let charge = share.min(f64::from(capacity(*bank))).round() as u32;
                self.solar.charge.insert(bank.power_id, charge);
                remaining = (remaining - f64::from(charge)).max(0.0);
                if online {
                    live.online.insert(bank.power_id);
                }
            }
            live.meters.insert(
                circuit.banks.iter().map(|b| b.power_id).min().unwrap_or(0),
                Meter {
                    generation: generated.round() as u32,
                    demand: watts.round() as u32,
                    charging: net > 0.0,
                },
            );
            live.generation += generated.round() as u32;
            live.demand += watts.round() as u32;
        }
        self.solar_live = live;
    }
}
pub(crate) fn tick(
    time: Res<Time>,
    daylight: Res<crate::world::Daylight>,
    mut farm: ResMut<Farm>,
    mut elapsed: Local<f32>,
) {
    *elapsed += time.delta_secs();
    if *elapsed < 1.0 {
        return;
    }
    let seconds = std::mem::take(&mut *elapsed).min(5.0);
    farm.advance_solar(
        daylight.sun,
        seconds * daylight.hours_per_second,
        daylight.night,
    );
    farm.solar_live.minute = daylight.minute;
}

/// Only this DC lamp uses the external solar network; torches and oil lanterns
/// stay independent. A separate system avoids aliasing the yard ghost queries.
pub(crate) fn lights(farm: Res<Farm>, mut lights: Query<(&yard::YardLight, &mut Visibility)>) {
    if !lights
        .iter()
        .any(|(lamp, _)| lamp.0.item.entry().key == "solar-path-light")
    {
        return;
    }
    let circuits = farm.solar_circuits();
    for (lamp, mut visible) in &mut lights {
        if lamp.0.item.entry().key != "solar-path-light" {
            continue;
        }
        let powered = farm.solar_live.night
            && circuits
                .iter()
                .find(|c| lamp.0.cells().any(|cell| c.coverage.contains(&cell)))
                .is_some_and(|c| {
                    c.banks
                        .iter()
                        .any(|b| farm.solar_live.online.contains(&b.power_id))
                });
        visible.set_if_neq(if powered {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn piece(key: &str, cell: IVec2) -> yard::Piece {
        let item = (0..)
            .map_while(yard::Item::at)
            .find(|i| i.entry().key == key)
            .unwrap();
        yard::Piece::new(item, cell, 0)
    }
    fn kit(farm: &mut Farm, base: IVec2) {
        for (key, offset) in [
            ("array-1", IVec2::ZERO),
            ("solar-controller", IVec2::X),
            ("bank-1", IVec2::X * 2),
        ] {
            farm.yard.add(piece(key, base + offset));
        }
    }
    fn farm() -> Farm {
        Farm {
            yard: default(),
            ..default()
        }
    }
    fn stored(farm: &Farm) -> u32 {
        farm.solar.charge.values().sum()
    }

    #[test]
    fn solar_daylight_clouds_and_eclipse_match_the_sky() {
        let sample = |minute, cloud, eclipse| {
            crate::world::Daylight::sample(minute, cloud, eclipse, 0.05).sun
        };
        assert_eq!(sample(0, 0.0, false), 0.0);
        assert_eq!(sample(360, 0.0, false), 0.0);
        assert!(sample(1080, 0.0, false) > 0.0);
        assert_eq!(sample(1200, 0.0, false), 0.0);
        assert_eq!(sample(1439, 0.0, false), 0.0);
        assert!((sample(780, 0.0, false) - 1.0).abs() < 0.001);
        assert!(sample(720, 0.9, false) < sample(720, 0.0, false));
        assert!(sample(720, 0.0, true) < sample(720, 0.0, false));
    }

    #[test]
    fn solar_charges_caps_and_discharges_at_night() {
        let mut f = farm();
        let base = IVec2::new(-30, -30);
        kit(&mut f, base);
        f.yard.add(piece("solar-path-light", base + IVec2::X * 3));
        f.advance_solar(0.0, 1.0, true);
        assert_eq!(stored(&f), 0);
        assert!(f.solar_live.online.is_empty());
        f.advance_solar(1.0, 1.0, false);
        assert_eq!(stored(&f), 162_000, "180 Wh with 90% charging efficiency");
        let before = stored(&f);
        f.advance_solar(0.0, 1.0, true);
        assert_eq!(f.solar_live.demand, 6);
        assert_eq!(f.solar_live.generation, 0);
        assert!(stored(&f) < before);
        assert!(!f.solar_live.online.is_empty());
        f.advance_solar(1.0, 100.0, false);
        assert_eq!(stored(&f), 600_000);
        for _ in 0..120 {
            f.advance_solar(0.0, 1.0, true);
        }
        assert!(
            f.solar_live.online.is_empty(),
            "empty circuit stops its loads"
        );
        assert!(stored(&f) < 6_400, "only a sub-step reserve remains");
    }

    #[test]
    fn solar_shared_panel_is_counted_once_and_separate_kits_keep_their_charge() {
        let mut f = farm();
        let base = IVec2::new(-30, -30);
        kit(&mut f, base);
        f.yard.add(piece("bank-1", base + IVec2::ONE));
        f.advance_solar(1.0, 1.0, false);
        assert_eq!(f.solar_circuits().len(), 1);
        assert_eq!(
            stored(&f),
            162_000,
            "adding storage never duplicates panel production"
        );
        assert!(f.solar.charge.values().all(|charge| *charge == 81_000));
        kit(&mut f, base + IVec2::X * 20);
        f.advance_solar(0.0, 0.05, true);
        let far = f
            .solar_circuits()
            .into_iter()
            .find(|c| c.coverage.contains(&(base + IVec2::X * 22)))
            .unwrap();
        assert!(
            far.banks
                .iter()
                .all(|b| !f.solar_live.online.contains(&b.power_id))
        );
        assert_eq!(f.solar_circuits().len(), 2);
    }

    #[test]
    fn solar_overlapping_coverage_does_not_double_bill_a_load() {
        let mut f = farm();
        let base = IVec2::new(-30, -30);
        kit(&mut f, base);
        kit(&mut f, base + IVec2::X * 4);
        f.yard
            .add(piece("solar-path-light", base + IVec2::X * 4 + IVec2::Y));
        f.advance_solar(1.0, 1.0, true);
        assert_eq!(f.solar_live.demand, 6);
    }

    #[test]
    fn solar_sleep_consumes_the_remaining_night_without_refilling() {
        let mut f = farm();
        let base = IVec2::new(-30, -30);
        kit(&mut f, base);
        f.yard.add(piece("solar-path-light", base + IVec2::X * 3));
        f.advance_solar(1.0, 100.0, false);
        let before = stored(&f);
        f.solar_live.minute = 1200;
        f.solar_sleep();
        let used = before - stored(&f);
        assert!(
            (63_158i64 - i64::from(used)).abs() < 50,
            "ten hours at 6 W with 95% discharge efficiency: {used}"
        );
        assert_eq!(f.solar_live.minute, 360);
        assert!(!f.solar_live.night);
    }

    #[test]
    fn solar_undo_preserves_charge_without_saving_orphan_batteries() {
        let mut f = farm();
        let base = IVec2::new(-30, -30);
        kit(&mut f, base);
        f.advance_solar(1.0, 1.0, false);
        let before = stored(&f);
        let bank = f.yard.pieces().find(|p| family(*p) == "bank").unwrap();
        f.remember();
        f.scrap(bank);
        f.advance_solar(0.0, 0.05, true);
        assert_eq!(
            stored(&f),
            before,
            "undo history keeps the removed bank's charge"
        );
        assert!(
            f.solar.kept(&f.kept_yard()).charge.is_empty(),
            "orphan energy must not enter a save"
        );
        f.undo();
        f.advance_solar(0.0, 0.0, false);
        assert_eq!(stored(&f), before);
        assert!(!f.solar_cells().is_empty());
    }

    #[test]
    fn solar_duplicate_battery_ids_cannot_duplicate_energy() {
        let mut f = farm();
        let base = IVec2::new(-30, -30);
        kit(&mut f, base);
        // Emulate a malformed old layout with duplicate IDs and excessive charge.
        let mut duplicate = piece("bank-1", base + IVec2::ONE);
        duplicate.power_id = 7;
        f.yard.add(duplicate);
        let mut duplicate = piece("bank-1", base + IVec2::X * 2 + IVec2::Y);
        duplicate.power_id = 7;
        f.yard.add(duplicate);
        f.solar.charge.insert(7, 100_000);
        f.advance_solar(0.0, 0.0, true);
        let ids: Vec<_> = f
            .yard
            .pieces()
            .filter(|p| family(*p) == "bank")
            .map(|p| p.power_id)
            .collect();
        assert_eq!(
            ids.iter().copied().collect::<BTreeSet<_>>().len(),
            ids.len()
        );
        assert_eq!(stored(&f), 100_000);
    }

    #[test]
    fn solar_setup_report_explains_each_step_and_shows_separate_circuits() {
        let mut f = farm();
        let base = IVec2::new(-30, -30);
        assert_eq!(f.solar_report().stage, 1);
        f.yard.add(piece("array-1", base));
        assert_eq!(f.solar_report().stage, 2);
        assert_eq!(f.solar_report().unconnected_panels, 1);
        f.yard.add(piece("solar-controller", base + IVec2::X));
        assert_eq!(f.solar_report().stage, 3);
        assert_eq!(f.solar_links().len(), 1);
        f.yard.add(piece("bank-1", base + IVec2::X * 2));
        assert_eq!(f.solar_links().len(), 2);
        f.advance_solar(1.0, 1.0, false);
        let report = f.solar_report();
        assert_eq!(report.stage, 4);
        assert_eq!(report.circuits[0].percent, 27);
        assert_eq!(report.circuits[0].state, "Charging");
        assert_eq!(report.circuits[0].solar_w, 180);
        assert_eq!(report.unconnected_panels, 0);
        kit(&mut f, base + IVec2::X * 20);
        f.yard.add(piece("bank-1", base + IVec2::X * 30));
        f.advance_solar(0.0, 0.05, true);
        let report = f.solar_report();
        assert_eq!(report.circuits.len(), 2);
        assert_eq!(report.unconnected_banks, 1);
        assert_eq!(report.circuits[1].state, "No power");
        assert_ne!(report.circuits[0].id, report.circuits[1].id);
        let json = serde_json::to_value(report).unwrap();
        assert_eq!(json["circuits"][1]["capacity_wh"], 600);
    }

    #[test]
    fn solar_report_explains_night_draw_and_low_charge_pause() {
        let mut f = farm();
        let base = IVec2::new(-30, -30);
        kit(&mut f, base);
        f.yard.add(piece("solar-path-light", base + IVec2::X * 3));
        f.advance_solar(1.0, 100.0, false);
        f.advance_solar(0.0, 0.05, true);
        let report = f.solar_report();
        assert_eq!(report.circuits[0].state, "On battery");
        assert_eq!(report.circuits[0].load_w, 6);
        assert!(report.circuits[0].runtime_minutes.unwrap() > 5000);
        f.solar.charge.values_mut().for_each(|c| *c = 0);
        f.advance_solar(0.001, 0.05, true);
        assert_eq!(
            f.solar_report().circuits[0].state,
            "Charging · loads paused"
        );
    }

    #[test]
    fn solar_id_rollover_does_not_reassign_existing_batteries_or_reuse_charge() {
        let mut f = farm();
        let base = IVec2::new(-30, -30);
        kit(&mut f, base);
        f.solar.next_id = 1_000_000_000;
        f.advance_solar(1.0, 1.0, false);
        let ids: Vec<_> = f
            .yard
            .pieces()
            .filter(|p| family(*p) == "bank")
            .map(|p| p.power_id)
            .collect();
        f.yard.add(piece("bank-1", base + IVec2::ONE));
        f.advance_solar(0.0, 0.0, false);
        assert_eq!(stored(&f), 162_000);
        let after: Vec<_> = f
            .yard
            .pieces()
            .filter(|p| family(*p) == "bank")
            .map(|p| p.power_id)
            .collect();
        assert_eq!(ids[0], after[0]);
        assert_ne!(after[0], after[1]);
        f.advance_solar(0.0, 0.0, false);
        assert_eq!(
            after,
            f.yard
                .pieces()
                .filter(|p| family(*p) == "bank")
                .map(|p| p.power_id)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn solar_tick_and_lamp_visibility_work_in_a_headless_app() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;
        let mut f = farm();
        let base = IVec2::new(-30, -30);
        kit(&mut f, base);
        let lamp = piece("solar-path-light", base + IVec2::X * 3);
        f.yard.add(lamp);
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(f)
            .insert_resource(crate::world::Daylight::sample(720, 0.0, false, 0.05))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(1)))
            .add_systems(Update, (tick, lights).chain());
        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .set_max_delta(Duration::from_secs(1));
        let id = app
            .world_mut()
            .spawn((yard::YardLight(lamp), Visibility::Inherited))
            .id();
        let torch = app
            .world_mut()
            .spawn((
                yard::YardLight(piece("torch-post", base)),
                Visibility::Inherited,
            ))
            .id();
        for _ in 0..4 {
            app.update();
        }
        assert!(stored(app.world().resource::<Farm>()) > 0);
        assert_eq!(
            *app.world().get::<Visibility>(id).unwrap(),
            Visibility::Hidden
        );
        *app.world_mut().resource_mut::<crate::world::Daylight>() =
            crate::world::Daylight::sample(1200, 0.0, false, 0.05);
        // Enough charge to restart after the 10% low-battery protection.
        app.world_mut()
            .resource_mut::<Farm>()
            .advance_solar(1.0, 1.0, false);
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(id).unwrap(),
            Visibility::Inherited
        );
        assert_eq!(
            *app.world().get::<Visibility>(torch).unwrap(),
            Visibility::Inherited
        );
    }
}
