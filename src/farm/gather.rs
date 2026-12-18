//! How chopping and mining feel: a white rim on what is about to be worked, and with each
//! swing a number, a shower of chips and a shudder.

use bevy::{
    asset::RenderAssetUsages, light::NotShadowCaster, mesh::VertexAttributeValues,
    platform::collections::HashMap, prelude::*, render::render_resource::Face,
};

use super::effects::{self, Burst, Flecks};
use super::scenery::Layer;
use super::{Farm, Obstacle, bed_top, horizontal, plot_center};

/// What one swing takes off, as shown.
const DAMAGE: u32 = 18;
/// How wide the rim is, in metres.
const RIM: f32 = 0.045;
/// How near the farmer has to stand for the bed ahead to be rimmed.
const NEAR: f32 = 1.3;
/// How long a number stays up, and how far it climbs in pixels.
const SHOWN: f32 = 0.75;
const CLIMB: f32 = 46.0;
const SHUDDER: f32 = 0.28;

impl Obstacle {
    /// Swings it takes to bring down with bare tools; growth comes up in one.
    pub(super) fn swings(self) -> usize {
        match self {
            Self::Tree | Self::Rock => 3,
            Self::Log | Self::Trunk | Self::Stump => 2,
            Self::Weeds | Self::TallGrass | Self::Thicket => 1,
        }
    }
}

/// A damage number over where the blow fell.
#[derive(Component)]
pub(crate) struct Number {
    at: Vec3,
    age: f32,
}

/// Something just struck, rocking back to rest.
#[derive(Component)]
pub(crate) struct Shudder {
    age: f32,
    rest: Quat,
}

/// The white shell drawn behind a rimmed mesh.
#[derive(Component)]
pub(crate) struct Rim(usize);

/// Answers a swing that has just landed. Runs before [`effects::burst`] takes the news.
pub(crate) fn strike(
    mut commands: Commands,
    mut burst: ResMut<Burst>,
    flecks: Res<Flecks>,
    mut roots: Query<(Entity, &Layer, &Transform, Option<&mut Shudder>)>,
) {
    let landed = burst
        .job
        .zip(burst.cleared)
        .map(|((_, bed), kind)| (bed, kind, true));
    let Some((bed, kind, felled)) = burst.struck.take().map(|(bed, kind)| (bed, kind, false)).or(landed)
    else {
        return;
    };
    if kind.swings() == 1 {
        return;
    }
    let middle = plot_center(bed);
    let at = Vec3::new(middle.x, bed_top(bed) + 0.35, middle.y);
    let chips = if kind == Obstacle::Rock {
        &flecks.stone
    } else {
        &flecks.wood
    };
    if felled {
        // It comes apart in lumps.
        effects::spray(&mut commands, &flecks, chips, at, 9, 1.8, 1.3, 0.2);
    } else {
        effects::spray(&mut commands, &flecks, chips, at, 12, 1.9, 1.3, 0.085);
        for (entity, layer, transform, shudder) in &mut roots {
            if matches!(layer, Layer::Debris(i, of) if (*i, *of) == (bed, kind)) {
                let rest = shudder.map_or(transform.rotation, |shudder| shudder.rest);
                commands.entity(entity).insert(Shudder { age: 0.0, rest });
            }
        }
    }
    commands.spawn((
        Number {
            at: at + Vec3::Y * 0.5,
            age: 0.0,
        },
        Text::new(DAMAGE.to_string()),
        TextFont {
            font_size: 26.0.into(),
            ..default()
        },
        TextColor(Color::WHITE),
        TextShadow::default(),
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
        Visibility::Hidden,
    ));
}

/// Floats each number up from its spot, then fades it away.
pub(crate) fn numbers(
    mut commands: Commands,
    time: Res<Time>,
    cameras: Query<(&Camera, &GlobalTransform), With<crate::world::YardCamera>>,
    mut numbers: Query<(
        Entity,
        &mut Number,
        &mut Node,
        &mut TextColor,
        &mut Visibility,
    )>,
) {
    let camera = cameras.single().ok();
    for (entity, mut number, mut node, mut color, mut visibility) in &mut numbers {
        number.age += time.delta_secs();
        let t = number.age / SHOWN;
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let Some(spot) = camera.and_then(|(camera, at)| camera.world_to_viewport(at, number.at).ok())
        else {
            continue;
        };
        node.left = Val::Px(spot.x - 14.0);
        node.top = Val::Px(spot.y - CLIMB * (1.0 - (1.0 - t) * (1.0 - t)));
        color.0 = Color::WHITE.with_alpha(((1.0 - t) * 3.0).min(1.0));
        *visibility = Visibility::Inherited;
    }
}

pub(crate) fn shudder(
    mut commands: Commands,
    time: Res<Time>,
    mut struck: Query<(Entity, &mut Transform, &mut Shudder)>,
) {
    for (entity, mut transform, mut shudder) in &mut struck {
        shudder.age += time.delta_secs();
        let left = (1.0 - shudder.age / SHUDDER).max(0.0);
        let lean = if super::undersea::waver() == 0.0 {
            0.0
        } else {
            (shudder.age * 48.0).sin() * 0.09 * left * left
        };
        transform.rotation = Quat::from_rotation_z(lean) * shudder.rest;
        if left == 0.0 {
            commands.entity(entity).remove::<Shudder>();
        }
    }
}

/// The mesh pushed out along its averaged normals, so hard edges do not split the rim.
fn shell(mesh: &Mesh, by: f32) -> Option<Mesh> {
    let Ok(VertexAttributeValues::Float32x3(points)) =
        mesh.try_attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return None;
    };
    let Ok(VertexAttributeValues::Float32x3(normals)) = mesh.try_attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        return None;
    };
    let key = |point: &[f32; 3]| point.map(f32::to_bits);
    let mut sums: HashMap<[u32; 3], Vec3> = HashMap::default();
    for (point, normal) in points.iter().zip(normals) {
        *sums.entry(key(point)).or_default() += Vec3::from(*normal);
    }
    let pushed: Vec<[f32; 3]> = points
        .iter()
        .map(|point| (Vec3::from(*point) + sums[&key(point)].normalize_or_zero() * by).to_array())
        .collect();
    let mut shell = Mesh::new(mesh.primitive_topology(), RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pushed);
    if let Some(indices) = mesh.try_indices_option().ok().flatten() {
        shell.insert_indices(indices.clone());
    }
    Some(shell)
}

/// Rims the tree, stump, log or rock being worked, or else the one just ahead of the farmer.
// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn rim(
    mut commands: Commands,
    farm: Res<Farm>,
    players: Query<&Transform, With<crate::character::Player>>,
    roots: Query<(Entity, &Layer)>,
    children: Query<&Children>,
    parts: Query<(&Mesh3d, &GlobalTransform), Without<Rim>>,
    rims: Query<(Entity, &Rim, &ChildOf)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut shells: Local<HashMap<AssetId<Mesh>, Handle<Mesh>>>,
    mut white: Local<Option<Handle<StandardMaterial>>>,
) {
    let bed = farm.job_bed().or_else(|| {
        let at = horizontal(players.single().ok()?.translation);
        (farm.building.is_none() && plot_center(farm.target).distance(at) < NEAR)
            .then_some(farm.target)
    });
    let target = bed.and_then(|bed| {
        let kind = farm.plots[bed].obstacle?;
        (kind.swings() > 1).then_some((bed, kind))
    });
    for (entity, rim, _) in &rims {
        if target.is_none_or(|(bed, _)| bed != rim.0) {
            commands.entity(entity).despawn();
        }
    }
    let Some((bed, kind)) = target else {
        return;
    };
    let white = white.get_or_insert_with(|| {
        materials.add(StandardMaterial {
            // Glowing black reads as flat white, and being "lit" it is painted like the
            // thing itself, so it thins out with it in front of the farmer.
            base_color: Color::BLACK,
            emissive: LinearRgba::WHITE,
            reflectance: 0.0,
            // Only the far side shows, peeping out around the thing itself.
            cull_mode: Some(Face::Front),
            ..default()
        })
    });
    for (root, layer) in &roots {
        if !matches!(layer, Layer::Debris(i, of) if (*i, *of) == (bed, kind)) {
            continue;
        }
        // A model can still be on its way, so its meshes are looked for every frame.
        for part in children.iter_descendants(root) {
            let Ok((mesh, place)) = parts.get(part) else {
                continue;
            };
            if rims.iter().any(|(.., parent)| parent.parent() == part) {
                continue;
            }
            let shell = match shells.get(&mesh.id()) {
                Some(shell) => shell.clone(),
                None => {
                    let by = RIM / place.scale().x.abs().max(0.001);
                    let Some(made) = meshes.get(&mesh.0).and_then(|mesh| shell(mesh, by)) else {
                        continue;
                    };
                    let handle = meshes.add(made);
                    shells.insert(mesh.id(), handle.clone());
                    handle
                }
            };
            commands.spawn((
                Rim(bed),
                Mesh3d(shell),
                MeshMaterial3d(white.clone()),
                ChildOf(part),
                NotShadowCaster,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shell_stands_out_evenly_and_keeps_its_corners_closed() {
        let cube = Mesh::from(Cuboid::from_length(1.0));
        let shell = shell(&cube, 0.1).unwrap();
        let points = shell
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        let out = 0.5 + 0.1 / 3f32.sqrt();
        assert!(points.iter().flatten().all(|v| (v.abs() - out).abs() < 1e-5));
    }
}
