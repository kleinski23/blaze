use bevy::{prelude::*, window::PrimaryWindow};
use serde::{Deserialize, Serialize};

use crate::{
    character::{Player, villagers},
    startup::Session,
    visual::{self, Seat},
    world::YardCamera,
};

mod assembly;
mod boons;
mod build;
use build::Kit;
mod builder;
mod cup;
pub(crate) use assembly::{assemble, tint as tint_ghosts};
pub(crate) use build::fixtures;
pub(crate) use builder::preview as preview_build;
#[cfg(target_arch = "wasm32")]
pub(crate) use catch::fish_hud;
pub(crate) use catch::hold_up;
pub(crate) use cup::show as show_cup;
pub(crate) use fishing::Move;
pub(crate) use marina::untie;
pub(crate) use shore::bank;
pub(crate) use shorefill::shorefill;
pub(crate) use tideflat::{eclipse, tide};

/// The low-tide reef and stacked boulders, hidden for now. Saved boulders are kept.
pub(crate) const SHOAL: bool = false;
mod catalogue;
mod catch;
mod cooking;
mod dining;
#[cfg(target_arch = "wasm32")]
pub(crate) use cooking::kitchen_hud;
pub(crate) use cooking::serve;
pub(crate) use dining::cookware;
pub(crate) mod coop;
mod coop_scene;
mod dive_scene;
mod diving;
mod drying;
mod effects;
mod errands;
pub(crate) use errands::guests;
mod fishing;
pub(crate) mod grid;
mod habitat;
pub(crate) use habitat::breezy;
mod gather;
pub(crate) mod hex;
mod high;
mod home;
mod hotbar;
mod house;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod hud;
pub(crate) mod joint;
mod lab;
mod leisure;
mod level;
mod nursery;
mod paint;
mod tables;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod town_desk;
use crate::world::sculpt::{self, Sculpt};
pub(crate) use paint::{Painted, Tile};
mod pipes;
mod pit;
pub(crate) use pipes::{show_pipes, tower as water_tower};
mod planting;
mod plots;
mod pointer;
pub(crate) mod pond;
pub(crate) mod port;
mod reef_life;
mod relocate;
mod reward;
pub(crate) mod road;
mod rockshelf;
mod route;
mod solar;
pub(crate) use solar::{lights as solar_lights, tick as solar_tick};
mod soil;
mod solid;
mod species;
mod tackle;
pub(crate) use tackle::angle;
mod terrace;
mod terraform;
use diving::{DIVE_MAX, DIVE_MIN, Dive, Finds};
mod market;
pub(crate) use fishing::Tackle;
use fishing::{BOAT_MAX, BOAT_MIN, Cast, Catch, Loss, Waters, water_at};
mod save;
use market::{Market, Package, Packs};
mod clearing;
mod scenery;
use clearing::{Obstacle, new_plots};
mod bikes;
mod boats;
mod course;
mod sailing;
pub(crate) use coop_scene::wander as wander_hens;
pub(crate) use high::come_down;
use leisure::Leisure;
pub(crate) use leisure::Spell;
pub(crate) use plots::show as show_plots;
pub(crate) use sailing::{Helm, billow, calm, identify_rigging, rig_cloth, trim_sails};
pub(crate) use scenery::{Rider, sync_soil};
pub(crate) use smoke::{
    attach_chimneys, chimney_smoke, exhale, fill_chambers, prepare_smoke, waft,
};
mod aquarium;
mod lamps;
mod lounge;
mod shop;
mod sites;
mod smoke;
mod yard_water;
pub(crate) use bikes::{identify_enamel, paint_bike, show_bike};
pub(crate) use boats::{decorate_boat, identify_finishes, paint_boat};
pub(crate) use lounge::{REACH as LOUNGE_REACH, build_lounge, middle as lounge_at};
pub(crate) use nursery::{build_nursery, dress_nursery, identify_nursery};
pub(crate) use shop::display_shop;
pub(crate) use sites::{Movable, Site, Sites, place_buildings};
pub(crate) use tables::show_greenhouses;
pub(crate) use terrace::build_terrace;
mod angler;
mod marina;
mod ripples;
mod shore;
mod shorefill;
pub(crate) mod signs;
mod skills;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod store;
mod strain;
mod tideflat;
mod undersea;
mod wild;
mod work;
mod yard;
#[cfg(target_arch = "wasm32")]
pub(crate) use angler::angler_hud;
pub(crate) use aquarium::{Tank, stock as stock_tanks};
pub(crate) use effects::{
    Burst, Felled, Shake, ambient, bow_spray, burst, collect, contact_material, contact_shadow,
    drift, equip_tools, pop, prepare, ripen, show_tools, splash, stream, topple,
};
pub(crate) use gather::{numbers as damage_numbers, rim, shudder, strike};
pub(crate) use habitat::{Wildlife, covers};
pub(crate) use home::{choose, furnish};
pub(crate) use house::{Houses, WindowShaft, mark_windows, show as show_houses};
pub(crate) use lamps::glimmer;
pub(crate) use pit::cut_floor;
pub(crate) use planting::grow;
use pointer::{Pick, Place};
pub(crate) use pointer::{point, spawn_markers};
pub(crate) use pond::{stock as stock_pond, swim};
pub(crate) use reward::{announce, follow_farmer, say};
pub(crate) use ripples::{Ripples, ripple};
use route::{THICKET, built};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use save::town_file;
pub(crate) use save::{FarmSave, autosave, cheat, load, outfit_json};
pub(crate) use scenery::{beckon, present, ride_deck, select_bed, select_boat, spawn, sprinklers};
pub(crate) use shore::{WATER_LEVEL as SEA_LEVEL, Water, coast, float, sands, sandy, turf_line};
pub(crate) use undersea::Undersea;
#[cfg(target_arch = "wasm32")]
pub(crate) use wild::wild_hud;
pub(crate) use wild::{sniff, sprout};
pub(crate) use work::Acting;
pub(crate) use yard::catalog_model;
pub(crate) use yard::show as show_yard;
pub(crate) use yard::{Pole, Strand};
pub(crate) use yard_water::{YardWater, animate as animate_decor, pour as pour_water};

/// Moving scenery, which a grain fixed in the world would slide across.
#[derive(Component, Default)]
pub(crate) struct Unpainted;

pub(crate) const PLOT_ORIGIN: Vec2 = Vec2::new(-3.39, 7.02);
const BED_HALF: f32 = 0.40;
const LAND_MAX: Vec3 = Vec3::new(28.0, 0.0, 58.0);
pub(crate) const LAND_MIN: Vec3 = Vec3::new(-140.0, 0.0, -46.0);
pub(crate) fn lighthouse_at() -> Vec2 {
    crate::world::town::structure("lighthouse")
}
/// The doorstep, where Lantern Cape's seeds are.
pub(crate) fn cape_at() -> Vec2 {
    lighthouse_at() + Vec2::Y * 3.0
}

fn seed_stop(sites: &Sites, position: Vec2) -> Option<usize> {
    [sites.at(Site::Terrace), cape_at()]
        .iter()
        .position(|site| position.distance(*site) < 1.85)
}
/// How much larger than modelled the buildings stand, to sit right beside the farmer.
pub(crate) const BUILDING_SCALE: f32 = 1.15;
/// The middle of the farmhouse, and its doorstep.
pub(crate) fn farmhouse_at() -> Vec2 {
    crate::world::town::structure("farmhouse")
}
fn house_at() -> Vec2 {
    farmhouse_at() + Vec2::new(-0.47 * BUILDING_SCALE, 1.83 * BUILDING_SCALE)
}
pub(crate) fn stand_at() -> Vec2 {
    crate::world::town::structure("stand")
}
pub(crate) fn tower_at() -> Vec2 {
    crate::world::town::structure("tower")
}
pub(crate) fn tower_turn() -> f32 {
    crate::world::town::tower_turn()
}

// Match the rails and rung spacing in model-buildings.py::water_tower.
pub(crate) const RUNG_RISE: f32 = 2.95 * BUILDING_SCALE / 10.5;
pub(crate) fn ladder_grip(height: f32) -> f32 {
    let t = (height / (0.5 * RUNG_RISE)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where the farmer is, `height` up the water tower's ladder, and the way they face on it.
pub(crate) fn ladder(height: f32) -> (Vec3, Quat) {
    let slope = 0.35_f32 / 2.95;
    let grip = ladder_grip(height);
    let tower = Quat::from_rotation_y(tower_turn());
    // Centre the clip's asymmetric hip sway between the rails.
    let out = tower
        * Vec3::new(
            0.065 * grip,
            0.0,
            1.15 * BUILDING_SCALE + 0.35 * crate::character::SIZE - slope * height,
        );
    (
        Vec3::new(tower_at().x + out.x, height, tower_at().y + out.z),
        Quat::from_rotation_y(tower_turn() + std::f32::consts::PI)
            * Quat::from_rotation_x(slope.atan() * grip),
    )
}

/// Whether the farmer stands close enough to the ladder to take hold of it.
pub(crate) fn by_ladder(at: Vec3) -> bool {
    horizontal(at).distance(horizontal(ladder(0.0).0)) < 0.9
}

/// Reaches a little past the ring a click on the greenhouse walks to.
fn near_greenhouse(sites: &Sites, position: Vec2) -> bool {
    position.distance(sites.at(Site::Greenhouse)) < 3.2
}

fn near_nursery(sites: &Sites, position: Vec2) -> bool {
    position.distance(sites.at(Site::Nursery)) < 2.55
}

fn near_shed(sites: &Sites, position: Vec2) -> bool {
    position.distance(sites.at(Site::Shed)) < 2.4
}

fn near_pond(position: Vec2) -> bool {
    pond::within(position) >= -1.0
}

/// Leaves for the football pitch once a match is agreed on.
pub(crate) fn kick_off(mut farm: ResMut<Farm>, mut next: ResMut<NextState<Session>>) {
    // Checked first so an idle farm is not marked changed every frame.
    if farm.kickoff {
        farm.kickoff = false;
        next.set(Session::Pitch);
    }
}

impl Farm {
    /// Whether the villager who gets a football match going is within a word's reach.
    fn by_captain(&self, position: Vec2) -> bool {
        !self.sailing
            && !self.is_diving()
            && !self.is_indoors()
            && position.distance(villagers::captain()) < villagers::GREET
    }
}

fn near_tower(position: Vec2) -> bool {
    position.distance(tower_at()) < 2.3
}
/// Lantern Harbour, on the shore far behind the shop.
fn bank_at() -> Vec2 {
    dock_at() - Vec2::X * 1.8
}
/// Matches the outboard extension in model-buildings.py.
pub(crate) fn dock_at() -> Vec2 {
    crate::world::town::structure("dock")
}

/// On the long pier or the marina, whose decks lie level with the meadow.
pub(crate) fn on_pier(at: Vec2) -> bool {
    port::on_deck(at) || marina::on_deck(at)
}

pub(crate) fn on_quay(at: Vec2) -> bool {
    (bank_at().x - 1.25..=dock_at().x + 0.12).contains(&at.x) && (at.y - dock_at().y).abs() <= 5.8
}

/// Its buildings on the bank: the harbour master's house, the warehouse and the fish market.
pub(crate) fn harbour() -> [(Vec2, f32); 3] {
    let (bank, dock) = (bank_at(), dock_at());
    [
        (Vec2::new(bank.x - 2.75, dock.y - 4.4), 1.55),
        (Vec2::new(bank.x - 7.55, dock.y - 4.6), 1.85),
        (Vec2::new(bank.x - 2.65, dock.y + 3.3), 1.25),
    ]
}
fn moored() -> Vec3 {
    let dock = dock_at();
    Vec3::new(dock.x + 1.06, shore::WATER_LEVEL + 0.18, dock.y)
}
/// How much larger than modelled the trees grow.
// Orchard models are authored close to player scale. A taller canopy gives the
// farm a readable shelterbelt silhouette and keeps the farmer from visually
// dominating the landscape.
pub(crate) const TREE_SCALE: f32 = 1.3;
const SEED_KEYS: [KeyCode; Crop::SOLD] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
];
/// Beds dug into the garden, and the raised ones that can be added to them.
const FIELD_BEDS: usize = 9;
const PLANTERS: u8 = 3;
const BASE_BEDS: usize = FIELD_BEDS + PLANTERS as usize;
/// The first field, which older saves stop at.
const FIRST_FIELD: usize = 48;
const LEGACY_BEDS: usize = BASE_BEDS + 140;
const SIDE: usize = 24;
/// Beds of the home field, which saves made before the south meadow stop at.
const HOME_BEDS: usize = SIDE * SIDE;
const CORNER: IVec2 = IVec2::new(-18, -2);
/// The south meadow, past the town: more land of the same width to clear and farm.
const MEADOW_ROWS: usize = 12;
const MEADOW_CORNER: IVec2 = IVec2::new(CORNER.x, 50);
const BEDS: usize = HOME_BEDS + SIDE * MEADOW_ROWS;
/// Far out in the north-west, over the ravine bridge.
pub(crate) const POND: Vec2 = Vec2::new(-46.0, -28.0);
pub(crate) const POND_RADIUS: f32 = 11.05;
/// Origin of the original obstacle map.
const FIELD_LOW: IVec2 = IVec2::new(-10, 3);

fn raised(index: usize) -> bool {
    (FIELD_BEDS..BASE_BEDS).contains(&index)
}

/// Whether `at` is on or right beside any bed or planter.
#[cfg(test)]
pub(crate) fn on_beds(at: Vec2) -> bool {
    (0..bed_count()).any(|index| (at - plot_center(index)).abs().max_element() < 0.6)
}

pub(crate) fn in_field(at: Vec2) -> bool {
    if let Some(areas) = crate::world::town::fields() {
        return areas.iter().any(|area| area.contains(at));
    }
    [(CORNER, SIDE), (MEADOW_CORNER, MEADOW_ROWS)]
        .into_iter()
        .any(|(corner, rows)| {
            let offset = at - PLOT_ORIGIN - grid::center(corner);
            let span = Vec2::new(23.5 * grid::WIDTH, (rows - 1) as f32 * grid::ROW);
            offset.min_element() >= -1.5 && (span - offset).min_element() >= -1.5
        })
}
pub(crate) const ORCHARD_MODELS: [&str; 2] =
    ["farm/apple-tree.glb#Scene0", "farm/pear-tree.glb#Scene0"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
// The first three variant names are what older saves store, so they stay; players see
// the strain names. Saves now write the strain's ID, and read either.
pub(crate) enum Crop {
    Radish,
    Bean,
    Tomato,
    TideCitrus,
    BerryHollow,
    PineRidge,
    Filipino,
    HangKrarok,
    // Never sold: these come only from the breeding table.
    PaleLaurel,
    TealLantern,
    HoneyCrown,
    LemonGrove,
    EmberMarigold,
    OrchidDusk,
    Firecracker,
    Glacier,
    RoyalViolet,
    MidnightIndigo,
    RubyThistle,
}

impl Serialize for Crop {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.strain().id)
    }
}

impl<'de> Deserialize<'de> for Crop {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let key = String::deserialize(deserializer)?;
        strain::index_of(&key)
            .map(|index| Self::ALL[index])
            .ok_or_else(|| D::Error::custom(format!("unknown strain {key}")))
    }
}

impl Crop {
    const COUNT: usize = 19;
    /// How many, from the first, the greenhouse sells seeds of.
    const SOLD: usize = 8;
    const ALL: [Self; Self::COUNT] = [
        Self::Radish,
        Self::Bean,
        Self::Tomato,
        Self::TideCitrus,
        Self::BerryHollow,
        Self::PineRidge,
        Self::Filipino,
        Self::HangKrarok,
        Self::PaleLaurel,
        Self::TealLantern,
        Self::HoneyCrown,
        Self::LemonGrove,
        Self::EmberMarigold,
        Self::OrchidDusk,
        Self::Firecracker,
        Self::Glacier,
        Self::RoyalViolet,
        Self::MidnightIndigo,
        Self::RubyThistle,
    ];

    fn strain(self) -> &'static strain::Strain {
        &strain::all()[self as usize]
    }

    fn name(self) -> &'static str {
        self.strain().name
    }

    /// Its seed packet on the `kush-rarity` sheet, by row and column from one.
    #[cfg(not(target_arch = "wasm32"))]
    fn seed_art(self) -> (usize, usize) {
        let (across, down) = scenery::packet(self as usize);
        (down + 1, across + 1)
    }

    fn days(self) -> u8 {
        self.strain().days
    }

    /// How many plants take in `bed`. The same day, bed and strain always give the same
    /// answer, so reloading a save cannot reroll it.
    fn bunch(self, day: u32, bed: usize) -> u8 {
        let (low, high) = self.strain().bunch;
        let seed = day.wrapping_mul(2_654_435_761)
            ^ (bed as u32).wrapping_mul(40_503)
            ^ (self as u32).wrapping_mul(97);
        let mixed = seed.wrapping_mul(2_246_822_519) >> 16;
        low + (mixed % u32::from(high - low + 1)) as u8
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Tool {
    Hoe,
    Seed(Crop),
    Water,
    Harvest,
    Irrigator,
    Mulch,
    Flowers,
    Hedge,
}

impl Tool {
    const ALL: [Self; Crop::COUNT + 7] = [
        Self::Hoe,
        Self::Seed(Crop::Radish),
        Self::Seed(Crop::Bean),
        Self::Seed(Crop::Tomato),
        Self::Seed(Crop::TideCitrus),
        Self::Seed(Crop::BerryHollow),
        Self::Seed(Crop::PineRidge),
        Self::Seed(Crop::Filipino),
        Self::Seed(Crop::HangKrarok),
        Self::Water,
        Self::Harvest,
        Self::Irrigator,
        Self::Mulch,
        Self::Flowers,
        Self::Hedge,
        // Last, so the item bars players have arranged keep their numbers.
        Self::Seed(Crop::PaleLaurel),
        Self::Seed(Crop::TealLantern),
        Self::Seed(Crop::HoneyCrown),
        Self::Seed(Crop::LemonGrove),
        Self::Seed(Crop::EmberMarigold),
        Self::Seed(Crop::OrchidDusk),
        Self::Seed(Crop::Firecracker),
        Self::Seed(Crop::Glacier),
        Self::Seed(Crop::RoyalViolet),
        Self::Seed(Crop::MidnightIndigo),
        Self::Seed(Crop::RubyThistle),
    ];

    fn index(tool: Self) -> usize {
        Self::ALL.iter().position(|item| *item == tool).unwrap_or(0)
    }
}

/// A count for each strain on sale, and none of the bred ones.
#[cfg(test)]
fn sold(counts: [u32; Crop::SOLD]) -> [u32; Crop::COUNT] {
    std::array::from_fn(|i| counts.get(i).copied().unwrap_or(0))
}

/// The number keys and what each puts in hand, in the order of the item bar.
const TOOL_KEYS: [(KeyCode, Tool); Crop::SOLD + 7] = [
    (KeyCode::Digit1, Tool::Hoe),
    (KeyCode::Digit2, Tool::Water),
    (KeyCode::Digit3, Tool::Harvest),
    (KeyCode::Digit4, Tool::Seed(Crop::Radish)),
    (KeyCode::Digit5, Tool::Seed(Crop::Bean)),
    (KeyCode::Digit6, Tool::Seed(Crop::Tomato)),
    (KeyCode::Digit7, Tool::Seed(Crop::TideCitrus)),
    (KeyCode::Digit8, Tool::Seed(Crop::BerryHollow)),
    (KeyCode::Digit9, Tool::Seed(Crop::PineRidge)),
    (KeyCode::Digit0, Tool::Seed(Crop::Filipino)),
    (KeyCode::Minus, Tool::Seed(Crop::HangKrarok)),
    (KeyCode::Equal, Tool::Irrigator),
    (KeyCode::KeyK, Tool::Mulch),
    (KeyCode::KeyY, Tool::Flowers),
    (KeyCode::KeyJ, Tool::Hedge),
];

/// Soil this damp or damper carries a crop through the night.
const MOIST: u8 = 50;
const SOAKED: u8 = 100;
/// What a night takes out of a bed. Each planted neighbour shades off a little.
const DRYING_NIGHT: u8 = 60;
const SHADE: u8 = 5;
/// Beds one canful waters.
const CAN: u8 = 20;
const IRRIGATOR_PRICE: u32 = 25;
const MAX_IRRIGATORS: u8 = 12;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Plot {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fixture: Option<Kit>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    premium: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    obstacle: Option<Obstacle>,
    tilled: bool,
    /// How damp the soil is, out of a hundred.
    #[serde(default)]
    moisture: u8,
    crop: Option<Crop>,
    growth: u8,
    /// Plants sharing the bed. Saves from before bunches hold none, which counts as one.
    #[serde(default)]
    plants: u8,
    /// An irrigator stands here, watering the six beds around it each morning.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    irrigator: bool,
    /// Wildflowers or a hedge, growing here for good.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cover: Option<habitat::Cover>,
    /// Mulch on the soil, which holds its moisture through one night.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    mulched: bool,
    /// Turned back to grass from build mode, until it is dug again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    bare: bool,
    /// Saves up to version 14 held this in place of the moisture.
    #[serde(default, rename = "watered", skip_serializing)]
    watered_before: bool,
}

impl Plot {
    fn blocks(self) -> bool {
        self.obstacle == Some(Obstacle::Thicket) || self.fixture.is_some()
    }

    fn count(self) -> u8 {
        self.plants.max(1)
    }

    fn ready(self) -> bool {
        self.crop.is_some_and(|crop| self.growth >= crop.days())
    }

    /// Nothing but soil and maybe a crop.
    fn clear(self) -> bool {
        self.obstacle.is_none() && self.fixture.is_none() && !self.irrigator && self.cover.is_none()
    }

    fn watered(self) -> bool {
        self.moisture >= MOIST
    }

    /// Whether tonight is the last night it needs.
    fn ripens_tonight(self) -> bool {
        self.watered()
            && !self.ready()
            && self.crop.is_some_and(|crop| self.growth + 1 >= crop.days())
    }

    fn thirsty(self) -> bool {
        self.crop.is_some() && !self.ready() && !self.watered()
    }

    fn alive(self) -> bool {
        self.crop.is_some() || self.cover.is_some()
    }

    /// Passes the night beside `neighbours` living beds, `close` in a triangle of its
    /// own strain, and `windy` with no hedge to shelter it.
    fn next_day(&mut self, neighbours: u8, close: bool, windy: bool) {
        if self.watered()
            && let Some(crop) = self.crop
        {
            self.growth = (self.growth + 1).min(crop.days());
        }
        let lost = if std::mem::take(&mut self.mulched) {
            0
        } else {
            let breeze = if windy { habitat::BREEZE } else { 0 };
            let lost = DRYING_NIGHT - SHADE * neighbours.min(6) + breeze;
            if close { lost / 2 } else { lost }
        };
        self.moisture = self.moisture.saturating_sub(lost);
    }

    fn action(&mut self, tool: Tool) -> (&'static str, Option<Crop>) {
        let message = match tool {
            Tool::Hoe if !self.tilled => {
                self.tilled = true;
                self.bare = false;
                "Soil tilled."
            }
            Tool::Hoe => "This bed is already tilled.",
            Tool::Seed(_) if !self.tilled => "Till the soil before planting.",
            Tool::Seed(_) if self.crop.is_some() => "This bed already has a crop.",
            Tool::Seed(crop) => {
                self.crop = Some(crop);
                "Seed planted."
            }
            Tool::Water if !self.tilled => "Till the soil before watering.",
            Tool::Water if self.ready() => "Ready to harvest.",
            Tool::Water if self.moisture >= SOAKED => "This soil is soaked.",
            Tool::Water => {
                self.moisture = SOAKED;
                "Soil watered."
            }
            Tool::Harvest if self.ready() => {
                let crop = self.crop.take();
                self.growth = 0;
                self.plants = 0;
                self.premium = false;
                return ("Harvest added to basket.", crop);
            }
            Tool::Harvest => "ThereÃ¢â‚¬â„¢s nothing ripe to pick here.",
            // Placing and lifting one moves it in and out of the farm's stock.
            Tool::Irrigator | Tool::Mulch | Tool::Flowers | Tool::Hedge => "",
        };
        (message, None)
    }
}

#[derive(Resource)]
pub(crate) struct Farm {
    /// Where the villagers are just now. They are walked round.
    pub(crate) folk: Vec<Vec2>,
    /// The villager within a word's reach, by their ID in the cast.
    pub(crate) company: Option<&'static str>,
    errands: errands::Errands,
    /// Whether evening has come.
    late: bool,
    plots: Vec<Plot>,
    /// Raised beds bought beside the garden.
    planters: u8,
    /// Bought planter beds since taken down, a bit each, to be put back for nothing.
    planters_gone: u8,
    tool: usize,
    building: Option<builder::Build>,
    target: usize,
    day: u32,
    recap_day: Option<u64>,
    day_ending: bool,
    harvest: [u32; Crop::COUNT],
    materials: clearing::Materials,
    packed: [Packs; Crop::COUNT],
    packing: usize,
    signs: signs::Names,
    home: home::Home,
    /// What stands in the big greenhouse.
    breeding_room: home::Home,
    /// The breeding table being worked at, up close.
    bench: bool,
    indoors: home::Indoors,
    /// The decorations standing on the farm grounds.
    yard: yard::Yard,
    houses: house::Houses,
    /// How the next house is built: the styles last taken in hand.
    house_style: house::Look,
    /// The swing just landed on something that takes more than one.
    struck: Option<(usize, Obstacle)>,
    /// The outdoor piece in hand, if the work table gave the farmer one, and whether
    /// the grounds are being arranged.
    yard_held: Option<yard::Held>,
    yard_mode: bool,
    /// Whether the arrow in build mode took hold of what is in hand, and gets its turn back.
    reselect: bool,
    /// The grounds before each change this visit, newest last.
    past: Vec<(
        yard::Yard,
        sites::Sites,
        Painted,
        Sculpt,
        pipes::Run,
        Option<(usize, Plot)>,
        plots::Tiers,
        house::Houses,
    )>,
    /// Land raised and dug from build mode.
    sculpt: Sculpt,
    /// Ground tiles laid from build mode.
    paint: Painted,
    /// Water pipes under the ground, and the tower feeding them.
    pipes: pipes::Pipes,
    solar: solar::Storage,
    solar_live: solar::Live,
    /// The town thing last pressed with the arrow, and a count so the same one opens again.
    town_pick: Option<(usize, u32)>,
    /// A farm building set down somewhere new, waiting for the game to load again.
    moving: Option<(usize, Vec2)>,
    /// The room's floor and wall finishes.
    finish: [u8; 2],
    /// Waterings left in the can.
    can: u8,
    /// Irrigators bought and not standing in a bed.
    irrigators: u8,
    /// How far each field plot has been upgraded.
    tiers: plots::Tiers,
    /// Wildflowers and hedges bought and not yet planted.
    flowers: u8,
    hedges: u8,
    /// The bed the Hedgerow Meadow grew from, once restored.
    meadow: Option<usize>,
    fruit: [u32; 2],
    picked: [bool; 2],
    collected_seeds: [bool; 2],
    fish: u32,
    waters: Waters,
    finds: Finds,
    wild: wild::Wild,
    /// The grow just gathered, and whether one is near enough to smell.
    discovery: Option<wild::Discovery>,
    scented: bool,
    market: Market,
    coop: coop::Coop,
    shed: drying::Shed,
    nursery: nursery::Nursery,
    lab: lab::Lab,
    terrace: terrace::Terrace,
    /// Earned from harvests and sales; `level` reads it.
    xp: u32,
    extra_bag_rows: u8,
    gear: skills::Gear,
    /// Developer mode: its own save, with everything kept full.
    pub(crate) dev: bool,
    sites: Sites,
    /// A building being moved, and where a tap has aimed it.
    site_held: Option<(Site, Option<Vec2>)>,
    leisure: Option<leisure::Spell>,
    high: high::High,
    /// Joints rolled and not yet smoked.
    joints: [u32; Crop::COUNT],
    /// How far the camera has come in on time off.
    focus: f32,
    /// How far that close-up is framed for someone on their feet, from 0 to 1.
    upright: f32,
    shopping: bool,
    buying_supplies: bool,
    shop: shop::Shop,
    preview: Option<shop::Preview>,
    pub(crate) close_view: bool,
    cast: Option<Cast>,
    /// Set at each F press: fishing from the hidden jetty.
    hidden_water: bool,
    /// The fish just landed.
    catch: Option<Catch>,
    /// Whether the cooking choices are out, which fish is picked, what is on the fire and
    /// the dish just finished.
    kitchen: bool,
    pantry: usize,
    cooking: Option<cooking::Cook>,
    meal: Option<cooking::Meal>,
    /// Cooked dishes in the backpack, not yet eaten or sold.
    dishes: Vec<dining::Dish>,
    /// The dish in their lap, and whether the coals are being fanned.
    eating: Option<dining::Eating>,
    fanning: bool,
    lost: Option<Loss>,
    /// Whether a football match was just agreed on.
    kickoff: bool,
    /// The clubs, and who has joined Blaze from them.
    pub(crate) league: crate::football::League,
    /// Who the next match is against, if it is settled.
    pub(crate) rival: Option<&'static str>,
    seed: Crop,
    picked_crop: Crop,
    picked_plants: u8,
    job: Option<work::Job>,
    /// Waypoints of the walk under way, the next one last.
    path: Vec<Vec2>,
    /// What a click asked to be done once the walk ends.
    errand: Option<Command>,
    sailing: bool,
    bikes: bikes::Bikes,
    fleet: boats::Fleet,
    /// The slip the boat in use came from, and the dock's own hull.
    slip: Option<(usize, usize)>,
    boat_preview: Option<boats::Preview>,
    dive: Option<Dive>,
    /// The tide is out and the reef flat stands dry.
    low_tide: bool,
    message: &'static str,
    save_problem: &'static str,
}

impl Default for Farm {
    fn default() -> Self {
        Self {
            folk: Vec::new(),
            company: None,
            errands: default(),
            late: false,
            plots: new_plots(),
            planters: 0,
            planters_gone: 0,
            tool: 0,
            building: None,
            target: 4,
            day: 1,
            recap_day: None,
            day_ending: false,
            harvest: [0; Crop::COUNT],
            materials: default(),
            packed: default(),
            packing: 0,
            signs: default(),
            home: default(),
            breeding_room: home::breeding_room(),
            bench: false,
            indoors: default(),
            yard: yard::Yard::planted(),
            houses: default(),
            house_style: default(),
            struck: None,
            yard_held: None,
            yard_mode: false,
            reselect: false,
            past: Vec::new(),
            paint: Painted::default(),
            pipes: default(),
            solar: default(),
            solar_live: default(),
            sculpt: Sculpt::default(),
            town_pick: None,
            moving: None,
            // Planks and sage panels: a cosy workshop to start from.
            finish: [0, 1],
            flowers: 0,
            hedges: 0,
            tiers: default(),
            meadow: None,
            can: CAN,
            irrigators: 0,
            fruit: [0; 2],
            picked: [false; 2],
            collected_seeds: [false; 2],
            fish: 0,
            waters: Waters::default(),
            finds: Finds::default(),
            wild: default(),
            discovery: None,
            scented: false,
            market: Market::default(),
            coop: coop::Coop::default(),
            shed: default(),
            nursery: default(),
            lab: default(),
            terrace: default(),
            xp: 0,
            extra_bag_rows: 0,
            gear: default(),
            dev: false,
            sites: default(),
            site_held: None,
            leisure: None,
            high: default(),
            joints: default(),
            focus: 0.0,
            upright: 0.0,
            shopping: false,
            buying_supplies: false,
            shop: default(),
            preview: None,
            close_view: false,
            cast: None,
            hidden_water: false,
            catch: None,
            kitchen: false,
            pantry: 0,
            cooking: None,
            meal: None,
            dishes: default(),
            eating: None,
            fanning: false,
            lost: None,
            kickoff: false,
            league: default(),
            rival: None,
            seed: Crop::Radish,
            picked_crop: Crop::Radish,
            picked_plants: 0,
            job: None,
            path: Vec::new(),
            errand: None,
            sailing: false,
            bikes: default(),
            fleet: default(),
            slip: None,
            boat_preview: None,
            dive: None,
            low_tide: true,
            message: "",
            save_problem: "",
        }
    }
}

impl Farm {
    #[cfg(test)]
    pub(crate) fn with_eggs(eggs: u32) -> Self {
        let mut farm = Self::default();
        farm.coop.nest = eggs;
        farm
    }

    /// Uses what is in hand on the target bed.
    #[cfg(test)]
    fn use_plot(&mut self) {
        self.apply(Tool::ALL[self.tool]);
    }

    fn apply(&mut self, tool: Tool) {
        // A crop on raised land would sit under it.
        let height = self.sculpt.level(plot_cell(self.target));
        if height.is_some_and(|level| level != 0) {
            self.message = "Level this bed back to the ground first.";
            return;
        }
        let plot = &mut self.plots[self.target];
        if let Some(obstacle) = plot.obstacle {
            if matches!(tool, Tool::Hoe) {
                plot.obstacle = obstacle.leaves();
                self.message = self.materials.gather(obstacle);
                self.earn(1);
            } else {
                self.message = obstacle.action();
            }
            return;
        }
        if let Some(kit) = plot.fixture {
            if tool == Tool::Hoe {
                self.lift_fixture(kit);
            }
            return;
        }
        if plot.irrigator {
            if tool == Tool::Hoe {
                plot.irrigator = false;
                self.irrigators += 1;
                self.message = "Irrigator lifted.";
            } else {
                self.message = "An irrigator stands here. Lift it with the hoe.";
            }
            return;
        }
        if plot.cover.is_some() {
            if tool == Tool::Hoe {
                self.lift_cover();
            } else {
                self.message = "Something grows here. Lift it with the hoe.";
            }
            return;
        }
        if let Some(cover) = habitat::Cover::of(tool) {
            self.plant_cover(cover);
            return;
        }
        if tool == Tool::Irrigator {
            self.place_irrigator();
            return;
        }
        if tool == Tool::Mulch {
            self.mulch();
            return;
        }
        if tool == Tool::Water && plot.tilled && !plot.ready() && plot.moisture < SOAKED {
            if self.can == 0 {
                self.message = "The can is empty. Refill it at the water tower.";
                return;
            }
            self.can -= 1;
        }
        if let Tool::Seed(seed) = tool
            && plot.tilled
            && plot.crop.is_none()
        {
            let available = &mut self.market.seeds[seed as usize];
            if *available == 0 {
                self.message = if seed.strain().bred.is_some() {
                    "Breed more in the west greenhouse."
                } else {
                    "Buy more seeds at the west greenhouse."
                };
                return;
            }
            *available -= 1;
        }
        if tool == Tool::Hoe
            && !plot.tilled
            && self.paint.road_at(plot_center(self.target)).is_some()
        {
            self.message = "A road runs here. Remove it before digging.";
            return;
        }
        let tilled = plot.tilled;
        let planted = plot.crop.is_some();
        let count = plot.count();
        let premium = plot.premium;
        let (mut message, crop) = plot.action(tool);
        // The hoe takes the ground back from a tile laid on it.
        if !tilled && plot.tilled {
            let cell = grid::cell_at(plot_center(self.target) - PLOT_ORIGIN);
            self.paint.clear(cell);
        }
        if let Some(crop) = crop {
            self.picked_crop = crop;
            let flowers = self.flowers_beside(self.target);
            self.picked_plants = count + u8::from(flowers);
            let amount = &mut self.harvest[crop as usize];
            *amount = amount.saturating_add(u32::from(self.picked_plants));
            self.errands.grown += u32::from(self.picked_plants);
            if premium {
                self.market.coins = self.market.coins.saturating_add(2);
                message = "Premium harvest. Earned 2 extra coins.";
            } else if flowers {
                message = "Harvest added, with one more for the flowers beside it.";
            } else if count >= 3 {
                message = "Bumper crop added to the basket.";
            }
            self.message = message;
            self.earn(u64::from(self.picked_plants));
            return;
        } else if !planted && let Some(crop) = plot.crop {
            // The deeper soil of a planter carries one more.
            let traits = self.lab.traits(crop);
            let extra = u8::from(raised(self.target)) + traits.extra_plants();
            plot.plants = (crop.bunch(self.day, self.target) + extra).min(4);
            plot.growth = traits.head_start().min(crop.days() - 1);
            message = match plot.plants {
                1 => "Seed planted.",
                2 => "Two seedlings took.",
                3 => "Three seedlings took.",
                _ => "Four seedlings took. A bumper bed!",
            };
        }
        let progressed = (!tilled && plot.tilled) || (!planted && plot.crop.is_some());
        self.message = message;
        if progressed {
            self.earn(1);
        }
    }

    fn mulch_stock(&self) -> u32 {
        self.materials.fiber.saturating_add(self.finds.kelp)
    }

    fn mulch(&mut self) {
        let plot = &mut self.plots[self.target];
        self.message = if self.materials.fiber == 0 && self.finds.kelp == 0 {
            "Cut grass or gather kelp."
        } else if !plot.tilled {
            "Till the soil before mulching."
        } else if plot.mulched {
            "This bed is already mulched."
        } else {
            plot.mulched = true;
            if self.materials.fiber > 0 {
                self.materials.fiber -= 1;
            } else {
                self.finds.kelp -= 1;
            }
            if self.mulch_stock() == 0 {
                self.tool = Tool::index(Tool::Hoe);
            }
            "Mulched. This bed keeps its moisture tonight."
        };
    }

    fn place_irrigator(&mut self) {
        let plot = self.plots[self.target];
        self.message = if self.irrigators == 0 {
            "Buy an irrigator at the farm stand."
        } else if plot.crop.is_some() {
            "Harvest this bed first."
        } else if raised(self.target) {
            "Set irrigators in the ground, not in a planter."
        } else {
            self.plots[self.target] = Plot {
                irrigator: true,
                ..default()
            };
            self.irrigators -= 1;
            if self.irrigators == 0 {
                self.tool = Tool::index(Tool::Hoe);
            }
            self.irrigate();
            "Irrigator placed."
        };
    }

    pub(crate) fn rain_water(mut farm: ResMut<Self>, time: Res<Time>) {
        if crate::weather::at(time.elapsed_secs_wrapped()).rain <= 0.01 {
            return;
        }
        for index in 0..bed_count() {
            if farm.has_bed(index)
                && (farm.plots[index].tilled || farm.plots[index].crop.is_some())
                && farm.plots[index].moisture < SOAKED
            {
                farm.plots[index].moisture = SOAKED;
            }
        }
    }

    /// Every irrigator soaks the tilled beds around it, and the pipes those they reach.
    fn irrigate(&mut self) {
        self.pipe_water();
        let boons = self.boons();
        for (plot, boon) in self.plots.iter_mut().zip(boons) {
            if boon & boons::WATER != 0 && plot.tilled {
                plot.moisture = SOAKED;
            }
        }
        for stand in 0..bed_count() {
            if !self.plots[stand].irrigator {
                continue;
            }
            for bed in neighbours(stand) {
                let plot = &mut self.plots[bed];
                if plot.tilled {
                    plot.moisture = SOAKED;
                }
            }
        }
    }

    fn buy_irrigator(&mut self) {
        let placed = self.plots.iter().filter(|plot| plot.irrigator).count();
        self.message = if placed + usize::from(self.irrigators) >= usize::from(MAX_IRRIGATORS) {
            "You have all the irrigators the farm can feed."
        } else if self.market.coins < IRRIGATOR_PRICE {
            "Not enough coins for an irrigator."
        } else {
            self.market.coins -= IRRIGATOR_PRICE;
            self.irrigators += 1;
            "Irrigator bought. Hold it with = and set it in the ground."
        };
    }

    /// Growing beds still waiting for water today.
    fn thirsty_beds(&self) -> usize {
        self.plots.iter().filter(|plot| plot.thirsty()).count()
    }

    /// The one thing the journal suggests doing next.
    fn objective(&self) -> &'static str {
        if self.plots.iter().any(|plot| plot.ready()) {
            "Harvest the ripe plants"
        } else if self.thirsty_beds() > 0 && self.can == 0 {
            "Refill the watering can"
        } else if self.thirsty_beds() > 0 {
            "Water the thirsty beds"
        } else if self.can_fill_any() {
            "Deliver an order"
        } else if self.basket_value() > 0 {
            "Sell at the farm stand"
        } else if self.late {
            "End the day at home"
        } else if self.wild.picked.contains(&false) && self.plots.iter().any(|p| p.crop.is_some()) {
            "Look for wild plants"
        } else if self.plots.iter().any(|plot| plot.crop.is_some()) {
            "Catch a fish"
        } else if self.market.seeds.iter().any(|seeds| *seeds > 0) {
            if self
                .plots
                .iter()
                .enumerate()
                .any(|(i, p)| self.has_bed(i) && p.clear() && p.tilled)
            {
                "Plant a seed"
            } else if self
                .plots
                .iter()
                .enumerate()
                .any(|(i, p)| self.has_bed(i) && p.clear())
            {
                "Till a bed with the hoe"
            } else {
                "Clear a bed with the hoe"
            }
        } else {
            "Buy seeds at the greenhouse"
        }
    }

    fn daily_counts(&self) -> [usize; 4] {
        let count = |flags: &[bool]| flags.iter().filter(|&&taken| taken).count();
        [
            count(&self.picked),
            count(&self.wild.picked),
            self.waters.today.iter().copied().map(usize::from).sum(),
            count(&self.finds.collected),
        ]
    }

    /// Answers the day-end card: to bed, or back to the farm.
    fn answer_card(&mut self, choice: Command) {
        if !self.day_ending || !matches!(choice, Command::Rest | Command::StayUp) {
            return;
        }
        self.day_ending = false;
        if matches!(choice, Command::Rest) {
            self.sleep();
        }
    }

    fn sleep(&mut self) {
        self.solar_sleep();
        self.day = self.day.saturating_add(1);
        self.picked = [false; 2];
        self.collected_seeds = [false; 2];
        self.waters.today = [0; 4];
        self.wild.picked = [false; wild::GROWS];
        self.finds.collected = [false; 3];
        self.late = false;
        self.errands.next_day(self.day);
        let before = self.habitat_stage();
        let alive: Vec<_> = self.plots.iter().copied().map(Plot::alive).collect();
        let breezy = habitat::breezy(self.day);
        let boons = self.boons();
        let nights: Vec<_> = (0..bed_count())
            .map(|bed| {
                let shade = neighbours(bed).filter(|beside| alive[*beside]).count();
                (
                    shade as u8,
                    self.in_triangle(bed),
                    breezy && !self.hedge_beside(bed) && boons[bed] & boons::SHELTER == 0,
                )
            })
            .collect();
        for (bed, (shade, close, windy)) in nights.into_iter().enumerate() {
            let plot = &mut self.plots[bed];
            let ripe = plot.ready();
            let moisture = plot.moisture;
            let mulched = plot.mulched;
            plot.next_day(shade, close, windy);
            if boons[bed] & boons::DAMP != 0 && !mulched {
                plot.moisture += (moisture - plot.moisture) / 2;
            }
            if !ripe && plot.ready() {
                self.finish_crop(bed, boons[bed]);
            }
        }
        self.irrigate();
        self.coop.next_day();
        self.shed.next_day();
        self.nursery.next_day();
        self.tables_next_day();
        self.terrace.next_day();
        self.high = default();
        self.message = if breezy {
            "A breezy day. Soil with no hedge beside it dried faster."
        } else {
            "A new day. Water any crops that are still growing."
        };
        self.notice_habitat(before);
    }

    /// Whether bed `index` has been dug or bought.
    /// The beds showing soil or carrying something built, where the wild grass gives way.
    pub(crate) fn groomed_beds(&self) -> impl Iterator<Item = usize> + '_ {
        self.plots
            .iter()
            .enumerate()
            .filter(|(i, plot)| {
                self.has_bed(*i)
                    && (raised(*i)
                        || plot.tilled
                        || plot.crop.is_some()
                        || plot.fixture.is_some()
                        || plot.cover.is_some()
                        || plot.irrigator
                        // The first field's dug-over ground shows once cleared.
                        || (*i < LEGACY_BEDS && plot.obstacle.is_none() && !plot.bare))
            })
            .map(|(i, _)| i)
    }

    pub(crate) fn has_bed(&self, index: usize) -> bool {
        FIELD.active.get(index).copied().unwrap_or(false)
            && ((index < FIELD_BEDS + usize::from(self.planters)
                && !(raised(index) && self.planters_gone & (1 << (index - FIELD_BEDS)) != 0))
                || ((BASE_BEDS..bed_count()).contains(&index) && FIELD.active[index]))
    }

    pub(crate) fn daily_recap(&self, today: u64) -> Option<String> {
        if self.recap_day.is_some_and(|seen| seen >= today) {
            return None;
        }
        let ready = self.plots.iter().filter(|plot| plot.ready()).count();
        // Nothing to pick up and nothing wrong: there is no news to stop for.
        if ready == 0 && self.coop.nest == 0 && self.save_problem.is_empty() {
            return None;
        }
        Some(format!(
            "Farm day {}\nBeds ready to harvest: {}\nEggs in the coop: {}",
            self.day, ready, self.coop.nest
        ))
    }

    pub(crate) fn acknowledge_recap(&mut self, today: u64) {
        self.recap_day = Some(today);
    }

    pub(crate) fn save_problem(&self) -> &'static str {
        self.save_problem
    }

    pub(crate) fn day(&self) -> u32 {
        self.day
    }

    pub(crate) fn is_sailing(&self) -> bool {
        self.sailing
    }

    pub(crate) fn is_diving(&self) -> bool {
        self.dive.is_some()
    }

    /// Keeps a walker off the bank and in the water-free part of the dock.
    pub(crate) fn keep_ashore(&self, from: Vec3, to: Vec3, height: f32) -> Vec3 {
        if self.is_indoors() {
            return self.keep_indoors(from, to);
        }
        let to = if self.sailing {
            let free = |at: &Vec3| {
                !solid::hull_stops(horizontal(from), horizontal(*at), self.slip.map(|(i, _)| i))
                    && !(self.low_tide && tideflat::grounds(horizontal(from), horizontal(*at)))
                    && !(sculpt::rock(horizontal(*at)) && !sculpt::rock(horizontal(from)))
            };
            // Glance off along whichever way round stays open, losing way the sharper the turn.
            let step = to - from;
            [0.0f32, 0.5, -0.5, 1.0, -1.0, 1.35, -1.35]
                .into_iter()
                .map(|turn| from + Quat::from_rotation_y(turn) * step * turn.cos())
                .find(free)
                .unwrap_or(from)
        } else {
            let gets_in = |distance: fn(Vec2) -> f32, center: Vec2, reach: f32, at: Vec3| {
                let near = distance(horizontal(at) - center);
                near < reach && near < distance(horizontal(from) - center)
            };
            // Slide along whatever is in the way instead of sticking to it.
            let local = bed_at(grid::cell_at(horizontal(to) - PLOT_ORIGIN));
            let walls = local
                .into_iter()
                .flat_map(|bed| std::iter::once(bed).chain(neighbours(bed)));
            let clutter: Vec<_> = walls
                .clone()
                .filter_map(|i| Some((plot_center(i), self.plots[i].obstacle?.girth()?)))
                .chain(self.fence_spans())
                .collect();
            let walls = walls.filter(|i| self.plots[*i].blocks()).map(plot_center);
            let free = |at: &Vec3| {
                !solid::LAND.stops(horizontal(from), horizontal(*at))
                    && !self
                        .folk
                        .iter()
                        .any(|villager| gets_in(|d| d.length(), *villager, route::ELBOW_ROOM, *at))
                    && (!crate::world::relief::steep(horizontal(*at))
                        || crate::world::relief::steep(horizontal(from)))
                    && !self.sites.stops(horizontal(from), horizontal(*at))
                    && !self.houses.stops(horizontal(from), horizontal(*at), height)
                    && (!sculpt::wet(horizontal(*at))
                        || crate::world::crossing::on_deck(horizontal(*at))
                        || (sculpt::wet(horizontal(from))
                            && !crate::world::crossing::on_deck(horizontal(from))))
                    && !(pond::water(horizontal(*at))
                        && pond::within(horizontal(*at)) > pond::within(horizontal(from)))
                    && !self
                        .yard
                        .blocks_with_roads(horizontal(*at), self.paint.roads())
                    && !clutter
                        .iter()
                        .any(|(center, girth)| gets_in(|d| d.length(), *center, *girth, *at))
                    && !built()
                        .iter()
                        .any(|(center, radius)| gets_in(|d| d.length(), *center, *radius, *at))
                    && !walls
                        .clone()
                        .any(|wall| gets_in(grid::reach, wall, THICKET, *at))
            };
            // Along either axis, or along whichever slanted face of a hex is in the way.
            let step = horizontal(to - from);
            let mut slides = [
                Vec2::X,
                Vec2::Y,
                grid::run(1).normalize(),
                grid::run(3).normalize(),
            ]
            .map(|along| along * step.dot(along));
            // The one that gets furthest is tried first.
            slides.sort_by(|a, b| b.length_squared().total_cmp(&a.length_squared()));
            std::iter::once(to)
                .chain(slides.map(|slide| Vec3::new(from.x + slide.x, to.y, from.z + slide.y)))
                .find(free)
                .unwrap_or(from)
        };
        let inland = |at: Vec3| at.x <= coast(at.z) - 0.2 || sculpt::dry(horizontal(at)) > 0.6;
        let deck = |at: Vec3| {
            on_quay(horizontal(at))
                || port::on_deck(horizontal(at))
                || marina::on_deck(horizontal(at))
                || self.low_tide && tideflat::on_rock(horizontal(at))
                || sculpt::rock(horizontal(at))
        };
        if self.sailing || inland(to) || deck(to) {
            to
        } else if deck(from) && !inland(from) {
            [to.with_z(from.z), to.with_x(from.x)]
                .into_iter()
                .find(|at| deck(*at) && !solid::LAND.stops(horizontal(from), horizontal(*at)))
                .unwrap_or(from)
        } else {
            to.with_x(coast(to.z) - 0.2)
        }
    }

    /// Whether the farmer is out in the boat.
    pub(crate) fn under_way(&self) -> bool {
        self.sailing
    }

    pub(crate) fn movement_bounds(&self) -> (Vec3, Vec3) {
        if self.is_indoors() {
            self.layout().bounds()
        } else if self.is_diving() {
            (DIVE_MIN, DIVE_MAX)
        } else if self.sailing {
            (BOAT_MIN, BOAT_MAX)
        } else {
            (LAND_MIN, LAND_MAX)
        }
    }
}

fn horizontal(position: Vec3) -> Vec2 {
    Vec2::new(position.x, position.z)
}

/// Column and row of a bed; the planters stand in a column to the west of the garden.
fn legacy_cell(index: usize) -> IVec2 {
    if index < FIELD_BEDS {
        IVec2::new((index % 3) as i32, (index / 3) as i32)
    } else if raised(index) {
        IVec2::new(-1, (index - FIELD_BEDS) as i32)
    } else {
        let n = (index - BASE_BEDS) as i32;
        let first = FIRST_FIELD as i32;
        if n < first {
            return IVec2::new(n % 8 - 5, n / 8 + 3);
        }
        // Around the first field: six beds beside each of its rows, then whole rows below.
        let m = n - first;
        if m < 36 {
            let k = m % 6;
            IVec2::new(if k < 5 { k - 10 } else { 3 }, m / 6 + 3)
        } else {
            IVec2::new((m - 36) % 14 - 10, (m - 36) / 14 + 9)
        }
    }
}

// Old snapshots are indexed by planting order. Append unused cells without renumbering any bed.
struct Field {
    cells: Vec<IVec2>,
    by_cell: std::collections::HashMap<IVec2, usize>,
    active: Vec<bool>,
}

static FIELD: std::sync::LazyLock<Field> =
    std::sync::LazyLock::new(|| make_field(crate::world::town::fields()));

fn make_field(areas: Option<&[crate::world::town::PlantingArea]>) -> Field {
    let mut cells = vec![IVec2::ZERO; BEDS];
    let mut beds = [usize::MAX; HOME_BEDS];
    for (i, cell) in cells.iter_mut().take(LEGACY_BEDS).enumerate() {
        *cell = legacy_cell(i);
        let at = *cell - CORNER;
        beds[at.y as usize * SIDE + at.x as usize] = i;
    }
    let mut next = LEGACY_BEDS;
    for (slot, bed) in beds.iter_mut().enumerate() {
        if *bed == usize::MAX {
            *bed = next;
            cells[next] = CORNER + IVec2::new((slot % SIDE) as i32, (slot / SIDE) as i32);
            next += 1;
        }
    }
    for (slot, cell) in cells.iter_mut().skip(HOME_BEDS).enumerate() {
        *cell = MEADOW_CORNER + IVec2::new((slot % SIDE) as i32, (slot / SIDE) as i32);
    }
    if let Some(areas) = areas {
        let mut used: std::collections::HashSet<_> = cells.iter().copied().collect();
        for area in areas {
            let half = Vec2::new(area.width, area.depth) / 2.0;
            let low = grid::cell_at(Vec2::from(area.at) - half - PLOT_ORIGIN) - IVec2::ONE;
            let high = grid::cell_at(Vec2::from(area.at) + half - PLOT_ORIGIN) + IVec2::ONE;
            for y in low.y..=high.y {
                for x in low.x..=high.x {
                    let cell = IVec2::new(x, y);
                    let at = PLOT_ORIGIN + grid::center(cell);
                    if area.contains(at)
                        && at.cmpge(LAND_MIN.xz()).all()
                        && at.cmple(LAND_MAX.xz()).all()
                        && at.x < bank(at.y) - 0.8
                        && at.distance(POND) > POND_RADIUS + 0.6
                        && used.insert(cell)
                    {
                        cells.push(cell);
                    }
                }
            }
        }
    }
    let active = cells
        .iter()
        .enumerate()
        .map(|(i, cell)| {
            raised(i)
                || areas.is_none_or(|areas| {
                    areas
                        .iter()
                        .any(|a| a.contains(PLOT_ORIGIN + grid::center(*cell)))
                })
        })
        .collect();
    let by_cell = cells
        .iter()
        .copied()
        .enumerate()
        .map(|(i, c)| (c, i))
        .collect();
    Field {
        cells,
        by_cell,
        active,
    }
}

fn plot_cell(index: usize) -> IVec2 {
    FIELD.cells[index]
}

fn bed_count() -> usize {
    FIELD.cells.len()
}

fn bed_at(cell: IVec2) -> Option<usize> {
    FIELD
        .by_cell
        .get(&cell)
        .copied()
        .filter(|i| FIELD.active[*i])
}

fn plot_center(index: usize) -> Vec2 {
    let cell = plot_cell(index);
    // A walking gap separates the planters from the dug ground.
    let gap = if raised(index) { -0.15 } else { 0.0 };
    PLOT_ORIGIN + grid::center(cell) + Vec2::new(gap, 0.0)
}

/// The beds touching `bed`.
fn neighbours(bed: usize) -> impl Iterator<Item = usize> + Clone {
    grid::around(plot_cell(bed)).into_iter().filter_map(bed_at)
}

/// How high a bed's soil stands.
/// The middle of a bed, in world metres.
pub(crate) fn bed_middle(index: usize) -> Vec2 {
    plot_center(index)
}

fn bed_top(index: usize) -> f32 {
    if raised(index) { 0.48 } else { 0.06 }
}

pub(crate) fn plot_at(point: Vec2) -> Option<usize> {
    let bed = bed_at(grid::cell_at(point - PLOT_ORIGIN))?;
    std::iter::once(bed)
        .chain(neighbours(bed).filter(|i| raised(*i)))
        .find(|index| grid::reach(point - plot_center(*index)) <= BED_HALF)
}

/// Signed distance in metres from nearby worked soil, including the field's outer edge.
pub(crate) fn worked_edge(point: Vec2, worked: impl Fn(usize) -> bool) -> f32 {
    let cell = grid::cell_at(point - PLOT_ORIGIN);
    std::iter::once(cell)
        .chain(grid::around(cell))
        .filter_map(bed_at)
        .filter(|&bed| worked(bed))
        .map(|bed| grid::reach(point - plot_center(bed)) - BED_HALF)
        .fold(f32::INFINITY, f32::min)
}

/// A HUD button pressed while a swing is under way, for `interact` to act on once it lands.
#[derive(Default)]
pub(crate) struct Pending(Option<Command>);

#[derive(Clone, Copy)]
enum Command {
    /// Sit on the bench clicked: the middle of its seat and the way it faces.
    Bench(Vec2, Vec2),
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Upgrade(skills::Kind),
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    UpgradeTower,
    Build,
    /// The page's Build button: opens on the outdoor decoration catalogue.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    BuildDecor,
    /// The temporary bottom-right Remove button.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    RemoveMode,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Choose(builder::Choice),
    Camera,
    Tool(usize),
    Work,
    Visit(usize),
    Sleep,
    Rest,
    StayUp,
    Forage,
    Sail,
    Helm(sailing::Order),
    NextBoat,
    EditBoat,
    Dive,
    Stand,
    Design(shop::Action),
    Buy(Crop),
    BuyPlanter,
    BuyIrrigator,
    BuyCover(habitat::Cover),
    NextStrain,
    Pack(Package),
    Sell,
    SellProducts,
    Bike,
    Customize(bikes::Change),
    Sit,
    Chill(Leisure),
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Eat(usize),
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Roll(usize),
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Light(usize),
    Crawl,
    Climb,
    Decorate,
    Rotate,
    RotateBack,
    /// Builds a storey up or down: a house's floor, walls and roof go on that one.
    Storey(i8),
    Undo,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Copy,
    /// Swaps the ground brush for drawing roads.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Road,
    PutAway,
    Cancel,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Pick(home::Item),
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    PickYard(yard::Item),
    Step(isize),
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    SetDown,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Finish(usize, usize),
    NextFinish(usize),
    Remove,
    StepYard(isize),
    Coop(coop::CoopAction),
    Nursery(nursery::Action),
    Lab(lab::Action),
    AddStep,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Cook(cooking::Order),
    Walk(Vec2),
    Approach(Place),
}

#[cfg(target_arch = "wasm32")]
fn strain(index: &str) -> Option<usize> {
    index.parse().ok().filter(|index| *index < Crop::COUNT)
}

#[cfg(target_arch = "wasm32")]
fn web_command() -> Option<Command> {
    let root = web_sys::window()?
        .document()?
        .get_element_by_id("farm-ui")?;
    let command = root.get_attribute("data-command")?;
    root.remove_attribute("data-command").ok()?;
    match command.as_str() {
        "camera" => Some(Command::Camera),
        "up-tower" => Some(Command::UpgradeTower),
        name if name.starts_with("up-") => skills::Kind::ALL
            .into_iter()
            .find(|kind| kind.key() == &name[3..])
            .map(Command::Upgrade),
        "build" => Some(Command::Build),
        "build-decor" => Some(Command::BuildDecor),
        "remove-mode" => Some(Command::RemoveMode),
        "build-prev" => Some(Command::Step(-1)),
        "build-next" => Some(Command::Step(1)),
        "work" => Some(Command::Work),
        "rest" => Some(Command::Rest),
        "stay-up" => Some(Command::StayUp),
        "sleep" => Some(Command::Sleep),
        "forage" => Some(Command::Forage),
        "sail" => Some(Command::Sail),
        "faster" => Some(Command::Helm(sailing::Order::Shift(1))),
        "slower" => Some(Command::Helm(sailing::Order::Shift(-1))),
        "stop" => Some(Command::Helm(sailing::Order::Stop)),
        "pilot" => Some(Command::Helm(sailing::Order::Pilot)),
        "next-boat" => Some(Command::NextBoat),
        "edit-boat" => Some(Command::EditBoat),
        "dive" => Some(Command::Dive),
        "stand" => Some(Command::Stand),
        "design" => Some(Command::Design(shop::Action::Toggle)),
        "category-prev" => Some(Command::Design(shop::Action::Category(-1))),
        "category-next" => Some(Command::Design(shop::Action::Category(1))),
        "item-prev" => Some(Command::Design(shop::Action::Item(-1))),
        "item-next" => Some(Command::Design(shop::Action::Item(1))),
        "install" => Some(Command::Design(shop::Action::Install)),
        "design-trade" => Some(Command::Design(shop::Action::Trade)),
        "store-item" => Some(Command::Design(shop::Action::Store)),
        "sell" => Some(Command::Sell),
        "sell-products" => Some(Command::SellProducts),
        "roll-product" => Some(Command::Roll(usize::MAX)),
        "cook-grill" => Some(Command::Cook(cooking::Order::Start(cooking::Method::Grill))),
        "cook-soup" => Some(Command::Cook(cooking::Order::Start(cooking::Method::Soup))),
        "cook-tend" => Some(Command::Cook(cooking::Order::Tend)),
        "cook-close" => Some(Command::Cook(cooking::Order::Close)),
        name if name.starts_with("cook-fish-") => name[10..]
            .parse()
            .ok()
            .map(|species| Command::Cook(cooking::Order::Pick(species))),
        "bike" => Some(Command::Bike),
        "bike-frame" => Some(Command::Customize(bikes::Change::Frame)),
        "bike-paint" => Some(Command::Customize(bikes::Change::Paint)),
        "bike-basket" => Some(Command::Customize(bikes::Change::Basket)),
        "bike-upgrade" => Some(Command::Customize(bikes::Change::Upgrade)),
        "sit" => Some(Command::Sit),
        name if name.starts_with("roll-") => strain(&name[5..]).map(Command::Roll),
        name if name.starts_with("eat-") => name[4..].parse().ok().map(Command::Eat),
        name if name.starts_with("smoke-") => strain(&name[6..]).map(Command::Light),
        "music" => Some(Command::Chill(Leisure::Music)),
        "relax" => Some(Command::Chill(Leisure::Relax)),
        "joint" => Some(Command::Chill(Leisure::Joint)),
        "bong" => Some(Command::Chill(Leisure::Bong)),
        "gravity" => Some(Command::Chill(Leisure::Gravity)),
        "crawl" => Some(Command::Crawl),
        "climb" => Some(Command::Climb),
        "next-strain" => Some(Command::NextStrain),
        "pack-bag" => Some(Command::Pack(Package::Bag)),
        "pack-jar" => Some(Command::Pack(Package::Jar)),
        "buy-chicken" => Some(Command::Coop(coop::CoopAction::Buy)),
        "feed-chickens" => Some(Command::Coop(coop::CoopAction::Feed)),
        "collect-eggs" => Some(Command::Coop(coop::CoopAction::Collect)),
        "buy-radish" => Some(Command::Buy(Crop::Radish)),
        "buy-bean" => Some(Command::Buy(Crop::Bean)),
        "buy-tomato" => Some(Command::Buy(Crop::Tomato)),
        "buy-tide-citrus" => Some(Command::Buy(Crop::TideCitrus)),
        "buy-berry-hollow" => Some(Command::Buy(Crop::BerryHollow)),
        "buy-pine-ridge" => Some(Command::Buy(Crop::PineRidge)),
        "buy-filipino" => Some(Command::Buy(Crop::Filipino)),
        "buy-hang-krarok" => Some(Command::Buy(Crop::HangKrarok)),
        "buy-planter" => Some(Command::BuyPlanter),
        "buy-irrigator" => Some(Command::BuyIrrigator),
        "buy-flowers" => Some(Command::BuyCover(habitat::Cover::Flowers)),
        "buy-hedge" => Some(Command::BuyCover(habitat::Cover::Hedge)),
        "enter" => Some(Command::Forage),
        "decorate" => Some(Command::Decorate),
        "rotate" => Some(Command::Rotate),
        "build-clear" => Some(Command::Choose(builder::Choice::Clear)),
        "build-select" => Some(Command::Choose(builder::Choice::Select)),
        "build-road" => Some(Command::Road),
        "rotate-back" => Some(Command::RotateBack),
        "storey-up" => Some(Command::Storey(1)),
        "storey-down" => Some(Command::Storey(-1)),
        "undo" => Some(Command::Undo),
        "copy" => Some(Command::Copy),
        name if name.starts_with("build-") => name[6..]
            .parse::<usize>()
            .ok()
            .and_then(builder::Choice::at)
            .map(Command::Choose),
        "put-away" => Some(Command::PutAway),
        name if name.starts_with("pick-") => name[5..]
            .parse::<usize>()
            .ok()
            .and_then(home::Item::at)
            .map(Command::Pick),
        name if name.starts_with("yard-") => name[5..]
            .parse::<usize>()
            .ok()
            .and_then(yard::Item::at)
            .map(Command::PickYard),
        "remove" => Some(Command::Remove),
        "terrace-upgrade" => Some(Command::AddStep),
        "lab-breed" => Some(Command::Lab(lab::Action::Breed)),
        "lab-close" => Some(Command::Lab(lab::Action::Close)),
        name if name.starts_with("lab-") => {
            let (what, index) = name[4..].split_once('-')?;
            if what == "put" {
                let (pot, strain) = index.split_once('-')?;
                let put = lab::Action::Put(pot.parse().ok()?, strain.parse().ok()?);
                return Some(Command::Lab(put));
            }
            let index = index.parse().ok()?;
            Some(Command::Lab(match what {
                "seed" => lab::Action::Seed(index),
                "mix" => lab::Action::Mix(index),
                "pot" => lab::Action::Pot(index),
                "dish" => lab::Action::Dish(index),
                _ => return None,
            }))
        }
        "nursery-upgrade" => Some(Command::Nursery(nursery::Action::Upgrade)),
        "nursery-roof" => Some(Command::Nursery(nursery::Action::Roof)),
        "nursery-trim" => Some(Command::Nursery(nursery::Action::Trim)),
        "nursery-addon-0" => Some(Command::Nursery(nursery::Action::Addon(0))),
        "nursery-addon-1" => Some(Command::Nursery(nursery::Action::Addon(1))),
        "nursery-addon-2" => Some(Command::Nursery(nursery::Action::Addon(2))),
        "yard-prev" => Some(Command::StepYard(-1)),
        "yard-next" => Some(Command::StepYard(1)),
        "set-down" => Some(Command::SetDown),
        "yard-place" => Some(Command::SetDown),
        "floor-0" => Some(Command::Finish(0, 0)),
        "floor-1" => Some(Command::Finish(0, 1)),
        "walls-0" => Some(Command::Finish(1, 0)),
        "walls-1" => Some(Command::Finish(1, 1)),
        _ => command
            .parse::<usize>()
            .ok()
            .filter(|i| *i < Tool::ALL.len())
            .map(Command::Tool),
    }
}

/// Whether the page's F button is held down.
#[cfg(target_arch = "wasm32")]
fn web_holding() -> bool {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("farm-ui"))
        .is_some_and(|root| root.has_attribute("data-hold"))
}

#[cfg(not(target_arch = "wasm32"))]
fn web_holding() -> bool {
    false
}

#[cfg(not(target_arch = "wasm32"))]
fn web_command() -> Option<Command> {
    None
}

/// Sits down: on the bench within reach, the one whose middle is at `on` if that is given, or
/// else on the ground. Standing up again puts the farmer back where they were, which is always
/// clear ground.
fn sit_down(
    player: &mut Player,
    transform: &mut Transform,
    seats: &Query<(&GlobalTransform, &Seat)>,
    on: Option<Vec2>,
) {
    let from = horizontal(transform.translation);
    player.sit(true);
    let placed = seats
        .iter()
        .map(|(place, seat)| (place.compute_transform(), seat))
        .filter(|(place, _)| on.is_none_or(|on| on.distance(horizontal(place.translation)) < 0.1));
    if let Some(rest) = visual::seat_near(placed, from) {
        (transform.translation.x, transform.translation.z) = (rest.at.x, rest.at.y);
        transform.rotation = Quat::from_rotation_y(rest.yaw);
        player.stop();
        player.take_seat(rest, from);
    }
}

/// The pastime whose number key was just pressed.
fn pastime(keys: &ButtonInput<KeyCode>) -> Option<Command> {
    [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
    ]
    .into_iter()
    .zip(Leisure::ALL)
    .find(|(key, _)| keys.just_pressed(*key))
    .map(|(_, what)| Command::Chill(what))
}

/// Whether the pointer is on the farmer sitting at `at`, where a press belongs to the wheel.
fn on_farmer(ray: Ray3d, at: Vec2) -> bool {
    pointer::entry(ray, at, Vec2::splat(0.4), 1.5).is_some()
}

/// Whether someone at `from` can sit straight down on the bench at `at`, or is on it.
fn beside(from: Vec2, at: Vec2, front: Vec2, within: f32) -> bool {
    let side = front.perp();
    let along = side * (from - at).dot(side).clamp(-0.5, 0.5);
    from.distance(at + along) < within
}

/// Where to walk to before sitting on a bench `half` long either way, best first. A bed is
/// got into from the side, `long` being how far it reaches to its foot.
fn bench_approaches(at: Vec2, front: Vec2, half: f32, long: f32) -> Vec<Vec2> {
    let side = front.perp() * (half * 2.0 + 0.05).max(1.2);
    let ends = [
        at + front * (long + 0.65),
        at + front * (long + 0.9),
        at - front * (long + 0.65),
    ];
    let sides = [long * 0.5, -long * 0.5]
        .into_iter()
        .flat_map(|along| [side, -side].map(|side| at + side + front * along));
    if long > 0.0 {
        sides.chain(ends).collect()
    } else {
        let [near, further, behind] = ends;
        [near, further]
            .into_iter()
            .chain(sides.take(2))
            .chain([behind])
            .collect()
    }
}

/// A click on a bench: sit if it is at hand, or else walk over and then sit.
fn take_bench(
    farm: &mut Farm,
    player: &mut Player,
    transform: &mut Transform,
    seats: &Query<(&GlobalTransform, &Seat)>,
    at: Vec2,
    front: Vec2,
) {
    let from = horizontal(transform.translation);
    let (half, long) = seats
        .iter()
        .map(|(place, seat)| (place.compute_transform(), seat))
        .find(|(place, _)| horizontal(place.translation).distance(at) < 0.1)
        .map_or((0.0, 0.0), |(place, seat)| {
            let long = seat.bed.unwrap_or(0.0);
            (seat.half * place.scale.x, long * place.scale.z)
        });
    if beside(from, at, front, 1.0) {
        farm.message = "";
        sit_down(player, transform, seats, Some(at));
    } else if bench_approaches(at, front, half, long)
        .into_iter()
        .any(|to| farm.walk(from, to))
    {
        farm.errand = Some(Command::Bench(at, front));
    } else {
        farm.message = "Clear a way there first.";
    }
}

// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
pub(crate) fn interact(
    #[cfg(not(target_arch = "wasm32"))] hud: Option<Res<hud::Hud>>,
    mut farm: ResMut<Farm>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Option<Res<Touches>>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<YardCamera>>,
    mut player: Query<(&mut Transform, &mut Player)>,
    mut burst: ResMut<Burst>,
    wheel: Option<Res<bevy::input::mouse::AccumulatedMouseScroll>>,
    seats: Query<(&GlobalTransform, &Seat)>,
    // A click made during a swing, kept for the moment it ends: `Some(None)` for the mouse,
    // `Some(Some(at))` for a touch.
    mut queued: Local<Option<Option<Vec2>>>,
    // A HUD button pressed during a swing, kept the same way.
    mut queued_button: Local<Pending>,
    daylight: Option<Res<crate::world::Daylight>>,
) {
    let Ok((mut transform, mut player)) = player.single_mut() else {
        return;
    };
    let mut location = horizontal(transform.translation);
    let web = web_command();
    #[cfg(not(target_arch = "wasm32"))]
    let web = if let Some(hud) = hud.as_deref().filter(|h| h.captured) {
        *queued = None;
        queued_button.0 = None;
        let Some(action) = hud.action else { return };
        Some(action)
    } else {
        web
    };
    let web = web.or_else(|| keys.just_pressed(KeyCode::KeyR).then_some(Command::Camera));
    if farm.day_ending {
        let choice = web.or_else(|| {
            if cfg!(target_arch = "wasm32") {
                None
            } else if keys.just_pressed(KeyCode::Enter) {
                Some(Command::Rest)
            } else if keys.just_pressed(KeyCode::Escape) {
                Some(Command::StayUp)
            } else {
                None
            }
        });
        if let Some(choice) = choice {
            farm.answer_card(choice);
        }
        return;
    }
    if matches!(web, Some(Command::Rest | Command::StayUp)) {
        return;
    }
    // Tools are upgraded from the backpack, wherever the farmer is.
    if let Some(Command::Upgrade(kind)) = web {
        farm.upgrade(kind);
        return;
    }
    if farm.boat_preview.is_some() {
        farm.design_input(web, &keys);
        return;
    }
    if farm.bench {
        let action = match web {
            Some(Command::Lab(action)) => Some(action),
            _ => [
                (KeyCode::KeyU, lab::Action::Next(0)),
                (KeyCode::KeyG, lab::Action::Next(1)),
                (KeyCode::Digit1, lab::Action::Mix(0)),
                (KeyCode::Digit2, lab::Action::Mix(1)),
                (KeyCode::Digit3, lab::Action::Mix(2)),
                (KeyCode::Digit4, lab::Action::Mix(3)),
                (KeyCode::Digit5, lab::Action::Mix(4)),
                (KeyCode::KeyF, lab::Action::Breed),
                (KeyCode::Escape, lab::Action::Close),
                // Walking off leaves the table too.
                (KeyCode::KeyW, lab::Action::Close),
                (KeyCode::KeyA, lab::Action::Close),
                (KeyCode::KeyS, lab::Action::Close),
                (KeyCode::KeyD, lab::Action::Close),
            ]
            .into_iter()
            .find(|(key, _)| keys.just_pressed(*key))
            .map(|(_, action)| action),
        };
        if let Some(action) = action {
            farm.lab_action(action);
            if matches!(action, lab::Action::Close) {
                farm.bench = false;
            }
        }
        return;
    }
    if farm.is_indoors() {
        let command = web
            .filter(|command| !matches!(command, Command::Camera))
            .or_else(|| {
                [
                    (KeyCode::KeyF, Command::Forage),
                    (KeyCode::KeyT, Command::Sit),
                    (KeyCode::KeyL, Command::Decorate),
                    (KeyCode::KeyE, Command::Work),
                    (KeyCode::KeyR, Command::Rotate),
                    (KeyCode::KeyX, Command::PutAway),
                    (KeyCode::Escape, Command::Cancel),
                    (KeyCode::BracketLeft, Command::Step(-1)),
                    (KeyCode::BracketRight, Command::Step(1)),
                    (KeyCode::Comma, Command::StepYard(-1)),
                    (KeyCode::Period, Command::StepYard(1)),
                    (KeyCode::KeyG, Command::NextFinish(0)),
                    (KeyCode::KeyH, Command::NextFinish(1)),
                ]
                .into_iter()
                .find(|(key, _)| keys.just_pressed(*key))
                .map(|(_, command)| command)
            });
        let touch = touches.and_then(|touches| {
            touches
                .iter_just_pressed()
                .next()
                .map(|touch| touch.position())
        });
        let pointed = if (mouse.just_pressed(MouseButton::Left) || touch.is_some())
            && command.is_none()
            && let (Ok(window), Ok((camera, camera_transform))) =
                (windows.single(), cameras.single())
        {
            pointer::ray(window, camera, camera_transform, touch).map(|ray| (ray, touch.is_some()))
        } else {
            None
        };
        let steering = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD]
            .iter()
            .any(|key| keys.pressed(*key));
        if !farm.path.is_empty() {
            if steering {
                farm.halt();
            } else {
                match farm.follow(location) {
                    Some(Command::Bench(at, _)) => {
                        sit_down(&mut player, &mut transform, &seats, Some(at));
                    }
                    Some(Command::Forage) => farm.tend_table(location),
                    _ => (),
                }
            }
        }
        if farm.restless() {
            let moving = player.velocity().length() > 0.1;
            farm.tick_leisure(player.sitting(), moving, time.delta_secs());
        }
        let command = command.or_else(|| {
            let resting = player.sitting() && !farm.decorating();
            pastime(&keys).filter(|_| resting)
        });
        match command {
            Some(Command::Chill(what)) => return farm.unwind(what, &mut player),
            Some(Command::Light(strain)) => return farm.light(strain, &mut player),
            _ => (),
        }
        // Checked first so an idle room is not marked changed every frame.
        if command.is_some() || pointed.is_some() {
            let bench = pointed.filter(|_| !farm.decorating()).and_then(|(ray, _)| {
                let seats = seats
                    .iter()
                    .map(|(place, seat)| (place.compute_transform(), seat));
                pointer::bench(ray, seats)
            });
            if let Some((_, Pick::Bench { at, front, .. })) = bench {
                let here = player.lying_at().unwrap_or(location);
                if !(player.seated() && beside(here, at, front, 0.3)) {
                    farm.halt();
                    player.leave_seat(&mut transform);
                    player.sit(false);
                    take_bench(&mut farm, &mut player, &mut transform, &seats, at, front);
                }
                return;
            }
            if pointed.is_some() && !farm.decorating() {
                player.leave_seat(&mut transform);
                player.sit(false);
            }
            if matches!(command, Some(Command::Sit)) && !player.sitting() {
                player.crawl(false);
                sit_down(&mut player, &mut transform, &seats, None);
                return;
            }
            if matches!(
                command,
                Some(Command::Forage | Command::Decorate | Command::Sit)
            ) {
                player.leave_seat(&mut transform);
                player.sit(false);
                player.crawl(false);
            }
            farm.indoor_input(command, pointed, &mut transform, &mut player);
        }
        return;
    }
    // The farm grounds: place what the work table gave the farmer, or rearrange what is
    // already standing. This takes the press before the walking and building systems.
    if !farm.sailing && !farm.is_diving() && !farm.shopping {
        let arranging = matches!(web, Some(Command::Decorate)) || keys.just_pressed(KeyCode::KeyL);
        if arranging
            && !farm.arranging_yard()
            && farm.building.is_none()
            && location.distance(dock_at()) >= 1.25
        {
            farm.toggle_yard_mode();
            return;
        }
        // Building takes over from rearranging.
        if farm.arranging_yard()
            && (matches!(
                web,
                Some(
                    Command::Build | Command::BuildDecor | Command::RemoveMode | Command::Choose(_)
                )
            ) || keys.just_pressed(KeyCode::KeyP))
        {
            farm.cancel_yard();
            farm.yard_mode = false;
        }
        if farm.arranging_yard() {
            let held = |a, b| keys.pressed(a) || keys.pressed(b);
            let shift = held(KeyCode::ShiftLeft, KeyCode::ShiftRight);
            let ctrl = held(KeyCode::ControlLeft, KeyCode::ControlRight)
                || held(KeyCode::SuperLeft, KeyCode::SuperRight);
            let command = web
                .filter(|command| !matches!(command, Command::Camera))
                .or_else(|| (ctrl && keys.just_pressed(KeyCode::KeyZ)).then_some(Command::Undo))
                .or_else(|| {
                    (shift && keys.just_pressed(KeyCode::KeyR)).then_some(Command::RotateBack)
                })
                .or_else(|| {
                    [
                        (KeyCode::KeyL, Command::Decorate),
                        (KeyCode::KeyR, Command::Rotate),
                        (KeyCode::KeyX, Command::PutAway),
                        (KeyCode::Delete, Command::Remove),
                        (KeyCode::Escape, Command::Cancel),
                        (KeyCode::KeyF, Command::Forage),
                        (KeyCode::KeyE, Command::SetDown),
                        (KeyCode::Enter, Command::SetDown),
                    ]
                    .into_iter()
                    .find(|(key, _)| keys.just_pressed(*key))
                    .map(|(_, command)| command)
                });
            let touch = touches.and_then(|touches| {
                touches
                    .iter_just_pressed()
                    .next()
                    .map(|touch| touch.position())
            });
            let pointed = if (mouse.just_pressed(MouseButton::Left) || touch.is_some())
                && command.is_none()
                && let (Ok(window), Ok((camera, camera_transform))) =
                    (windows.single(), cameras.single())
            {
                pointer::ray(window, camera, camera_transform, touch)
                    .map(|ray| (ray, touch.is_some()))
            } else {
                None
            };
            farm.yard_input(command, pointed, &mut transform, &mut player);
            return;
        }
        // The page's Build button and the temporary Remove tool work from the grounds
        // even while the fire's cooking panel is up.
        match web {
            Some(Command::Road) => {
                farm.toggle_road();
                return;
            }
            Some(Command::Build) => {
                farm.close_kitchen();
                farm.toggle_build();
                return;
            }
            Some(Command::BuildDecor) => {
                farm.close_kitchen();
                farm.toggle_build_decor();
                return;
            }
            Some(Command::RemoveMode) => {
                farm.close_kitchen();
                farm.toggle_remove_mode();
                return;
            }
            _ => (),
        }
    }
    if matches!(web, Some(Command::Camera)) {
        farm.close_view = !farm.close_view;
    }
    if farm.is_diving() {
        let command = web.or_else(|| {
            if keys.just_pressed(KeyCode::KeyV) {
                Some(Command::Dive)
            } else if keys.just_pressed(KeyCode::KeyF) {
                Some(Command::Forage)
            } else {
                None
            }
        });
        let steering = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD]
            .iter()
            .any(|key| keys.pressed(*key));
        if steering && !farm.path.is_empty() {
            farm.halt();
        }
        let touch = touches.and_then(|touches| {
            touches
                .iter_just_pressed()
                .next()
                .map(|touch| touch.position())
        });
        if (mouse.just_pressed(MouseButton::Left) || touch.is_some())
            && command.is_none()
            && let (Ok(window), Ok((camera, camera_transform))) =
                (windows.single(), cameras.single())
            && let Some(ray) = pointer::ray(window, camera, camera_transform, touch)
            && let Some(to) = farm.swim_target(ray)
        {
            farm.swim_to(to);
        }
        let arrived = if farm.path.is_empty() {
            None
        } else {
            farm.follow(location)
        };
        match command.or(arrived) {
            Some(Command::Dive) => {
                if farm.toggle_dive(&mut transform) {
                    player.stop();
                }
            }
            Some(Command::Forage) => farm.collect_find(location),
            _ => (),
        }
        return;
    }
    let stand_near = !farm.sailing
        && (location.distance(stand_at()) < 1.5 || near_greenhouse(&farm.sites, location));
    let shop_key = if location.distance(stand_at()) < 1.5 {
        "stand"
    } else {
        "greenhouse"
    };
    let shop_open = crate::world::town::activity().shop_open(
        shop_key,
        daylight.as_ref().map_or(480, |light| light.minute),
    );
    let stand_in_reach = stand_near && shop_open;
    if farm.shopping && !stand_in_reach {
        farm.shopping = false;
        farm.preview = None;
        farm.message = if stand_near && !shop_open {
            "Closed for now."
        } else {
            ""
        };
    }
    let now = time.elapsed_secs();
    if farm.kitchen {
        let building = keys.just_pressed(KeyCode::KeyP);
        let walking = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD]
            .iter()
            .any(|key| keys.pressed(*key));
        if building || walking || farm.sailing || !Farm::near_fire(location) {
            farm.close_kitchen();
            if building {
                farm.toggle_build();
                return;
            }
        } else if farm.cooking.is_some() {
            if keys.just_pressed(KeyCode::Escape)
                || matches!(web, Some(Command::Cook(cooking::Order::Close)))
            {
                farm.kitchen_order(cooking::Order::Close);
                return;
            }
            let pressed = keys.any_pressed([KeyCode::Space, KeyCode::KeyF, KeyCode::KeyE])
                || matches!(web, Some(Command::Cook(cooking::Order::Tend)));
            #[cfg(not(target_arch = "wasm32"))]
            let pressed = pressed
                || mouse.pressed(MouseButton::Left)
                || touches
                    .as_ref()
                    .is_some_and(|touches| touches.iter().next().is_some());
            farm.update_cooking(time.delta_secs(), pressed, now);
            // The camera comes in on the cook.
            farm.tick_leisure(false, false, time.delta_secs());
            return;
        } else {
            let order = match web {
                Some(Command::Cook(order)) => Some(order),
                _ if keys.just_pressed(KeyCode::Escape) => Some(cooking::Order::Close),
                _ if keys.just_pressed(KeyCode::KeyE) => {
                    Some(cooking::Order::Start(cooking::Method::Grill))
                }
                _ if keys.just_pressed(KeyCode::KeyQ) => {
                    Some(cooking::Order::Start(cooking::Method::Soup))
                }
                _ => None,
            };
            if keys.just_pressed(KeyCode::ArrowLeft) {
                farm.step_fish(-1);
                return;
            }
            if keys.just_pressed(KeyCode::ArrowRight) {
                farm.step_fish(1);
                return;
            }
            if let Some(order) = order {
                farm.kitchen_order(order);
                if let Some(at) = farm.cook_spot() {
                    player.stop();
                    player.sit(false);
                    (transform.translation.x, transform.translation.z) = (at.x, at.y);
                    transform.rotation = Quat::IDENTITY;
                }
                return;
            }
            // Anything else puts the choices away and carries on as asked.
            if web.is_some()
                || keys.get_just_pressed().next().is_some()
                || mouse.just_pressed(MouseButton::Left)
            {
                farm.close_kitchen();
            }
        }
    }
    // With something on the line the mouse, or a finger on the water, hooks and reels.
    let on_line = farm.on_the_line(now);
    let holding = keys.pressed(KeyCode::KeyF)
        || web_holding()
        || on_line
            && (mouse.pressed(MouseButton::Left)
                || touches
                    .as_ref()
                    .is_some_and(|touches| touches.iter().next().is_some()));
    // While winding up, the throw follows the mouse, or a second finger on the water.
    let finger = touches
        .as_ref()
        .and_then(|touches| touches.iter().next().map(|touch| touch.position()));
    if farm.wind_up(now).is_some()
        && let (Ok(window), Ok((camera, camera_transform))) = (windows.single(), cameras.single())
        && let Some(ray) = pointer::ray(window, camera, camera_transform, finger)
        && ray.direction.y < -0.01
    {
        let spot = ray.get_point((shore::WATER_LEVEL - ray.origin.y) / ray.direction.y);
        let toward = horizontal(spot) - location;
        let water = spot.x > shore::coast(spot.z) || near_pond(horizontal(spot));
        if water && toward.length() > 0.8 && farm.aim_cast(toward) && !farm.sailing {
            transform.rotation = Quat::from_rotation_y(toward.x.atan2(toward.y));
        }
    }
    if farm.cast.is_some() {
        let sailing = farm.sailing;
        farm.update_fishing(location, sailing, now, holding);
    }
    if on_line
        && farm.on_the_line(now)
        && (mouse.just_pressed(MouseButton::Left)
            || touches
                .as_ref()
                .is_some_and(|touches| touches.iter_just_pressed().next().is_some()))
    {
        let sailing = farm.sailing;
        farm.fish_at(location, sailing, now);
    }

    let moving = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD]
        .iter()
        .any(|key| keys.pressed(*key));
    if moving {
        farm.interrupt_job();
        *queued = None;
        queued_button.0 = None;
    }
    let errand = if farm.path.is_empty() && farm.errand.is_none() {
        None
    } else {
        farm.follow(location)
    };
    // Checked first so an idle farm is not marked changed every frame.
    let obstacle = farm.job_obstacle();
    if farm.job.is_some()
        && let Some((tool, bed)) = farm.advance_job(location, time.delta_secs())
    {
        burst.job = Some((tool, bed));
        burst.cleared = obstacle;
    }
    if farm.struck.is_some() {
        burst.struck = farm.struck.take();
    }
    if farm.is_working() {
        // One click made during the swing is kept and acted on when it lands, so it is not dropped.
        let touched = touches.as_ref().and_then(|touches| {
            touches
                .iter_just_pressed()
                .next()
                .map(|touch| touch.position())
        });
        if web.is_some() {
            queued_button.0 = web;
        }
        if mouse.just_pressed(MouseButton::Left) {
            *queued = Some(None);
        } else if touched.is_some() {
            *queued = Some(touched);
        }
        // Or a joint lit beside the bed would freeze, with the camera still close in.
        if farm.restless() {
            farm.tick_leisure(player.sitting(), false, time.delta_secs());
        }
        return;
    }
    if moving && !farm.sailing {
        farm.aim(transform.translation, transform.rotation * Vec3::Z);
    }

    let replay = queued.take();
    let web = web.or(queued_button.0.take());
    let touch = touches
        .as_ref()
        .and_then(|touches| {
            touches
                .iter_just_pressed()
                .next()
                .map(|touch| touch.position())
        })
        .or(replay.flatten());
    let click = if (mouse.just_pressed(MouseButton::Left) || touch.is_some() || replay.is_some())
        && !farm.sailing
        && !farm.shopping
        && farm.cast.is_none()
        && let (Ok(window), Ok((camera, camera_transform))) = (windows.single(), cameras.single())
        && let Some(ray) = pointer::ray(window, camera, camera_transform, touch)
        && !(player.sitting() && on_farmer(ray, location))
    {
        let benches = seats
            .iter()
            .map(|(place, seat)| (place.compute_transform(), seat));
        pointer::pick(&farm, ray, benches).map(|pick| match pick {
            Pick::Bench { at, front, .. } => Command::Bench(at, front),
            Pick::Bed(bed) => Command::Visit(bed),
            Pick::Place(place) => Command::Approach(place),
            Pick::Ground(at) => Command::Walk(at),
        })
    } else {
        None
    };
    if farm.shopping && farm.design_input(web, &keys) {
        return;
    }
    let mut cursor = plot_cell(farm.target);
    for (key, direction) in [
        (KeyCode::ArrowLeft, IVec2::NEG_X),
        (KeyCode::ArrowRight, IVec2::X),
        (KeyCode::ArrowUp, IVec2::NEG_Y),
        (KeyCode::ArrowDown, IVec2::Y),
    ] {
        if keys.just_pressed(key) {
            cursor += direction;
            if let Some(bed) = bed_at(cursor).filter(|bed| farm.has_bed(*bed)) {
                farm.target = bed;
            } else {
                cursor = plot_cell(farm.target);
            }
        }
    }
    let tool = TOOL_KEYS
        .iter()
        .find(|(key, _)| keys.just_pressed(*key))
        .and_then(|(key, tool)| hotbar::tool(*key, *tool))
        .map(Command::Tool);
    if farm.shopping {
        let command = web.or_else(|| {
            if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyM) {
                Some(Command::Stand)
            } else if keys.just_pressed(KeyCode::KeyQ) {
                Some(Command::NextStrain)
            } else if keys.just_pressed(KeyCode::KeyZ) {
                Some(Command::Pack(Package::Bag))
            } else if keys.just_pressed(KeyCode::KeyJ) {
                Some(Command::Pack(Package::Jar))
            } else if keys.just_pressed(KeyCode::KeyX) {
                Some(if farm.buying_supplies {
                    Command::Sell
                } else {
                    Command::SellProducts
                })
            } else if keys.just_pressed(KeyCode::KeyP) {
                Some(Command::BuyPlanter)
            } else if keys.just_pressed(KeyCode::KeyO) {
                Some(Command::BuyIrrigator)
            } else if keys.just_pressed(KeyCode::KeyF) {
                Some(Command::BuyCover(habitat::Cover::Flowers))
            } else if keys.just_pressed(KeyCode::KeyH) {
                Some(Command::BuyCover(habitat::Cover::Hedge))
            } else {
                SEED_KEYS
                    .iter()
                    .position(|key| keys.just_pressed(*key))
                    .map(|index| Command::Buy(Crop::ALL[index]))
            }
        });
        match command {
            Some(Command::Buy(crop)) if farm.buying_supplies => farm.buy_seed(crop),
            Some(Command::BuyPlanter) if farm.buying_supplies => farm.buy_planter(),
            Some(Command::BuyIrrigator) if farm.buying_supplies => farm.buy_irrigator(),
            Some(Command::BuyCover(cover)) if farm.buying_supplies => farm.buy_cover(cover),
            Some(Command::Pack(package)) => farm.pack(package),
            Some(Command::Roll(_)) => {
                let strain = farm.packing;
                if farm.joints[strain] < u32::MAX {
                    farm.roll(strain);
                }
            }
            Some(Command::SellProducts) => farm.sell_products(),
            Some(Command::NextStrain) => {
                farm.packing = farm.next_known(Crop::ALL[farm.packing]) as usize;
                farm.message = "";
            }
            Some(Command::Sell) => {
                let coins = farm.market.coins;
                farm.sell_basket();
                burst.sale = farm
                    .market
                    .coins
                    .checked_sub(coins)
                    .filter(|gain| *gain > 0);
            }
            Some(Command::Stand) => {
                farm.shopping = false;
                farm.message = "";
            }
            _ => (),
        }
        return;
    }
    if !farm.sailing && player.climbing().is_none() {
        // R turns the piece in hand while building.
        let web = web
            .filter(|command| !matches!(command, Command::Camera) || farm.building.is_none())
            .or_else(|| keys.just_pressed(KeyCode::KeyP).then_some(Command::Build));
        match web {
            Some(Command::Road) => {
                farm.toggle_road();
                return;
            }
            Some(Command::Build) => {
                farm.toggle_build();
                return;
            }
            Some(Command::Choose(choice)) => {
                farm.choose(choice);
                return;
            }
            _ => (),
        }
        if farm.building.is_some() {
            let leaving = [KeyCode::KeyF, KeyCode::KeyM, KeyCode::KeyB, KeyCode::KeyN];
            if keys.any_just_pressed(leaving) || tool.is_some() {
                farm.building = None;
                farm.message = "";
            } else {
                let pointer = builder::Pointer::read(
                    &mouse,
                    touches.as_deref(),
                    wheel.as_deref(),
                    windows.single().ok(),
                    cameras.single().ok(),
                );
                farm.build_input(web, &keys, pointer, location);
                return;
            }
        }
    }
    // Checked first so an idle farm is not marked changed every frame.
    if farm.eating.is_some() {
        let standing = !player.sitting() && player.velocity().length() < 0.1;
        farm.tick_meal(standing, time.delta_secs());
    }
    if farm.restless() {
        farm.tick_leisure(
            player.sitting(),
            player.velocity().length() > 0.1,
            time.delta_secs(),
        );
    }
    // Sitting down, the number keys choose how to pass the time.
    let chill = pastime(&keys).filter(|_| player.sitting() || farm.leisure.is_some());
    // Beside the nursery, its keys come first.
    let works = (!farm.sailing && near_nursery(&farm.sites, location))
        .then(|| {
            [
                (KeyCode::KeyU, nursery::Action::Upgrade),
                (KeyCode::KeyC, nursery::Action::Roof),
                (KeyCode::KeyG, nursery::Action::Trim),
                (KeyCode::KeyH, nursery::Action::NextAddon),
            ]
            .into_iter()
            .find(|(key, _)| keys.just_pressed(*key))
            .map(|(_, action)| Command::Nursery(action))
        })
        .flatten();
    let works = works.or_else(|| {
        (!farm.sailing
            && seed_stop(&farm.sites, location) == Some(0)
            && keys.just_pressed(KeyCode::KeyU))
        .then_some(Command::AddStep)
    });
    let command = web.or(chill).or(tool).or(click).or(works).or_else(|| {
        if keys.just_pressed(KeyCode::KeyE) {
            Some(Command::Work)
        } else if keys.just_pressed(KeyCode::KeyN) {
            Some(Command::Sleep)
        } else if keys.just_pressed(KeyCode::KeyF) {
            Some(Command::Forage)
        } else if player.bike.is_some() && keys.just_pressed(KeyCode::Backslash) {
            Some(Command::Customize(
                if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
                    bikes::Change::Upgrade
                } else {
                    bikes::Change::Frame
                },
            ))
        } else if player.bike.is_some() && keys.just_pressed(KeyCode::Comma) {
            Some(Command::Customize(bikes::Change::Paint))
        } else if player.bike.is_some() && keys.just_pressed(KeyCode::Period) {
            Some(Command::Customize(bikes::Change::Basket))
        } else if keys.just_pressed(KeyCode::Slash) {
            Some(Command::Bike)
        } else if keys.just_pressed(KeyCode::KeyT) {
            Some(Command::Sit)
        } else if keys.just_pressed(KeyCode::KeyZ) {
            Some(Command::Crawl)
        } else if keys.just_pressed(KeyCode::KeyX) {
            Some(Command::Climb)
        } else if keys.just_pressed(KeyCode::KeyB) {
            Some(Command::Sail)
        } else if keys.just_pressed(KeyCode::KeyU) {
            Some(Command::NextBoat)
        } else if keys.just_pressed(KeyCode::KeyL) {
            Some(Command::EditBoat)
        } else if keys.just_pressed(KeyCode::KeyM) {
            Some(Command::Stand)
        } else if keys.just_pressed(KeyCode::KeyV) {
            Some(Command::Dive)
        } else if keys.just_pressed(KeyCode::KeyC) {
            Some(Command::Coop(coop::CoopAction::Buy))
        } else if keys.just_pressed(KeyCode::KeyG) {
            Some(Command::Coop(coop::CoopAction::Feed))
        } else if keys.just_pressed(KeyCode::KeyH) {
            Some(Command::Coop(coop::CoopAction::Collect))
        } else {
            None
        }
    });
    if let Some(Command::Roll(strain)) = command {
        farm.roll_up(strain, &mut player);
        return;
    }
    // A new order replaces whatever walk was under way.
    if command.is_some_and(|command| !matches!(command, Command::Camera | Command::Tool(_))) {
        farm.halt();
        farm.eating = None;
    }
    let Some(command) = command.or(errand) else {
        return;
    };
    // On the ladder the only thing to do is climb.
    if let Some(up) = player.climbing() {
        match command {
            Command::Climb => player.climb(!up),
            Command::Camera => (),
            _ => {
                farm.message = "Climb down first.";
                return;
            }
        }
        if !matches!(command, Command::Camera) {
            return;
        }
    }
    if matches!(command, Command::Bike | Command::Customize(_)) {
        if !farm.sailing && !farm.is_diving() && !farm.is_indoors() && !farm.is_working() {
            player.leave_seat(&mut transform);
            player.sit(false);
            player.crawl(false);
            farm.leisure = None;
            if let Command::Customize(change) = command {
                farm.customize(change);
                player.bike.get_or_insert(0.0);
            } else {
                player.bike = player.bike.is_none().then_some(0.0);
            }
        }
        return;
    }
    if !matches!(
        command,
        Command::Walk(_) | Command::Approach(_) | Command::Camera | Command::Tool(_)
    ) {
        player.bike = None;
    }
    // Clicking the bench already sat on changes nothing.
    if let Command::Bench(at, front) = command
        && player.seated()
        && beside(location, at, front, 0.3)
    {
        return;
    }
    // Anything else the farmer is asked to do gets them up. Passing the time keeps the pose
    // they are in: music, joints and the bong can be had on their feet.
    if !matches!(command, Command::Camera) {
        let pass_time = matches!(
            command,
            Command::Chill(_) | Command::Light(_) | Command::Roll(_)
        ) && !farm.sailing;
        // A lit joint is walked about with, and sat down with.
        let carries = matches!(
            command,
            Command::Walk(_) | Command::Approach(_) | Command::Sit
        ) && farm
            .leisure
            .is_some_and(|spell| spell.what == Leisure::Joint);
        if !matches!(command, Command::Roll(_)) && !carries {
            farm.leisure = None;
        }
        if !pass_time {
            let sit = matches!(command, Command::Sit) && !player.sitting() && !farm.sailing;
            if !sit {
                player.leave_seat(&mut transform);
                location = horizontal(transform.translation);
            }
            if sit && !player.seated() {
                sit_down(&mut player, &mut transform, &seats, None);
            } else if !sit {
                player.sit(false);
            }
        }
        let down = matches!(command, Command::Crawl) && !player.crawling() && !farm.sailing;
        player.crawl(down);
    }
    match command {
        Command::Build
        | Command::BuildDecor
        | Command::RemoveMode
        | Command::Choose(_)
        | Command::Sit
        | Command::Bike
        | Command::Customize(_)
        | Command::Crawl
        | Command::Roll(_) => (),
        Command::Eat(code) => {
            if farm.eat(code) {
                // On their feet, turned to the camera.
                player.rest();
                player.stop();
                transform.rotation = Quat::from_rotation_y(0.8);
                farm.message = "";
            }
        }
        Command::Chill(_) | Command::Light(_) => {
            player.stop();
            // Settle facing the camera's side, a little turned.
            if player.sitting() && !player.seated() {
                transform.rotation = Quat::from_rotation_y(0.5);
            }
            match command {
                Command::Chill(what) => farm.unwind(what, &mut player),
                Command::Light(strain) => farm.light(strain, &mut player),
                _ => (),
            }
        }
        Command::Cook(_) => (),
        Command::Forage if farm.order_ready() => {
            player.stop();
            if let Some(line) = farm.fill_order() {
                reward::say(&line);
            }
        }
        Command::Forage if !farm.sailing && Farm::near_fire(location) => {
            player.stop();
            farm.open_kitchen();
            if farm.kitchen {
                let at = crate::world::campfire_at() + cooking::COOK_AT;
                (transform.translation.x, transform.translation.z) = (at.x, at.y);
                transform.rotation = Quat::IDENTITY;
            }
        }
        Command::Forage if farm.player_here().is_some() => {
            player.stop();
            farm.ask_player();
        }
        Command::Forage if farm.by_captain(location) => {
            player.stop();
            farm.rival = None;
            farm.kickoff = true;
        }
        Command::Forage if farm.table_near(location).is_some() => farm.tend_table(location),
        Command::Forage if farm.at_door(location) => {
            if farm.pass_door(&mut transform) {
                player.stop();
            }
        }
        Command::Decorate
        | Command::Rotate
        | Command::RotateBack
        | Command::Storey(_)
        | Command::Undo
        | Command::Copy
        | Command::Road
        | Command::PutAway
        | Command::Cancel
        | Command::Pick(_)
        | Command::PickYard(_)
        | Command::Step(_)
        | Command::SetDown
        | Command::Finish(..)
        | Command::NextFinish(_)
        | Command::Remove
        | Command::StepYard(_) => (),
        Command::Climb => {
            if !farm.sailing && by_ladder(transform.translation) {
                player.stop();
                player.climb(true);
                farm.job = None;
                farm.message = "";
            } else {
                farm.message = "Stand at the water tower ladder to climb.";
            }
        }
        Command::Dive => {
            if farm.toggle_dive(&mut transform) {
                player.stop();
            }
        }
        Command::Stand if stand_in_reach => {
            farm.shopping = true;
            farm.buying_supplies = near_greenhouse(&farm.sites, location);
            farm.packing = farm
                .harvest
                .iter()
                .position(|&n| n > 0)
                .unwrap_or(farm.seed as usize);
            farm.message = "";
        }
        Command::Stand if stand_near && !shop_open => farm.message = "Closed for now.",
        Command::Stand => farm.message = "Walk to the farm stand or west greenhouse.",
        Command::Camera
        | Command::Upgrade(_)
        | Command::UpgradeTower
        | Command::Design(_)
        | Command::Buy(_)
        | Command::BuyPlanter
        | Command::BuyIrrigator
        | Command::BuyCover(_)
        | Command::Sell
        | Command::SellProducts
        | Command::NextStrain
        | Command::Pack(_) => (),
        Command::Coop(action) => farm.tend_coop(action, location),
        Command::Tool(index) => farm.hold(Tool::ALL[index]),
        Command::Visit(bed) if !farm.sailing => farm.order(bed, location),
        Command::Work if !farm.sailing => {
            let bed = farm.target;
            farm.order(bed, location);
        }
        Command::Bench(at, front) => {
            take_bench(&mut farm, &mut player, &mut transform, &seats, at, front);
        }
        Command::Walk(to) => {
            if !farm.walk(location, to) {
                farm.message = "Can't walk there.";
            }
        }
        Command::Approach(place) => {
            let there = place
                .approaches(&farm, location)
                .into_iter()
                .any(|to| farm.walk(location, to));
            if there {
                farm.errand = match place {
                    Place::Tree(_)
                    | Place::Tower
                    | Place::Shed
                    | Place::Nursery
                    | Place::Terrace
                    | Place::Cape
                    | Place::Fire
                    | Place::Greenhouse
                    | Place::Captain => Some(Command::Forage),
                    Place::Shop => Some(Command::Stand),
                    Place::Boat | Place::Slip(_) => Some(Command::Sail),
                    // Ending the day is left to its own button.
                    Place::House | Place::Coop => None,
                };
            } else {
                farm.message = "Clear a way there first.";
            }
        }
        Command::Visit(_) | Command::Work => farm.message = "Move closer to the garden.",
        Command::Sleep if farm.at_home_door(location) => farm.day_ending = true,
        Command::Rest | Command::StayUp => (),
        Command::Sleep => farm.message = "Go to the farmhouse door to end the day.",
        Command::Forage
            if !farm.sailing
                && (near_tower(location)
                    || near_pond(location) && farm.can < farm.gear.capacity()) =>
        {
            farm.message = if farm.can == CAN {
                "The can is already full."
            } else {
                farm.can = farm.gear.capacity();
                "Watering can filled."
            };
        }
        Command::Forage if !farm.sailing && farm.near_lab(location) => {
            player.stop();
            farm.open_bench();
        }
        // Only at the table, which takes these before anything else.
        Command::Lab(_) => (),
        Command::Forage if !farm.sailing && near_shed(&farm.sites, location) => farm.tend_shed(),
        Command::Forage if !farm.sailing && near_nursery(&farm.sites, location) => {
            farm.tend_nursery()
        }
        Command::Nursery(action) if !farm.sailing && near_nursery(&farm.sites, location) => {
            farm.nursery_action(action);
        }
        Command::Nursery(_) => (),
        Command::Forage
            if !farm.sailing
                && seed_stop(&farm.sites, location) == Some(0)
                && (farm.terrace.ready() || farm.collected_seeds[0]) =>
        {
            farm.tend_terrace()
        }
        Command::AddStep if !farm.sailing && seed_stop(&farm.sites, location) == Some(0) => {
            farm.add_step();
        }
        Command::AddStep => (),
        Command::Forage if !farm.sailing && farm.wild_near(location).is_some() => {
            if let Some(slot) = farm.wild_near(location) {
                player.stop();
                farm.gather_wild(slot, now);
            }
        }
        Command::Forage => {
            if !farm.sailing
                && let Some(stop) = seed_stop(&farm.sites, location)
            {
                let crop = [Crop::Filipino, Crop::HangKrarok][stop];
                let i = crop as usize;
                if farm.collected_seeds[stop] {
                    farm.message = "Return tomorrow for another seed.";
                } else if let Some(count) = farm.market.seeds[i].checked_add(1) {
                    farm.market.seeds[i] = count;
                    farm.collected_seeds[stop] = true;
                    farm.message =
                        ["Cedar Haze seed collected.", "Hang Krarok seed collected."][stop];
                } else {
                    farm.message = "Seed pouch full. Plant a seed first.";
                }
            } else if !farm.sailing
                && let Some(tree) = (0..2).find(|&kind| {
                    farm.yard
                        .fruit_tree(kind)
                        .is_some_and(|tree| location.distance(tree) < 1.24)
                })
            {
                if farm.picked[tree] {
                    farm.message = "This tree has been picked today.";
                } else {
                    farm.picked[tree] = true;
                    farm.fruit[tree] = farm.fruit[tree].saturating_add(1);
                    burst.picked = Some(tree);
                    farm.message = if tree == 0 {
                        "Apple added to basket."
                    } else {
                        "Pear added to basket."
                    };
                }
            } else if water_at(location, farm.sailing).is_some() {
                // Cast out over the water: the pond, or else the sea to the east.
                if !farm.sailing {
                    player.stop();
                    let out = if near_pond(location) {
                        POND - location
                    } else {
                        Vec2::X
                    };
                    transform.rotation = Quat::from_rotation_y(out.x.atan2(out.y));
                }
                farm.hidden_water = !farm.sailing && pond::in_cove(location);
                let sailing = farm.sailing;
                farm.fish_at(location, sailing, now);
            } else {
                farm.message = "Pick fruit beside a tree or fish beside water.";
            }
        }
        Command::EditBoat => {
            if !farm.sailing && location.distance(dock_at()) < 1.25 {
                player.stop();
                farm.edit_boat(shop::Action::Toggle);
            } else {
                farm.message = "Step ashore at the dock to decorate your boat.";
            }
        }
        Command::NextBoat => {
            if !farm.sailing && location.distance(dock_at()) < 1.25 {
                farm.fleet.next();
                farm.message = "";
            } else {
                farm.message = "Step ashore at the dock to change boats.";
            }
        }
        Command::Helm(order) => {
            if farm.is_sailing() && !farm.is_diving() {
                player.helm.order(order, farm.under_sail());
            }
        }
        Command::Sail => {
            // The dock and the marina slip both take the boat out and in.
            let dock = !farm.sailing && location.distance(dock_at()) < 1.25;
            let slip = marina::slip_near(location, marina::boarding).filter(|_| !farm.sailing);
            let home = farm.sailing && location.distance(horizontal(moored())) < 0.92;
            let berth = marina::slip_near(location, marina::berth).filter(|_| farm.sailing);
            let shore = dock || slip.is_some();
            if shore || home || berth.is_some() {
                farm.sailing = shore;
                farm.cast = None;
                transform.translation = if shore {
                    transform.rotation = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
                    if let Some(slip) = slip {
                        farm.take_slip(slip);
                        let at = marina::berth(slip);
                        Vec3::new(at.x, moored().y, at.y)
                    } else {
                        moored()
                    }
                } else {
                    farm.leave_slip();
                    let ashore = berth.map_or_else(dock_at, marina::boarding);
                    Vec3::new(ashore.x, 0.0, ashore.y)
                };
                player.stop();
                farm.message = if shore { "" } else { "Boat moored." };
            } else {
                farm.message = "Move beside the dock or marina slip to board or moor.";
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_match_is_agreed_on_only_beside_the_captain_and_opens_the_pitch_once() {
        let mut farm = Farm::default();
        let beside = villagers::captain() - Vec2::X;
        assert!(farm.by_captain(beside));
        assert!(!farm.by_captain(beside - Vec2::X * 2.0));
        farm.sailing = true;
        assert!(!farm.by_captain(beside));

        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .init_state::<Session>()
            .insert_resource(Farm {
                kickoff: true,
                ..default()
            })
            .add_systems(Update, kick_off);
        app.update();
        app.update();
        assert_eq!(
            app.world().resource::<State<Session>>().get(),
            &Session::Pitch
        );
        assert!(!app.world().resource::<Farm>().kickoff);
    }

    #[test]
    fn a_player_is_played_first_and_then_taken_in() {
        let mut farm = Farm {
            company: Some("finn"),
            ..default()
        };
        assert_eq!(farm.order_label().unwrap(), "Play Harbour Rovers");
        farm.ask_player();
        assert!(farm.kickoff && farm.rival == Some("harbour"));
        assert!(!farm.league.has("finn"));

        farm.league.beat("harbour");
        assert_eq!(farm.order_label().unwrap(), "Recruit Finn");
        assert_eq!(farm.asks("finn", false).unwrap(), villagers::offer("finn"));
        farm.ask_player();
        assert!(farm.league.has("finn"));
        assert_eq!((farm.player_here(), farm.order_label()), (None, None));
        // The champions wait, and a neighbour is no player.
        for who in ["magnus", "kaia"] {
            farm.company = Some(who);
            assert!(farm.player_here().is_none(), "{who}");
        }
    }

    #[test]
    fn rain_soaks_worked_beds_without_spending_can_water() {
        let mut app = App::new();
        let mut farm = Farm::default();
        farm.plots[0].tilled = true;
        farm.plots[0].moisture = 12;
        farm.plots[1].crop = Some(Crop::Radish);
        let water = farm.can;
        app.insert_resource(farm)
            .init_resource::<Time>()
            .add_systems(Update, Farm::rain_water);
        app.update();
        assert_eq!(app.world().resource::<Farm>().plots[0].moisture, 12);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(200));
        app.update();
        let farm = app.world().resource::<Farm>();
        assert_eq!(farm.plots[0].moisture, SOAKED);
        assert_eq!(farm.plots[1].moisture, SOAKED);
        assert_eq!(farm.plots[2].moisture, 0);
        assert_eq!(farm.can, water);
        assert!(farm.groomed_beds().any(|bed| bed == 1));
    }

    #[test]
    fn the_day_ends_once_and_only_when_asked() {
        let mut farm = Farm::default();
        farm.answer_card(Command::Rest);
        assert_eq!(farm.day, 1);
        farm.waters.today = [1, 2, 0, 0];
        farm.picked[0] = true;
        farm.day_ending = true;
        farm.answer_card(Command::Sleep);
        assert!(farm.day_ending);
        // Staying up keeps the day as it was.
        farm.answer_card(Command::StayUp);
        assert_eq!((farm.day, farm.day_ending), (1, false));
        assert_eq!(farm.daily_counts(), [1, 0, 3, 0]);
        farm.day_ending = true;
        farm.answer_card(Command::Rest);
        farm.answer_card(Command::Rest);
        assert_eq!(farm.day, 2);
        assert_eq!(farm.daily_counts(), [0; 4]);
    }

    #[test]
    fn farmhouse_waits_for_an_answer_before_starting_tomorrow() {
        let mut app = farm_at(house_at());
        for key in [KeyCode::KeyN, KeyCode::KeyN, KeyCode::Enter] {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(key);
            app.update();
            let farm = app.world().resource::<Farm>();
            assert_eq!(farm.day_ending, key == KeyCode::KeyN);
            assert_eq!(farm.day, if key == KeyCode::KeyN { 1 } else { 2 });
        }
    }

    fn farm_at(position: Vec2) -> App {
        let mut app = App::new();
        app.insert_resource(Farm {
            harvest: crate::farm::sold([0, 3, 1, 0, 0, 0, 0, 0]),
            ..default()
        })
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Time>()
        .init_resource::<Burst>()
        .add_systems(Update, interact);
        app.world_mut().spawn((
            Player::default(),
            Transform::from_xyz(position.x, 0., position.y),
        ));
        app
    }

    #[test]
    fn bike_toggles_and_sitting_dismounts() {
        let mut app = farm_at(Vec2::ZERO);
        for (key, riding) in [
            (KeyCode::Slash, true),
            (KeyCode::Slash, false),
            (KeyCode::Slash, true),
            (KeyCode::KeyT, false),
        ] {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(key);
            app.update();
            let world = app.world_mut();
            assert_eq!(
                world
                    .query::<&Player>()
                    .single(world)
                    .unwrap()
                    .bike
                    .is_some(),
                riding
            );
            world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
        }
    }

    #[test]
    fn t_sits_on_a_bench_indoors_or_out_and_gets_up_where_the_farmer_stood() {
        for indoors in [false, true] {
            let mut app = farm_at(house_at());
            if indoors {
                let mut farmer = Transform::from_xyz(house_at().x, 0.0, house_at().y);
                assert!(
                    app.world_mut()
                        .resource_mut::<Farm>()
                        .pass_door(&mut farmer)
                );
                let mut players = app.world_mut().query::<(&mut Transform, &Player)>();
                *players.single_mut(app.world_mut()).unwrap().0 = farmer;
            }
            let mut players = app.world_mut().query::<(&Transform, &Player)>();
            let stood = players.single(app.world()).unwrap().0.translation;
            let bench = Transform::from_translation(stood + Vec3::X * 0.8);
            app.world_mut().spawn((
                Seat {
                    height: 0.5,
                    half: 0.3,
                    bed: None,
                },
                bench,
                GlobalTransform::from(bench),
            ));
            let mut press = |seated: bool| {
                let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                keys.reset_all();
                keys.press(KeyCode::KeyT);
                app.update();
                let (at, player) = players.single(app.world()).unwrap();
                assert_eq!(player.seated(), seated, "indoors: {indoors}");
                at.translation
            };
            let on_it = press(true);
            assert!(on_it.distance(bench.translation) < 0.4, "{on_it}");
            assert!(press(false).distance(stood) < 0.001);
        }
    }

    #[test]
    fn a_clicked_bench_is_walked_to_and_sat_on() {
        let at = Vec2::new(25.7, 0.3);
        for approach in bench_approaches(at, Vec2::Y, 0.42, 0.0).into_iter().take(2) {
            assert!(Farm::default().walkable(approach), "{approach}");
            assert!(
                visual::seat_near(
                    std::iter::once((
                        Transform::from_xyz(at.x, 0.0, at.y),
                        &Seat {
                            height: 0.4,
                            half: 0.42,
                            bed: None,
                        },
                    )),
                    approach,
                )
                .is_some()
            );
        }
        assert!(beside(at + Vec2::Y * 0.6, at, Vec2::Y, 1.0));
        assert!(!beside(at + Vec2::Y * 3.0, at, Vec2::Y, 1.0));
    }

    #[test]
    fn dock_preview_applies_per_hull_and_cancels_without_changing_the_shop() {
        use KeyCode::*;
        let mut app = farm_at(dock_at());
        let mut press = |key| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(key);
            app.update();
            let farm = app.world().resource::<Farm>();
            assert_eq!(farm.shop, shop::Shop::default());
            (
                farm.fleet,
                farm.boat_preview.map(|p| (p.category(), p.label())),
            )
        };
        let (original, _) = press(KeyL);
        assert_eq!(press(ArrowRight).1, Some(("Hull", "Lagoon")));
        assert_eq!(press(Escape), (original, None));
        for key in [
            KeyL, ArrowRight, ArrowDown, ArrowDown, ArrowRight, ArrowDown, ArrowRight, ArrowDown,
            ArrowRight,
        ] {
            press(key);
        }
        let (applied, preview) = press(Enter);
        assert_ne!(applied, original);
        assert!(preview.is_none());
        press(KeyU);
        assert_eq!(press(KeyL).1, Some(("Hull", "Original")));
        press(ArrowDown);
        assert_eq!(press(ArrowDown).1, Some(("Sailcloth", "Original")));
        assert_eq!(press(ArrowRight).1, Some(("Sailcloth", "Lagoon")));
        assert_eq!(press(ArrowDown).1, Some(("Bow", "None")));
        press(Escape);
        for _ in 0..8 {
            press(KeyU);
        }
        assert_eq!(press(KeyL).1, Some(("Hull", "Lagoon")));
        assert_eq!(press(Delete).1, Some(("Hull", "Original")));
        assert_eq!(press(Escape), (applied, None));
    }

    #[test]
    fn all_nine_hulls_can_raise_and_repaint_their_sails() {
        let mut farm = Farm::default();
        for hull in 0..9 {
            farm.fleet.selected = hull;
            farm.edit_boat(shop::Action::Toggle);
            farm.edit_boat(shop::Action::Category(1));
            farm.edit_boat(shop::Action::Category(1));
            assert_eq!(farm.boat_preview.unwrap().category(), "Sailcloth");
            farm.edit_boat(shop::Action::Toggle);
            farm.sailing = true;
            assert!(farm.under_sail(), "no sail on A{}", hull + 1);
            farm.sailing = false;
        }
    }

    #[test]
    fn boat_selection_wraps_at_the_dock_and_locks_at_sea() {
        let mut app = farm_at(dock_at());
        let mut press = |key| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(key);
            app.update();
            let farm = app.world().resource::<Farm>();
            (farm.fleet.selected, farm.sailing)
        };
        for expected in [2, 3, 4, 5, 6, 7, 8, 0, 1] {
            assert_eq!(press(KeyCode::KeyU), (expected, false));
        }
        assert_eq!(press(KeyCode::KeyB), (1, true));
        assert_eq!(press(KeyCode::KeyU), (1, true));
        assert_eq!(press(KeyCode::KeyB), (1, false));
    }

    #[test]
    fn each_borrowed_boat_can_be_taken_out_and_brought_back() {
        for (slip, hull) in [2, 0, 3, 2, 8, 3].into_iter().enumerate() {
            let mut app = farm_at(marina::boarding(slip));
            let mut press = || {
                let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                keys.reset_all();
                keys.press(KeyCode::KeyB);
                app.update();
                let farm = app.world().resource::<Farm>();
                (
                    farm.fleet.selected,
                    farm.sailing,
                    farm.home_fleet().selected,
                )
            };
            assert_eq!(press(), (hull, true, 1), "slip {slip}");
            assert_eq!(press(), (1, false, 1), "slip {slip}");
        }
    }

    #[test]
    fn greenhouse_display_is_reversible_and_rewards_a_sale_once() {
        let mut app = farm_at(Sites::default().at(Site::Greenhouse) + Vec2::X * 2.4);
        fn press(app: &mut App, key: KeyCode) {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(key);
            app.update();
        }
        use KeyCode::*;
        for key in [KeyM, KeyB, ArrowRight, Enter] {
            press(&mut app, key);
        }
        let farm = app.world().resource::<Farm>();
        assert_eq!(farm.market.coins, 12);
        assert_eq!(farm.shop, shop::Shop::default());
        assert!(farm.designing());
        for key in [Escape, KeyB, ArrowDown, ArrowRight] {
            press(&mut app, key);
        }
        assert_eq!(app.world().resource::<Farm>().basket_value(), 31);
        press(&mut app, Enter);
        let farm = app.world().resource::<Farm>();
        assert_eq!(farm.market.coins, 8);
        assert_eq!(farm.basket_value(), 37);
        assert_eq!(farm.target, 4);
        for key in [
            KeyX, KeyX, KeyB, ArrowDown, Delete, KeyB, ArrowDown, ArrowRight, Enter,
        ] {
            press(&mut app, key);
        }
        let mut farm = app.world_mut().resource_mut::<Farm>();
        assert_eq!(farm.market.coins, 45);
        farm.fruit[0] = 2;
        assert_eq!(farm.basket_value(), 11);
        for key in [KeyB, ArrowRight, Enter] {
            press(&mut app, key);
        }
        assert_eq!(app.world().resource::<Farm>().market.coins, 27);
    }

    #[test]
    fn regional_seeds_are_daily_and_can_be_packed() {
        for (stop, crop) in [
            (Sites::default().at(Site::Terrace), Crop::Filipino),
            (cape_at(), Crop::HangKrarok),
        ] {
            let mut app = farm_at(stop + Vec2::X * 1.5);
            for expected in [1, 1, 2] {
                if expected == 2 {
                    app.world_mut().resource_mut::<Farm>().sleep();
                }
                let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                input.reset_all();
                input.press(KeyCode::KeyF);
                app.update();
                assert_eq!(
                    app.world().resource::<Farm>().market.seeds[crop as usize],
                    expected
                );
            }
            let mut farm = app.world_mut().resource_mut::<Farm>();
            farm.packing = crop as usize;
            farm.harvest[crop as usize] = 2;
            farm.pack(Package::Jar);
            assert_eq!(farm.packed[crop as usize].jars, 1);
        }
    }

    #[test]
    fn the_water_tower_fills_the_can() {
        let mut app = farm_at(horizontal(ladder(0.0).0));
        app.world_mut().resource_mut::<Farm>().can = 0;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyF);
        app.update();
        assert_eq!(app.world().resource::<Farm>().can, CAN);
        assert!(!near_tower(Vec2::new(-25.0, 9.0)));
    }

    #[test]
    fn f_at_the_shed_door_hangs_and_later_collects_the_harvest() {
        let mut app = farm_at(Sites::default().door(Site::Shed));
        let press = |app: &mut App| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(KeyCode::KeyF);
            app.update();
        };
        press(&mut app);
        let farm = app.world().resource::<Farm>();
        assert_eq!((farm.harvest[1], farm.shed.hung[1]), (0, 3));
        app.world_mut().resource_mut::<Farm>().sleep();
        press(&mut app);
        let farm = app.world().resource::<Farm>();
        assert_eq!((farm.shed.cured[1], farm.shed.cured[2]), (3, 1));
    }

    #[test]
    fn f_at_the_nursery_door_sows_a_seed() {
        let mut app = farm_at(Sites::default().door(Site::Nursery));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyF);
        app.update();
        let farm = app.world().resource::<Farm>();
        assert_eq!(farm.nursery.sown, Some(farm.seed));
    }

    #[test]
    fn greenhouse_opens_supplies_and_sells_seeds() {
        let mut app = farm_at(Sites::default().at(Site::Greenhouse) + Vec2::X * 2.4);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyM);
        app.update();
        assert!(app.world().resource::<Farm>().shopping);
        assert!(app.world().resource::<Farm>().buying_supplies);
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(KeyCode::Digit1);
        app.update();
        assert_eq!(app.world().resource::<Farm>().market.seeds[0], 4);
        assert!(!near_greenhouse(&Sites::default(), Vec2::new(-23.0, 7.0)));
    }

    #[test]
    fn l_arranges_the_grounds_and_r_turns_the_piece_in_hand() {
        let mut app = farm_at(Vec2::new(-3.0, -3.0));
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(KeyCode::KeyL);
        app.update();
        assert!(app.world().resource::<Farm>().arranging_yard());
        {
            let mut farm = app.world_mut().resource_mut::<Farm>();
            farm.carry_yard(super::yard::Item::at(0).unwrap());
        }
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(KeyCode::KeyR);
        app.update();
        let farm = app.world().resource::<Farm>();
        assert_eq!(farm.carried_yard_turn(), Some(1));
        assert!(!farm.close_view);
    }

    #[test]
    fn shop_packs_and_sells_finished_products_without_selling_seeds() {
        let mut app = farm_at(stand_at());
        for key in [
            KeyCode::KeyM,
            KeyCode::KeyJ,
            KeyCode::KeyZ,
            KeyCode::KeyQ,
            KeyCode::KeyZ,
            KeyCode::KeyX,
            KeyCode::Digit1,
        ] {
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            input.reset_all();
            input.press(key);
            app.update();
        }
        let farm = app.world().resource::<Farm>();
        assert_eq!(farm.market.coins, 12 + 17 + 8 + 11);
        assert_eq!(farm.market.seeds[0], 3);
        assert_eq!(farm.basket_value(), 0);
    }

    #[test]
    fn only_successful_planting_uses_one_seed() {
        let mut farm = Farm {
            tool: 1,
            ..default()
        };
        farm.use_plot();
        assert_eq!(farm.market.seeds[0], 3);
        farm.plots[4].tilled = true;
        farm.use_plot();
        farm.use_plot();
        assert_eq!(farm.market.seeds[0], 2);
        farm.market.seeds[0] = 0;
        farm.target = 5;
        farm.plots[5].tilled = true;
        farm.use_plot();
        assert_eq!(farm.plots[5].crop, None);
    }

    #[test]
    fn a_seed_requires_tilled_soil_and_two_watered_nights() {
        let mut farm = Farm {
            tool: 1,
            ..default()
        };
        farm.use_plot();
        assert_eq!(farm.plots[4].crop, None);
        for tool in [0, 1, Tool::index(Tool::Water)] {
            farm.tool = tool;
            farm.use_plot();
        }
        let plants = farm.plots[4].plants;
        assert!((2..=4).contains(&plants));
        farm.sleep();
        assert!(!farm.plots[4].ready());
        for _ in 0..2 {
            farm.tool = Tool::index(Tool::Water);
            farm.use_plot();
            farm.sleep();
        }
        assert!(farm.plots[4].ready());
        farm.tool = Tool::index(Tool::Harvest);
        farm.use_plot();
        farm.use_plot();
        assert_eq!(farm.harvest, sold([u32::from(plants), 0, 0, 0, 0, 0, 0, 0]));
        assert_eq!(farm.plots[4].plants, 0);
        assert!(farm.plots[4].tilled);
        assert_eq!(farm.plots[4].crop, None);
    }

    #[test]
    fn bean_and_tomato_keep_growth_and_water_per_bed() {
        let mut farm = Farm::default();
        for (index, tool) in [(0, 2), (8, 3)] {
            farm.target = index;
            for action in [0, 0, tool, Tool::index(Tool::Water)] {
                farm.tool = action;
                farm.use_plot();
            }
        }
        farm.sleep();
        assert_eq!(farm.plots[0].growth, 1);
        assert_eq!(farm.plots[8].growth, 1);
        farm.tool = Tool::index(Tool::Water);
        farm.use_plot();
        farm.sleep();
        assert!(!farm.plots[0].ready());
        assert!(farm.plots[8].ready());
        assert_eq!(plot_at(plot_center(8)), Some(8));
    }

    #[test]
    fn dry_soil_pauses_a_crop_and_planted_neighbours_keep_it_damp() {
        let planted = Plot {
            tilled: true,
            crop: Some(Crop::Radish),
            moisture: SOAKED,
            ..default()
        };
        let mut farm = Farm::default();
        farm.plots[4] = planted;
        farm.sleep();
        farm.sleep();
        assert_eq!(farm.plots[4].growth, 1);
        let mut farm = Farm::default();
        farm.plots[4] = planted;
        let beside: Vec<_> = neighbours(4).filter(|bed| farm.has_bed(*bed)).collect();
        for bed in &beside[..2] {
            farm.plots[*bed] = planted;
        }
        farm.sleep();
        farm.sleep();
        assert_eq!(farm.plots[4].growth, 2);
    }

    #[test]
    fn an_irrigator_waters_the_cells_around_it_until_lifted() {
        let mut farm = Farm {
            irrigators: 1,
            tool: Tool::index(Tool::Irrigator),
            ..default()
        };
        let beside: Vec<_> = neighbours(4).collect();
        assert_eq!(beside.len(), 8);
        farm.plots[beside[0]] = Plot {
            tilled: true,
            ..default()
        };
        farm.plots[4] = default();
        farm.use_plot();
        assert!(farm.plots[4].irrigator && farm.irrigators == 0);
        assert!(farm.plots[beside[0]].watered());
        farm.sleep();
        assert_eq!(farm.plots[beside[0]].moisture, SOAKED);
        farm.tool = Tool::index(Tool::Hoe);
        farm.use_plot();
        assert!(!farm.plots[4].irrigator && farm.irrigators == 1);
    }

    #[test]
    fn an_empty_can_waters_nothing() {
        let mut farm = Farm {
            can: 0,
            tool: Tool::index(Tool::Water),
            ..default()
        };
        farm.plots[4] = Plot {
            tilled: true,
            ..default()
        };
        farm.use_plot();
        assert_eq!(farm.plots[4].moisture, 0);
    }

    #[test]
    fn every_bed_has_a_hex_of_its_own() {
        for bed in 0..bed_count() {
            assert_eq!(plot_at(plot_center(bed)), Some(bed));
        }
    }
}

#[cfg(test)]
mod map_fields_tests {
    use super::*;
    use crate::world::town::PlantingArea;

    #[test]
    fn map_areas_add_unique_beds_outside_the_original_fields() {
        let area = PlantingArea {
            at: [-35.0, 14.0],
            width: 12.0,
            depth: 9.0,
        };
        let field = make_field(Some(&[area.clone(), area.clone()]));
        assert!(field.cells.len() > BEDS + 100);
        assert_eq!(field.by_cell.len(), field.cells.len());
        assert!(!field.active[0]);
        assert!(field.active[FIELD_BEDS]);
        for cell in &field.cells[BEDS..] {
            assert!(area.contains(PLOT_ORIGIN + grid::center(*cell)));
        }
        assert_eq!(
            make_field(Some(&[])).active.iter().filter(|&&v| v).count(),
            PLANTERS as usize
        );
    }
}
