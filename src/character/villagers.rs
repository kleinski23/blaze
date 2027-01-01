//! The townsfolk. Each is the shared wardrobe in `villagers.glb` with their own parts and
//! colours from `assets/farm/people/cast.json`, standing about until the farmer comes by.

use std::{
    borrow::Cow,
    collections::HashMap,
    f32::consts::TAU,
    sync::{Arc, LazyLock},
    time::Duration,
};

use bevy::{
    asset::RenderAssetUsages,
    gltf::{Gltf, GltfLoaderSettings, GltfMaterialName},
    light::NotShadowCaster,
    prelude::*,
};
use serde::Deserialize;

use super::{Player, look::Head};

pub(crate) const WARDROBE: &str = "farm/people/villagers.glb";
/// How they stand about, what they do with their hands and how they walk.
const STANCES: &str = "farm/people/stances.glb";
const WAVE: &str = "wave";
const TALK: &str = "talk";
/// What suits a chat, of the moves someone has.
const CHATTY: [&str; 3] = ["laugh", "shrug", "hop"];
/// Standing with the arms loose, which goes with whatever they carry.
const EASY: &str = "easy";
/// Moving from one clip to another.
const EASE: Duration = Duration::from_millis(300);
/// How far both steps of any walk in `scripts/stances.py` take someone, so planted feet do not slide.
const STRIDE: f32 = 0.42 / 0.6 * super::SIZE;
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
/// How near the farmer is when heads turn after them, and how near another villager.
const WATCH: f32 = 7.0;
const GLANCE: f32 = 2.6;
/// How far from the farmer they stop moving, and how near they start again.
const AFAR: f32 = 36.0;
const NEARBY: f32 = 33.0;
/// How far round and how far up or down a head turns.
const TURN: f32 = 1.05;
const TIP: f32 = 0.35;
/// How much of that the neck does.
const NECK: f32 = 0.35;
pub(crate) const GREET: f32 = 1.6;
/// Room a villager takes up.
pub(crate) const GIRTH: f32 = 0.28 * super::SIZE;

#[derive(Deserialize)]
struct Cast {
    colors: HashMap<String, String>,
    builds: HashMap<String, Build>,
    player: Outfit,
    villagers: Vec<Look>,
    clubs: HashMap<String, Club>,
    /// Who plays football and is not about the valley, or not in a strip.
    footballers: Vec<Look>,
    /// Everybody who plays, without the strip.
    #[serde(skip)]
    players: HashMap<String, Look>,
}

#[derive(Deserialize)]
struct Outfit {
    parts: Vec<String>,
}

/// A football club's strip: a shirt with its crest, and what a keeper wears in its place.
#[derive(Deserialize)]
struct Club {
    name: String,
    /// As it is called in passing, and in three letters.
    short: String,
    tag: String,
    /// What the match paints its captions with.
    color: String,
    parts: Vec<String>,
    colors: HashMap<String, String>,
    keeper: HashMap<String, String>,
    /// Everybody who may wear it, those who start first.
    squad: Vec<String>,
}

/// How tall and how wide someone is.
#[derive(Deserialize)]
struct Build {
    size: f32,
    /// The clips in [`STANCES`] they walk in, and what they do now and then as they stand.
    walk: String,
    moves: Vec<String>,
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
    #[serde(default)]
    id: String,
    name: String,
    #[serde(default)]
    build: String,
    /// The clip in [`STANCES`] they stand about in.
    #[serde(default)]
    stance: String,
    /// What they do instead of what their build does, with their hands full or under a wide hat.
    #[serde(default)]
    moves: Vec<String>,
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
    /// The football club whose strip they wear, and their number in it. The keeper is number 1.
    #[serde(default)]
    club: Option<String>,
    #[serde(default)]
    number: String,
    /// What they are better at than others, by the name of a `Gift` of the match.
    #[serde(default)]
    gift: String,
    /// What they say once they would join Blaze, and after they have.
    #[serde(default)]
    offer: String,
    #[serde(default)]
    blaze: Vec<String>,
}

impl Look {
    fn wears(&self, part: &str) -> bool {
        BODY.contains(&part) || self.parts.iter().any(|worn| worn == part)
    }

    /// Puts them in the strip of their club; boots and hair stay their own. `kitted` in
    /// `scripts/model-people.py` does the same.
    fn kitted(&mut self, clubs: &HashMap<String, Club>) {
        let Some(club) = &self.club else {
            return;
        };
        let club = &clubs[club];
        let mut colors = club.colors.clone();
        if self.number == "1" {
            colors.extend(club.keeper.clone());
            self.parts
                .extend(["top.keeper", "extra.keepers"].map(String::from));
        } else {
            self.parts.extend(club.parts.iter().cloned());
            self.parts.push(format!("number.{}", self.number));
        }
        self.parts
            .extend(["bottom.kit", "shoes.cleats"].map(String::from));
        colors.extend(self.colors.drain());
        self.colors = colors;
    }

    fn moves(&self) -> &[String] {
        if self.moves.is_empty() {
            &CAST.builds[&self.build].moves
        } else {
            &self.moves
        }
    }
}

static CAST: LazyLock<Cast> = LazyLock::new(|| {
    let mut cast: Cast = serde_json::from_str(include_str!("../../assets/farm/people/cast.json"))
        .expect("assets/farm/people/cast.json");
    let all = cast.villagers.iter().filter(|look| look.club.is_some());
    cast.players = all
        .chain(&cast.footballers)
        .map(|look| (look.id.clone(), look.clone()))
        .collect();
    for look in &mut cast.villagers {
        look.kitted(&cast.clubs);
    }
    // The town being played may have moved them. The captain stays by the pitch.
    for look in cast.villagers.iter_mut().filter(|look| !look.captain) {
        (look.at, look.face) = crate::world::town::home(&look.name, look.at, look.face);
    }
    cast
});

/// The farmer's own club, and that of whoever has none.
pub(crate) const BLAZE: &str = "blaze";
pub(crate) const FREE: &str = "free";

/// The club a villager plays for to begin with, if they play.
pub(crate) fn club_of(id: &str) -> Option<&'static str> {
    CAST.players.get(id)?.club.as_deref()
}

pub(crate) fn club_squad(club: &str) -> &'static [String] {
    &CAST.clubs[club].squad
}

/// The club's name in full, as it is called in passing, and in three letters.
pub(crate) fn club_names(club: &str) -> [&'static str; 3] {
    let club = &CAST.clubs[club];
    [&club.name, &club.short, &club.tag]
}

/// What the match paints a club's captions with.
pub(crate) fn club_color(club: &str) -> &'static str {
    &CAST.clubs[club].color
}

/// Of a player: their name, number, gift, and whether they play in goal.
pub(crate) fn name(id: &str) -> &'static str {
    &CAST.players[id].name
}

pub(crate) fn number(id: &str) -> &'static str {
    &CAST.players[id].number
}

pub(crate) fn gift(id: &str) -> &'static str {
    &CAST.players[id].gift
}

pub(crate) fn keeps_goal(id: &str) -> bool {
    CAST.players.get(id).is_some_and(|look| look.number == "1")
}

/// What a player says who would join Blaze, and the first thing once they have.
pub(crate) fn offer(id: &str) -> &'static str {
    &CAST.players[id].offer
}

pub(crate) fn thanks(id: &str) -> &'static str {
    CAST.players[id].blaze.first().map_or("", String::as_str)
}

/// Where the picture of a player in a club's strip comes on the sheet. `squads` in
/// `scripts/model-people.py` counts them the same way.
pub(crate) fn portrait(club: &str, id: &str) -> usize {
    std::iter::once(BLAZE)
        .chain(crate::football::RIVALS)
        .flat_map(|name| CAST.clubs[name].squad.iter().map(move |who| (name, who)))
        .position(|(name, who)| name == club && who == id)
        .expect("everybody who plays has a picture")
}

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
    /// Where they stand when they have nowhere else to be, and which way they look there.
    home: Vec2,
    face: f32,
    /// Whether they have joined Blaze.
    joined: bool,
    greeted: bool,
    hailed: bool,
    /// What they are about to do, one after the other.
    cues: Vec<&'static str>,
    line: usize,
    /// Where they are walking to.
    goal: Option<Vec2>,
    /// Whether they are out at the campfire tonight, and the way there, the next step last.
    visiting: bool,
    way: Vec<Vec2>,
    /// Seconds until they next set off, and how many times they have looked for somewhere to go.
    rest: f32,
    outings: u32,
    routine: Option<usize>,
    /// Seconds until they next fidget, and how often they have.
    fidget: f32,
    fidgets: u32,
    /// How fast they walk, in metres a second at full size.
    pace: f32,
}

impl Villager {
    pub(super) fn new(who: usize) -> Self {
        let look = &CAST.villagers[who];
        let mut villager = Self {
            who,
            home: look.at.into(),
            face: look.face,
            joined: false,
            greeted: false,
            hailed: false,
            cues: Vec::new(),
            line: 0,
            goal: None,
            visiting: false,
            way: Vec::new(),
            rest: 2.0 + who as f32 * 5.3 % 14.0,
            outings: 0,
            routine: None,
            fidget: 0.0,
            fidgets: 0,
            pace: 0.0,
        };
        villager.fidget = 1.0 + 9.0 * villager.whim(5);
        villager
    }

    /// How quick they are in all they do, so that no two keep time.
    fn tempo(&self) -> f32 {
        0.9 + 0.2 * (self.who as f32 * 0.618).fract()
    }

    /// One of `these`, a different one each time they fidget.
    fn pick(&self, these: &[&'static str]) -> Option<&'static str> {
        let nth = self.who + self.fidgets as usize;
        (!these.is_empty()).then(|| these[nth % these.len()])
    }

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
    clips: Arc<HashMap<String, AnimationNodeIndex>>,
    /// What plays the clips, kept for when [`doze`] takes it off the rig.
    graph: Handle<AnimationGraph>,
    /// How they stand for now, and what they are doing on top of that.
    rest: AnimationNodeIndex,
    doing: Option<AnimationNodeIndex>,
    neck: Entity,
    head: Entity,
    /// How far round and up they are looking.
    gaze: Vec2,
}

/// Someone who keeps only their own parts of the wardrobe they arrive with, in their own colours.
#[derive(Component)]
pub(crate) struct Costume(Cow<'static, Look>);

impl Costume {
    /// A player in the strip of `club`, with their hands free.
    pub(crate) fn footballer(id: &str, club: &str, number: &str) -> Self {
        let mut look = CAST.players[id].clone();
        look.club = Some(club.into());
        look.number = number.into();
        look.parts
            .retain(|part| !matches!(&**part, "extra.football" | "extra.medal"));
        look.kitted(&CAST.clubs);
        Self(Cow::Owned(look))
    }

    /// A villager as they go about, in orange if they have joined Blaze.
    fn about(look: &'static Look, joined: bool) -> Self {
        if !joined {
            return Self(Cow::Borrowed(look));
        }
        let mut player = CAST.players[&look.id].clone();
        player.club = Some(BLAZE.into());
        player.kitted(&CAST.clubs);
        Self(Cow::Owned(player))
    }

    /// The same shirt under another head.
    pub(crate) fn with_head(self, head: Head) -> Self {
        const SHIRT: [&str; 5] = ["top.", "bottom.", "shoes.", "number.", "crest."];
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
    let (Some(farm), Some(assets)) = (farm, assets) else {
        return;
    };
    for who in 0..CAST.villagers.len() {
        let villager = settled(who, &farm);
        let (at, face) = (villager.home, villager.face.to_radians());
        commands.spawn(standing(villager, at, Quat::from_rotation_y(face), &assets));
    }
}

/// A villager at home, which for those who have joined Blaze is before the clubhouse.
fn settled(who: usize, farm: &crate::farm::Farm) -> Villager {
    let mut villager = Villager::new(who);
    let place = farm.league.place_of(&CAST.villagers[who].id);
    villager.joined = place.is_some();
    if let Some((at, face)) = place.and_then(|place| beside_the_clubhouse(farm, place)) {
        (villager.home, villager.face) = (at, face);
    }
    villager
}

/// Where the one who joined as number `place` stands, or nothing in a town without a clubhouse.
fn beside_the_clubhouse(farm: &crate::farm::Farm, place: usize) -> Option<(Vec2, f32)> {
    let house = crate::world::town::buildings()
        .iter()
        .find(|building| building.model == "club-blaze")?;
    let door = house.doorstep();
    let out = (door - house.at).normalize_or(Vec2::Y);
    let along = out.perp();
    // In rows on both sides of the way to the door, as far as there is room.
    let spots = (0..6).flat_map(|row| {
        [-1.3, 1.3, -2.5, 2.5, -3.7, 3.7]
            .map(|aside| door + out * (0.5 + row as f32 * 1.1) + along * aside)
    });
    let at = spots
        .filter(|&at| {
            farm.walkable(at)
                && at.x < crate::farm::coast(at.y) - 0.6
                && (0..8)
                    .filter(|turn| {
                        farm.walkable(at + Vec2::from_angle(*turn as f32 * TAU / 8.0) * 0.7)
                    })
                    .count()
                    >= 6
        })
        .nth(place)?;
    Some((at, out.x.atan2(out.y).to_degrees()))
}

fn standing(villager: Villager, at: Vec2, turn: Quat, assets: &AssetServer) -> impl Bundle {
    let look = &CAST.villagers[villager.who];
    let build = &CAST.builds[&look.build];
    (
        Name::new(look.name.clone()),
        Costume::about(look, villager.joined),
        villager,
        Transform::from_xyz(at.x, crate::world::relief::footing(at) + build.lift(), at.y)
            .with_rotation(turn)
            .with_scale(Vec3::splat(super::SIZE * build.size)),
        Visibility::Inherited,
        WorldAssetRoot(
            assets
                .load_builder()
                .with_settings(off_the_gpu)
                .load(GltfAssetLabel::Scene(0).from_asset(WARDROBE)),
        ),
    )
}

/// Puts whoever joins Blaze in orange on the spot, and has them over at the clubhouse the next
/// time the farmer is out of sight.
pub(crate) fn transfer(
    mut commands: Commands,
    farm: Option<Res<crate::farm::Farm>>,
    assets: Res<AssetServer>,
    farmers: Query<&Transform, (With<Player>, Without<Villager>)>,
    mut villagers: Query<(Entity, &mut Villager, &mut Transform)>,
) {
    let (Some(farm), Ok(farmer)) = (farm, farmers.single()) else {
        return;
    };
    for (entity, mut villager, mut pose) in &mut villagers {
        let look = &CAST.villagers[villager.who];
        if look.club.is_none() {
            continue;
        }
        let at = pose.translation.xz();
        if villager.joined != farm.league.has(&look.id) {
            let mut changed = settled(villager.who, &farm);
            // They have just been spoken to.
            (changed.greeted, changed.hailed) = (true, true);
            changed.line = 1;
            changed.cues = vec!["hop"];
            commands.entity(entity).despawn();
            commands.spawn(standing(changed, at, pose.rotation, &assets));
        } else if villager.joined
            && at.distance(villager.home) > ROAM * 2.0
            && [at, villager.home]
                .iter()
                .all(|spot| spot.distance(farmer.translation.xz()) > WATCH * 2.0)
        {
            villager.goal = None;
            let lift = CAST.builds[&look.build].lift();
            let home = villager.home;
            pose.translation =
                Vec3::new(home.x, crate::world::relief::footing(home) + lift, home.y);
        }
    }
}

pub(crate) fn hex(code: &str) -> Color {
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
    mut clips: Local<
        Option<(
            Handle<AnimationGraph>,
            Arc<HashMap<String, AnimationNodeIndex>>,
            HashMap<String, f32>,
        )>,
    >,
    sequences: Res<Assets<AnimationClip>>,
    mut villagers: Query<(Entity, &mut Villager)>,
    parents: Query<&ChildOf>,
    children: Query<&Children>,
    names: Query<&Name>,
    mut rigs: Query<
        (Entity, &mut AnimationPlayer),
        (Without<AnimationGraphHandle>, Without<Stance>),
    >,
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
        let lengths = gltf
            .named_animations
            .iter()
            .filter_map(|(name, clip)| Some((name.to_string(), sequences.get(clip)?.duration())))
            .collect();
        *clips = Some((graphs.add(graph), Arc::new(nodes), lengths));
    }
    let Some((graph, nodes, lengths)) = clips.as_ref() else {
        return;
    };
    for (entity, mut rig) in &mut rigs {
        let Some(owner) = parents
            .iter_ancestors(entity)
            .find(|up| villagers.contains(*up))
        else {
            continue;
        };
        let bone = |wanted: &str| {
            children
                .iter_descendants(entity)
                .find(|bone| names.get(*bone).is_ok_and(|name| name.as_str() == wanted))
        };
        let (Some(neck), Some(head)) = (bone("mixamorig:Neck"), bone("mixamorig:Head")) else {
            continue;
        };
        let Ok((villager, mut who)) = villagers.get_mut(owner) else {
            continue;
        };
        let look = &CAST.villagers[who.who];
        who.pace = STRIDE / lengths[&CAST.builds[&look.build].walk] * who.tempo();
        let rest = nodes[&look.stance];
        let mut moves = AnimationTransitions::new();
        moves
            .play(&mut rig, rest, Duration::ZERO)
            .repeat()
            .set_speed(who.tempo())
            .set_seek_time(who.who as f32 * 0.9 % 1.8);
        commands.entity(entity).insert((
            AnimationGraphHandle(graph.clone()),
            moves,
            Stance {
                villager,
                clips: nodes.clone(),
                graph: graph.clone(),
                rest,
                doing: None,
                neck,
                head,
                gaze: Vec2::ZERO,
            },
        ));
    }
}

/// Sends the villagers for a short walk now and then, never far from home. They stop for the farmer.
pub(crate) fn stroll(
    daylight: Option<Res<crate::world::Daylight>>,
    time: Res<Time>,
    farm: Option<Res<crate::farm::Farm>>,
    farmers: Query<&Transform, (With<Player>, Without<Villager>)>,
    mut villagers: Query<(&mut Villager, &mut Transform)>,
) {
    let (Some(farm), Ok(farmer)) = (farm, farmers.single()) else {
        return;
    };
    let farmer = farmer.translation.xz();
    let tonight = farm.is_late().then(|| crate::farm::guests(farm.day()));
    let folk: Vec<_> = villagers
        .iter()
        .map(|(villager, pose)| (villager.who, pose.translation.xz(), villager.goal))
        .collect();
    let mut leaving = false;
    for (mut villager, mut pose) in &mut villagers {
        let look = &CAST.villagers[villager.who];
        let at = pose.translation.xz();
        let scheduled = crate::world::town::activity().destination(
            &look.id,
            daylight.as_ref().map_or(480, |light| light.minute),
        );
        if let Some((index, _)) = scheduled
            && villager.routine != Some(index)
        {
            villager.routine = Some(index);
            villager.goal = None;
            villager.way.clear();
            villager.visiting = false;
            villager.rest = 0.0;
        }
        let seat = scheduled
            .is_none()
            .then_some(tonight)
            .flatten()
            .and_then(|guests| guests.iter().position(|id| *id == look.id));
        if villager.visiting && seat.is_none() {
            // Morning finds them at home again.
            let home = villager.home;
            let lift = CAST.builds[&look.build].lift();
            pose.translation =
                Vec3::new(home.x, crate::world::relief::footing(home) + lift, home.y);
            villager.visiting = false;
            villager.way.clear();
            villager.goal = None;
            continue;
        }
        // Whoever starts a match is always found by the pitch.
        if look.captain || at.distance(farmer) < NOTICE {
            continue;
        }
        let me = villager.who;
        let others = folk.iter().filter(|(who, ..)| *who != me);
        if let Some(goal) = villager.goal {
            let left = goal - at;
            let way = left.normalize_or_zero();
            let met = !villager.visiting
                && others.clone().any(|(_, other, _)| {
                    at.distance(*other) < APART && (other - at).dot(way) > 0.0
                });
            if met && scheduled.is_some() {
                continue;
            }
            if met || left.length() < 0.05 {
                villager.way.pop();
                villager.goal = villager.way.last().copied();
                villager.rest = 5.0 + 11.0 * villager.whim(1);
                continue;
            }
            // Only as they come to face it, so that nobody slides sideways.
            let facing = (pose.rotation * Vec3::Z).xz().dot(way).max(0.0).powi(3);
            let build = &CAST.builds[&look.build];
            let step = villager.pace * build.size * facing * time.delta_secs();
            let to = at + way * step.min(left.length());
            pose.translation =
                Vec3::new(to.x, crate::world::relief::footing(to) + build.lift(), to.y);
            continue;
        }
        if villager.visiting {
            continue;
        }
        villager.rest -= time.delta_secs();
        // Looking for a way is work, so one of them at a time.
        if villager.rest > 0.0 || leaving {
            continue;
        }
        leaving = true;
        villager.outings += 1;
        if let Some((_, goal)) = scheduled {
            if at.distance(goal) <= 0.25 {
                villager.rest = 1.0;
                continue;
            }
            if let Some(way) = farm.stroll_route(at, goal) {
                villager.goal = way.last().copied();
                villager.way = way;
            } else {
                villager.rest = 5.0;
            }
            continue;
        }
        if let Some(seat) = seat {
            if let Some(way) = farm.way_to_fire(at, seat) {
                villager.goal = way.last().copied();
                villager.way = way;
                villager.visiting = true;
            } else {
                villager.rest = 5.0;
            }
            continue;
        }
        let home = villager.home;
        let goal = if at.distance(home) > OUTING && villager.whim(2) < 0.5 {
            home
        } else {
            home + Vec2::from_angle(villager.whim(3) * TAU) * ROAM * villager.whim(4).sqrt()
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

/// Moves each villager between standing, walking and whatever else they do, and lets the farm know where they are.
pub(crate) fn step(
    time: Res<Time>,
    farm: Option<ResMut<crate::farm::Farm>>,
    farmers: Query<&Transform, (With<Player>, Without<Villager>)>,
    mut villagers: Query<(&mut Villager, &Transform)>,
    mut rigs: Query<(&mut Stance, &mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    if let Some(mut farm) = farm {
        // Not a change to the farm: nothing on it is drawn or saved again for this.
        let folk = &mut farm.bypass_change_detection().folk;
        folk.clear();
        folk.extend(villagers.iter().map(|(_, pose)| pose.translation.xz()));
        let beside = farmers.single().ok().and_then(|farmer| {
            villagers
                .iter()
                .map(|(villager, pose)| {
                    let away = pose.translation.xz().distance(farmer.translation.xz());
                    (away, &*CAST.villagers[villager.who].id)
                })
                .filter(|(away, _)| *away < GREET)
                .min_by(|a, b| a.0.total_cmp(&b.0))
        });
        farm.bypass_change_detection().company = beside.map(|(_, id)| id);
    }
    let farmer = farmers.single().ok().map(|farmer| farmer.translation.xz());
    for (mut stance, mut rig, mut moves) in &mut rigs {
        let Ok((mut villager, pose)) = villagers.get_mut(stance.villager) else {
            continue;
        };
        let look = &CAST.villagers[villager.who];
        let away = farmer.map_or(f32::MAX, |farmer| pose.translation.xz().distance(farmer));
        let walking = villager.goal.is_some() && away >= NOTICE;
        let doing = stance.doing.filter(|doing| {
            !walking
                && rig
                    .animation(*doing)
                    .is_some_and(|clip| !clip.is_finished())
        });
        if stance.doing.is_some() && doing.is_none() {
            // Back to standing, not always the same way.
            let own = matches!(&*look.stance, "sway" | "bounce") || villager.whim(6) < 0.65;
            stance.rest = stance.clips[if own { &*look.stance } else { EASY }];
        }
        stance.doing = doing;
        if walking {
            villager.cues.clear();
        } else if doing.is_none() && villager.cues.is_empty() && away > GREET {
            villager.fidget -= time.delta_secs();
            if villager.fidget < 0.0 {
                villager.fidgets += 1;
                villager.fidget = 6.0 + 12.0 * villager.whim(villager.fidgets * 7);
                let mine: Vec<_> = look.moves().iter().map(String::as_str).collect();
                let next = villager.pick(&mine);
                villager.cues.extend(next);
            }
        }
        // A wave does not wait for a scratch to be over.
        let next = villager
            .cues
            .first()
            .is_some_and(|cue| doing.is_none() || *cue == WAVE)
            .then(|| stance.clips[villager.cues.remove(0)]);
        if let Some(next) = next {
            if doing != Some(next) {
                moves.play(&mut rig, next, EASE);
                stance.doing = Some(next);
            }
            continue;
        }
        let base = if walking {
            stance.clips[&CAST.builds[&look.build].walk]
        } else {
            stance.rest
        };
        if doing.is_none() && moves.get_main_animation() != Some(base) {
            moves
                .play(&mut rig, base, EASE)
                .repeat()
                .set_speed(villager.tempo());
        }
    }
}

/// How far round and up someone facing `yaw` turns their head to see something `way` from them.
/// Nobody looks over their shoulder.
fn glance(yaw: f32, way: Vec3) -> Vec2 {
    let round = (way.x.atan2(way.z) - yaw + TAU * 1.5).rem_euclid(TAU) - TAU / 2.0;
    if round.abs() > TURN * 1.9 {
        return Vec2::ZERO;
    }
    let up = way.y.atan2(way.xz().length().max(0.3));
    Vec2::new(round.clamp(-TURN, TURN), up.clamp(-TIP, TIP))
}

/// Turns heads to the farmer as they pass, or else now and then to whoever is standing near.
///
/// Runs over the clips, which set every bone again each frame.
pub(crate) fn gaze(
    time: Res<Time>,
    farmers: Query<&Transform, (With<Player>, Without<Villager>)>,
    villagers: Query<(&Villager, &Transform)>,
    parents: Query<&ChildOf>,
    mut rigs: Query<&mut Stance, (With<AnimationPlayer>, With<AnimationGraphHandle>)>,
    mut bones: Query<&mut Transform, (Without<Player>, Without<Villager>)>,
) {
    let eyes = |pose: &Transform| pose.translation + Vec3::Y * 1.6 * pose.scale.y;
    let farmer = farmers.single().ok().map(eyes);
    let folk: Vec<_> = villagers
        .iter()
        .map(|(villager, pose)| (villager.who, eyes(pose)))
        .collect();
    for mut stance in &mut rigs {
        let Ok((villager, pose)) = villagers.get(stance.villager) else {
            continue;
        };
        let me = eyes(pose);
        let near = |spot: &Vec3, reach: f32| spot.xz().distance_squared(me.xz()) < reach * reach;
        let sociable = (time.elapsed_secs() * 0.45 + villager.who as f32 * 2.4).sin() > 0.1;
        let seen = farmer.filter(|spot| near(spot, WATCH)).or_else(|| {
            folk.iter()
                .filter(|(who, spot)| sociable && *who != villager.who && near(spot, GLANCE))
                .map(|(_, spot)| *spot)
                .min_by(|a, b| a.distance_squared(me).total_cmp(&b.distance_squared(me)))
        });
        let facing = pose.rotation * Vec3::Z;
        let wanted = seen.map_or(Vec2::ZERO, |spot| {
            glance(facing.x.atan2(facing.z), spot - me)
        });
        let eased = 1.0 - (-6.0 * time.delta_secs()).exp();
        let gaze = stance.gaze.lerp(wanted, eased);
        if gaze.length_squared() < 1e-5 {
            if stance.gaze != Vec2::ZERO {
                stance.gaze = Vec2::ZERO;
            }
            continue;
        }
        stance.gaze = gaze;
        for (bone, share) in [(stance.neck, NECK), (stance.head, 1.0 - NECK)] {
            // The turn is about the way they stand, whatever their back is doing.
            let under = parents
                .iter_ancestors(bone)
                .take_while(|up| *up != stance.villager)
                .filter_map(|up| bones.get(up).ok())
                .fold(Quat::IDENTITY, |turn, up| up.rotation * turn);
            let turn =
                Quat::from_rotation_y(gaze.x * share) * Quat::from_rotation_x(-gaze.y * share);
            if let Ok(mut bone) = bones.get_mut(bone) {
                bone.rotation = (under.inverse() * turn * under * bone.rotation).normalize();
            }
        }
    }
}

/// Leaves whoever is far from the farmer standing as they are. Every bone that moves is worked out
/// again each frame, in view or not, and without a graph none of them are.
pub(crate) fn doze(
    mut commands: Commands,
    farmers: Query<&Transform, (With<Player>, Without<Villager>)>,
    villagers: Query<&Transform, With<Villager>>,
    rigs: Query<(Entity, &Stance, Has<AnimationGraphHandle>), With<AnimationPlayer>>,
) {
    let Ok(farmer) = farmers.single() else {
        return;
    };
    for (rig, stance, awake) in &rigs {
        let Ok(pose) = villagers.get(stance.villager) else {
            continue;
        };
        let away = pose.translation.xz().distance(farmer.translation.xz());
        if awake && away > AFAR {
            commands.entity(rig).remove::<AnimationGraphHandle>();
        } else if !awake && away < NEARBY {
            commands
                .entity(rig)
                .insert(AnimationGraphHandle(stance.graph.clone()));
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

/// Has a villager wave and turn to the farmer as they come near, and tell them something.
pub(crate) fn greet(
    time: Res<Time>,
    farm: Option<Res<crate::farm::Farm>>,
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
        } else if villager.visiting {
            let fire = crate::world::campfire_at() - transform.translation.xz();
            fire.x.atan2(fire.y)
        } else if transform.translation.xz().distance(villager.home) < 0.1 {
            villager.face.to_radians()
        } else {
            continue;
        };
        let turn = Quat::from_rotation_y(yaw);
        if transform.rotation.angle_between(turn) > 0.002 {
            transform.rotation = transform
                .rotation
                .slerp(turn, (time.delta_secs() * 5.0).min(1.0));
        }
        if near < NOTICE && !villager.hailed {
            villager.hailed = true;
            villager.cues = vec![WAVE];
        } else if near > WATCH {
            villager.hailed = false;
        }
        if near < GREET && !villager.greeted {
            villager.greeted = true;
            villager.fidgets += 1;
            let mine: Vec<_> = CHATTY
                .into_iter()
                .filter(|chatty| look.moves().iter().any(|own| own == chatty))
                .collect();
            villager.cues.push(TALK);
            let next = villager.pick(&mine);
            villager.cues.extend(next);
            let asked = farm
                .as_ref()
                .and_then(|farm| farm.asks(&look.id, villager.visiting));
            let lines = if villager.joined {
                &look.blaze
            } else {
                &look.lines
            };
            let line = asked.unwrap_or_else(|| {
                villager.line += 1;
                lines[(villager.line - 1) % lines.len()].clone()
            });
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
    fn a_player_who_changes_clubs_changes_shirts_and_keeps_their_number_and_boots() {
        let mut look = CAST.players["striker"].clone();
        look.parts = vec!["hair.buzz".into()];
        look.colors = HashMap::from([("shoes".into(), "#123456".into())]);
        for (club, number, shirt) in [
            ("harbour", "9", "top.clubhoops"),
            ("blaze", "9", "top.clubchevron"),
            ("blaze", "1", "top.keeper"),
        ] {
            let mut player = look.clone();
            player.club = Some(club.into());
            player.number = number.into();
            player.kitted(&CAST.clubs);
            assert!(player.wears(shirt), "{club} {number}");
            assert!(player.wears("hair.buzz") && player.wears("shoes.cleats"));
            let tops = player.parts.iter().filter(|part| part.starts_with("top."));
            assert_eq!(tops.count(), 1);
            assert_eq!(player.wears(&format!("number.{number}")), number != "1");
            assert_eq!(player.colors["shoes"], "#123456");
        }
    }

    #[test]
    fn every_club_has_a_shirt_of_its_own_and_players_with_numbers_of_their_own() {
        let shirts: std::collections::HashSet<_> =
            CAST.clubs.values().map(|club| &club.parts[0]).collect();
        assert_eq!(shirts.len(), CAST.clubs.len());
        let players = || CAST.villagers.iter().filter(|look| look.club.is_some());
        assert!(players().count() >= 10);
        let worn: std::collections::HashSet<_> =
            players().map(|look| (&look.club, &look.number)).collect();
        assert_eq!(worn.len(), players().count());
    }

    #[test]
    fn the_wardrobe_holds_every_part_colour_and_clip_the_cast_asks_for() {
        let wardrobe = glb("assets/farm/people/villagers.glb");
        let (nodes, materials) = (names(&wardrobe, "nodes"), names(&wardrobe, "materials"));
        let stances = glb("assets/farm/people/stances.glb");
        let (bones, clips) = (names(&stances, "nodes"), names(&stances, "animations"));
        assert!(
            [WAVE, TALK, EASY]
                .iter()
                .all(|move_| clips.iter().any(|clip| clip == move_))
        );
        let known = |clip: &String| assert!(clips.contains(clip), "no clip {clip}");
        for build in CAST.builds.values() {
            assert!(!build.moves.is_empty());
            build.moves.iter().chain([&build.walk]).for_each(known);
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
            look.moves.iter().for_each(known);
            holds(look, &nodes, &materials);
        }
    }

    #[test]
    fn heads_turn_to_what_passes_but_never_right_round() {
        let ahead = Vec3::new(0.0, 0.0, 3.0);
        assert!(glance(0.0, ahead).length() < 1e-5);
        // To the left of someone facing south is east, across the seam in the angles too.
        assert!(glance(0.0, Vec3::new(3.0, 0.0, 3.0)).x > 0.7);
        assert!(glance(3.0, Vec3::new(-0.3, 0.0, -3.0)).x.abs() < 0.4);
        assert_eq!(glance(0.0, Vec3::new(3.0, 0.0, 0.0)).x, TURN);
        assert_eq!(glance(0.0, -ahead), Vec2::ZERO);
        assert!(glance(0.0, Vec3::new(0.0, 0.5, 1.0)).y > 0.0);
    }

    #[test]
    fn a_head_ends_up_facing_the_farmer_however_the_back_is_bent() {
        let mut app = App::new();
        app.init_resource::<Time>().add_systems(Update, gaze);
        let world = app.world_mut();
        let farmer = world
            .spawn((Player::default(), Transform::from_xyz(2.0, 0.0, 3.0)))
            .id();
        let body = Transform::from_rotation(Quat::from_rotation_y(0.2));
        let villager = world.spawn((Villager::new(0), body)).id();
        let bent = Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -1.5, 0.3, 0.2));
        let spine = world.spawn((bent, ChildOf(villager))).id();
        let neck = world.spawn((Transform::IDENTITY, ChildOf(spine))).id();
        // Drawn upright, looking the way the body faces.
        let upright = Transform::from_rotation(bent.rotation.inverse());
        let head = world.spawn((upright, ChildOf(neck))).id();
        let rest = AnimationNodeIndex::new(0);
        let rig = world
            .spawn((
                AnimationPlayer::default(),
                AnimationGraphHandle::default(),
                Stance {
                    villager,
                    clips: Arc::default(),
                    graph: Handle::default(),
                    rest,
                    doing: None,
                    neck,
                    head,
                    gaze: Vec2::ZERO,
                },
            ))
            .id();
        for _ in 0..200 {
            // The clip that plays sets them again each frame.
            world_pose(&mut app, neck, Transform::IDENTITY);
            world_pose(&mut app, head, upright);
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(16));
            app.update();
        }
        let world = app.world();
        let turn = |bone| world.get::<Transform>(bone).unwrap().rotation;
        let looks = body.rotation * bent.rotation * turn(neck) * turn(head) * Vec3::Z;
        let toward = world.get::<Transform>(farmer).unwrap().translation;
        assert!(looks.xz().angle_to(toward.xz()).abs() < 0.05, "{looks}");
        assert!(world.get::<Stance>(rig).unwrap().gaze.x > 0.3);
    }

    #[test]
    fn a_villager_far_from_the_farmer_holds_still_until_they_come_back() {
        let mut app = App::new();
        app.add_systems(Update, doze);
        let world = app.world_mut();
        let farmer = world.spawn((Player::default(), Transform::IDENTITY)).id();
        let villager = world.spawn((Villager::new(0), Transform::IDENTITY)).id();
        let nobody = Entity::PLACEHOLDER;
        let rig = world
            .spawn((
                AnimationPlayer::default(),
                AnimationGraphHandle::default(),
                Stance {
                    villager,
                    clips: Arc::default(),
                    graph: Handle::default(),
                    rest: AnimationNodeIndex::new(0),
                    doing: None,
                    neck: nobody,
                    head: nobody,
                    gaze: Vec2::ZERO,
                },
            ))
            .id();
        for (away, moves) in [
            (0.0, true),
            (34.0, true),
            (40.0, false),
            (34.0, false),
            (10.0, true),
        ] {
            world_pose(&mut app, farmer, Transform::from_xyz(away, 0.0, 0.0));
            app.update();
            let awake = app.world().get::<AnimationGraphHandle>(rig).is_some();
            assert_eq!(awake, moves, "{away} m away");
        }
    }

    fn world_pose(app: &mut App, bone: Entity, pose: Transform) {
        *app.world_mut().get_mut::<Transform>(bone).unwrap() = pose;
    }

    #[test]
    fn everyone_has_something_of_their_own_to_do_with_their_hands() {
        for (who, look) in CAST.villagers.iter().enumerate() {
            let villager = Villager::new(who);
            assert!(villager.fidget > 0.0 && (0.9..=1.1).contains(&villager.tempo()));
            assert!(!look.moves().is_empty(), "{} only stands", look.name);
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
        for club in std::iter::once(BLAZE).chain(crate::football::RIVALS) {
            for id in &CAST.clubs[club].squad {
                // Any number may have to be worn, where two bring the same one.
                for number in 2..=11 {
                    let keeps = keeps_goal(id);
                    let number = if keeps { 1 } else { number };
                    let dressed = Costume::footballer(id, club, &number.to_string());
                    holds(&dressed.0, &nodes, &materials);
                }
            }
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
        let who = Villager::new(0);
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
