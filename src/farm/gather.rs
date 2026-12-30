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
/// How far back a chosen piece's rim is drawn, some 3% of the way from the camera, so that it
/// only shows around the piece and not between its drawers and shelves.
const BEHIND: f32 = -250_000.0;
/// Such a rim has to be seen from across a room.
const CHOSEN_RIM: f32 = 0.07;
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

/// The white shell drawn behind a rimmed mesh, and the model it rims.
#[derive(Component)]
pub(crate) struct Rim(Entity);

/// A model to rim: the furniture or decoration pointed at, in reach or in hand.
#[derive(Component)]
pub(crate) struct Chosen;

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
    let Some((bed, kind, felled)) = burst
        .struck
        .take()
        .map(|(bed, kind)| (bed, kind, false))
        .or(landed)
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
        let Some(spot) =
            camera.and_then(|(camera, at)| camera.world_to_viewport(at, number.at).ok())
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
    let Ok(VertexAttributeValues::Float32x3(points)) = mesh.try_attribute(Mesh::ATTRIBUTE_POSITION)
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

/// Rims the tree, stump, log or rock being worked, or else the one just ahead of the farmer,
/// and whatever is [`Chosen`].
// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn rim(
    mut commands: Commands,
    farm: Res<Farm>,
    players: Query<&Transform, With<crate::character::Player>>,
    roots: Query<(Entity, &Layer)>,
    chosen: Query<Entity, With<Chosen>>,
    children: Query<&Children>,
    parts: Query<(&Mesh3d, &GlobalTransform), Without<Rim>>,
    rims: Query<(Entity, &Rim, &ChildOf)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut shells: Local<HashMap<(AssetId<Mesh>, bool), Handle<Mesh>>>,
    mut whites: Local<Option<[Handle<StandardMaterial>; 2]>>,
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
    let roots: Vec<Entity> = roots
        .iter()
        .filter(|(_, layer)| matches!(layer, Layer::Debris(i, of) if target == Some((*i, *of))))
        .map(|(root, _)| root)
        .chain(&chosen)
        .collect();
    for (entity, rim, _) in &rims {
        if !roots.contains(&rim.0) {
            commands.entity(entity).try_despawn();
        }
    }
    if roots.is_empty() {
        return;
    }
    let whites = whites.get_or_insert_with(|| {
        [0.0, BEHIND].map(|depth_bias| {
            materials.add(StandardMaterial {
                // Glowing black reads as flat white, and being "lit" it is painted like the
                // thing itself, so it thins out with it in front of the farmer.
                base_color: Color::BLACK,
                emissive: LinearRgba::WHITE,
                reflectance: 0.0,
                // Only the far side shows, peeping out around the thing itself.
                cull_mode: Some(Face::Front),
                depth_bias,
                ..default()
            })
        })
    });
    for root in roots {
        let picked = chosen.contains(root);
        // A model can still be on its way, so its meshes are looked for every frame.
        for part in children.iter_descendants(root) {
            let Ok((mesh, place)) = parts.get(part) else {
                continue;
            };
            if rims.iter().any(|(.., parent)| parent.parent() == part) {
                continue;
            }
            let shell = match shells.get(&(mesh.id(), picked)) {
                Some(shell) => shell.clone(),
                None => {
                    let rim = if picked { CHOSEN_RIM } else { RIM };
                    let by = rim / place.scale().x.abs().max(0.001);
                    let Some(made) = meshes.get(&mesh.0).and_then(|mesh| shell(mesh, by)) else {
                        continue;
                    };
                    let handle = meshes.add(made);
                    shells.insert((mesh.id(), picked), handle.clone());
                    handle
                }
            };
            commands.spawn((
                Rim(root),
                Mesh3d(shell),
                MeshMaterial3d(whites[usize::from(picked)].clone()),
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
        assert!(
            points
                .iter()
                .flatten()
                .all(|v| (v.abs() - out).abs() < 1e-5)
        );
    }
}
