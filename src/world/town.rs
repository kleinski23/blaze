//! The two streets south of the fields. All fronts face positive Z.
//!
//! The layout is data: `assets/farm/town.json`, which the workspace's World Editor edits. It is
//! read once, from the copy built into the game, or from the editor's draft when the page asks
//! for `?town=draft` (a desktop run reads the file named by `ORCHARD_TOWN`).
use std::sync::LazyLock;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

const EMBEDDED: &str = include_str!("../../assets/farm/town.json");

#[derive(Debug)]
pub(crate) struct Building {
    pub(crate) model: String,
    pub(crate) at: Vec2,
    pub(crate) half_width: f32,
    entry: f32,
    /// Where its sign's text was saved before the building became a yard piece.
    pub(crate) sign: String,
}

impl Building {
    pub(crate) fn doorstep(&self) -> Vec2 {
        self.at + Vec2::new(self.entry, 2.1)
    }
}

/// A model standing anywhere in the town: a shop front, decoration, boat, tree.
#[derive(Debug)]
struct Object {
    model: String,
    at: Vec2,
    rot: f32,
    scale: f32,
    /// Radius in metres that stops a walker; 0 lets them walk through.
    solid: f32,
    /// Height of its base above the ground, in metres.
    lift: f32,
}

#[derive(Debug)]
struct Town {
    fountain: Vec2,
    fountain_sign: String,
    buildings: Vec<Building>,
    objects: Vec<Object>,
    trees: Vec<(f32, f32, f32, f32, usize)>,
    paths: Vec<Vec<(f32, f32)>>,
    lanterns: Vec<(f32, f32)>,
    structures: Structures,
}

/// What a farm takes over from the town as pieces of its own. A farm set out from an edited
/// town keeps this in its save, so a later edit changes only what differs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Layout {
    pub(crate) buildings: Vec<Lot>,
    pub(crate) trees: Vec<(f32, f32, f32, f32, usize)>,
    pub(crate) lanterns: Vec<(f32, f32)>,
}

// The numbers are read from JSON, which has no NaN.
impl Eq for Layout {}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Lot {
    pub(crate) model: String,
    pub(crate) at: (f32, f32),
    half_width: f32,
    pub(crate) sign: String,
}

impl From<&Town> for Layout {
    fn from(town: &Town) -> Self {
        let lot = |b: &Building| Lot {
            model: b.model.clone(),
            at: b.at.into(),
            half_width: b.half_width,
            sign: b.sign.clone(),
        };
        Self {
            buildings: town.buildings.iter().map(lot).collect(),
            trees: town.trees.clone(),
            lanterns: town.lanterns.clone(),
        }
    }
}

impl Layout {
    pub(crate) fn tree_clear(&self, at: Vec2) -> bool {
        self.buildings.iter().all(|b| {
            let delta = at - Vec2::from(b.at);
            let outside = delta.abs() - Vec2::new(b.half_width, 1.85);
            outside.max(Vec2::ZERO).length_squared() >= 2.5 * 2.5
                && crown_clear(delta, b.half_width)
        })
    }
}

/// The farm's own buildings: where each stands, and the turn of the water tower.
#[derive(Debug, Clone, Deserialize)]
struct Structures {
    #[serde(default = "default_farmhouse")]
    farmhouse: [f32; 2],
    #[serde(default = "default_stand")]
    stand: [f32; 2],
    #[serde(default = "default_tower")]
    tower: [f32; 2],
    #[serde(default = "default_coop")]
    coop: [f32; 2],
    #[serde(default = "default_lighthouse")]
    lighthouse: [f32; 2],
    #[serde(default = "default_campfire")]
    campfire: [f32; 2],
    #[serde(default = "default_dock")]
    dock: [f32; 2],
    #[serde(default = "default_greenhouse")]
    greenhouse: [f32; 2],
    #[serde(default = "default_nursery")]
    nursery: [f32; 2],
    #[serde(default = "default_shed")]
    shed: [f32; 2],
    #[serde(default = "default_terrace")]
    terrace: [f32; 2],
    #[serde(default = "default_turn")]
    tower_turn: f32,
}

fn default_greenhouse() -> [f32; 2] {
    [-11.4, -2.4]
}
fn default_nursery() -> [f32; 2] {
    [-17.4, -7.4]
}
fn default_shed() -> [f32; 2] {
    [-10.4, -9.8]
}
fn default_terrace() -> [f32; 2] {
    [-21.2, 1.4]
}

fn default_lighthouse() -> [f32; 2] {
    [-10.0, -25.0]
}
fn default_campfire() -> [f32; 2] {
    [-4.8, -5.7]
}
fn default_dock() -> [f32; 2] {
    [6.9, -25.0]
}

fn default_farmhouse() -> [f32; 2] {
    [-4.8, -11.2]
}
fn default_stand() -> [f32; 2] {
    [2.4, -5.4]
}
fn default_tower() -> [f32; 2] {
    [-7.4, -15.2]
}
fn default_coop() -> [f32; 2] {
    [-10.95, -15.2]
}
fn default_turn() -> f32 {
    -0.25
}

impl Default for Structures {
    fn default() -> Self {
        Self {
            farmhouse: default_farmhouse(),
            stand: default_stand(),
            tower: default_tower(),
            coop: default_coop(),
            lighthouse: default_lighthouse(),
            campfire: default_campfire(),
            dock: default_dock(),
            greenhouse: default_greenhouse(),
            nursery: default_nursery(),
            shed: default_shed(),
            terrace: default_terrace(),
            tower_turn: default_turn(),
        }
    }
}

#[derive(Deserialize)]
struct File {
    version: u32,
    fountain: Placed,
    buildings: Vec<Placed>,
    #[serde(default)]
    objects: Vec<Placed>,
    /// x, z, size, turn and which of the two kinds.
    #[serde(default)]
    trees: Vec<(f32, f32, f32, f32, usize)>,
    /// Dirt paths as lists of points; each leg joins neighbouring hexes.
    #[serde(default)]
    paths: Vec<Vec<(f32, f32)>>,
    #[serde(default)]
    lanterns: Vec<(f32, f32)>,
    #[serde(default)]
    structures: Structures,
}

#[derive(Deserialize)]
struct Placed {
    model: String,
    at: [f32; 2],
    #[serde(default)]
    half_width: f32,
    #[serde(default)]
    entry: f32,
    #[serde(default)]
    sign: String,
    #[serde(default)]
    rot: f32,
    #[serde(default = "one")]
    scale: f32,
    #[serde(default)]
    solid: f32,
    #[serde(default)]
    y: f32,
}

/// How far past the bank the dock's walkway stands.
const DOCK_OUT: f32 = 1.8;

fn one() -> f32 {
    1.0
}

fn parse(text: &str) -> Result<Town, String> {
    let file: File = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if file.version != 1 {
        return Err("version must be 1".into());
    }
    let buildings = file
        .buildings
        .into_iter()
        .enumerate()
        .map(|(i, b)| {
            if b.half_width <= 0.0 || b.entry.abs() >= b.half_width {
                return Err(format!(
                    "buildings[{i}]: the door must lie inside the frontage"
                ));
            }
            let sign = if b.sign.is_empty() {
                format!("town/{}/{}/{}", b.model, b.at[0], b.at[1])
            } else {
                b.sign
            };
            Ok(Building {
                model: b.model,
                at: Vec2::from(b.at),
                half_width: b.half_width,
                entry: b.entry,
                sign,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(i) = file.paths.iter().position(|path| path.len() < 2) {
        return Err(format!("paths[{i}]: a path needs two points"));
    }
    // The pier always stands at the water's edge: a town saved before the shore moved
    // would leave it, and the boats with it, inland.
    let mut structures = file.structures;
    let mut paths = file.paths;
    let [was, z] = structures.dock;
    let shore = ((crate::farm::bank(z) + DOCK_OUT) * 10.0).round() / 10.0;
    if (shore - was).abs() > 0.5 {
        structures.dock[0] = shore;
        // The way to it follows.
        for path in &mut paths {
            if let Some(&(x, y)) = path.last()
                && (y - z).abs() < 0.6
                && (was - 4.0..was).contains(&x)
            {
                path.push((x + shore - was, z));
            }
        }
    }
    Ok(Town {
        trees: file.trees,
        paths,
        lanterns: file.lanterns,
        structures,
        fountain: Vec2::from(file.fountain.at),
        fountain_sign: if file.fountain.sign.is_empty() {
            "town/fountain".into()
        } else {
            file.fountain.sign
        },
        buildings,
        objects: file
            .objects
            .into_iter()
            .map(|o| Object {
                model: o.model,
                at: Vec2::from(o.at),
                rot: o.rot,
                scale: o.scale,
                solid: o.solid,
                lift: o.y,
            })
            .collect(),
    })
}

#[cfg(target_arch = "wasm32")]
fn draft() -> Option<String> {
    let window = web_sys::window()?;
    let search = window.location().search().ok()?;
    let asked = search
        .trim_start_matches('?')
        .split('&')
        .any(|part| part == "town=draft");
    let storage = window.local_storage().ok()??;
    // The in-game Town editor leaves its town live, so a plain visit shows it too.
    if !asked && storage.get_item("orchard-town-live").ok()?.as_deref() != Some("1") {
        return None;
    }
    window
        .local_storage()
        .ok()??
        .get_item("orchard-town-draft")
        .ok()?
}

#[cfg(not(target_arch = "wasm32"))]
fn draft() -> Option<String> {
    std::fs::read_to_string(std::env::var_os("ORCHARD_TOWN")?).ok()
}

static TOWN: LazyLock<Town> = LazyLock::new(|| {
    if let Some(text) = draft() {
        match parse(&text) {
            Ok(town) => return town,
            Err(error) => warn!("Not using the town draft: {error}"),
        }
    }
    parse(EMBEDDED).expect("assets/farm/town.json is not a valid town")
});

static LAYOUT: LazyLock<Layout> = LazyLock::new(|| Layout::from(&*TOWN));
static BUILT_IN: LazyLock<Layout> = LazyLock::new(|| {
    Layout::from(&parse(EMBEDDED).expect("assets/farm/town.json is not a valid town"))
});

/// The town being played, as a farm takes it over.
pub(crate) fn layout() -> &'static Layout {
    &LAYOUT
}

pub(crate) fn built_in() -> &'static Layout {
    &BUILT_IN
}

pub(crate) fn fountain() -> Vec2 {
    TOWN.fountain
}

/// The trees about the town as first planted: x, z, size, turn, kind.
pub(crate) fn trees() -> &'static [(f32, f32, f32, f32, usize)] {
    &TOWN.trees
}

/// The fixed dirt paths.
pub(crate) fn paths() -> &'static [Vec<(f32, f32)>] {
    &TOWN.paths
}

/// Lantern posts, set just off the paths.
pub(crate) fn lanterns() -> &'static [(f32, f32)] {
    &TOWN.lanterns
}

/// Where placed objects stop a walker: centre and radius.
pub(crate) fn blockers() -> impl Iterator<Item = (Vec2, f32)> {
    TOWN.objects
        .iter()
        .filter(|o| o.solid > 0.0)
        .map(|o| (o.at, o.solid))
}

/// Where one of the farm's own buildings stands: farmhouse, stand, tower or coop.
pub(crate) fn structure(name: &str) -> Vec2 {
    let s = &TOWN.structures;
    Vec2::from(match name {
        "farmhouse" => s.farmhouse,
        "stand" => s.stand,
        "tower" => s.tower,
        "coop" => s.coop,
        "lighthouse" => s.lighthouse,
        "campfire" => s.campfire,
        "dock" => s.dock,
        "greenhouse" => s.greenhouse,
        "nursery" => s.nursery,
        "shed" => s.shed,
        "terrace" => s.terrace,
        _ => panic!("no farm structure called {name}"),
    })
}

pub(crate) fn tower_turn() -> f32 {
    TOWN.structures.tower_turn
}

pub(crate) fn buildings() -> &'static [Building] {
    &TOWN.buildings
}

pub(crate) fn crown_clear(delta: Vec2, width: f32) -> bool {
    let view = (super::CAMERA_OFFSET - super::CAMERA_TARGET)
        .xz()
        .normalize();
    let depth = delta.dot(view);
    !(0.0..9.0).contains(&depth) || delta.perp_dot(view).abs() > width + 1.5
}

/// Something of the town that stays where the Town editor puts it: what a pointer picks out.
pub(crate) struct Place {
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(crate) name: String,
    pub(crate) at: Vec2,
    pub(crate) half: Vec2,
    pub(crate) height: f32,
    /// Its entry in the town file, for the ones build mode can move itself.
    pub(crate) key: Option<&'static str>,
}

/// The placed objects, fountain and the farm's own fixed structures.
pub(crate) fn places() -> Vec<Place> {
    let place = |name: &str, at: Vec2, half: Vec2, height: f32| {
        let mut name = name.rsplit('/').next().unwrap_or(name).replace('-', " ");
        if let Some(first) = name.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        Place {
            name,
            at,
            half,
            height,
            key: None,
        }
    };
    let mut all: Vec<Place> = TOWN
        .objects
        .iter()
        .map(|o| {
            let half = o.solid.max(0.6) * o.scale;
            place(&o.model, o.at, Vec2::splat(half), 2.0)
        })
        .collect();
    all.push(Place {
        key: Some("fountain"),
        ..place("fountain", TOWN.fountain, Vec2::splat(1.3), 2.0)
    });
    for (key, name, half, height) in [
        ("farmhouse", "farmhouse", Vec2::new(2.2, 1.9), 3.5),
        ("stand", "farm stand", Vec2::new(1.3, 1.0), 2.5),
        ("tower", "water tower", Vec2::splat(1.1), 4.5),
        ("coop", "chicken coop", Vec2::new(1.6, 1.3), 2.0),
        ("lighthouse", "lighthouse", Vec2::splat(1.4), 6.0),
        ("campfire", "campfire", Vec2::splat(0.9), 1.0),
        // The pier and the boats berthed along it move as one.
        ("dock", "dock and boats", Vec2::new(5.0, 4.0), 1.5),
    ] {
        all.push(Place {
            key: Some(key),
            ..place(name, structure(key), half, height)
        });
    }
    all
}

/// The town file `base` with `key` stood at `at`.
pub(crate) fn moved(base: &str, key: &str, at: Vec2) -> Option<String> {
    let mut town: serde_json::Value = serde_json::from_str(base).ok()?;
    let tenth = |v: f32| (f64::from(v) * 10.0).round() / 10.0;
    let spot = serde_json::json!([tenth(at.x), tenth(at.y)]);
    if key == "fountain" {
        town.get_mut("fountain")?["at"] = spot;
    } else {
        let structures = town.as_object_mut()?.entry("structures");
        structures.or_insert_with(|| serde_json::json!({}))[key] = spot;
    }
    Some(town.to_string())
}

/// Saves the town with `key` stood at `at` and loads the game again, which builds its
/// walls, doors and lights about the new spot.
#[cfg(target_arch = "wasm32")]
pub(crate) fn relocate(key: &str, at: Vec2) -> Option<()> {
    let window = web_sys::window()?;
    let storage = window.local_storage().ok()??;
    let town = moved(&draft().unwrap_or_else(|| EMBEDDED.to_owned()), key, at)?;
    storage.set_item("orchard-town-draft", &town).ok()?;
    storage.set_item("orchard-town-live", "1").ok()?;
    // Straight back into the yard, without signing in again.
    if let Ok(Some(session)) = window.session_storage() {
        let _ = session.set_item("orchard-resume", "1");
    }
    window.location().reload().ok()
}

#[test]
fn an_inland_dock_is_carried_back_to_the_shore() {
    let old = moved(EMBEDDED, "dock", Vec2::new(6.9, -25.0)).unwrap();
    let dock = parse(&old).unwrap().structures.dock;
    assert_eq!(dock, parse(EMBEDDED).unwrap().structures.dock);
    assert!(dock[0] > crate::farm::bank(dock[1]));
}

#[test]
fn a_moved_structure_is_written_into_the_town() {
    let town = parse(&moved(EMBEDDED, "tower", Vec2::new(-6.04, -9.0)).unwrap()).unwrap();
    assert_eq!(town.structures.tower, [-6.0, -9.0]);
    assert_eq!(town.structures.farmhouse, default_farmhouse());
    let town = parse(&moved(EMBEDDED, "fountain", Vec2::new(1.0, 2.0)).unwrap()).unwrap();
    assert_eq!(town.fountain, Vec2::new(1.0, 2.0));
}

pub(crate) fn tree_clear(at: Vec2) -> bool {
    layout().tree_clear(at)
}

pub(super) fn spawn(commands: &mut Commands, assets: &AssetServer) {
    // The buildings stand as yard pieces, so build mode can move them.
    let fountain = crate::visual::scene(
        commands,
        assets,
        "farm/town/fountain.glb#Scene0".to_owned(),
        Transform::from_xyz(TOWN.fountain.x, 0., TOWN.fountain.y),
        None,
    );
    commands.entity(fountain).insert(crate::weld::Weld);
    crate::farm::signs::fixed(commands, fountain, "fountain", TOWN.fountain_sign.clone());
    for object in &TOWN.objects {
        crate::visual::scene(
            commands,
            assets,
            format!("farm/{}.glb#Scene0", object.model),
            Transform {
                translation: Vec3::new(object.at.x, object.lift, object.at.y),
                rotation: Quat::from_rotation_y(object.rot.to_radians()),
                scale: Vec3::splat(object.scale),
            },
            None,
        );
    }
}

/// Whether `at` is street, square or under a building.
pub(crate) fn footprint(at: Vec2) -> bool {
    wear(at) > 0.0
        || crate::football::court::gap(at) < 0.05
        || buildings().iter().any(|b| {
            let delta = (at - b.at).abs();
            delta.x < b.half_width + 0.32 && delta.y < 2.0
        })
}

pub(super) fn wear(at: Vec2) -> f32 {
    let plaza = at.distance(fountain()) - 2.36;
    let edge = buildings().iter().fold(plaza, |gap, building| {
        let delta = at - building.doorstep();
        gap.min(Vec2::new(delta.x, delta.y - delta.y.clamp(-0.75, 0.9)).length() - 0.48)
    });
    (0.5 - edge / 0.18).clamp(0., 1.)
}

#[test]
fn town_exteriors_have_models_and_entries_inside_their_frontage() {
    for building in buildings() {
        let name = &building.model;
        let path = format!("assets/farm/town/{name}.glb");
        assert!(std::path::Path::new(&path).is_file(), "Missing {path}");
        assert!(building.entry.abs() < building.half_width, "{name}");
    }
}

#[test]
fn museum_has_a_wider_frontage_and_a_clear_side_lane() {
    let museum = buildings().iter().find(|b| b.model == "museum").unwrap();
    let cottage = buildings()
        .iter()
        .find(|b| b.model == "cottage" && b.at.y == museum.at.y)
        .unwrap();
    assert!((museum.half_width / cottage.half_width - 1.5).abs() < 0.05);
    assert!(cottage.at.x - museum.at.x - cottage.half_width - museum.half_width > 1.0);
}

#[test]
fn the_built_in_town_parses_and_matches_the_original_layout() {
    let town = parse(EMBEDDED).unwrap();
    assert_eq!(town.buildings.len(), 18);
    assert_eq!(town.fountain, Vec2::new(-9.5, 36.0));
    let bakery = town.buildings.iter().find(|b| b.model == "bakery").unwrap();
    assert_eq!(
        (bakery.at, bakery.half_width),
        (Vec2::new(-14.0, 40.0), 1.95)
    );
    assert_eq!(
        bakery.sign, "town/bakery/-14/40",
        "saved sign text still finds its sign"
    );
}

#[test]
fn a_town_with_a_door_outside_its_frontage_is_refused() {
    let bad = EMBEDDED.replace("\"entry\": -0.58", "\"entry\": -3");
    assert!(parse(&bad).unwrap_err().contains("door"));
}

#[test]
fn objects_and_unknown_fields_are_read() {
    let text = EMBEDDED.replace(
        "\"objects\": []",
        "\"lamp\": 1, \"objects\": [{\"model\": \"yard/lamp-post\", \"at\": [1, 2], \"rot\": 90}]",
    );
    let town = parse(&text).unwrap();
    assert_eq!(
        (town.objects[0].at, town.objects[0].scale),
        (Vec2::new(1.0, 2.0), 1.0)
    );
}

#[test]
fn the_built_in_town_carries_its_trees_paths_and_lanterns() {
    let town = parse(EMBEDDED).unwrap();
    assert_eq!(
        (town.trees.len(), town.paths.len(), town.lanterns.len()),
        (36, 27, 28)
    );
    assert!(town.paths.iter().all(|path| path.len() >= 2));
}

#[test]
fn a_path_needs_two_points() {
    let bad = EMBEDDED.replace("\"paths\": [", "\"paths\": [[[0, 0]],");
    assert!(parse(&bad).unwrap_err().contains("paths[0]"));
}

#[test]
fn an_object_with_a_radius_blocks_walkers() {
    let text = EMBEDDED.replace(
        "\"objects\": []",
        "\"objects\": [{\"model\": \"upgrades/shop-bloom\", \"at\": [4, 36], \"solid\": 1.5}, {\"model\": \"sailboat\", \"at\": [9, 9]}]",
    );
    let town = parse(&text).unwrap();
    let blocking: Vec<_> = town
        .objects
        .iter()
        .filter(|o| o.solid > 0.0)
        .map(|o| (o.at, o.solid))
        .collect();
    assert_eq!(blocking, [(Vec2::new(4.0, 36.0), 1.5)]);
}

#[test]
fn the_farm_structures_come_from_the_file_with_the_old_places_as_defaults() {
    let town = parse(EMBEDDED).unwrap();
    assert_eq!(town.structures.farmhouse, [-4.8, -11.2]);
    assert_eq!(town.structures.tower_turn, -0.25);
    let moved = EMBEDDED.replace("\"farmhouse\": [-4.8, -11.2]", "\"farmhouse\": [-6, -9]");
    assert_eq!(parse(&moved).unwrap().structures.farmhouse, [-6.0, -9.0]);
    let bare = EMBEDDED.replace(
        "\"structures\": {\"farmhouse\": [-4.8, -11.2], \"stand\": [2.4, -5.4], \"tower\": [-24.6, 13.5], \"coop\": [-10.95, -15.2], \"lighthouse\": [-10, -25], \"campfire\": [-4.8, -5.7], \"dock\": [6.9, -25], \"tower_turn\": -0.25},",
        "",
    );
    assert_eq!(parse(&bare).unwrap().structures.coop, [-10.95, -15.2]);
}
