//! Land raised and dug from build mode, a level to a hex: hills, mountains, water and
//! islands. Between hex middles the ground runs straight, so one step is a slope to walk
//! and two are a cliff.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{
        RwLock,
        atomic::{AtomicBool, Ordering},
    },
};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::mottle;
use crate::farm::{PLOT_ORIGIN, grid};

/// The height of one level.
pub(crate) const STEP: f32 = 0.6;
pub(crate) const HIGHEST: i8 = 5;
/// The level of dug ground, under water.
pub(crate) const WATER: i8 = -1;
const BED: f32 = -0.75;
/// As many hexes as one save keeps.
const MOST: usize = 4000;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Vec<(i16, i16, i8)>", into = "Vec<(i16, i16, i8)>")]
pub(crate) struct Sculpt {
    levels: BTreeMap<(i16, i16), i8>,
    /// Hexes with a boulder stacked in the water.
    rocks: BTreeSet<(i16, i16)>,
}

/// How a boulder is written among the levels, so older saves read as they did.
const ROCK: i8 = -2;

impl From<Vec<(i16, i16, i8)>> for Sculpt {
    fn from(list: Vec<(i16, i16, i8)>) -> Self {
        let mut sculpt = Self::default();
        for (x, y, level) in list.into_iter().take(MOST) {
            if level == ROCK {
                sculpt.rocks.insert((x, y));
            } else {
                sculpt.levels.insert((x, y), level.clamp(WATER, HIGHEST));
            }
        }
        sculpt
    }
}

impl From<Sculpt> for Vec<(i16, i16, i8)> {
    fn from(sculpt: Sculpt) -> Self {
        sculpt
            .levels
            .into_iter()
            .map(|((x, y), level)| (x, y, level))
            .chain(sculpt.rocks.into_iter().map(|(x, y)| (x, y, ROCK)))
            .collect()
    }
}

fn key(cell: IVec2) -> (i16, i16) {
    (cell.x as i16, cell.y as i16)
}

/// The four cell middles about `at`, and how much each has to say there.
fn about(at: Vec2) -> [(IVec2, f32); 4] {
    let from = at - PLOT_ORIGIN;
    let near = grid::cell_at(from);
    let out = (from - grid::center(near)) / grid::SIZE;
    let step = IVec2::new(out.x.signum() as i32, out.y.signum() as i32);
    let Vec2 { x: u, y: v } = out.abs();
    [
        (near, (1.0 - u) * (1.0 - v)),
        (near + step * IVec2::X, u * (1.0 - v)),
        (near + step * IVec2::Y, (1.0 - u) * v),
        (near + step, u * v),
    ]
}

impl Sculpt {
    pub(crate) fn is_empty(&self) -> bool {
        self.levels.is_empty() && self.rocks.is_empty()
    }

    pub(crate) fn rock(&self, cell: IVec2) -> bool {
        self.rocks.contains(&key(cell))
    }

    pub(crate) fn rocks(&self) -> impl Iterator<Item = IVec2> + '_ {
        self.rocks
            .iter()
            .map(|&(x, y)| IVec2::new(x.into(), y.into()))
    }

    /// Stacks or lifts the boulder on a hex. Says whether there was room.
    /// Takes down every boulder that `keep` turns away.
    pub(crate) fn retain_rocks(&mut self, keep: impl Fn(IVec2) -> bool) {
        self.rocks
            .retain(|&(x, y)| keep(IVec2::new(x.into(), y.into())));
    }

    pub(crate) fn set_rock(&mut self, cell: IVec2, stacked: bool) -> bool {
        if !stacked {
            self.rocks.remove(&key(cell));
        } else if self.levels.len() + self.rocks.len() < MOST {
            self.rocks.insert(key(cell));
        } else {
            return false;
        }
        true
    }

    pub(crate) fn level(&self, cell: IVec2) -> Option<i8> {
        self.levels.get(&key(cell)).copied()
    }

    /// Sets the hex's level, or gives it back to nature. Says whether there was room.
    pub(crate) fn set(&mut self, cell: IVec2, level: Option<i8>) -> bool {
        match level {
            Some(level)
                if self.levels.len() + self.rocks.len() < MOST
                    || self.levels.contains_key(&key(cell)) =>
            {
                self.levels.insert(key(cell), level.clamp(WATER, HIGHEST));
                true
            }
            Some(_) => false,
            None => {
                self.levels.remove(&key(cell));
                true
            }
        }
    }

    pub(crate) fn cells(&self) -> impl Iterator<Item = (IVec2, i8)> + '_ {
        self.levels
            .iter()
            .map(|(&(x, y), &level)| (IVec2::new(x.into(), y.into()), level))
    }

    /// The hexes that differ between the two.
    pub(crate) fn changes<'a>(&'a self, other: &'a Self) -> impl Iterator<Item = IVec2> + 'a {
        let differs = |from: &'a Self, to: &'a Self| {
            from.cells()
                .filter(move |&(cell, level)| to.level(cell) != Some(level))
                .map(|(cell, _)| cell)
        };
        differs(self, other).chain(differs(other, self))
    }

    /// The height at `at`, given what nature put there.
    pub(crate) fn blend(&self, at: Vec2, natural: f32) -> f32 {
        about(at)
            .into_iter()
            .map(|(cell, weight)| {
                weight
                    * match self.level(cell) {
                        Some(WATER) => BED,
                        Some(level) => f32::from(level) * STEP,
                        None => natural,
                    }
            })
            .sum()
    }

    /// Whether any hex at or beside the one under `at` was shaped.
    fn about_here(&self, at: Vec2) -> bool {
        let near = grid::cell_at(at - PLOT_ORIGIN);
        std::iter::once(near)
            .chain(grid::around(near))
            .any(|cell| self.level(cell).is_some())
    }

    fn rounded(&self, at: Vec2, natural: f32) -> f32 {
        const REACH: f32 = 0.26;
        if !self.about_here(at) {
            return natural;
        }
        let ring = grid::SIDES.map(|side| self.blend(at + side * REACH, natural));
        let around: f32 = ring.iter().sum();
        // Level ground stays level: crags are only for slopes.
        let sloped = ring.iter().fold(f32::MIN, |most, &y| most.max(y))
            - ring.iter().fold(f32::MAX, |least, &y| least.min(y));
        let smooth = (self.blend(at, natural) * 2.0 + around) / 6.0;
        let craggy = ((smooth - 0.9) / 1.2).clamp(0.0, 1.0) * (sloped / 0.2).min(1.0);
        let grain = mottle(at.x * 2.3, at.y * 2.3) + 0.5 * mottle(at.x * 5.1 + 7.0, at.y * 5.1);
        smooth + craggy * (grain - 0.75) * 0.4
    }

    /// How much of the ground at `at` is raised or, for `water`, dug.
    pub(crate) fn dug(&self, at: Vec2) -> bool {
        self.share(at, true) > 0.45
    }

    pub(crate) fn flat_bank(&self, cell: IVec2) -> bool {
        let mut water = false;
        for near in std::iter::once(cell).chain(grid::around(cell)) {
            let p = PLOT_ORIGIN + grid::center(near);
            water |= self.level(near) == Some(WATER);
            if self.level(near).is_some_and(|h| h > 0)
                || super::relief::natural_lift(p.x, p.y).abs() > 0.03
            {
                return false;
            }
        }
        water
    }

    fn share(&self, at: Vec2, water: bool) -> f32 {
        about(at)
            .into_iter()
            .filter(|(cell, _)| {
                self.level(*cell)
                    .is_some_and(|level| (level == WATER) == water)
            })
            .map(|(_, weight)| weight)
            .sum()
    }
}

static SHOWN: RwLock<Sculpt> = RwLock::new(Sculpt {
    levels: BTreeMap::new(),
    rocks: BTreeSet::new(),
});
/// Spares the untouched farm a lock at every footstep and blade of grass.
static ANY: AtomicBool = AtomicBool::new(false);

/// Stands the world on `sculpt`.
pub(crate) fn show(sculpt: &Sculpt) {
    if let Ok(mut shown) = SHOWN.write()
        && *shown != *sculpt
    {
        shown.clone_from(sculpt);
        ANY.store(!sculpt.is_empty(), Ordering::Relaxed);
    }
}

fn read<T: Copy>(untouched: T, of: impl FnOnce(&Sculpt) -> T) -> T {
    if !ANY.load(Ordering::Relaxed) {
        return untouched;
    }
    SHOWN.read().map_or(untouched, |shown| of(&shown))
}

/// The drawn and walked height: the hex blend with its creases rounded off, and crags
/// on the heights.
pub(crate) fn blend(at: Vec2, natural: f32) -> f32 {
    read(natural, |shown| shown.rounded(at, natural))
}

/// From 0 to 1, how much `at` is land that was raised.
pub(crate) fn dry(at: Vec2) -> f32 {
    read(0.0, |shown| shown.share(at, false))
}

/// From 0 to 1, how much `at` is dug water.
pub(crate) fn wet_share(at: Vec2) -> f32 {
    read(0.0, |shown| shown.share(at, true))
}

/// From 0 to 1, how much `at` is land raised only to the waterline.
pub(crate) fn beach(at: Vec2) -> f32 {
    read(0.0, |shown| {
        about(at)
            .into_iter()
            .filter(|(cell, _)| shown.level(*cell) == Some(0))
            .map(|(_, weight)| weight)
            .sum()
    })
}

/// Whether `at` is on a stacked boulder.
pub(crate) fn rock(at: Vec2) -> bool {
    crate::farm::SHOAL && read(false, |shown| shown.rock(grid::cell_at(at - PLOT_ORIGIN)))
}

/// Whether `at` is in dug water.
pub(crate) fn wet(at: Vec2) -> bool {
    read(false, |shown| shown.dug(at))
}

/// Whether anything was raised or dug next to `at`.
pub(crate) fn near(at: Vec2) -> bool {
    dry(at) > 0.0 || read(false, |shown| shown.share(at, true) > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_is_a_slope_between_hex_middles() {
        let mut sculpt = Sculpt::default();
        let cell = IVec2::new(2, -3);
        assert!(sculpt.set(cell, Some(2)));
        let middle = PLOT_ORIGIN + grid::center(cell);
        assert!((sculpt.blend(middle, 0.0) - 2.0 * STEP).abs() < 0.001);
        for side in grid::SIDES {
            let halfway = middle + side * grid::SIZE / 2.0;
            assert!((sculpt.blend(halfway, 0.0) - STEP).abs() < 0.001);
            assert!(sculpt.blend(middle + side * grid::SIZE, 0.0).abs() < 0.001);
        }
        let text = serde_json::to_string(&sculpt).unwrap();
        assert_eq!(serde_json::from_str::<Sculpt>(&text).unwrap(), sculpt);
    }
}

#[cfg(test)]
mod boulder_tests {
    use super::*;

    #[test]
    fn boulders_are_saved_beside_the_levels() {
        let mut sculpt = Sculpt::default();
        let cell = IVec2::new(20, 3);
        sculpt.set(cell, Some(WATER));
        assert!(sculpt.set_rock(cell, true));
        let list: Vec<(i16, i16, i8)> = sculpt.clone().into();
        assert_eq!(Sculpt::from(list), sculpt);
        sculpt.set_rock(cell, false);
        assert!(!sculpt.rock(cell));
    }
}
