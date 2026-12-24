//! The lie of the land: the mesa, hills, hollows, the ravine and its bridge, the boulders,
//! and the islands off the east coast. Everything here is flat zero over the farm itself.

use bevy::prelude::*;

use crate::still::{Place, Still};
use crate::visual::{self, Piece, Shape::Bevel, Visuals};

/// The mesa: middle, radius of its top, height, and the way its ramp faces.
const MESA: (Vec2, f32, f32, Vec2) = (Vec2::new(-24.6, -24.6), 3.4, 1.5, Vec2::new(0.958, 0.287));
/// How wide the mesa's cliffs are, and its ramp.
const CLIFF: f32 = 0.6;
const RAMP: f32 = 3.6;

/// Rounded rises, or hollows where the height is below zero: middle, radius and height.
const HILLS: [(f32, f32, f32, f32); 12] = [
    (-18.4, -27.8, 4.6, 1.5),
    (-14.6, -30.4, 3.4, 0.7),
    (-28.2, -30.0, 4.0, 1.0),
    (-21.6, -10.6, 3.2, 0.55),
    (-27.6, 19.0, 4.2, 1.5),
    (-26.4, 24.2, 3.4, 1.0),
    // The skyline past the edge of the farm.
    (-66.0, 0.0, 5.5, 2.4),
    (-68.0, 14.0, 6.5, 3.0),
    (-66.0, 30.0, 6.0, 2.6),
    (-27.0, -40.0, 8.0, 3.0),
    // Lower ground.
    (-26.2, -8.6, 3.4, -0.7),
    (-26.6, 3.4, 2.8, -0.55),
];

/// The ravine runs from beyond the west edge to beyond the north one, so the only way
/// over is the bridge.
const RAVINE: [Vec2; 10] = [
    Vec2::new(-74.0, -1.0),
    Vec2::new(-38.0, -11.0),
    Vec2::new(-32.0, -14.0),
    Vec2::new(-28.0, -15.6),
    Vec2::new(-22.0, -15.0),
    Vec2::new(-18.0, -17.5),
    Vec2::new(-15.6, -21.6),
    Vec2::new(-15.2, -27.0),
    Vec2::new(-16.4, -36.0),
    Vec2::new(-20.0, -56.0),
];
const RAVINE_DEPTH: f32 = 1.7;
/// Half the width at the rim, and how much of it is wall.
const RAVINE_HALF: f32 = 1.3;
const RAVINE_WALL: f32 = 0.75;

/// The plank bridge: middle, the way across, half its length and half its width.
pub(crate) const BRIDGE: (Vec2, Vec2, f32, f32) =
    (Vec2::new(-20.0, -16.25), Vec2::new(0.530, 0.848), 1.85, 0.8);
const DECK: f32 = 0.04;

/// Loose boulders: x, z and size.
pub(crate) const BOULDERS: [(f32, f32, f32); 18] = [
    (-23.9, -13.2, 2.2),
    (-25.0, -13.6, 1.3),
    (-17.2, -14.9, 1.8),
    (-16.4, -15.8, 1.1),
    (-13.4, -22.8, 2.4),
    (-13.0, -28.0, 1.6),
    (-22.8, -19.4, 2.6),
    (-28.6, -21.0, 2.0),
    (-20.6, -31.2, 2.8),
    (-19.6, -30.4, 1.4),
    (-25.6, -25.8, 1.5),
    (-23.4, -23.0, 1.0),
    (-28.4, -11.4, 1.7),
    (-24.2, -6.4, 1.2),
    (-28.0, 15.4, 2.1),
    (-27.0, 14.8, 1.1),
    (-25.2, 21.2, 1.6),
    (-27.8, 27.0, 1.9),
];

/// How near a boulder of size one can be passed.
pub(crate) const BOULDER_GIRTH: f32 = 0.3;

/// Islands far off the coast: x, z, radius and the height of the crown.
pub(crate) const ISLANDS: [(f32, f32, f32, f32); 3] = [
    (56.0, -40.0, 8.0, 2.0),
    (63.0, 0.0, 10.0, 2.6),
    (48.0, 35.0, 7.0, 1.6),
];

/// How far out from an island's middle the waterline lies, in radiuses.
const WATERLINE: f32 = 0.92;

/// How far `at` stands off the waterline of island `index`; below zero once ashore.
/// `water.wesl` draws the shallows by the same shape.
pub(crate) fn off_shore(index: usize, at: Vec2) -> f32 {
    let (x, z, radius, _) = ISLANDS[index];
    let out = at - Vec2::new(x, z);
    out.length() - radius * WATERLINE * ragged(out.y.atan2(out.x), index as f32)
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mesa(at: Vec2) -> f32 {
    let (middle, top, height, ramp) = MESA;
    let out = at - middle;
    let distance = out.length();
    let facing = out.normalize_or_zero().dot(ramp);
    let slope = CLIFF + (RAMP - CLIFF) * ease((facing - 0.72) / 0.2);
    height * ease((top + slope - distance) / slope)
}

fn hills(at: Vec2) -> f32 {
    HILLS
        .iter()
        .map(|(x, z, radius, height)| height * ease(1.0 - at.distance(Vec2::new(*x, *z)) / radius))
        .sum()
}

/// Metres from `at` to the middle of the ravine.
fn to_ravine(at: Vec2) -> f32 {
    RAVINE
        .windows(2)
        .map(|leg| {
            let along = leg[1] - leg[0];
            let t = ((at - leg[0]).dot(along) / along.length_squared()).clamp(0.0, 1.0);
            at.distance(leg[0] + along * t)
        })
        .fold(f32::MAX, f32::min)
}

/// How high the earth stands above the farm's level at `at`.
pub(crate) fn lift(x: f32, z: f32) -> f32 {
    super::sculpt::blend(Vec2::new(x, z), natural_lift(x, z))
}

/// The lift before build mode reshaped anything.
pub(super) fn natural_lift(x: f32, z: f32) -> f32 {
    // Everything raised or cut lies well west of the yard.
    if x > -8.0 {
        return 0.0;
    }
    let at = Vec2::new(x, z);
    let raised = mesa(at) + hills(at);
    let cut = ease((RAVINE_HALF - to_ravine(at)) / RAVINE_WALL);
    raised * (1.0 - cut) - RAVINE_DEPTH * cut
}

pub(super) fn on_bridge(at: Vec2) -> bool {
    let (middle, across, long, wide) = BRIDGE;
    let out = at - middle;
    out.dot(across).abs() <= long && out.perp_dot(across).abs() <= wide
}

/// The height underfoot on the ground, bridge or harbour deck.
pub(crate) fn footing(at: Vec2) -> f32 {
    if crate::farm::on_quay(at) {
        0.17
    } else if super::sculpt::rock(at) {
        0.0
    } else if on_bridge(at) {
        DECK
    } else {
        lift(at.x, at.y)
    }
}

/// Whether the ground is too steep to stand on: cliffs, ravine walls and the bridge's sides.
pub(crate) fn steep(at: Vec2) -> bool {
    const REACH: f32 = 0.15;
    if super::sculpt::rock(at) || at.x > -8.0 && !super::sculpt::near(at) {
        return false;
    }
    let here = footing(at);
    // The ravine floor is level, but nobody gets down to it.
    if here < -1.0 {
        return true;
    }
    [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y]
        .into_iter()
        .any(|way| (footing(at + way * REACH) - here).abs() > REACH * 0.95)
}

/// Whether the ground near `at` is anything but level, so nothing gets built on it.
pub(crate) fn rugged(at: Vec2) -> bool {
    [Vec2::ZERO, Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y]
        .into_iter()
        .any(|way| {
            let near = at + way * 0.6;
            on_bridge(near) || lift(near.x, near.y).abs() > 0.03
        })
}

/// Whether the ground near `at` slopes or is dug, so no decor or paving goes on it. Unlike
/// [`rugged`], a flat that was raised in build mode will do.
pub(crate) fn uneven(at: Vec2) -> bool {
    if !super::sculpt::near(at) {
        return rugged(at);
    }
    let here = lift(at.x, at.y);
    here < -0.03
        || [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y]
            .into_iter()
            .any(|way| {
                let near = at + way * 0.6;
                on_bridge(near) || (lift(near.x, near.y) - here).abs() > 0.03
            })
}

/// The bridge: thick planks on two great beams, braced square posts, two courses of
/// rail and trestles standing in the ravine.
pub(super) fn bridge(commands: &mut Commands, art: &mut Visuals) {
    let (middle, across, long, wide) = BRIDGE;
    let yaw = -across.y.atan2(across.x);
    let turn = Quat::from_rotation_y(yaw);
    let plank = Color::srgb(0.47, 0.31, 0.19);
    let pale = Color::srgb(0.57, 0.39, 0.23);
    let dark = Color::srgb(0.40, 0.26, 0.16);
    let beam = Color::srgb(0.30, 0.19, 0.12);
    let iron = Color::srgb(0.20, 0.21, 0.21);
    let mut part = |x: f32, y: f32, z: f32, size: (f32, f32, f32), color: Color, lean: f32| {
        let at = turn * Vec3::new(x, y, z) + Vec3::new(middle.x, 0.0, middle.y);
        art.spawn(
            commands,
            None,
            Piece::new(Bevel, (at.x, at.y, at.z), size, color)
                .turned(yaw)
                .rolled(lean),
        );
    };
    let boards = (long * 2.0 / 0.3).round() as i32;
    for i in 0..boards {
        let x = -long + 0.15 + i as f32 * 0.3;
        let tone = [plank, pale, dark][(i * 7 % 3) as usize];
        let ragged = 0.08 * (i as f32 * 2.7).sin();
        part(
            x,
            DECK - 0.06,
            0.0,
            (0.275, 0.12, wide * 2.0 + ragged),
            tone,
            0.0,
        );
    }
    for side in [-wide, wide] {
        // The great beam under each edge, and a kerb over the ends of the planks.
        part(
            0.0,
            DECK - 0.25,
            side * 0.86,
            (long * 2.0 + 0.3, 0.28, 0.24),
            beam,
            0.0,
        );
        part(
            0.0,
            DECK + 0.04,
            side * 0.94,
            (long * 2.0 + 0.1, 0.1, 0.16),
            dark,
            0.0,
        );
        part(0.0, 0.62, side, (long * 2.0 + 0.24, 0.15, 0.17), pale, 0.0);
        part(0.0, 0.34, side, (long * 2.0, 0.1, 0.09), plank, 0.0);
        for x in [-long, -long / 3.0, long / 3.0, long] {
            part(x, 0.28, side, (0.22, 0.86, 0.22), beam, 0.0);
            part(x, 0.74, side, (0.29, 0.08, 0.29), pale, 0.0);
            part(x, 0.53, side, (0.245, 0.055, 0.245), iron, 0.0);
        }
        // Braces leaning from the posts toward one another.
        for x in [-long * 2.0 / 3.0, 0.0, long * 2.0 / 3.0] {
            for lean in [-1.0, 1.0] {
                part(
                    x + lean * 0.3,
                    0.34,
                    side,
                    (0.62, 0.09, 0.09),
                    dark,
                    -lean * 0.62,
                );
            }
        }
    }
    // Trestles down the ravine: piles, a sill across them and a cross of braces.
    for x in [-long * 0.45, long * 0.45] {
        part(
            x,
            DECK - 0.45,
            0.0,
            (0.26, 0.2, wide * 2.0 + 0.3),
            beam,
            0.0,
        );
        for side in [-wide * 0.82, wide * 0.82] {
            part(x, -1.15, side, (0.27, 1.65, 0.27), beam, 0.0);
        }
    }
    for side in [-wide * 0.82, wide * 0.82] {
        for lean in [-0.72, 0.72] {
            part(0.0, -0.95, side, (long * 1.2, 0.13, 0.11), dark, lean);
        }
    }
}

/// The boulders about the hills and the ravine, half bedded in the ground.
pub(super) fn boulders(commands: &mut Commands, assets: &AssetServer) {
    for (i, (x, z, size)) in BOULDERS.into_iter().enumerate() {
        visual::fixture(
            commands,
            assets,
            "farm/flora/boulder.glb#Scene0".into(),
            Transform::from_xyz(x, lift(x, z) - 0.06 * size, z)
                .with_rotation(Quat::from_rotation_y(i as f32 * 2.4))
                .with_scale(Vec3::splat(size)),
        );
    }
}

/// What grows and lies on the islands: model and how large.
const ON_ISLAND: [(&str, f32); 7] = [
    ("farm/apple-tree.glb", 0.85),
    ("farm/flora/fern.glb", 1.3),
    ("farm/flora/seed-grass.glb", 1.3),
    ("farm/pear-tree.glb", 0.65),
    ("farm/flora/tuft.glb", 1.3),
    ("farm/flora/boulder.glb", 1.2),
    ("farm/flora/tuft.glb", 1.3),
];

/// A wobble that keeps a shore from being a circle.
fn ragged(angle: f32, island: f32) -> f32 {
    1.0 + 0.11 * (angle * 3.0 + island * 2.1).sin() + 0.06 * (angle * 7.0 + island).sin()
}

/// An island's height `out` from the middle, in radiuses: seabed, beach, then the crown.
fn island_height(out: f32, crown: f32) -> f32 {
    if out >= 1.0 {
        -0.65 - 1.1 * ease((out - 1.0) / 0.3)
    } else if out >= 0.72 {
        -0.65 + 0.75 * ease((1.0 - out) / 0.28)
    } else {
        0.1 + (crown - 0.1) * ease((0.72 - out) / 0.55)
    }
}

/// The islands as one mesh each: positions, colours and triangles.
pub(super) fn island_meshes() -> impl Iterator<Item = (Vec<[f32; 3]>, Vec<[f32; 4]>, Vec<u32>)> {
    const AROUND: u32 = 64;
    const RINGS: [f32; 15] = [
        0.0, 0.1, 0.2, 0.3, 0.4, 0.48, 0.56, 0.64, 0.72, 0.8, 0.88, 0.95, 1.0, 1.12, 1.3,
    ];
    ISLANDS
        .into_iter()
        .enumerate()
        .map(|(index, (x, z, radius, crown))| {
            let (mut positions, mut colors, mut indices) = (Vec::new(), Vec::new(), Vec::new());
            for (ring, out) in RINGS.into_iter().enumerate() {
                for step in 0..AROUND {
                    let angle = step as f32 / AROUND as f32 * std::f32::consts::TAU;
                    let reach = out * radius * ragged(angle, index as f32);
                    let height = island_height(out, crown);
                    positions.push([x + angle.cos() * reach, height, z + angle.sin() * reach]);
                    let speck = (angle * 23.0 + out * 57.0).sin() * 0.02;
                    let [r, g, b] = if out < 0.5 {
                        [0.34, 0.46, 0.25]
                    } else if out < 0.68 {
                        [0.43, 0.47, 0.27]
                    } else if out <= 0.95 {
                        [0.72, 0.60, 0.41]
                    } else {
                        [0.36, 0.39, 0.33]
                    };
                    let color = Color::srgb(r + speck, g + speck, b + speck).to_linear();
                    colors.push([color.red, color.green, color.blue, 1.0]);
                    if ring + 1 < RINGS.len() {
                        let here = ring as u32 * AROUND + step;
                        let next = ring as u32 * AROUND + (step + 1) % AROUND;
                        indices.extend([here, next, here + AROUND]);
                        indices.extend([next, next + AROUND, here + AROUND]);
                    }
                }
            }
            (positions, colors, indices)
        })
}

pub(super) fn plant_islands(commands: &mut Commands, assets: &AssetServer) {
    for (index, (x, z, radius, crown)) in ISLANDS.into_iter().enumerate() {
        // Spread evenly over the green, so a bigger island is as lush as a small one.
        let count = (radius * radius * 0.45) as usize;
        for i in 0..count {
            let (model, size) = ON_ISLAND[i % ON_ISLAND.len()];
            let out = ((i as f32 + 0.5) / count as f32).sqrt() * 0.66;
            let offset = Vec2::from_angle(index as f32 * 1.9 + i as f32 * 2.399_963) * out;
            let at = Vec2::new(x, z) + offset * radius;
            let path = format!("{model}#Scene0");
            let place =
                Transform::from_xyz(at.x, island_height(offset.length(), crown) - 0.05, at.y)
                    .with_rotation(Quat::from_rotation_y((index + i) as f32 * 2.4))
                    .with_scale(Vec3::splat(size));
            if crate::quality::low() && !model.ends_with("-tree.glb") {
                commands.spawn((Still::model(path).on(Place::Island), place));
                continue;
            }
            let grown = visual::scene(commands, assets, path, place, None);
            // Out of the way of the dive, with the rest of the land.
            commands.entity(grown).insert(super::Land);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_land_has_heights_hollows_and_a_ravine_with_one_way_over() {
        assert!(lift(MESA.0.x, MESA.0.y) > 1.4);
        assert!(lift(-26.2, -8.6) < -0.6);
        assert!(lift(-28.0, -15.6) < -1.5 && steep(Vec2::new(-28.0, -14.7)));
        // The bridge is level, and its sides are not to be stepped off.
        let (middle, across, long, wide) = BRIDGE;
        for i in -10..=10 {
            let at = middle + across * (i as f32 * 0.1 * long);
            assert!(!steep(at), "{at}");
        }
        assert!(steep(middle + across.perp() * wide));
        // Cliffs on the far side of the mesa, a walk up the ramp.
        let (mesa, top, _, ramp) = MESA;
        assert!(steep(mesa - ramp * (top + CLIFF * 0.5)));
        assert!((0..40).all(|i| !steep(mesa + ramp * (i as f32 * 0.19))));
    }

    #[test]
    fn the_farm_itself_stays_level() {
        for z in -33..=46 {
            for x in -8..=13 {
                let at = Vec2::new(x as f32, z as f32);
                assert_eq!(lift(at.x, at.y), 0.0);
                let deck = x >= 12 && (-30..=-20).contains(&z);
                assert_eq!(footing(at), if deck { 0.17 } else { 0.0 });
            }
        }
        for site in [
            crate::farm::tower_at(),
            crate::farm::POND,
            crate::farm::lighthouse_at(),
            crate::farm::farmhouse_at(),
        ] {
            assert!(!rugged(site), "{site}");
        }
    }
}
