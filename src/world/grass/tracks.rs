//! What has been pressed into the snow. Each square of the field that anyone has walked keeps
//! its own small grid, from untouched (0) to trodden flat (255), and loses it once filled in.

use std::collections::HashMap;

use bevy::prelude::*;

use super::{CHUNK, LOW};

/// Cells along each side of a chunk, a sixteenth of a metre each: fine enough for a boot.
const CELLS: i32 = 96;
const CELL: f32 = CHUNK / CELLS as f32;
/// A chunk's grid carries one row of its neighbours all round, so that no seam shows.
pub(super) const SIDE: usize = CELLS as usize + 2;

/// How far ahead of the middle of the farmer a flat foot lies, and how far it sits to the side.
const FOOT: f32 = 0.10;
const APART: f32 = 0.085;
/// Snow pressed this hard is firm underfoot.
const FIRM: u8 = 100;
/// How deep a fall has to be before it takes a print, and before it drags at the ankles.
const PRINTS: f32 = 0.03;
const ANKLE: f32 = 0.07;
/// How much of its pace the farmer keeps wading through untrodden snow.
const WADING: f32 = 0.85;

/// The lying snow, as anything walking through it needs to know it.
#[derive(Resource, Default)]
pub(crate) struct Snowpack {
    pub(super) depth: f32,
    pub(super) marks: HashMap<IVec2, Vec<u8>>,
    /// Where feet have just come down and which way they point, for prints to be laid at.
    pub(super) kicks: Vec<(Vec2, Vec2)>,
    /// The same steps, for the snow to be kicked up from.
    pub(super) puffs: Vec<(Vec2, Vec2)>,
    last: Option<Vec2>,
}

/// The south-west corner of the chunk `key`.
pub(super) fn corner(key: IVec2) -> Vec2 {
    LOW + key.as_vec2() * CHUNK
}

/// The chunk whose south-west corner is `corner`.
pub(super) fn key(corner: Vec2) -> IVec2 {
    ((corner - LOW) / CHUNK).round().as_ivec2()
}

/// The cell of the whole field that `at` falls in.
fn cell(at: Vec2) -> IVec2 {
    ((at - LOW) / CELL).floor().as_ivec2()
}

impl Snowpack {
    fn pressed(&self, at: Vec2) -> u8 {
        let cell = cell(at);
        let key = cell.div_euclid(IVec2::splat(CELLS));
        let local = cell - key * CELLS + 1;
        self.marks
            .get(&key)
            .map_or(0, |marks| marks[local.y as usize * SIDE + local.x as usize])
    }

    /// The share of its pace a walker at `at` keeps.
    pub(crate) fn pace(&self, at: Vec2) -> f32 {
        if self.depth > ANKLE && self.pressed(at) < FIRM {
            WADING
        } else {
            1.0
        }
    }

    /// Presses an oval `long` by `wide` metres, pointing `way`, into the snow at `at`.
    fn press(&mut self, at: Vec2, way: Vec2, long: f32, wide: f32, hard: u8) {
        let reach = Vec2::splat(long.max(wide) * 1.2);
        let (low, high) = (cell(at - reach), cell(at + reach));
        for y in low.y..=high.y {
            for x in low.x..=high.x {
                let cell = IVec2::new(x, y);
                let out = LOW + (cell.as_vec2() + 0.5) * CELL - at;
                let oval = Vec2::new(out.dot(way) / long, out.perp_dot(way) / wide).length();
                // Full across the middle, with a soft lip.
                let share = ((1.12 - oval) / 0.22).clamp(0.0, 1.0);
                let press = (f32::from(hard) * share) as u8;
                if press == 0 {
                    continue;
                }
                // The cell's own chunk, and any neighbour that borrows it for its rim.
                let home = cell.div_euclid(IVec2::splat(CELLS));
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let key = home + IVec2::new(dx, dy);
                        let local = cell - key * CELLS + 1;
                        if local.min_element() < 0 || local.max_element() >= SIDE as i32 {
                            continue;
                        }
                        let marks = self
                            .marks
                            .entry(key)
                            .or_insert_with(|| vec![0; SIDE * SIDE]);
                        let mark = &mut marks[local.y as usize * SIDE + local.x as usize];
                        if press > *mark {
                            *mark = press;
                        }
                    }
                }
            }
        }
    }

    /// A foot has just come down: `body` is the middle of the farmer, `way` the heading, and
    /// `left` which foot. On paving the footfalls join into one packed track.
    pub(crate) fn footfall(&mut self, body: Vec2, way: Vec2, left: bool, paved: bool) {
        if self.depth < PRINTS {
            self.last = None;
            return;
        }
        let last = self.last.replace(body);
        // Carried here by something other than their feet.
        let gone = last.map_or(0.0, |last| body.distance(last));
        if gone > 2.0 {
            return;
        }
        let way = way.normalize_or_zero();
        if way == Vec2::ZERO {
            return;
        }
        let last = last.unwrap_or(body);
        if paved {
            for step in 0..=5 {
                self.press(last.lerp(body, step as f32 / 5.0), way, 0.24, 0.24, 170);
            }
            return;
        }
        // A narrow trough where the shins drag, and the boot itself: a broad forefoot with a
        // narrower heel behind it.
        for step in 0..4 {
            self.press(last.lerp(body, step as f32 / 4.0), way, 0.07, 0.07, 50);
        }
        let side = way.perp() * if left { APART } else { -APART };
        let foot = body + way * FOOT + side;
        self.press(foot + way * 0.07, way, 0.085, 0.055, 255);
        self.press(foot - way * 0.09, way, 0.05, 0.042, 255);
        self.kicks.push((foot, way));
        self.puffs.push((foot, way));
    }

    /// The walker has left the ground, so the next footfall starts a fresh trail.
    pub(crate) fn lift(&mut self) {
        self.last = None;
    }

    /// Fresh snow settles into every mark by `by`, and forgets the chunks it has filled.
    pub(super) fn refill(&mut self, by: u8) {
        for marks in self.marks.values_mut() {
            for mark in marks.iter_mut() {
                *mark = mark.saturating_sub(by);
            }
        }
        self.marks
            .retain(|_, marks| marks.iter().any(|&mark| mark > 0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walked(paved: bool) -> Snowpack {
        let mut snow = Snowpack {
            depth: 0.14,
            ..default()
        };
        for step in 0..100 {
            if step % 8 == 0 {
                snow.footfall(
                    Vec2::new(-12.0 + step as f32 * 0.05, 10.0),
                    Vec2::X,
                    step % 16 == 0,
                    paved,
                );
            }
        }
        snow
    }

    #[test]
    fn walking_leaves_alternating_prints_that_fill_in() {
        let mut snow = walked(false);
        let beside = |z: f32| {
            (0..100)
                .map(|step| snow.pressed(Vec2::new(-12.0 + 0.1 + step as f32 * 0.05, z)))
                .max()
                .unwrap()
        };
        assert!(beside(10.085) > 200 && beside(9.915) > 200);
        assert_eq!(beside(10.8), 0);
        snow.refill(255);
        assert!(snow.marks.is_empty());
    }

    #[test]
    fn a_packed_track_is_unbroken_and_quick_to_walk() {
        let snow = walked(true);
        for step in 5..80 {
            let at = Vec2::new(-12.0 + step as f32 * 0.05, 10.0);
            assert_eq!(snow.pace(at), 1.0, "{at}");
        }
        assert_eq!(snow.pace(Vec2::new(-12.0, 14.0)), WADING);
    }

    #[test]
    fn a_mark_on_a_seam_reaches_both_chunks_and_thin_snow_takes_none() {
        let mut snow = Snowpack::default();
        snow.depth = 0.14;
        snow.press(corner(IVec2::new(3, 4)), Vec2::X, 0.2, 0.2, 255);
        assert_eq!(snow.marks.len(), 4);
        assert_eq!(key(corner(IVec2::new(3, 4))), IVec2::new(3, 4));
        let mut thin = Snowpack {
            depth: 0.01,
            ..default()
        };
        thin.footfall(Vec2::ZERO, Vec2::X, true, false);
        thin.footfall(Vec2::X, Vec2::X, false, false);
        assert!(thin.marks.is_empty());
    }
}
