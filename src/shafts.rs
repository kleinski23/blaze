//! A bounded pool of soft additive cards for sunlight through foliage and windows.
use crate::{canopy::Tree, character::Player, farm::Farm};
use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

#[derive(Component)]
pub(crate) struct Shaft;

pub(crate) fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vec![
                [-0.12, 0.0, 0.0],
                [0.0, 0.0, 0.0],
                [0.12, 0.0, 0.0],
                [-0.7, -3.0, 0.0],
                [0.0, -3.0, 0.0],
                [0.7, -3.0, 0.0],
            ],
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 6])
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_COLOR,
            vec![
                [1.0, 1.0, 1.0, 0.0],
                [1.0, 1.0, 1.0, 0.10],
                [1.0, 1.0, 1.0, 0.0],
                [1.0, 1.0, 1.0, 0.0],
                [1.0, 1.0, 1.0, 0.0],
                [1.0, 1.0, 1.0, 0.0],
            ],
        )
        .with_inserted_indices(Indices::U32(vec![0, 3, 1, 1, 3, 4, 1, 4, 2, 2, 4, 5])),
    );
    let material = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.86, 0.55),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    for _ in 0..8 {
        commands.spawn((
            Shaft,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }
}

/// Keep only the nearest eight anchors, with fixed storage and no scene-sized sort.
fn nearest(anchors: impl Iterator<Item = Vec3>, player: Vec3) -> [Option<Vec3>; 8] {
    let mut result = [None; 8];
    let mut distances = [f32::INFINITY; 8];
    for anchor in anchors {
        let distance = anchor.distance_squared(player);
        if !distance.is_finite() || distance >= 144.0 {
            continue;
        }
        if let Some(slot) = distances.iter().position(|&old| distance < old) {
            for index in (slot + 1..8).rev() {
                distances[index] = distances[index - 1];
                result[index] = result[index - 1];
            }
            distances[slot] = distance;
            result[slot] = Some(anchor);
        }
    }
    result
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn update(
    time: Res<Time>,
    farm: Res<Farm>,
    farmer: Query<&Transform, (With<Player>, Without<Shaft>)>,
    trees: Query<&GlobalTransform, With<Tree>>,
    windows: Query<&GlobalTransform, With<crate::farm::WindowShaft>>,
    mut cards: Query<(&mut Transform, &mut Visibility), With<Shaft>>,
    mut morning: Local<Option<(u32, f32)>>,
) {
    let now = time.elapsed_secs();
    let start = match *morning {
        Some((day, start)) if day == farm.day() => start,
        _ => {
            *morning = Some((farm.day(), now));
            now
        }
    };
    let minute = crate::world::minutes(now - start);
    let weather = crate::weather::at(time.elapsed_secs_wrapped());
    let enabled = (420..1080).contains(&minute)
        && weather.rain < 0.1
        && weather.cloud < 0.3
        && !crate::weather::winter()
        && !farm.is_sailing()
        && !farm.is_diving();
    let anchors = if enabled {
        if let Ok(player) = farmer.single() {
            if farm.is_indoors() {
                nearest(
                    windows.iter().map(|t| t.translation() + Vec3::Y * 1.8),
                    player.translation,
                )
            } else {
                nearest(
                    trees.iter().map(|t| t.translation() + Vec3::Y * 2.8),
                    player.translation,
                )
            }
        } else {
            [None; 8]
        }
    } else {
        [None; 8]
    };
    for (index, (mut transform, mut visibility)) in cards.iter_mut().enumerate() {
        if let Some(Some(at)) = anchors.get(index) {
            transform.translation = *at;
            transform.rotation = Quat::from_rotation_z(-0.3) * Quat::from_rotation_y(0.7);
            *visibility = Visibility::Visible;
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shaft_system_runs_with_player_and_tree_without_query_conflicts() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Farm>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Startup, prepare)
            .add_systems(Update, update);
        app.world_mut()
            .spawn((Player::default(), Transform::default()));
        app.world_mut()
            .spawn((Tree::Oak, GlobalTransform::default()));
        app.update();

        let mut cards = app.world_mut().query_filtered::<&Visibility, With<Shaft>>();
        assert_eq!(cards.iter(app.world()).count(), 8);
        assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 1);
        assert_eq!(app.world().resource::<Assets<StandardMaterial>>().len(), 1);
    }

    #[test]
    fn retains_eight_nearest_independent_of_traversal_order() {
        let points = (1..=20).rev().map(|i| Vec3::X * i as f32);
        let result = nearest(points, Vec3::ZERO);
        for (i, point) in result.iter().enumerate() {
            assert_eq!(*point, Some(Vec3::X * (i + 1) as f32));
        }
    }

    #[test]
    fn excludes_distant_and_invalid_anchors() {
        let result = nearest(
            [Vec3::X * 12.0, Vec3::splat(f32::NAN), Vec3::ZERO].into_iter(),
            Vec3::ZERO,
        );
        assert_eq!(result[0], Some(Vec3::ZERO));
        assert!(result[1..].iter().all(Option::is_none));
    }
}
