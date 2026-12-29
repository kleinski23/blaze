//! Breeding. Two parent strains and up to two things mixed in are left under the bell for a
//! night. By morning there is a chance of a strain that no shop sells, and otherwise more
//! seeds of both parents and perhaps a stronger line.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Crop, Farm, species::Rarity, strain::Bred};

/// Seeds of each parent a cross gives back.
const SEEDS: u32 = 2;
/// Seeds of a bred strain it gives instead.
const RARE_SEEDS: u32 = 3;
/// Seeds wildflowers add, for the bees they bring.
const MORE_SEEDS: u32 = 2;
/// The best a trait gets, shown as V.
const BEST: u8 = 4;
const GRADES: [&str; 5] = ["I", "II", "III", "IV", "V"];

/// Chances out of a hundred of a bred strain: from any two, and from the pair that favours one.
const ANY_PAIR: u32 = 6;
const RIGHT_PAIR: u32 = 25;
/// What sea glass adds, and what each night without one adds, until one comes.
const GLASS: u32 = 10;
const EACH_MISS: u32 = 5;
const MOST: u32 = 80;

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

/// Something mixed in with a cross.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Extra {
    Kelp,
    Shell,
    Egg,
    Flowers,
    Glass,
}

impl Extra {
    /// In the order of the boxes on the table.
    pub(super) const ALL: [Self; 5] = [
        Self::Kelp,
        Self::Shell,
        Self::Egg,
        Self::Flowers,
        Self::Glass,
    ];

    pub(super) fn name(self) -> &'static str {
        ["Kelp", "Fan shell", "Egg", "Wildflowers", "Sea glass"][self as usize]
    }

    /// What it does to the cross.
    pub(super) fn does(self) -> &'static str {
        ["Speed", "Yield", "Potency", "More seeds", "Rare strain"][self as usize]
    }

    /// The trait it brings on, in the order of `Traits::all`.
    fn brings(self) -> Option<usize> {
        match self {
            Self::Shell => Some(0),
            Self::Kelp => Some(1),
            Self::Egg => Some(2),
            Self::Flowers | Self::Glass => None,
        }
    }
}

type Mix = [Option<Extra>; 2];

/// The same day and parents always roll the same, so reloading a save cannot reroll a cross.
fn roll(day: u32, a: Crop, b: Crop, which: u32) -> u32 {
    let mut roll = day
        .wrapping_mul(2_654_435_761)
        .wrapping_add((a as u32 * 1024 + b as u32 * 16 + which).wrapping_mul(40_503));
    roll ^= roll >> 15;
    roll = roll.wrapping_mul(2_246_822_519);
    roll ^ (roll >> 13)
}

/// A cross left overnight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cross {
    parents: [Crop; 2],
    day: u32,
    mix: Mix,
}

impl Cross {
    fn has(self, extra: Extra) -> bool {
        self.mix.contains(&Some(extra))
    }
}

/// What came of a cross.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Outcome {
    /// The strain standing under the bell.
    pub(super) crop: Crop,
    /// The parents, whose seeds these are, unless a bred strain came up.
    pub(super) parents: [Crop; 2],
    pub(super) seeds: u32,
    pub(super) rare: bool,
    /// Whether this strain was never bred before.
    pub(super) first: bool,
    /// The line of `crop` afterwards, and whether that is better than it was.
    pub(super) line: Traits,
    pub(super) stronger: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Lab {
    /// What each strain's line carries, in `Crop` order.
    #[serde(default, with = "super::strain::by_strain")]
    pub(super) lines: [Traits; Crop::COUNT],
    /// The cross under way: its parents and the day it was made.
    #[serde(default)]
    brewing: Option<(Crop, Crop, u32)>,
    /// What was mixed in with it.
    #[serde(default)]
    mixed: Mix,
    /// Crosses since the last bred strain.
    #[serde(default)]
    misses: u32,
    /// How often each strain was bred.
    #[serde(default, with = "super::strain::by_strain")]
    bred: [u32; Crop::COUNT],
    /// Bred strains the player has had seeds of, from here or from the wild.
    #[serde(default, with = "super::strain::by_strain")]
    pub(super) known: [bool; Crop::COUNT],
    /// What is in the pots and on the dishes, before it is bred.
    #[serde(skip)]
    pub(super) pots: [Option<Crop>; 2],
    #[serde(skip)]
    pub(super) dishes: Mix,
    /// The plant just uncovered, until the table is used again.
    #[serde(skip)]
    pub(super) shown: Option<Outcome>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Action {
    /// Puts a strain in a free pot, or takes it out again.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Seed(usize),
    /// Puts a strain in one of the pots.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Put(usize, usize),
    /// Empties a pot or a dish.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Pot(usize),
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Dish(usize),
    /// Mixes something in, or takes it out again.
    Mix(usize),
    /// The next strain there are seeds of, for keys.
    Next(usize),
    /// Breeds what is on the table, or uncovers what was bred.
    Breed,
    Close,
}

impl Lab {
    pub(super) fn traits(self, crop: Crop) -> Traits {
        self.lines[crop as usize]
    }

    pub(super) fn brewing(self) -> bool {
        self.brewing.is_some()
    }

    pub(super) fn ready(self, day: u32) -> bool {
        self.brewing.is_some_and(|(.., made)| day > made)
    }

    /// Whether a strain has been bred here before.
    pub(super) fn has_bred(self, crop: Crop) -> bool {
        self.bred[crop as usize] > 0
    }

    /// The plants to show in the pots.
    pub(super) fn parents(self) -> [Option<Crop>; 2] {
        self.brewing
            .map_or(self.pots, |(a, b, _)| [Some(a), Some(b)])
    }

    /// The chance out of a hundred that what is on the table gives a bred strain.
    pub(super) fn chance(self) -> Option<u32> {
        let [Some(a), Some(b)] = self.pots else {
            return None;
        };
        Some(self.odds(Cross {
            parents: [a, b],
            day: 0,
            mix: self.dishes,
        }))
    }

    fn odds(self, cross: Cross) -> u32 {
        let [a, b] = cross.parents;
        let pair = if favoured(a, b).is_some() {
            RIGHT_PAIR
        } else {
            ANY_PAIR
        };
        let lines = u32::from(self.traits(a).total() + self.traits(b).total()) / 2;
        let glass = if cross.has(Extra::Glass) { GLASS } else { 0 };
        (pair + lines + glass + self.misses * EACH_MISS).min(MOST)
    }

    /// How rare a strain the pots favour is, if it was never bred. The table hints at it.
    pub(super) fn hint(self) -> Option<Rarity> {
        let [Some(a), Some(b)] = self.pots else {
            return None;
        };
        favoured(a, b)
            .filter(|crop| !self.has_bred(*crop))
            .and_then(rarity)
    }

    /// What the cross under way has come to. Known from the start and told in the morning.
    pub(super) fn outcome(self) -> Option<Outcome> {
        let (a, b, day) = self.brewing?;
        let cross = Cross {
            parents: [a, b],
            day,
            mix: self.mixed,
        };
        let more = if cross.has(Extra::Flowers) {
            MORE_SEEDS
        } else {
            0
        };
        if roll(day, a, b, 7) % 100 < self.odds(cross) {
            let crop = self.sport(cross);
            return Some(Outcome {
                crop,
                parents: cross.parents,
                seeds: RARE_SEEDS + more,
                rare: true,
                first: !self.has_bred(crop),
                line: self.traits(crop),
                stronger: false,
            });
        }
        // The weaker line takes after the other, and never loses what it has.
        let (crop, other) = if self.traits(b).total() < self.traits(a).total() {
            (b, a)
        } else {
            (a, b)
        };
        let (old, model) = (self.traits(crop), self.traits(other));
        let mut line = old.all();
        for (i, grade) in line.iter_mut().enumerate() {
            let luck = roll(day, a, b, i as u32);
            let brought = cross
                .mix
                .iter()
                .flatten()
                .any(|extra| extra.brings() == Some(i));
            let better = u8::from((luck >> 1) % 100 < if brought { 75 } else { 20 });
            let from = if luck & 1 == 0 {
                *grade
            } else {
                model.all()[i]
            };
            *grade = (from + better).clamp(*grade, BEST);
        }
        let line = Traits::of(line);
        Some(Outcome {
            crop,
            parents: cross.parents,
            seeds: SEEDS + more,
            rare: false,
            first: false,
            line,
            stronger: line != old,
        })
    }

    /// Which bred strain comes up: the one the pair favours, or else a surprise no more than a
    /// step rarer than the rarer parent, sooner one that was never bred.
    fn sport(self, cross: Cross) -> Crop {
        let [a, b] = cross.parents;
        if let Some(crop) = favoured(a, b) {
            return crop;
        }
        let best = |crop| rarity(crop).map_or(0, |rarity| rarity as usize - 1);
        let reach = Rarity::Rare as usize + best(a).max(best(b));
        let weight = |crop: Crop| match rarity(crop) {
            Some(rarity) if rarity as usize <= reach && !cross.parents.contains(&crop) => {
                let odds = [0, 0, 12, 5, 2][rarity as usize];
                if self.has_bred(crop) { odds } else { odds * 3 }
            }
            _ => 0,
        };
        let all: u32 = Crop::ALL.into_iter().map(weight).sum();
        let mut left = roll(cross.day, a, b, 9) % all.max(1);
        Crop::ALL
            .into_iter()
            .find(|crop| match left.checked_sub(weight(*crop)) {
                Some(rest) => {
                    left = rest;
                    false
                }
                None => true,
            })
            .unwrap_or(Crop::PaleLaurel)
    }

    /// Keeps a loaded lab within what can be shown.
    pub(super) fn clamped(mut self) -> Self {
        self.lines = self
            .lines
            .map(|line| Traits::of(line.all().map(|grade| grade.min(BEST))));
        self.misses = self.misses.min(MOST);
        self
    }
}

pub(super) fn rarity(crop: Crop) -> Option<Rarity> {
    crop.strain().bred.as_ref().map(|bred: &Bred| bred.rarity)
}

/// The bred strain these two favour.
fn favoured(a: Crop, b: Crop) -> Option<Crop> {
    Crop::ALL
        .into_iter()
        .find(|crop| crop.strain().springs_from(a, b))
}

impl Farm {
    /// Whether the player has met a strain: it is on sale, or they have had its seeds.
    pub(super) fn known(&self, crop: Crop) -> bool {
        let i = crop as usize;
        i < Crop::SOLD || self.lab.known[i] || self.lab.has_bred(crop) || self.market.seeds[i] > 0
    }

    /// The known strain after `crop`, round to the first again.
    pub(super) fn next_known(&self, crop: Crop) -> Crop {
        (1..=Crop::COUNT)
            .map(|step| Crop::ALL[(crop as usize + step) % Crop::COUNT])
            .find(|&next| self.known(next))
            .unwrap_or(crop)
    }

    /// Whether the farmer stands outside at a breeding table.
    pub(super) fn near_lab(&self, at: Vec2) -> bool {
        !self.is_indoors()
            && self
                .yard
                .breeding_tables()
                .any(|table| table.translation.xz().distance(at) < 2.2)
    }

    pub(super) fn open_bench(&mut self) {
        self.clear_shown();
        self.message = "";
        self.bench = true;
    }

    /// What pressing F at the table would do now.
    pub(super) fn lab_label(&self) -> &'static str {
        if self.lab.ready(self.day) {
            "Lift the bell"
        } else if self.lab.brewing() {
            "Ready tomorrow"
        } else {
            "Breed"
        }
    }

    /// How many there are of something to mix in.
    pub(super) fn extra_stock(&self, extra: Extra) -> u32 {
        match extra {
            Extra::Kelp => self.finds.kelp,
            Extra::Shell => self.finds.shells,
            Extra::Egg => self.coop.eggs,
            Extra::Flowers => u32::from(self.flowers),
            Extra::Glass => self.finds.glass,
        }
    }

    pub(super) fn lab_action(&mut self, action: Action) {
        self.message = "";
        if self.lab.brewing() {
            match action {
                Action::Breed => self.uncover(),
                Action::Close => (),
                _ => self.message = "A cross is already under the bell.",
            }
            return;
        }
        match action {
            Action::Seed(index) => {
                let Some(&crop) = Crop::ALL.get(index) else {
                    return;
                };
                self.clear_shown();
                if let Some(pot) = self.lab.pots.iter().position(|pot| *pot == Some(crop)) {
                    self.lab.pots[pot] = None;
                } else if self.market.seeds[index] == 0 {
                    self.message = "No seeds of that strain.";
                } else {
                    // With both pots full, the second is replaced.
                    let free = self.lab.pots.iter().position(Option::is_none).unwrap_or(1);
                    self.lab.pots[free] = Some(crop);
                }
            }
            Action::Put(pot, index) => {
                let Some(&crop) = Crop::ALL.get(index) else {
                    return;
                };
                self.clear_shown();
                if self.market.seeds[index] == 0 {
                    self.message = "No seeds of that strain.";
                    return;
                }
                let pot = pot.min(1);
                // Moved over from the other pot, the two change places.
                if self.lab.pots[1 - pot] == Some(crop) {
                    self.lab.pots[1 - pot] = self.lab.pots[pot];
                }
                self.lab.pots[pot] = Some(crop);
            }
            Action::Next(pot) => {
                self.clear_shown();
                let other = self.lab.pots[1 - pot];
                let from = self.lab.pots[pot].map_or(Crop::COUNT - 1, |crop| crop as usize);
                self.lab.pots[pot] = (1..=Crop::COUNT)
                    .map(|step| Crop::ALL[(from + step) % Crop::COUNT])
                    .find(|crop| self.market.seeds[*crop as usize] > 0 && Some(*crop) != other);
            }
            Action::Pot(pot) => {
                self.clear_shown();
                self.lab.pots[pot.min(1)] = None;
            }
            Action::Dish(dish) => {
                self.clear_shown();
                self.lab.dishes[dish.min(1)] = None;
            }
            Action::Mix(index) => {
                let Some(&extra) = Extra::ALL.get(index) else {
                    return;
                };
                self.clear_shown();
                let dishes = self.lab.dishes;
                if let Some(dish) = dishes.iter().position(|dish| *dish == Some(extra)) {
                    self.lab.dishes[dish] = None;
                } else if self.extra_stock(extra) == 0 {
                    self.message = "None left.";
                } else {
                    let free = dishes.iter().position(Option::is_none).unwrap_or(1);
                    self.lab.dishes[free] = Some(extra);
                }
            }
            // With the last plant still out, this clears the table for the next cross.
            Action::Breed if self.lab.shown.is_some() => self.clear_shown(),
            Action::Breed => self.cross(),
            Action::Close => (),
        }
    }

    /// Puts away what was uncovered, and whatever there is no more of.
    fn clear_shown(&mut self) {
        self.lab.shown = None;
        for pot in 0..2 {
            if self.lab.pots[pot].is_some_and(|crop| self.market.seeds[crop as usize] == 0) {
                self.lab.pots[pot] = None;
            }
            if self.lab.dishes[pot].is_some_and(|extra| self.extra_stock(extra) == 0) {
                self.lab.dishes[pot] = None;
            }
        }
    }

    fn cross(&mut self) {
        self.clear_shown();
        let [Some(a), Some(b)] = self.lab.pots else {
            self.message = "Choose two strains.";
            return;
        };
        for crop in [a, b] {
            self.market.seeds[crop as usize] -= 1;
        }
        for extra in self.lab.dishes.into_iter().flatten() {
            match extra {
                Extra::Kelp => self.finds.kelp -= 1,
                Extra::Shell => self.finds.shells -= 1,
                Extra::Egg => self.coop.eggs -= 1,
                Extra::Flowers => self.flowers -= 1,
                Extra::Glass => self.finds.glass -= 1,
            }
        }
        self.lab.brewing = Some((a, b, self.day));
        self.lab.mixed = std::mem::take(&mut self.lab.dishes);
        self.message = "Under the bell until morning.";
    }

    fn uncover(&mut self) {
        if !self.lab.ready(self.day) {
            self.message = "Ready tomorrow.";
            return;
        }
        let Some(outcome) = self.lab.outcome() else {
            return;
        };
        let kinds: &[Crop] = if outcome.rare {
            &[outcome.crop]
        } else {
            &outcome.parents
        };
        // A full pouch leaves the cross waiting rather than losing seeds.
        if kinds.iter().any(|crop| {
            self.market.seeds[*crop as usize]
                .checked_add(outcome.seeds)
                .is_none()
        }) {
            self.message = "Seed pouch full. Plant a seed first.";
            return;
        }
        for crop in kinds {
            self.market.seeds[*crop as usize] += outcome.seeds;
        }
        self.lab.brewing = None;
        self.lab.mixed = [None; 2];
        self.lab.pots = outcome.parents.map(Some);
        self.lab.shown = Some(outcome);
        if outcome.rare {
            self.lab.misses = 0;
            self.lab.known[outcome.crop as usize] = true;
            let bred = &mut self.lab.bred[outcome.crop as usize];
            *bred = bred.saturating_add(1);
            self.message = if outcome.first {
                "A new strain."
            } else {
                "A bred strain came up."
            };
        } else {
            self.lab.misses = self.lab.misses.saturating_add(1);
            self.lab.lines[outcome.crop as usize] = outcome.line;
            self.message = if outcome.stronger {
                "A stronger line."
            } else {
                "More seeds of both."
            };
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_strain_is_known_once_there_were_seeds_of_it() {
        let mut farm = Farm::default();
        assert_eq!(farm.next_known(Crop::HangKrarok), Crop::Radish);
        farm.lab.known[Crop::Glacier as usize] = true;
        assert_eq!(farm.next_known(Crop::HangKrarok), Crop::Glacier);
        assert_eq!(farm.next_known(Crop::Glacier), Crop::Radish);
        // A save from the first breeding lab, with its parents, craft and known strains.
        let old = r#"{"lines":{},"known":{"base:glacier":true},"mother":"base:blue_dream","donor":"base:og_kush",
            "brewing":["base:blue_dream","base:og_kush",3],"crafting":false,"score":80}"#;
        let lab: Lab = serde_json::from_str(old).expect("the old lab loads");
        assert!(lab.known[Crop::Glacier as usize] && lab.ready(4));
    }

    use super::*;

    fn stocked() -> Farm {
        let mut farm = Farm::default();
        farm.market.seeds = [90; Crop::COUNT];
        farm.finds.kelp = 40;
        farm.finds.glass = 40;
        farm
    }

    fn breed(farm: &mut Farm, a: Crop, b: Crop) -> Outcome {
        farm.lab.pots = [Some(a), Some(b)];
        farm.lab_action(Action::Breed);
        assert!(farm.lab.brewing());
        farm.day += 1;
        farm.lab_action(Action::Breed);
        let outcome = farm.lab.shown.unwrap();
        farm.lab_action(Action::Breed);
        outcome
    }

    #[test]
    fn a_cross_takes_its_seeds_and_mix_and_waits_a_night() {
        let mut farm = stocked();
        farm.lab_action(Action::Breed);
        assert!(!farm.lab.brewing(), "nothing in the pots");
        farm.lab_action(Action::Seed(0));
        farm.lab_action(Action::Seed(1));
        farm.lab_action(Action::Mix(0));
        farm.lab_action(Action::Mix(4));
        farm.lab_action(Action::Mix(4));
        assert_eq!(farm.lab.dishes, [Some(Extra::Kelp), None]);
        farm.lab_action(Action::Breed);
        assert_eq!(farm.market.seeds[..2], [89, 89]);
        assert_eq!((farm.finds.kelp, farm.finds.glass), (39, 40));
        farm.lab_action(Action::Breed);
        assert!(farm.lab.brewing(), "not before morning");
        farm.lab_action(Action::Seed(3));
        assert_eq!(farm.lab.parents(), [Some(Crop::Radish), Some(Crop::Bean)]);
        farm.day += 1;
        let foretold = farm.lab.outcome();
        farm.lab_action(Action::Breed);
        assert_eq!(farm.lab.shown, foretold);
        assert!(!farm.lab.brewing());
    }

    #[test]
    fn a_strain_goes_in_one_pot_and_out_again() {
        let mut farm = stocked();
        farm.market.seeds[2] = 0;
        for index in [0, 2, 0, 5, 6, 7] {
            farm.lab_action(Action::Seed(index));
        }
        assert_eq!(
            farm.lab.pots,
            [Some(Crop::PineRidge), Some(Crop::HangKrarok)]
        );
        farm.lab_action(Action::Pot(0));
        farm.lab_action(Action::Next(0));
        assert_eq!(farm.lab.pots[0], Some(Crop::Radish));
        farm.lab_action(Action::Next(0));
        farm.lab_action(Action::Next(0));
        assert_eq!(
            farm.lab.pots[0],
            Some(Crop::TideCitrus),
            "past the empty pouch"
        );
    }

    #[test]
    fn plain_crosses_give_seeds_back_and_never_weaken_a_line() {
        let mut farm = stocked();
        let mut best = 0;
        for _ in 0..40 {
            farm.lab.misses = 0;
            let before = farm.market.seeds;
            let outcome = breed(&mut farm, Crop::Radish, Crop::Bean);
            if !outcome.rare {
                assert_eq!(farm.market.seeds[0], before[0] - 1 + SEEDS);
                assert_eq!(farm.market.seeds[1], before[1] - 1 + SEEDS);
            }
            let total = farm.lab.traits(Crop::Radish).total() + farm.lab.traits(Crop::Bean).total();
            assert!(total >= best);
            best = total;
        }
        assert!(best > 4, "forty crosses gain something");
    }

    #[test]
    fn the_odds_climb_with_every_miss_until_a_strain_is_bred() {
        let mut farm = stocked();
        let mut waits = Vec::new();
        let mut wait = 0;
        for _ in 0..400 {
            farm.market.seeds = [90; Crop::COUNT];
            farm.lab.lines = default();
            farm.lab.pots = [Some(Crop::Radish), Some(Crop::Bean)];
            assert_eq!(
                farm.lab.chance(),
                Some((ANY_PAIR + wait * EACH_MISS).min(MOST))
            );
            wait += 1;
            if breed(&mut farm, Crop::Radish, Crop::Bean).rare {
                waits.push(wait);
                wait = 0;
            }
        }
        let mean = waits.iter().sum::<u32>() as f32 / waits.len() as f32;
        assert!((3.0..7.0).contains(&mean), "{mean} nights between finds");
        assert!(waits.iter().all(|wait| *wait < 20), "{waits:?}");
    }

    #[test]
    fn the_right_pair_gives_its_strain_and_others_stay_within_a_step() {
        let lab = Lab::default();
        for crop in Crop::ALL.into_iter().skip(Crop::SOLD) {
            let pair = Crop::ALL
                .into_iter()
                .flat_map(|a| Crop::ALL.map(|b| (a, b)));
            let (a, b) = pair
                .into_iter()
                .find(|(a, b)| crop.strain().springs_from(*a, *b))
                .expect("every bred strain can be reached");
            assert_eq!(favoured(b, a), Some(crop), "no two share a pair");
            let mut pots = lab;
            pots.pots = [Some(a), Some(b)];
            assert_eq!(pots.chance(), Some(RIGHT_PAIR));
            assert_eq!(pots.hint(), rarity(crop));
            pots.bred[crop as usize] = 1;
            assert_eq!(pots.hint(), None);
        }
        for day in 0..300 {
            let cross = |a, b| Cross {
                parents: [a, b],
                day,
                mix: default(),
            };
            let plain = lab.sport(cross(Crop::Radish, Crop::Bean));
            assert_eq!(rarity(plain), Some(Rarity::Rare));
            let next = lab.sport(cross(Crop::PaleLaurel, Crop::Bean));
            assert!(next != Crop::PaleLaurel && rarity(next) <= Some(Rarity::Epic));
        }
    }

    #[test]
    fn a_cross_from_before_the_table_can_still_be_collected() {
        let old = r#"{"lines":[],"mother":"base:og_kush","donor":"base:blue_dream",
            "brewing":["base:og_kush","base:blue_dream",3],"score":70}"#
            .replace("\"lines\":[],", "");
        let lab: Lab = serde_json::from_str(&old).unwrap();
        let mut farm = stocked();
        farm.lab = lab.clamped();
        farm.day = 4;
        farm.lab_action(Action::Breed);
        assert!(farm.lab.shown.is_some() && !farm.lab.brewing());
    }

    fn default<T: Default>() -> T {
        T::default()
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

    #[test]
    fn a_packet_dropped_on_a_pot_goes_in_that_one() {
        let mut farm = stocked();
        farm.market.seeds[2] = 0;
        farm.lab_action(Action::Put(1, 0));
        farm.lab_action(Action::Put(0, 2));
        assert_eq!(farm.lab.pots, [None, Some(Crop::Radish)]);
        farm.lab_action(Action::Put(0, 1));
        farm.lab_action(Action::Put(0, 0));
        assert_eq!(farm.lab.pots, [Some(Crop::Radish), Some(Crop::Bean)]);
    }
}
