use super::{coop, scenery::Layer};
use crate::visual::{self, Piece, Shape::*, Visuals};
use bevy::prelude::*;

#[derive(Component)]
pub(crate) struct Hen {
    index: usize,
    elapsed: f32,
}

// Local metres: paths avoid the raised henhouse, bath, feeder and open gate.
const WALKS: [[Vec2; 4]; 3] = [
    [
        Vec2::new(-0.9, 0.54),
        Vec2::new(-0.4, 0.54),
        Vec2::new(-0.2, 0.56),
        Vec2::new(-0.65, 0.56),
    ],
    [
        Vec2::new(0.55, 0.1),
        Vec2::new(1.15, 0.13),
        Vec2::new(1.2, -0.12),
        Vec2::new(0.58, -0.12),
    ],
    [
        Vec2::new(1.55, 0.36),
        Vec2::new(1.7, 0.06),
        Vec2::new(1.85, -0.2),
        Vec2::new(1.5, 0.06),
    ],
];

fn pose(index: usize, elapsed: f32) -> Transform {
    let phase = elapsed + index as f32 * 5.1;
    let leg = (phase / 7.0).floor() as usize % 4;
    let step = phase.rem_euclid(7.0);
    let from = WALKS[index][leg];
    let to = WALKS[index][(leg + 1) % 4];
    let at = from.lerp(to, (step / 4.0).min(1.0));
    let direction = to - from;
    let peck = if step >= 4.0 {
        (step * 5.0).sin().max(0.0) * 0.22
    } else {
        0.0
    };
    let bob = if step < 4.0 {
        (step * 12.0).sin().abs() * (step / 4.0 * std::f32::consts::PI).sin() * 0.012
    } else {
        0.0
    };
    Transform::from_xyz(at.x, bob, at.y).with_rotation(
        Quat::from_rotation_y(direction.x.atan2(direction.y)) * Quat::from_rotation_x(peck),
    )
}

pub(crate) fn wander(time: Res<Time>, mut hens: Query<(&mut Hen, &mut Transform)>) {
    for (mut hen, mut transform) in &mut hens {
        hen.elapsed = (hen.elapsed + time.delta_secs()).rem_euclid(28.0);
        *transform = pose(hen.index, hen.elapsed);
    }
}

pub(super) fn spawn(commands: &mut Commands, assets: &AssetServer, art: &mut Visuals) {
    let base = commands
        .spawn((
            Transform::from_xyz(coop::run().x, 0.0, coop::run().y)
                .with_scale(Vec3::splat(super::BUILDING_SCALE)),
            Visibility::Inherited,
        ))
        .id();
    let wood = visual::scene(
        commands,
        assets,
        "farm/coop-wood.glb#Scene0",
        Transform::IDENTITY,
        Some(base),
    );
    let cedar = Color::srgb(0.47, 0.25, 0.15);
    let cream = Color::srgb(0.83, 0.70, 0.48);
    let dark = Color::srgb(0.23, 0.15, 0.10);
    let trim = visual::scene(
        commands,
        assets,
        "farm/coop-trim.glb#Scene0",
        Transform::IDENTITY,
        Some(base),
    );
    if crate::quality::low() {
        commands.entity(wood).insert(crate::weld::Weld);
        commands.entity(trim).insert(crate::weld::Weld);
    }
    for index in 0..usize::from(coop::CAPACITY) {
        let hen = commands
            .spawn((
                pose(index, 0.0),
                Hen {
                    index,
                    elapsed: 0.0,
                },
                Visibility::Hidden,
                ChildOf(base),
                Layer::Hen(index as u8),
            ))
            .id();
        let plumage = [cream, cedar, Color::srgb(0.73, 0.72, 0.67)][index];
        let comb = Color::srgb(0.72, 0.25, 0.17);
        let beak = Color::srgb(0.88, 0.58, 0.21);
        let mut feather = |piece| art.spawn(commands, Some(hen), piece);
        feather(Piece::new(
            Round,
            (0., 0.19, 0.),
            (0.24, 0.24, 0.35),
            plumage,
        ));
        feather(Piece::new(
            Round,
            (0., 0.31, 0.12),
            (0.14, 0.19, 0.15),
            plumage,
        ));
        feather(Piece::new(
            Round,
            (0., 0.33, 0.207),
            (0.065, 0.04, 0.095),
            beak,
        ));
        feather(Piece::new(
            Round,
            (0., 0.407, 0.115),
            (0.042, 0.07, 0.08),
            comb,
        ));
        for side in [-1., 1.] {
            feather(Piece::new(
                Round,
                (side * 0.10, 0.18, -0.027),
                (0.08, 0.13, 0.23),
                plumage.mix(&dark, 0.18),
            ));
            feather(Piece::new(
                Round,
                (side * 0.055, 0.35, 0.162),
                (0.026, 0.025, 0.026),
                dark,
            ));
            feather(Piece::new(
                Round,
                (side * 0.045, 0.05, 0.01),
                (0.033, 0.1, 0.035),
                beak,
            ));
        }
        feather(Piece::new(
            Round,
            (0., 0.263, -0.17),
            (0.11, 0.15, 0.20),
            plumage.mix(&dark, 0.28),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hens_stay_inside_the_run_and_clear_of_the_henhouse() {
        for index in 0..usize::from(coop::CAPACITY) {
            for tick in 0..2800 {
                let at = pose(index, tick as f32 / 100.0).translation;
                assert!(at.x > -1.18 && at.x < 2.08 && at.z > -1.05 && at.z < 0.75);
                assert!(
                    at.x > 0.35 || at.z > 0.37,
                    "hen crosses the henhouse: {at:?}"
                );
                assert!(Vec2::new(at.x, at.z).distance(Vec2::new(1.78, -0.76)) > 0.5);
            }
        }
    }

    #[test]
    fn walks_move_pause_and_repeat_without_teleporting() {
        for index in 0..usize::from(coop::CAPACITY) {
            assert!(
                pose(index, 0.0)
                    .translation
                    .distance(pose(index, 28.0).translation)
                    < 0.0001
            );
            for tick in 1..2800 {
                let before = pose(index, (tick - 1) as f32 / 100.0).translation;
                let after = pose(index, tick as f32 / 100.0).translation;
                assert!(before.distance(after) < 0.005);
            }
        }
        assert_ne!(pose(0, 0.0).translation, pose(0, 2.0).translation);
        assert_eq!(pose(0, 5.0).translation, pose(0, 6.0).translation);
    }
}
