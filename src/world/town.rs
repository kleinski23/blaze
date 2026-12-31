//! The two streets south of the fields. All fronts face positive Z.
//!
//! The layout is data: `assets/farm/town.json`, which the workspace's World Editor edits. It is
//! read once, from the copy built into the game, or from the editor's draft when the page asks
//! for `?town=draft` (a desktop run reads its own file, or the one named by `ORCHARD_TOWN`).
use std::sync::LazyLock;

use bevy::{platform::collections::HashMap, prelude::*};
use serde::{Deserialize, Serialize};

use super::relief::Land;
use crate::farm::{Painted, Tile, road};

#[cfg(not(test))]
const EMBEDDED: &str = include_str!("../../assets/farm/town.json");
/// Tests measure the original valley, so publishing a new town leaves their figures alone.
#[cfg(test)]
const EMBEDDED: &str = include_str!("../../scripts/original-town.json");

#[derive(Debug)]
pub(crate) struct Building {
    pub(crate) model: String,
    pub(crate) at: Vec2,
    pub(crate) half_width: f32,
    entry: f32,
    /// Quarter turns from facing south.
    turn: u8,
    /// Where its sign's text was saved before the building became a yard piece.
    pub(crate) sign: String,
}

impl Building {
    pub(crate) fn doorstep(&self) -> Vec2 {
        self.at + turned(Vec2::new(self.entry, 2.1), self.turn)
    }

    /// `at` as seen from the middle of the building, its front along +y.
    fn local(&self, at: Vec2) -> Vec2 {
        turned(at - self.at, 4 - self.turn)
    }
}

/// `v` on the ground turned by quarter turns, the way a model's own turn carries it.
fn turned(v: Vec2, quarters: u8) -> Vec2 {
    match quarters % 4 {
        0 => v,
        1 => Vec2::new(v.y, -v.x),
        2 => -v,
        _ => Vec2::new(-v.y, v.x),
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
    /// The paths with a surface of their own.
    laid: Painted,
    lanterns: Vec<(f32, f32)>,
    structures: Structures,
    land: Land,
    people: HashMap<String, [f32; 3]>,
    fields: Option<Vec<PlantingArea>>,
    activity: super::activity::Activity,
}

/// What a farm takes over from the town as pieces of its own. A farm set out from an edited
/// town keeps this in its save, so a later edit changes only what differs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Layout {
    pub(crate) buildings: Vec<Lot>,
    pub(crate) trees: Vec<(f32, f32, f32, f32, usize)>,
    pub(crate) lanterns: Vec<(f32, f32)>,
    #[serde(default = "built_in_structures")]
    pub(crate) structures: Structures,
}

/// A save from before the farm's buildings were kept with it had them on their first places.
fn built_in_structures() -> Structures {
    built_in().structures.clone()
}

// The numbers are read from JSON, which has no NaN.
impl Eq for Layout {}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Lot {
    pub(crate) model: String,
    pub(crate) at: (f32, f32),
    half_width: f32,
    #[serde(default, skip_serializing_if = "south")]
    pub(crate) turn: u8,
    pub(crate) sign: String,
}

fn south(turn: &u8) -> bool {
    *turn == 0
}

impl From<&Town> for Layout {
    fn from(town: &Town) -> Self {
        let lot = |b: &Building| Lot {
            model: b.model.clone(),
            at: b.at.into(),
            half_width: b.half_width,
            turn: b.turn,
            sign: b.sign.clone(),
        };
        Self {
            buildings: town.buildings.iter().map(lot).collect(),
            trees: town.trees.clone(),
            lanterns: town.lanterns.clone(),
            structures: town.structures.clone(),
        }
    }
}

impl Layout {
    pub(crate) fn tree_clear(&self, at: Vec2) -> bool {
        self.buildings.iter().all(|b| {
            let delta = at - Vec2::from(b.at);
            let outside = turned(delta, 4 - b.turn).abs() - Vec2::new(b.half_width, 1.85);
            outside.max(Vec2::ZERO).length_squared() >= 2.5 * 2.5
                && crown_clear(delta, b.half_width)
        })
    }
}

/// The farm's own buildings: where each stands, and the turn of the water tower.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub(crate) struct Structures {
    #[serde(default = "default_farmhouse")]
    pub(crate) farmhouse: [f32; 2],
    #[serde(default = "default_stand")]
    stand: [f32; 2],
    #[serde(default = "default_tower")]
    tower: [f32; 2],
    #[serde(default = "default_coop")]
    coop: [f32; 2],
    #[serde(default = "default_lighthouse")]
    lighthouse: [f32; 2],
    #[serde(default = "default_campfire")]
    pub(crate) campfire: [f32; 2],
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
    #[serde(default = "default_lounge")]
    lounge: [f32; 2],
    #[serde(default = "default_oak")]
    oak: [f32; 2],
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

/// The paved seats by the shop.
fn default_lounge() -> [f32; 2] {
    [7.8, -7.0]
}
/// The great oak, out west past the greenhouse, where its crown hides nothing.
fn default_oak() -> [f32; 2] {
    [-15.5, 0.5]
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
            lounge: default_lounge(),
            oak: default_oak(),
            tower_turn: default_turn(),
        }
    }
}

/// Rectangular planting zones from the town editor; absent in older maps.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct PlantingArea {
    pub(crate) at: [f32; 2],
    pub(crate) width: f32,
    pub(crate) depth: f32,
}

impl PlantingArea {
    pub(crate) fn contains(&self, point: Vec2) -> bool {
        let delta = (point - Vec2::from(self.at)).abs();
        delta.x <= self.width / 2.0 && delta.y <= self.depth / 2.0
    }
}

#[derive(Deserialize)]
struct File {
    version: u32,
    #[serde(default)]
    activity: super::activity::Activity,
    fields: Option<Vec<PlantingArea>>,
    fountain: Placed,
    buildings: Vec<Placed>,
    #[serde(default)]
    objects: Vec<Placed>,
    /// x, z, size, turn and which of the two kinds.
    #[serde(default)]
    trees: Vec<(f32, f32, f32, f32, usize)>,
    #[serde(default)]
    paths: Vec<Way>,
    #[serde(default)]
    lanterns: Vec<(f32, f32)>,
    #[serde(default)]
    structures: Structures,
    /// A town from before the land could be shaped has the built-in lie of it.
    land: Option<Land>,
    /// Villagers with a spot of their own in this town, by name: x, z and which way they look.
    #[serde(default)]
    people: HashMap<String, [f32; 3]>,
}

/// A path as points at any angle: bare, it is worn and strewn with stones as the place
/// suits; or it is laid with a surface of the build menu's.
#[derive(Deserialize)]
#[serde(untagged)]
enum Way {
    Worn(Vec<(f32, f32)>),
    Laid { kind: Tile, points: Vec<(f32, f32)> },
}

fn surfaces(ways: &[Way]) -> Painted {
    let leg = |tile: Tile, leg: &[(f32, f32)]| road::Road {
        tile,
        from: road::stored(leg[0].into()),
        to: road::stored(leg[1].into()),
        sweep: 0,
    };
    Painted::with_roads(
        ways.iter()
            .filter_map(|way| match way {
                Way::Worn(_) => None,
                Way::Laid { kind, points } => Some(points.windows(2).map(|ends| leg(*kind, ends))),
            })
            .flatten()
            .filter(|road| road.from != road.to)
            .collect(),
    )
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
    if !file.activity.valid() {
        return Err("town activity has invalid times or destinations".into());
    }
    if let Some(fields) = &file.fields {
        let valid = fields.len() <= 100
            && fields.iter().all(|f| {
                f.at.iter().all(|v| v.is_finite() && v.abs() <= 400.0)
                    && f.width.is_finite()
                    && f.depth.is_finite()
                    && (1.0..=100.0).contains(&f.width)
                    && (1.0..=100.0).contains(&f.depth)
                    && f.at[0] - f.width / 2.0 >= -140.0
                    && f.at[0] + f.width / 2.0 <= 28.0
                    && f.at[1] - f.depth / 2.0 >= -46.0
                    && f.at[1] + f.depth / 2.0 <= 58.0
            })
            && fields.iter().map(|f| f.width * f.depth).sum::<f32>() <= 10000.0;
        if !valid {
            return Err("fields must contain at most 100 bounded planting areas, totalling at most 10000 square metres".into());
        }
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
                turn: (b.rot / 90.0).round().rem_euclid(4.0) as u8,
                sign,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let laid = surfaces(&file.paths);
    let mut paths: Vec<_> = file
        .paths
        .into_iter()
        .map(|way| match way {
            Way::Worn(points) | Way::Laid { points, .. } => points,
        })
        .collect();
    if let Some(i) = paths.iter().position(|path| path.len() < 2) {
        return Err(format!("paths[{i}]: a path needs two points"));
    }
    // The pier always stands at the water's edge: a town saved before the shore moved
    // would leave it, and the boats with it, inland.
    let mut structures = file.structures;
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
        fields: file.fields,
        activity: file.activity,
        trees: file.trees,
        paths,
        laid,
        lanterns: file.lanterns,
        structures,
        land: file.land.unwrap_or_else(built_in_land),
        people: file.people,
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

fn built_in_land() -> Land {
    #[derive(Deserialize)]
    struct Ground {
        land: Land,
    }
    serde_json::from_str::<Ground>(EMBEDDED)
        .expect("assets/farm/town.json has no land")
        .land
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
    std::fs::read_to_string(kept()?).ok()
}

/// The file a native game reads its town from and the Town editor writes it to.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn kept() -> Option<std::path::PathBuf> {
    let named = std::env::var_os("ORCHARD_TOWN").map(Into::into);
    // Tests are about the built-in town, not the one played on this computer.
    named.or_else(|| (!cfg!(test)).then(crate::farm::town_file).flatten())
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

/// The roads of the town that have a surface of their own.
pub(crate) fn laid() -> &'static Painted {
    &TOWN.laid
}

pub(crate) fn field_key() -> Option<String> {
    fields().map(|areas| serde_json::to_string(areas).expect("validated planting areas serialize"))
}

pub(crate) fn activity() -> &'static super::activity::Activity {
    &TOWN.activity
}

pub(crate) fn fields() -> Option<&'static [PlantingArea]> {
    TOWN.fields.as_deref()
}

pub(crate) fn land() -> &'static Land {
    &TOWN.land
}

/// Lantern posts, set just off the paths.
pub(crate) fn lanterns() -> &'static [(f32, f32)] {
    &TOWN.lanterns
}

/// Where a villager stands in this town, and the degrees they look from south: `at` unless
/// the town gives them a spot, and before the door of any building that stands on it.
pub(crate) fn home(name: &str, at: [f32; 2], face: f32) -> ([f32; 2], f32) {
    housed(&TOWN, name, at, face)
}

fn housed(town: &Town, name: &str, at: [f32; 2], face: f32) -> ([f32; 2], f32) {
    let (at, face) = match town.people.get(name) {
        Some(&[x, z, face]) => ([x, z], face),
        None => (at, face),
    };
    let over = town.buildings.iter().find(|b| {
        let delta = b.local(at.into()).abs();
        delta.x < b.half_width + 0.3 && delta.y < 2.2
    });
    over.map_or((at, face), |b| {
        let before = b.doorstep() + turned(Vec2::new(1.0, 0.5), b.turn);
        (before.into(), f32::from(b.turn) * 90.0)
    })
}

/// Where placed objects stop a walker: centre and radius.
pub(crate) fn blockers() -> impl Iterator<Item = (Vec2, f32)> {
    TOWN.objects
        .iter()
        .filter(|o| o.solid > 0.0 && super::hedges::parts(&o.model).is_empty())
        .map(|o| (o.at, o.solid))
}

/// Rotated boxwood cores. Raised pieces clear the walking plane above two metres.
pub(crate) fn hedge_blockers() -> impl Iterator<Item = (Vec2, Vec2, f32)> {
    TOWN.objects.iter().filter(|o| o.lift < 2.0).flat_map(|o| {
        let angle = -o.rot.to_radians();
        super::hedges::parts(&o.model)
            .into_iter()
            .map(move |(at, half)| {
                (
                    o.at + Vec2::from_angle(angle).rotate(at * o.scale),
                    half * o.scale,
                    angle,
                )
            })
    })
}

/// Whether the town has set something at `at`, solid or not, so that no wild tree grows into it.
pub(crate) fn planted(at: Vec2) -> bool {
    TOWN.objects.iter().any(|o| o.at.distance(at) < 1.6)
}

/// The farm's buildings that are walked up to.
pub(crate) const STRUCTURES: [&str; 9] = [
    "farmhouse",
    "stand",
    "tower",
    "coop",
    "campfire",
    "greenhouse",
    "nursery",
    "shed",
    "terrace",
];

impl Structures {
    /// Where one of the farm's own buildings stands: farmhouse, stand, tower or coop.
    pub(crate) fn spot(&self, name: &str) -> Vec2 {
        Vec2::from(match name {
            "farmhouse" => self.farmhouse,
            "stand" => self.stand,
            "tower" => self.tower,
            "coop" => self.coop,
            "lighthouse" => self.lighthouse,
            "campfire" => self.campfire,
            "dock" => self.dock,
            "greenhouse" => self.greenhouse,
            "nursery" => self.nursery,
            "shed" => self.shed,
            "terrace" => self.terrace,
            "lounge" => self.lounge,
            "oak" => self.oak,
            _ => panic!("no farm structure called {name}"),
        })
    }
}

/// Where the town being played stands it.
pub(crate) fn structure(name: &str) -> Vec2 {
    TOWN.structures.spot(name)
}

pub(crate) fn tower_turn() -> f32 {
    TOWN.structures.tower_turn
}

pub(crate) fn buildings() -> &'static [Building] {
    &TOWN.buildings
}

/// The model, place and size of everything else standing in the town.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn objects() -> impl Iterator<Item = (&'static str, Vec2, f32)> {
    TOWN.objects.iter().map(|o| (&*o.model, o.at, o.scale))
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

/// Writes the town with `key` stood at `at` into `file`, for the next start to build.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn relocate(file: &std::path::Path, key: &str, at: Vec2) -> std::io::Result<()> {
    // A town that cannot be played is not built on either.
    let base = draft().filter(|text| parse(text).is_ok());
    let town = moved(base.as_deref().unwrap_or(EMBEDDED), key, at)
        .ok_or_else(|| std::io::Error::other("the town file has no place for it"))?;
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let temporary = file.with_extension("tmp");
    std::fs::write(&temporary, town)?;
    std::fs::rename(temporary, file)
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_building_moved_in_the_native_game_is_kept_in_its_town_file() {
    let folder = std::env::temp_dir().join(format!("bevyhorde-town-test-{}", std::process::id()));
    let file = folder.join("town.json");
    relocate(&file, "tower", Vec2::new(-6.0, -9.0)).unwrap();
    let town = parse(&std::fs::read_to_string(&file).unwrap()).unwrap();
    std::fs::remove_dir_all(folder).unwrap();
    assert_eq!(town.structures.tower, [-6.0, -9.0]);
    assert_eq!(town.buildings.len(), BUILT_IN.buildings.len());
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

#[test]
fn roads_take_a_surface_and_an_old_town_keeps_its_land() {
    let mut old: serde_json::Value = serde_json::from_str(EMBEDDED).unwrap();
    old.as_object_mut().unwrap().remove("land");
    old["paths"] = serde_json::json!([
        [[0, 0], [4, 0]],
        { "kind": "Cobble", "points": [[4, 0], [8, 0], [8, 5]] },
    ]);
    let town = parse(&old.to_string()).unwrap();
    assert_eq!(town.paths[1].len(), 3);
    assert_eq!(town.laid.roads().len(), 2);
    assert_eq!(town.laid.at(Vec2::new(8.0, 3.0)), Some(Tile::Cobble));
    assert_eq!(town.laid.at(Vec2::new(2.0, 0.0)), None);
    assert_eq!(format!("{:?}", town.land), format!("{:?}", built_in_land()));
}

/// Whether the farmhouse is where the first farmyard has it.
pub(super) fn first_farmhouse() -> bool {
    TOWN.structures.farmhouse == default_farmhouse()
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
    for (i, object) in TOWN.objects.iter().enumerate() {
        let at = object.at.extend(object.lift).xzy()
            + Vec3::Y * super::relief::lift(object.at.x, object.at.y);
        let entity = crate::visual::scene(
            commands,
            assets,
            format!("farm/{}.glb#Scene0", object.model),
            Transform {
                translation: at,
                rotation: Quat::from_rotation_y(object.rot.to_radians()),
                scale: Vec3::splat(object.scale),
            },
            None,
        );
        let mut entity = commands.entity(entity);
        // What grows or lies about makes way for whatever the farm builds there.
        if !["upgrades/", "town/"]
            .iter()
            .any(|kit| object.model.starts_with(kit))
        {
            entity.insert(super::flora::Greenery {
                at: object.at,
                blooms: BLOOMS.contains(&object.model.as_str()),
            });
        }
        if object.model.ends_with("-tree") {
            entity.insert(super::Sway::tree(at, i as f32));
        }
    }
}

/// What the snow puts to bed.
const BLOOMS: [&str; 10] = [
    "yard/lavender-row",
    "flora/bluebell",
    "flora/buttercup",
    "flora/daisy",
    "flora/fern",
    "flora/foxglove",
    "flora/lavender",
    "flora/poppy",
    "flora/seed-grass",
    "flora/sunflower",
];

/// Whether any building, doorstep or square could reach `at`.
pub(super) fn near(at: Vec2) -> bool {
    const REACH: f32 = 5.0;
    static BOUNDS: LazyLock<Rect> = LazyLock::new(|| {
        buildings()
            .iter()
            .fold(
                Rect::from_corners(TOWN.fountain, TOWN.fountain),
                |all, b| all.union_point(b.at),
            )
            .inflate(REACH)
    });
    BOUNDS.contains(at)
}

/// Whether `at` is street, square or under a building.
pub(crate) fn footprint(at: Vec2) -> bool {
    if crate::football::court::gap(at) < 0.05 {
        return true;
    }
    near(at)
        && (wear(at) > 0.0
            || buildings().iter().any(|b| {
                let delta = b.local(at).abs();
                delta.x < b.half_width + 0.32 && delta.y < 2.0
            }))
}

pub(super) fn wear(at: Vec2) -> f32 {
    let plaza = at.distance(fountain()) - 2.36;
    let edge = buildings().iter().fold(plaza, |gap, building| {
        let delta = turned(at - building.doorstep(), 4 - building.turn);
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
fn the_published_town_can_be_played() {
    #[derive(Deserialize)]
    struct Ground {
        land: Option<Land>,
    }
    let published = include_str!("../../assets/farm/town.json");
    let town = parse(published).unwrap();
    let ground: Ground = serde_json::from_str(published).unwrap();
    assert!(ground.land.is_some());
    for object in &town.objects {
        let at = object.at;
        assert!(at.x < crate::farm::coast(at.y), "{at} is in the sea");
    }
}

#[cfg(test)]
pub(crate) fn published_layout() -> Layout {
    Layout::from(&parse(include_str!("../../assets/farm/town.json")).unwrap())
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
        "\"objects\": [",
        "\"lamp\": 1, \"objects\": [{\"model\": \"yard/lamp-post\", \"at\": [1, 2], \"rot\": 90},",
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
        "\"objects\": [",
        "\"objects\": [{\"model\": \"upgrades/shop-bloom\", \"at\": [4, 36], \"solid\": 1.5}, {\"model\": \"sailboat\", \"at\": [9, 9]},",
    );
    let town = parse(&text).unwrap();
    let blocking: Vec<_> = town
        .objects
        .iter()
        .take(2)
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

#[test]
fn a_turned_building_carries_its_door_and_walls_round_with_it() {
    let text = EMBEDDED.replace(
        "\"model\": \"bakery\", \"at\": [-14, 40],",
        "\"model\": \"bakery\", \"at\": [-14, 40], \"rot\": 90,",
    );
    let town = parse(&text).unwrap();
    let bakery = town.buildings.iter().find(|b| b.model == "bakery").unwrap();
    // The front faces east, and the door is as far along it as before.
    assert!((bakery.doorstep() - Vec2::new(-11.9, 41.1)).length() < 1e-4);
    let front = Quat::from_rotation_y(90f32.to_radians()) * Vec3::Z;
    assert!((front - Vec3::X).length() < 1e-5, "as the model turns");
    assert!((bakery.local(bakery.doorstep()) - Vec2::new(-1.1, 2.1)).length() < 1e-4);
    assert_eq!(Layout::from(&town).buildings[5].turn, 1);
    let plain = serde_json::to_string(built_in()).unwrap();
    assert!(
        !plain.contains("\"turn\""),
        "old saves still match the town"
    );
}

#[test]
fn the_built_in_objects_stand_on_dry_open_ground() {
    let town = parse(EMBEDDED).unwrap();
    assert!(town.objects.len() > 60);
    for object in &town.objects {
        let at = object.at;
        assert!(at.x < crate::farm::coast(at.y) - 0.6, "{at} is in the sea");
        assert!(!crate::farm::in_field(at), "{at} is on the beds");
        assert!(super::paths::distance(at) > 0.6, "{at} is on a lane");
    }
}

#[test]
fn villagers_live_where_the_town_says_and_never_inside_a_wall() {
    let text = EMBEDDED.replacen('{', r#"{"people": {"Nia": [-40, 20, 90]},"#, 1);
    let town = parse(&text).unwrap();
    assert_eq!(housed(&town, "Nia", [0.0, 0.0], 0.0), ([-40.0, 20.0], 90.0));
    assert_eq!(
        housed(&town, "Theo", [-6.0, 35.0], 5.0),
        ([-6.0, 35.0], 5.0)
    );
    // On top of the bakery, so before its door instead.
    let (at, _) = housed(&town, "Theo", [-14.0, 40.0], 5.0);
    assert!(Vec2::from(at).y > 42.0);
}

/// The Town editor's templates as whole valleys: each town with a countryside and a farm.
#[cfg(test)]
fn templates() -> Vec<(String, Town)> {
    use serde_json::Value;
    let mut all: Value =
        serde_json::from_str(include_str!("../../web/workspace/town-templates.json")).unwrap();
    let mut halves = |name| match all[name].take() {
        Value::Array(halves) => halves,
        _ => panic!("no {name}"),
    };
    let [towns, countryside, farms] = ["towns", "countryside", "farms"].map(&mut halves);
    // Lists run on, objects are joined key by key, and whatever only one part has is kept.
    fn join(into: &mut Value, from: &Value) {
        match (into, from) {
            (Value::Array(into), Value::Array(from)) => into.extend(from.iter().cloned()),
            (Value::Object(into), Value::Object(from)) => {
                for (key, value) in from {
                    match into.get_mut(key) {
                        Some(here) => join(here, value),
                        None => {
                            into.insert(key.clone(), value.clone());
                        }
                    }
                }
            }
            _ => {}
        }
    }
    // The farms are the most, so each template is in at least one valley.
    assert!(farms.len() >= towns.len() && farms.len() >= countryside.len());
    farms
        .iter()
        .zip(countryside.iter().cycle())
        .zip(towns.iter().cycle())
        .map(|((farm, land), town)| {
            let name = format!("{}, {}, {}", farm["name"], land["name"], town["name"]);
            let mut valley = serde_json::json!({ "version": 1 });
            join(&mut valley, &farm["part"]);
            join(&mut valley, &land["part"]);
            join(&mut valley, &town["part"]);
            let valley = parse(&valley.to_string()).unwrap_or_else(|e| panic!("{name}: {e}"));
            (name, valley)
        })
        .collect()
}

#[cfg(test)]
pub(crate) fn template_layouts() -> Vec<(String, Layout)> {
    templates()
        .into_iter()
        .map(|(name, town)| (name, Layout::from(&town)))
        .collect()
}

#[test]
fn every_template_of_the_town_editor_is_a_town_the_game_can_build() {
    assert!(templates().len() >= 5);
    for (name, town) in templates() {
        for b in &town.buildings {
            let [x, z] = [Vec2::X * b.half_width, Vec2::Y * 1.9];
            for corner in [x + z, x - z, z - x, -x - z] {
                let at = b.at + turned(corner, b.turn);
                assert!(
                    !crate::farm::in_field(at),
                    "{name}: {} on the beds",
                    b.model
                );
                assert!(
                    at.x < crate::farm::coast(at.y),
                    "{name}: {} at sea",
                    b.model
                );
            }
        }
        for object in &town.objects {
            let at = object.at;
            assert!(
                at.x < crate::farm::coast(at.y) && !crate::farm::in_field(at),
                "{name}: {} {at}",
                object.model
            );
        }
        for (who, &[x, z, _]) in &town.people {
            assert_eq!(
                housed(&town, who, [0.0, 0.0], 0.0).0,
                [x, z],
                "{name}: {who}"
            );
        }
    }
}

#[test]
fn planting_areas_are_optional_bounded_and_preserved() {
    let mut file: serde_json::Value = serde_json::from_str(EMBEDDED).unwrap();
    assert!(parse(EMBEDDED).unwrap().fields.is_none());
    file["fields"] = serde_json::json!([{ "at": [-35, 14], "width": 12, "depth": 9 }]);
    let town = parse(&file.to_string()).unwrap();
    assert!(town.fields.unwrap()[0].contains(Vec2::new(-35.0, 14.0)));
    file["fields"][0]["width"] = serde_json::json!(101);
    assert!(parse(&file.to_string()).is_err());
    file["fields"] = serde_json::json!([]);
    assert!(parse(&file.to_string()).unwrap().fields.unwrap().is_empty());
}
