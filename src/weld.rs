//! Welds a still model's parts into one mesh for each finish. A building arrives as a piece for
//! every paint colour, and each piece is a draw of its own, in the view and again in every shadow.

use std::collections::HashMap;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{VertexAttributeValues, skinning::SkinnedMesh},
    prelude::*,
    world_serialization::WorldInstanceReady,
};

/// Asks for a model to be welded once it arrives. Only for models whose parts nothing recolours,
/// hides or moves one by one.
#[derive(Component)]
pub(crate) struct Weld;

/// A part's mesh where it stands in its model, with its paint baked into its vertices.
pub(crate) fn painted(mesh: &Mesh, at: Transform, paint: LinearRgba) -> Option<Mesh> {
    // Mirrored parts would turn inside out.
    if at.scale.x * at.scale.y * at.scale.z < 0.0 {
        return None;
    }
    let mut mesh = mesh.clone().try_transformed_by(at).ok()?;
    let paint = paint.to_f32_array();
    let colors = match mesh.try_attribute_option(Mesh::ATTRIBUTE_COLOR).ok()? {
        None => vec![paint; mesh.count_vertices()],
        Some(VertexAttributeValues::Float32x4(colors)) => colors
            .iter()
            .map(|color| std::array::from_fn(|i| color[i] * paint[i]))
            .collect(),
        Some(_) => return None,
    };
    mesh.try_insert_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .ok()?;
    Some(mesh)
}

/// What two parts must share to become one: every look but the colour, and the same vertex data.
pub(crate) fn kind(material: &StandardMaterial, mesh: &Mesh) -> Option<String> {
    let layout: Vec<_> = mesh
        .try_attributes()
        .ok()?
        .map(|(attribute, _)| attribute.name)
        .collect();
    let finish = StandardMaterial {
        base_color: Color::WHITE,
        ..material.clone()
    };
    let indexed = mesh.try_indices_option().ok()?.is_some();
    Some(format!("{finish:?}{layout:?}{indexed}"))
}

// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(crate) fn weld(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    roots: Query<(), With<Weld>>,
    children: Query<&Children>,
    parents: Query<&ChildOf>,
    transforms: Query<&Transform>,
    parts: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>), Without<SkinnedMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    // One white twin of each finish, shared by every model.
    mut finishes: Local<HashMap<String, Handle<StandardMaterial>>>,
) {
    let root = ready.entity;
    if !roots.contains(root) {
        return;
    }
    let mut groups: HashMap<String, (StandardMaterial, Vec<(Entity, Mesh)>)> = HashMap::new();
    for part in children.iter_descendants(root) {
        let Ok((mesh, material)) = parts.get(part) else {
            continue;
        };
        let (Some(mesh), Some(material)) = (meshes.get(&mesh.0), materials.get(&material.0)) else {
            continue;
        };
        // Blended parts are drawn back to front, one at a time.
        if !matches!(material.alpha_mode, AlphaMode::Opaque) {
            continue;
        }
        let mut at = transforms.get(part).copied().unwrap_or_default();
        for above in parents.iter_ancestors(part).take_while(|&e| e != root) {
            at = transforms.get(above).copied().unwrap_or_default() * at;
        }
        let Some(mesh) = painted(mesh, at, material.base_color.to_linear()) else {
            continue;
        };
        let Some(kind) = kind(material, &mesh) else {
            continue;
        };
        groups
            .entry(kind)
            .or_insert_with(|| (material.clone(), Vec::new()))
            .1
            .push((part, mesh));
    }
    for (kind, (material, group)) in groups {
        if group.len() < 2 {
            continue;
        }
        let mut group = group.into_iter();
        let Some((first, mut whole)) = group.next() else {
            continue;
        };
        let mut welded = vec![first];
        for (part, mesh) in group {
            if whole.merge(&mesh).is_ok() {
                welded.push(part);
            }
        }
        // Nothing reads it again, so keep no second copy.
        whole.asset_usage = RenderAssetUsages::RENDER_WORLD;
        let finish = finishes.entry(kind).or_insert_with(|| {
            materials.add(StandardMaterial {
                base_color: Color::WHITE,
                ..material
            })
        });
        commands.spawn((
            Mesh3d(meshes.add(whole)),
            MeshMaterial3d(finish.clone()),
            ChildOf(root),
        ));
        // The nodes stay, for whatever finds its place in a model by name.
        for part in welded {
            commands
                .entity(part)
                .remove::<(Mesh3d, MeshMaterial3d<StandardMaterial>)>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_are_painted_and_moved_before_they_are_joined() {
        let cube = Mesh::from(Cuboid::default());
        let red = LinearRgba::rgb(1.0, 0.0, 0.0);
        let mut whole = painted(&cube, Transform::IDENTITY, red).unwrap();
        let green = LinearRgba::rgb(0.0, 1.0, 0.0);
        let other = painted(&cube, Transform::from_xyz(3.0, 0.0, 0.0), green).unwrap();
        whole.merge(&other).unwrap();
        assert_eq!(whole.count_vertices(), cube.count_vertices() * 2);
        let Some(VertexAttributeValues::Float32x4(colors)) = whole.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("no paint");
        };
        assert_eq!(colors[0], red.to_f32_array());
        assert_eq!(colors[colors.len() - 1], green.to_f32_array());
    }

    #[test]
    fn colour_alone_does_not_keep_parts_apart() {
        let cube = Mesh::from(Cuboid::default());
        let dull = StandardMaterial {
            perceptual_roughness: 0.9,
            ..default()
        };
        let red = StandardMaterial {
            base_color: Color::srgb(1.0, 0.0, 0.0),
            ..dull.clone()
        };
        let glossy = StandardMaterial {
            perceptual_roughness: 0.2,
            ..dull.clone()
        };
        assert_eq!(kind(&dull, &cube), kind(&red, &cube));
        assert_ne!(kind(&dull, &cube), kind(&glossy, &cube));
    }
}
