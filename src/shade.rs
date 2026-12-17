//! Stand-ins that cast the trees' shadows. A shadow map redraws every leaf, so each tree
//! casts from a coarser copy of itself that only the lights see.

use std::collections::HashMap;

use bevy::{
    asset::RenderAssetUsages, camera::visibility::RenderLayers, light::NotShadowCaster,
    mesh::PrimitiveTopology, mesh::VertexAttributeValues, prelude::*,
    world_serialization::WorldInstanceReady,
};

/// The layer the camera never draws and the shadow-casting lights also see.
const SHADOW_ONLY: usize = 1;
/// Corners closer than this, in the model's metres, become one.
const GRAIN: f32 = 0.07;

/// The mesh with its corners snapped together, and the triangles that collapse dropped.
fn coarse(mesh: &Mesh, grain: f32) -> Option<Mesh> {
    let VertexAttributeValues::Float32x3(positions) =
        mesh.try_attribute(Mesh::ATTRIBUTE_POSITION).ok()?
    else {
        return None;
    };
    let mut cells = HashMap::new();
    let mut sums: Vec<(Vec3, f32)> = Vec::new();
    let joined: Vec<u32> = positions
        .iter()
        .map(|&at| {
            let at = Vec3::from(at);
            let next = sums.len() as u32;
            let index = *cells.entry((at / grain).floor().as_ivec3()).or_insert(next);
            if index == next {
                sums.push((Vec3::ZERO, 0.0));
            }
            let (sum, count) = &mut sums[index as usize];
            *sum += at;
            *count += 1.0;
            index
        })
        .collect();
    let corners: Vec<usize> = mesh.try_indices_option().ok()??.iter().collect();
    let indices: Vec<u32> = corners
        .chunks_exact(3)
        .map(|corner| [joined[corner[0]], joined[corner[1]], joined[corner[2]]])
        .filter(|[a, b, c]| a != b && b != c && a != c)
        .flatten()
        .collect();
    let positions: Vec<[f32; 3]> = sums
        .iter()
        .map(|&(sum, count)| (sum / count).to_array())
        .collect();
    let mut coarse = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_indices(bevy::mesh::Indices::U32(indices));
    coarse.compute_smooth_normals();
    Some(coarse)
}

fn stand_in(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    roots: Query<&WorldAssetRoot>,
    children: Query<&Children>,
    parts: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut made: Local<HashMap<AssetId<Mesh>, Handle<Mesh>>>,
) {
    let tree = roots.get(ready.entity).is_ok_and(|root| {
        root.0
            .path()
            .and_then(|path| path.path().to_str())
            .is_some_and(|path| path.ends_with("-tree.glb"))
    });
    if !tree {
        return;
    }
    for part in children.iter_descendants(ready.entity) {
        let Ok((mesh, material)) = parts.get(part) else {
            continue;
        };
        let proxy = match made.get(&mesh.id()) {
            Some(proxy) => proxy.clone(),
            None => {
                let Some(shape) = meshes.get(&mesh.0).and_then(|mesh| coarse(mesh, GRAIN)) else {
                    continue;
                };
                let proxy = meshes.add(shape);
                made.insert(mesh.id(), proxy.clone());
                proxy
            }
        };
        commands.entity(part).insert(NotShadowCaster);
        commands.spawn((
            Mesh3d(proxy),
            MeshMaterial3d(material.0.clone()),
            RenderLayers::layer(SHADOW_ONLY),
            ChildOf(part),
        ));
    }
}

fn sun_sees(added: On<Add<DirectionalLight>>, mut commands: Commands) {
    commands
        .entity(added.entity)
        .insert(RenderLayers::from_layers(&[0, SHADOW_ONLY]));
}

fn lamp_sees(added: On<Add<PointLight>>, mut commands: Commands, lamps: Query<&PointLight>) {
    if lamps
        .get(added.entity)
        .is_ok_and(|lamp| lamp.shadow_maps_enabled)
    {
        commands
            .entity(added.entity)
            .insert(RenderLayers::from_layers(&[0, SHADOW_ONLY]));
    }
}

pub(crate) struct ShadePlugin;

impl Plugin for ShadePlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(stand_in)
            .add_observer(sun_sees)
            .add_observer(lamp_sees);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stand_in_is_lighter_and_keeps_its_size() {
        let leaves = Sphere::new(1.0).mesh().uv(64, 48);
        let shade = coarse(&leaves, 0.2).unwrap();
        let count = |mesh: &Mesh| mesh.indices().unwrap().len();
        assert!(count(&shade) > 0 && count(&shade) < count(&leaves) / 2);
        let Some(VertexAttributeValues::Float32x3(positions)) =
            shade.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no corners");
        };
        let reach = positions.iter().map(|&at| Vec3::from(at).length());
        assert!(reach.clone().all(|far| far <= 1.001));
        assert!(reach.fold(0.0, f32::max) > 0.95);
    }
}
