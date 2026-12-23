//! The townsfolk. Each is the shared wardrobe in `villagers.glb` with their own parts and
//! colours from `assets/farm/people/cast.json`, standing about until the farmer comes by.

use std::{collections::HashMap, sync::LazyLock};

use bevy::{
    gltf::{Gltf, GltfMaterialName},
    prelude::*,
};
use serde::Deserialize;

use super::Player;

pub(super) const WARDROBE: &str = "farm/people/villagers.glb";
/// Worn by everyone, whatever else they have on.
const BODY: [&str; 2] = ["body.head", "body.arms"];
/// How near the farmer is when a villager turns to them, and when they speak.
const NOTICE: f32 = 3.0;
const GREET: f32 = 1.6;
/// Room a villager takes up.
pub(crate) const GIRTH: f32 = 0.28;

#[derive(Deserialize)]
struct Cast {
    colors: HashMap<String, String>,
    villagers: Vec<Look>,
}

#[derive(Deserialize)]
struct Look {
    name: String,
    parts: Vec<String>,
    colors: HashMap<String, String>,
    /// Where they stand, as x and z.
    at: [f32; 2],
    /// Which way they look when alone, in degrees from south.
    face: f32,
    lines: Vec<String>,
}

static CAST: LazyLock<Cast> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/farm/people/cast.json"))
        .expect("assets/farm/people/cast.json")
});

/// Where each villager stands, so walkers go round them.
pub(crate) fn spots() -> impl Iterator<Item = Vec2> {
    CAST.villagers.iter().map(|look| Vec2::from(look.at))
}

#[derive(Component)]
pub(crate) struct Villager {
    who: usize,
    greeted: bool,
    line: usize,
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
            Transform::from_xyz(at.x, crate::world::relief::footing(at), at.y)
                .with_rotation(Quat::from_rotation_y(look.face.to_radians())),
            Visibility::Inherited,
            WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(WARDROBE))),
        ));
    }
}

pub(super) fn hex(code: &str) -> Color {
    Srgba::hex(code).map_or(Color::WHITE, Color::Srgba)
}

/// Shows each villager's own parts and paints them their own colours.
// A Bevy system spells out its query filters in its signature.
#[allow(clippy::type_complexity)]
pub(crate) fn dress(
    mut commands: Commands,
    villagers: Query<&Villager>,
    parents: Query<&ChildOf>,
    parts: Query<(Entity, &Name), Added<Name>>,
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
            .find_map(|up| villagers.get(up).ok())
            .map(|villager| &CAST.villagers[villager.who])
    };
    // Part names are the only dotted ones in the file.
    for (entity, name) in &parts {
        if !name.contains('.') {
            continue;
        }
        let Some(look) = owner(entity) else {
            continue;
        };
        let worn = BODY.contains(&name.as_str()) || look.parts.iter().any(|p| p == name.as_str());
        commands.entity(entity).insert(if worn {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (entity, name, material) in &paints {
        let Some(look) = owner(entity) else {
            continue;
        };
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
        commands.entity(entity).insert(MeshMaterial3d(twin));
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
        let file = file.get_or_insert_with(|| assets.load(WARDROBE));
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
            for part in look.parts.iter().map(String::as_str).chain(BODY) {
                assert!(nodes.iter().any(|n| n == part), "no part {part}");
            }
            for (paint, code) in &look.colors {
                assert!(materials.contains(paint), "{}: no paint {paint}", look.name);
                assert!(Srgba::hex(code).is_ok(), "{}: bad colour {code}", look.name);
            }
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
