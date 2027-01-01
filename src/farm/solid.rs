//! Everything solid that stays put: what a walker goes round, and what a hull does.

use std::sync::LazyLock;

use bevy::{platform::collections::HashMap, prelude::*};

use super::{BUILDING_SCALE, coop, dock_at, farmhouse_at, marina, shop, shore, stand_at, tower_at};
use crate::{
    character::villagers,
    world::{campfire_at, relief},
};

/// Room the farmer takes up beside whatever they brush past.
pub(super) const BODY: f32 = 0.14;
/// Half the beam of the farmer's boat.
const BEAM: f32 = 0.55;
/// The side of one square of the lookup.
const SQUARE: f32 = 2.0;

#[derive(Clone, Copy)]
enum Shape {
    Round(Vec2, f32),
    /// Middle, then half its width and depth.
    Slab(Vec2, Vec2),
    Oriented(Vec2, Vec2, f32),
    /// An island by its number, with room kept off its ragged shore.
    Isle(usize, f32),
}

impl Shape {
    /// How far outside `at` is; below zero once inside.
    fn gap(self, at: Vec2) -> f32 {
        match self {
            Self::Round(center, radius) => at.distance(center) - radius,
            Self::Slab(center, half) => {
                let out = (at - center).abs() - half;
                out.max(Vec2::ZERO).length() + out.max_element().min(0.0)
            }
            Self::Oriented(center, half, angle) => {
                let local = Vec2::from_angle(-angle).rotate(at - center);
                Self::Slab(Vec2::ZERO, half).gap(local)
            }
            Self::Isle(index, room) => relief::off_shore(index, at) - room,
        }
    }

    fn grown(self, by: f32) -> Self {
        match self {
            Self::Round(center, radius) => Self::Round(center, radius + by),
            Self::Slab(center, half) => Self::Slab(center, half + by),
            Self::Oriented(center, half, angle) => Self::Oriented(center, half + by, angle),
            Self::Isle(index, room) => Self::Isle(index, room + by),
        }
    }

    fn bounds(self) -> (Vec2, Vec2) {
        match self {
            Self::Round(center, radius) => (center - radius, center + radius),
            Self::Slab(center, half) => (center - half, center + half),
            Self::Oriented(center, half, angle) => {
                let (sin, cos) = angle.sin_cos();
                let reach = Vec2::new(
                    cos.abs() * half.x + sin.abs() * half.y,
                    sin.abs() * half.x + cos.abs() * half.y,
                );
                (center - reach, center + reach)
            }
            Self::Isle(index, room) => {
                let (x, z, radius, _) = relief::ISLANDS[index];
                // The raggedest shore stands this far past the radius.
                let reach = Vec2::splat(radius * 1.17 + room);
                (Vec2::new(x, z) - reach, Vec2::new(x, z) + reach)
            }
        }
    }
}

pub(super) struct Solids(HashMap<IVec2, Vec<Shape>>);

fn square(at: Vec2) -> IVec2 {
    (at / SQUARE).floor().as_ivec2()
}

impl Solids {
    fn new(shapes: impl IntoIterator<Item = Shape>, clearance: f32) -> Self {
        let mut squares: HashMap<_, Vec<_>> = HashMap::default();
        for shape in shapes.into_iter().map(|shape| shape.grown(clearance)) {
            let (low, high) = shape.bounds();
            let (low, high) = (square(low), square(high));
            for x in low.x..=high.x {
                for y in low.y..=high.y {
                    squares.entry(IVec2::new(x, y)).or_default().push(shape);
                }
            }
        }
        Self(squares)
    }

    fn near(&self, at: Vec2) -> &[Shape] {
        self.0.get(&square(at)).map_or(&[], Vec::as_slice)
    }

    pub(super) fn covers(&self, at: Vec2) -> bool {
        self.near(at).iter().any(|shape| shape.gap(at) < 0.0)
    }

    /// Whether a step goes further into something. Stepping back out is always allowed.
    pub(super) fn stops(&self, from: Vec2, to: Vec2) -> bool {
        self.near(to).iter().any(|shape| {
            let gap = shape.gap(to);
            gap < 0.0 && gap < shape.gap(from)
        })
    }
}

static MOORED: LazyLock<[Shape; marina::SLIP_COUNT]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        Shape::Slab(marina::berth(i) + Vec2::X * 0.1, Vec2::new(1.75, 0.75)).grown(BEAM)
    })
});

/// Whether the boat can make this step, judged at its middle and at both ends of its run.
pub(super) fn hull_stops(from: Vec2, to: Vec2, vacant: Option<usize>) -> bool {
    // The stern can overhang the landing, but the hull centre stays off the quay.
    let face = quay(-0.54, 0.0, 0.9, 6.0).grown(BEAM);
    if face.gap(to) < 0.0 && face.gap(to) < face.gap(from) {
        return true;
    }
    if super::shore::aground(to) && to.x < from.x {
        return true;
    }
    let ahead = (to - from).normalize_or_zero();
    [0.0, 1.1, -0.9].into_iter().any(|along| {
        let (a, b) = (from + ahead * along, to + ahead * along);
        SEA.stops(a, b)
            || MOORED.iter().enumerate().any(|(i, boat)| {
                Some(i) != vacant && boat.gap(b) < 0.0 && boat.gap(b) < boat.gap(a)
            })
    })
}

/// Whether the middle of a hull cannot be at `at`.
pub(super) fn blocks_hull(at: Vec2) -> bool {
    quay(-0.54, 0.0, 0.9, 6.0).grown(BEAM).gap(at) < 0.0
        || SEA.covers(at)
        || super::shore::aground(at)
}

/// A slab on the harbour, placed as the pier model has it: from the walkway at `dock_at()`.
fn quay(x: f32, z: f32, half_x: f32, half_z: f32) -> Shape {
    Shape::Slab(dock_at() + Vec2::new(x, z), Vec2::new(half_x, half_z))
}

fn peg(x: f32, z: f32, radius: f32) -> Shape {
    Shape::Round(dock_at() + Vec2::new(x, z), radius)
}

/// Cargo, gear and posts from the pier model. Keep in step with `pier` in `model-buildings.py`.
fn harbour() -> Vec<Shape> {
    let building = |x, z, w, d| Shape::Slab(super::bank_at() + Vec2::new(x, z), Vec2::new(w, d));
    let post = |x, z, r| Shape::Round(super::bank_at() + Vec2::new(x, z), r);
    vec![
        // Cargo, at the far corner and by the crane.
        peg(0.08, -5.62, 0.22),
        peg(-0.33, -5.5, 0.19),
        quay(0.02, -4.4, 0.23, 0.23),
        peg(0.06, 2.0, 0.22),
        peg(-0.34, 2.14, 0.19),
        quay(0.02, 4.12, 0.21, 0.21),
        quay(-0.4, 3.86, 0.18, 0.18),
        // The crane and its wheel, and the anchor.
        quay(0.0, 3.0, 0.27, 0.27),
        quay(-0.2, 3.0, 0.08, 0.52),
        quay(-0.05, -2.05, 0.25, 0.12),
        // The three buildings and the market stall.
        building(-2.75, -4.4, 1.22, 0.95),
        building(-7.55, -4.6, 1.55, 1.15),
        building(-2.65, 3.32, 1.02, 0.78),
        // Lamps, the signpost and the posts of the light string.
        post(-1.1, -3.4, 0.07),
        post(-1.1, -1.05, 0.07),
        post(-1.1, 1.05, 0.07),
        post(-1.1, 4.6, 0.07),
        post(-1.75, 1.45, 0.08),
        post(-1.7, 2.68, 0.06),
        post(-1.45, -2.9, 0.06),
        // Around the harbour master's house: cask and bench, and the net rack.
        post(-1.3, -3.9, 0.23),
        building(-2.2, -3.15, 0.4, 0.13),
        building(-2.35, -2.42, 0.66, 0.07),
        // Around the warehouse: crates, sacks, handcart and timber.
        building(-5.7, -4.0, 0.3, 0.3),
        building(-5.7, -4.7, 0.25, 0.25),
        building(-9.35, -4.23, 0.25, 0.45),
        building(-8.4, -2.85, 0.75, 0.33),
        building(-5.45, -5.3, 0.5, 0.3),
        // Around the stall: casks and crates.
        post(-1.35, 3.65, 0.2),
        post(-1.3, 3.1, 0.2),
        building(-4.02, 3.7, 0.22, 0.22),
    ]
}

/// Buildings squared off to their walls; the circles in `route::BUILT` miss the corners.
fn buildings() -> Vec<Shape> {
    use crate::world::town;
    let slab = |center: Vec2, x: f32, z: f32| Shape::Slab(center, Vec2::new(x, z));
    let scale = BUILDING_SCALE;
    let mut walls = vec![
        // The farmhouse and its veranda.
        slab(farmhouse_at() + Vec2::Y * 0.3, 2.1, 1.65),
        Shape::Slab(coop::grounds().0, coop::grounds().1),
        slab(shop::site(), 1.35, 1.1),
        // The counter of the stand, served from its south side.
        slab(stand_at() + Vec2::new(0.17, -0.33), 0.6, 0.15),
        Shape::Round(tower_at(), 0.85 * scale),
        Shape::Round(town::fountain(), 1.25),
    ];
    walls.extend(super::lounge::tables().map(|(at, radius)| Shape::Round(at, radius)));
    walls.extend(crate::football::court::slabs().map(|(at, half)| Shape::Slab(at, half)));
    walls.extend(town::blockers().map(|(at, radius)| Shape::Round(at, radius)));
    walls.extend(town::hedge_blockers().map(|(at, half, angle)| Shape::Oriented(at, half, angle)));
    walls
}

/// Trees, rocks, shrubs, lamp posts and the seats round the fire.
fn greenery() -> Vec<Shape> {
    let mut shapes: Vec<_> = crate::world::solids()
        .into_iter()
        .map(|(at, radius)| Shape::Round(at, radius))
        .collect();
    shapes.extend(shore::boulders().map(|(at, size)| Shape::Round(at, size * 0.3)));
    shapes.extend(super::port::bench_slabs().map(|(at, half)| Shape::Slab(at, half)));
    shapes.extend(super::port::rocks().map(|(at, size)| Shape::Round(at, size * 0.45)));
    // The long fire pit; the furniture about it is the yard's, and moves.
    shapes.push(Shape::Slab(
        campfire_at() + Vec2::X * 0.04,
        Vec2::new(1.32, 0.66),
    ));
    shapes
}

pub(super) static LAND: LazyLock<Solids> = LazyLock::new(|| {
    Solids::new(
        harbour().into_iter().chain(buildings()).chain(greenery()),
        BODY,
    )
});

/// Where each villager stands when at home.
static HOMES: LazyLock<Solids> = LazyLock::new(|| {
    Solids::new(
        villagers::spots().map(|at| Shape::Round(at, villagers::GIRTH)),
        BODY,
    )
});

/// Whether nothing can be built at `at`: something stands there, or someone comes back to it.
pub(super) fn taken(at: Vec2) -> bool {
    LAND.covers(at) || HOMES.covers(at)
}

/// Fixed jetties, rocks and islands.
pub(super) static SEA: LazyLock<Solids> = LazyLock::new(|| {
    let pier = super::port::slabs()
        .chain(super::marina::slabs())
        .map(|(center, half)| Shape::Slab(center, half));
    let jetties = [
        quay(1.93, -2.02, 1.57, 0.47),
        quay(3.2, -3.2, 0.45, 0.7),
        quay(1.83, 2.05, 1.47, 0.45),
        quay(1.53, 5.52, 1.17, 0.43),
    ];
    let rocks = super::port::rocks().map(|(at, size)| Shape::Round(at, size * 0.45));
    let islands = (0..relief::ISLANDS.len()).map(|index| Shape::Isle(index, 0.0));
    Solids::new(pier.chain(jetties).chain(rocks).chain(islands), BEAM)
});

#[cfg(test)]
mod tests {
    #[test]
    fn boxwood_cores_rotate_and_leave_the_arch_passage_clear() {
        use super::*;
        for angle in [0.0_f32, 0.7, std::f32::consts::FRAC_PI_2] {
            let origin = Vec2::new(30.0, 20.0);
            let turn = Vec2::from_angle(angle);
            let shapes = crate::world::hedges::parts("yard/hedge-module-arch")
                .into_iter()
                .map(|(at, half)| Shape::Oriented(origin + turn.rotate(at), half, angle));
            let solids = Solids::new(shapes, BODY);
            assert!(!solids.covers(origin));
            assert!(!solids.covers(origin + turn.rotate(Vec2::new(0.7, 0.0))));
            assert!(solids.covers(origin + turn.rotate(Vec2::new(1.5, 0.0))));
            let wall = Shape::Oriented(origin, Vec2::new(2.0, 0.5), angle);
            assert!(wall.gap(origin + turn.rotate(Vec2::new(1.9, 0.4))) < 0.0);
            assert!(wall.gap(origin + turn.rotate(Vec2::new(2.1, 0.0))) > 0.0);
        }
    }

    use super::super::{Farm, cooking::COOK_AT, horizontal, house_at, ladder, moored};
    use super::*;

    #[test]
    fn the_extended_run_blocks_walkers_but_keeps_the_gate_reachable() {
        let farm = Farm::default();
        let east = coop::run() + Vec2::new(2.0, -0.5) * BUILDING_SCALE;
        assert!(!farm.walkable(east));
        assert!(farm.walkable(coop::gate()));
        assert!(farm.route(coop::gate(), campfire_at() + COOK_AT).is_some());
    }

    #[test]
    fn removing_the_town_tree_opens_its_site_and_keeps_the_coop_accessible() {
        let farm = Farm::default();
        let oak = crate::world::town::structure("oak");
        assert!(farm.walkable(oak));
        assert!(oak.y > 0.0 && crate::world::path_distance(oak) > 0.9);
        assert!(!crate::farm::on_beds(oak));
        assert!(!farm.walkable(coop::run()));
        assert!(farm.walkable(coop::gate()));
        assert!(
            farm.route(coop::gate(), horizontal(ladder(0.0).0))
                .is_some()
        );
        assert!(farm.route(coop::gate(), campfire_at() + COOK_AT).is_some());
    }

    #[test]
    fn the_camp_is_walked_into_and_out_of_between_the_benches() {
        let farm = Farm::default();
        let out = Vec2::new(0.0, -0.9);
        let fire = crate::world::campfire_at();
        for turn in 0..8 {
            let inside = fire + Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_4) * 1.15;
            if farm.walkable(inside) {
                assert!(farm.route(inside, out).is_some(), "stuck at {inside}");
            }
        }
        // The gaps between neighbouring benches are open.
        for gap in [
            Vec2::new(-1.35, 1.6),
            Vec2::new(1.35, 1.6),
            Vec2::new(0.0, -1.6),
        ] {
            assert!(farm.walkable(fire + gap), "{gap} is blocked");
        }
        // The southern house plot is open and joins the rest of the farm.
        let plot = fire + Vec2::new(0.2, 3.8);
        assert!(farm.walkable(plot), "the camp's south lawn is blocked");
        assert!(
            farm.route(plot, out).is_some(),
            "the camp's south lawn is cut off"
        );
    }

    #[test]
    fn every_villager_stands_in_the_open_and_can_be_walked_up_to() {
        let farm = Farm::default();
        for at in crate::character::villagers::spots() {
            assert!(!crate::farm::on_beds(at), "{at} is on the beds");
            // Nothing else may stand where they do.
            let crowding = crate::world::solids()
                .into_iter()
                .filter(|(other, radius)| at.distance(*other) < *radius + 0.25)
                .count();
            assert_eq!(crowding, 0, "{at} is inside something");
            let open = (0..8)
                .map(|turn| at + Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_4) * 0.8)
                .filter(|&near| farm.walkable(near))
                .count();
            assert!(open >= 6, "{at} is hemmed in: {open} of 8 sides open");
        }
    }

    #[test]
    fn every_villager_has_somewhere_to_stroll_and_can_be_walked_round() {
        let mut farm = Farm::default();
        for at in villagers::spots() {
            let ways = (0..16)
                .map(|turn| at + Vec2::from_angle(turn as f32 * std::f32::consts::PI / 8.0) * 2.0)
                .filter(|&to| farm.strollable(at, to))
                .count();
            assert!(ways >= 3, "{at} has {ways} ways to go");
        }
        let at = villagers::spots().next().unwrap();
        assert!(farm.walkable(at));
        farm.folk = vec![at];
        assert!(!farm.walkable(at));
        assert!(taken(at));
    }

    #[test]
    fn quay_has_a_clear_walkway_and_a_solid_edge() {
        let farm = Farm::default();
        let lane = dock_at() - Vec2::X * 1.25;
        let start = lane - Vec2::Y * 5.5;
        let end = lane + Vec2::Y * 5.5;
        assert!(farm.route(start, end).is_some());
        for step in 0..=44 {
            assert!(farm.walkable(start.lerp(end, step as f32 / 44.0)));
        }
        let edge = Vec3::new(dock_at().x + 0.1, 0.0, dock_at().y);
        assert_eq!(farm.keep_ashore(edge, edge + Vec3::X * 0.1, 0.0), edge);
        assert!(hull_stops(
            dock_at() + Vec2::X,
            dock_at() + Vec2::X * 0.85,
            None
        ));
        assert!(relief::footing(dock_at()) - super::shore::WATER_LEVEL > 0.6);
    }

    #[test]
    fn cargo_trees_and_walls_block_and_let_go() {
        let farm = Farm::default();
        for solid in [
            dock_at() + Vec2::new(-0.33, -5.5),
            crate::world::campfire_at() - Vec2::X * 2.05,
            farmhouse_at() + Vec2::new(1.95, 1.2),
        ] {
            assert!(!farm.walkable(solid), "{solid} is open");
        }
        for clear in [dock_at(), stand_at(), house_at(), coop::gate()] {
            assert!(farm.walkable(clear), "{clear} is blocked");
        }
        let inside = farmhouse_at() + Vec2::new(1.95, 1.2);
        assert!(!LAND.stops(inside, inside + Vec2::X * 0.05));
        assert!(LAND.stops(inside, inside - Vec2::X * 0.05));
    }

    #[test]
    fn open_sea_from_port_to_every_island() {
        let from = horizontal(moored()) + Vec2::X * 8.0;
        for (x, z, radius, _) in relief::ISLANDS {
            let middle = Vec2::new(x, z);
            assert!(
                middle.distance(dock_at()) - radius > 30.0,
                "{middle} crowds the port"
            );
            assert!(SEA.covers(middle));
            let short = from.lerp(middle, 1.0 - (radius * 1.3 + 2.0) / from.distance(middle));
            for i in 0..100 {
                let at = from.lerp(short, i as f32 / 100.0);
                assert!(!SEA.covers(at), "blocked at {at}");
            }
        }
    }

    #[test]
    fn every_slip_opens_only_for_its_own_boat() {
        for slip in 0..marina::SLIP_COUNT {
            let start = marina::berth(slip);
            for i in 0..60 {
                let a = start + Vec2::X * (i as f32 * 0.1);
                let b = a + Vec2::X * 0.1;
                assert!(
                    !hull_stops(a, b, Some(slip)),
                    "cannot leave slip {slip} at {a}"
                );
                assert!(
                    !hull_stops(b, a, Some(slip)),
                    "cannot return to slip {slip} at {b}"
                );
            }
            let approach = start + Vec2::X * 3.55;
            assert!(hull_stops(approach, approach - Vec2::X * 0.2, None));
        }
    }

    #[test]
    fn a_hull_stops_at_jetties_and_boats_but_reaches_its_berth() {
        // Bow first into the near jetty and into a moored boat.
        for (from, to) in [(Vec2::new(2.0, 0.3), Vec2::new(2.0, 1.2))]
            .into_iter()
            .chain([(Vec2::new(6.5, 7.2), Vec2::new(4.3, 7.2))])
        {
            let steps = 40;
            assert!(
                (0..steps).any(|i| hull_stops(
                    dock_at() + from.lerp(to, i as f32 / steps as f32),
                    dock_at() + from.lerp(to, (i + 1) as f32 / steps as f32),
                    None,
                )),
                "sailed through to {to}"
            );
        }
        let berth = horizontal(moored());
        for i in 0..60 {
            let at = berth + Vec2::X * (6.0 - i as f32 * 0.1);
            assert!(!hull_stops(at, at - Vec2::X * 0.1, None), "blocked at {at}");
        }
    }
}
