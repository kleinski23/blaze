//! The west pond: its ragged shore, what grows and lies about it, the fish in it and the
//! hidden jetty on its far side.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::{POND, POND_RADIUS, shore};
use crate::visual::{self, Piece, Seat, Shape, Visuals};
use crate::world::Glow;

/// The farthest the shore gets from the middle.
pub(crate) const REACH: f32 = POND_RADIUS * 1.27;

/// How far the shore lies from the middle, `angle` round from east.
fn rim(angle: f32) -> f32 {
    POND_RADIUS
        * (1.0
            + 0.14 * (angle * 2.0 + 0.7).sin()
            + 0.09 * (angle * 3.0 + 2.4).sin()
            + 0.04 * (angle * 7.0).sin())
}

/// Metres inside the shore; below zero on land.
pub(crate) fn within(at: Vec2) -> f32 {
    let out = at - POND;
    rim(out.to_angle()) - out.length()
}

/// A spot `beyond` metres outside the shore, or inside it where that is below zero.
pub(crate) fn bank(angle: f32, beyond: f32) -> Vec2 {
    POND + Vec2::from_angle(angle) * (rim(angle) + beyond)
}

/// The jetty tucked into the west bank: a walkway out to a broad head. Lengths run east
/// from the root, widths are from the middle to the edge of the deck.
const JETTY: f32 = 4.0;
const HEAD: f32 = 2.4;
const NECK_WIDE: f32 = 0.72;
const HEAD_WIDE: f32 = 1.4;
/// How far inside the deck's edge a walker is kept, clear of its posts.
const MARGIN: f32 = 0.25;

fn jetty_root() -> Vec2 {
    bank(PI, 0.5)
}

/// A jetty's deck from the root out: where each stretch ends and its half width.
type Decks = [(f32, f32)];

const COVE_DECKS: [(f32, f32); 2] = [(HEAD, NECK_WIDE), (JETTY, HEAD_WIDE)];
/// The stretches of a deck as where each begins, ends and its half width.
fn stretches(decks: &Decks) -> impl Iterator<Item = (f32, f32, f32)> {
    let starts = std::iter::once(0.0).chain(decks.iter().map(|&(end, _)| end));
    starts
        .zip(decks)
        .map(|(start, &(end, wide))| (start, end, wide))
}

fn on_jetty(out: Vec2, decks: &Decks) -> bool {
    stretches(decks)
        .find(|&(_, end, _)| out.x < end)
        .is_some_and(|(_, _, wide)| out.y.abs() <= wide - MARGIN)
        && out.x >= 0.0
        && out.x <= decks[decks.len() - 1].0 - MARGIN
}

/// Open water, where nobody walks.
pub(crate) fn water(at: Vec2) -> bool {
    within(at) > 0.0 && !on_jetty(at - jetty_root(), &COVE_DECKS)
}

/// Whether someone is out on the hidden jetty or just behind it.
pub(super) fn in_cove(at: Vec2) -> bool {
    at.distance(jetty_root() + Vec2::X * JETTY * 0.6) < 2.6
}

/// Stones and trees on the bank: degrees round, metres beyond the shore, model and size.
const BANKSIDE: [(f32, f32, &str, f32); 46] = [
    (24.0, 0.7, "boulder", 2.8),
    (31.0, 0.5, "boulder", 1.5),
    (27.0, 1.8, "boulder", 1.0),
    (78.0, -0.2, "flat-rock", 2.2),
    (84.0, 0.5, "boulder", 1.3),
    (103.0, 1.2, "boulder", 2.4),
    (128.0, 0.6, "boulder", 2.0),
    (133.0, 1.3, "boulder", 1.1),
    (152.0, 1.6, "boulder", 3.2),
    (160.0, 0.8, "boulder", 1.8),
    (170.0, 2.6, "boulder", 2.4),
    (189.0, 2.8, "boulder", 3.0),
    (196.0, 1.2, "boulder", 2.1),
    (204.0, 0.5, "boulder", 1.1),
    (232.0, -0.5, "boulder", 1.5),
    (238.0, -0.1, "boulder", 0.9),
    (251.0, 1.4, "boulder", 1.7),
    (270.0, 0.9, "boulder", 2.5),
    (277.0, 0.4, "flat-rock", 1.7),
    (297.0, 1.6, "boulder", 1.4),
    (318.0, -0.3, "flat-rock", 2.0),
    (324.0, 0.7, "boulder", 1.7),
    (352.0, 1.9, "boulder", 1.2),
    (15.0, 4.2, "pear", 1.2),
    (40.0, 3.0, "apple", 1.05),
    (55.0, 3.2, "pear", 1.15),
    (68.0, 5.2, "apple", 1.3),
    (88.0, 3.6, "pear", 1.0),
    (96.0, 6.0, "apple", 1.1),
    (112.0, 3.0, "apple", 1.25),
    (124.0, 5.4, "pear", 1.35),
    (140.0, 3.1, "apple", 1.3),
    (150.0, 6.0, "pear", 1.15),
    (164.0, 4.4, "apple", 1.2),
    (176.0, 4.0, "pear", 1.5),
    (185.0, 5.8, "apple", 1.35),
    (198.0, 4.0, "apple", 1.15),
    (210.0, 6.2, "pear", 1.2),
    (218.0, 2.8, "pear", 1.35),
    (232.0, 4.8, "apple", 1.25),
    (246.0, 3.0, "pear", 1.05),
    (262.0, 3.2, "apple", 1.2),
    (274.0, 5.6, "pear", 1.3),
    (290.0, 3.4, "apple", 1.0),
    (306.0, 4.6, "pear", 1.1),
    (330.0, 4.0, "apple", 0.95),
];

/// Stands of planting: degrees round, metres beyond the shore and what grows there.
const BEDS: [(f32, f32, &str); 24] = [
    (10.0, 1.1, "fern"),
    (42.0, 0.8, "bluebell"),
    (64.0, 1.2, "toadstools"),
    (98.0, 0.7, "lavender"),
    (115.0, 1.4, "foxglove"),
    (137.0, 1.0, "fern"),
    (157.0, 2.4, "bloom-bush"),
    (166.0, 1.6, "fern"),
    (194.0, 1.9, "berry-bush"),
    (210.0, 1.0, "fern"),
    (224.0, 0.8, "foxglove"),
    (248.0, 1.3, "daisy"),
    (259.0, 0.6, "pebbles"),
    (292.0, 0.8, "bluebell"),
    (306.0, 1.2, "buttercup"),
    (336.0, 1.0, "lavender"),
    (58.0, 0.3, "pebbles"),
    (120.0, 0.2, "pebbles"),
    (28.0, 2.9, "fern"),
    (80.0, 2.2, "berry-bush"),
    (145.0, 1.9, "foxglove"),
    (182.0, 1.9, "bloom-bush"),
    (240.0, 2.2, "lavender"),
    (315.0, 2.4, "fern"),
];

/// Reeds and cattails standing in the shallows, by degrees round.
const REEDS: [f32; 12] = [
    4.0, 50.0, 68.0, 92.0, 117.0, 142.0, 222.0, 250.0, 263.0, 286.0, 300.0, 344.0,
];

/// Lotus clumps: degrees round, metres beyond the shore and how many blooms.
const LOTUS: [(f32, f32, usize); 7] = [
    (48.0, -1.9, 3),
    (105.0, -1.6, 2),
    (215.0, -1.8, 3),
    (283.0, -2.2, 2),
    (335.0, -1.5, 1),
    (75.0, -2.6, 2),
    (250.0, -2.4, 3),
];

/// Trunks and rocks that stop a walker, as circles.
pub(crate) fn solids() -> Vec<(Vec2, f32)> {
    BANKSIDE
        .iter()
        .filter_map(|&(turn, beyond, name, size)| {
            let girth = match name {
                "boulder" => 0.3 * size,
                "apple" | "pear" => 0.12 * size,
                _ => return None,
            };
            Some((bank(turn.to_radians(), beyond), girth))
        })
        .chain(super::port::solids())
        .chain(super::marina::solids())
        .collect()
}

pub(super) fn dress(art: &mut Visuals, commands: &mut Commands, assets: &AssetServer) {
    let model = |commands: &mut Commands, path: String, at: Vec3, size: f32, turn: f32| {
        let place = Transform::from_translation(at)
            .with_rotation(Quat::from_rotation_y(turn))
            .with_scale(Vec3::splat(size));
        visual::scene(commands, assets, path, place, None);
    };
    let on = |at: Vec2, y: f32| Vec3::new(at.x, y, at.y);
    let flora = |name: &str| format!("farm/flora/{name}.glb#Scene0");

    for (i, (turn, beyond, name, size)) in BANKSIDE.into_iter().enumerate() {
        let at = bank(turn.to_radians(), beyond);
        let low = if beyond < 0.0 { -0.3 } else { -0.05 };
        let path = match name {
            "apple" | "pear" => format!("farm/{name}-tree.glb#Scene0"),
            _ => flora(name),
        };
        let low = if path.ends_with("tree.glb#Scene0") {
            0.0
        } else {
            low
        };
        model(commands, path, on(at, low), size, i as f32 * 2.4);
    }
    for (bed, (turn, beyond, name)) in BEDS.into_iter().enumerate() {
        for i in 0..5 {
            let k = i as f32;
            let at = bank(turn.to_radians(), beyond)
                + Vec2::from_angle(k * 2.4 + bed as f32) * (0.3 * k.sqrt());
            let size = 0.8 + 0.4 * (k * 1.7 + bed as f32).sin().abs();
            model(commands, flora(name), on(at, 0.0), size, k * 2.1);
        }
    }
    let reeds = || "farm/world/reeds.glb#Scene0".to_string();
    for (i, turn) in REEDS.into_iter().enumerate() {
        let turn = turn.to_radians();
        let at = bank(turn, -0.35);
        model(commands, reeds(), on(at, shore::WATER_LEVEL), 1.0, turn);
        // A few cattails beside each clump.
        for j in 0..4 {
            let k = j as f32;
            let at = at + Vec2::from_angle(k * 2.4 + i as f32) * (0.22 + 0.09 * k);
            let tall = 0.55 + 0.12 * ((k + i as f32) * 2.3).sin();
            let top = shore::WATER_LEVEL + tall;
            for piece in [
                Piece::new(
                    Shape::Cylinder,
                    (at.x, shore::WATER_LEVEL + tall * 0.5, at.y),
                    (0.022, tall, 0.022),
                    Color::srgb(0.36, 0.44, 0.22),
                ),
                Piece::new(
                    Shape::Cylinder,
                    (at.x, top - 0.02, at.y),
                    (0.065, 0.2, 0.065),
                    Color::srgb(0.36, 0.22, 0.13),
                ),
            ] {
                art.spawn(commands, None, piece);
            }
        }
    }
    for (turn, beyond, name, size) in [
        (72.0_f32, 0.6, "log", 1.2),
        (312.0, -0.2, "driftwood", 1.1),
        (206.0, 1.6, "stump", 1.0),
    ] {
        let turn = turn.to_radians();
        let path = format!("farm/world/{name}.glb#Scene0");
        let at = on(
            bank(turn, beyond),
            if beyond < 0.0 {
                shore::WATER_LEVEL
            } else {
                0.0
            },
        );
        model(commands, path, at, size, turn + 1.3);
    }
    lotus(art, commands, assets);
    jetty(art, commands, jetty_root(), &COVE_DECKS);
    // Stepping stones up to the pond gateway.
    for (i, (x, z)) in [(-0.35, 0.05), (-0.95, 0.25), (-1.5, 0.05)]
        .into_iter()
        .enumerate()
    {
        visual::scene(
            commands,
            assets,
            "farm/flora/flat-rock.glb#Scene0",
            Transform::from_xyz(jetty_root().x + x, -0.05, jetty_root().y + z)
                .with_rotation(Quat::from_rotation_y(i as f32 * 2.4))
                .with_scale(Vec3::new(1.1, 0.45, 1.1)),
            None,
        );
    }
}

/// Lanterns under a jetty's gateway and on its outer pile, from its root.
fn lanterns() -> [Vec3; 2] {
    [
        Vec3::new(0.12, 1.38, 0.0),
        Vec3::new(JETTY, 0.68, -HEAD_WIDE - 0.08),
    ]
}

/// Every lamp about the jetty and the port, and how wide a halo suits it.
pub(crate) fn lamp_heads() -> impl Iterator<Item = (Vec3, f32)> {
    let root = jetty_root();
    lanterns()
        .into_iter()
        .map(move |at| (Vec3::new(root.x, 0.0, root.y) + at, 0.9))
        .chain(super::port::lamp_heads())
        .chain(super::marina::lamp_heads())
}

/// Floating pads with open blooms among them.
fn lotus(art: &mut Visuals, commands: &mut Commands, assets: &AssetServer) {
    let leaf = [Color::srgb(0.25, 0.43, 0.22), Color::srgb(0.33, 0.50, 0.25)];
    let outer = Color::srgb(0.86, 0.49, 0.62);
    let inner = Color::srgb(0.97, 0.77, 0.82);
    let heart = Color::srgb(0.95, 0.75, 0.24);
    for (clump, (turn, beyond, blooms)) in LOTUS.into_iter().enumerate() {
        let middle = bank(turn.to_radians(), beyond);
        let float = commands
            .spawn((
                shore::Floating,
                Transform::from_xyz(middle.x, 0.0, middle.y),
                Visibility::Inherited,
            ))
            .id();
        let surface = shore::WATER_LEVEL + 0.016;
        for i in 0..7 {
            let k = i as f32;
            let at = Vec2::from_angle(k * 2.4 + clump as f32) * (0.27 * k.sqrt());
            let wide = 0.34 + 0.14 * (k * 2.9).sin().abs();
            art.spawn(
                commands,
                Some(float),
                Piece::new(
                    Shape::Cylinder,
                    (at.x, surface + k * 0.0008, at.y),
                    (wide, 0.012, wide * 0.86),
                    leaf[i % 2],
                )
                .turned(k * 1.3),
            );
        }
        for i in 0..blooms {
            let k = i as f32;
            let at = Vec2::from_angle(k * 2.2 + clump as f32 * 1.7) * (0.12 + 0.24 * k);
            let base = surface + 0.04;
            for (ring, color, long, out, lift, tip) in [
                (8, outer, 0.19, 0.11, 0.025, 0.45),
                (6, inner, 0.14, 0.06, 0.07, 0.95),
            ] {
                for petal in 0..ring {
                    let turn = petal as f32 * TAU / ring as f32 + ring as f32;
                    let way = Vec2::new(turn.cos(), -turn.sin()) * out;
                    art.spawn(
                        commands,
                        Some(float),
                        Piece::new(
                            Shape::Round,
                            (at.x + way.x, base + lift, at.y + way.y),
                            (long, 0.035, 0.075),
                            color,
                        )
                        .turned(turn)
                        .rolled(tip),
                    );
                }
            }
            art.spawn(
                commands,
                Some(float),
                Piece::new(
                    Shape::Round,
                    (at.x, base + 0.085, at.y),
                    (0.07, 0.05, 0.07),
                    heart,
                ),
            );
        }
    }
    // Plain lily pads between the clumps.
    for (i, (turn, beyond)) in [(20.0_f32, -1.0), (130.0, -1.1), (255.0, -1.2)]
        .into_iter()
        .enumerate()
    {
        let at = bank(turn.to_radians(), beyond);
        let float = commands
            .spawn((
                shore::Floating,
                Transform::from_xyz(at.x, 0.0, at.y),
                Visibility::Inherited,
            ))
            .id();
        visual::scene(
            commands,
            assets,
            "farm/world/lilies.glb#Scene0",
            Transform::from_xyz(0.0, shore::WATER_LEVEL + 0.012, 0.0)
                .with_rotation(Quat::from_rotation_y(i as f32 * 2.1)),
            Some(float),
        );
    }
}

/// The timber jetty: a plank deck on heavy beams and piles, with a gateway, rope rail,
/// lanterns and a seat at its head.
fn jetty(art: &mut Visuals, commands: &mut Commands, root: Vec2, decks: &Decks) {
    let planks = [
        Color::srgb(0.50, 0.33, 0.19),
        Color::srgb(0.44, 0.28, 0.17),
        Color::srgb(0.58, 0.40, 0.24),
    ];
    let timber = Color::srgb(0.29, 0.18, 0.11);
    let cap = Color::srgb(0.62, 0.45, 0.28);
    let rope = Color::srgb(0.74, 0.62, 0.42);
    let iron = Color::srgb(0.20, 0.21, 0.21);
    let mut piece = |shape, at: (f32, f32, f32), size, color, yaw: f32, roll: f32| {
        let at = (root.x + at.0, at.1, root.y + at.2);
        let piece = Piece::new(shape, at, size, color).turned(yaw).rolled(roll);
        art.spawn(commands, None, piece);
    };
    use Shape::{Bevel, Cylinder, Round};

    // Deck boards laid across, none quite alike.
    for i in 0..(decks[decks.len() - 1].0 / 0.25) as i32 {
        let k = i as f32;
        let x = 0.13 + k * 0.25;
        let wide = stretches(decks)
            .find(|&(_, end, _)| x < end)
            .map_or(NECK_WIDE, |(_, _, wide)| wide);
        let ragged = 0.07 * (k * 2.7).sin();
        piece(
            Bevel,
            (x, -0.035, 0.04 * (k * 4.1).sin()),
            (0.228, 0.085, wide * 2.0 + ragged),
            planks[(i * 7 % 3) as usize],
            0.012 * (k * 3.3).sin(),
            0.0,
        );
    }
    // Heavy beams along both edges of the walkway and round each platform.
    for side in [-1.0, 1.0] {
        for (from, to, wide) in stretches(decks) {
            piece(
                Bevel,
                ((from + to) * 0.5, -0.11, side * wide),
                (to - from + 0.18, 0.3, 0.3),
                timber,
                0.0,
                0.0,
            );
        }
    }
    for (i, &(x, wide)) in decks.iter().enumerate() {
        let wide = decks.get(i + 1).map_or(wide, |next| next.1.max(wide));
        piece(
            Bevel,
            (x, -0.11, 0.0),
            (0.3, 0.3, wide * 2.0 + 0.3),
            timber,
            0.0,
            0.0,
        );
    }

    // Piles with cross-beams and braces under the deck, standing proud of it.
    // A pair amid each walkway and at both ends of each platform.
    let mut piles = Vec::new();
    for (start, end, wide) in stretches(decks) {
        if wide > NECK_WIDE {
            piles.extend([(start, wide, 0.62), (end, wide, 0.46)]);
        } else {
            let x = if start == 0.0 {
                0.9
            } else {
                (start + end) * 0.5
            };
            piles.push((x, wide, 0.34));
        }
    }
    for &(x, wide, top) in &piles {
        piece(
            Bevel,
            (x, -0.23, 0.0),
            (0.27, 0.22, wide * 2.0 + 0.55),
            timber,
            0.0,
            0.0,
        );
        for side in [-1.0, 1.0] {
            let z = side * (wide + 0.08);
            let tall = top + 0.72;
            piece(
                Cylinder,
                (x, top - tall * 0.5, z),
                (0.36, tall, 0.36),
                timber,
                0.0,
                0.0,
            );
            piece(
                Cylinder,
                (x, top + 0.025, z),
                (0.42, 0.08, 0.42),
                cap,
                0.0,
                0.0,
            );
            for band in 0..3 {
                let y = top - 0.11 - band as f32 * 0.035;
                piece(Cylinder, (x, y, z), (0.405, 0.03, 0.405), rope, 0.0, 0.0);
            }
            // A brace from the pile up to the cross-beam.
            piece(
                Bevel,
                (x, -0.36, side * (wide - 0.2)),
                (0.6, 0.15, 0.15),
                timber,
                std::f32::consts::FRAC_PI_2,
                side * 0.62,
            );
        }
    }
    // Rope slung between the piles on the far side, sagging in the middle.
    for pair in piles.windows(2) {
        let [from, to] =
            [pair[0], pair[1]].map(|(x, wide, top)| Vec3::new(x, top - 0.12, -wide - 0.08));
        let at = |t: f32| from.lerp(to, t) - Vec3::Y * 0.16 * (t * PI).sin();
        for i in 0..6 {
            let (a, b) = (at(i as f32 / 6.0), at((i + 1) as f32 / 6.0));
            let (run, middle) = (b - a, a.midpoint(b));
            let flat = run.xz().length();
            piece(
                Bevel,
                (middle.x, middle.y, middle.z),
                (run.length() + 0.02, 0.045, 0.045),
                rope,
                (-run.z).atan2(run.x),
                run.y.atan2(flat),
            );
        }
    }

    // A gateway of two posts and a lintel where the walkway begins.
    let gate = NECK_WIDE + 0.1;
    for side in [-gate, gate] {
        piece(
            Cylinder,
            (0.12, 0.85, side),
            (0.32, 1.9, 0.32),
            timber,
            0.0,
            0.0,
        );
        piece(
            Cylinder,
            (0.12, 0.05, side),
            (0.4, 0.2, 0.4),
            iron,
            0.0,
            0.0,
        );
        piece(
            Bevel,
            (0.12, 1.55, side * 0.74),
            (0.55, 0.15, 0.15),
            timber,
            std::f32::consts::FRAC_PI_2,
            side.signum() * 0.72,
        );
    }
    piece(
        Bevel,
        (0.12, 1.78, 0.0),
        (0.32, 0.27, gate * 2.0 + 0.66),
        timber,
        0.0,
        0.0,
    );
    piece(
        Bevel,
        (0.12, 1.95, 0.0),
        (0.42, 0.09, gate * 2.0 + 0.8),
        cap,
        0.0,
        0.0,
    );
    piece(
        Cylinder,
        (0.12, 1.6, 0.0),
        (0.02, 0.2, 0.02),
        iron,
        0.0,
        0.0,
    );

    // A bench along the far edge of the head.
    let bench = -HEAD_WIDE + 0.24;
    piece(
        Bevel,
        (3.2, 0.24, bench),
        (0.95, 0.08, 0.3),
        planks[2],
        0.0,
        0.0,
    );
    for x in [2.85, 3.55] {
        piece(Bevel, (x, 0.11, bench), (0.1, 0.22, 0.24), timber, 0.0, 0.0);
    }
    // A barrel, a bucket and a coil of rope.
    let barrel = (2.72, HEAD_WIDE - 0.25);
    piece(
        Cylinder,
        (barrel.0, 0.24, barrel.1),
        (0.36, 0.46, 0.36),
        planks[0],
        0.0,
        0.0,
    );
    for y in [0.1, 0.38] {
        piece(
            Cylinder,
            (barrel.0, y, barrel.1),
            (0.385, 0.04, 0.385),
            iron,
            0.0,
            0.0,
        );
    }
    piece(
        Cylinder,
        (3.15, 0.12, HEAD_WIDE - 0.2),
        (0.22, 0.22, 0.22),
        iron,
        0.0,
        0.0,
    );
    for turn in 0..3 {
        let y = 0.025 + turn as f32 * 0.04;
        let wide = 0.34 - turn as f32 * 0.04;
        piece(
            Cylinder,
            (3.72, y, HEAD_WIDE - 0.3),
            (wide, 0.035, wide),
            rope,
            0.0,
            0.0,
        );
    }
    // A spare rod resting out over the water.
    piece(
        Bevel,
        (4.25, 0.45, -0.75),
        (1.5, 0.028, 0.028),
        cap,
        -0.18,
        0.42,
    );
    piece(
        Cylinder,
        (3.68, 0.12, -0.855),
        (0.07, 0.24, 0.07),
        iron,
        0.0,
        0.0,
    );
    let lanterns = lanterns();
    for at in lanterns {
        piece(
            Cylinder,
            (at.x, at.y + 0.13, at.z),
            (0.2, 0.045, 0.2),
            iron,
            0.0,
            0.0,
        );
        piece(
            Round,
            (at.x, at.y, at.z),
            (0.17, 0.22, 0.17),
            Color::srgb(1.0, 0.82, 0.48),
            0.0,
            0.0,
        );
        piece(
            Cylinder,
            (at.x, at.y - 0.12, at.z),
            (0.14, 0.035, 0.14),
            iron,
            0.0,
            0.0,
        );
    }
    commands.spawn((
        Seat {
            height: 0.28,
            half: 0.25,
        },
        Transform::from_xyz(root.x + 3.2, 0.0, root.y + bench),
    ));
    for at in lanterns {
        commands.spawn((
            Glow::lamp(22_000.0),
            PointLight {
                color: Color::srgb(1.0, 0.70, 0.38),
                range: 5.5,
                ..default()
            },
            Transform::from_xyz(root.x + at.x, at.y, root.y + at.z),
        ));
    }
}

/// A fish shadow circling: middle, the two radii, speed and where it started.
#[derive(Component)]
pub(crate) struct Swimmer(Vec2, Vec2, f32, f32);

#[derive(Component)]
pub(crate) struct Tail(f32);

/// Fish silhouettes, seen just under the surface.
pub(crate) fn stock(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let shape = meshes.add(Sphere::new(0.5).mesh().uv(12, 8));
    let shadow = materials.add(StandardMaterial {
        base_color: Color::srgba(0.02, 0.07, 0.09, 0.6),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        // Drawn after the water, so it does not wash over them.
        depth_bias: 1000.0,
        ..default()
    });
    for i in 0..17 {
        let k = i as f32;
        let middle = POND + Vec2::from_angle(k * 2.4) * (1.2 + (k * 1.7).sin().abs() * 3.6);
        let radii = Vec2::new(
            1.0 + (k * 2.3).sin().abs() * 1.3,
            0.8 + (k * 3.1).cos().abs(),
        );
        let speed = (0.22 + 0.2 * (k * 1.3).sin().abs()) * if i % 3 == 0 { -1.0 } else { 1.0 };
        let size = 0.75 + 0.6 * (k * 5.1).sin().abs();
        commands
            .spawn((
                Swimmer(middle, radii, speed, k * 1.9),
                Transform::from_xyz(middle.x, shore::WATER_LEVEL + 0.008, middle.y)
                    .with_scale(Vec3::splat(size)),
                Visibility::Inherited,
            ))
            .with_children(|fish| {
                fish.spawn((
                    Mesh3d(shape.clone()),
                    MeshMaterial3d(shadow.clone()),
                    Transform::from_scale(Vec3::new(0.46, 0.004, 0.15)),
                ));
                fish.spawn((
                    Tail(k),
                    Transform::from_xyz(-0.2, 0.0, 0.0),
                    Visibility::Inherited,
                ))
                .with_child((
                    Mesh3d(shape.clone()),
                    MeshMaterial3d(shadow.clone()),
                    Transform::from_xyz(-0.09, 0.0, 0.0).with_scale(Vec3::new(0.2, 0.004, 0.09)),
                ));
            });
    }
}

pub(crate) fn swim(
    time: Res<Time>,
    mut fish: Query<(&Swimmer, &mut Transform), Without<Tail>>,
    mut tails: Query<(&Tail, &mut Transform), Without<Swimmer>>,
) {
    let now = time.elapsed_secs_wrapped();
    for (&Swimmer(middle, radii, speed, start), mut at) in &mut fish {
        let turn = now * speed + start;
        let place = middle + Vec2::new(turn.cos(), turn.sin()) * radii;
        let ahead = Vec2::new(-turn.sin(), turn.cos()) * radii * speed.signum();
        at.translation.x = place.x;
        at.translation.z = place.y;
        at.rotation = Quat::from_rotation_y(-ahead.to_angle());
    }
    for (tail, mut at) in &mut tails {
        at.rotation = Quat::from_rotation_y((now * 5.0 + tail.0).sin() * 0.45);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shore_is_ragged_and_stays_on_the_land() {
        let shores = (0..360).map(|i| rim((i as f32).to_radians()));
        let (near, far) = shores.fold((f32::MAX, 0.0_f32), |(a, b), r| (a.min(r), b.max(r)));
        assert!(far - near > 1.5 && far <= REACH);
        assert!(POND.x - REACH > super::super::LAND_MIN.x);
        assert!(POND.y - REACH > super::super::LAND_MIN.z);
        // Level ground all round: clear of the ravine, the mesa and the hills.
        assert!((0..360).all(|i| {
            let at = bank((i as f32).to_radians(), 1.0);
            !crate::world::relief::steep(at)
        }));
    }

    #[test]
    fn the_hidden_jetty_can_be_walked_to_and_fished_from() {
        let farm = super::super::Farm::default();
        let end = jetty_root() + Vec2::X * (JETTY - 0.5);
        assert!(water(end + Vec2::Y * 2.0) && !water(end));
        // All the way from the yard: the only way is over the ravine bridge.
        assert!(farm.route(Vec2::new(-0.7, -0.9), end).is_some());
        assert!(in_cove(end) && super::super::near_pond(end));
    }
}
