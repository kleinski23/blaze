//! The fishing port: a narrow boardwalk out to two broad platforms, the welcome gate at its
//! mouth, the surf that breaks on its piles and the beach either side.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use super::shore::{self, GAIN, WATER_LEVEL, coast};
use crate::visual::{self, Piece, Shape, Visuals};
use crate::world::{lantern, relief};

/// Where the boardwalk leaves the land. Lengths run east from here, widths from the middle.
pub(super) const ROOT: Vec2 = Vec2::new(4.0 + GAIN, 2.5);
/// Each stretch of deck from the root out: where it ends and its half width.
const DECKS: [(f32, f32); 3] = [(7.0, 0.8), (11.0, 1.7), (16.0, 2.6)];
/// How far inside the deck's edge a walker is kept, clear of its posts.
const MARGIN: f32 = 0.25;

/// Where the piles stand along each stretch.
const PILES: [&[f32]; 3] = [&[1.6, 3.4, 5.2], &[7.15, 9.0, 10.85], &[11.2, 13.6, 15.95]];
const PILE: f32 = 0.36;
const ROPE: [Color; 2] = [Color::srgb(0.96, 0.83, 0.54), Color::srgb(0.84, 0.66, 0.38)];
/// The far side carries the rope on tall posts; the near side stays low so nothing hides the deck.
const TALL: f32 = 0.66;
const LOW: f32 = 0.16;

/// Benches along the far edge of the platforms, facing back over the deck.
const BENCHES: [Vec2; 2] = [Vec2::new(13.0 + GAIN, 1.15), Vec2::new(17.7 + GAIN, 0.3)];
/// Lamp posts, all on the far side.
const LAMPS: [Vec2; 3] = [
    Vec2::new(11.35 + GAIN, 0.97),
    Vec2::new(15.4 + GAIN, 0.08),
    Vec2::new(19.75 + GAIN, 0.08),
];

/// Rocks standing in the shallows for the sea to break on.
const ROCKS: [(f32, f32, f32); 3] = [(-3.9, 1.25, 0.55), (7.6, 1.0, 0.42), (13.4, 1.4, 0.65)];

/// How many piles and rocks the water shader foams against. Matches `water.wesl`.
pub(super) const SURF: usize = 32;

/// Each stretch as where it begins, ends and its half width.
fn stretches() -> impl Iterator<Item = (f32, f32, f32)> {
    let starts = std::iter::once(0.0).chain(DECKS.map(|(end, _)| end));
    starts
        .zip(DECKS)
        .map(|(start, (end, wide))| (start, end, wide))
}

/// The deck as boxes, middle and half size.
pub(super) fn slabs() -> impl Iterator<Item = (Vec2, Vec2)> {
    stretches().map(|(start, end, wide)| {
        let half = (end - start) * 0.5;
        (ROOT + Vec2::X * (start + half), Vec2::new(half, wide))
    })
}

pub(super) fn on_deck(at: Vec2) -> bool {
    let out = at - ROOT;
    stretches()
        .find(|&(_, end, _)| out.x < end)
        .is_some_and(|(_, _, wide)| out.y.abs() <= wide - MARGIN)
        && out.x >= 0.0
        && out.x <= DECKS[2].0 - MARGIN
}

/// Out on the two platforms, far enough for sea fish to come by.
pub(super) fn far_out(at: Vec2) -> bool {
    on_deck(at) && at.x >= ROOT.x + DECKS[0].0
}

/// The benches as obstacles, middle and half size.
pub(super) fn bench_slabs() -> impl Iterator<Item = (Vec2, Vec2)> {
    BENCHES.into_iter().map(|at| (at, Vec2::new(0.62, 0.26)))
}

/// Lamp posts, as circles that stop a walker.
pub(super) fn solids() -> impl Iterator<Item = (Vec2, f32)> {
    LAMPS.map(|at| (at, 0.22)).into_iter()
}

pub(super) fn rocks() -> impl Iterator<Item = (Vec2, f32)> {
    ROCKS.into_iter().map(|(z, out, size)| {
        let at = Vec2::new(coast(z) + out, z);
        (at, size)
    })
}

/// Every pile: where it stands in the world and how high it rises.
fn piles() -> impl Iterator<Item = (Vec2, f32)> {
    stretches().zip(PILES).flat_map(|((_, _, wide), along)| {
        along.iter().flat_map(move |&x| {
            [(-1.0, TALL), (1.0, LOW)]
                .map(|(side, top)| (ROOT + Vec2::new(x, side * (wide + 0.08)), top))
        })
    })
}

/// What the sea breaks against: the piles standing in water, then the rocks.
fn breakers() -> impl Iterator<Item = (Vec2, f32)> {
    piles()
        .filter(|(at, _)| at.x > coast(at.y) + 0.4)
        .map(|(at, _)| (at, PILE * 0.5))
        .chain(rocks().map(|(at, size)| (at, size * 0.45)))
}

/// The breakers as the water shader reads them: x, z and radius.
pub(super) fn surf() -> [Vec4; SURF] {
    let mut all = [Vec4::ZERO; SURF];
    for (slot, (at, radius)) in all.iter_mut().zip(breakers()) {
        *slot = Vec4::new(at.x, at.y, radius, 0.0);
    }
    all
}

/// Where the lantern hangs on the lamp post standing at `at`: over the deck.
fn post_lamp(at: Vec2) -> Vec3 {
    Vec3::new(at.x, 1.91, at.y + 0.36)
}

/// Every lamp about the port, and how wide a halo suits it.
pub(super) fn lamp_heads() -> impl Iterator<Item = (Vec3, f32)> {
    LAMPS.map(|at| (post_lamp(at), 1.8)).into_iter()
}

pub(super) fn dress(art: &mut Visuals, commands: &mut Commands, assets: &AssetServer) {
    deck(art, commands);
    posts(art, commands);
    for at in BENCHES {
        visual::scene(
            commands,
            assets,
            "farm/yard/park-bench.glb#Scene0",
            Transform::from_xyz(at.x, 0.01, at.y).with_scale(Vec3::splat(0.8)),
            None,
        );
    }
    for at in LAMPS {
        visual::scene(
            commands,
            assets,
            "farm/yard/lamp-post.glb#Scene0",
            Transform::from_xyz(at.x, -0.04, at.y),
            None,
        );
    }
    for (at, _) in lamp_heads() {
        commands.spawn((lantern(), Transform::from_translation(at)));
    }
    beach(art, commands, assets);
}

fn deck(art: &mut Visuals, commands: &mut Commands) {
    let planks = [
        Color::srgb(0.56, 0.37, 0.21),
        Color::srgb(0.45, 0.28, 0.16),
        Color::srgb(0.63, 0.44, 0.26),
        Color::srgb(0.50, 0.32, 0.19),
    ];
    let timber = Color::srgb(0.27, 0.16, 0.10);
    let trim = Color::srgb(0.36, 0.22, 0.12);
    let shadow = Color::srgb(0.09, 0.06, 0.04);
    let iron = Color::srgb(0.17, 0.17, 0.17);
    let mut piece = |shape, at: (f32, f32, f32), size, color, yaw: f32| {
        let at = (ROOT.x + at.0, at.1, ROOT.y + at.2);
        art.spawn(
            commands,
            None,
            Piece::new(shape, at, size, color).turned(yaw),
        );
    };
    use Shape::{Bevel, Cylinder};

    // Boards laid across with a gap between, dark underneath so each one stands out.
    for i in 0..(DECKS[2].0 / 0.27) as i32 {
        let k = i as f32;
        let x = 0.15 + k * 0.27;
        let wide = stretches()
            .find(|&(_, end, _)| x < end)
            .map_or(DECKS[2].1, |(_, _, wide)| wide);
        let ragged = 0.06 * (k * 2.7).sin();
        piece(
            Bevel,
            (x, -0.035 + 0.006 * (k * 5.3).sin(), 0.03 * (k * 4.1).sin()),
            (0.232, 0.085, wide * 2.0 + ragged),
            planks[(i * 7 % 4) as usize],
            0.01 * (k * 3.3).sin(),
        );
        for side in [-1.0, 1.0] {
            piece(
                Cylinder,
                (x, 0.008, side * (wide - 0.26)),
                (0.045, 0.012, 0.045),
                iron,
                0.0,
            );
        }
    }
    for (start, end, wide) in stretches() {
        let (middle, long) = ((start + end) * 0.5, end - start);
        piece(
            Bevel,
            (middle, -0.105, 0.0),
            (long, 0.05, wide * 2.0 - 0.1),
            shadow,
            0.0,
        );
        for side in [-1.0, 1.0] {
            // A raised kerb, the deep beam under it and a shadow line between.
            piece(
                Bevel,
                (middle, 0.035, side * (wide - 0.08)),
                (long, 0.07, 0.15),
                trim,
                0.0,
            );
            piece(
                Bevel,
                (middle, -0.13, side * wide),
                (long + 0.12, 0.2, 0.22),
                timber,
                0.0,
            );
            piece(
                Bevel,
                (middle, -0.27, side * (wide - 0.06)),
                (long, 0.1, 0.12),
                shadow,
                0.0,
            );
        }
    }
    // Kerbs and beams across every step out and across the far end.
    let mut narrow = DECKS[0].1;
    for (i, (x, wide)) in DECKS.into_iter().enumerate() {
        let next = DECKS.get(i + 1).map(|&(_, wide)| wide);
        let outer = next.unwrap_or(wide);
        piece(
            Bevel,
            (x, -0.13, 0.0),
            (0.24, 0.2, outer * 2.0 + 0.2),
            timber,
            0.0,
        );
        // Kerb only the ledges beside the way through.
        let through = if next.is_some() { wide } else { 0.0 };
        narrow = narrow.max(through);
        for side in [-1.0, 1.0] {
            piece(
                Bevel,
                (
                    x + if next.is_some() { 0.07 } else { -0.07 },
                    0.035,
                    side * (through + outer) * 0.5,
                ),
                (0.15, 0.07, outer - through),
                trim,
                0.0,
            );
        }
    }
}

/// A bar run from `from` to `to`.
fn bar(art: &mut Visuals, commands: &mut Commands, from: Vec3, to: Vec3, thick: f32, color: Color) {
    let (run, middle) = (to - from, from.midpoint(to));
    let piece = Piece::new(
        Shape::Bevel,
        (middle.x, middle.y, middle.z),
        (run.length() + 0.02, thick, thick),
        color,
    )
    .turned((-run.z).atan2(run.x))
    .rolled(run.y.atan2(run.xz().length()));
    art.spawn(commands, None, piece);
}

/// A round length of rope from `from` to `to`.
fn line(
    art: &mut Visuals,
    commands: &mut Commands,
    from: Vec3,
    to: Vec3,
    thick: f32,
    color: Color,
) {
    let (run, middle) = (to - from, from.midpoint(to));
    let piece = Piece::new(
        Shape::Cylinder,
        (middle.x, middle.y, middle.z),
        (thick, run.length() + 0.02, thick),
        color,
    )
    .turned((-run.z).atan2(run.x))
    .rolled(run.y.atan2(run.xz().length()) - FRAC_PI_2);
    art.spawn(commands, None, piece);
}

/// Piles with cross braces under the deck, and the rope slung along the far side.
fn posts(art: &mut Visuals, commands: &mut Commands) {
    let brace = Color::srgb(0.22, 0.13, 0.08);
    for (at, top) in piles() {
        pile(art, commands, at, top);
    }
    for ((_, _, wide), along) in stretches().zip(PILES) {
        for side in [-1.0, 1.0] {
            let z = ROOT.y + side * (wide + 0.08);
            for pair in along.windows(2) {
                let [a, b] = [pair[0], pair[1]].map(|x| ROOT.x + x);
                for (from, to) in [(-0.2, -0.56), (-0.56, -0.2)] {
                    bar(
                        art,
                        commands,
                        Vec3::new(a, from, z),
                        Vec3::new(b, to, z),
                        0.09,
                        brace,
                    );
                }
            }
        }
    }
    let far: Vec<Vec2> = piles()
        .filter(|&(_, top)| top == TALL)
        .map(|(at, _)| at)
        .collect();
    rope(art, commands, &far);
    for at in [far[4], far[7]] {
        ring_buoy(art, commands, at);
    }
}

/// A pile with its cap and lashing, its head `top` above the deck.
pub(super) fn pile(art: &mut Visuals, commands: &mut Commands, at: Vec2, top: f32) {
    let timber = Color::srgb(0.31, 0.19, 0.11);
    let cap = Color::srgb(0.70, 0.51, 0.31);
    let weed = Color::srgb(0.13, 0.19, 0.12);
    // Out at sea they reach below the deepest trough.
    const FOOT: f32 = -1.25;
    for (y, tall, wide, color) in [
        ((top + FOOT) * 0.5, top - FOOT, PILE, timber),
        // Dark and green where the tide wets it.
        (-0.47, 0.2, PILE + 0.015, weed),
        (top + 0.035, 0.08, PILE + 0.09, cap),
        (top + 0.095, 0.05, PILE - 0.08, cap),
        (top - 0.07, 0.035, PILE + 0.045, ROPE[0]),
        (top - 0.115, 0.035, PILE + 0.045, ROPE[1]),
    ] {
        let piece = Piece::new(Shape::Cylinder, (at.x, y, at.y), (wide, tall, wide), color);
        art.spawn(commands, None, piece);
    }
}

/// Two heavy lines of rope from post to post, twisted light and dark.
pub(super) fn rope(art: &mut Visuals, commands: &mut Commands, along: &[Vec2]) {
    for pair in along.windows(2) {
        for (height, sag) in [(TALL - 0.09, 0.17), (TALL - 0.38, 0.11)] {
            let [from, to] = [pair[0], pair[1]].map(|at| Vec3::new(at.x, height, at.y));
            let at = |t: f32| from.lerp(to, t) - Vec3::Y * sag * (t * PI).sin();
            for i in 0..8 {
                let (a, b) = (at(i as f32 / 8.0), at((i + 1) as f32 / 8.0));
                line(art, commands, a, b, 0.046, ROPE[i % 2]);
            }
        }
    }
}

/// A red and white ring hung on the post at `at`.
pub(super) fn ring_buoy(art: &mut Visuals, commands: &mut Commands, at: Vec2) {
    for i in 0..16 {
        let turn = i as f32 * PI / 8.0;
        let red = (i / 2) % 2 == 0;
        let piece = Piece::new(
            Shape::Round,
            (
                at.x + 0.17 * turn.cos(),
                0.33 + 0.17 * turn.sin(),
                at.y + 0.21,
            ),
            (0.1, 0.1, 0.08),
            if red {
                Color::srgb(0.71, 0.24, 0.17)
            } else {
                Color::srgb(0.95, 0.91, 0.80)
            },
        );
        art.spawn(commands, None, piece);
    }
}

/// Pebbles, flowers, driftwood and gear along the shore either side of the port.
fn beach(art: &mut Visuals, commands: &mut Commands, assets: &AssetServer) {
    let model = |commands: &mut Commands, path: String, at: Vec3, size: f32, turn: f32| {
        let place = Transform::from_translation(at)
            .with_rotation(Quat::from_rotation_y(turn))
            .with_scale(Vec3::splat(size));
        visual::fixture(commands, assets, path, place);
    };
    let flora = |name: &str| format!("farm/flora/{name}.glb#Scene0");
    let ashore = |x: f32, z: f32| Vec3::new(x, relief::footing(Vec2::new(x, z)), z);
    let shells = [
        Color::srgb(0.95, 0.88, 0.76),
        Color::srgb(0.91, 0.67, 0.55),
        Color::srgb(0.82, 0.73, 0.62),
    ];
    let star = Color::srgb(0.83, 0.39, 0.22);

    for i in 0..44 {
        let k = i as f32;
        let z = -17.0 + k * 0.9 + 0.3 * (k * 2.1).sin();
        // The boardwalks land here.
        if (z - ROOT.y).abs() < 1.5 || (z - super::marina::ROOT.y).abs() < 1.5 {
            continue;
        }
        let edge = coast(z);
        // Stones washing in and out of the waterline, few on open sand.
        if i % 4 == 0 || shore::sandy(z) < 0.5 {
            model(
                commands,
                flora(if i % 5 == 0 { "flat-rock" } else { "pebbles" }),
                Vec3::new(edge + 0.02, WATER_LEVEL - 0.03, z),
                0.9 + 0.5 * (k * 1.3).sin().abs(),
                k * 2.4,
            );
        }
        // Grass and flowers along the edge of the meadow.
        let plant = [
            "tuft",
            "seed-grass",
            "daisy",
            "tuft",
            "buttercup",
            "lavender",
        ][i % 6];
        model(
            commands,
            flora(plant),
            ashore(
                shore::turf_line(z) - 0.6 - 0.25 * (k * 3.7).sin().abs(),
                z + 0.35,
            ),
            0.85 + 0.35 * (k * 2.3).sin().abs(),
            k,
        );
        if i % 3 == 1 {
            for j in 0..4 {
                let k = k + j as f32 * 1.9;
                let x = edge - 0.32 - 0.9 * shore::sandy(z) - 0.12 * k.sin();
                let z = z - 0.3 + 0.19 * j as f32;
                let piece = Piece::new(
                    Shape::Round,
                    (x, ashore(x, z).y + 0.02, z),
                    (0.09, 0.045, 0.07),
                    shells[(i + j) % 3],
                )
                .turned(k * 2.0);
                art.spawn(commands, None, piece);
            }
        }
        if i % 13 == 6 {
            let at = ashore(edge - 0.38, z - 0.1);
            for arm in 0..5 {
                let turn = arm as f32 * 2.0 * PI / 5.0 + k;
                let piece = Piece::new(
                    Shape::Round,
                    (
                        at.x + 0.08 * turn.cos(),
                        at.y + 0.025,
                        at.z - 0.08 * turn.sin(),
                    ),
                    (0.19, 0.045, 0.065),
                    star,
                )
                .turned(turn);
                art.spawn(commands, None, piece);
            }
        }
    }
    for (z, name, size) in [
        (-9.5, "driftwood", 1.1),
        (5.6, "driftwood", 0.85),
        (20.5, "log", 1.0),
    ] {
        model(
            commands,
            format!("farm/world/{name}.glb#Scene0"),
            ashore(coast(z) - 0.45 - 1.3 * shore::sandy(z), z),
            size,
            z * 1.7,
        );
    }
    for (i, (at, size)) in rocks().enumerate() {
        model(
            commands,
            "farm/world/sea-rock-a.glb#Scene0".into(),
            Vec3::new(at.x, WATER_LEVEL - 0.2, at.y),
            size,
            i as f32 * 2.1,
        );
    }
    // Marker buoys riding the swell off the platforms.
    for at in [Vec2::new(22.0 + GAIN, -0.8), Vec2::new(22.0 + GAIN, 6.4)] {
        let float = commands
            .spawn((
                shore::Floating,
                Transform::from_xyz(at.x, 0.0, at.y),
                Visibility::Inherited,
            ))
            .id();
        for (y, wide, tall, color) in [
            (0.02, 0.42, 0.26, Color::srgb(0.71, 0.24, 0.17)),
            (0.19, 0.26, 0.12, Color::srgb(0.95, 0.91, 0.80)),
            (0.34, 0.06, 0.28, Color::srgb(0.20, 0.21, 0.21)),
        ] {
            let piece = Piece::new(
                Shape::Cylinder,
                (0.0, WATER_LEVEL + y, 0.0),
                (wide, tall, wide),
                color,
            );
            art.spawn(commands, Some(float), piece);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Farm;
    use super::*;

    #[test]
    fn the_port_is_walked_and_fished_but_stops_at_the_edge() {
        let farm = Farm::default();
        let end = ROOT + Vec2::X * 15.5;
        assert!(BENCHES.into_iter().all(|at| !farm.walkable(at)));
        assert!(solids().all(|(at, _)| !farm.walkable(at)));
        assert!(farm.route(ROOT - Vec2::X, end).is_some());
        assert!(super::super::fishing::water_at(end, false).is_some());
        assert!(!far_out(ROOT + Vec2::X * 4.0));
        assert!(far_out(ROOT + Vec2::X * 9.0) && far_out(end));
        let from = Vec3::new(end.x, 0.0, end.y);
        assert_eq!(farm.keep_ashore(from, from + Vec3::X, 0.0), from);
        assert!(!farm.walkable(end + Vec2::Y * 2.9));
        // Beside the boardwalk is open water.
        assert!(!farm.walkable(ROOT + Vec2::new(5.0, 1.2)));
        assert!(super::super::solid::hull_stops(
            end + Vec2::X * 2.5,
            end + Vec2::X * 2.0,
            None,
        ));
    }

    #[test]
    fn every_breaker_reaches_the_shader() {
        assert!(breakers().count() <= SURF);
    }
}
