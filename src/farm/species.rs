//! Every fish that can be caught. Saves index fish by their place here, so only add to the end.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub(super) enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    pub(super) const fn name(self) -> &'static str {
        ["Common", "Uncommon", "Rare", "Epic", "Legendary"][self as usize]
    }

    pub(super) fn from_name(name: &str) -> Option<Self> {
        [
            Self::Common,
            Self::Uncommon,
            Self::Rare,
            Self::Epic,
            Self::Legendary,
        ]
        .into_iter()
        .find(|rarity| rarity.name() == name)
    }

    /// How often one bites, against the other fish at the same spot.
    pub(super) const fn odds(self) -> f32 {
        [100.0, 40.0, 14.0, 4.0, 1.0][self as usize]
    }
}

/// How a hooked fish fights.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Temper {
    /// Short, mild tugs.
    Steady,
    /// Sharp runs, one after another.
    Darter,
    /// Long, heavy pulls for the bottom.
    Diver,
    /// Runs, and jumps clear of the water between them.
    Leaper,
}

pub(super) struct Species {
    pub(super) name: &'static str,
    /// Species with similar silhouettes share a mesh.
    #[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
    pub(super) model: &'static str,
    pub(super) portrait: &'static str,
    pub(super) rarity: Rarity,
    pub(super) temper: Temper,
    /// Lightest and heaviest, in grams.
    pub(super) grams: (u32, u32),
    /// Coins for one of middling size.
    pub(super) price: u32,
    /// Where it lives: shore, coastal, offshore, deep.
    pub(super) waters: [bool; 4],
}

pub(super) const COUNT: usize = 48;

macro_rules! species {
    ($name:literal, $model:literal, $rarity:ident, $temper:ident, $low:literal..$high:literal, $price:literal, $waters:expr $(, $portrait:literal)?) => {
        Species {
            name: $name,
            model: $model,
            portrait: species!(@portrait $model $(, $portrait)?),
            rarity: Rarity::$rarity,
            temper: Temper::$temper,
            grams: ($low, $high),
            price: $price,
            waters: $waters,
        }
    };
    (@portrait $model:literal) => { $model };
    (@portrait $model:literal, $portrait:literal) => { $portrait };
}

const Y: bool = true;
const N: bool = false;

pub(super) const SPECIES: [Species; COUNT] = [
    species!(
        "Perch",
        "perch",
        Common,
        Steady,
        200..1_400,
        6,
        [Y, Y, N, N]
    ),
    species!(
        "Mackerel",
        "mackerel",
        Common,
        Darter,
        300..1_600,
        9,
        [N, Y, Y, N]
    ),
    species!(
        "Snapper",
        "snapper",
        Uncommon,
        Diver,
        1_000..7_000,
        14,
        [N, N, Y, N]
    ),
    species!(
        "Sardine",
        "sardine",
        Common,
        Steady,
        50..200,
        4,
        [Y, Y, N, N]
    ),
    species!(
        "Tilapia",
        "tilapia",
        Common,
        Steady,
        300..2_000,
        6,
        [Y, N, N, N]
    ),
    species!(
        "Catfish",
        "catfish",
        Uncommon,
        Diver,
        1_000..9_000,
        12,
        [Y, N, N, N]
    ),
    species!(
        "Barracuda",
        "barracuda",
        Rare,
        Darter,
        2_000..12_000,
        24,
        [N, N, Y, N]
    ),
    species!(
        "Grouper",
        "grouper",
        Rare,
        Diver,
        3_000..25_000,
        30,
        [N, N, N, Y]
    ),
    species!(
        "Mahi-mahi",
        "mahi",
        Rare,
        Leaper,
        4_000..18_000,
        34,
        [N, N, Y, Y]
    ),
    species!(
        "Yellowfin tuna",
        "tuna",
        Epic,
        Diver,
        15_000..90_000,
        70,
        [N, N, N, Y]
    ),
    species!(
        "Golden koi",
        "koi",
        Legendary,
        Leaper,
        2_000..12_000,
        140,
        [Y, N, N, N]
    ),
    species!(
        "Blue marlin",
        "marlin",
        Legendary,
        Leaper,
        60_000..300_000,
        220,
        [N, N, N, Y]
    ),
    // Save indices are permanent. Append new species after the original twelve.
    species!(
        "Bluegill",
        "perch",
        Common,
        Steady,
        90..850,
        5,
        [Y, N, N, N],
        "bluegill"
    ),
    species!(
        "Pumpkinseed",
        "perch",
        Common,
        Darter,
        80..510,
        5,
        [Y, N, N, N],
        "pumpkinseed"
    ),
    species!(
        "Brook trout",
        "mackerel",
        Uncommon,
        Leaper,
        250..2600,
        13,
        [Y, N, N, N],
        "brook-trout"
    ),
    species!(
        "Rainbow trout",
        "mackerel",
        Rare,
        Leaper,
        400..5600,
        24,
        [Y, N, N, N],
        "rainbow-trout"
    ),
    species!(
        "Copper carp",
        "tilapia",
        Common,
        Diver,
        900..10000,
        9,
        [Y, N, N, N],
        "copper-carp"
    ),
    species!(
        "Northern pike",
        "barracuda",
        Uncommon,
        Darter,
        1200..12000,
        16,
        [Y, N, N, N],
        "northern-pike"
    ),
    species!(
        "Largemouth bass",
        "grouper",
        Common,
        Leaper,
        600..5500,
        8,
        [Y, N, N, N],
        "largemouth-bass"
    ),
    species!(
        "Roach",
        "perch",
        Common,
        Steady,
        80..720,
        5,
        [Y, N, N, N],
        "roach"
    ),
    species!(
        "Walleye",
        "mackerel",
        Common,
        Diver,
        600..6800,
        8,
        [Y, N, N, N],
        "walleye"
    ),
    species!(
        "Crimson betta",
        "koi",
        Common,
        Darter,
        2..9,
        6,
        [Y, N, N, N],
        "crimson-betta"
    ),
    species!(
        "Silver arowana",
        "barracuda",
        Epic,
        Leaper,
        1800..6800,
        65,
        [Y, N, N, N],
        "silver-arowana"
    ),
    species!(
        "Blue discus",
        "tilapia",
        Epic,
        Diver,
        120..350,
        55,
        [Y, N, N, N],
        "blue-discus"
    ),
    species!(
        "Clownfish",
        "perch",
        Common,
        Darter,
        10..55,
        6,
        [N, Y, N, N],
        "clownfish"
    ),
    species!(
        "Blue tang",
        "tilapia",
        Uncommon,
        Darter,
        120..600,
        12,
        [N, Y, N, N],
        "blue-tang"
    ),
    species!(
        "Butterflyfish",
        "tilapia",
        Common,
        Steady,
        60..300,
        7,
        [N, Y, N, N],
        "butterflyfish"
    ),
    species!(
        "Purple angelfish",
        "koi",
        Epic,
        Diver,
        250..1100,
        56,
        [N, Y, Y, N],
        "purple-angelfish"
    ),
    species!(
        "Parrotfish",
        "grouper",
        Uncommon,
        Diver,
        500..4600,
        14,
        [N, Y, Y, N],
        "parrotfish"
    ),
    species!(
        "Pink wrasse",
        "snapper",
        Common,
        Steady,
        90..650,
        7,
        [N, Y, N, N],
        "pink-wrasse"
    ),
    species!(
        "Lionfish",
        "koi",
        Rare,
        Diver,
        200..1400,
        29,
        [N, Y, Y, N],
        "lionfish"
    ),
    species!(
        "Spotted puffer",
        "grouper",
        Uncommon,
        Steady,
        160..950,
        13,
        [N, Y, N, N],
        "spotted-puffer"
    ),
    species!(
        "Triggerfish",
        "tilapia",
        Uncommon,
        Darter,
        600..3700,
        15,
        [N, Y, Y, N],
        "triggerfish"
    ),
    species!(
        "Squirrelfish",
        "snapper",
        Common,
        Darter,
        90..530,
        7,
        [N, Y, N, N],
        "squirrelfish"
    ),
    species!(
        "Gold emperor",
        "perch",
        Rare,
        Diver,
        900..5000,
        31,
        [N, N, Y, N],
        "gold-emperor"
    ),
    species!(
        "Moorish idol",
        "koi",
        Legendary,
        Leaper,
        90..340,
        145,
        [N, Y, N, N],
        "moorish-idol"
    ),
    species!(
        "Yellow boxfish",
        "grouper",
        Rare,
        Steady,
        200..1400,
        26,
        [N, Y, N, N],
        "yellow-boxfish"
    ),
    species!(
        "Coral trout",
        "grouper",
        Rare,
        Darter,
        900..8500,
        33,
        [N, N, Y, N],
        "coral-trout"
    ),
    species!(
        "Flying fish",
        "sardine",
        Common,
        Leaper,
        100..620,
        8,
        [N, Y, Y, N],
        "flying-fish"
    ),
    species!(
        "Red salmon",
        "snapper",
        Uncommon,
        Leaper,
        1100..6500,
        17,
        [N, N, Y, N],
        "red-salmon"
    ),
    species!(
        "Sailfish",
        "marlin",
        Epic,
        Leaper,
        18000..78000,
        85,
        [N, N, N, Y],
        "sailfish"
    ),
    species!(
        "Wahoo",
        "barracuda",
        Rare,
        Darter,
        5000..35000,
        36,
        [N, N, Y, Y],
        "wahoo"
    ),
    species!(
        "Gold trevally",
        "tuna",
        Rare,
        Diver,
        1500..13000,
        32,
        [N, N, Y, Y],
        "gold-trevally"
    ),
    species!(
        "Orange roughy",
        "snapper",
        Uncommon,
        Steady,
        500..3500,
        18,
        [N, N, N, Y],
        "orange-roughy"
    ),
    species!(
        "Anglerfish",
        "grouper",
        Epic,
        Diver,
        700..8000,
        68,
        [N, N, N, Y],
        "anglerfish"
    ),
    species!(
        "Lanternfish",
        "sardine",
        Uncommon,
        Darter,
        15..140,
        16,
        [N, N, N, Y],
        "lanternfish"
    ),
    species!(
        "Dragonfish",
        "barracuda",
        Epic,
        Darter,
        120..900,
        72,
        [N, N, N, Y],
        "dragonfish"
    ),
    species!(
        "Moonfish",
        "tilapia",
        Legendary,
        Diver,
        12000..85000,
        205,
        [N, N, N, Y],
        "moonfish"
    ),
];

/// Which fish takes the hook. A long throw, rain and hidden water all favour the rarer ones.
/// `far` out on the sea jetty, mackerel and snapper come in among the shore fish.
pub(super) fn pick(
    water: usize,
    power: f32,
    rain: bool,
    hidden: bool,
    far: bool,
    roll: f32,
) -> usize {
    let odds = |species: &Species| {
        if !(species.waters[water] || far && matches!(species.portrait, "mackerel" | "snapper")) {
            return 0.0;
        }
        let rank = species.rarity as u8 as f32;
        let wet = if rain && species.rarity >= Rarity::Rare {
            1.8
        } else {
            1.0
        };
        let quiet = if hidden { 1.0 + rank * rank } else { 1.0 };
        species.rarity.odds() * (1.0 + power * rank * 0.4) * wet * quiet
    };
    let mut left = roll * SPECIES.iter().map(odds).sum::<f32>();
    let mut last = 0;
    for (index, species) in SPECIES.iter().enumerate() {
        let weight = odds(species);
        if weight > 0.0 {
            last = index;
            left -= weight;
            if left < 0.0 {
                break;
            }
        }
    }
    last
}

/// Heavy ones are rare.
pub(super) fn weigh(species: &Species, roll: f32) -> u32 {
    let (low, high) = species.grams;
    low + ((high - low) as f32 * roll.clamp(0.0, 1.0).powf(2.2)) as u32
}

/// From 0.6 of the price for the smallest to 1.6 for the largest.
pub(super) fn value(species: &Species, grams: u32) -> u32 {
    let (low, high) = species.grams;
    let size = u64::from(grams.clamp(low, high) - low) * 100 / u64::from(high - low);
    ((u64::from(species.price) * (60 + size) + 50) / 100) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_far_platforms_add_mackerel_and_snapper_to_the_shore_fish() {
        let mut seen = [false; COUNT];
        for step in 0..4000 {
            seen[pick(0, 1.0, false, false, true, step as f32 / 4000.0)] = true;
        }
        for (index, species) in SPECIES.iter().enumerate() {
            let added = matches!(species.name, "Mackerel" | "Snapper");
            assert_eq!(seen[index], species.waters[0] || added, "{}", species.name);
        }
    }

    #[test]
    fn every_water_offers_only_its_own_fish_and_all_of_them() {
        for water in 0..4 {
            let mut seen = [false; COUNT];
            for step in 0..4000 {
                seen[pick(water, 1.0, false, false, false, step as f32 / 4000.0)] = true;
            }
            for (index, species) in SPECIES.iter().enumerate() {
                assert_eq!(
                    seen[index], species.waters[water],
                    "{} at {water}",
                    species.name
                );
            }
        }
    }

    #[test]
    fn hidden_water_brings_up_rarer_fish() {
        let rares = |hidden| {
            (0..4000)
                .filter(|step| {
                    let index = pick(0, 0.5, false, hidden, false, *step as f32 / 4000.0);
                    SPECIES[index].rarity >= Rarity::Rare
                })
                .count()
        };
        assert!(rares(true) > rares(false) * 5);
    }

    #[test]
    fn heavier_fish_are_worth_more_and_every_fish_has_a_model() {
        for species in &SPECIES {
            let (low, high) = species.grams;
            assert_eq!(weigh(species, 0.0), low);
            assert_eq!(weigh(species, 1.0), high);
            assert!(value(species, high) > value(species, low));
            let art = format!("assets/farm/icons/catch/{}.webp", species.portrait);
            assert!(std::path::Path::new(&art).exists(), "{art}");
            let model = format!("assets/farm/catch/{}.glb", species.model);
            assert!(std::path::Path::new(&model).exists(), "{model}");
        }
    }
}
