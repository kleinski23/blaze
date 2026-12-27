//! How the player made their farmer, and clothes from the store on them. The page says both
//! (`assets/farm/ui/farmer.js`). The pieces come out of the villagers' file and the store's, whose
//! skeletons are the farmer's own.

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

use super::{
    animate::rig,
    villagers::{self, hex, off_the_gpu},
};

/// Everything the store sells, fetched the first time the farmer wears any of it.
const WARDROBE: &str = "farm/store/wardrobe.glb";

/// Whoever wears the farmer's look: the farmer, or the one on the creator's page.
#[derive(Component, Default)]
pub(crate) struct Wearer;

/// Bones that are thicker than drawn, by name. The clips have sizes of their own, so
/// [`hold_shape`] sets these again after each frame of one.
#[derive(Component, Clone, Default, PartialEq)]
pub(crate) struct Shape(pub(crate) HashMap<String, Vec3>);

/// The size a bone is held at.
#[derive(Component)]
pub(crate) struct Held(Vec3);

/// The paint a piece of the farmer's own model came with.
#[derive(Component)]
pub(crate) struct Undyed(Handle<StandardMaterial>);

/// What `look()` in `store-rules.js` makes.
#[derive(Deserialize, Default)]
struct Look {
    /// The farmer the player made: their parts, each with its paints. Empty for the first farmer.
    #[serde(default)]
    cast: HashMap<String, HashMap<String, String>>,
    /// Skin, hair and eyes, on whatever part shows them.
    #[serde(default)]
    body: HashMap<String, String>,
    #[serde(default)]
    bones: HashMap<String, Vec3>,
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

impl Look {
    /// The colour of a paint on a part, if it is not the one it came with.
    fn paint(&self, part: &HashMap<String, String>, paint: &str) -> Option<Color> {
        // Lashes follow the hair, darker.
        if paint == "lash" {
            return self.body.get("hair").map(|code| hex(code).darker(0.15));
        }
        part.get(paint)
            .or_else(|| self.body.get(paint))
            .map(|code| hex(code))
    }

    /// Whether a part of the farmer's own model shows.
    fn keeps(&self, part: &str) -> bool {
        !self.hide.contains(part)
            && (self.cast.is_empty() || part.starts_with("body.") || self.cast.contains_key(part))
    }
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
    /// The villagers' wardrobe out of sight, which the parts of the farmer are taken from.
    parts: Option<Entity>,
    /// The store's, which the clothes are taken from.
    rack: Option<Entity>,
    waiting: bool,
    /// The pictures of the prints in the look.
    prints: HashMap<String, Handle<Image>>,
    /// How many bought parts were put on.
    on: usize,
}

impl Fitting {
    /// Whether the farmer has on what was last asked for.
    pub(crate) fn done(&self) -> bool {
        !self.waiting && self.asked == chosen()
    }
}

/// A part from another file that the farmer has on.
#[derive(Component)]
pub(crate) struct Bought;

/// What the page says under a name, as JSON. Natively there is no page.
#[cfg(target_arch = "wasm32")]
fn said(name: &str) -> String {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
        .and_then(|page| page.get_attribute(name))
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn said(_: &str) -> String {
    String::new()
}

/// The look the page asks for; empty for the first farmer in their own clothes.
fn chosen() -> String {
    said("data-look")
}

/// What of the farmer shows in a football shirt.
#[derive(Deserialize)]
pub(crate) struct Head {
    pub(crate) parts: Vec<String>,
    pub(crate) colors: HashMap<String, String>,
    pub(crate) bones: HashMap<String, Vec3>,
}

/// The head of the farmer the player made, or `None` for the first farmer.
pub(crate) fn head() -> Option<Head> {
    serde_json::from_str(&said("data-head")).ok()
}

/// The names of the parts in the farmer's own model.
fn own_parts() -> impl Iterator<Item = &'static str> {
    villagers::farmer().iter().map(String::as_str)
}

/// Brings a wardrobe out when the page asks for another look.
pub(crate) fn order(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut fitting: ResMut<Fitting>,
    arrived: Query<(), Added<Wearer>>,
    bought: Query<(), With<Bought>>,
    wearers: Query<Entity, With<Wearer>>,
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
    for rack in [fitting.parts.take(), fitting.rack.take()]
        .into_iter()
        .flatten()
    {
        commands.entity(rack).despawn();
    }
    let look: Look = if asked.is_empty() {
        Look::default()
    } else {
        serde_json::from_str(&asked).unwrap_or_else(|error| {
            warn!("The farmer's look could not be read: {error}");
            Look::default()
        })
    };
    if look
        .cast
        .keys()
        .any(|part| own_parts().all(|own| own != part))
    {
        let rack = commands.spawn((
            Name::new("Farmer rack"),
            Transform::IDENTITY,
            Visibility::Hidden,
            WorldAssetRoot(
                assets
                    .load_builder()
                    .with_settings(off_the_gpu)
                    .load(GltfAssetLabel::Scene(0).from_asset(villagers::WARDROBE)),
            ),
        ));
        fitting.parts = Some(rack.id());
    }
    for wearer in &wearers {
        commands.entity(wearer).insert(Shape(look.bones.clone()));
    }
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
    farmers: Query<Entity, With<Wearer>>,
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
        Option<&Undyed>,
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
        } else if !bone && fitting.parts.is_some_and(|rack| below(entity, rack)) {
            hung.push((entity, name.as_str(), true));
        } else if !bone && fitting.rack.is_some_and(|rack| below(entity, rack)) {
            hung.push((entity, name.as_str(), false));
        }
    }
    // The clothes go where the farmer's own parts are.
    let Some(body) = own.first().and_then(|(part, _)| parents.get(*part).ok()) else {
        return;
    };
    let empty = |rack: Option<Entity>, made: bool| {
        rack.is_some() && !hung.iter().any(|(_, _, of_farmer)| *of_farmer == made)
    };
    if bones.is_empty() || empty(fitting.parts, true) || empty(fitting.rack, false) {
        return;
    }
    for entity in old {
        commands.entity(entity).despawn();
    }
    let unpainted = HashMap::new();
    for &(entity, name) in &own {
        let shown = fitting.look.keeps(name);
        commands.entity(entity).insert(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !shown {
            continue;
        }
        let paints = fitting.look.cast.get(name).unwrap_or(&unpainted);
        for (piece, up, _, paint, material, _, undyed) in &pieces {
            if up.parent() != entity {
                continue;
            }
            let first = undyed.map_or(&material.0, |undyed| &undyed.0).clone();
            let dyed = fitting.look.paint(paints, &paint.0).and_then(|color| {
                let first = materials.get(&first)?;
                Some(StandardMaterial {
                    base_color: color,
                    ..first.clone()
                })
            });
            if dyed.is_none() && undyed.is_none() {
                continue;
            }
            let now = dyed.map_or_else(|| first.clone(), |dyed| materials.add(dyed));
            commands
                .entity(piece)
                .insert((MeshMaterial3d(now), Undyed(first)));
        }
    }
    let mut on = 0;
    for (part, name, of_farmer) in hung {
        let paints = if of_farmer {
            let had = own.iter().any(|(_, own)| *own == name);
            fitting.look.cast.get(name).filter(|_| !had)
        } else {
            fitting.look.wear.get(name)
        };
        let Some(paints) = paints else {
            commands.entity(part).despawn();
            continue;
        };
        for (piece, up, skin, paint, material, mesh, _) in &pieces {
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
            if let Some(color) = fitting.look.paint(paints, &paint.0) {
                twin.base_color = color;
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
    // What is left of a rack is an empty skeleton, which has no need to move.
    for entity in &rigs {
        if [fitting.parts, fitting.rack]
            .into_iter()
            .flatten()
            .any(|rack| below(entity, rack))
        {
            commands.entity(entity).remove::<AnimationPlayer>();
        }
    }
    fitting.waiting = false;
}

/// Marks the bones of whoever has a shape, when it changes and when their skeleton arrives.
pub(crate) fn shape(
    mut commands: Commands,
    changed: Query<(), Changed<Shape>>,
    fresh: Query<(), (Added<Name>, Without<Mesh3d>)>,
    shapes: Query<&Shape>,
    parents: Query<&ChildOf>,
    bones: Query<(Entity, &Name, Has<Held>)>,
) {
    if changed.is_empty() && (shapes.is_empty() || fresh.is_empty()) {
        return;
    }
    for (bone, name, held) in &bones {
        let Some(name) = name.strip_prefix("mixamorig:") else {
            continue;
        };
        let shape = parents
            .iter_ancestors(bone)
            .find_map(|up| shapes.get(up).ok());
        let Some(shape) = shape else {
            continue;
        };
        match shape.0.get(name) {
            Some(&size) => {
                commands.entity(bone).insert(Held(size));
            }
            None if held => {
                commands.entity(bone).insert(Held(Vec3::ONE));
            }
            None => {}
        }
    }
}

pub(crate) fn hold_shape(mut bones: Query<(&Held, &mut Transform)>) {
    for (held, mut bone) in &mut bones {
        bone.scale = held.0;
    }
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
        let farmer = world.spawn(Wearer).id();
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
    fn the_farmer_a_player_made_takes_the_place_of_the_first_one() {
        let mut app = App::new();
        app.init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Image>>()
            .add_systems(Update, (fit, shape, hold_shape).chain());
        let world = app.world_mut();
        let farmer = world.spawn(Wearer).id();
        let rack = world.spawn_empty().id();
        let (bone, own) = model(world, farmer, &["body.head", "hair.swept", "top.shirt"]);
        let (_, hung) = model(world, rack, &["hair.locs", "top.shirt", "hat.cap"]);
        let look: Look = serde_json::from_str(
            r##"{"hide":[],"wear":{},"body":{"hat":"#00ff00"},"bones":{"Head":[1.2,1.0,1.1]},
            "cast":{"hair.locs":{},"top.shirt":{"hat":"#0000ff"}}}"##,
        )
        .unwrap();
        world.entity_mut(farmer).insert(Shape(look.bones.clone()));
        world.entity_mut(bone).insert(Transform::IDENTITY);
        world.insert_resource(Fitting {
            asked: "someone".into(),
            look,
            parts: Some(rack),
            waiting: true,
            ..default()
        });
        app.update();
        let color = |app: &App, part: Entity| {
            let world = app.world();
            let piece = world.get::<Children>(part).unwrap()[0];
            let paint = world
                .get::<MeshMaterial3d<StandardMaterial>>(piece)
                .unwrap();
            let paints = world.resource::<Assets<StandardMaterial>>();
            paints.get(&paint.0).unwrap().base_color
        };
        let shown = |app: &App, part| *app.world().get::<Visibility>(part).unwrap();
        assert_eq!(shown(&app, own[0]), Visibility::Inherited);
        assert_eq!(shown(&app, own[1]), Visibility::Hidden);
        assert_eq!(shown(&app, own[2]), Visibility::Inherited);
        // The body's colour goes everywhere, and a part's own goes over it.
        assert_eq!(color(&app, own[0]), hex("#00ff00"));
        assert_eq!(color(&app, own[2]), hex("#0000ff"));
        assert_eq!(color(&app, hung[0]), hex("#00ff00"));
        // One shirt is enough, and nobody asked for a cap.
        assert!(app.world().get_entity(hung[1]).is_err());
        assert!(app.world().get_entity(hung[2]).is_err());
        let size = |app: &App| app.world().get::<Transform>(bone).unwrap().scale;
        assert_eq!(size(&app), Vec3::new(1.2, 1.0, 1.1));

        // The first farmer again, in the colours the model came in.
        app.world_mut().insert_resource(Fitting {
            waiting: true,
            ..default()
        });
        app.world_mut().entity_mut(farmer).insert(Shape::default());
        app.update();
        assert!(app.world().get_entity(hung[0]).is_err());
        assert_eq!(shown(&app, own[1]), Visibility::Inherited);
        assert_eq!(color(&app, own[2]), Color::WHITE);
        assert_eq!(size(&app), Vec3::ONE);
    }

    #[test]
    fn a_print_is_drawn_in_both_colours_and_an_upgrade_shines() {
        let mut app = App::new();
        app.init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Image>>()
            .add_systems(Update, fit);
        let world = app.world_mut();
        let farmer = world.spawn(Wearer).id();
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
