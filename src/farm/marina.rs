//! The boat marina south of the fishing port: a walkway with finger pontoons and the
//! farmer's own boat tied up in a slip.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::shore::{self, GAIN, WATER_LEVEL};
use crate::visual::{self, Piece, Shape, Visuals};
use crate::world::lantern;

/// Where the walkway leaves the land. Lengths run east from here.
pub(super) const ROOT: Vec2 = Vec2::new(6.0 + GAIN, 12.0);
const LONG: f32 = 10.0;
const HALF: f32 = 0.75;
/// Finger pontoons run south off the walkway, this far out along it.
const FINGERS: [f32; 3] = [3.55, 6.55, 9.55];
const FINGER: Vec2 = Vec2::new(0.45, 2.25);
/// The outer slip, between the last two fingers.
const BERTH: Vec2 = Vec2::new(8.05, 2.55);
const LAMPS: [Vec2; 2] = [Vec2::new(4.6, -0.45), Vec2::new(9.6, -0.45)];

/// The decks as boxes, middle and half size.
pub(super) fn slabs() -> impl Iterator<Item = (Vec2, Vec2)> {
    let walk = (ROOT + Vec2::X * LONG * 0.5, Vec2::new(LONG * 0.5, HALF));
    std::iter::once(walk).chain(FINGERS.map(|x| (ROOT + Vec2::new(x, FINGER.y), FINGER)))
}

pub(super) fn on_deck(at: Vec2) -> bool {
    const MARGIN: f32 = 0.2;
    slabs().any(|(middle, half)| (at - middle).abs().cmple(half - MARGIN).all())
}

/// Lamp posts, as circles that stop a walker.
pub(super) fn solids() -> impl Iterator<Item = (Vec2, f32)> {
    LAMPS.map(|at| (ROOT + at, 0.18)).into_iter()
}

fn post_lamp(at: Vec2) -> Vec3 {
    Vec3::new(ROOT.x + at.x, 1.91, ROOT.y + at.y + 0.36)
}

pub(super) fn lamp_heads() -> impl Iterator<Item = (Vec3, f32)> {
    LAMPS.map(|at| (post_lamp(at), 1.3)).into_iter()
}

pub(super) fn dress(art: &mut Visuals, commands: &mut Commands, assets: &AssetServer) {
    let planks = [
        Color::srgb(0.56, 0.37, 0.21),
        Color::srgb(0.45, 0.28, 0.16),
        Color::srgb(0.63, 0.44, 0.26),
    ];
    let timber = Color::srgb(0.27, 0.16, 0.10);
    let cap = Color::srgb(0.70, 0.51, 0.31);
    let mut piece = |shape, at: Vec2, y: f32, size: (f32, f32, f32), color| {
        let at = ROOT + at;
        art.spawn(
            commands,
            None,
            Piece::new(shape, (at.x, y, at.y), size, color),
        );
    };

    // Boards across the walkway, then along each finger.
    for i in 0..(LONG / 0.27) as usize {
        let at = Vec2::new(0.15 + i as f32 * 0.27, 0.0);
        let size = (0.232, 0.085, HALF * 2.0);
        piece(Shape::Bevel, at, -0.035, size, planks[i * 7 % 3]);
    }
    for x in FINGERS {
        let long = FINGER.y * 2.0 - HALF;
        for i in 0..(long / 0.27) as usize {
            let at = Vec2::new(x, HALF + 0.14 + i as f32 * 0.27);
            let size = (FINGER.x * 2.0, 0.085, 0.232);
            piece(Shape::Bevel, at, -0.033, size, planks[i * 5 % 3]);
        }
    }
    for (middle, half) in slabs() {
        let size = (half.x * 2.0, 0.16, half.y * 2.0 - 0.06);
        piece(Shape::Bevel, middle - ROOT, -0.17, size, timber);
    }
    // Capped piles: along the far side of the walkway and at each finger's end.
    let walk = [2.0, 4.6, 7.2, 9.9].map(|x| Vec2::new(x, -HALF - 0.06));
    let ends = FINGERS.map(|x| Vec2::new(x, FINGER.y * 2.0 + 0.06));
    for at in walk.into_iter().chain(ends) {
        piece(Shape::Cylinder, at, -0.53, (0.3, 1.5, 0.3), timber);
        piece(Shape::Cylinder, at, 0.25, (0.38, 0.07, 0.38), cap);
    }

    for at in LAMPS {
        let at = ROOT + at;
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

    let float = commands
        .spawn((
            shore::Floating,
            Transform::from_xyz(ROOT.x + BERTH.x, 0.0, ROOT.y + BERTH.y),
            Visibility::Inherited,
        ))
        .id();
    visual::scene(
        commands,
        assets,
        "farm/upgrades/boat-a1.glb#Scene0",
        Transform::from_xyz(0.0, WATER_LEVEL + 0.18, 0.0).with_rotation(Quat::from_rotation_y(PI)),
        Some(float),
    );
}

#[cfg(test)]
mod tests {
    use super::super::Farm;
    use super::*;

    #[test]
    fn the_marina_is_walked_out_to_the_boat_slip() {
        let farm = Farm::default();
        let end = ROOT + Vec2::new(FINGERS[2], 4.0);
        assert!(farm.walkable(end));
        assert!(farm.route(ROOT - Vec2::X, end).is_some());
        assert!(!farm.walkable(ROOT + BERTH));
        assert!(super::super::shore::coast(ROOT.y + BERTH.y) < ROOT.x + FINGERS[1]);
    }
}
