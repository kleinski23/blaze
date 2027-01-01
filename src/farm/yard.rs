//! Decorations for the farm outdoors.
//!
//! The work table inside chooses a piece; the farmer carries it out and sets it on the
//! lawn, the orchard or the shoreline. The whole farm is fair ground as long as nothing
//! already stands there.

use bevy::{prelude::*, window::PrimaryWindow};
use serde::{Deserialize, Serialize};

use super::builder::{Arm, arm_shown};
use super::{
    Command, Farm, LAND_MAX, LAND_MIN, PLOT_ORIGIN, POND, Sites, assembly, bed_at, boons, coop,
    dock_at, grid, horizontal, house_at, ladder, pointer, solid, stand_at, turf_line,
};
use crate::world::{
    campfire_at,
    town::{Layout, Structures},
};
use crate::{character::Player, visual, world::YardCamera};

/// The pieces that join up with their own kind; the model of each is half a run.
const FENCE: &str = "picket-fence";
const HEDGE: &str = "hedge-1x1";
/// Each of them, and the model of its longer run to a neighbour two hexes off.
const JOINERS: [(&str, &str); 9] = [
    (FENCE, "picket-span"),
    (HEDGE, "hedge-span"),
    ("iron-fence", "iron-fence-span"),
    ("ranch-fence", "ranch-fence-span"),
    ("stone-wall", "stone-wall-span"),
    ("brick-wall", "brick-wall-span"),
    ("bamboo-fence", "bamboo-fence-span"),
    ("rope-fence", "rope-fence-span"),
    ("holiday-fence", "holiday-fence-span"),
];
/// The themed sets, in the order the build bar shows them.
const THEMED: [&str; 26] = [
    "parol-post",
    "christmas-lantern",
    "series-pole",
    "gift-tower",
    "santa-sack",
    "stone-lantern",
    "water-basin",
    "zen-rocks",
    "tiki-torch",
    "surf-rack",
    "beach-lounger",
    "jack-lanterns",
    "corn-stook",
    "cider-barrels",
    "holiday-tree",
    "snowman",
    "gift-stack",
    "sleigh",
    "reindeer",
    "cocoa-stand",
    "candy-lamp",
    "holiday-bench",
    "sled-bench",
    "cosy-chair",
    "holiday-swing",
    "winter-fire",
];
/// Most pieces the farm grounds hold.
pub(super) const YARD_FOR: usize = 600;
/// The lamp by the paths, built from blocks rather than loaded.
const STREET_LAMP: &str = "street-lamp";
/// The model under `assets/farm` and the scale a catalogue piece is shown at, by its key.
pub(crate) fn catalog_model(key: &str) -> Option<(&'static str, f32)> {
    CATALOG
        .iter()
        .find(|entry| entry.key == key)
        .map(|entry| (entry.model, entry.scale))
}

/// Where the two fruit trees are planted: apple, then pear.
const FRUIT_TREES: [(&str, Vec2); 2] = [
    ("fruit-apple", Vec2::new(-23.0, 7.0)),
    ("fruit-pear", Vec2::new(-25.0, 9.0)),
];
/// The first tab number the outdoor catalogue uses in the panel.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(super) const TAB: u8 = super::catalogue::TABS.len() as u8;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(super) const TABS: [&str; 1] = ["Outdoors"];

pub(super) struct Entry {
    /// Saved by this, so it never changes.
    pub(super) key: &'static str,
    /// Where the model lives under `assets/farm`, without the extension.
    pub(super) model: &'static str,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) name: &'static str,
    /// Index into [`TABS`].
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) tab: u8,
    pub(super) scale: f32,
    /// Roughly how many metres across, along the piece's own X axis.
    pub(super) w: i32,
    /// Roughly how many metres deep, along its own Z axis. With `w` this picks the hexes
    /// it covers: a line of up to five, or three in a triangle for a 2×2 piece.
    pub(super) d: i32,
    /// How tall it stands, for picking it out under the pointer.
    pub(super) height: f32,
    /// Whether a light sits on it after dark: how high, and how far it reaches.
    pub(super) glow: Option<(f32, f32)>,
    /// How far from the middle its two supports stand, for a piece that spans a way.
    pub(super) span: f32,
    /// How far from the middle its posts stand, for an arch walked through; 0 is solid.
    pub(super) through: f32,
}

#[rustfmt::skip]
#[allow(clippy::too_many_arguments)]
const fn e(key: &'static str, model: &'static str, name: &'static str, scale: f32, w: i32, d: i32, height: f32) -> Entry {
    Entry { key, model, name, tab: 0, scale, w, d, height, glow: None, span: 0.0, through: 0.0 }
}

#[rustfmt::skip]
#[allow(clippy::too_many_arguments)]
const fn lit(key: &'static str, model: &'static str, name: &'static str, scale: f32, w: i32, d: i32, height: f32, up: f32, range: f32) -> Entry {
    Entry { key, model, name, tab: 0, scale, w, d, height, glow: Some((up, range)), span: 0.0, through: 0.0 }
}

/// A gate across a way: its two posts stand `span` either side, and a lantern lights it.
#[rustfmt::skip]
const fn gate(key: &'static str, model: &'static str, name: &'static str, w: i32, d: i32, height: f32, span: f32) -> Entry {
    Entry { key, model, name, tab: 0, scale: 1.0, w, d, height, glow: Some((2.1, 5.5)), span, through: 0.0 }
}

/// A two-hex arch or open gate: only its posts, `through` either side, are in the way.
#[rustfmt::skip]
const fn arch(key: &'static str, model: &'static str, name: &'static str, height: f32, through: f32, glow: Option<(f32, f32)>) -> Entry {
    Entry { key, model, name, tab: 0, scale: 1.0, w: 2, d: 1, height, glow, span: 0.0, through }
}

/// One tier of a farm machine or hall. A gatehouse is walked through, `through` either side.
#[rustfmt::skip]
#[allow(clippy::too_many_arguments)]
const fn tier(key: &'static str, model: &'static str, name: &'static str, scale: f32, w: i32, d: i32, height: f32, glow: Option<(f32, f32)>, through: f32) -> Entry {
    Entry { key, model, name, tab: 0, scale, w, d, height, glow, span: 0.0, through }
}

#[rustfmt::skip]
pub(super) const CATALOG: [Entry; 225] = [
    e("apple-tree", "apple-tree", "Apple tree", 1.17, 1, 1, 3.4),
    e("pear-tree", "pear-tree", "Pear tree", 1.17, 1, 1, 3.4),
    e("fruit-apple", "apple-tree", "Fruiting apple", 1.3, 1, 1, 3.4),
    e("fruit-pear", "pear-tree", "Fruiting pear", 1.3, 1, 1, 3.4),
    e("bloom-bush", "flora/bloom-bush", "Flowering bush", 1.15, 1, 1, 1.0),
    e("berry-bush", "flora/berry-bush", "Berry bush", 1.15, 1, 1, 1.0),
    e("garden-bench", "upgrades/decor-accents-05", "Garden bench", 1.0, 2, 1, 1.1),
    e("bistro-set", "upgrades/decor-accents-06", "Bistro table", 1.0, 1, 1, 1.2),
    e("sign-board", "upgrades/decor-accents-01", "Chalkboard sign", 1.0, 1, 1, 1.2),
    e("apple-crate", "upgrades/decor-accents-10", "Apple crate", 1.0, 1, 1, 0.7),
    e("jar-display", "upgrades/decor-accents-04", "Jar display", 1.0, 1, 1, 1.5),
    e("sunflower-crate", "upgrades/decor-flowers-05", "Sunflower crate", 1.0, 1, 1, 1.4),
    e("rose-arch", "upgrades/decor-flowers-07", "Rose arch", 1.0, 2, 1, 2.4),
    e("flower-trellis", "upgrades/decor-flowers-09", "Flower trellis", 1.0, 1, 1, 1.6),
    e("bouquet-cart", "upgrades/decor-flowers-10", "Bouquet cart", 1.0, 2, 1, 1.2),
    e("terracotta-pot", "upgrades/decor-pots-01", "Terracotta pot", 1.0, 1, 1, 0.5),
    e("cobalt-urn", "upgrades/decor-pots-02", "Cobalt urn", 1.0, 1, 1, 0.6),
    e("jade-bowl", "upgrades/decor-pots-03", "Jade bowl", 1.0, 1, 1, 0.4),
    e("barrel-cactus", "upgrades/decor-pots-04", "Barrel cactus", 1.0, 1, 1, 1.0),
    e("raised-fern", "upgrades/decor-pots-05", "Raised fern", 1.0, 1, 1, 1.2),
    e("pampas-vase", "upgrades/decor-pots-06", "Pampas vase", 1.0, 1, 1, 1.6),
    e("stone-cactus", "upgrades/decor-pots-07", "Stone cactus", 1.0, 1, 1, 0.9),
    e("fluted-palm", "upgrades/decor-pots-10", "Fluted palm", 1.0, 1, 1, 1.2),
    arch("garden-arch", "yard/garden-arch", "Garden arch", 2.4, 0.82, None),
    e("birdbath", "yard/birdbath", "Birdbath", 1.0, 1, 1, 1.2),
    e("garden-well", "yard/garden-well", "Wishing well", 1.0, 2, 2, 1.9),
    e("hammock", "yard/hammock", "Hammock", 1.0, 2, 1, 1.4),
    lit("fire-pit", "yard/fire-pit", "Fire pit", 1.0, 1, 1, 0.7, 0.45, 3.2),
    lit("lamp-post", "yard/lamp-post", "Lamp post", 1.0, 1, 1, 2.2, 1.95, 4.5),
    e("picket-fence", "yard/picket-fence", "Picket fence", 1.0, 1, 1, 1.0),
    e("planter-box", "yard/planter-box", "Planter box", 1.0, 1, 1, 0.8),
    e("topiary", "yard/topiary", "Topiary", 1.0, 1, 1, 1.6),
    e("swing-bench", "yard/swing-bench", "Swing bench", 1.0, 2, 1, 1.9),
    e("sundial", "yard/sundial", "Sundial", 1.0, 1, 1, 1.0),
    e("mailbox", "yard/mailbox", "Mailbox", 1.0, 1, 1, 1.3),
    e("scarecrow", "yard/scarecrow", "Scarecrow", 1.0, 2, 1, 2.0),
    e("picnic-table", "yard/picnic-table", "Picnic table", 1.0, 2, 2, 0.9),
    e("parasol-table", "yard/parasol-table", "Parasol table", 1.0, 2, 2, 2.1),
    e("wheelbarrow", "yard/wheelbarrow", "Wheelbarrow", 1.0, 1, 2, 0.9),
    e("hedge-1x1", "yard/hedge-1x1", "Hedge", 1.0, 1, 1, 0.9),
    e("hedge-1x2", "yard/hedge-1x2", "Hedge 1×2", 1.0, 2, 1, 0.9),
    e("hedge-1x3", "yard/hedge-1x3", "Hedge 1×3", 1.0, 3, 1, 0.9),
    e("hedge-1x5", "yard/hedge-1x5", "Hedge 1×5", 1.0, 5, 1, 0.9),
    e("oak-tree", "oak-tree", "Oak tree", 1.17, 1, 1, 3.5),
    e("pine-tree", "pine-tree", "Pine tree", 1.17, 1, 1, 4.1),
    e("young-oak", "oak-tree", "Young oak", 0.76, 1, 1, 2.3),
    e("young-pine", "pine-tree", "Young pine", 0.76, 1, 1, 2.7),
    gate("town-gate", "yard/town-gate", "Town gate", 1, 2, 3.4, 1.45),
    e("stone-column", "yard/stone-column", "Stone column", 1.0, 1, 1, 2.5),
    e("balustrade", "yard/balustrade", "Balustrade", 1.0, 2, 1, 1.0),
    lit("clock-post", "yard/clock-post", "Clock post", 1.0, 1, 1, 2.8, 2.0, 2.5),
    lit("police-lamp", "yard/police-lamp", "Police lamp", 1.0, 1, 1, 2.2, 1.7, 3.5),
    e("flower-pots", "yard/flower-pots", "Flower pots", 1.0, 1, 1, 0.6),
    e("grow-bench", "yard/grow-bench", "Grow bench", 1.0, 2, 1, 1.0),
    lit("grow-lamp", "yard/grow-lamp", "Grow lamp", 1.0, 2, 1, 1.7, 1.47, 2.5),
    e("park-bench", "yard/park-bench", "Park bench", 1.0, 2, 1, 1.0),
    e("log-bench", "yard/log-bench", "Log bench", 1.0, 2, 1, 0.6),
    e("cold-frame", "yard/cold-frame", "Cold frame", 1.0, 1, 1, 0.8),
    e("kush-planter", "yard/kush-planter", "Tall planter", 1.0, 1, 1, 1.6),
    e("bud-counter", "yard/bud-counter", "Market counter", 1.0, 2, 1, 1.2),
    e("leaf-sign", "yard/leaf-sign", "Leaf sign", 1.0, 1, 1, 1.2),
    lit("leaf-lantern", "yard/leaf-lantern", "Leaf lantern", 1.0, 1, 1, 2.0, 1.6, 3.5),
    arch("farm-gate", "yard/farm-gate", "Farm gate", 1.9, 0.8, Some((1.66, 3.0))),
    arch("iron-gate", "yard/iron-gate", "Iron gate", 2.3, 0.8, Some((1.93, 4.0))),
    arch("moon-gate", "yard/moon-gate", "Moon gate", 2.25, 0.83, None),
    arch("stone-arch", "yard/stone-arch", "Stone arch", 2.35, 0.76, Some((1.1, 3.5))),
    arch("vine-pergola", "yard/vine-pergola", "Vine pergola", 2.2, 0.78, Some((1.8, 3.0))),
    arch("hedge-arch", "yard/hedge-arch", "Hedge arch", 2.3, 0.78, None),
    lit("garden-door", "yard/garden-door", "Garden door", 1.0, 2, 1, 1.8, 1.3, 3.0),
    e("hedge-ball", "yard/hedge-ball", "Hedge ball", 1.0, 1, 1, 1.35),
    e("hay-bales", "yard/hay-bales", "Hay bales", 1.0, 2, 1, 1.0),
    e("beehive", "yard/beehive", "Beehive", 1.0, 1, 1, 1.2),
    e("compost-bin", "yard/compost-bin", "Compost bin", 1.0, 1, 1, 1.0),
    e("rain-barrel", "yard/rain-barrel", "Rain barrel", 1.0, 1, 1, 1.5),
    e("tool-rack", "yard/tool-rack", "Tool rack", 1.0, 2, 1, 1.4),
    e("milk-churns", "yard/milk-churns", "Milk churns", 1.0, 1, 1, 0.9),
    e("firewood-stack", "yard/firewood-stack", "Firewood stack", 1.0, 2, 1, 1.1),
    e("pumpkin-patch", "yard/pumpkin-patch", "Pumpkin patch", 1.0, 2, 2, 0.6),
    e("windmill", "yard/windmill", "Windmill", 1.0, 2, 2, 3.6),
    e("farm-cart", "yard/farm-cart", "Produce cart", 1.0, 2, 1, 0.9),
    e("water-trough", "yard/water-trough", "Water trough", 1.0, 2, 1, 1.0),
    e("birdhouse", "yard/birdhouse", "Birdhouse", 1.0, 1, 1, 1.9),
    e("stone-fountain", "yard/stone-fountain", "Stone fountain", 1.0, 2, 2, 1.7),
    e("koi-pond", "yard/koi-pond", "Koi pond", 1.0, 2, 2, 0.6),
    e("flower-bed", "yard/flower-bed", "Flower bed", 1.0, 2, 1, 0.6),
    e("lavender-row", "yard/lavender-row", "Lavender", 1.0, 2, 1, 0.7),
    e("rose-obelisk", "yard/rose-obelisk", "Rose obelisk", 1.0, 1, 1, 1.8),
    e("tulip-tub", "yard/tulip-tub", "Tulip tub", 1.0, 1, 1, 0.9),
    e("toadstools", "yard/toadstools", "Toadstools", 1.0, 1, 1, 0.5),
    e("gazebo", "yard/gazebo", "Gazebo", 1.0, 2, 2, 3.0),
    e(STREET_LAMP, STREET_LAMP, "Street lamp", 1.0, 1, 1, 2.4),
    e("bakery", "town/bakery", "Bakery", 1.0, 5, 5, 4.1),
    e("boathouse", "town/boathouse", "Boathouse", 1.0, 5, 5, 3.9),
    e("cabin", "town/cabin", "Cabin", 1.0, 5, 5, 3.6),
    e("church", "town/church", "Church", 1.0, 5, 5, 6.0),
    e("club-blaze", "town/club-blaze", "Blaze clubhouse", 1.0, 5, 5, 4.9),
    e("club-foundry", "town/club-foundry", "Foundry clubhouse", 1.0, 5, 5, 5.1),
    e("club-harbour", "town/club-harbour", "Harbour clubhouse", 1.0, 5, 5, 4.2),
    e("club-summit", "town/club-summit", "Summit clubhouse", 1.0, 5, 5, 5.3),
    e("club-town", "town/club-town", "Town clubhouse", 1.0, 5, 5, 5.0),
    e("cottage", "town/cottage", "Cottage", 1.0, 5, 5, 3.7),
    e("florist", "town/florist", "Florist", 1.0, 5, 5, 4.1),
    e("general-store", "town/general-store", "General store", 1.0, 5, 5, 4.1),
    e("goods", "town/goods", "Goods", 1.0, 5, 5, 4.5),
    e("hall", "town/hall", "Town hall", 1.0, 5, 5, 4.4),
    e("hospital", "town/hospital", "Hospital", 1.0, 5, 5, 4.4),
    e("inn", "town/inn", "Inn", 1.0, 5, 5, 5.6),
    e("mayor", "town/mayor", "Mayor's house", 1.0, 5, 5, 5.7),
    e("museum", "town/museum", "Museum", 1.0, 5, 5, 5.6),
    e("police", "town/police", "Police station", 1.0, 5, 5, 4.8),
    e("pub", "town/pub", "Pub", 1.0, 5, 5, 5.0),
    e("tool-house", "town/tool-house", "Tool house", 1.0, 5, 5, 4.3),
    e("townhouse", "town/townhouse", "Townhouse", 1.0, 5, 5, 5.3),
    tier("lumen-1", "upgrades/lumen-1", "Grow lamp I", 0.65, 1, 1, 1.18, Some((0.85, 3.0)), 0.0),
    tier("lumen-2", "upgrades/lumen-2", "Grow lamp II", 0.65, 2, 1, 1.46, Some((0.85, 3.5)), 0.0),
    tier("lumen-3", "upgrades/lumen-3", "Grow lamp III", 0.65, 2, 1, 1.61, Some((0.85, 4.0)), 0.0),
    tier("tide-1", "upgrades/tide-1", "Irrigation pump I", 0.6, 1, 1, 1.03, None, 0.0),
    tier("tide-2", "upgrades/tide-2", "Irrigation pump II", 0.65, 2, 1, 1.32, None, 0.0),
    tier("tide-3", "upgrades/tide-3", "Irrigation pump III", 0.65, 2, 2, 1.56, None, 0.0),
    tier("water-1", "upgrades/water-1", "Water tank I", 0.65, 1, 1, 1.03, None, 0.0),
    tier("water-2", "upgrades/water-2", "Water tank II", 0.65, 2, 2, 1.56, None, 0.0),
    tier("water-3", "upgrades/water-3", "Water tank III", 0.65, 2, 2, 2.25, None, 0.0),
    tier("mill-1", "upgrades/mill-1", "Farm mill I", 0.65, 1, 1, 1.66, None, 0.0),
    tier("mill-2", "upgrades/mill-2", "Farm mill II", 0.7, 2, 2, 2.44, None, 0.0),
    tier("mill-3", "upgrades/mill-3", "Farm mill III", 0.7, 2, 2, 3.25, None, 0.0),
    tier("draft-1", "upgrades/draft-1", "Airflow fan I", 0.6, 1, 1, 1.2, None, 0.0),
    tier("draft-2", "upgrades/draft-2", "Airflow fan II", 0.65, 2, 1, 1.42, None, 0.0),
    tier("draft-3", "upgrades/draft-3", "Airflow fan III", 0.65, 2, 1, 1.77, None, 0.0),
    tier("press-1", "upgrades/press-1", "Fruit press I", 0.6, 1, 1, 1.31, None, 0.0),
    tier("press-2", "upgrades/press-2", "Fruit press II", 0.65, 2, 1, 1.42, None, 0.0),
    tier("press-3", "upgrades/press-3", "Fruit press III", 0.65, 2, 1, 1.6, None, 0.0),
    tier("house-1", "upgrades/house-1", "Glasshouse I", 0.65, 2, 1, 0.8, None, 0.0),
    tier("house-2", "upgrades/house-2", "Glasshouse II", 0.75, 3, 3, 1.91, None, 0.0),
    tier("house-3", "upgrades/house-3", "Glasshouse III", 0.7, 3, 3, 2.44, None, 0.0),
    tier("atrium-1", "upgrades/atrium-1", "Atrium I", 0.8, 2, 2, 1.54, Some((0.92, 3.0)), 0.0),
    tier("atrium-2", "upgrades/atrium-2", "Atrium II", 0.8, 3, 3, 2.11, Some((1.27, 3.5)), 0.0),
    tier("atrium-3", "upgrades/atrium-3", "Atrium III", 0.7, 3, 3, 2.35, Some((1.41, 4.0)), 0.0),
    tier("cloister-1", "upgrades/cloister-1", "Cloister I", 0.75, 3, 3, 2.9, None, 0.0),
    tier("cloister-2", "upgrades/cloister-2", "Cloister II", 0.7, 3, 3, 3.55, None, 0.0),
    tier("cloister-3", "upgrades/cloister-3", "Cloister III", 0.65, 3, 3, 3.47, None, 0.0),
    tier("chapel-1", "upgrades/chapel-1", "Chapel I", 0.7, 3, 3, 3.18, None, 0.0),
    tier("chapel-2", "upgrades/chapel-2", "Chapel II", 0.65, 3, 3, 4.11, None, 0.0),
    tier("chapel-3", "upgrades/chapel-3", "Chapel III", 0.62, 3, 3, 3.92, None, 0.0),
    tier("gate-1", "upgrades/gate-1", "Gatehouse I", 0.65, 3, 1, 2.26, None, 1.03),
    tier("gate-2", "upgrades/gate-2", "Gatehouse II", 0.6, 4, 1, 3.4, None, 1.23),
    tier("gate-3", "upgrades/gate-3", "Gatehouse III", 0.6, 4, 1, 3.73, None, 1.31),
    tier("array-1", "upgrades/array-1", "Solar array I", 0.65, 1, 1, 0.85, None, 0.0),
    tier("array-2", "upgrades/array-2", "Solar array II", 0.65, 2, 1, 0.88, None, 0.0),
    tier("array-3", "upgrades/array-3", "Solar array III", 0.65, 2, 2, 1.85, None, 0.0),
    tier("bank-1", "upgrades/bank-1", "Battery bank I", 0.65, 1, 1, 0.62, None, 0.0),
    tier("bank-2", "upgrades/bank-2", "Battery bank II", 0.65, 1, 1, 0.91, None, 0.0),
    tier("bank-3", "upgrades/bank-3", "Battery bank III", 0.65, 2, 1, 1.14, None, 0.0),
    tier("sunpump-1", "upgrades/sunpump-1", "Solar pump I", 0.65, 1, 1, 0.91, None, 0.0),
    tier("sunpump-2", "upgrades/sunpump-2", "Solar pump II", 0.65, 2, 1, 0.91, None, 0.0),
    tier("sunpump-3", "upgrades/sunpump-3", "Solar pump III", 0.65, 2, 1, 0.94, None, 0.0),
    tier("sundryer-1", "upgrades/sundryer-1", "Solar dryer I", 0.65, 1, 1, 0.94, None, 0.0),
    tier("sundryer-2", "upgrades/sundryer-2", "Solar dryer II", 0.65, 2, 1, 1.04, None, 0.0),
    tier("sundryer-3", "upgrades/sundryer-3", "Solar dryer III", 0.65, 2, 1, 1.12, None, 0.0),
    e("camp-tent", "camp/tent", "Tent", 1.0, 2, 2, 1.6),
    e("camp-bench", "camp/bench", "Camp bench", 1.0, 2, 1, 0.9),
    e("camp-blanket", "camp/blanket", "Picnic blanket", 1.0, 1, 1, 0.25),
    e("camp-bedroll", "camp/bedroll", "Bedroll and pack", 1.0, 1, 1, 0.55),
    e("camp-woodpile", "camp/woodpile", "Camp woodpile", 1.0, 2, 1, 0.6),
    e("camp-block", "camp/chopping-block", "Chopping block", 1.0, 1, 1, 0.5),
    e("camp-table", "camp/camp-table", "Camp table", 1.0, 2, 1, 0.8),
    e("camp-stump", "camp/stump-table", "Stump table", 1.0, 1, 1, 0.5),
    lit("camp-lantern", "camp/ground-lantern", "Camp lantern", 1.0, 1, 1, 0.45, 0.42, 3.0),
    e("pole-rope", "camp/pole-rope", "Rope light pole", 1.0, 1, 1, 2.7),
    e("pole-birch", "camp/pole-birch", "Birch light pole", 1.0, 1, 1, 2.8),
    e("pole-hook", "camp/pole-hook", "Crook light pole", 1.0, 1, 1, 2.55),
    e("pole-paper", "camp/pole-paper", "Paper lantern pole", 1.0, 1, 1, 2.85),
    e("pole-bunting", "camp/pole-bunting", "Pennant light pole", 1.0, 1, 1, 3.0),
    e("iron-fence", "yard/iron-fence", "Iron railing", 1.0, 1, 1, 1.0),
    e("ranch-fence", "yard/ranch-fence", "Ranch rail", 1.0, 1, 1, 0.9),
    e("stone-wall", "yard/stone-wall", "Stone wall", 1.0, 1, 1, 0.8),
    e("brick-wall", "yard/brick-wall", "Brick wall", 1.0, 1, 1, 0.9),
    e("bamboo-fence", "yard/bamboo-fence", "Bamboo fence", 1.0, 1, 1, 0.9),
    e("rope-fence", "yard/rope-fence", "Rope fence", 1.0, 1, 1, 0.8),
    arch("picket-gate", "yard/picket-gate", "Picket arch gate", 2.3, 0.8, None),
    arch("brick-gate", "yard/brick-gate", "Brick gate", 2.5, 0.8, Some((1.73, 3.5))),
    arch("torii-gate", "yard/torii-gate", "Torii gate", 2.3, 0.8, None),
    arch("tiki-gate", "yard/tiki-gate", "Tiki gate", 2.0, 0.8, Some((1.73, 3.5))),
    lit("stone-lantern", "yard/stone-lantern", "Stone lantern", 1.0, 1, 1, 1.3, 0.84, 3.0),
    e("water-basin", "yard/water-basin", "Water basin", 1.0, 1, 1, 0.7),
    e("zen-rocks", "yard/zen-rocks", "Zen rocks", 1.0, 2, 2, 0.6),
    lit("tiki-torch", "yard/tiki-torch", "Tiki torch", 1.0, 1, 1, 1.75, 1.55, 3.5),
    e("surf-rack", "yard/surf-rack", "Surfboard rack", 1.0, 2, 1, 1.6),
    e("beach-lounger", "yard/beach-lounger", "Beach lounger", 1.0, 2, 1, 0.9),
    lit("jack-lanterns", "yard/jack-lanterns", "Jack-o'-lanterns", 1.0, 1, 1, 0.6, 0.3, 2.5),
    e("corn-stook", "yard/corn-stook", "Corn stook", 1.0, 1, 1, 1.5),
    e("cider-barrels", "yard/cider-barrels", "Cider barrels", 1.0, 2, 1, 1.0),
    e("holiday-fence", "yard/holiday-fence", "Garland fence", 1.0, 1, 1, 0.9),
    arch("wreath-gate", "yard/wreath-gate", "Wreath gate", 2.3, 0.8, Some((1.66, 3.5))),
    lit("holiday-tree", "yard/holiday-tree", "Holiday tree", 1.0, 2, 2, 2.5, 1.3, 4.5),
    e("snowman", "yard/snowman", "Snowman", 1.0, 1, 1, 1.4),
    e("gift-stack", "yard/gift-stack", "Gift stack", 1.0, 1, 1, 0.6),
    e("sleigh", "yard/sleigh", "Gift sleigh", 1.0, 2, 1, 0.9),
    e("reindeer", "yard/reindeer", "Reindeer", 1.0, 1, 1, 1.5),
    lit("cocoa-stand", "yard/cocoa-stand", "Cocoa stand", 1.0, 2, 1, 1.9, 1.5, 3.5),
    lit("candy-lamp", "yard/candy-lamp", "Candy cane lamp", 1.0, 1, 1, 1.8, 1.34, 4.0),
    e("holiday-bench", "yard/holiday-bench", "Holiday bench", 1.0, 2, 1, 1.1),
    e("sled-bench", "yard/sled-bench", "Sled seat", 1.0, 2, 1, 0.5),
    e("cosy-chair", "yard/cosy-chair", "Cosy armchair", 1.0, 1, 1, 1.2),
    e("holiday-swing", "yard/holiday-swing", "Holiday swing", 1.0, 2, 1, 2.0),
    lit("winter-fire", "yard/winter-fire", "Winter fire", 1.0, 1, 1, 0.7, 0.45, 3.8),
    lit("parol-post", "yard/parol-post", "Parol post", 1.0, 1, 1, 2.1, 1.46, 4.5),
    arch("parol-arch", "yard/parol-arch", "Parol arch", 2.3, 0.8, Some((1.66, 4.5))),
    lit("christmas-lantern", "yard/christmas-lantern", "Christmas lantern", 1.0, 1, 1, 0.9, 0.46, 3.5),
    lit("series-pole", "yard/series-pole", "Series light pole", 1.0, 1, 1, 2.65, 1.82, 4.0),
    e("gift-tower", "yard/gift-tower", "Gift tower", 1.0, 1, 1, 1.9),
    e("santa-sack", "yard/santa-sack", "Santa sack", 1.0, 1, 1, 1.0),
    tier("lab", "home/breeding-table", "Breeding table", 0.8, 2, 1, 1.6, None, 0.0),
    e("hedge-module-1x1", "yard/hedge-module-1x1", "Boxwood hedge 1×1", 1.0, 1, 1, 1.2),
    e("hedge-module-1x2", "yard/hedge-module-1x2", "Boxwood hedge 1×2", 1.0, 2, 1, 1.2),
    e("hedge-module-1x3", "yard/hedge-module-1x3", "Boxwood hedge 1×3", 1.0, 3, 1, 1.2),
    e("hedge-module-1x4", "yard/hedge-module-1x4", "Boxwood hedge 1×4", 1.0, 4, 1, 1.2),
    e("hedge-module-wall", "yard/hedge-module-wall", "Boxwood wall", 1.0, 2, 1, 2.2),
    e("hedge-module-trellis", "yard/hedge-module-trellis", "Boxwood trellis wall", 1.0, 2, 1, 2.2),
    Entry { through: 1.5, ..e("hedge-module-arch", "yard/hedge-module-arch", "Boxwood archway", 1.0, 4, 1, 3.2) },
    e("pole-festoon", "camp/pole-festoon", "Festoon light pole", 1.0, 1, 1, 2.8),
    e("pole-star", "camp/pole-star", "Star light pole", 1.0, 1, 1, 2.9),
    e("pole-blossom", "camp/pole-blossom", "Blossom light pole", 1.0, 1, 1, 2.85),
    lit("solar-path-light", "camp/solar-path-light", "Solar path light", 1.0, 1, 1, 1.8, 1.63, 4.5),
    e("solar-controller", "camp/solar-controller", "Solar charge controller", 1.0, 1, 1, 0.9),
    lit("torch-post", "camp/torch-post", "Torch street light", 1.0, 1, 1, 2.2, 1.95, 3.5),
];

/// The bulbs a pole strings to its neighbours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Strand {
    Warm,
    /// Fewer, larger filament bulbs.
    Festoon,
    Star,
    Blossom,
}

/// A standing light pole, in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pole {
    /// Where the lights tie on.
    pub(crate) top: Vec3,
    pub(crate) lamp: Vec3,
    /// Where they are pegged down while no other pole is near.
    pub(crate) peg: Vec3,
    pub(crate) strand: Strand,
}

/// Each light pole by key: how high the fairy lights tie on, where its lantern hangs and
/// which bulbs it strings.
const POLES: [(&str, f32, Vec3, Strand); 9] = [
    ("series-pole", 2.45, Vec3::new(0.3, 1.82, 0.0), Strand::Warm),
    ("pole-rope", 2.45, Vec3::new(0.19, 1.75, 0.0), Strand::Warm),
    ("pole-birch", 2.6, Vec3::new(0.0, 1.95, 0.0), Strand::Warm),
    ("pole-hook", 2.3, Vec3::new(0.44, 2.0, 0.0), Strand::Warm),
    ("pole-paper", 2.7, Vec3::new(0.36, 2.0, 0.0), Strand::Warm),
    (
        "pole-bunting",
        2.8,
        Vec3::new(-0.18, 1.6, 0.0),
        Strand::Warm,
    ),
    (
        "pole-festoon",
        2.6,
        Vec3::new(0.0, 2.72, 0.0),
        Strand::Festoon,
    ),
    ("pole-star", 2.7, Vec3::new(0.0, 2.02, 0.2), Strand::Star),
    (
        "pole-blossom",
        2.6,
        Vec3::new(0.3, 1.95, 0.0),
        Strand::Blossom,
    ),
];

/// Lanterns whose glow shows: where each hangs on its piece, and how wide its halo. They
/// burn low by day and take over at night, as the fairy lights do. A light pole has its own.
const HALOES: [(&str, Vec3, f32); 12] = [
    ("lamp-post", Vec3::new(0.0, 1.95, 0.36), 1.3),
    ("leaf-lantern", Vec3::new(0.0, 1.6, 0.0), 0.9),
    ("camp-lantern", Vec3::new(0.0, 0.42, 0.0), 0.8),
    ("stone-lantern", Vec3::new(0.0, 0.84, 0.0), 0.9),
    ("tiki-torch", Vec3::new(0.0, 1.55, 0.0), 1.0),
    ("torch-post", Vec3::new(0.0, 1.95, 0.0), 1.0),
    ("jack-lanterns", Vec3::new(0.0, 0.3, 0.1), 0.9),
    ("cocoa-stand", Vec3::new(0.0, 1.5, 0.1), 1.0),
    ("candy-lamp", Vec3::new(0.4, 1.34, 0.0), 1.2),
    ("parol-post", Vec3::new(0.4, 1.46, 0.05), 1.3),
    ("parol-arch", Vec3::new(0.0, 1.66, 0.05), 1.9),
    ("christmas-lantern", Vec3::new(0.0, 0.46, 0.0), 1.2),
];

/// Where the camp's pieces stand at first: from the fire, and turned by quarters.
const CAMP_SET: [(&str, f32, f32, u8); 15] = [
    ("camp-bench", -2.1, 0.0, 1),
    ("camp-bench", 2.1, 0.0, 3),
    ("camp-bench", 0.0, 2.35, 2),
    ("camp-blanket", 1.7, 1.7, 0),
    ("camp-table", 1.75, -0.95, 0),
    ("camp-stump", -1.55, -1.55, 0),
    ("camp-woodpile", -1.12, -2.8, 1),
    ("camp-bedroll", -3.2, 0.0, 1),
    ("camp-tent", -2.6, 2.7, 1),
    ("camp-lantern", 1.6, 3.0, 0),
    ("pole-rope", -2.1, 0.85, 0),
    ("pole-birch", -2.3, -3.2, 0),
    ("pole-hook", 3.45, -2.55, 2),
    ("pole-paper", 2.55, 1.9, 1),
    ("pole-bunting", -3.6, -1.2, 0),
];

/// An entry of the catalogue, saved by its key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "&'static str", try_from = "String")]
pub(super) struct Item(u8);

impl Item {
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn at(index: usize) -> Option<Self> {
        (index < CATALOG.len()).then_some(Self(index as u8))
    }

    pub(super) fn index(self) -> usize {
        usize::from(self.0)
    }

    pub(super) fn entry(self) -> &'static Entry {
        &CATALOG[self.index()]
    }

    fn named(key: &str) -> Option<Self> {
        CATALOG
            .iter()
            .position(|entry| entry.key == key)
            .and_then(Self::at)
    }

    fn path(self) -> String {
        format!("farm/{}.glb#Scene0", self.entry().model)
    }

    pub(super) fn joins(self) -> bool {
        JOINERS.iter().any(|(key, _)| *key == self.entry().key)
    }

    /// Whether the build bar lists it with the fences, walls, gates and arches.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn of_fences(self) -> bool {
        let entry = self.entry();
        self.joins()
            || entry.key.starts_with("hedge-module-")
            || entry.through > 0.0 && entry.tab == 0 && self.tier_tab().is_none()
            || entry.key == "garden-door"
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn themed(self) -> bool {
        THEMED.contains(&self.entry().key)
    }

    /// Long hedges from before hedges joined, and the breeding table from before the greenhouse
    /// had one. Placed ones stay, but no more are sold.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn retired(self) -> bool {
        self.entry().key == "lab" || self.entry().key.starts_with("hedge-1x") && !self.joins()
    }

    /// The model of the longer run to a neighbour two hexes off.
    fn span_path(self) -> String {
        let model = JOINERS
            .iter()
            .find(|(key, _)| *key == self.entry().key)
            .map_or("picket-span", |(_, span)| span);
        format!("farm/yard/{model}.glb#Scene0")
    }

    pub(super) fn is_building(self) -> bool {
        self.entry().model.starts_with("town/")
    }

    fn is_lamp(self) -> bool {
        self.entry().key == STREET_LAMP
    }

    /// Whether it is part of the town: its buildings and street lamps.
    /// Whether the build bar lists it with the farm's structures rather than the garden's.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn of_farm(self) -> bool {
        [
            "hay-bales",
            "beehive",
            "compost-bin",
            "rain-barrel",
            "tool-rack",
            "milk-churns",
            "firewood-stack",
            "pumpkin-patch",
            "windmill",
            "farm-cart",
            "water-trough",
            "birdhouse",
            "scarecrow",
            "wheelbarrow",
            "cold-frame",
        ]
        .contains(&self.entry().key)
    }

    /// The build bar's tab for a tiered piece: machines that work the beds, or halls.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn tier_tab(self) -> Option<&'static str> {
        if self.entry().key == "lab" {
            return Some("machines");
        }
        if self.entry().key == "solar-controller" {
            return Some("solar");
        }
        let (family, _) = boons::tiered(self.entry().key)?;
        Some(match family {
            "array" | "bank" | "sunpump" | "sundryer" => "solar",
            "house" | "atrium" | "cloister" | "chapel" | "gate" => "halls",
            _ => "machines",
        })
    }

    /// What setting it down costs: machines, solar pieces and halls are bought, by tier.
    /// Plain decorations are free.
    pub(super) fn price(self) -> u32 {
        if self.entry().key == "solar-controller" {
            return 15;
        }
        if self.entry().key == "torch-post" {
            return 5;
        }
        if self.entry().key == "solar-path-light" {
            return 12;
        }
        if self.entry().key == "lab" {
            return 60;
        }
        let Some((family, tier)) = boons::tiered(self.entry().key) else {
            return 0;
        };
        let prices = match family {
            "water" => [20, 45, 90],
            "bank" => [25, 55, 110],
            "lumen" => [25, 60, 120],
            "tide" | "draft" | "press" => [30, 70, 140],
            "sundryer" => [30, 65, 130],
            "mill" => [35, 80, 160],
            "sunpump" => [35, 80, 150],
            "array" => [40, 90, 180],
            "house" => [50, 120, 240],
            "gate" => [60, 130, 260],
            "atrium" => [80, 180, 360],
            "chapel" => [100, 200, 380],
            "cloister" => [120, 240, 450],
            _ => return 0,
        };
        prices[usize::from(tier - 1)]
    }

    pub(super) fn of_town(self) -> bool {
        self.is_building() || self.is_lamp()
    }

    /// Whether it belongs to the camping set, and so to the build bar's Camp tab.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn of_camp(self) -> bool {
        self.entry().model.starts_with("camp/")
    }

    fn pole(self) -> Option<(f32, Vec3, Strand)> {
        POLES
            .iter()
            .find(|(key, ..)| *key == self.entry().key)
            .map(|&(_, top, lamp, strand)| (top, lamp, strand))
    }

    /// Whether it belongs on the build bar's Lights tab.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn of_lights(self) -> bool {
        self.pole().is_some()
            || matches!(
                self.entry().key,
                "camp-lantern" | "tiki-torch" | "torch-post" | "solar-path-light"
            )
    }

    fn is_tree(self) -> bool {
        self.entry().model.ends_with("-tree")
    }

    /// Which fruit it bears, of the two trees that do.
    fn fruit(self) -> Option<usize> {
        FRUIT_TREES
            .iter()
            .position(|(key, _)| *key == self.entry().key)
    }
}

impl From<Item> for &'static str {
    fn from(item: Item) -> Self {
        item.entry().key
    }
}

impl TryFrom<String> for Item {
    type Error = &'static str;

    fn try_from(key: String) -> Result<Self, Self::Error> {
        Self::named(&key).ok_or("unknown outdoor decoration")
    }
}

/// A decoration standing on the farm: the first hex of its footprint, and which sixth of a
/// turn it has taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Piece {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) caption: Option<super::signs::Caption>,
    pub(super) item: Item,
    /// Stable battery identity, retained when moved or undone.
    #[serde(default, skip_serializing_if = "no_power_id")]
    pub(super) power_id: u32,
    col: i32,
    row: i32,
    turn: u8,
    /// Kept in saves from when the town's first trees were protected.
    #[serde(default)]
    movable: bool,
    /// Centimetres off its hex, so the town's own pieces stand where they were drawn.
    /// Moving a piece puts it back on the hexes.
    #[serde(default, skip_serializing_if = "on_hex")]
    nudge: [i8; 2],
}

fn no_power_id(id: &u32) -> bool {
    *id == 0
}

fn on_hex(nudge: &[i8; 2]) -> bool {
    *nudge == [0; 2]
}

/// A saved piece: on hexes, or on the metre squares and quarter turns used before them.
#[derive(Deserialize)]
#[serde(untagged)]
pub(super) enum Stored {
    Hex(Piece),
    Square {
        item: Item,
        x: i32,
        z: i32,
        turn: u8,
    },
}

/// The middle of a hex, in world metres.
fn middle(cell: IVec2) -> Vec2 {
    PLOT_ORIGIN + grid::center(cell)
}

/// Where the town gate stands: across the boardwalk's mouth.
fn gate_at() -> Vec2 {
    Vec2::new(4.81 + super::shore::GAIN, 2.45)
}

fn cell_of(at: Vec2) -> IVec2 {
    grid::cell_at(at - PLOT_ORIGIN)
}

/// A turn saved in sixths, as the nearest quarter turn.
pub(super) fn quarter(sixths: u8) -> u8 {
    [0, 1, 1, 2, 3, 3][usize::from(sixths % 6)]
}

/// The side a piece's footprint heads out through; turning it goes the way its model does.
fn heading(turn: u8) -> usize {
    (4 - usize::from(turn % 4)) % 4
}

impl Piece {
    pub(super) fn town_tree(self) -> bool {
        self.item.is_tree() && self.centre().y > 24.0
    }

    pub(super) fn new(item: Item, cell: IVec2, turn: u8) -> Self {
        Self {
            caption: None,
            power_id: 0,
            item,
            col: cell.x,
            row: cell.y,
            turn,
            movable: true,
            nudge: [0; 2],
        }
    }

    /// A piece standing exactly at `at`.
    fn settled(item: Item, at: Vec2) -> Self {
        let cell = cell_of(at);
        let off = ((at - middle(cell)) * 100.0).round();
        Self {
            nudge: [off.x as i8, off.y as i8],
            ..Self::new(item, cell, 0)
        }
    }

    /// Whether it is the same piece in the same place, whatever its sign says.
    fn stands_as(self, other: Self) -> bool {
        let plain = |piece| Self {
            caption: None,
            power_id: 0,
            ..piece
        };
        plain(self) == plain(other)
    }

    pub(super) fn joins(self) -> bool {
        self.item.joins()
    }

    pub(super) fn turn(self) -> u8 {
        self.turn
    }

    fn cell(self) -> IVec2 {
        IVec2::new(self.col, self.row)
    }

    pub(super) fn cells(self) -> impl Iterator<Item = IVec2> {
        let entry = self.item.entry();
        // A square lot of three or five covers rings of cells about its middle.
        let rings = if entry.w == entry.d && entry.w >= 3 {
            (entry.w - 1) / 2
        } else {
            0
        };
        let mut about = vec![self.cell()];
        for _ in 0..rings {
            for cell in about.clone() {
                for next in grid::around(cell) {
                    if !about.contains(&next) {
                        about.push(next);
                    }
                }
            }
        }
        if rings == 0 {
            let (cell, side) = (self.cell(), heading(self.turn));
            if entry.w == 2 && entry.d == 2 {
                let next = grid::beside(cell, side);
                about.extend([
                    next,
                    grid::beside(cell, side + 3),
                    grid::beside(next, side + 3),
                ]);
            } else {
                let count = entry.w.max(entry.d) as usize;
                let row =
                    std::iter::successors(Some(cell), move |at| Some(grid::beside(*at, side)));
                about.extend(row.take(count).skip(1));
            }
        }
        about.into_iter()
    }

    /// Where the two posts of a gate stand, for the pieces that span a way.
    pub(super) fn posts(self) -> impl Iterator<Item = Vec2> {
        let span = self.item.entry().span;
        let across = self.transform().rotation * Vec3::X;
        let centre = self.centre();
        (span > 0.0)
            .then_some([-1.0, 1.0])
            .into_iter()
            .flatten()
            .map(move |side| centre + horizontal(across) * span * side)
    }

    pub(super) fn centre(self) -> Vec2 {
        let (sum, count) = self.cells().fold((Vec2::ZERO, 0.0), |(sum, count), cell| {
            (sum + middle(cell), count + 1.0)
        });
        sum / count + Vec2::new(f32::from(self.nudge[0]), f32::from(self.nudge[1])) / 100.0
    }

    /// Whether this is the town's building of that model, on its spot.
    #[cfg(test)]
    pub(super) fn stands_for(self, model: &str, at: Vec2) -> bool {
        self.item.entry().model == format!("town/{model}")
            && Self::settled(self.item, at)
                .transform()
                .translation
                .distance(self.transform().translation)
                < 0.5
    }

    pub(super) fn transform(self) -> Transform {
        let centre = self.centre();
        let entry = self.item.entry();
        let turn = f32::from(self.turn) * std::f32::consts::FRAC_PI_2;
        // A fence's arms each take their own heading; a deep piece runs along its Z.
        let turn = if self.item.joins() {
            0.0
        } else if entry.d > entry.w {
            turn + std::f32::consts::FRAC_PI_2
        } else {
            turn
        };
        // Plain trees differ a little by where they stand; fruit hangs to one size.
        let grown = if self.item.is_tree() && self.item.fruit().is_none() {
            0.9 + 0.05 * (self.col * 3 + self.row * 7).rem_euclid(6) as f32
        } else {
            1.0
        };
        Transform::from_xyz(
            centre.x,
            crate::world::relief::lift(centre.x, centre.y),
            centre.y,
        )
        .with_rotation(Quat::from_rotation_y(turn))
        .with_scale(if self.town_tree() {
            Vec3::new(1.2, 1.75, 1.2) * grown * (entry.scale / 1.17)
        } else {
            Vec3::splat(entry.scale * grown)
        })
    }

    /// The same spot on hexes as a piece saved on metre squares.
    fn from_square(item: Item, x: i32, z: i32, turn: u8) -> Vec<Self> {
        let entry = item.entry();
        let (w, d) = if turn.is_multiple_of(2) {
            (entry.w, entry.d)
        } else {
            (entry.d, entry.w)
        };
        let centre = Vec2::new(x as f32 + w as f32 / 2.0, z as f32 + d as f32 / 2.0);
        // A two metre fence becomes two fences in a row.
        if item.joins() {
            let along = if turn.is_multiple_of(2) {
                Vec2::X
            } else {
                Vec2::Y
            } * grid::WIDTH
                / 2.0;
            return [centre - along, centre + along]
                .map(|at| Self::new(item, cell_of(at), 0))
                .to_vec();
        }
        let turn = turn % 4;
        let origin = Self::new(item, IVec2::ZERO, turn);
        let offset = origin.centre() - middle(IVec2::ZERO);
        vec![Self::new(item, cell_of(centre - offset), turn)]
    }
}

/// How far, in metres, a structure can push a tree out of its way.
const PUSHED: f32 = 24.0;

/// Everything standing on the farm grounds, as saved.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "Vec<Piece>", try_from = "Vec<Stored>")]
pub(super) struct Yard(Vec<Piece>);

impl From<Yard> for Vec<Piece> {
    fn from(yard: Yard) -> Self {
        yard.0
    }
}

impl TryFrom<Vec<Stored>> for Yard {
    type Error = &'static str;

    /// A stored layout that no longer fits keeps what it can rather than losing the farm.
    fn try_from(stored: Vec<Stored>) -> Result<Self, Self::Error> {
        let mut yard = Self::default();
        for stored in stored {
            match stored {
                Stored::Hex(piece) => {
                    if piece.turn >= 6 {
                    } else if piece.item.is_tree()
                        && !piece.movable
                        && !crate::world::town::tree_clear(piece.centre())
                    {
                        yard.plant_tree(piece, crate::world::town::layout());
                    } else {
                        yard.0.push(piece);
                    }
                }
                // Squares and hexes never line up, so a crowded piece shuffles over.
                Stored::Square { item, x, z, turn } if turn < 4 => {
                    for piece in Piece::from_square(item, x, z, turn) {
                        if let Some(piece) = yard.nearest_room(piece) {
                            if piece.item.is_tree() {
                                let piece = Piece {
                                    movable: false,
                                    ..piece
                                };
                                yard.plant_tree(piece, crate::world::town::layout());
                            } else {
                                yard.add(piece);
                            }
                        }
                    }
                }
                Stored::Square { .. } => (),
            }
        }
        Ok(yard)
    }
}

impl Yard {
    pub(super) fn power_ids(&mut self, next: &mut u32, reserved: &std::collections::BTreeSet<u32>) {
        const LIMIT: u32 = 1_000_000_000;
        if !self
            .0
            .iter()
            .any(|p| matches!(boons::tiered(p.item.entry().key), Some(("bank", _))))
        {
            return;
        }
        let mut taken = reserved.clone();
        taken.extend(
            self.0
                .iter()
                .filter(|p| matches!(boons::tiered(p.item.entry().key), Some(("bank", _))))
                .map(|p| p.power_id)
                .filter(|id| (1..=LIMIT).contains(id)),
        );
        let largest = taken
            .iter()
            .copied()
            .filter(|id| *id <= LIMIT)
            .max()
            .unwrap_or(0);
        *next = (*next).clamp(1, LIMIT).max(largest + 1);
        if *next > LIMIT {
            *next = 1;
        }
        let mut used = std::collections::BTreeSet::new();
        for piece in &mut self.0 {
            if !matches!(boons::tiered(piece.item.entry().key), Some(("bank", _))) {
                continue;
            }
            if piece.power_id == 0 || piece.power_id > LIMIT || !used.insert(piece.power_id) {
                while taken.contains(next) {
                    *next = *next % LIMIT + 1;
                }
                piece.power_id = *next;
                taken.insert(*next);
                used.insert(*next);
                *next = *next % LIMIT + 1;
            }
        }
    }

    /// Fits a loaded yard to the square grid. One saved on hexes has its turns in sixths
    /// and its upright fences two rows apart. Nothing is taken away: a piece crowded by a
    /// larger footprint moves to the nearest room.
    pub(super) fn regrid(&mut self, hexes: bool) {
        let loaded = std::mem::take(&mut self.0);
        for mut piece in loaded.iter().copied() {
            if hexes {
                piece.turn = quarter(piece.turn);
            }
            piece.turn %= 4;
            if !piece.item.of_town() && self.occupied(piece.cells()) {
                piece = self.nearest_room(piece).unwrap_or(piece);
            }
            self.0.push(piece);
        }
        if !hexes {
            return;
        }
        let gaps: Vec<Piece> = self
            .pieces()
            .filter(|piece| piece.joins())
            .filter_map(|piece| {
                let [middle, far] = [1, 2].map(|row| piece.cell() + IVec2::Y * row);
                (self.fence_on(piece.item, far) && self.on(middle).is_none())
                    .then(|| Piece::new(piece.item, middle, piece.turn))
            })
            .collect();
        for piece in gaps {
            self.add(piece);
        }
    }

    /// The grounds as a new farm finds them.
    pub(super) fn planted() -> Self {
        Self::planted_in(crate::world::town::layout())
    }

    fn planted_in(town: &Layout) -> Self {
        let mut yard = Self::default();
        yard.plant(town);
        yard.seat_gate();
        yard.clear_structures(&Sites::default());
        yard.fence_the_house(&Sites::default());
        yard.settle_town(town, &Default::default());
        yard.settle_camp();
        yard
    }

    /// The tent, the seats and the light poles about the fire at `fire`, as pieces of their own.
    fn camp_about(fire: Vec2) -> impl Iterator<Item = Piece> {
        CAMP_SET.into_iter().filter_map(move |(key, x, z, turn)| {
            let at = fire + Vec2::new(x, z);
            let mut piece = Piece::new(Item::named(key)?, cell_of(at), turn);
            // A long piece's middle is not its first hex's, so measure from where it lands.
            let off = ((at - piece.centre()) * 100.0)
                .round()
                .clamp(Vec2::splat(-127.0), Vec2::splat(127.0));
            piece.nudge = [off.x as i8, off.y as i8];
            Some(piece)
        })
    }

    pub(super) fn settle_camp(&mut self) {
        for piece in Self::camp_about(campfire_at()) {
            self.settle_beside(piece);
        }
    }

    /// What the player already stood there stays; `piece` goes beside it.
    fn settle_beside(&mut self, piece: Piece) {
        if !self.occupied(piece.cells()) {
            self.add(piece);
        } else if let Some(piece) = self.nearest_room(piece) {
            self.add(piece);
        }
    }

    /// Each light pole standing.
    pub(super) fn poles(&self) -> impl Iterator<Item = Pole> + '_ {
        self.pieces().filter_map(|piece| {
            let (top, lamp, strand) = piece.item.pole()?;
            let stands = piece.transform();
            Some(Pole {
                top: stands.translation + Vec3::Y * top,
                lamp: stands.transform_point(lamp),
                peg: stands.transform_point(Vec3::new(-0.85, 0.05, 0.2)),
                strand,
            })
        })
    }

    /// Stands the town's buildings and street lamps as pieces of their own, to be moved,
    /// turned and taken down like any other. A sign keeps what was written on it.
    pub(super) fn settle_town(
        &mut self,
        town: &Layout,
        signs: &std::collections::BTreeMap<String, super::signs::Caption>,
    ) {
        if let Some(lamp) = Item::named(STREET_LAMP) {
            for &(x, z) in &town.lanterns {
                self.add(Piece::settled(lamp, Vec2::new(x, z)));
            }
        }
        for building in &town.buildings {
            if let Some(item) = Item::named(&building.model) {
                self.add(Piece {
                    caption: signs.get(&building.sign).copied(),
                    turn: building.turn,
                    ..Piece::settled(item, building.at.into())
                });
            }
        }
    }

    /// Brings a farm set out from the town `was` up to `now`, changing only what differs
    /// between them. What the player stood in the way stays, as does anything `taken`.
    /// Returns whether everything found room.
    pub(super) fn follow_town(
        &mut self,
        was: &Layout,
        now: &Layout,
        taken: impl Fn(Vec2) -> bool,
    ) -> bool {
        let start = Self::planted_in(now).0;
        let of_town = |piece: &Piece| piece.item.is_tree() || piece.item.of_town();
        let after: Vec<Piece> = start.iter().copied().filter(of_town).collect();
        let mut before = Self::planted_in(was).0;
        before.retain(of_town);
        let among = |pieces: &[Piece], piece: Piece| pieces.iter().any(|p| p.stands_as(piece));
        let mut gone: Vec<Piece> = before
            .iter()
            .copied()
            .filter(|&piece| !among(&after, piece))
            .collect();
        let mut moves = Vec::new();
        for &piece in &after {
            if among(&before, piece) || among(&self.0, piece) {
                continue;
            }
            // One gone and one new of a kind is a move, which keeps what its sign says.
            let from = gone.iter().position(|old| old.item == piece.item);
            let old = from.map(|index| gone.swap_remove(index)).and_then(|old| {
                let index = self.0.iter().position(|p| p.stands_as(old)).or_else(|| {
                    // The player may have moved that building, or a structure pushed the tree.
                    self.0.iter().position(|p| {
                        p.item == old.item
                            && (p.item.is_building() || p.item.is_tree() && !p.movable)
                            && !among(&before, *p)
                            && !among(&after, *p)
                    })
                })?;
                Some(self.0.remove(index))
            });
            // A new building pushes trees aside. One the player cut down stays gone.
            let pushed = from.is_some()
                && piece.item.is_tree()
                && !now.trees.iter().any(|tree| {
                    !was.trees.contains(tree) && cell_of(Vec2::new(tree.0, tree.1)) == piece.cell()
                });
            if old.is_some() || !pushed {
                moves.push((piece, old));
            }
        }
        self.0
            .retain(|piece| !gone.iter().any(|old| old.stands_as(*piece)));
        // The first pass knows trees by where these structures push them. One still where the
        // old town planted it, or where the old structures pushed it, goes too.
        let [planted, kept] = [was, now].map(|town| {
            let mut yard = Self::default();
            yard.plant(town);
            yard.0
        });
        for &old in planted.iter().filter(|&&p| !among(&kept, p)) {
            let index = (0..self.0.len())
                .filter(|&i| {
                    let p = self.0[i];
                    p.item == old.item
                        && !p.movable
                        && p.centre().distance(old.centre()) < PUSHED
                        && !among(&before, p)
                        && !among(&after, p)
                })
                .min_by(|&a, &b| {
                    let far = |i: usize| self.0[i].centre().distance(old.centre());
                    far(a).total_cmp(&far(b))
                });
            if let Some(index) = index {
                self.0.remove(index);
            }
        }
        let mut left = Vec::new();
        let mut all = true;
        for (piece, old) in moves {
            let blocked = piece.cells().any(|cell| {
                bed_at(cell).is_some()
                    || taken(middle(cell))
                    // What a new farm starts with may stand close, as it does there.
                    || self
                        .pieces()
                        .any(|p| !among(&start, p) && p.cells().any(|other| other == cell))
            });
            let caption = old.and_then(|old| old.caption);
            if blocked || !self.add(Piece { caption, ..piece }) {
                all = false;
                left.extend(old);
            }
        }
        for old in left {
            let back = if self.occupied(old.cells()) {
                self.nearest_room(old).map_or(old, |room| Piece {
                    caption: old.caption,
                    movable: old.movable,
                    ..room
                })
            } else {
                old
            };
            self.add(back);
        }
        all
    }

    /// A wooden fence behind and beside the house at `house`, open at the front to the camp,
    /// with bushes about it.
    fn garden_about(house: Vec2) -> Vec<Piece> {
        // Set out about the house's first place, and carried along with it.
        let by = cell_of(house) - cell_of(Vec2::new(-4.8, -11.2));
        // Straight runs on hexes: along a row, or up a column two rows at a time.
        let row = |from: f32, to: f32, z: f32| {
            let (a, b) = (cell_of(Vec2::new(from, z)), cell_of(Vec2::new(to, z)));
            (a.x..=b.x).map(move |x| IVec2::new(x, a.y))
        };
        let column = |x: f32, from: f32, to: f32| {
            let (a, b) = (cell_of(Vec2::new(x, from)), cell_of(Vec2::new(x, to)));
            (a.y..=b.y).map(move |y| IVec2::new(a.x, y))
        };
        // The side toward the drying station stays open, and so does the foot of the tower's ladder.
        let fence = column(-2.2, -13.6, -8.8)
            .chain(row(-6.6, -1.6, -13.7))
            .map(|cell| (FENCE, cell));
        let bushes = [
            ("bloom-bush", -7.1, -12.6),
            ("berry-bush", -7.1, -11.4),
            ("bloom-bush", -7.1, -10.2),
            ("berry-bush", -7.2, -8.4),
            ("bloom-bush", -7.3, -7.4),
            ("berry-bush", -6.2, -12.9),
            ("bloom-bush", -5.0, -12.9),
            ("berry-bush", -3.6, -12.9),
            ("bloom-bush", -2.3, -12.4),
            ("berry-bush", -2.3, -11.0),
            ("bloom-bush", -2.3, -8.2),
            ("berry-bush", -2.0, -7.2),
            ("bloom-bush", -8.0, -4.8),
            ("berry-bush", -1.6, -3.9),
        ]
        .map(|(key, x, z)| (key, cell_of(Vec2::new(x, z))));
        bushes
            .into_iter()
            .chain(fence)
            .filter_map(|(key, cell)| Some(Piece::new(Item::named(key)?, cell + by, 0)))
            .collect()
    }

    /// The grounds as a farm in the town `was` would have them, for tests of moving on.
    #[cfg(test)]
    pub(super) fn set_out(was: &Layout, sites: &Sites) -> Self {
        let mut yard = Self::default();
        yard.plant(was);
        yard.seat_gate();
        yard.settle_town(was, &Default::default());
        for piece in Self::garden_about(was.structures.farmhouse.into())
            .into_iter()
            .chain(Self::camp_about(was.structures.campfire.into()))
        {
            if !yard.occupied(piece.cells()) && !sites.covers_ground(piece.centre(), 0.0) {
                yard.add(piece);
            }
        }
        yard.clear_structures(sites);
        yard
    }

    /// Fences the house in, keeping only what is clear of walls, doors and the worn ways.
    pub(super) fn fence_the_house(&mut self, sites: &Sites) {
        for piece in Self::garden_about(super::farmhouse_at()) {
            self.fence_with(piece, sites);
        }
    }

    fn fence_with(&mut self, piece: Piece, sites: &Sites) {
        let at = piece.centre();
        if !self.occupied(piece.cells())
            && !solid::taken(at)
            && crate::world::path_distance(at) > 0.45
            && at.distance(house_at()) > 1.6
            && !crate::world::camp_covers(at, 0.0)
            && !sites.covers_ground(at, 0.0)
        {
            self.add(piece);
        }
    }

    /// Carries the camp and the house's garden along when the farm's buildings are laid out
    /// anew, and moves whatever the player stood where they are now. Returns whether
    /// everything found room.
    pub(super) fn follow_farmyard(
        &mut self,
        [seats, fence]: [Vec<Piece>; 2],
        sites: &Sites,
        taken: impl Fn(Vec2) -> bool,
    ) -> bool {
        let start = Self::planted().0;
        let mut all = true;
        for index in 0..self.0.len() {
            let piece = self.0[index];
            let in_the_way = |at: Vec2| in_farmyard_way(at) || sites.covers_ground(at, 0.0);
            if piece.item.is_tree()
                || piece.item.of_town()
                || piece.item.entry().span > 0.0
                || start.iter().any(|p| p.stands_as(piece))
                || !piece.cells().map(middle).any(in_the_way)
            {
                continue;
            }
            let room = (1..=24)
                .flat_map(|ring| {
                    (0..24).map(move |i| {
                        Vec2::from_angle(i as f32 * std::f32::consts::TAU / 24.0) * ring as f32
                    })
                })
                .map(|by| {
                    let cell = cell_of(piece.centre() + by);
                    Piece {
                        col: cell.x,
                        row: cell.y,
                        ..piece
                    }
                })
                .find(|room| {
                    !self.occupied(room.cells())
                        && room.cells().map(middle).all(|at| {
                            buildable(at)
                                && !near_site(at)
                                && !sites.covers_ground(at, 0.0)
                                && !crate::world::camp_covers(at, 0.0)
                                && !taken(at)
                        })
                });
            match room {
                Some(room) => self.0[index] = room,
                None => all = false,
            }
        }
        for piece in seats {
            self.settle_beside(piece);
        }
        for piece in fence {
            self.fence_with(piece, sites);
        }
        all
    }

    /// Takes up what of the camp and the house's garden moves with them, as it will stand after.
    pub(super) fn lift_farmyard(&mut self, was: &Structures, now: &Structures) -> [Vec<Piece>; 2] {
        let mut carried = |was: Vec<Piece>, now: Vec<Piece>| -> Vec<Piece> {
            was.into_iter()
                .zip(now)
                .filter(|(old, new)| old != new)
                .filter_map(|(old, new)| {
                    let index = self.0.iter().position(|p| p.stands_as(old))?;
                    self.0.remove(index);
                    Some(new)
                })
                .collect()
        };
        let camp = |structures: &Structures| Self::camp_about(structures.campfire.into()).collect();
        let garden = |structures: &Structures| Self::garden_about(structures.farmhouse.into());
        [
            carried(camp(was), camp(now)),
            carried(garden(was), garden(now)),
        ]
    }

    pub(super) fn trees_clear(&self, sites: &Sites) -> bool {
        self.pieces()
            .filter(|piece| piece.item.is_tree())
            .all(|piece| sites.tree_clear(piece.centre()))
    }

    fn plant_tree(&mut self, mut piece: Piece, town: &Layout) {
        // A trunk that would land in a bed stands just outside the field instead.
        if bed_at(piece.cell()).is_some() {
            let free = grid::around(piece.cell())
                .into_iter()
                .filter(|&cell| bed_at(cell).is_none())
                .map(|cell| Piece {
                    col: cell.x,
                    row: cell.y,
                    ..piece
                })
                .find(|moved| !self.occupied(moved.cells()));
            piece = free.unwrap_or(piece);
        }
        if town.tree_clear(piece.centre()) {
            if !self.occupied(piece.cells()) {
                self.add(piece);
            }
            return;
        }
        // Keep trees from older layouts in the grove beyond the west street.
        for x in [-56.0, -53.0, -50.0, -47.0, -44.0, -41.0, -38.0, -35.0] {
            for z in [25.0, 50.0, 53.0] {
                let moved = Piece {
                    movable: piece.movable,
                    ..Piece::new(piece.item, cell_of(Vec2::new(x, z)), piece.turn)
                };
                if !self.occupied(moved.cells()) && town.tree_clear(moved.centre()) {
                    self.add(moved);
                    return;
                }
            }
        }
    }

    /// Puts the town gate across the boardwalk's mouth, facing the town, if its hexes are free.
    pub(super) fn seat_gate(&mut self) {
        let Some(item) = Item::named("town-gate") else {
            return;
        };
        let piece = Piece::new(item, cell_of(gate_at()), 2);
        if !self.occupied(piece.cells()) {
            self.add(piece);
        }
    }

    /// Carries a gate still at the old boardwalk's mouth out to the new shore.
    pub(super) fn move_gate(&mut self) {
        let old = cell_of(gate_at() - Vec2::X * super::shore::GAIN);
        let at = cell_of(gate_at());
        if let Some(gate) = self.0.iter_mut().find(|piece| {
            piece.item.entry().key == "town-gate" && IVec2::new(piece.col, piece.row) == old
        }) {
            (gate.col, gate.row) = (at.x, at.y);
        }
    }

    /// Sets out the town's trees and the two fruit trees wherever their hex is still free.
    pub(super) fn plant(&mut self, town: &Layout) {
        let trees = town
            .trees
            .iter()
            .map(|&(x, z, size, turn, kind)| {
                let key = if z > 24.0 {
                    if size > 1.0 {
                        "oak-tree"
                    } else if kind == 0 {
                        "pine-tree"
                    } else {
                        "pear-tree"
                    }
                } else {
                    ["apple-tree", "pear-tree"][kind]
                };
                let turn = (turn / std::f32::consts::FRAC_PI_2).round() as i32;
                (key, Vec2::new(x, z), turn.rem_euclid(4) as u8)
            })
            .collect::<Vec<_>>();
        let fruit = FRUIT_TREES.map(|(key, at)| (key, at, 0));
        for (key, at, turn) in fruit.into_iter().chain(trees) {
            let Some(item) = Item::named(key) else {
                continue;
            };
            let piece = Piece {
                movable: false,
                ..Piece::new(item, cell_of(at), turn)
            };
            self.plant_tree(piece, town);
        }
    }

    fn clear_for_tree(at: Vec2, sites: &Sites) -> bool {
        !crate::world::camp_covers(at, 0.55)
            && at.distance(coop::clearing().0) > coop::clearing().1 + 0.5
            && sites.tree_clear(at)
            && [
                super::farmhouse_at(),
                stand_at(),
                coop::gate(),
                super::lighthouse_at(),
                campfire_at(),
                super::tower_at(),
            ]
            .into_iter()
            .all(|house| {
                at.distance(house) > 3.0 && crate::world::town::crown_clear(at - house, 2.0)
            })
    }

    pub(super) fn clear_structures(&mut self, sites: &Sites) {
        for index in 0..self.0.len() {
            let tree = self.0[index];
            if !tree.item.is_tree() || Self::clear_for_tree(tree.centre(), sites) {
                continue;
            }
            let origin = tree.centre();
            let replacement = (1..=PUSHED as i32)
                .flat_map(|ring| {
                    (0..24).map(move |i| {
                        origin
                            + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 24.0)
                                * ring as f32
                    })
                })
                .map(|at| Piece {
                    movable: tree.movable,
                    ..Piece::new(tree.item, cell_of(at), tree.turn)
                })
                .find(|candidate| {
                    let at = candidate.centre();
                    Self::clear_for_tree(at, sites)
                        && buildable(at)
                        && !near_site(at)
                        && !self.occupied(candidate.cells())
                        && self
                            .pieces()
                            .all(|p| !p.item.is_tree() || p.centre().distance(at) > 2.2)
                });
            if let Some(piece) = replacement {
                self.0[index] = piece;
            }
        }
    }

    /// Where the fruit tree of this kind stands, if it is planted.
    pub(super) fn fruit_tree(&self, kind: usize) -> Option<Vec2> {
        self.pieces()
            .find(|piece| piece.item.fruit() == Some(kind))
            .map(Piece::centre)
    }

    pub(super) fn rename(&mut self, piece: Piece, caption: Option<super::signs::Caption>) {
        if let Some(found) = self.0.iter_mut().find(|p| **p == piece) {
            found.caption = caption;
        }
    }

    /// The breeding tables standing outside.
    pub(super) fn breeding_tables(&self) -> impl Iterator<Item = Transform> + '_ {
        self.pieces()
            .filter(|piece| piece.item.entry().key == "lab")
            .map(Piece::transform)
    }

    pub(super) fn pieces(&self) -> impl Iterator<Item = Piece> + '_ {
        self.0.iter().copied()
    }

    fn occupied(&self, cells: impl Iterator<Item = IVec2>) -> bool {
        let cells: Vec<IVec2> = cells.collect();
        self.pieces()
            .any(|piece| piece.cells().any(|cell| cells.contains(&cell)))
    }

    /// `piece` where it is, or as close by as there is room for it.
    fn nearest_room(&self, piece: Piece) -> Option<Piece> {
        let mut near = vec![piece.cell()];
        for _ in 0..3 {
            for cell in near.clone() {
                for next in grid::around(cell) {
                    if !near.contains(&next) {
                        near.push(next);
                    }
                }
            }
        }
        near.into_iter()
            .map(|cell| Piece::new(piece.item, cell, piece.turn))
            .find(|piece| !self.occupied(piece.cells()))
    }

    /// The piece covering `cell`.
    pub(super) fn on(&self, cell: IVec2) -> Option<Piece> {
        self.pieces()
            .find(|piece| piece.cells().any(|other| other == cell))
    }

    fn fence_on(&self, item: Item, cell: IVec2) -> bool {
        self.pieces()
            .any(|piece| piece.item == item && piece.cell() == cell)
    }

    /// The directions a fence or hedge on `cell` reaches in, counting those `planned`.
    pub(super) fn fence_arms(&self, item: Item, cell: IVec2, turn: u8, planned: &[IVec2]) -> u16 {
        let fenced = |cell| planned.contains(&cell) || self.fence_on(item, cell);
        grid::arms(grid::links(cell, fenced), heading(turn))
    }

    // A gate replaces only the middle picket of a straight run. Keep the
    // original piece for picking, saving and restoring the fence on road removal.
    fn gate_turn(&self, piece: Piece, roads: &[super::road::Road]) -> Option<u8> {
        if piece.item.entry().key != FENCE || roads.is_empty() {
            return None;
        }
        let at = piece.centre();
        let links = grid::links(piece.cell(), |cell| self.fence_on(piece.item, cell));
        let turn = match links {
            0x11 => 0,
            0x44 => 1,
            _ => return None,
        };
        let normal = if turn == 0 { Vec2::Y } else { Vec2::X };
        roads
            .iter()
            .any(|road| {
                road.covers(at)
                    && [-0.6, 0.6]
                        .into_iter()
                        .all(|d| road.covers(at + normal * d))
            })
            .then_some(turn)
    }

    /// The hexes a picket fence leaps, which block like the fence itself.
    fn spans(&self) -> impl Iterator<Item = (Vec2, f32)> + '_ {
        self.pieces()
            .filter(|piece| piece.item.joins())
            .flat_map(|piece| {
                let links = grid::links(piece.cell(), |cell| self.fence_on(piece.item, cell));
                [1, 3]
                    .into_iter()
                    .filter(move |direction| links & 1 << direction != 0)
                    .map(move |direction| (middle(piece.cell()) + grid::run(direction) / 2.0, 0.35))
            })
    }

    /// The circles one piece puts in a walker's way.
    fn girths(piece: Piece) -> impl Iterator<Item = (Vec2, f32)> {
        // Only a trunk or a lamp's post is in the way, so their neighbours stay passable.
        let girth = if piece.item.is_tree() {
            0.2
        } else if piece.item.is_lamp() || piece.item.pole().is_some() {
            0.1
        } else if piece.item.entry().key == "camp-blanket" {
            // Walked over.
            0.0
        } else {
            grid::WIDTH / 2.0
        };
        let off = Vec2::new(f32::from(piece.nudge[0]), f32::from(piece.nudge[1])) / 100.0;
        // A house is two wide circles rather than every hex of its lot, which paths
        // would otherwise measure one by one. An arch is its two posts.
        let entry = piece.item.entry();
        // A gate across a way is its two posts, like an arch.
        let through = entry.through.max(entry.span);
        let pair = if piece.item.is_building() {
            Some((0.45, 1.6))
        } else {
            // A gatehouse's towers are thicker than an arch's posts.
            let post = if entry.key == "hedge-module-arch" {
                0.5
            } else if entry.w > 2 {
                0.4
            } else {
                0.18
            };
            (through > 0.0).then_some((through, post))
        };
        let pair = pair.map(|(apart, radius)| {
            let across = horizontal(piece.transform().rotation * Vec3::X) * apart;
            [-1.0, 1.0].map(|side| (piece.centre() + across * side, radius))
        });
        let small = pair.is_none().then(|| piece.cells());
        pair.into_iter().flatten().chain(
            small
                .into_iter()
                .flatten()
                .map(move |cell| (middle(cell) + off, girth)),
        )
    }

    /// Every solid hex a walker has to go round, as circles.
    #[cfg(test)]
    pub(super) fn blockers(&self) -> Vec<(Vec2, f32)> {
        self.blockers_with_roads(&[])
    }

    pub(super) fn blockers_with_roads(&self, roads: &[super::road::Road]) -> Vec<(Vec2, f32)> {
        self.pieces()
            .filter(|piece| self.gate_turn(*piece, roads).is_none())
            .flat_map(Self::girths)
            .chain(self.spans())
            .collect()
    }

    pub(super) fn blocks(&self, at: Vec2) -> bool {
        self.blocks_with_roads(at, &[])
    }

    pub(super) fn blocks_with_roads(&self, at: Vec2, roads: &[super::road::Road]) -> bool {
        // Walking asks this often, so only what stands near is measured.
        let near = |piece: &Piece| middle(piece.cell()).distance_squared(at) < 36.0;
        self.pieces()
            .filter(near)
            .filter(|piece| self.gate_turn(*piece, roads).is_none())
            .flat_map(Self::girths)
            .chain(self.spans())
            .any(|(center, radius)| at.distance_squared(center) < radius * radius)
    }

    pub(super) fn fits(&self, piece: Piece, sites: &Sites, farmer: Vec2) -> bool {
        let cells: Vec<IVec2> = piece.cells().collect();
        piece.turn < 4
            && self.0.len() < YARD_FOR
            && !self.occupied(cells.iter().copied())
            // One fruit tree of each kind, so the day's fruit hangs in one place.
            && piece.item.fruit().is_none_or(|kind| self.fruit_tree(kind).is_none())
            && (!piece.item.is_tree() || Self::clear_for_tree(piece.centre(), sites))
            && !cells.contains(&cell_of(farmer))
            && cells.iter().all(|cell| {
                let at = middle(*cell);
                let shore = piece.item.entry().span > 0.0;
                let open = if shore {
                    gateway(at)
                } else if piece.item.of_town() {
                    // Town fronts and lamps stand right by the ways.
                    buildable_by(at, 0.3)
                } else {
                    buildable(at)
                };
                open
                    && !near_site(at)
                    && !sites.covers_ground(at, 0.0)
            })
            && piece
                .posts()
                .all(|at| gateway(at) && !sites.covers_ground(at, 0.0))
    }

    /// The lower tier that `piece` would replace where it lands.
    pub(super) fn upgraded(&self, piece: Piece) -> Option<Piece> {
        let (family, tier) = boons::tiered(piece.item.entry().key)?;
        self.on(piece.cell()).filter(|old| {
            boons::tiered(old.item.entry().key)
                .is_some_and(|(kind, level)| kind == family && level < tier)
        })
    }

    /// Whether `piece` can be set down, on open ground or over its own lower tier.
    pub(super) fn can_place(&self, piece: Piece, sites: &Sites, farmer: Vec2) -> bool {
        match self.upgraded(piece) {
            Some(old) => {
                let mut without = self.clone();
                without.remove(old);
                without.fits(piece, sites, farmer)
            }
            None => self.fits(piece, sites, farmer),
        }
    }

    /// What setting `piece` down costs: an upgrade pays the difference.
    pub(super) fn cost(&self, piece: Piece) -> u32 {
        let traded = self.upgraded(piece).map_or(0, |old| old.item.price());
        piece.item.price().saturating_sub(traded)
    }

    /// The coins standing on the grounds.
    pub(super) fn value(&self) -> u32 {
        self.pieces().map(|piece| piece.item.price()).sum()
    }

    pub(super) fn add(&mut self, piece: Piece) -> bool {
        let fits = piece.turn < 4 && self.0.len() < YARD_FOR;
        if fits {
            self.0.push(piece);
        }
        fits
    }

    pub(super) fn remove(&mut self, piece: Piece) {
        if let Some(index) = self.0.iter().position(|other| *other == piece) {
            self.0.remove(index);
        }
    }

    /// The piece a pointer along `ray` is on, nearest first.
    pub(super) fn under(&self, ray: Ray3d) -> Option<Piece> {
        self.under_at(ray).map(|(_, piece)| piece)
    }

    /// The same, with how far along the ray it stands.
    pub(super) fn under_at(&self, ray: Ray3d) -> Option<(f32, Piece)> {
        let inverse = ray.direction.as_vec3().recip();
        self.pieces()
            .flat_map(|piece| {
                piece
                    .cells()
                    .map(middle)
                    .chain(piece.posts())
                    .map(move |at| (piece, at))
            })
            .filter_map(|(piece, at)| {
                // A canopy spreads past its hex.
                let half = if piece.item.is_tree() {
                    0.7
                } else {
                    grid::WIDTH / 2.0
                };
                let foot = crate::world::relief::lift(at.x, at.y);
                let low = Vec3::new(at.x - half, foot, at.y - half);
                let high = Vec3::new(at.x + half, foot + piece.item.entry().height, at.y + half);
                let a = (low - ray.origin) * inverse;
                let b = (high - ray.origin) * inverse;
                let near = a.min(b).max_element();
                (near <= a.max(b).min_element() && near > 0.0).then_some((near, piece))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }
}

/// Whether the ground here can take a decoration: dry land, off the paths, clear of the
/// field and not already taken by a tree, a building or the shore.
/// Whether a lane hex by the field can take something.
pub(super) fn open_lane(at: Vec2) -> bool {
    buildable(at)
}

fn buildable(at: Vec2) -> bool {
    buildable_by(at, 0.72)
}

/// The same, keeping `clearance` metres from the middle of a path.
fn buildable_by(at: Vec2, clearance: f32) -> bool {
    let ashore = at.x <= turf_line(at.y) - 0.8 || crate::world::sculpt::dry(at) > 0.9;
    let land = at.x >= LAND_MIN.x + 0.5
        && at.x <= LAND_MAX.x - 0.5
        && at.y >= LAND_MIN.z + 1.0
        && at.y <= LAND_MAX.z - 0.5;
    land && ashore
        && bed_at(cell_of(at)).is_none()
        && crate::world::path_distance(at) > clearance
        && !solid::taken(at)
        && !crate::world::relief::uneven(at)
}

/// Where a gate may stand: on the land, the path or the shore's edge, but clear of the field
/// and of anything solid.
fn gateway(at: Vec2) -> bool {
    at.x >= LAND_MIN.x + 0.5
        && at.x <= turf_line(at.y) + 1.6
        && at.y >= LAND_MIN.z + 1.0
        && at.y <= LAND_MAX.z - 0.5
        && bed_at(cell_of(at)).is_none()
        && !solid::taken(at)
        && !crate::world::relief::uneven(at)
}

/// The spots the farmer has to stand to use the farm's buildings.
fn near_site(at: Vec2) -> bool {
    let sites = [
        (house_at(), 2.0),
        (stand_at(), 1.9),
        (super::lounge::middle(), super::lounge::REACH),
        (coop::gate(), 1.5),
        (dock_at(), 1.7),
        (Vec2::new(ladder(0.0).0.x, ladder(0.0).0.z), 1.4),
        (campfire_at(), 1.9),
        (POND, super::pond::REACH + 1.0),
    ];
    sites.iter().any(|(site, size)| at.distance(*site) < *size)
}

/// Whether something standing at `at` is in the way of the farm's buildings, doors or roads.
pub(super) fn in_farmyard_way(at: Vec2) -> bool {
    solid::taken(at)
        || near_site(at)
        || crate::world::path_distance(at) < 0.5
        || crate::world::relief::uneven(at)
}

/// A decoration in the player's hands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Held {
    item: Item,
    turn: u8,
    /// Where it was picked up, to put it back on cancel.
    from: Option<Piece>,
    /// Where a finger last tapped, waiting to be confirmed.
    aim: Option<(IVec2, u8)>,
}

impl Held {
    fn piece(self, (cell, _): (IVec2, u8)) -> Piece {
        Piece {
            caption: self.from.and_then(|piece| piece.caption),
            power_id: self.from.map_or(0, |piece| piece.power_id),
            ..Piece::new(self.item, cell, self.turn)
        }
    }
}

impl Farm {
    /// Whether an outdoor piece is in hand or the farmer is rearranging the grounds.
    pub(crate) fn arranging_yard(&self) -> bool {
        self.yard_mode || self.yard_held.is_some() || self.site_held.is_some()
    }

    /// The outdoor piece in hand, for the page.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn carrying_yard(&self) -> Option<Item> {
        self.yard_held.map(|held| held.item)
    }

    /// The turn of the outdoor piece in hand, for tests.
    #[cfg(test)]
    pub(super) fn carried_yard_turn(&self) -> Option<u8> {
        self.yard_held.map(|held| held.turn)
    }

    /// The yard as it should be saved: a piece being moved still counts where it was.
    pub(super) fn kept_yard(&self) -> Yard {
        let mut yard = self.yard.clone();
        if let Some(piece) = self.yard_held.and_then(|held| held.from) {
            yard.add(piece);
        }
        yard
    }

    /// Puts an outdoor piece in hand from the work table. The farmer carries it out.
    pub(super) fn carry_yard(&mut self, item: Item) {
        self.cancel();
        self.cancel_yard();
        self.yard_held = Some(Held {
            item,
            turn: 0,
            from: None,
            aim: None,
        });
        self.message = "Take it outside to place it.";
    }

    /// Puts a moved piece back and lets go of what is in hand.
    pub(super) fn cancel_yard(&mut self) {
        // A building never left its place, so letting go is enough.
        self.site_held = None;
        if let Some(piece) = self.yard_held.take().and_then(|held| held.from) {
            self.yard.add(piece);
        }
    }

    pub(super) fn toggle_yard_mode(&mut self) {
        self.reselect = false;
        if self.yard_held.is_some() || self.site_held.is_some() {
            self.cancel_yard();
            self.yard_mode = false;
            self.message = "";
            return;
        }
        if self.yard_mode {
            self.cancel_yard();
            self.yard_mode = false;
            self.message = "";
        } else {
            self.halt();
            self.yard_mode = true;
            self.message =
                "Arrange the farm: tap a piece or a building to move it. L when you are done.";
        }
    }

    fn rotate_yard(&mut self, sixths: u8) {
        if let Some(held) = &mut self.yard_held {
            held.turn = (held.turn + sixths) % 4;
        }
    }

    pub(super) fn remove_yard(&mut self) {
        // Only a piece that already stood on the grounds has been paid for.
        if let Some(piece) = self.yard_held.take().and_then(|held| held.from) {
            self.refund(piece.item.price());
        }
        self.message = "Put away.";
    }

    pub(super) fn refund(&mut self, coins: u32) {
        self.market.coins = self.market.coins.saturating_add(coins);
    }

    /// Takes a piece off the grounds for good and gives back what it cost.
    pub(super) fn scrap(&mut self, piece: Piece) {
        self.yard.remove(piece);
        self.refund(piece.item.price());
    }

    /// Whether what is in hand could go down at `aim` with the farmer at `farmer`.
    fn yard_can_set(&self, aim: (IVec2, u8), farmer: Vec2) -> Option<bool> {
        let piece = self.yard_held?.piece(aim);
        Some(self.yard.fits(piece, &self.sites, farmer) && self.clear_of_walls(piece))
    }

    fn yard_set_down(&mut self, aim: (IVec2, u8), farmer: Vec2) {
        let Some(held) = self.yard_held else {
            return;
        };
        if self.yard_can_set(aim, farmer) == Some(true) {
            // Moving a piece is free; one fresh from the work table is paid for here.
            let price = if held.from.is_none() {
                held.item.price()
            } else {
                0
            };
            let Some(coins) = self.market.coins.checked_sub(price) else {
                self.message = "Sell produce to earn more coins.";
                return;
            };
            self.market.coins = coins;
            self.remember();
            self.yard.add(held.piece(aim));
            self.yard_held = None;
            self.message = if held.item.tier_tab() == Some("solar") {
                self.solar_status()
            } else {
                ""
            };
            self.resume_select();
        } else {
            self.message = "It does not fit there.";
        }
    }

    pub(super) fn yard_pick_up(&mut self, piece: Piece, tapped: bool) {
        self.yard.remove(piece);
        self.yard_held = Some(Held {
            item: piece.item,
            turn: piece.turn,
            from: Some(piece),
            aim: tapped.then_some((piece.cell(), piece.turn)),
        });
        self.message = "";
    }

    fn yard_point_at(&mut self, ray: Ray3d, tapped: bool, farmer: Vec2) {
        if let Some((site, _)) = self.site_held {
            let Some(at) = ground_point(ray).map(|at| self.sites.snap(site, at)) else {
                return;
            };
            if tapped {
                self.site_held = Some((site, Some(at)));
            } else {
                self.set_site_down(at, farmer);
            }
        } else if let Some(held) = self.yard_held {
            let Some(cell) = ground_cell(ray) else {
                return;
            };
            let aim = (cell, held.turn);
            if tapped {
                self.yard_held = Some(Held {
                    aim: Some(aim),
                    ..held
                });
            } else {
                self.yard_set_down(aim, farmer);
            }
        } else if self.yard_mode
            && let Some(piece) = self.yard.under(ray)
        {
            self.yard_pick_up(piece, tapped);
        } else if self.yard_mode
            && let Some(site) = self.site_under(ray)
        {
            self.pick_up_site(site, tapped);
        }
    }

    /// Whether a tapped spot is waiting for the Place button.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn yard_aimed(&self) -> bool {
        self.yard_held.is_some_and(|held| held.aim.is_some())
            || self.site_held.is_some_and(|(_, aim)| aim.is_some())
    }

    /// Everything that can be done with the farm grounds.
    pub(super) fn yard_input(
        &mut self,
        command: Option<Command>,
        pointed: Option<(Ray3d, bool)>,
        farmer: &mut Transform,
        player: &mut Player,
    ) {
        let at = horizontal(farmer.translation);
        match command {
            Some(Command::Forage) => {
                if self.pass_door(farmer) {
                    player.stop();
                }
                return;
            }
            Some(Command::Decorate) => self.toggle_yard_mode(),
            Some(Command::Rotate) => self.rotate_yard(1),
            Some(Command::RotateBack) => self.rotate_yard(5),
            Some(Command::Undo) => self.undo(),
            Some(Command::PutAway) | Some(Command::Cancel)
                if self.yard_held.is_some() || self.site_held.is_some() =>
            {
                self.cancel_yard();
                self.resume_select();
            }
            Some(Command::Cancel) => {
                self.yard_mode = false;
                self.reselect = false;
                self.message = "";
            }
            Some(Command::Remove) if self.site_held.is_none() => {
                if self.yard_held.is_some_and(|held| held.from.is_some()) {
                    self.remember();
                }
                self.remove_yard();
                self.resume_select();
            }
            Some(Command::SetDown) => {
                if let Some(aim) = self.yard_held.and_then(|held| held.aim) {
                    self.yard_set_down(aim, at);
                } else if let Some(aim) = self.site_held.and_then(|(_, aim)| aim) {
                    self.set_site_down(aim, at);
                }
            }
            _ => (),
        }
        if let Some((ray, tapped)) = pointed {
            self.yard_point_at(ray, tapped, at);
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl Farm {
    /// Keeps the arrangement bar told what is in hand.
    pub(super) fn yard_web(&self, doc: &web_sys::Document) {
        if let Some(panel) = doc.get_element_by_id("farm-arrange") {
            let building = self.site_held.map(|(site, _)| site.name());
            let carrying = building
                .or_else(|| self.carrying_yard().map(|item| item.entry().name))
                .unwrap_or_default();
            if panel.get_attribute("data-carrying").as_deref() != Some(carrying) {
                let _ = panel.set_attribute("data-carrying", carrying);
            }
        }
        if let Some(label) = doc.get_element_by_id("farm-arrange-label") {
            let building = self.site_held.map(|(site, _)| site.name());
            let text = building
                .or_else(|| self.carrying_yard().map(|item| item.entry().name))
                .unwrap_or("Tap a decoration or building to move it");
            if label.text_content().as_deref() != Some(text) {
                label.set_text_content(Some(text));
            }
        }
        if let Some(actions) = doc.get_element_by_id("farm-arrange-actions") {
            let _ = if self.carrying_yard().is_some() || self.site_held.is_some() {
                actions.remove_attribute("hidden")
            } else {
                actions.set_attribute("hidden", "")
            };
        }
        // A building neither turns nor goes into storage.
        for action in ["rotate", "rotate-back", "remove"] {
            let selector = format!("#farm-arrange [data-action={action}]");
            if let Ok(Some(button)) = doc.query_selector(&selector) {
                let _ = if self.site_held.is_some() {
                    button.set_attribute("hidden", "")
                } else {
                    button.remove_attribute("hidden")
                };
            }
        }
        let Ok(place) = doc.query_selector("#farm-arrange [data-action=yard-place]") else {
            return;
        };
        let Some(place) = place else {
            return;
        };
        let _ = if self.yard_aimed() {
            place.remove_attribute("hidden")
        } else {
            place.set_attribute("hidden", "")
        };
    }
}

/// The grid square a ray comes down on.
fn ground_cell(ray: Ray3d) -> Option<IVec2> {
    ground_point(ray).map(cell_of)
}

fn ground_point(ray: Ray3d) -> Option<Vec2> {
    let far = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))?;
    Some(horizontal(ray.get_point(far)))
}

/// A decoration model standing on the farm, with the piece and fence rails it shows.
#[derive(Component)]
pub(crate) struct YardProp(pub(super) Piece, u16);

impl YardProp {
    pub(super) fn is(&self, key: &str) -> bool {
        self.0.item.entry().key == key
    }
}

/// A light carried by a decoration, kept with its model.
#[derive(Component)]
pub(crate) struct YardLight(pub(super) Piece);

/// The see-where-it-goes copy of the piece in hand (`None`), or one of the hexes under
/// it: whether it shows when the piece fits, and which of them it marks.
#[derive(Component, Clone, Copy)]
pub(crate) struct Ghost(Option<(bool, u8)>);

/// A piece's model. A fence gets a run for every direction and shows those in `arms`.
pub(super) fn model(
    commands: &mut Commands,
    assets: &AssetServer,
    item: Item,
    transform: Transform,
    arms: u16,
) -> Entity {
    if item.is_lamp() {
        return commands
            .spawn((crate::world::StreetLamp, transform, Visibility::Inherited))
            .id();
    }
    if item.is_building() {
        let building = visual::scene(commands, assets, item.path(), transform, None);
        commands.entity(building).insert(crate::weld::Weld);
        let name = item.entry().key;
        super::attach_chimneys(commands, building, name);
        return building;
    }
    if !item.joins() {
        let scene = visual::scene(commands, assets, item.path(), transform, None);
        if ["fire-pit", "winter-fire"].contains(&item.entry().key) {
            commands.entity(scene).insert(crate::world::FirePit);
        }
        return scene;
    }
    let root = commands.spawn((transform, Visibility::Inherited)).id();
    for direction in 0..8u8 {
        let turn = -grid::run(direction.into()).to_angle();
        // The leaps between sides are longer, and have their own model.
        let path = if direction.is_multiple_of(2) {
            item.path()
        } else {
            item.span_path()
        };
        let turn = Transform::from_rotation(Quat::from_rotation_y(turn));
        let arm = visual::scene(commands, assets, path, turn, Some(root));
        commands
            .entity(arm)
            .insert((Arm(direction), arm_shown(arms, direction)));
        if crate::quality::low() {
            commands.entity(arm).insert(crate::weld::Weld);
        }
    }
    root
}

#[derive(Default)]
pub(crate) struct Shown {
    yard: Option<Yard>,
    roads: Vec<super::road::Road>,
    held: Option<(Item, u8)>,
}

// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
impl Farm {
    /// Where the koi ponds lie.
    pub(crate) fn yard_ponds(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.yard
            .pieces()
            .filter(|piece| piece.item.entry().key == "koi-pond")
            .map(Piece::centre)
    }

    pub(crate) fn light_poles(&self) -> impl Iterator<Item = Pole> + '_ {
        self.yard.poles()
    }
}

pub(crate) fn show(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    farm: Res<Farm>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<YardCamera>>,
    players: Query<&Transform, (With<Player>, Without<Ghost>)>,
    props: Query<(Entity, &YardProp)>,
    lights: Query<(Entity, &YardLight)>,
    mut ghosts: Query<(Entity, &Ghost, &mut Transform, &mut Visibility)>,
    mut arms: Query<(&ChildOf, &Arm, &mut Visibility), Without<Ghost>>,
    mut shown: Local<Shown>,
    embers: Option<Res<crate::world::Embers>>,
) {
    // Pieces stand on the shaped land, which a loaded farm may not have shown yet.
    crate::world::sculpt::show(farm.sculpt());
    let roads = farm.painted().roads();
    const GATE: u16 = 1 << 8;
    if shown.yard.as_ref() != Some(&farm.yard) || shown.roads != roads {
        roads.clone_into(&mut shown.roads);
        let loading = shown.yard.is_none();
        shown.yard = Some(farm.yard.clone());
        // Only what changed is rebuilt, so placing a piece never blinks the rest.
        let mut wanted: Vec<(Piece, u16)> = farm
            .yard
            .pieces()
            .map(|piece| {
                let reach = if let Some(turn) = farm.yard.gate_turn(piece, roads) {
                    GATE | u16::from(turn)
                } else if piece.item.joins() {
                    farm.yard
                        .fence_arms(piece.item, piece.cell(), piece.turn, &[])
                } else {
                    0
                };
                (piece, reach)
            })
            .collect();
        let mut gone = Vec::new();
        for (entity, &YardProp(piece, reach)) in &props {
            match wanted.iter().position(|want| *want == (piece, reach)) {
                Some(index) => {
                    wanted.swap_remove(index);
                }
                None => {
                    commands.entity(entity).despawn();
                    gone.push(piece);
                }
            }
        }
        for (entity, &YardLight(piece)) in &lights {
            if gone.contains(&piece) {
                commands.entity(entity).despawn();
            }
        }
        // A fence whose rails changed, or a sign rewritten, was not newly put up.
        let new = |piece: Piece| {
            !gone.iter().any(|old: &Piece| {
                (old.item, old.cell(), old.turn) == (piece.item, piece.cell(), piece.turn)
            })
        };
        let farmer = players
            .single()
            .map_or(Vec2::ZERO, |player| horizontal(player.translation));
        let mut rising: Vec<Piece> = wanted
            .iter()
            .map(|(piece, _)| *piece)
            .filter(|piece| !loading && new(*piece))
            .collect();
        if rising.len() > assembly::CROWD {
            rising.clear();
        }
        // A run goes up outward from the farmer.
        rising.sort_by(|a, b| {
            a.centre()
                .distance_squared(farmer)
                .total_cmp(&b.centre().distance_squared(farmer))
        });
        for (piece, reach) in wanted {
            let mut transform = piece.transform();
            let item = if reach & GATE != 0 {
                transform.rotate_y(f32::from(reach & 1) * std::f32::consts::FRAC_PI_2);
                Item::named("picket-gate").expect("picket gate in catalogue")
            } else {
                piece.item
            };
            let entity = model(&mut commands, &assets, item, transform, reach);
            commands.entity(entity).insert(YardProp(piece, reach));
            if let Some(order) = rising.iter().position(|other| *other == piece) {
                let under = piece
                    .cells()
                    .map(|cell| {
                        let at = middle(cell);
                        Vec3::new(at.x, crate::world::relief::footing(at) + 0.09, at.y)
                    })
                    .collect();
                commands.entity(entity).insert((
                    assembly::Assembling::new(order, under, false),
                    Visibility::Hidden,
                ));
            }
            super::signs::attach(
                &mut commands,
                entity,
                piece.item.entry().model,
                super::signs::Owner::Yard(piece),
            );
            if piece.item.is_tree() {
                let at = piece.centre();
                let foot = Vec3::new(at.x, crate::world::relief::lift(at.x, at.y), at.y);
                commands
                    .entity(entity)
                    .insert(crate::world::Sway::tree(foot, at.x * 1.7 + at.y));
            }
            // A light pole's lantern and halo come with its strings.
            if let Some((up, range)) = piece.item.entry().glow
                && piece.item.pole().is_none()
            {
                let centre = piece.centre();
                let lift = crate::world::relief::lift(centre.x, centre.y);
                let halo = HALOES
                    .iter()
                    .find(|(key, ..)| *key == piece.item.entry().key);
                if let Some(&(_, hangs, width)) = halo {
                    let at = piece.transform().transform_point(hangs);
                    commands.spawn((
                        YardLight(piece),
                        crate::world::lantern(),
                        Transform::from_translation(at),
                    ));
                    if let Some(embers) = &embers {
                        commands.spawn((
                            YardLight(piece),
                            crate::world::halo(&mut meshes, embers, at, width),
                        ));
                    }
                } else {
                    commands.spawn((
                        YardLight(piece),
                        PointLight {
                            color: Color::srgb(1.0, 0.78, 0.5),
                            intensity: range * 2600.0,
                            range,
                            ..default()
                        },
                        Transform::from_xyz(centre.x, up + lift, centre.y),
                    ));
                }
            }
        }
    }
    let held = farm.yard_held;
    if shown.held != held.map(|held| (held.item, held.turn)) {
        shown.held = held.map(|held| (held.item, held.turn));
        for (entity, ..) in &ghosts {
            commands.entity(entity).despawn();
        }
        let Some(held) = held else {
            return;
        };
        let entity = model(&mut commands, &assets, held.item, Transform::IDENTITY, 0);
        commands
            .entity(entity)
            .insert((Ghost(None), super::gather::Chosen, Visibility::Hidden))
            // A piece still in hand is not yet something to sit on.
            .remove::<crate::visual::Seat>();
        let cells = Piece::new(held.item, IVec2::ZERO, held.turn)
            .cells()
            .count();
        let size = grid::SIZE * 0.94;
        let mesh = meshes.add(Cuboid::new(size.x, 0.004, size.y));
        for ok in [true, false] {
            let color = if ok {
                Color::srgba(0.36, 0.9, 0.86, 0.4)
            } else {
                Color::srgba(0.86, 0.36, 0.26, 0.45)
            };
            let material = materials.add(StandardMaterial {
                base_color: color,
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                // Drawn over the grass and earth it lies on.
                depth_bias: 8.0,
                ..default()
            });
            for step in 0..cells {
                commands.spawn((
                    Ghost(Some((ok, step as u8))),
                    // Green or red is the point, so the grain leaves it alone.
                    super::Unpainted,
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::IDENTITY,
                    Visibility::Hidden,
                ));
            }
        }
        return;
    }
    let Some(held) = held else {
        return;
    };
    if farm.is_indoors() || farm.sailing || farm.is_diving() {
        for (_, _, _, mut visibility) in &mut ghosts {
            visibility.set_if_neq(Visibility::Hidden);
        }
        return;
    }
    let aim = held.aim.or_else(|| {
        let (camera, at) = cameras.single().ok()?;
        let ray = pointer::ray(windows.single().ok()?, camera, at, None)?;
        Some((ground_cell(ray)?, held.turn))
    });
    let fits = aim
        .zip(players.single().ok())
        .and_then(|(aim, farmer)| farm.yard_can_set(aim, horizontal(farmer.translation)));
    for (entity, ghost, mut transform, mut visibility) in &mut ghosts {
        let Some(aim) = aim.filter(|_| ghost.0.is_none_or(|(ok, _)| fits == Some(ok))) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let piece = held.piece(aim);
        transform.set_if_neq(match ghost.0 {
            None => piece.transform(),
            Some((_, step)) => {
                let cell = piece.cells().nth(step.into()).unwrap_or(piece.cell());
                let at = middle(cell);
                let y = crate::world::relief::footing(at) + 0.085;
                Transform::from_translation(Vec3::new(at.x, y, at.y))
            }
        });
        visibility.set_if_neq(Visibility::Inherited);
        if ghost.0.is_none() {
            commands
                .entity(entity)
                .insert_if_neq(assembly::Tint(fits != Some(false)));
        }
        if ghost.0.is_none() && held.item.joins() {
            let reach = farm
                .yard
                .fence_arms(piece.item, piece.cell(), piece.turn, &[piece.cell()]);
            for (parent, arm, mut shown) in &mut arms {
                if parent.parent() == entity {
                    shown.set_if_neq(arm_shown(reach, arm.0));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(key: &str) -> Item {
        Item::named(key).unwrap()
    }

    #[test]
    fn solar_battery_keeps_its_identity_when_moved() {
        let mut farm = Farm {
            yard: default(),
            ..default()
        };
        let item = item("bank-1");
        farm.yard.add(Piece::new(item, IVec2::new(-30, -30), 0));
        farm.advance_solar(0.0, 0.0, false);
        let original = farm.yard.pieces().next().unwrap();
        assert_ne!(original.power_id, 0);
        let moved = Held {
            item,
            turn: 1,
            from: Some(original),
            aim: None,
        }
        .piece((IVec2::new(-28, -30), 1));
        assert_eq!(moved.power_id, original.power_id);
    }

    #[test]
    fn player_planted_town_trees_can_be_moved_and_removed() {
        let mut farm = Farm::default();
        let pine = item("pine-tree");
        let piece = (29..54)
            .flat_map(|z| (-60..0).map(move |x| Vec2::new(x as f32, z as f32)))
            .map(|at| Piece::new(pine, cell_of(at), 0))
            .find(|piece| farm.yard.fits(*piece, &farm.sites, Vec2::new(0.0, -4.0)))
            .expect("a pine needs room on a town lawn");
        farm.carry_yard(pine);
        farm.yard_set_down((piece.cell(), 0), Vec2::new(0.0, -4.0));
        farm.yard = serde_json::from_str(&serde_json::to_string(&farm.yard).unwrap()).unwrap();
        assert!(farm.yard.on(piece.cell()).unwrap().movable);
        let saved: Piece = serde_json::from_str(&serde_json::to_string(&piece).unwrap()).unwrap();
        assert!(saved.movable);
        farm.yard_pick_up(saved, false);
        assert!(farm.yard_held.is_some());
        assert_eq!(farm.yard.on(piece.cell()), None);
        farm.remove_yard();
        assert!(farm.yard_held.is_none());
        let mut legacy = serde_json::to_value(piece).unwrap();
        legacy.as_object_mut().unwrap().remove("movable");
        let legacy: Piece = serde_json::from_value(legacy).unwrap();
        assert!(!legacy.movable);
    }

    /// The built-in town, and the same after `edit`.
    fn edited(edit: impl Fn(&mut Layout)) -> (Layout, Layout) {
        let was = crate::world::town::built_in().clone();
        let mut now = was.clone();
        edit(&mut now);
        (was, now)
    }

    fn town_of(yard: &Yard) -> Vec<String> {
        let mut town: Vec<_> = yard
            .pieces()
            .filter(|p| p.item.is_tree() || p.item.of_town())
            .map(|p| format!("{p:?}"))
            .collect();
        town.sort();
        town
    }

    #[test]
    fn a_farm_under_way_ends_up_with_the_edited_town_and_back_again() {
        let (was, now) = edited(|town| {
            town.lanterns.push((7.0, 0.25));
            town.lanterns.remove(3);
            town.lanterns[0].0 += 1.5;
            town.buildings[0].at = (9.5, 3.5);
            town.buildings.remove(5);
            town.trees.push((-1.0, 5.0, 1.0, 0.0, 0));
            town.trees.remove(8);
        });
        let mut yard = Yard::planted();
        let others = yard
            .pieces()
            .filter(|p| !p.item.is_tree() && !p.item.of_town());
        let others: Vec<_> = others.collect();
        assert!(yard.follow_town(&was, &now, |_| false));
        assert_eq!(town_of(&yard), town_of(&Yard::planted_in(&now)));
        for piece in others {
            assert!(yard.pieces().any(|p| p == piece), "{piece:?}");
        }
        // Doing it twice changes nothing, as when the page closes before the first save.
        let once = yard.clone();
        assert!(yard.follow_town(&was, &now, |_| false));
        assert_eq!(yard, once);
        assert!(yard.follow_town(&now, &was, |_| false));
        assert_eq!(town_of(&yard), town_of(&Yard::planted()));
    }

    #[test]
    fn town_edits_leave_what_the_player_put_there() {
        let (was, now) = edited(|town| {
            town.lanterns.push((7.0, 0.25));
            town.buildings[0].at = (9.5, 3.5);
        });
        let mut yard = Yard::planted();
        let lone = Piece::new(item("berry-bush"), cell_of(Vec2::new(7.0, 0.25)), 0);
        let bush = Piece::new(item("berry-bush"), cell_of(Vec2::new(9.5, 3.5)), 0);
        yard.add(lone);
        yard.add(bush);
        let before = yard.clone();
        assert!(!yard.follow_town(&was, &now, |_| false));
        // Neither fits, so the cabin is still where it was.
        let sorted = |yard: &Yard| {
            let mut all: Vec<_> = yard.pieces().map(|p| format!("{p:?}")).collect();
            all.sort();
            all
        };
        assert_eq!(sorted(&yard), sorted(&before));
        // Nor does either on ground a house or a bed takes.
        let mut yard = Yard::planted();
        let before = yard.clone();
        assert!(!yard.follow_town(&was, &now, |_| true));
        assert_eq!(sorted(&yard), sorted(&before));
    }

    #[test]
    fn what_the_player_took_down_or_moved_is_not_brought_back() {
        let mut yard = Yard::planted();
        let lot = &crate::world::town::built_in().buildings[0];
        let cabin = Piece::settled(item(&lot.model), lot.at.into());
        let lamp = yard.pieces().find(|p| p.item.is_lamp()).unwrap();
        yard.remove(lamp);
        yard.remove(cabin);
        let moved = Piece::new(cabin.item, cell_of(Vec2::new(9.5, 3.5)), 1);
        yard.add(moved);
        // An edit to something else leaves both alone.
        let (was, now) = edited(|town| town.lanterns.push((7.0, 0.25)));
        let lamps = |yard: &Yard| yard.pieces().filter(|p| p.item.is_lamp()).count();
        let count = lamps(&yard);
        assert!(yard.follow_town(&was, &now, |_| false));
        assert_eq!(lamps(&yard), count + 1);
        assert!(!yard.pieces().any(|p| p == lamp || p == cabin));
        assert!(yard.pieces().any(|p| p == moved));
        // Moving that cabin in the editor takes the one there is, not a second.
        let mut next = now.clone();
        next.buildings[0].at = (-2.0, 24.0);
        yard.follow_town(&now, &next, |_| false);
        let cabins = yard.pieces().filter(|p| p.item == cabin.item).count();
        assert_eq!(
            cabins,
            was.buildings
                .iter()
                .filter(|b| b.model == lot.model)
                .count()
        );
    }

    #[test]
    fn a_moved_building_keeps_its_sign_and_cut_trees_stay_down() {
        let mut yard = Yard::planted();
        let (was, now) = edited(|town| town.buildings[0].at = (9.5, 3.5));
        let lot = &was.buildings[0];
        let cabin = Piece::settled(item(&lot.model), lot.at.into());
        let caption = super::super::signs::Caption::try_from("Nook".to_owned()).ok();
        assert!(caption.is_some());
        yard.rename(cabin, caption);
        yard.0.retain(|piece| !piece.item.is_tree());
        yard.follow_town(&was, &now, |_| false);
        let at = Piece::settled(cabin.item, Vec2::new(9.5, 3.5));
        assert!(
            yard.pieces()
                .any(|p| p.stands_as(at) && p.caption == caption)
        );
        assert!(!yard.pieces().any(|p| p.item.is_tree()));
    }

    #[test]
    fn new_towns_include_oak_and_pine_alongside_the_orchard() {
        let yard = Yard::planted();
        for key in ["oak-tree", "pine-tree", "apple-tree", "pear-tree"] {
            assert!(yard.pieces().any(|piece| piece.item == item(key)), "{key}");
        }
    }

    #[test]
    fn town_lawns_take_long_hedges_but_streets_and_buildings_stay_clear() {
        let mut farm = Farm::default();
        let long = item("hedge-1x5");
        let placed = (26..52)
            .flat_map(|z| (-60..0).map(move |x| Vec2::new(x as f32, z as f32)))
            .filter(|at| at.y > 30.0)
            .map(|at| Piece::new(long, cell_of(at), 0))
            .find(|piece| farm.yard.fits(*piece, &farm.sites, Vec2::new(0.0, -4.0)))
            .expect("town needs room for a five-cell hedge");
        assert_eq!(placed.cells().count(), 5);
        farm.carry_yard(long);
        farm.yard_set_down((placed.cell(), placed.turn), Vec2::new(0.0, -4.0));
        assert!(farm.yard_held.is_none());
        for cell in placed.cells() {
            assert_eq!(farm.yard.on(cell), Some(placed));
        }
        assert!(!buildable(crate::world::town::fountain()));
        for building in crate::world::town::buildings() {
            let cell = cell_of(building.at);
            assert!(
                farm.yard
                    .on(cell)
                    .is_some_and(|piece| piece.item.is_building())
            );
        }
    }

    /// Anything of the town taken down can be put back somewhere by it, and a saved farm
    /// keeps every piece where it stood.
    #[test]
    fn town_buildings_and_lamps_can_be_taken_down_and_put_back() {
        let farm = Farm::default();
        let away = Vec2::new(0.0, -4.0);
        let town: Vec<_> = farm.yard.pieces().filter(|p| p.item.of_town()).collect();
        assert_eq!(
            town.len(),
            crate::world::town::buildings().len() + crate::world::town::lanterns().len()
        );
        let stuck: Vec<_> = town
            .iter()
            .filter(|&&piece| {
                let mut yard = farm.yard.clone();
                yard.remove(piece);
                !(0..6).any(|ring| {
                    (0..12).any(|step| {
                        let turn = step as f32 * std::f32::consts::TAU / 12.0;
                        let at = piece.centre() + Vec2::from_angle(turn) * ring as f32;
                        let moved = Piece::new(piece.item, cell_of(at), 0);
                        yard.fits(moved, &farm.sites, away)
                    })
                })
            })
            .map(|piece| (piece.item.entry().key, piece.centre()))
            .collect();
        assert!(stuck.is_empty(), "{stuck:?}");
        let saved = serde_json::to_string(&farm.kept_yard()).unwrap();
        assert_eq!(serde_json::from_str::<Yard>(&saved).unwrap(), farm.yard);
    }

    #[test]
    fn hedges_cover_their_whole_length_in_every_rotation_and_keep_their_saved_keys() {
        for length in [1, 2, 3, 5] {
            let key = format!("hedge-1x{length}");
            let item = item(&key);
            for turn in 0..4 {
                let piece = Piece::new(item, IVec2::new(-12, -20), turn);
                let cells: Vec<_> = piece.cells().collect();
                assert_eq!(cells.len(), length);
                for pair in cells.windows(2) {
                    let off = middle(pair[0]) - middle(pair[1]);
                    assert!(grid::reach(off) < grid::WIDTH + 1e-4);
                }
                let decoded: Piece =
                    serde_json::from_str(&serde_json::to_string(&piece).unwrap()).unwrap();
                assert_eq!(decoded, piece);
                assert!(serde_json::to_string(&piece).unwrap().contains(&key));
                let mut yard = Yard::default();
                yard.add(piece);
                for cell in cells {
                    assert!(yard.occupied(std::iter::once(cell)));
                }
            }
        }
    }

    #[test]
    fn every_fence_style_has_both_runs_and_each_piece_its_tab() {
        for (key, span) in JOINERS {
            assert!(item(key).joins() && item(key).of_fences(), "{key}");
            let path = format!("assets/farm/yard/{span}.glb");
            assert!(std::path::Path::new(&path).exists(), "{path}");
        }
        for key in [
            "picket-gate",
            "wreath-gate",
            "torii-gate",
            "garden-arch",
            "garden-door",
        ] {
            assert!(item(key).of_fences(), "{key}");
        }
        for key in THEMED {
            assert!(item(key).themed() && !item(key).of_fences(), "{key}");
        }
    }

    #[test]
    fn hedges_turn_square_corners_and_leave_fences_alone() {
        let hedge = item(HEDGE);
        assert!(hedge.joins() && !hedge.retired() && item("hedge-1x3").retired());
        let corner = IVec2::new(-12, -20);
        // East along the row, then north by two rows.
        let mut yard = Yard::default();
        for cell in [corner, grid::beside(corner, 0), grid::toward(corner, 3)] {
            yard.add(Piece::new(hedge, cell, 0));
        }
        yard.add(Piece::new(item(FENCE), grid::beside(corner, 3), 0));
        assert_eq!(yard.fence_arms(hedge, corner, 0, &[]), 1 | 1 << 3);
    }

    #[test]
    fn every_outdoor_piece_has_a_model_and_its_own_key() {
        for index in 0..CATALOG.len() {
            let item = Item::at(index).unwrap();
            assert_eq!(Item::named(item.entry().key), Some(item));
            let path = item.path();
            assert!(
                item.is_lamp()
                    || std::path::Path::new("assets")
                        .join(path.trim_end_matches("#Scene0"))
                        .is_file(),
                "{path}"
            );
            assert!(matches!(item.entry().w, 1..=5));
            assert!(item.entry().d <= 2 || item.entry().w == item.entry().d);
        }
    }

    #[test]
    fn boxwood_catalogue_survives_saves_and_keeps_the_arch_open() {
        for key in ["1x1", "1x2", "1x3", "1x4", "wall", "trellis", "arch"] {
            let key = format!("hedge-module-{key}");
            let item = Item::named(&key).unwrap();
            assert!(item.of_fences() && !item.retired());
            let saved = serde_json::to_string(&item).unwrap();
            assert_eq!(serde_json::from_str::<Item>(&saved).unwrap(), item);
            for turn in 0..4 {
                let piece = Piece::new(item, IVec2::ZERO, turn);
                let blocks: Vec<_> = Yard::girths(piece).collect();
                assert!(!blocks.is_empty());
                if key.ends_with("-arch") {
                    assert_eq!(blocks.len(), 2);
                    assert!(
                        blocks
                            .iter()
                            .all(|(at, radius)| at.distance(piece.centre()) - radius >= 0.99)
                    );
                }
            }
        }
    }

    #[test]
    fn an_arch_is_walked_through_between_its_posts() {
        let arch = Piece::new(Item::named("stone-arch").unwrap(), IVec2::ZERO, 0);
        let posts: Vec<_> = Yard::girths(arch).collect();
        assert_eq!(posts.len(), 2);
        let middle = arch.centre();
        assert!(
            posts
                .iter()
                .all(|(at, radius)| at.distance(middle) - radius > 0.5)
        );
    }

    #[test]
    fn the_lawn_around_the_farmhouse_takes_decorations() {
        assert!(buildable(Vec2::new(-9.5, -11.5)));
        assert!(buildable(Vec2::new(2.5, -10.5)));
        // The garden, the paths and the buildings do not.
        assert!(!buildable(Vec2::new(0.0, 8.0)));
        assert!(!buildable(Vec2::new(-0.7, -7.6)));
        assert!(!buildable(house_at()));
        assert!(near_site(stand_at() + Vec2::X * 0.4));
    }

    #[test]
    fn a_piece_goes_down_once_turns_and_blocks_the_way() {
        let mut farm = Farm::default();
        farm.yard = Yard::default();
        let lawn = Vec2::new(-6.3, 1.45);
        let cell = cell_of(lawn);
        farm.yard_held = Some(Held {
            item: item("garden-bench"),
            turn: 0,
            from: None,
            aim: None,
        });
        assert_eq!(
            farm.yard_can_set((cell, 0), Vec2::new(4.0, 4.0)),
            Some(true)
        );
        farm.yard_set_down((cell, 0), Vec2::new(4.0, 4.0));
        assert!(farm.yard_held.is_none());
        assert_eq!(farm.yard.pieces().count(), 1);
        assert!(farm.yard.occupied(std::iter::once(cell)));
        assert!(farm.yard.blocks(middle(cell)));
        assert!(!farm.walkable(middle(cell)));
        let saved = serde_json::to_string(&farm.kept_yard()).unwrap();
        assert_eq!(serde_json::from_str::<Yard>(&saved).unwrap(), farm.yard);
    }

    #[test]
    fn sign_caption_moves_with_the_piece() {
        let item = item("sign-board");
        let mut original = Piece::new(item, IVec2::ZERO, 0);
        original.caption = Some("Orchard".to_string().try_into().unwrap());
        let held = Held {
            item,
            turn: 1,
            from: Some(original),
            aim: None,
        };
        let moved = held.piece((IVec2::ONE, 1));
        assert_eq!(moved.caption, original.caption);
        assert_eq!(Piece::new(item, IVec2::ZERO, 0).caption, None);
    }

    #[test]
    fn a_moved_piece_returns_or_is_put_away() {
        let mut farm = Farm::default();
        farm.yard = Yard::default();
        let cell = cell_of(Vec2::new(-1.5, -11.5));
        farm.yard.add(Piece::new(item("lamp-post"), cell, 0));
        farm.yard_mode = true;
        let ray = Ray3d::new(
            Vec3::new(middle(cell).x + 3.0, 8.0, middle(cell).y + 4.0),
            Dir3::new(-Vec3::new(3.0, 8.0, 4.0)).unwrap(),
        );
        let piece = farm.yard.under(ray).unwrap();
        farm.yard_pick_up(piece, false);
        assert_eq!(farm.yard.pieces().count(), 0);
        farm.cancel_yard();
        assert_eq!(farm.yard.pieces().count(), 1);
        let piece = farm.yard.pieces().next().unwrap();
        farm.yard_pick_up(piece, false);
        farm.remove_yard();
        assert_eq!(farm.yard.pieces().count(), 0);
    }

    #[test]
    fn a_piece_cannot_stand_on_the_farmer() {
        let mut farm = Farm::default();
        let at = Vec2::new(-6.3, 1.45);
        farm.yard_held = Some(Held {
            item: item("picnic-table"),
            turn: 0,
            from: None,
            aim: None,
        });
        assert_eq!(farm.yard_can_set((cell_of(at), 0), at), Some(false));
        assert_eq!(
            farm.yard_can_set((cell_of(at), 0), Vec2::new(4.0, 4.0)),
            Some(true)
        );
    }

    #[test]
    fn arrangement_toggles_and_lets_go_of_a_piece() {
        let mut farm = Farm::default();
        farm.toggle_yard_mode();
        assert!(farm.arranging_yard());
        farm.carry_yard(item("birdbath"));
        assert!(farm.arranging_yard());
        farm.toggle_yard_mode();
        assert!(!farm.arranging_yard());
    }

    #[test]
    fn a_loaded_yard_moves_crowded_pieces_and_drops_impossible_turns() {
        let bird = item("birdbath");
        let pieces = vec![
            Stored::Hex(Piece::new(bird, IVec2::new(1, 1), 0)),
            Stored::Hex(Piece::new(bird, IVec2::new(1, 1), 0)),
            Stored::Hex(Piece::new(bird, IVec2::new(2, 2), 8)),
        ];
        // The impossible turn is dropped; the duplicate moves over.
        let mut yard = Yard::try_from(pieces).unwrap();
        yard.regrid(false);
        let cells: Vec<_> = yard.pieces().flat_map(Piece::cells).collect();
        assert_eq!(yard.pieces().count(), 2);
        assert_ne!(cells[0], cells[1]);
    }

    #[test]
    fn a_hex_save_turns_by_quarters_and_closes_its_upright_fences() {
        let (fence, bench) = (item(FENCE), item("garden-bench"));
        let start = IVec2::new(-12, -20);
        let mut yard = Yard::try_from(vec![
            Stored::Hex(Piece::new(fence, start, 0)),
            Stored::Hex(Piece::new(fence, start + IVec2::new(0, 2), 0)),
            Stored::Hex(Piece::new(bench, IVec2::new(-6, -20), 5)),
        ])
        .unwrap();
        yard.regrid(true);
        assert!(yard.fence_on(fence, start + IVec2::Y));
        assert_eq!(yard.pieces().count(), 4);
        assert_eq!(yard.pieces().find(|p| p.item == bench).unwrap().turn, 3);
    }

    #[test]
    fn four_turns_bring_a_piece_home_and_footprints_touch() {
        for key in ["birdbath", "garden-bench", "picnic-table", "wheelbarrow"] {
            for turn in 0..4 {
                let piece = Piece::new(item(key), IVec2::new(-12, -20), turn);
                let cells: Vec<_> = piece.cells().collect();
                for pair in cells.windows(2) {
                    let gap = middle(pair[0]).distance(middle(pair[1]));
                    let off = middle(pair[0]) - middle(pair[1]);
                    assert!(grid::reach(off) < grid::WIDTH + 1e-4 && gap > 0.0);
                }
            }
        }
        let mut farm = Farm::default();
        farm.carry_yard(item("garden-bench"));
        for _ in 0..4 {
            farm.rotate_yard(1);
        }
        assert_eq!(farm.carried_yard_turn(), Some(0));
    }

    #[test]
    fn road_crossing_opens_a_picket_run_only_across_it() {
        use crate::farm::{Tile, road};
        let mut yard = Yard::default();
        let cell = IVec2::new(-12, -20);
        let centre = middle(cell);
        for dx in -1..=1 {
            yard.add(Piece::new(item(FENCE), cell + IVec2::X * dx, 0));
        }
        let path = |d| road::Road {
            from: road::stored(centre - d),
            to: road::stored(centre + d),
            sweep: 0,
            tile: Tile::Brick,
        };
        assert!(yard.blocks_with_roads(centre, &[path(Vec2::X)]));
        assert!(!yard.blocks_with_roads(centre, &[path(Vec2::Y)]));
        assert!(yard.blocks(centre));
    }

    #[test]
    fn fences_reach_for_each_other() {
        let mut farm = Farm::default();
        let start = IVec2::new(-12, -20);
        let fence = item(FENCE);
        farm.yard.add(Piece::new(fence, start, 0));
        assert_eq!(farm.yard.fence_arms(fence, start, 0, &[]), 1 | 1 << 4);
        let north = start + IVec2::new(0, 1);
        farm.yard.add(Piece::new(fence, north, 0));
        assert_eq!(farm.yard.fence_arms(fence, start, 0, &[]), 1 << 2 | 1 << 6);
        // The leapt ground is closed too.
        assert!(farm.yard.blocks((middle(start) + middle(north)) / 2.0));
    }

    #[test]
    fn a_square_yard_moves_onto_the_hexes_without_losing_pieces() {
        // A bench beside a fence run and a table, packed as tightly as squares allow.
        let saved = r#"[
            {"item":"picket-fence","x":-10,"z":-12,"turn":0},
            {"item":"garden-bench","x":-10,"z":-11,"turn":0},
            {"item":"picnic-table","x":-8,"z":-12,"turn":1},
            {"item":"lamp-post","x":-9,"z":-13,"turn":3}
        ]"#;
        let yard: Yard = serde_json::from_str(saved).unwrap();
        // The long fence becomes two.
        assert_eq!(yard.pieces().count(), 5);
        let mut cells: Vec<_> = yard.pieces().flat_map(Piece::cells).collect();
        let count = cells.len();
        cells.sort_by_key(|cell| (cell.x, cell.y));
        cells.dedup();
        assert_eq!(cells.len(), count);
        let again = serde_json::to_string(&yard).unwrap();
        assert_eq!(serde_json::from_str::<Yard>(&again).unwrap(), yard);
    }

    #[test]
    fn the_town_gate_stands_across_the_port_and_a_post_picks_it_up() {
        let mut farm = Farm::default();
        let gate = farm
            .yard
            .pieces()
            .find(|piece| piece.item.entry().key == "town-gate")
            .expect("the gate is seated");
        let [near, far] = gate.posts().collect::<Vec<_>>().try_into().unwrap();
        assert!(
            (near.x - far.x).abs() < 0.1,
            "it spans the boardwalk's mouth"
        );
        assert!(near.distance(far) > 2.5);
        let ray = Ray3d::new(Vec3::new(near.x + 3.0, 1.0, near.y), Dir3::NEG_X);
        assert_eq!(farm.yard.under(ray), Some(gate));
        farm.yard_pick_up(gate, false);
        assert!(farm.yard_held.is_some());
    }

    #[test]
    fn town_trees_start_clear_of_buildings_and_can_be_picked_up() {
        let mut farm = Farm::default();
        assert!(farm.yard.trees_clear(&farm.sites));
        let tree = farm.yard.pieces().find(|p| p.town_tree()).unwrap();
        farm.yard_pick_up(tree, false);
        assert_eq!(
            farm.yard.on(tree.cell()),
            None,
            "town trees can be picked up"
        );
        assert!(farm.yard_held.is_some());
    }

    #[test]
    fn the_planted_trees_can_be_picked_up_moved_and_taken_down() {
        let mut farm = Farm::default();
        for (kind, (_, at)) in FRUIT_TREES.into_iter().enumerate() {
            assert!(
                buildable(at) && !near_site(at),
                "{at}: path {}, solid {}, site {}, field {}",
                crate::world::path_distance(at),
                solid::taken(at),
                near_site(at),
                super::super::in_field(at)
            );
            let planted = farm.yard.fruit_tree(kind).unwrap();
            // Nothing moved it off its spot, back in front of the house.
            assert_eq!(planted, middle(cell_of(at)));
            assert!(buildable(planted) && !near_site(planted));
            assert!(Yard::clear_for_tree(planted, &farm.sites));
        }
        assert_eq!(
            farm.yard.pieces().filter(|p| p.item.is_tree()).count(),
            crate::world::town::trees().len() + FRUIT_TREES.len()
        );
        // The house has its fence and bushes.
        for key in [FENCE, "bloom-bush", "berry-bush"] {
            assert!(
                farm.yard.pieces().any(|p| p.item.entry().key == key),
                "{key}"
            );
        }
        // No tree starts inside a building's ground.
        for piece in farm.yard.pieces().filter(|p| p.item.is_tree()) {
            assert!(crate::world::town::tree_clear(piece.centre()));
            assert!(!farm.walkable(piece.centre()));
            assert!(!farm.sites.covers_ground(piece.centre(), 0.0), "{piece:?}");
        }
        let trees = farm.yard.pieces().count();
        let at = farm.yard.fruit_tree(0).unwrap();
        let piece = farm.yard.on(cell_of(at)).unwrap();
        farm.yard_pick_up(piece, false);
        assert_eq!(farm.yard.fruit_tree(0), None);
        farm.remove_yard();
        assert_eq!(farm.yard.pieces().count(), trees - 1);
    }

    #[test]
    fn the_camp_is_set_out_without_one_piece_crowding_another() {
        let farm = Farm::default();
        let mut bare = farm.yard.clone();
        let camp: Vec<_> = bare.pieces().filter(|p| p.item.of_camp()).collect();
        assert_eq!(camp.len(), CAMP_SET.len());
        for piece in camp {
            bare.remove(piece);
            assert!(!bare.occupied(piece.cells()), "{}", piece.item.entry().key);
            // Where it was meant to go, not shuffled off to make room.
            assert!(
                CAMP_SET.iter().any(|&(key, x, z, _)| {
                    key == piece.item.entry().key
                        && piece.centre().distance(campfire_at() + Vec2::new(x, z)) < 0.02
                }),
                "{} moved",
                piece.item.entry().key
            );
            bare.add(piece);
        }
    }

    #[test]
    fn the_camp_south_lawn_is_clear_ground_for_a_house() {
        let farm = Farm::default();
        let plot = Vec2::new(-4.6, -1.7);
        assert!(crate::world::in_camp(plot));
        // No default tree or bush stands in the sweeping or on the house plot.
        assert!(
            farm.yard
                .pieces()
                .filter(|piece| !piece.item.of_camp())
                .all(|piece| !crate::world::camp_covers(piece.centre(), 0.0)),
            "a default piece crowds the camp"
        );
        // The plot is off the paths, outside the fire's no-build ring and ready to build on.
        assert!(buildable(plot));
        assert!(!near_site(plot));
        // It is camp ground, so a new tree may not be planted over the house plot.
        assert!(!Yard::clear_for_tree(plot, &farm.sites));
    }
}

#[cfg(test)]
mod port_move_tests {
    use super::*;

    #[test]
    fn a_gate_at_the_old_boardwalk_follows_the_port() {
        let item = Item::named("town-gate").unwrap();
        let old = cell_of(gate_at() - Vec2::X * super::super::shore::GAIN);
        let mut yard = Yard::default();
        yard.0.clear();
        yard.add(Piece::new(item, old, 3));
        yard.move_gate();
        let gate = yard.pieces().next().unwrap();
        assert_eq!(IVec2::new(gate.col, gate.row), cell_of(gate_at()));
    }
}
