//! The breeding lab: a mother strain is crossed with another's pollen. By the next morning
//! some pairs can give a new strain; otherwise her line can carry better traits. Stands
//! wherever it is built from build mode.

use serde::{Deserialize, Serialize};

use super::{Crop, Farm, species::Rarity};

/// Seeds a cross gives back, of the new strain or the mother.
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
        let roll = roll(day, mother, donor, i as u32);
        let parent = if roll & 1 == 0 { a } else { b };
        let better = u8::from((roll >> 1) % 100 < chance);
        *grade = (parent.all()[i] + better).min(BEST);
    }
    Traits::of(traits)
}

/// The same day, parents and `salt` always roll the same.
pub(super) fn roll(day: u32, mother: Crop, donor: Crop, salt: u32) -> u32 {
    let mut roll = day
        .wrapping_mul(2_654_435_761)
        .wrapping_add((mother as u32 * 4096 + donor as u32 * 16 + salt).wrapping_mul(40_503));
    roll ^= roll >> 15;
    roll = roll.wrapping_mul(2_246_822_519);
    roll ^ (roll >> 13)
}

/// The strain a pair can give, whichever is the mother.
fn offspring(one: Crop, other: Crop) -> Option<Crop> {
    Crop::ALL.into_iter().find(|child| {
        child.strain().recipe.is_some_and(|recipe| {
            let [a, b] = recipe.parents;
            (a, b) == (one as usize, other as usize) || (b, a) == (one as usize, other as usize)
        })
    })
}

/// How often in a hundred the pair gives `child`: a perfect craft adds twenty.
fn odds(child: Crop, score: u8) -> u32 {
    let chance = child.strain().recipe.map_or(0, |recipe| recipe.chance);
    u32::from(chance) + u32::from(score.min(100)) / 5
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Lab {
    /// What each strain's line carries, in `Crop` order.
    #[serde(default, with = "super::strain::by_strain")]
    pub(super) lines: [Traits; Crop::COUNT],
    /// Bred strains the player has had seeds of, so they are shown by name.
    #[serde(default, with = "super::strain::by_strain")]
    pub(super) known: [bool; Crop::COUNT],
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
            known: Default::default(),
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
    /// The next strain the player knows.
    Mother,
    Donor,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    SetMother(Crop),
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    SetDonor(Crop),
    /// Starts a cross, or collects one that has had its night.
    Cross,
    /// The craft is finished, this well out of a hundred.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Brew(u8),
    /// The craft is left unfinished, and its seeds with it.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Abandon,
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
    /// Whether the player has met a strain: it is on sale, or they have had its seeds.
    pub(super) fn known(&self, crop: Crop) -> bool {
        let i = crop as usize;
        crop.strain().seed_price.is_some() || self.lab.known[i] || self.market.seeds[i] > 0
    }

    /// The known strain after `crop`, round to the first again.
    pub(super) fn next_known(&self, crop: Crop) -> Crop {
        (1..=Crop::COUNT)
            .map(|step| Crop::ALL[(crop as usize + step) % Crop::COUNT])
            .find(|&next| self.known(next))
            .unwrap_or(crop)
    }

    /// What the parents shown can give, and how rare it is.
    pub(super) fn outcome(&self) -> (String, Rarity) {
        let (mother, donor) = self.lab.parents();
        let Some(child) = offspring(mother, donor) else {
            return (
                format!("{} with better traits", mother.name()),
                mother.strain().rarity,
            );
        };
        let rarity = child.strain().rarity;
        let name = if self.known(child) {
            child.name()
        } else {
            "a new strain"
        };
        let chance = if self.lab.brewing() {
            odds(child, self.lab.score).to_string()
        } else {
            format!("{}–{}", odds(child, SPOILED), odds(child, 100))
        };
        (
            format!("{chance}% chance of {name} · {}", rarity.name()),
            rarity,
        )
    }

    /// Chooses the parents. Picking the other one's strain swaps the two.
    fn pair(&mut self, mother: Crop, donor: Crop) {
        let old = (self.lab.mother, self.lab.donor);
        (self.lab.mother, self.lab.donor) = if mother == donor {
            (old.1, old.0)
        } else {
            (mother, donor)
        };
    }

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
            Action::Mother | Action::Donor | Action::SetMother(_) | Action::SetDonor(_)
                if self.lab.brewing() || self.lab.crafting =>
            {
                self.message = "A cross is already under way."
            }
            Action::Mother => {
                let mut next = self.next_known(self.lab.mother);
                if next == self.lab.donor {
                    next = self.next_known(next);
                }
                self.pair(next, self.lab.donor);
            }
            Action::Donor => {
                let mut next = self.next_known(self.lab.donor);
                if next == self.lab.mother {
                    next = self.next_known(next);
                }
                self.pair(self.lab.mother, next);
            }
            Action::SetMother(crop) if self.known(crop) => self.pair(crop, self.lab.donor),
            Action::SetDonor(crop) if self.known(crop) => self.pair(self.lab.mother, crop),
            Action::SetMother(_) | Action::SetDonor(_) => (),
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
            self.message = "A cross takes one seed of each parent.";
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
        let new_strain = offspring(mother, donor)
            .filter(|&child| roll(made, mother, donor, 7) % 100 < odds(child, self.lab.score));
        let result = new_strain.unwrap_or(mother);
        let pouch = &mut self.market.seeds[result as usize];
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
        if let Some(bred) = new_strain {
            let i = bred as usize;
            let first = !std::mem::replace(&mut self.lab.known[i], true);
            // Its line starts from its parents' and keeps the best one bred.
            if new.total() > self.lab.lines[i].total() {
                self.lab.lines[i] = new;
            }
            self.message = if first {
                bred.strain().bred
            } else {
                "The cross took. Its seeds are in your pouch."
            };
            return;
        }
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

    /// Works one cross to its end each day until it gives something new.
    fn breed(farm: &mut Farm, mother: Crop, donor: Crop) -> Crop {
        let child = offspring(mother, donor).expect("the pair has a recipe");
        for _ in 0..200 {
            farm.market.seeds[mother as usize] = 5;
            farm.market.seeds[donor as usize] = 5;
            farm.lab_action(Action::SetMother(mother));
            farm.lab_action(Action::SetDonor(donor));
            assert_eq!(farm.lab.parents(), (mother, donor));
            farm.lab_action(Action::Cross);
            // On a page the craft waits to be worked; elsewhere it is already done.
            farm.lab_action(Action::Brew(90));
            farm.day += 1;
            farm.lab_action(Action::Cross);
            if farm.lab.known[child as usize] {
                assert_eq!(farm.market.seeds[child as usize], SEEDS);
                assert_eq!(
                    farm.market.seeds[mother as usize], 4,
                    "none of the mother's"
                );
                assert!(farm.message.contains(child.name()));
                return child;
            }
        }
        panic!("{} never came up", child.name());
    }

    #[test]
    fn every_bred_strain_can_be_reached_from_the_ones_on_sale() {
        let mut farm = Farm::default();
        for child in Crop::ALL {
            let Some(recipe) = child.strain().recipe else {
                continue;
            };
            assert!(!farm.known(child));
            // Parents come earlier in the list, so by now they have been bred too.
            let [one, other] = recipe.parents.map(|parent| Crop::ALL[parent]);
            assert!(farm.known(one) && farm.known(other));
            assert!(farm.outcome().0.len() > 1);
            assert_eq!(offspring(other, one), Some(child));
            assert_eq!(breed(&mut farm, one, other), child);
        }
        assert!(Crop::ALL.into_iter().all(|crop| farm.known(crop)));
    }

    #[test]
    fn a_pair_gives_its_strain_about_as_often_as_it_says() {
        let (one, other) = (Crop::Radish, Crop::TideCitrus);
        let child = offspring(one, other).unwrap();
        let hits = (0..10_000)
            .filter(|&day| roll(day, one, other, 7) % 100 < odds(child, 100))
            .count();
        assert!((5_200..5_800).contains(&hits), "{hits} of 10000 at 55%");
    }

    #[test]
    fn an_unknown_strain_is_neither_named_nor_chosen() {
        let mut farm = Farm::default();
        farm.lab_action(Action::SetDonor(Crop::TideCitrus));
        assert_eq!(farm.outcome().0, "41–55% chance of a new strain · Rare");
        farm.lab_action(Action::SetMother(Crop::PaleLaurel));
        assert_eq!(farm.lab.parents(), (Crop::Radish, Crop::TideCitrus));
        farm.lab.known[Crop::PaleLaurel as usize] = true;
        assert_eq!(farm.outcome().0, "41–55% chance of Pale Laurel · Rare");
        // Choosing the other parent's strain swaps them.
        farm.lab_action(Action::SetMother(Crop::TideCitrus));
        assert_eq!(farm.lab.parents(), (Crop::TideCitrus, Crop::Radish));
        assert_eq!(farm.next_known(Crop::HangKrarok), Crop::PaleLaurel);
        assert_eq!(farm.next_known(Crop::PaleLaurel), Crop::Radish);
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
    }
}
