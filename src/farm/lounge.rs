//! The paved lot beside the shop, where customers sit down with what they bought.
use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

/// The middle of the paving, and how far it reaches.
pub(crate) fn middle() -> Vec2 {
    crate::world::town::structure("lounge")
}
pub(crate) const REACH: f32 = 2.7;

/// What stands on it: model, place from the middle and turn. Benches can be sat on wherever they are.
const FURNITURE: [(&str, f32, f32, f32); 9] = [
    ("parasol-table", -0.1, -1.0, 0.0),
    ("park-bench", -0.1, -2.3, 0.0),
    ("picnic-table", 0.0, 1.5, 0.0),
    ("park-bench", 1.4, 0.2, -FRAC_PI_2),
    ("leaf-lantern", -1.6, -2.2, 0.0),
    ("leaf-lantern", -1.6, 2.4, 0.0),
    ("planter-box", 1.1, -1.5, FRAC_PI_2),
    ("kush-planter", 0.9, 2.2, 0.0),
    ("park-bench", 0.0, 2.9, PI),
];

/// The tables, which are walked round: middle and radius.
pub(super) fn tables() -> [(Vec2, f32); 2] {
    [(Vec2::new(-0.1, -1.0), 0.7), (Vec2::new(0.0, 1.5), 0.8)]
        .map(|(offset, radius)| (middle() + offset, radius))
}

pub(crate) fn build_lounge(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let flag = meshes.add(Cuboid::new(0.66, 0.06, 0.66));
    let stones = [(0.60, 0.53, 0.44), (0.66, 0.58, 0.47), (0.54, 0.49, 0.42)].map(|(r, g, b)| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            perceptual_roughness: 0.95,
            ..default()
        })
    });
    for row in 0..8 {
        for column in 0..5 {
            let at = middle() + Vec2::new(-1.5 + column as f32 * 0.7, -2.45 + row as f32 * 0.74);
            // The paving stops short of the water round the point.
            if at.x + 0.45 > super::coast(at.y) {
                continue;
            }
            let stone = stones[(row * 2 + column) % stones.len()].clone();
            let at = Transform::from_xyz(at.x, 0.0, at.y);
            if crate::quality::low() {
                commands.spawn((crate::still::Still::piece(flag.clone(), stone), at));
            } else {
                commands.spawn((Mesh3d(flag.clone()), MeshMaterial3d(stone), at));
            }
        }
    }
    for (model, x, z, turn) in FURNITURE {
        crate::visual::scene(
            &mut commands,
            &assets,
            format!("farm/yard/{model}.glb#Scene0"),
            Transform::from_xyz(middle().x + x, 0.03, middle().y + z)
                .with_rotation(Quat::from_rotation_y(turn)),
            None,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lounge_stands_on_dry_land() {
        for (model, x, z, _) in FURNITURE {
            let (x, z) = (middle().x + x, middle().y + z);
            assert!(x + 0.6 < super::super::coast(z), "{model} at {x}, {z}");
            assert!(Vec2::new(x, z).distance(middle()) <= REACH + 0.2, "{model}");
        }
    }
}
