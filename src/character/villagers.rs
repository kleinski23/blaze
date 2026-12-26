//! The townsfolk. Each is the shared wardrobe in `villagers.glb` with their own parts and
//! colours from `assets/farm/people/cast.json`, standing about until the farmer comes by.

use std::{collections::HashMap, sync::LazyLock};

use bevy::{
    asset::RenderAssetUsages,
    gltf::{Gltf, GltfLoaderSettings, GltfMaterialName},
    light::NotShadowCaster,
    prelude::*,
};
use serde::Deserialize;

use super::Player;

const WARDROBE: &str = "farm/people/villagers.glb";
/// Worn by everyone, whatever else they have on.
const BODY: [&str; 2] = ["body.head", "body.arms"];
/// How near the farmer is when a villager turns to them, and when they speak.
const NOTICE: f32 = 3.0;
pub(crate) const GREET: f32 = 1.6;
/// Room a villager takes up.
pub(crate) const GIRTH: f32 = 0.28 * super::SIZE;

#[derive(Deserialize)]
struct Cast {
    colors: HashMap<String, String>,
    villagers: Vec<Look>,
    /// Who plays football: the farmer in a shirt, their teammate and the keeper.
    footballers: Vec<Look>,
}

#[derive(Deserialize)]
struct Look {
    name: String,
    parts: Vec<String>,
    colors: HashMap<String, String>,
    /// Where they stand, as x and z.
    #[serde(default)]
    at: [f32; 2],
    /// Which way they look when alone, in degrees from south.
    #[serde(default)]
    face: f32,
    #[serde(default)]
    lines: Vec<String>,
    /// Whether to ask them for a game of football.
    #[serde(default)]
    captain: bool,
}

impl Look {
    fn wears(&self, part: &str) -> bool {
        BODY.contains(&part) || self.parts.iter().any(|worn| worn == part)
    }
}

static CAST: LazyLock<Cast> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/farm/people/cast.json"))
        .expect("assets/farm/people/cast.json")
});

/// Where each villager stands, so walkers go round them.
pub(crate) fn spots() -> impl Iterator<Item = Vec2> {
    CAST.villagers.iter().map(|look| Vec2::from(look.at))
}

/// Where the one who gets a football match going stands.
pub(crate) fn captain() -> Vec2 {
    CAST.villagers
        .iter()
        .find(|look| look.captain)
        .map(|look| Vec2::from(look.at))
        .expect("a captain in assets/farm/people/cast.json")
}

#[derive(Component)]
pub(crate) struct Villager {
    who: usize,
    greeted: bool,
    line: usize,
}

/// Someone who keeps only their own parts of the wardrobe they arrive with, in their own colours.
#[derive(Component)]
pub(crate) struct Costume(&'static Look);

impl Costume {
    /// The farmer in a shirt first, by the numbers the match knows everyone by.
    pub(crate) fn footballer(who: usize) -> Self {
        Self(&CAST.footballers[who])
    }
}

/// The wardrobe's meshes stay off the GPU. Nobody is drawn from them, only from what `join.rs` makes.
pub(crate) fn off_the_gpu(settings: &mut GltfLoaderSettings) {
    settings.load_meshes = RenderAssetUsages::MAIN_WORLD;
}

pub(crate) fn spawn(
    mut commands: Commands,
    farm: Option<Res<crate::farm::Farm>>,
    assets: Option<Res<AssetServer>>,
) {
    let (Some(_), Some(assets)) = (farm, assets) else {
        return;
    };
    for (who, look) in CAST.villagers.iter().enumerate() {
        let at = Vec2::from(look.at);
        commands.spawn((
            Name::new(look.name.clone()),
            Villager {
                who,
                greeted: false,
                line: 0,
            },
            Costume(look),
            Transform::from_xyz(at.x, crate::world::relief::footing(at), at.y)
                .with_rotation(Quat::from_rotation_y(look.face.to_radians()))
                .with_scale(Vec3::splat(super::SIZE)),
            Visibility::Inherited,
            WorldAssetRoot(
                assets
                    .load_builder()
                    .with_settings(off_the_gpu)
                    .load(GltfAssetLabel::Scene(0).from_asset(WARDROBE)),
            ),
        ));
    }
}

pub(super) fn hex(code: &str) -> Color {
    Srgba::hex(code).map_or(Color::WHITE, Color::Srgba)
}

/// Leaves everyone in a costume their own parts and paints them their own colours.
///
/// The rest of the wardrobe is taken away, not hidden: with everyone carrying all of it there
/// would be thousands of idle meshes to keep track of.
// A Bevy system spells out its query filters in its signature.
#[allow(clippy::type_complexity)]
pub(crate) fn dress(
    mut commands: Commands,
    costumes: Query<&Costume>,
    parents: Query<&ChildOf>,
    // The pieces of a part, one for each paint, hang below it and are named after it.
    parts: Query<(Entity, &Name), (Added<Name>, Without<Mesh3d>)>,
    names: Query<&Name>,
    paints: Query<
        (Entity, &GltfMaterialName, &MeshMaterial3d<StandardMaterial>),
        Added<GltfMaterialName>,
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut tinted: Local<HashMap<(AssetId<StandardMaterial>, String), Handle<StandardMaterial>>>,
) {
    let owner = |entity| {
        parents
            .iter_ancestors(entity)
            .find_map(|up| costumes.get(up).ok())
            .map(|costume| costume.0)
    };
    // Part names are the only dotted ones in the file.
    for (entity, name) in &parts {
        if !name.contains('.') {
            continue;
        }
        let Some(look) = owner(entity) else {
            continue;
        };
        if !look.wears(name) {
            commands.entity(entity).try_despawn();
        }
    }
    for (entity, name, material) in &paints {
        let Some(look) = owner(entity) else {
            continue;
        };
        let part = parents.get(entity).and_then(|up| names.get(up.parent()));
        if part.is_ok_and(|part| !look.wears(part)) {
            continue;
        }
        // Lashes follow the hair, darker.
        let code = if name.0 == "lash" {
            look.colors
                .get("hair")
                .or_else(|| CAST.colors.get("hair"))
                .map(|code| hex(code).darker(0.15))
        } else {
            look.colors
                .get(&name.0)
                .or_else(|| CAST.colors.get(&name.0))
                .map(|code| hex(code))
        };
        let (Some(color), Some(base)) = (code, materials.get(&material.0).cloned()) else {
            continue;
        };
        let twin = tinted
            .entry((material.0.id(), format!("{color:?}")))
            .or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color: color,
                    ..base
                })
            })
            .clone();
        commands.entity(entity).try_insert(MeshMaterial3d(twin));
    }
}

/// The outlines throw no shadow of their own: it would fall inside the one of what they surround,
/// and drawing it costs as much as drawing them.
pub(crate) fn ink_throws_no_shadow(
    mut commands: Commands,
    paints: Query<(Entity, &GltfMaterialName), Added<GltfMaterialName>>,
) {
    for (entity, name) in &paints {
        if name.0 == "ink" {
            commands.entity(entity).try_insert(NotShadowCaster);
        }
    }
}

/// Starts each villager breathing, out of step with one another.
pub(crate) fn idle(
    mut commands: Commands,
    assets: Res<AssetServer>,
    files: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut file: Local<Option<Handle<Gltf>>>,
    mut clip: Local<Option<(Handle<AnimationGraph>, AnimationNodeIndex)>>,
    villagers: Query<&Villager>,
    parents: Query<&ChildOf>,
    mut rigs: Query<(Entity, &mut AnimationPlayer), Without<AnimationGraphHandle>>,
) {
    if villagers.is_empty() {
        return;
    }
    if clip.is_none() {
        let file = file.get_or_insert_with(|| {
            assets
                .load_builder()
                .with_settings(off_the_gpu)
                .load(WARDROBE)
        });
        let Some(idle) = files
            .get(&*file)
            .and_then(|gltf| gltf.named_animations.get("idle"))
        else {
            return;
        };
        let (graph, node) = AnimationGraph::from_clip(idle.clone());
        *clip = Some((graphs.add(graph), node));
    }
    let Some((graph, node)) = clip.as_ref() else {
        return;
    };
    for (entity, mut rig) in &mut rigs {
        let Some(villager) = parents
            .iter_ancestors(entity)
            .find_map(|up| villagers.get(up).ok())
        else {
            continue;
        };
        rig.play(*node)
            .repeat()
            .set_seek_time(villager.who as f32 * 0.9);
        commands
            .entity(entity)
            .insert(AnimationGraphHandle(graph.clone()));
    }
}

/// Low graphics leaves the villagers standing as they are once they have found their pose. Every
/// bone that breathes is worked out again each frame, in view or not.
pub(crate) fn settle(
    mut commands: Commands,
    villagers: Query<(), With<Villager>>,
    parents: Query<&ChildOf>,
    rigs: Query<(Entity, &AnimationPlayer), With<AnimationGraphHandle>>,
) {
    for (entity, rig) in &rigs {
        if rig
            .playing_animations()
            .any(|(_, clip)| clip.elapsed() > 1.0)
            && parents
                .iter_ancestors(entity)
                .any(|up| villagers.contains(up))
        {
            commands.entity(entity).remove::<AnimationPlayer>();
        }
    }
}

/// Turns a villager to the farmer as they come near, and has them say something.
pub(crate) fn greet(
    time: Res<Time>,
    farmers: Query<&Transform, (With<Player>, Without<Villager>)>,
    mut villagers: Query<(&mut Villager, &mut Transform)>,
) {
    let Ok(farmer) = farmers.single() else {
        return;
    };
    for (mut villager, mut transform) in &mut villagers {
        let look = &CAST.villagers[villager.who];
        let toward = (farmer.translation - transform.translation).xz();
        let near = toward.length();
        let yaw = if near < NOTICE {
            toward.x.atan2(toward.y)
        } else {
            look.face.to_radians()
        };
        let turn = Quat::from_rotation_y(yaw);
        if transform.rotation.angle_between(turn) > 0.002 {
            transform.rotation = transform
                .rotation
                .slerp(turn, (time.delta_secs() * 5.0).min(1.0));
        }
        if near < GREET && !villager.greeted {
            villager.greeted = true;
            let line = &look.lines[villager.line % look.lines.len()];
            villager.line += 1;
            crate::farm::say(&format!("{}: {line}", look.name));
        } else if near > NOTICE && villager.greeted {
            villager.greeted = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glb(path: &str) -> serde_json::Value {
        let bytes = std::fs::read(path).unwrap();
        let length = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        serde_json::from_slice(&bytes[20..20 + length]).unwrap()
    }

    fn names(glb: &serde_json::Value, list: &str) -> Vec<String> {
        glb[list]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|item| item["name"].as_str().map(str::to_owned))
            .collect()
    }

    #[test]
    fn the_wardrobe_holds_every_part_colour_and_clip_the_cast_asks_for() {
        let wardrobe = glb("assets/farm/people/villagers.glb");
        let (nodes, materials) = (names(&wardrobe, "nodes"), names(&wardrobe, "materials"));
        assert!(names(&wardrobe, "animations").contains(&"idle".to_owned()));
        for look in &CAST.villagers {
            assert!(!look.lines.is_empty(), "{} has nothing to say", look.name);
            holds(look, &nodes, &materials);
        }
    }

    /// Whether a model has every part and paint this look asks for.
    fn holds(look: &Look, nodes: &[String], materials: &[String]) {
        for part in look.parts.iter().map(String::as_str).chain(BODY) {
            assert!(nodes.iter().any(|n| n == part), "no part {part}");
        }
        for (paint, code) in &look.colors {
            assert!(materials.contains(paint), "{}: no paint {paint}", look.name);
            assert!(Srgba::hex(code).is_ok(), "{}: bad colour {code}", look.name);
        }
    }

    #[test]
    fn the_kit_bag_holds_every_part_and_clip_a_football_match_asks_for() {
        let bag = glb("assets/farm/people/football.glb");
        let (nodes, materials) = (names(&bag, "nodes"), names(&bag, "materials"));
        assert_eq!(CAST.footballers.len(), crate::football::ALL);
        for look in &CAST.footballers {
            holds(look, &nodes, &materials);
        }
        let clips = names(&bag, "animations");
        for clip in crate::football::CLIPS {
            assert!(clips.iter().any(|c| c == clip), "no clip {clip}");
        }
    }

    #[test]
    fn the_store_sells_only_what_the_models_hold() {
        let store: serde_json::Value =
            serde_json::from_str(include_str!("../../assets/farm/store/catalog.json")).unwrap();
        let wardrobe = glb("assets/farm/store/wardrobe.glb");
        let paints = names(&wardrobe, "materials");
        let wardrobe = names(&wardrobe, "nodes");
        let farmer = names(&glb("assets/farm/people/player.glb"), "nodes");
        let has = |nodes: &[String], part: &serde_json::Value| {
            let part = part.as_str().unwrap();
            assert!(nodes.iter().any(|node| node == part), "no part {part}");
        };
        for item in store["items"].as_array().unwrap() {
            for part in item["parts"].as_array().unwrap() {
                has(&wardrobe, part);
            }
            for paint in item["colors"].as_object().unwrap().keys() {
                assert!(paints.contains(paint), "{}: no paint {paint}", item["id"]);
            }
        }
        has(&wardrobe, &store["underHat"]["wears"]);
        has(&farmer, &store["underHat"]["hides"]);
        for slot in store["slots"].as_object().unwrap().values() {
            for part in slot["replaces"].as_array().unwrap() {
                has(&farmer, part);
            }
        }
    }

    #[test]
    fn a_villager_keeps_only_what_they_wear_with_every_painted_piece_of_it() {
        let mut app = App::new();
        app.init_resource::<Assets<StandardMaterial>>()
            .add_systems(Update, dress);
        let who = Villager {
            who: 0,
            greeted: false,
            line: 0,
        };
        let world = app.world_mut();
        let body = world.spawn((who, Costume(&CAST.villagers[0]))).id();
        let mut hang = |part: &str| {
            let part_entity = world.spawn((Name::new(part.to_owned()), ChildOf(body))).id();
            let piece = world
                .spawn((
                    Name::new(format!("{part}.ink")),
                    Mesh3d::default(),
                    ChildOf(part_entity),
                ))
                .id();
            (part_entity, piece)
        };
        let worn = hang(&CAST.villagers[0].parts[0]);
        let spare = hang("hat.nobody-has-this");
        app.update();
        for entity in [worn.0, worn.1] {
            assert!(app.world().get_entity(entity).is_ok());
        }
        for entity in [spare.0, spare.1] {
            assert!(app.world().get_entity(entity).is_err());
        }
    }

    #[test]
    fn the_new_farmer_can_stand_in_for_the_old() {
        let (old, new) = (
            glb("assets/farm/supplier-rig.glb"),
            glb("assets/farm/people/player.glb"),
        );
        let (nodes, clips) = (names(&new, "nodes"), names(&new, "animations"));
        for clip in names(&old, "animations") {
            assert!(clips.contains(&clip), "missing clip {clip}");
        }
        for node in names(&old, "nodes") {
            if ["Tool_", "Tip_", "Slot_", "mixamorig:"]
                .iter()
                .any(|kept| node.starts_with(kept))
            {
                assert!(nodes.contains(&node), "missing {node}");
            }
        }
        // The fishing line hangs from the rod's tip.
        let tip = |glb: &serde_json::Value| {
            let node = glb["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .find(|node| node["name"] == "Tip_Rod")
                .unwrap();
            Vec3::from_array(std::array::from_fn(|i| {
                node["translation"][i].as_f64().unwrap() as f32
            }))
        };
        assert!(tip(&old).distance(tip(&new)) < 0.01);
    }
}
