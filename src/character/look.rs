//! Clothes from the store on the farmer. The page says what is worn (`assets/farm/ui/store.js`);
//! the pieces come out of a file of their own, whose skeleton is the farmer's own.

use std::collections::{HashMap, HashSet};

use bevy::{
    asset::RenderAssetUsages,
    gltf::GltfMaterialName,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    mesh::skinning::SkinnedMesh,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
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
    /// The prints on those parts, by paint.
    #[serde(default)]
    prints: HashMap<String, HashMap<String, Print>>,
    /// How brightly the paints of those parts shine by themselves.
    #[serde(default)]
    glow: HashMap<String, HashMap<String, f32>>,
}

#[derive(Deserialize)]
struct Print {
    /// A picture in `farm/store/prints`: black for the cloth, white for the print.
    print: String,
    color: String,
}

#[derive(Resource, Default)]
pub(crate) struct Fitting {
    asked: String,
    look: Look,
    /// A wardrobe out of sight, which the clothes are taken from.
    rack: Option<Entity>,
    waiting: bool,
    /// The pictures of the prints in the look.
    prints: HashMap<String, Handle<Image>>,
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
    fitting.prints = look
        .prints
        .values()
        .flat_map(HashMap::values)
        .map(|print| {
            let path = format!("farm/store/prints/{}.png", print.print);
            (print.print.clone(), assets.load(path))
        })
        .collect();
    fitting.waiting = !asked.is_empty() || !fitting.asked.is_empty();
    fitting.look = look;
    fitting.asked = asked;
}

/// One repeat of a print in its two colours.
fn printed(picture: &Image, cloth: Color, ink: Color) -> Option<Image> {
    let Extent3d { width, height, .. } = picture.texture_descriptor.size;
    let data = picture.data.as_ref()?;
    let texels = (width * height) as usize;
    // Grey, or grey spread over four channels. Smaller copies may follow the full size (see
    // mipmaps.rs), so the length of the data does not tell which.
    let wide = picture.texture_descriptor.format.block_copy_size(None)? as usize;
    let (cloth, ink) = (cloth.to_linear(), ink.to_linear());
    let shades: Vec<[u8; 4]> = (0..=u8::MAX)
        .map(|share| Srgba::from(cloth.mix(&ink, f32::from(share) / 255.0)).to_u8_array())
        .collect();
    let colored = data
        .chunks_exact(wide)
        .take(texels)
        .flat_map(|texel| shades[usize::from(texel[0])])
        .collect();
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        colored,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    Some(image)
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
        &Mesh3d,
    )>,
    names: Query<&Name>,
    rigs: Query<Entity, With<AnimationPlayer>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    meshes: Res<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    assets: Option<Res<AssetServer>>,
) {
    if !fitting.waiting {
        return;
    }
    // A print that cannot be had leaves its cloth plain.
    if let Some(assets) = assets
        && fitting
            .prints
            .values()
            .any(|picture| !images.contains(picture) && !assets.load_state(picture).is_failed())
    {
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
        for (piece, up, skin, paint, material, mesh) in &pieces {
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
            let Some(mut twin) = materials.get(&material.0).cloned() else {
                continue;
            };
            if let Some(code) = paints.get(&paint.0) {
                twin.base_color = hex(code);
            }
            let glow = fitting.look.glow.get(name);
            if let Some(&glow) = glow.and_then(|paints| paints.get(&paint.0)) {
                twin.emissive = twin.base_color.to_linear() * glow;
            }
            let print = fitting.look.prints.get(name);
            // Cloth that was not laid out for a print stays plain.
            if let Some(print) = print.and_then(|paints| paints.get(&paint.0))
                && meshes
                    .get(&mesh.0)
                    .is_some_and(|mesh| mesh.contains_attribute(Mesh::ATTRIBUTE_UV_0))
                && let Some(image) = fitting
                    .prints
                    .get(&print.print)
                    .and_then(|picture| images.get(picture))
                    .and_then(|picture| printed(picture, twin.base_color, hex(&print.color)))
            {
                twin.base_color = Color::WHITE;
                twin.base_color_texture = Some(images.add(image));
            }
            let twin = materials.add(twin);
            commands.entity(piece).insert(MeshMaterial3d(twin));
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
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Image>>()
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
            ..default()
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
    fn a_print_is_drawn_in_both_colours_and_an_upgrade_shines() {
        let mut app = App::new();
        app.init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Image>>()
            .add_systems(Update, fit);
        let world = app.world_mut();
        let farmer = world.spawn(Player::default()).id();
        let rack = world.spawn_empty().id();
        model(world, farmer, &["body.head"]);
        let (_, hung) = model(world, rack, &["hat.cap", "hat.plain"]);
        let laid_out = world.resource_mut::<Assets<Mesh>>().add(Cuboid::default());
        let piece = world.get::<Children>(hung[0]).unwrap()[0];
        world.entity_mut(piece).insert(Mesh3d(laid_out));
        let mut picture = Image::new(
            Extent3d {
                width: 4,
                ..default()
            },
            TextureDimension::D2,
            [[0; 4], [255; 4], [0; 4], [255; 4]].concat(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        // The smaller copies that mipmaps.rs adds in the game.
        picture.data.as_mut().unwrap().extend([128; 12]);
        picture.texture_descriptor.mip_level_count = 3;
        let picture = world.resource_mut::<Assets<Image>>().add(picture);
        let stars = r##"{"hat":{"print":"stars","color":"#00ff00"}}"##;
        world.insert_resource(Fitting {
            asked: "a hat".into(),
            look: serde_json::from_str(&format!(
                r##"{{"hide":[],"wear":{{"hat.cap":{{"hat":"#ff0000"}},"hat.plain":{{"hat":"#ff0000"}}}},
                "prints":{{"hat.cap":{stars},"hat.plain":{stars}}},"glow":{{"hat.plain":{{"hat":2.0}}}}}}"##
            ))
            .unwrap(),
            rack: Some(rack),
            waiting: true,
            prints: HashMap::from([("stars".into(), picture)]),
            ..default()
        });
        app.update();
        let world = app.world();
        let paint = |part: Entity| {
            let piece = world.get::<Children>(part).unwrap()[0];
            let paint = world
                .get::<MeshMaterial3d<StandardMaterial>>(piece)
                .unwrap();
            world
                .resource::<Assets<StandardMaterial>>()
                .get(&paint.0)
                .unwrap()
        };
        let cap = paint(hung[0]);
        assert_eq!(cap.base_color, Color::WHITE);
        let image = world
            .resource::<Assets<Image>>()
            .get(cap.base_color_texture.as_ref().unwrap())
            .unwrap();
        assert_eq!(
            image.data.as_deref(),
            Some(&[[255, 0, 0, 255], [0, 255, 0, 255]].concat().repeat(2)[..])
        );
        // This one has no places for a print, so it keeps its colour.
        let plain = paint(hung[1]);
        assert!(plain.base_color_texture.is_none());
        assert_eq!(plain.base_color, hex("#ff0000"));
        assert_eq!(plain.emissive.red, 2.0);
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
