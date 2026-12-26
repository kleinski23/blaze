//! The land brushes of build mode: raise, lower, level, water and mountain.

use bevy::prelude::*;

use super::{
    Farm, LAND_MAX, LAND_MIN, PLOT_ORIGIN, bed_at, coast, grid, pond, raised, relocate, shop,
};
use crate::football::court;
use crate::world::{sculpt, town};

/// The farthest east an island reaches, where the drawn seabed ends.
const EAST: f32 = 12.0 + 8.0;
/// A mountain's level at its peak, then on each ring about it: a climbable foot, then cliffs.
const MASSIF: [i8; 3] = [5, 3, 1];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shape {
    Raise,
    Lower,
    Level,
    Water,
    Mountain,
    Boulder,
}

impl Shape {
    /// `Boulder` is left out while the shoal is hidden.
    pub(super) const ALL: [Self; 5] = [
        Self::Raise,
        Self::Lower,
        Self::Level,
        Self::Water,
        Self::Mountain,
    ];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Raise => "Raise land",
            Self::Lower => "Lower land",
            Self::Level => "Level ground",
            Self::Water => "Water",
            Self::Mountain => "Mountain",
            Self::Boulder => "Boulders",
        }
    }

    pub(super) fn picture(self) -> &'static str {
        match self {
            Self::Raise => "land-raise",
            Self::Lower => "land-lower",
            Self::Level => "land-level",
            Self::Water => "land-water",
            Self::Mountain => "land-mountain",
            Self::Boulder => "land-boulder",
        }
    }
}

fn at_sea(cell: IVec2) -> bool {
    let at = PLOT_ORIGIN + grid::center(cell);
    at.x > coast(at.y) - 0.2
}

impl Farm {
    /// The level a stroke of `shape` begun on `cell` brings every hex to. `None` is the
    /// ground as nature left it.
    pub(super) fn stroke_level(&self, shape: Shape, cell: IVec2) -> Option<i8> {
        let level = self.sculpt.level(cell);
        let sea = at_sea(cell);
        match shape {
            Shape::Raise => match level {
                // Out at sea the first stroke brings up a beach.
                None if sea => Some(0),
                None => Some(1),
                // Water is filled back in.
                Some(sculpt::WATER) => None,
                Some(level) => Some((level + 1).min(sculpt::HIGHEST)),
            },
            Shape::Lower => match level {
                None if !sea => Some(sculpt::WATER),
                Some(sculpt::WATER) => Some(sculpt::WATER),
                Some(level) if level > 1 || (sea && level == 1) => Some(level - 1),
                // Flat ground again, and an island at the waterline sinks back.
                _ => None,
            },
            // The height the stroke began at; begun on water, it fills back to nature's.
            Shape::Level => level.filter(|&level| level != sculpt::WATER),
            Shape::Water => (!sea).then_some(sculpt::WATER),
            Shape::Mountain => Some(MASSIF[0]),
            // Only ever stacks, so a drag across boulders leaves them standing.
            Shape::Boulder => Some(0),
        }
    }

    /// Whether the ground at `cell` may be moved with the farmer at `farmer`: nothing may
    /// stand on it or beside it.
    pub(super) fn shapeable(&self, cell: IVec2, farmer: Vec2) -> bool {
        // Ground under a boulder is left be until it is lifted.
        !self.sculpt.rock(cell) && self.shapeable_within(cell, farmer, EAST)
    }

    fn shapeable_within(&self, cell: IVec2, farmer: Vec2, east: f32) -> bool {
        let middle = PLOT_ORIGIN + grid::center(cell);
        let land = middle.x >= LAND_MIN.x + 1.0
            && middle.x <= east
            && middle.y >= LAND_MIN.z + 1.0
            && middle.y <= LAND_MAX.z - 1.0;
        let clear = std::iter::once(cell)
            .chain(grid::around(cell))
            .map(|near| PLOT_ORIGIN + grid::center(near))
            .all(|at| {
                let cell = grid::cell_at(at - PLOT_ORIGIN);
                let worked = bed_at(cell)
                    .filter(|&bed| self.has_bed(bed))
                    .is_some_and(|bed| {
                        let plot = &self.plots[bed];
                        raised(bed)
                            || plot.tilled
                            || plot.crop.is_some()
                            || plot.fixture.is_some()
                            || plot.cover.is_some()
                            || plot.irrigator
                    });
                !worked
                    && self.yard.on(cell).is_none()
                    && !self.sites.covers_ground(at, 0.0)
                    && !pond::water(at)
                    && !super::on_quay(at)
                    && !super::port::on_deck(at)
                    && !super::marina::on_deck(at)
                    && !super::tideflat::on_rock(at)
                    && (at - shop::site()).abs().cmpgt(Vec2::new(1.35, 1.1)).any()
            });
        land && clear
            && middle.distance(farmer) > 1.3
            && middle.distance(relocate::START) > 1.5
            && court::gap(middle) > 0.6
            && town::places().iter().all(|place| {
                (middle - place.at)
                    .abs()
                    .cmpgt(place.half + Vec2::splat(0.6))
                    .any()
            })
    }

    pub(super) fn shape_tile(&mut self, cell: IVec2, level: Option<i8>, farmer: Vec2) {
        if self.sculpt.level(cell) == level {
            return;
        }
        if !self.shapeable(cell, farmer) {
            self.message = "Clear what stands there before shaping the land.";
        } else if self.sculpt.set(cell, level) {
            if level == Some(sculpt::WATER) {
                self.paint.clear(cell);
            }
            self.message = "";
        } else {
            self.message = "No more land can be shaped.";
        }
    }

    /// One hex of a stroke. A mountain and a new beach are broader than the hex pressed.
    pub(super) fn shape_stroke(
        &mut self,
        shape: Shape,
        cell: IVec2,
        level: Option<i8>,
        farmer: Vec2,
    ) {
        if shape == Shape::Boulder {
            self.stack_boulder(cell, farmer);
            return;
        }
        // The hex pressed goes first: a refused stroke leaves its surrounds alone.
        self.shape_tile(cell, level, farmer);
        if self.sculpt.level(cell) != level {
            return;
        }
        let message = self.message;
        let about = |rings: f32| {
            (-6..=6)
                .flat_map(|y| (-8..=8).map(move |x| cell + IVec2::new(x, y)))
                .filter_map(move |near| {
                    let off = grid::reach(grid::center(near) - grid::center(cell)) / grid::WIDTH;
                    (near != cell && off < rings + 0.1).then_some((near, off.round() as usize))
                })
        };
        match (shape, level) {
            (Shape::Mountain, _) => {
                for (near, ring) in about(2.0) {
                    // The corners of the outer ring sit a little closer than its middles.
                    let foot = MASSIF[ring.min(2)];
                    if self.sculpt.level(near).is_none_or(|had| had < foot) {
                        self.shape_tile(near, Some(foot), farmer);
                    }
                }
            }
            (Shape::Level, _) => {
                let top = level.unwrap_or(0);
                // A flat of nine cells, then a step down per ring so it can be walked up.
                for (near, ring) in about(f32::from(top.max(1))) {
                    if ring <= 1 {
                        self.shape_tile(near, level, farmer);
                    } else {
                        let step = top + 1 - ring as i8;
                        if step > self.sculpt.level(near).unwrap_or(0) {
                            self.shape_tile(near, Some(step), farmer);
                        }
                    }
                }
            }
            (Shape::Raise, Some(0)) => {
                for (near, _) in about(1.0) {
                    if at_sea(near) && self.sculpt.level(near).is_none() {
                        self.shape_tile(near, Some(0), farmer);
                    }
                }
            }
            _ => {}
        }
        // The message speaks of the hex pressed, not of its surrounds.
        self.message = message;
    }

    /// Whether a boulder may go on `cell`, or be lifted from it: in open or dug water.
    pub(super) fn boulderable(&self, cell: IVec2, farmer: Vec2) -> bool {
        let wet = match self.sculpt.level(cell) {
            Some(level) => level == sculpt::WATER,
            None => at_sea(cell),
        };
        wet && !by_the_piers(PLOT_ORIGIN + grid::center(cell))
            && self.shapeable_within(cell, farmer, LAND_MAX.x - 1.0)
    }

    fn stack_boulder(&mut self, cell: IVec2, farmer: Vec2) {
        if self.sculpt.rock(cell) {
        } else if !self.boulderable(cell, farmer) {
            self.message = "Boulders go in open water.";
        } else if self.sculpt.set_rock(cell, true) {
            self.message = "";
        } else {
            self.message = "No more land can be shaped.";
        }
    }

    pub(crate) fn sculpt(&self) -> &sculpt::Sculpt {
        &self.sculpt
    }
}

/// How much open water boulders leave round the fishing port and the marina.
const PIER_CLEAR: f32 = 3.5;

pub(super) fn by_the_piers(at: Vec2) -> bool {
    super::port::slabs()
        .chain(super::marina::slabs())
        .any(|(middle, half)| ((at - middle).abs() - half).max(Vec2::ZERO).length() < PIER_CLEAR)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brushes_climb_a_level_and_raise_islands_from_the_sea() {
        let mut farm = Farm::default();
        let away = Vec2::new(30.0, 30.0);
        let cells: Vec<IVec2> = (-60..60)
            .flat_map(|y| (-60..60).map(move |x| IVec2::new(x, y)))
            .filter(|cell| farm.shapeable(*cell, away))
            .collect();
        let inland = *cells.iter().find(|cell| !at_sea(**cell)).unwrap();
        let sea = *cells.iter().find(|cell| at_sea(**cell)).unwrap();
        for (cell, first) in [(inland, 1), (sea, 0)] {
            let level = farm.stroke_level(Shape::Raise, cell);
            assert_eq!(level, Some(first));
            farm.shape_tile(cell, level, away);
            assert_eq!(farm.stroke_level(Shape::Raise, cell), Some(first + 1));
            let down = farm.stroke_level(Shape::Lower, cell);
            farm.shape_tile(cell, down, away);
            assert!(farm.sculpt.is_empty(), "{cell}");
        }
        assert_eq!(farm.stroke_level(Shape::Lower, inland), Some(sculpt::WATER));
        assert_eq!(farm.stroke_level(Shape::Water, sea), None);
        // Levelling from a height makes a flat with steps down, none of them a cliff.
        farm.shape_stroke(Shape::Level, inland, Some(3), away);
        let middle = PLOT_ORIGIN + grid::center(inland);
        for side in grid::SIDES {
            let near = |out: f32| grid::cell_at(middle + side * grid::SIZE * out - PLOT_ORIGIN);
            assert_eq!(farm.sculpt.level(near(1.0)), Some(3));
            for out in 1..4 {
                let here = farm.sculpt.level(near(out as f32)).unwrap_or(0);
                let next = farm.sculpt.level(near(out as f32 + 1.0)).unwrap_or(0);
                assert!(here - next <= 1 || !farm.shapeable(near(out as f32 + 1.0), away));
            }
        }
        farm.sculpt = Default::default();
        // A mountain refused where someone stands leaves no foothills behind.
        let farmer = PLOT_ORIGIN + grid::center(inland);
        farm.shape_stroke(Shape::Mountain, inland, Some(MASSIF[0]), farmer);
        assert!(farm.sculpt.is_empty());
    }
}

#[cfg(test)]
mod boulder_stroke_tests {
    use super::*;

    #[test]
    fn a_drag_over_boulders_leaves_no_holes_and_they_can_be_removed() {
        let mut farm = Farm::default();
        let away = Vec2::ZERO;
        let cell = grid::cell_at(Vec2::new(24.0, -12.0) - PLOT_ORIGIN);
        for _ in 0..2 {
            let level = farm.stroke_level(Shape::Boulder, cell);
            farm.shape_stroke(Shape::Boulder, cell, level, away);
            assert!(farm.sculpt.rock(cell));
        }
        farm.take_down(cell, false);
        assert!(!farm.sculpt.rock(cell));
    }
}
