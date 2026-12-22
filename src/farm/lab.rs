//! The breeding lab: a mother strain is crossed with another's pollen, and by the next
//! morning her line can carry better traits. Stands wherever it is built from build mode.

use serde::{Deserialize, Serialize};

use super::{Crop, Farm};

/// Seeds of the mother a cross gives back.
const SEEDS: u32 = 3;
/// The best a trait gets, shown as V.
const BEST: u8 = 4;
const GRADES: [&str; 5] = ["I", "II", "III", "IV", "V"];

/// What a strain's line carries, each from 0 to `BEST`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Traits {
    /// More plants in a bed.
    pub(super) harvest: u8,
    /// A head start when sown.
    pub(super) speed: u8,
    /// Coins added to each plant sold.
    pub(super) potency: u8,
}

impl Traits {
    fn all(self) -> [u8; 3] {
        [self.harvest, self.speed, self.potency]
    }

    fn of([harvest, speed, potency]: [u8; 3]) -> Self {
        Self {
            harvest,
            speed,
            potency,
        }
    }

    fn total(self) -> u8 {
        self.all().iter().sum()
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn rarity(self) -> &'static str {
        match self.total() {
            0..=2 => "Common",
            3..=5 => "Uncommon",
            6..=8 => "Rare",
            _ => "Heirloom",
        }
    }

    pub(super) fn describe(self) -> String {
        let [harvest, speed, potency] =
            self.all().map(|grade| GRADES[usize::from(grade.min(BEST))]);
        format!("Yield {harvest} · Speed {speed} · Potency {potency}")
    }

    /// Extra plants a sown bed grows.
    pub(super) fn extra_plants(self) -> u8 {
        self.harvest / 2
    }

    /// Nights of growth a sown seed starts with.
    pub(super) fn head_start(self) -> u8 {
        self.speed / 2
    }
}

/// Below this the craft spoils and the seeds are lost.
const SPOILED: u8 = 30;

/// Each trait from either parent, a grade better `chance` times in a hundred. The same day and parents
/// always give the same child, so reloading a save cannot reroll it.
fn child(day: u32, mother: Crop, donor: Crop, a: Traits, b: Traits, chance: u32) -> Traits {
    let mut traits = [0; 3];
    for (i, grade) in traits.iter_mut().enumerate() {
        let mut roll = day
            .wrapping_mul(2_654_435_761)
            .wrapping_add((mother as u32 * 64 + donor as u32 * 8 + i as u32).wrapping_mul(40_503));
        roll ^= roll >> 15;
        roll = roll.wrapping_mul(2_246_822_519);
        roll ^= roll >> 13;
        let parent = if roll & 1 == 0 { a } else { b };
        let better = u8::from((roll >> 1) % 100 < chance);
        *grade = (parent.all()[i] + better).min(BEST);
    }
    Traits::of(traits)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Lab {
    /// What each strain's line carries, in `Crop` order.
    #[serde(default, with = "super::strain::by_strain")]
    pub(super) lines: [Traits; Crop::COUNT],
    mother: Crop,
    donor: Crop,
    /// The cross under way: its parents and the day it was made.
    #[serde(default)]
    brewing: Option<(Crop, Crop, u32)>,
    /// How well the cross under way was made, out of a hundred.
    #[serde(default)]
    score: u8,
    /// Whether the farmer is at the bench making one.
    #[serde(skip)]
    pub(super) crafting: bool,
}

impl Default for Lab {
    fn default() -> Self {
        Self {
            lines: Default::default(),
            mother: Crop::Radish,
            donor: Crop::Bean,
            brewing: None,
            score: 0,
            crafting: false,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Action {
    Mother,
    Donor,
    /// Starts a cross, or collects one that has had its night.
    Cross,
    /// The craft is finished, this well out of a hundred.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Brew(u8),
    /// The craft is left unfinished, and its seeds with it.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Abandon,
}

fn after(crop: Crop) -> Crop {
    Crop::ALL[(crop as usize + 1) % Crop::COUNT]
}

impl Lab {
    pub(super) fn traits(self, crop: Crop) -> Traits {
        self.lines[crop as usize]
    }

    /// The parents shown: those brewing, else those chosen.
    pub(super) fn parents(self) -> (Crop, Crop) {
        self.brewing
            .map_or((self.mother, self.donor), |(mother, donor, _)| {
                (mother, donor)
            })
    }

    pub(super) fn brewing(self) -> bool {
        self.brewing.is_some()
    }

    fn ready(self, day: u32) -> bool {
        self.brewing.is_some_and(|(.., made)| day > made)
    }

    /// Keeps a loaded lab within what can be shown.
    pub(super) fn clamped(mut self) -> Self {
        self.lines = self
            .lines
            .map(|line| Traits::of(line.all().map(|grade| grade.min(BEST))));
        self
    }
}

impl Farm {
    /// What pressing F at the lab would do now.
    pub(super) fn lab_label(&self) -> &'static str {
        if self.lab.ready(self.day) {
            "Collect seeds"
        } else if self.lab.brewing() {
            "Ready tomorrow"
        } else {
            "Cross strains"
        }
    }

    pub(super) fn lab_action(&mut self, action: Action) {
        match action {
            Action::Mother | Action::Donor if self.lab.brewing() => {
                self.message = "A cross is already under way."
            }
            Action::Mother => {
                self.lab.mother = after(self.lab.mother);
                if self.lab.mother == self.lab.donor {
                    self.lab.donor = after(self.lab.donor);
                }
            }
            Action::Donor => {
                self.lab.donor = after(self.lab.donor);
                if self.lab.donor == self.lab.mother {
                    self.lab.donor = after(self.lab.donor);
                }
            }
            Action::Cross => self.cross(),
            Action::Brew(score) => self.brew(score.min(100)),
            Action::Abandon => {
                if std::mem::take(&mut self.lab.crafting) {
                    self.message = "Cross abandoned. The seeds are spent.";
                }
            }
        }
    }

    fn cross(&mut self) {
        if self.lab.brewing() {
            self.collect_cross();
            return;
        }
        let (mother, donor) = (self.lab.mother, self.lab.donor);
        let seeds = &mut self.market.seeds;
        if seeds[mother as usize] == 0 || seeds[donor as usize] == 0 {
            self.message = "A cross takes one seed of each. Buy more at the farm stand.";
            return;
        }
        seeds[mother as usize] -= 1;
        seeds[donor as usize] -= 1;
        self.lab.crafting = true;
        // Only the page has a bench to work at.
        #[cfg(not(target_arch = "wasm32"))]
        self.brew(60);
    }

    fn brew(&mut self, score: u8) {
        if !std::mem::take(&mut self.lab.crafting) {
            return;
        }
        if score < SPOILED {
            self.message = "The pollen spoiled. The seeds are lost.";
            return;
        }
        let (mother, donor) = (self.lab.mother, self.lab.donor);
        self.lab.brewing = Some((mother, donor, self.day));
        self.lab.score = score;
        self.message = "Crossed. Come back tomorrow.";
    }

    fn collect_cross(&mut self) {
        let Some((mother, donor, made)) = self.lab.brewing else {
            return;
        };
        if self.day <= made {
            self.message = "Still setting seed. Come back tomorrow.";
            return;
        }
        let pouch = &mut self.market.seeds[mother as usize];
        // A full pouch leaves the cross waiting rather than losing seeds.
        let Some(total) = pouch.checked_add(SEEDS) else {
            self.message = "Seed pouch full. Plant a seed first.";
            return;
        };
        *pouch = total;
        let (old, other) = (self.lab.traits(mother), self.lab.traits(donor));
        // From one grade in ten to one in two, by how well it was made.
        let chance = 10 + u32::from(self.lab.score.min(100)) * 2 / 5;
        let new = child(made, mother, donor, old, other, chance);
        self.lab.brewing = None;
        // The line keeps the better of the two, so a poor cross costs only its seeds.
        self.message = if new.total() > old.total() {
            self.lab.lines[mother as usize] = new;
            "A stronger line. Its seeds are in your pouch."
        } else {
            "No gain this time. The seeds are in your pouch."
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cross_takes_seeds_waits_a_night_and_never_weakens_a_line() {
        let mut farm = Farm::default();
        farm.market.seeds = [40; Crop::COUNT];
        farm.lab_action(Action::Cross);
        assert_eq!(farm.market.seeds[..2], [39, 39]);
        farm.lab_action(Action::Cross);
        assert!(farm.lab.brewing(), "not before morning");
        let mut best = 0;
        for _ in 0..30 {
            farm.day += 1;
            farm.lab_action(Action::Cross);
            assert!(!farm.lab.brewing());
            let total = farm.lab.traits(Crop::Radish).total();
            assert!(total >= best);
            best = total;
            farm.lab_action(Action::Cross);
        }
        assert!(best > 0, "thirty crosses gain something");
    }

    #[test]
    fn a_child_is_fixed_by_its_day_and_stays_in_range() {
        let top = Traits::of([BEST; 3]);
        for day in 0..50 {
            let one = child(day, Crop::Radish, Crop::Bean, top, top, 50);
            assert_eq!(one, top);
            let weak = child(day, Crop::Bean, Crop::Tomato, default(), default(), 25);
            let again = child(day, Crop::Bean, Crop::Tomato, default(), default(), 25);
            assert_eq!(weak, again);
            assert!(weak.all().iter().all(|grade| *grade <= 1));
        }
    }

    #[test]
    fn a_spoiled_craft_loses_its_seeds_and_a_finished_one_is_paid_once() {
        let mut farm = Farm::default();
        farm.market.seeds = [5; Crop::COUNT];
        farm.lab.crafting = true;
        farm.lab_action(Action::Brew(10));
        assert!(!farm.lab.brewing() && !farm.lab.crafting);
        farm.lab_action(Action::Brew(90));
        assert!(!farm.lab.brewing(), "nothing on the bench");
        farm.lab.crafting = true;
        farm.lab_action(Action::Brew(90));
        assert!(farm.lab.brewing());
    }

    fn default() -> Traits {
        Traits::default()
    }

    #[test]
    fn a_bred_line_grows_more_starts_ahead_and_sells_dearer() {
        let mut farm = Farm::default();
        let plain = farm.plant_price(0);
        farm.lab.lines[0] = Traits::of([4, 2, 3]);
        assert_eq!(farm.plant_price(0), plain + 3);
        assert_eq!(farm.lab.traits(Crop::Radish).extra_plants(), 2);
        assert_eq!(farm.lab.traits(Crop::Radish).head_start(), 1);
        assert_eq!(farm.lab.traits(Crop::Radish).rarity(), "Heirloom");
    }
}
