//! Roads laid from build mode: a straight run or a circular arc between two points.

use bevy::math::{IVec2, Vec2};
use serde::{Deserialize, Serialize};

use super::{PLOT_ORIGIN, Tile, grid};

/// From the middle of a road to its edge.
pub(crate) const HALF: f32 = 0.5;
/// Points are kept in whole centimetres, so a save compares exactly.
const UNIT: f32 = 100.0;
/// How near an end of another road a new one takes hold of it.
const JOIN: f32 = 0.45;
/// The step a road's length goes up in.
const STEP: f32 = grid::WIDTH / 2.0;

pub(crate) fn point(at: IVec2) -> Vec2 {
    at.as_vec2() / UNIT
}

pub(crate) fn stored(at: Vec2) -> IVec2 {
    (at * UNIT).round().as_ivec2()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Road {
    pub(crate) tile: Tile,
    pub(crate) from: IVec2,
    pub(crate) to: IVec2,
    /// Degrees of arc turned through, bulging left of the way it runs when positive.
    pub(crate) sweep: i16,
}

/// The circle a bent road follows.
struct Arc {
    middle: Vec2,
    radius: f32,
    start: f32,
    /// Radians from the start, signed as angles are.
    turn: f32,
}

impl Road {
    pub(crate) fn ends(self) -> (Vec2, Vec2) {
        (point(self.from), point(self.to))
    }

    fn arc(self) -> Option<Arc> {
        let (from, to) = self.ends();
        let chord = to - from;
        let length = chord.length();
        if self.sweep == 0 || length < 0.01 {
            return None;
        }
        let sweep = f32::from(self.sweep.clamp(-180, 180)).to_radians();
        let radius = length / (2.0 * (sweep.abs() / 2.0).sin());
        let left = (chord / length).perp();
        let middle = (from + to) / 2.0 - left * sweep.signum() * radius * (sweep / 2.0).cos();
        Some(Arc {
            middle,
            radius,
            start: (from - middle).to_angle(),
            turn: -sweep,
        })
    }

    pub(crate) fn length(self) -> f32 {
        let (from, to) = self.ends();
        self.arc()
            .map_or_else(|| from.distance(to), |arc| arc.radius * arc.turn.abs())
    }

    /// The point `share` of the way along, from 0 to 1.
    pub(crate) fn along(self, share: f32) -> Vec2 {
        let (from, to) = self.ends();
        self.arc().map_or_else(
            || from.lerp(to, share),
            |arc| arc.middle + Vec2::from_angle(arc.start + arc.turn * share) * arc.radius,
        )
    }

    /// Evenly spaced points down the middle, both ends included.
    pub(crate) fn points(self) -> Vec<Vec2> {
        let count = (self.length() / 0.12).ceil().max(1.0) as u32;
        (0..=count)
            .map(|step| self.along(step as f32 / count as f32))
            .collect()
    }

    /// The point of the middle line closest to `at`.
    pub(crate) fn nearest(self, at: Vec2) -> Vec2 {
        let (from, to) = self.ends();
        if let Some(arc) = self.arc() {
            let way = at - arc.middle;
            let turned = (way.to_angle() - arc.start) * arc.turn.signum();
            if turned.rem_euclid(std::f32::consts::TAU) <= arc.turn.abs() {
                return arc.middle + way.normalize_or_zero() * arc.radius;
            }
            return if at.distance_squared(from) < at.distance_squared(to) {
                from
            } else {
                to
            };
        }
        let chord = to - from;
        let share = (at - from).dot(chord) / chord.length_squared().max(f32::EPSILON);
        from + chord * share.clamp(0.0, 1.0)
    }

    /// Which way the road leads out of each end.
    pub(crate) fn outward(self) -> [Vec2; 2] {
        self.arc().map_or_else(
            || {
                let way = (point(self.to) - point(self.from)).normalize_or(Vec2::X);
                [-way, way]
            },
            |arc| {
                let way = |angle: f32| Vec2::from_angle(angle).perp() * arc.turn.signum();
                [-way(arc.start), way(arc.start + arc.turn)]
            },
        )
    }

    /// The end `at` lies beyond, if any, and how far past its face.
    pub(crate) fn past(self, at: Vec2) -> Option<(usize, f32)> {
        let nearest = self.nearest(at);
        let ends = [point(self.from), point(self.to)];
        (0..2)
            .filter(|&end| nearest.distance_squared(ends[end]) < 1e-6)
            .map(|end| (end, (at - ends[end]).dot(self.outward()[end])))
            .find(|&(_, by)| by > 0.001)
    }

    /// Whether the road lies over `at`, between its flat end faces.
    pub(crate) fn covers(self, at: Vec2) -> bool {
        self.reaches(at) && self.past(at).is_none()
    }

    /// The same with both ends rounded off, as they are where roads meet.
    pub(crate) fn reaches(self, at: Vec2) -> bool {
        let (from, to) = self.ends();
        // An arc of half a turn at most stays within half its chord of the chord's box.
        let reach = HALF
            + if self.sweep == 0 {
                0.0
            } else {
                from.distance(to) / 2.0
            };
        at.cmpge(from.min(to) - reach).all()
            && at.cmple(from.max(to) + reach).all()
            && self.nearest(at).distance_squared(at) <= HALF * HALF
    }

    /// Every hex the road lies over, some more than once.
    pub(crate) fn cells(self) -> impl Iterator<Item = IVec2> {
        let points = self.points();
        points.into_iter().flat_map(|at| {
            std::iter::once(Vec2::ZERO)
                .chain(grid::SIDES)
                .map(move |side| grid::cell_at(at + side * HALF * 0.8 - PLOT_ORIGIN))
        })
    }
}

/// Where a road starting at `at` begins: on the end of another, else the middle of the hex.
pub(crate) fn start(at: Vec2, roads: &[Road], free: bool) -> Vec2 {
    if free {
        return at;
    }
    joint(at, roads).unwrap_or_else(|| PLOT_ORIGIN + grid::center(grid::cell_at(at - PLOT_ORIGIN)))
}

/// Where a road from `from` towards `at` ends: on the end of another, else square or
/// diagonal to the grid.
pub(crate) fn end(from: Vec2, at: Vec2, roads: &[Road], free: bool) -> Vec2 {
    if free {
        return at;
    }
    if let Some(end) = joint(at, roads).filter(|end| end.distance(from) > JOIN) {
        return end;
    }
    let way = at - from;
    let eighth = std::f32::consts::FRAC_PI_4;
    let heading = Vec2::from_angle((way.to_angle() / eighth).round() * eighth);
    from + heading * (way.dot(heading) / STEP).round() * STEP
}

fn joint(at: Vec2, roads: &[Road]) -> Option<Vec2> {
    roads
        .iter()
        .flat_map(|road| [point(road.from), point(road.to)])
        .filter(|end| end.distance(at) <= JOIN)
        .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
}

/// The sweep that bows a road from `from` to `to` out to `at`, in even steps.
pub(crate) fn bend(from: Vec2, to: Vec2, at: Vec2, free: bool) -> i16 {
    let chord = to - from;
    let half = chord.length() / 2.0;
    let out = (at - (from + to) / 2.0).dot(chord.normalize_or_zero().perp());
    if half < 0.01 || (!free && out.abs() < 0.25) {
        return 0;
    }
    let sweep = 4.0 * (out / half).atan().to_degrees();
    let step = if free { 1.0 } else { 15.0 };
    ((sweep / step).round() * step).clamp(-180.0, 180.0) as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    fn road(sweep: i16) -> Road {
        Road {
            tile: Tile::Brick,
            from: IVec2::new(-100, 0),
            to: IVec2::new(100, 0),
            sweep,
        }
    }

    #[test]
    fn a_bent_road_is_an_even_arc_between_its_ends() {
        let half_round = road(180);
        assert!(half_round.along(0.0).distance(Vec2::new(-1.0, 0.0)) < 0.001);
        assert!(half_round.along(0.5).distance(Vec2::new(0.0, 1.0)) < 0.001);
        assert!(half_round.along(1.0).distance(Vec2::new(1.0, 0.0)) < 0.001);
        assert!(road(-180).along(0.5).distance(Vec2::new(0.0, -1.0)) < 0.001);
        assert!(half_round.covers(Vec2::new(0.0, 1.3)));
        assert!(!half_round.covers(Vec2::ZERO));
        assert!(road(0).covers(Vec2::ZERO));
    }

    #[test]
    fn ends_snap_to_eighths_and_joints_and_bends_step_evenly() {
        let from = Vec2::ZERO;
        let north = end(from, Vec2::new(0.2, 2.8), &[], false);
        assert!(north.x.abs() < 0.001 && north.y > 2.0);
        let slant = end(from, Vec2::new(2.0, 2.3), &[], false);
        assert!((slant.x - slant.y).abs() < 0.001);
        assert_eq!(
            end(from, Vec2::new(1.2, 0.2), &[road(0)], false),
            Vec2::new(1.0, 0.0)
        );
        let (a, b) = (Vec2::new(-1.0, 0.0), Vec2::new(1.0, 0.0));
        assert_eq!(bend(a, b, Vec2::new(0.0, 0.1), false), 0);
        assert_eq!(bend(a, b, Vec2::new(0.0, 1.0), false), 180);
        assert_eq!(bend(a, b, Vec2::new(0.0, -0.4), false) % 15, 0);
    }
}

#[test]
fn straight_roads_stop_at_flat_end_faces() {
    let road = Road {
        tile: Tile::Brick,
        from: stored(Vec2::ZERO),
        to: stored(Vec2::new(4.0, 0.0)),
        sweep: 0,
    };
    assert!(road.covers(Vec2::new(0.0, 0.49)));
    assert!(road.covers(Vec2::new(4.0, 0.49)));
    assert!(!road.covers(Vec2::new(-0.01, 0.0)));
    assert!(!road.covers(Vec2::new(4.01, 0.0)));
}
