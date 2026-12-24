use super::{coop, scenery::Layer};
use crate::visual::{self, Piece, Shape::*, Visuals};
use bevy::prelude::*;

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
    for (index, (x, z)) in [(-0.8, 0.52), (0.25, 0.6), (0.75, 0.05)]
        .into_iter()
        .enumerate()
    {
        let hen = commands
            .spawn((
                Transform::from_xyz(x, 0.0, z)
                    .with_rotation(Quat::from_rotation_y(index as f32 * 1.8)),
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
