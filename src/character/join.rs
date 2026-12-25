//! Joins the pieces of a person into one mesh for each finish, with the paints baked into the
//! vertices. A piece is one paint of one part, a draw of its own, again in every shadow map, and a
//! set of bones to send; between them the villagers have over a thousand.

use std::collections::HashMap;

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::DynamicSkinnedMeshBounds,
    gltf::GltfMaterialName,
    light::NotShadowCaster,
    mesh::{AttributeQuantization, skinning::SkinnedMesh},
    prelude::*,
    world_serialization::WorldInstanceReady,
};

use super::{Player, villagers::Costume};
use crate::weld;

/// One white twin of each finish, shared by everyone.
#[derive(Resource, Default)]
pub(crate) struct Finishes(HashMap<String, Handle<StandardMaterial>>);

/// Someone in a costume, still in pieces.
#[derive(Component)]
pub(crate) struct Loose;

/// A mesh joined from pieces of the farmer, which are still there but hidden.
#[derive(Component)]
pub(crate) struct Joined;

type Piece = (
    &'static Mesh3d,
    &'static MeshMaterial3d<StandardMaterial>,
    &'static SkinnedMesh,
    &'static GltfMaterialName,
);

struct Group {
    kind: String,
    material: StandardMaterial,
    ink: bool,
    /// Painted for this one person.
    own: bool,
    skin: SkinnedMesh,
    mesh: Mesh,
}

/// Paints and joins the pieces, or `None` while some of them are still loading.
fn merge<'a>(
    pieces: impl Iterator<
        Item = (
            &'a Mesh3d,
            &'a MeshMaterial3d<StandardMaterial>,
            &'a SkinnedMesh,
            &'a GltfMaterialName,
        ),
    >,
    meshes: &Assets<Mesh>,
    materials: &Assets<StandardMaterial>,
) -> Option<Vec<Group>> {
    let mut groups: Vec<Group> = Vec::new();
    for (mesh, material, skin, paint) in pieces {
        // Low graphics goes without outlines.
        if paint.0 == "ink" && crate::quality::low() {
            continue;
        }
        let material = materials.get(&material.0)?;
        let color = material.base_color.to_linear();
        let Some((kind, mesh)) = weld::painted(meshes.get(&mesh.0)?, Transform::IDENTITY, color)
            .and_then(|mut mesh| {
                // Places on a picture would keep it from joining the pieces that have none.
                if material.base_color_texture.is_none() {
                    mesh.remove_attribute(Mesh::ATTRIBUTE_UV_0);
                }
                Some((weld::kind(material, &mesh)?, mesh))
            })
        else {
            warn!("A piece of {} could not be joined", paint.0);
            continue;
        };
        let ink = paint.0 == "ink";
        let alike = groups.iter_mut().find(|group| {
            group.kind == kind
                && group.ink == ink
                && group.skin.joints == skin.joints
                && group.skin.inverse_bindposes == skin.inverse_bindposes
        });
        match alike {
            Some(group) => {
                if let Err(error) = group.mesh.merge(&mesh) {
                    warn!("A piece of {} could not be joined: {error}", paint.0);
                }
            }
            None => groups.push(Group {
                kind,
                material: material.clone(),
                ink,
                own: material.emissive != LinearRgba::BLACK
                    || (material.base_color_texture.is_some()
                        && !matches!(paint.0.as_str(), "hair" | "blush")),
                skin: skin.clone(),
                mesh,
            }),
        }
    }
    Some(groups)
}

/// Makes a joined mesh small. Everyone has their own, so nothing is shared that was before.
fn pack(mesh: &mut Mesh) {
    // Without these a person is taken to stand where the model's skeleton was made, and vanishes
    // when that is out of view.
    if let Err(error) = mesh.generate_skinned_mesh_bounds() {
        warn!("A joined mesh has no bounds: {error}");
    }
    // Nothing reads it again, so keep no second copy.
    mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
    mesh.compress_indices();
    for packed in [
        mesh.compress_normals().map(drop),
        mesh.quantize_joint_weights(AttributeQuantization::Unorm16)
            .map(drop),
        // Eight bits would show steps in the dark paints.
        mesh.quantize_colors(AttributeQuantization::Float16)
            .map(drop),
    ] {
        if let Err(error) = packed {
            warn!("A joined mesh stays large: {error}");
        }
    }
}

fn hang(
    commands: &mut Commands,
    body: Entity,
    groups: Vec<Group>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    finishes: &mut Finishes,
) {
    for group in groups {
        let mut mesh = group.mesh;
        pack(&mut mesh);
        let finish = StandardMaterial {
            base_color: Color::WHITE,
            ..group.material
        };
        // A bought print or glow goes when the clothes do. The rest are used again and again.
        let finish = if group.own {
            materials.add(finish)
        } else {
            finishes
                .0
                .entry(group.kind)
                .or_insert_with(|| materials.add(finish))
                .clone()
        };
        let mut joined = commands.spawn((
            Joined,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(finish),
            group.skin,
            DynamicSkinnedMeshBounds,
            ChildOf(body),
        ));
        if group.ink {
            joined.insert(NotShadowCaster);
        }
    }
}

/// Marks someone whose model is there. Bevy may spawn it a second time just after it loads.
pub(crate) fn arrive(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    people: Query<(), With<Costume>>,
) {
    if people.contains(ready.entity) {
        commands.entity(ready.entity).insert(Loose);
    }
}

/// Joins everyone in a costume once they are dressed. They never change, so the pieces go.
// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
pub(crate) fn villagers(
    mut commands: Commands,
    loose: Query<Entity, With<Loose>>,
    children: Query<&Children>,
    parents: Query<&ChildOf>,
    pieces: Query<Piece>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut finishes: ResMut<Finishes>,
) {
    let mut done = 0;
    for villager in &loose {
        // A few a frame, so that it does not hitch.
        if done == 4 {
            return;
        }
        let worn: Vec<Entity> = children
            .iter_descendants(villager)
            .filter(|&piece| pieces.contains(piece))
            .collect();
        let Some(body) = worn
            .first()
            .and_then(|&piece| parents.get(piece).ok())
            .and_then(|part| parents.get(part.parent()).ok())
            .map(ChildOf::parent)
        else {
            continue;
        };
        let Some(groups) = merge(pieces.iter_many(&worn).flatten(), &meshes, &materials) else {
            continue;
        };
        hang(
            &mut commands,
            body,
            groups,
            &mut meshes,
            &mut materials,
            &mut finishes,
        );
        for piece in worn {
            if let Ok(part) = parents.get(piece) {
                commands.entity(part.parent()).try_despawn();
            }
        }
        commands.entity(villager).remove::<Loose>();
        done += 1;
    }
}

/// Joins what the farmer has on, and again whenever that changes. The pieces stay, hidden, for the
/// next fitting.
// A Bevy system takes each thing it touches as an argument, and spells out its filters.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn farmer(
    mut commands: Commands,
    farmers: Query<Entity, With<Player>>,
    parents: Query<&ChildOf>,
    parts: Query<(&Name, &Visibility), Without<Mesh3d>>,
    pieces: Query<(Entity, &ChildOf, Piece)>,
    joined: Query<Entity, With<Joined>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut finishes: ResMut<Finishes>,
    mut last: Local<Vec<(Entity, AssetId<StandardMaterial>)>>,
) {
    let Ok(farmer) = farmers.single() else {
        return;
    };
    let mut body = None;
    let mut worn: Vec<_> = pieces
        .iter()
        .filter(|(_, up, _)| {
            // Part names are the only dotted ones; the rest is tools, which come and go.
            let on = parts.get(up.parent()).is_ok_and(|(name, shown)| {
                name.contains('.') && !name.contains(':') && *shown != Visibility::Hidden
            }) && parents
                .iter_ancestors(up.parent())
                .any(|above| above == farmer);
            if on {
                body = parents.get(up.parent()).ok().map(ChildOf::parent);
            }
            on
        })
        .map(|(piece, _, (_, material, ..))| (piece, material.0.id()))
        .collect();
    worn.sort_unstable();
    if worn == *last {
        return;
    }
    let mut groups = Vec::new();
    if body.is_some() {
        let looks = pieces
            .iter_many(worn.iter().map(|(piece, _)| piece))
            .flatten()
            .map(|(_, _, look)| look);
        let Some(ready) = merge(looks, &meshes, &materials) else {
            return;
        };
        groups = ready;
    }
    for old in &joined {
        if parents.iter_ancestors(old).any(|above| above == farmer) {
            commands.entity(old).despawn();
        }
    }
    if let Some(body) = body {
        hang(
            &mut commands,
            body,
            groups,
            &mut meshes,
            &mut materials,
            &mut finishes,
        );
    }
    for (piece, _) in &worn {
        commands.entity(*piece).insert(Visibility::Hidden);
    }
    *last = worn;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paint(app: &mut App, color: Color, roughness: f32) -> Handle<StandardMaterial> {
        app.world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color: color,
                perceptual_roughness: roughness,
                ..default()
            })
    }

    /// Someone wearing two paints of one finish, shiny eyes and an outline.
    fn person(app: &mut App, person: impl Bundle) -> (Entity, Entity, Vec<Entity>) {
        app.init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Finishes>();
        let red = paint(app, Color::srgb(1.0, 0.0, 0.0), 0.9);
        let blue = paint(app, Color::srgb(0.0, 0.0, 1.0), 0.9);
        let shiny = paint(app, Color::WHITE, 0.4);
        let mut cube = Mesh::from(Cuboid::default());
        let corners = cube.count_vertices();
        cube.insert_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            bevy::mesh::VertexAttributeValues::Uint16x4(vec![[0; 4]; corners]),
        );
        cube.insert_attribute(
            Mesh::ATTRIBUTE_JOINT_WEIGHT,
            vec![[1.0, 0.0, 0.0, 0.0]; corners],
        );
        let cube = app.world_mut().resource_mut::<Assets<Mesh>>().add(cube);
        let world = app.world_mut();
        let person = world.spawn(person).id();
        let body = world.spawn(ChildOf(person)).id();
        let bone = world.spawn(ChildOf(body)).id();
        let parts = [
            ("top.shirt", red.clone(), "top"),
            ("bottom.kilt", blue, "bottom"),
            ("eyes.round", shiny, "eyes"),
            ("body.arms", red, "ink"),
        ]
        .map(|(part, material, paint)| {
            let part = world
                .spawn((Name::new(part), Visibility::Inherited, ChildOf(body)))
                .id();
            world.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(material),
                GltfMaterialName(paint.into()),
                SkinnedMesh {
                    inverse_bindposes: Handle::default(),
                    joints: vec![bone],
                },
                ChildOf(part),
            ));
            part
        });
        (person, body, parts.into())
    }

    /// How many cubes are in each joined mesh, and whether it throws a shadow.
    fn cubes(app: &mut App, body: Entity) -> Vec<(usize, bool)> {
        let world = app.world_mut();
        let found: Vec<_> = world
            .query_filtered::<(&Mesh3d, &ChildOf, Has<NotShadowCaster>), (
                With<Joined>,
                With<SkinnedMesh>,
                With<DynamicSkinnedMeshBounds>,
            )>()
            .iter(world)
            .filter(|(_, up, _)| up.parent() == body)
            .map(|(mesh, _, unshaded)| (mesh.0.clone(), !unshaded))
            .collect();
        let meshes = world.resource::<Assets<Mesh>>();
        let mut found: Vec<_> = found
            .iter()
            .map(|(mesh, shadow)| {
                let mesh = meshes.get(mesh).unwrap();
                // Without them the person vanishes from view at some angles.
                assert!(mesh.skinned_mesh_bounds().is_some());
                (mesh.count_vertices() / 24, *shadow)
            })
            .collect();
        found.sort_unstable();
        found
    }

    #[test]
    fn a_villager_is_joined_into_one_mesh_for_each_finish() {
        let mut app = App::new();
        app.add_systems(Update, villagers);
        let (villager, body, parts) = person(&mut app, Loose);
        app.update();
        assert_eq!(cubes(&mut app, body), [(1, false), (1, true), (2, true)]);
        assert!(app.world().get::<Loose>(villager).is_none());
        for part in parts {
            assert!(app.world().get_entity(part).is_err());
        }
    }

    #[test]
    fn villagers_whose_model_is_missing_do_not_hold_up_the_rest() {
        let mut app = App::new();
        app.add_systems(Update, villagers);
        for _ in 0..8 {
            app.world_mut().spawn(Loose);
        }
        let (_, body, _) = person(&mut app, Loose);
        app.update();
        assert_eq!(cubes(&mut app, body).len(), 3);
    }

    #[test]
    fn the_farmer_is_joined_again_when_the_clothes_change() {
        let mut app = App::new();
        app.add_systems(Update, farmer);
        let (_, body, parts) = person(&mut app, Player::default());
        app.update();
        let first = [(1, false), (1, true), (2, true)];
        assert_eq!(cubes(&mut app, body), first);
        // The pieces wait out of sight.
        let world = app.world_mut();
        let piece = world.get::<Children>(parts[0]).unwrap()[0];
        assert_eq!(world.get::<Visibility>(piece), Some(&Visibility::Hidden));
        // Take the kilt off, as a fitting does.
        world.entity_mut(parts[1]).insert(Visibility::Hidden);
        app.update();
        assert_eq!(cubes(&mut app, body), [(1, false), (1, true), (1, true)]);
        app.world_mut()
            .entity_mut(parts[1])
            .insert(Visibility::Inherited);
        app.update();
        assert_eq!(cubes(&mut app, body), first);
    }
}
