//! What grows where: each wild plant's liking for damp, shade, the sea and a slope.

use bevy::prelude::*;

use super::{flora, ground::Ground, mottle, past_coast, relief, town};
use crate::farm;

/// How far from the pond, a ravine and the coast each is still felt.
const POND_REACH: f32 = 6.0;
const RAVINE_REACH: f32 = 4.0;
const SHORE_REACH: f32 = 6.0;
/// The shade of a tree of size one: full out to the first, gone by the second.
const CROWN: (f32, f32) = (1.0, 2.4);

/// What a spot is like, each from 0 to 1.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Spot {
    pub(super) damp: f32,
    pub(super) shade: f32,
    pub(super) shore: f32,
    pub(super) slope: f32,
}

/// Where a plant does best and how far from that it still grows.
struct Habit {
    name: &'static str,
    /// How common it is where everything suits it.
    common: f32,
    damp: (f32, f32),
    shade: (f32, f32),
    shore: (f32, f32),
    slope: (f32, f32),
}

const fn habit(
    name: &'static str,
    common: f32,
    damp: (f32, f32),
    shade: (f32, f32),
    shore: (f32, f32),
    slope: (f32, f32),
) -> Habit {
    Habit {
        name,
        common,
        damp,
        shade,
        shore,
        slope,
    }
}

/// Damp, shade, shore, slope.
const HABITS: [Habit; 16] = [
    // Anywhere, least of all in deep shade.
    habit("tuft", 3.0, (0.4, 1.0), (0.0, 1.2), (0.0, 1.1), (0.3, 1.2)),
    // Dry, open and salty ground.
    habit(
        "seed-grass",
        3.5,
        (0.2, 0.7),
        (0.0, 0.6),
        (1.0, 1.3),
        (0.4, 1.2),
    ),
    habit(
        "pebbles",
        1.2,
        (0.0, 0.7),
        (0.0, 1.2),
        (1.0, 1.1),
        (0.6, 1.2),
    ),
    // Sun.
    habit(
        "poppy",
        0.8,
        (0.1, 0.45),
        (0.0, 0.4),
        (0.2, 0.8),
        (0.3, 0.9),
    ),
    habit(
        "lavender",
        0.4,
        (0.0, 0.45),
        (0.0, 0.4),
        (0.3, 0.9),
        (0.7, 0.9),
    ),
    habit("daisy", 1.2, (0.4, 0.5), (0.0, 0.5), (0.0, 0.9), (0.0, 0.8)),
    habit(
        "bloom-bush",
        0.6,
        (0.4, 0.5),
        (0.1, 0.6),
        (0.0, 0.6),
        (0.0, 0.8),
    ),
    // Damp.
    habit(
        "buttercup",
        1.2,
        (0.8, 0.6),
        (0.0, 0.6),
        (0.0, 0.6),
        (0.0, 0.7),
    ),
    habit(
        "foxglove",
        0.6,
        (0.7, 0.55),
        (0.5, 0.7),
        (0.0, 0.5),
        (0.4, 0.9),
    ),
    // Shade.
    habit(
        "bluebell",
        1.2,
        (0.6, 0.6),
        (0.7, 0.75),
        (0.0, 0.5),
        (0.2, 0.9),
    ),
    habit("fern", 3.0, (0.9, 0.9), (1.0, 0.95), (0.0, 0.5), (0.4, 1.0)),
    habit(
        "toadstools",
        2.0,
        (0.6, 0.8),
        (1.0, 0.7),
        (0.0, 0.7),
        (0.0, 0.9),
    ),
    habit(
        "chanterelles",
        1.0,
        (0.7, 0.7),
        (1.0, 0.7),
        (0.0, 0.7),
        (0.3, 0.9),
    ),
    habit(
        "porcini",
        0.7,
        (0.4, 0.6),
        (1.0, 0.7),
        (0.0, 0.7),
        (0.0, 0.9),
    ),
    habit(
        "morels",
        0.7,
        (0.7, 0.6),
        (1.0, 0.7),
        (0.0, 0.7),
        (0.0, 0.9),
    ),
    habit(
        "parasols",
        0.7,
        (0.4, 0.6),
        (0.8, 0.7),
        (0.0, 0.7),
        (0.0, 0.9),
    ),
];

/// Too woody for the loose scatter; it only leads a clump.
const CLUMPS_ONLY: &str = "bloom-bush";

/// What grows together in one clump, the first at its middle.
const MIXES: [[&str; 3]; 10] = [
    ["fern", "tuft", "buttercup"],
    ["lavender", "poppy", "tuft"],
    ["daisy", "buttercup", "tuft"],
    ["poppy", "daisy", "seed-grass"],
    ["foxglove", "fern", "buttercup"],
    ["bloom-bush", "daisy", "buttercup"],
    ["seed-grass", "tuft", "daisy"],
    ["seed-grass", "pebbles", "tuft"],
    ["bluebell", "fern", "foxglove"],
    ["fern", "toadstools", "bluebell"],
];

impl Habit {
    fn suits(&self, spot: Spot) -> f32 {
        [
            (spot.damp, self.damp),
            (spot.shade, self.shade),
            (spot.shore, self.shore),
            (spot.slope, self.slope),
        ]
        .into_iter()
        .map(|(is, (best, spread))| (1.0 - ((is - best) / spread).powi(2)).max(0.0))
        .product()
    }
}

fn suits(name: &str, spot: Spot) -> f32 {
    HABITS
        .iter()
        .find(|habit| habit.name == name)
        .map_or(0.0, |habit| habit.suits(spot))
}

/// The choice that `roll`, from 0 to 1, lands on when each takes room by its weight.
fn pick<T: Copy>(choices: impl Iterator<Item = (T, f32)> + Clone, roll: f32) -> Option<T> {
    let mut left = roll * choices.clone().map(|(_, weight)| weight).sum::<f32>();
    choices
        .filter(|(_, weight)| *weight > 0.0)
        .find(|(_, weight)| {
            left -= weight;
            left < 0.0
        })
        .map(|(choice, _)| choice)
}

/// The single plant that comes up on `spot`.
pub(super) fn plant(spot: Spot, roll: f32) -> &'static str {
    let wild = HABITS
        .iter()
        .filter(|habit| habit.name != CLUMPS_ONLY)
        .map(|habit| (habit.name, habit.common * habit.suits(spot)));
    pick(wild, roll).unwrap_or("tuft")
}

/// The plants that come up together about `spot`.
pub(super) fn mix(spot: Spot, roll: f32) -> [&'static str; 3] {
    let mixes = MIXES.iter().map(|mix| {
        let fit: f32 = mix.iter().map(|name| suits(name, spot)).product();
        (*mix, fit)
    });
    pick(mixes, roll).unwrap_or(["tuft"; 3])
}

/// The trees as first planted, for the shade under them.
pub(super) struct Shade(Vec<(Vec2, f32)>);

impl Shade {
    pub(super) fn new(ground: &Ground) -> Self {
        Self(
            town::trees()
                .iter()
                .map(|&(x, z, size, ..)| (Vec2::new(x, z), size))
                .chain(flora::shelterbelt(ground).map(|(_, at, size)| (at, size)))
                .collect(),
        )
    }

    fn at(&self, at: Vec2) -> f32 {
        self.0
            .iter()
            .map(|(tree, size)| {
                let out = at.distance(*tree) / size;
                ((CROWN.1 - out) / (CROWN.1 - CROWN.0)).clamp(0.0, 1.0)
            })
            .fold(0.0, f32::max)
    }

    /// Read from the land as it was before build mode reshaped it, so that plants keep their kind.
    pub(super) fn spot(&self, at: Vec2) -> Spot {
        let near = |away: f32, reach: f32| (1.0 - away / reach).clamp(0.0, 1.0);
        let height = relief::natural_lift(at.x, at.y);
        let water = near(-farm::pond::within(at), POND_REACH)
            .max(0.7 * near(relief::to_ravine(at), RAVINE_REACH));
        let shade = self.at(at);
        // Broad damp and dry patches, wetter in hollows and shade, drier up high.
        let soil = 0.12 + 0.4 * mottle(at.x * 0.16 + 31.0, at.y * 0.16) + 0.15 * shade
            - 0.25 * height.clamp(-1.0, 1.0);
        const STEP: f32 = 0.3;
        let rise = Vec2::new(
            relief::natural_lift(at.x + STEP, at.y) - relief::natural_lift(at.x - STEP, at.y),
            relief::natural_lift(at.x, at.y + STEP) - relief::natural_lift(at.x, at.y - STEP),
        ) / (2.0 * STEP);
        Spot {
            damp: soil.max(water).clamp(0.0, 1.0),
            shade,
            shore: near(-past_coast(at.x, at.y), SHORE_REACH),
            slope: rise.length().min(1.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MUSHROOMS: [&str; 5] = [
        "toadstools",
        "chanterelles",
        "porcini",
        "morels",
        "parasols",
    ];

    fn share(spot: Spot, names: &[&str]) -> f32 {
        let rolls = 1000;
        let hits = (0..rolls)
            .filter(|i| names.contains(&plant(spot, *i as f32 / rolls as f32)))
            .count();
        hits as f32 / rolls as f32
    }

    #[test]
    fn each_kind_of_ground_grows_its_own_plants() {
        let sun = Spot {
            damp: 0.3,
            ..default()
        };
        let wood = Spot {
            damp: 0.5,
            shade: 1.0,
            ..default()
        };
        let bank = Spot {
            damp: 0.95,
            ..default()
        };
        let beach = Spot {
            damp: 0.2,
            shore: 0.85,
            ..default()
        };
        assert_eq!(share(sun, &MUSHROOMS), 0.0);
        assert!(share(wood, &MUSHROOMS) > 0.4);
        assert!(share(wood, &["fern"]) > 0.1);
        assert_eq!(share(wood, &["poppy", "daisy", "lavender"]), 0.0);
        assert!(share(bank, &["buttercup", "fern", "foxglove"]) > 0.3);
        assert_eq!(share(bank, &["poppy", "lavender"]), 0.0);
        assert!(share(beach, &["seed-grass", "pebbles"]) > 0.6);
        assert!(share(sun, &["poppy", "daisy"]) > share(beach, &["poppy", "daisy"]));
    }

    #[test]
    fn every_mix_is_known_and_grows_somewhere() {
        let steps = [0.0, 0.25, 0.5, 0.75, 1.0];
        for mix in MIXES {
            let grows = steps.iter().any(|&damp| {
                steps.iter().any(|&shade| {
                    steps.iter().any(|&shore| {
                        let spot = Spot {
                            damp,
                            shade,
                            shore,
                            ..default()
                        };
                        mix.iter().all(|name| suits(name, spot) > 0.1)
                    })
                })
            });
            assert!(grows, "{mix:?}");
        }
    }
}
