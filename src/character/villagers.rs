//! The townsfolk. Each is the shared wardrobe in `villagers.glb` with their own parts and
//! colours from `assets/farm/people/cast.json`, standing about until the farmer comes by.

use std::{borrow::Cow, collections::HashMap, sync::LazyLock, time::Duration};

use bevy::{
    asset::RenderAssetUsages,
    gltf::{Gltf, GltfLoaderSettings, GltfMaterialName},
    light::NotShadowCaster,
    prelude::*,
};
use serde::Deserialize;

use super::{Player, look::Head};

pub(crate) const WARDROBE: &str = "farm/people/villagers.glb";
/// How they stand about, the wave and the walk.
const STANCES: &str = "farm/people/stances.glb";
const WAVE: &str = "wave";
const STROLL: &str = "stroll";
/// Moving between a stance and the wave.
const EASE: Duration = Duration::from_millis(300);
/// How fast the stroll in `scripts/stances.py` covers the ground, so planted feet do not slide.
const PACE: f32 = 0.42 / (0.6 * 1.2) * super::SIZE;
/// How far from home they stroll, and the least that is worth getting up for.
const ROAM: f32 = 4.5;
const OUTING: f32 = 1.5;
/// How near two of them pass.
const APART: f32 = 0.9;
/// From the hips to the ankles, in the game's metres at [`super::SIZE`].
const LEGS: f32 = 0.84 * super::SIZE;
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
    builds: HashMap<String, Build>,
    player: Outfit,
    villagers: Vec<Look>,
    /// Who plays football: the farmer in a shirt, their teammate and the keeper.
    footballers: Vec<Look>,
}

#[derive(Deserialize)]
struct Outfit {
    parts: Vec<String>,
}

/// How tall and how wide someone is.
#[derive(Deserialize)]
struct Build {
    size: f32,
    /// Bones that are longer or thicker than drawn; what hangs from one grows with it.
    #[serde(default)]
    bones: HashMap<String, Vec3>,
}

impl Build {
    /// How far to raise them, so that longer or shorter legs still end on the ground.
    fn lift(&self) -> f32 {
        let tall = |bone| self.bones.get(bone).map_or(1.0, |scale: &Vec3| scale.y);
        (tall("Hips") * tall("LeftUpLeg") - 1.0) * LEGS * self.size
    }
}

#[derive(Clone, Deserialize)]
struct Look {
    name: String,
    #[serde(default)]
    build: String,
    /// The clip in [`STANCES`] they stand about in.
    #[serde(default)]
    stance: String,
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
    let mut cast: Cast = serde_json::from_str(include_str!("../../assets/farm/people/cast.json"))
        .expect("assets/farm/people/cast.json");
    // The town being played may have moved them. The captain stays by the pitch.
    for look in cast.villagers.iter_mut().filter(|look| !look.captain) {
        (look.at, look.face) = crate::world::town::home(&look.name, look.at, look.face);
    }
    cast
});

/// What the farmer wears, which is all their model holds.
pub(crate) fn farmer() -> &'static [String] {
    &CAST.player.parts
}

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
    /// Whether they are about to wave.
    waving: bool,
    line: usize,
    /// Where they are walking to.
    goal: Option<Vec2>,
    /// Seconds until they next set off, and how many times they have looked for somewhere to go.
    rest: f32,
    outings: u32,
}

impl Villager {
    /// A number from 0 to 1 that differs for each of them and each outing.
    fn whim(&self, salt: u32) -> f32 {
        let seed = (self.who as u32 * 977 + self.outings * 131 + salt).wrapping_mul(2_654_435_761);
        ((seed ^ (seed >> 15)).wrapping_mul(2_246_822_519) >> 12) as f32 / (1 << 20) as f32
    }
}

/// On a villager's rig: whose it is, and the clips it goes between.
#[derive(Component)]
pub(crate) struct Stance {
    villager: Entity,
    rest: AnimationNodeIndex,
    wave: AnimationNodeIndex,
    stroll: AnimationNodeIndex,
}

/// Someone who keeps only their own parts of the wardrobe they arrive with, in their own colours.
#[derive(Component)]
pub(crate) struct Costume(Cow<'static, Look>);

impl Costume {
    /// The farmer in a shirt first, by the numbers the match knows everyone by.
    pub(crate) fn footballer(who: usize) -> Self {
        Self(Cow::Borrowed(&CAST.footballers[who]))
    }

    /// What they are called.
    pub(crate) fn name(&self) -> &str {
        &self.0.name
    }

    /// The same shirt under another head.
    pub(crate) fn with_head(self, head: Head) -> Self {
        const SHIRT: [&str; 3] = ["top.", "bottom.", "shoes."];
        let mut look = self.0.into_owned();
        look.parts
            .retain(|part| SHIRT.iter().any(|slot| part.starts_with(slot)));
        look.parts.extend(head.parts);
        look.colors.extend(head.colors);
        Self(Cow::Owned(look))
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
        let build = &CAST.builds[&look.build];
        commands.spawn((
            Name::new(look.name.clone()),
            Villager {
                who,
                greeted: false,
                waving: false,
                line: 0,
                goal: None,
                rest: 2.0 + who as f32 * 5.3 % 14.0,
                outings: 0,
            },
            Costume(Cow::Borrowed(look)),
            Transform::from_xyz(at.x, crate::world::relief::footing(at) + build.lift(), at.y)
                .with_rotation(Quat::from_rotation_y(look.face.to_radians()))
                .with_scale(Vec3::splat(super::SIZE * build.size)),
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
            .map(|costume| &*costume.0)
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

/// Gives each villager their build. No stance has sizes of its own to undo it.
pub(crate) fn grow(
    villagers: Query<&Villager>,
    parents: Query<&ChildOf>,
    mut bones: Query<(Entity, &Name, &mut Transform), Added<Name>>,
) {
    for (entity, name, mut bone) in &mut bones {
        let Some(name) = name.strip_prefix("mixamorig:") else {
            continue;
        };
        let scale = parents
            .iter_ancestors(entity)
            .find_map(|up| villagers.get(up).ok())
            .and_then(|villager| {
                CAST.builds[&CAST.villagers[villager.who].build]
                    .bones
                    .get(name)
            });
        if let Some(scale) = scale {
            bone.scale = *scale;
        }
    }
}

/// Starts each villager in their own stance, out of step with one another.
// A Bevy system spells out its query filters in its signature.
#[allow(clippy::type_complexity)]
pub(crate) fn idle(
    mut commands: Commands,
    assets: Res<AssetServer>,
    files: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut file: Local<Option<Handle<Gltf>>>,
    mut clips: Local<Option<(Handle<AnimationGraph>, HashMap<String, AnimationNodeIndex>)>>,
    villagers: Query<(Entity, &Villager)>,
    parents: Query<&ChildOf>,
    mut rigs: Query<(Entity, &mut AnimationPlayer), Without<AnimationGraphHandle>>,
) {
    if villagers.is_empty() {
        return;
    }
    if clips.is_none() {
        let file = file.get_or_insert_with(|| assets.load(STANCES));
        let Some(gltf) = files.get(&*file) else {
            return;
        };
        let mut graph = AnimationGraph::new();
        let nodes = gltf
            .named_animations
            .iter()
            .map(|(name, clip)| {
                let node = graph.add_clip(clip.clone(), 1.0, graph.root);
                (name.to_string(), node)
            })
            .collect();
        *clips = Some((graphs.add(graph), nodes));
    }
    let Some((graph, nodes)) = clips.as_ref() else {
        return;
    };
    for (entity, mut rig) in &mut rigs {
        let Some((villager, Villager { who, .. })) = parents
            .iter_ancestors(entity)
            .find_map(|up| villagers.get(up).ok())
        else {
            continue;
        };
        let rest = nodes[&CAST.villagers[*who].stance];
        let mut moves = AnimationTransitions::new();
        moves
            .play(&mut rig, rest, Duration::ZERO)
            .repeat()
            .set_seek_time(*who as f32 * 0.9 % 1.8);
        commands.entity(entity).insert((
            AnimationGraphHandle(graph.clone()),
            moves,
            Stance {
                villager,
                rest,
                wave: nodes[WAVE],
                stroll: nodes[STROLL],
            },
        ));
    }
}

/// Sends the villagers for a short walk now and then, never far from home. They stop for the farmer.
pub(crate) fn stroll(
    time: Res<Time>,
    farm: Option<Res<crate::farm::Farm>>,
    farmers: Query<&Transform, (With<Player>, Without<Villager>)>,
    mut villagers: Query<(&mut Villager, &mut Transform)>,
) {
    let (Some(farm), Ok(farmer)) = (farm, farmers.single()) else {
        return;
    };
    let farmer = farmer.translation.xz();
    let folk: Vec<_> = villagers
        .iter()
        .map(|(villager, pose)| (villager.who, pose.translation.xz(), villager.goal))
        .collect();
    let mut leaving = false;
    for (mut villager, mut pose) in &mut villagers {
        let look = &CAST.villagers[villager.who];
        let at = pose.translation.xz();
        // Whoever starts a match is always found by the pitch.
        if look.captain || at.distance(farmer) < NOTICE {
            continue;
        }
        let me = villager.who;
        let others = folk.iter().filter(|(who, ..)| *who != me);
        if let Some(goal) = villager.goal {
            let left = goal - at;
            let way = left.normalize_or_zero();
            let met = others
                .clone()
                .any(|(_, other, _)| at.distance(*other) < APART && (other - at).dot(way) > 0.0);
            if met || left.length() < 0.05 {
                villager.goal = None;
                villager.rest = 5.0 + 11.0 * villager.whim(1);
                continue;
            }
            // Only as they come to face it, so that nobody slides sideways.
            let facing = (pose.rotation * Vec3::Z).xz().dot(way).max(0.0).powi(3);
            let build = &CAST.builds[&look.build];
            let step = PACE * build.size * facing * time.delta_secs();
            let to = at + way * step.min(left.length());
            pose.translation =
                Vec3::new(to.x, crate::world::relief::footing(to) + build.lift(), to.y);
            continue;
        }
        villager.rest -= time.delta_secs();
        // Looking for a way is work, so one of them at a time.
        if villager.rest > 0.0 || leaving {
            continue;
        }
        leaving = true;
        villager.outings += 1;
        let home = Vec2::from(look.at);
        let goal = if at.distance(home) > OUTING && villager.whim(2) < 0.5 {
            home
        } else {
            home + Vec2::from_angle(villager.whim(3) * std::f32::consts::TAU)
                * ROAM
                * villager.whim(4).sqrt()
        };
        let way = goal - at;
        let crossed = others.clone().any(|(_, other, bound)| {
            let near = |spot: Vec2| {
                let along = ((spot - at).dot(way) / way.length_squared()).clamp(0.0, 1.0);
                (at + way * along).distance(spot) < APART
            };
            near(*other) && (other - at).dot(way) > 0.0 || bound.is_some_and(near)
        });
        if way.length() >= OUTING && !crossed && farm.strollable(at, goal) {
            villager.goal = Some(goal);
        } else {
            villager.rest = 0.5;
        }
    }
}

/// Moves each villager between standing, walking and waving, and lets the farm know where they are.
pub(crate) fn step(
    farm: Option<ResMut<crate::farm::Farm>>,
    farmers: Query<&Transform, (With<Player>, Without<Villager>)>,
    mut villagers: Query<(&mut Villager, &Transform)>,
    mut rigs: Query<(&Stance, &mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    if let Some(mut farm) = farm {
        // Not a change to the farm: nothing on it is drawn or saved again for this.
        let folk = &mut farm.bypass_change_detection().folk;
        folk.clear();
        folk.extend(villagers.iter().map(|(_, pose)| pose.translation.xz()));
    }
    let farmer = farmers.single().ok().map(|farmer| farmer.translation.xz());
    for (stance, mut rig, mut moves) in &mut rigs {
        let Ok((mut villager, pose)) = villagers.get_mut(stance.villager) else {
            continue;
        };
        let now = moves.get_main_animation();
        let waving = now == Some(stance.wave);
        let stopped = farmer.is_some_and(|farmer| pose.translation.xz().distance(farmer) < NOTICE);
        let base = if villager.goal.is_some() && !stopped {
            stance.stroll
        } else {
            stance.rest
        };
        if villager.waving {
            villager.waving = false;
            if !waving {
                moves.play(&mut rig, stance.wave, EASE);
            }
        } else if now != Some(base)
            && (!waving
                || base == stance.stroll
                || rig
                    .animation(stance.wave)
                    .is_none_or(|wave| wave.is_finished()))
        {
            moves.play(&mut rig, base, EASE).repeat();
        }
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
        } else if let Some(goal) = villager.goal {
            let way = goal - transform.translation.xz();
            way.x.atan2(way.y)
        } else if transform.translation.xz().distance(look.at.into()) < 0.1 {
            look.face.to_radians()
        } else {
            continue;
        };
        let turn = Quat::from_rotation_y(yaw);
        if transform.rotation.angle_between(turn) > 0.002 {
            transform.rotation = transform
                .rotation
                .slerp(turn, (time.delta_secs() * 5.0).min(1.0));
        }
        if near < GREET && !villager.greeted {
            villager.greeted = true;
            villager.waving = true;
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
        let stances = glb("assets/farm/people/stances.glb");
        let (bones, clips) = (names(&stances, "nodes"), names(&stances, "animations"));
        assert!(
            [WAVE, STROLL]
                .iter()
                .all(|move_| clips.iter().any(|clip| clip == move_))
        );
        for build in CAST.builds.values() {
            for bone in build.bones.keys() {
                assert!(
                    bones.contains(&format!("mixamorig:{bone}")),
                    "no bone {bone}"
                );
            }
        }
        for look in &CAST.villagers {
            assert!(!look.lines.is_empty(), "{} has nothing to say", look.name);
            assert!(
                CAST.builds.contains_key(&look.build),
                "{}: {}",
                look.name,
                look.build
            );
            assert!(
                clips.contains(&look.stance),
                "{}: {}",
                look.name,
                look.stance
            );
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
            waving: false,
            line: 0,
            goal: None,
            rest: 0.0,
            outings: 0,
        };
        let world = app.world_mut();
        let body = world
            .spawn((who, Costume(Cow::Borrowed(&CAST.villagers[0]))))
            .id();
        let mut hang = |part: &str| {
            let part_entity = world
                .spawn((Name::new(part.to_owned()), ChildOf(body)))
                .id();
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
