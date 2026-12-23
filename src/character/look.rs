//! Clothes from the store on the farmer. The page says what is worn (`assets/farm/ui/store.js`);
//! the pieces come out of a file of their own, whose skeleton is the farmer's own.

use std::collections::{HashMap, HashSet};

use bevy::{gltf::GltfMaterialName, mesh::skinning::SkinnedMesh, prelude::*};
use serde::Deserialize;

use super::{Player, animate::rig, villagers::hex};

/// Everything the store sells, fetched the first time the farmer wears any of it.
const WARDROBE: &str = "farm/store/wardrobe.glb";

/// What `look()` in `store-rules.js` makes.
#[derive(Deserialize, Default)]
struct Look {
    /// Parts of the farmer's own model to put away.
    hide: HashSet<String>,
    /// Parts to put on, each with its paints.
    wear: HashMap<String, HashMap<String, String>>,
}

#[derive(Resource, Default)]
pub(crate) struct Fitting {
    asked: String,
    look: Look,
    /// A wardrobe out of sight, which the clothes are taken from.
    rack: Option<Entity>,
    waiting: bool,
    /// How many bought parts were put on.
    on: usize,
}

/// A part from the store that the farmer has on.
#[derive(Component)]
pub(crate) struct Bought;

/// The look the page asks for, as JSON; empty for the farmer's own clothes.
fn chosen() -> String {
    #[cfg(target_arch = "wasm32")]
    return web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
        .and_then(|page| page.get_attribute("data-look"))
        .unwrap_or_default();
    // The store is part of the page, so there is none natively.
    #[cfg(not(target_arch = "wasm32"))]
    String::new()
}

/// Brings a wardrobe out when the page asks for another look.
pub(crate) fn order(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut fitting: ResMut<Fitting>,
    arrived: Query<(), Added<Player>>,
    bought: Query<(), With<Bought>>,
) {
    let asked = chosen();
    // Bevy may spawn a model again just after it loads, and takes back every piece of the first
    // one, wherever it went. Without another fitting the farmer would be left undressed.
    let lost = bought.iter().count() < fitting.on;
    if asked == fitting.asked && arrived.is_empty() && !lost {
        return;
    }
    fitting.on = 0;
    // The old farmer has another wardrobe, and none of these parts.
    if !rig().contains("people/") {
        return;
    }
    if let Some(rack) = fitting.rack.take() {
        commands.entity(rack).despawn();
    }
    let look: Look = if asked.is_empty() {
        Look::default()
    } else {
        serde_json::from_str(&asked).unwrap_or_else(|error| {
            warn!("The store's look could not be read: {error}");
            Look::default()
        })
    };
    if !look.wear.is_empty() {
        let rack = commands.spawn((
            Name::new("Store rack"),
            Transform::IDENTITY,
            Visibility::Hidden,
            WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(WARDROBE))),
        ));
        fitting.rack = Some(rack.id());
    }
    fitting.waiting = !asked.is_empty() || !fitting.asked.is_empty();
    fitting.look = look;
    fitting.asked = asked;
}

/// Changes the farmer's clothes once both models are there.
// A Bevy system takes each thing it touches as an argument, and spells out its filters.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn fit(
    mut commands: Commands,
    mut fitting: ResMut<Fitting>,
    farmers: Query<Entity, With<Player>>,
    parents: Query<&ChildOf>,
    // The pieces of a part, one for each paint, hang below it.
    nodes: Query<(Entity, &Name, Has<Bought>), Without<Mesh3d>>,
    pieces: Query<(
        Entity,
        &ChildOf,
        &SkinnedMesh,
        &GltfMaterialName,
        &MeshMaterial3d<StandardMaterial>,
    )>,
    names: Query<&Name>,
    rigs: Query<Entity, With<AnimationPlayer>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !fitting.waiting {
        return;
    }
    let Ok(farmer) = farmers.single() else {
        return;
    };
    let below = |entity: Entity, root: Entity| parents.iter_ancestors(entity).any(|up| up == root);
    let mut own = Vec::new();
    let mut old = Vec::new();
    let mut hung = Vec::new();
    let mut bones = HashMap::new();
    for (entity, name, bought) in &nodes {
        let bone = name.starts_with("mixamorig:");
        // Part names are the only dotted ones in either file.
        if !bone && !name.contains('.') {
            continue;
        }
        if below(entity, farmer) {
            if bone {
                bones.insert(name.as_str(), entity);
            } else if bought {
                old.push(entity);
            } else {
                own.push((entity, name.as_str()));
            }
        } else if !bone && fitting.rack.is_some_and(|rack| below(entity, rack)) {
            hung.push((entity, name.as_str()));
        }
    }
    // The clothes go where the farmer's own parts are.
    let Some(body) = own.first().and_then(|(part, _)| parents.get(*part).ok()) else {
        return;
    };
    if bones.is_empty() || (fitting.rack.is_some() && hung.is_empty()) {
        return;
    }
    for entity in old {
        commands.entity(entity).despawn();
    }
    for (entity, name) in own {
        commands
            .entity(entity)
            .insert(if fitting.look.hide.contains(name) {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
    }
    let mut on = 0;
    for (part, name) in hung {
        let Some(paints) = fitting.look.wear.get(name) else {
            commands.entity(part).despawn();
            continue;
        };
        for (piece, up, skin, paint, material) in &pieces {
            if up.parent() != part {
                continue;
            }
            // The same bones by name, but the ones that move with the farmer.
            let joints = skin
                .joints
                .iter()
                .map(|&joint| {
                    names
                        .get(joint)
                        .ok()
                        .and_then(|name| bones.get(name.as_str()))
                        .copied()
                        .unwrap_or(joint)
                })
                .collect();
            commands.entity(piece).insert(SkinnedMesh {
                inverse_bindposes: skin.inverse_bindposes.clone(),
                joints,
            });
            let color = paints.get(&paint.0).map(|code| hex(code));
            if let (Some(base_color), Some(base)) = (color, materials.get(&material.0).cloned()) {
                let twin = materials.add(StandardMaterial { base_color, ..base });
                commands.entity(piece).insert(MeshMaterial3d(twin));
            }
        }
        commands
            .entity(part)
            .insert((Bought, Visibility::Inherited, ChildOf(body.parent())));
        on += 1;
    }
    fitting.on = on;
    // What is left of the rack is an empty skeleton, which has no need to move.
    for entity in &rigs {
        if fitting.rack.is_some_and(|rack| below(entity, rack)) {
            commands.entity(entity).remove::<AnimationPlayer>();
        }
    }
    fitting.waiting = false;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A model with one bone and the given parts, each of a single painted piece.
    fn model(world: &mut World, root: Entity, parts: &[&'static str]) -> (Entity, Vec<Entity>) {
        let body = world.spawn((Name::new("Armature"), ChildOf(root))).id();
        let bone = world
            .spawn((Name::new("mixamorig:Head"), ChildOf(body)))
            .id();
        let paint = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let parts = parts
            .iter()
            .map(|&name| {
                let part = world.spawn((Name::new(name), ChildOf(body))).id();
                world.spawn((
                    Name::new(format!("{name}.hat")),
                    Mesh3d::default(),
                    MeshMaterial3d(paint.clone()),
                    GltfMaterialName("hat".into()),
                    SkinnedMesh {
                        inverse_bindposes: Handle::default(),
                        joints: vec![bone],
                    },
                    ChildOf(part),
                ));
                part
            })
            .collect();
        (bone, parts)
    }

    #[test]
    fn bought_clothes_move_to_the_farmer_and_come_off_again() {
        let mut app = App::new();
        app.init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Fitting>()
            .add_systems(Update, fit);
        let world = app.world_mut();
        let farmer = world.spawn(Player::default()).id();
        let rack = world.spawn_empty().id();
        let (bone, own) = model(world, farmer, &["body.head", "hair.swept"]);
        let (_, hung) = model(world, rack, &["hat.beanie", "hat.cap"]);
        *world.resource_mut::<Fitting>() = Fitting {
            asked: "a hat".into(),
            look: serde_json::from_str(
                r##"{"hide":["hair.swept"],"wear":{"hat.beanie":{"hat":"#ff0000"}}}"##,
            )
            .unwrap(),
            rack: Some(rack),
            waiting: true,
            on: 0,
        };
        app.update();
        let world = app.world();
        assert_eq!(world.resource::<Fitting>().on, 1);
        assert_eq!(
            world.get::<Visibility>(own[0]),
            Some(&Visibility::Inherited)
        );
        assert_eq!(world.get::<Visibility>(own[1]), Some(&Visibility::Hidden));
        assert!(world.get_entity(hung[1]).is_err());
        let armature = world.get::<ChildOf>(own[0]).unwrap().parent();
        assert_eq!(world.get::<ChildOf>(hung[0]).unwrap().parent(), armature);
        let piece = world.get::<Children>(hung[0]).unwrap()[0];
        assert_eq!(world.get::<SkinnedMesh>(piece).unwrap().joints, [bone]);
        let paint = &world
            .get::<MeshMaterial3d<StandardMaterial>>(piece)
            .unwrap()
            .0;
        let paint = world
            .resource::<Assets<StandardMaterial>>()
            .get(paint)
            .unwrap();
        assert_eq!(paint.base_color, hex("#ff0000"));

        *app.world_mut().resource_mut::<Fitting>() = Fitting {
            waiting: true,
            ..default()
        };
        app.update();
        assert!(app.world().get_entity(hung[0]).is_err());
        assert_eq!(
            app.world().get::<Visibility>(own[1]),
            Some(&Visibility::Inherited)
        );
    }

    #[test]
    fn lost_clothes_are_fitted_again() {
        let mut app = App::new();
        app.add_plugins(AssetPlugin::default())
            .insert_resource(Fitting { on: 1, ..default() })
            .add_systems(Update, order);
        let hat = app.world_mut().spawn(Bought).id();
        app.update();
        assert_eq!(app.world().resource::<Fitting>().on, 1);
        app.world_mut().despawn(hat);
        app.update();
        // Counted from nothing again, as for any new look.
        assert_eq!(app.world().resource::<Fitting>().on, 0);
    }
}
