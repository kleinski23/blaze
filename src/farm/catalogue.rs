//! Everything that can go in the farmhouse. Order is what the panel and keys walk through.
//!
//! The room uses square tiles, so every piece covers a whole number of them. A piece is
//! modelled about the middle of its footprint with its front toward +Z, which is what
//! `scripts/model-interior.py` builds and what `home::placed` turns into the room.

use Layer::{Divider, Pit, Rug, Stand, Top, Wall};

/// What a piece sits on; pieces share a cell only on different layers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Layer {
    /// Flat on the floor: furniture and feet go over it.
    Rug,
    /// Furniture standing on the floor.
    Stand,
    /// Small: on the floor, or up on a table or dresser.
    Top,
    /// Hung on a tall wall.
    Wall,
    /// A wall between two rooms, on the line between tiles. Turned not at all it is on the north
    /// edge of its tile, and turned once on the west one.
    Divider,
    /// A lower floor, with whatever stands in it.
    Pit,
}

pub(super) struct Entry {
    /// Saved by this, so it never changes.
    pub(super) key: &'static str,
    /// Where the model lives under `assets/farm`, without the extension.
    pub(super) model: &'static str,
    pub(super) name: &'static str,
    /// Index into [`TABS`].
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) tab: u8,
    pub(super) layer: Layer,
    pub(super) scale: f32,
    /// Floor tiles across, along the piece's own X axis.
    pub(super) w: u8,
    /// Floor tiles deep, along its own Z axis.
    pub(super) d: u8,
    /// How far up the wall its foot hangs.
    pub(super) lift: f32,
    /// Height of the top you can set something on, and how far back its middle sits.
    pub(super) surface: Option<(f32, f32)>,
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(super) const TABS: [&str; 14] = [
    "Floors",
    "Walls",
    "Furniture",
    "Storage",
    "Light",
    "Plants",
    "Greenhouse",
    "Retro",
    "Boho",
    "Scandinavian",
    "Kitchen",
    "Dining",
    "Varsity",
    "Rooms",
];
/// Floor finishes, then wall finishes: model name and label.
pub(super) const FINISHES: [[(&str, &str); 2]; 2] = [
    [("floor-planks", "Planks"), ("floor-tiles", "Stone tiles")],
    [("walls-plaster", "Plaster"), ("walls-sage", "Sage panels")],
];

#[rustfmt::skip]
#[allow(clippy::too_many_arguments)]
const fn e(key: &'static str, model: &'static str, name: &'static str, tab: u8, layer: Layer, scale: f32, w: u8, d: u8) -> Entry {
    Entry { key, model, name, tab, layer, scale, w, d, lift: 0.0, surface: None }
}

#[rustfmt::skip]
const fn rug(key: &'static str, model: &'static str, name: &'static str, scale: f32, w: u8, d: u8) -> Entry {
    e(key, model, name, 0, Rug, scale, w, d)
}

#[rustfmt::skip]
const fn stand(key: &'static str, model: &'static str, name: &'static str, tab: u8, scale: f32, w: u8, d: u8) -> Entry {
    e(key, model, name, tab, Stand, scale, w, d)
}

#[rustfmt::skip]
const fn top(key: &'static str, model: &'static str, name: &'static str, tab: u8, scale: f32) -> Entry {
    e(key, model, name, tab, Top, scale, 1, 1)
}

#[rustfmt::skip]
#[allow(clippy::too_many_arguments)]
const fn surface(key: &'static str, model: &'static str, name: &'static str, tab: u8, scale: f32, w: u8, d: u8, height: f32, back: f32) -> Entry {
    Entry { key, model, name, tab, layer: Stand, scale, w, d, lift: 0.0, surface: Some((height, back)) }
}

#[rustfmt::skip]
const fn hangs(key: &'static str, model: &'static str, name: &'static str, tab: u8, scale: f32, lift: f32) -> Entry {
    Entry { key, model, name, tab, layer: Wall, scale, w: 1, d: 1, lift, surface: None }
}

#[rustfmt::skip]
const fn divider(key: &'static str, model: &'static str, name: &'static str) -> Entry {
    e(key, model, name, 13, Divider, 1.0, 1, 1)
}

#[rustfmt::skip]
const fn pit(key: &'static str, model: &'static str, name: &'static str, w: u8, d: u8) -> Entry {
    e(key, model, name, 13, Pit, 1.0, w, d)
}

/// The dividers there is a way through.
pub(super) const DOORWAYS: [&str; 3] = ["doorway", "archway", "bead-doorway"];

#[rustfmt::skip]
pub(super) const CATALOG: [Entry; 257] = [
    // Floors.
    rug("rug", "home/rug", "Woven rug", 1.0, 2, 2),
    rug("runner", "home/runner", "Runner", 1.0, 3, 1),
    rug("round-rug", "home/round-rug", "Round rug", 1.0, 2, 2),

    // Furniture.
    stand("bed", "home/bed", "Bed", 2, 1.0, 2, 2),
    stand("sofa", "home/sofa", "Sofa", 2, 1.0, 2, 1),
    surface("table", "home/table", "Table", 2, 1.0, 2, 1, 0.76, -0.05),
    stand("chair", "home/chair", "Chair", 2, 1.0, 1, 1),
    stand("stool", "home/stool", "Stool", 2, 1.0, 1, 1),
    stand("armchair", "home/armchair", "Armchair", 2, 1.0, 1, 1),
    surface("side-table", "home/side-table", "Side table", 2, 1.0, 1, 1, 0.58, 0.0),
    stand("mirror", "home/mirror", "Standing mirror", 2, 1.0, 1, 1),
    surface("kitchen-counter", "home/kitchen-counter", "Kitchen counter", 2, 1.0, 2, 1, 0.95, 0.0),
    surface("writing-desk", "home/writing-desk", "Writing desk", 2, 1.0, 2, 1, 0.79, -0.05),
    stand("screen", "home/screen", "Folding screen", 2, 1.0, 2, 1),
    stand("bench", "home/bench", "Bench", 2, 1.0, 2, 1),
    stand("sidewalk-sign", "upgrades/decor-accents-01", "Sidewalk sign", 2, 1.0, 1, 1),
    stand("bistro-table", "upgrades/decor-accents-06", "Bistro table", 2, 0.9, 1, 1),

    // Storage.
    stand("shelf", "home/shelf", "Open shelf", 3, 1.0, 1, 1),
    surface("dresser", "home/dresser", "Dresser", 3, 1.0, 1, 1, 0.9, -0.1),
    stand("wardrobe", "home/wardrobe", "Wardrobe", 3, 1.0, 2, 1),
    stand("bookshelf", "home/bookshelf", "Bookshelf", 3, 1.0, 2, 1),
    surface("cabinet", "home/cabinet", "Cabinet", 3, 1.0, 1, 1, 1.0, -0.05),
    surface("chest", "home/chest", "Blanket chest", 3, 1.0, 1, 1, 0.6, 0.0),
    stand("coat-rack", "home/coat-rack", "Coat rack", 3, 1.0, 1, 1),
    top("jar-display", "upgrades/decor-accents-04", "Jar display", 3, 0.7),
    top("apple-crate", "upgrades/decor-accents-10", "Apple crate", 3, 0.7),
    top("books-mug", "upgrades/decor-accents-08", "Books and mug", 3, 0.8),

    // Light.
    stand("lamp", "home/lamp", "Floor lamp", 4, 1.0, 1, 1),
    top("table-lamp", "home/table-lamp", "Table lamp", 4, 1.0),
    top("lantern", "home/lantern", "Lantern", 4, 1.0),
    top("copper-lantern", "upgrades/decor-accents-03", "Copper lantern", 4, 0.9),
    top("candle-tray", "upgrades/decor-accents-07", "Candle tray", 4, 0.8),

    // Plants.
    stand("plant", "home/plant", "Potted plant", 5, 1.0, 1, 1),
    stand("palm", "home/palm", "Palm", 5, 0.9, 1, 1),
    top("fern", "home/fern", "Fern", 5, 1.0),
    top("lilac-vase", "upgrades/decor-flowers-06", "Lilac vase", 5, 0.85),
    top("daisy-trug", "upgrades/decor-flowers-08", "Daisy trug", 5, 0.8),
    top("terracotta-pot", "upgrades/decor-pots-01", "Terracotta pot", 5, 1.0),
    top("cobalt-urn", "upgrades/decor-pots-02", "Cobalt urn", 5, 1.0),
    top("jade-bowl", "upgrades/decor-pots-03", "Jade bowl", 5, 0.9),
    top("plum-vase", "upgrades/decor-pots-08", "Plum bud vase", 5, 0.9),
    top("watering-can", "upgrades/decor-pots-09", "Brass watering can", 5, 0.9),
    stand("barrel-cactus", "upgrades/decor-pots-04", "Barrel cactus", 5, 1.0, 1, 1),
    stand("raised-fern", "upgrades/decor-pots-05", "Raised fern", 5, 1.0, 1, 1),
    stand("pampas-vase", "upgrades/decor-pots-06", "Pampas vase", 5, 1.0, 1, 1),
    stand("stone-cactus", "upgrades/decor-pots-07", "Stone cactus", 5, 1.0, 1, 1),
    stand("fluted-palm", "upgrades/decor-pots-10", "Fluted palm", 5, 1.0, 1, 1),
    stand("sunflower-crate", "upgrades/decor-flowers-05", "Sunflower crate", 5, 1.0, 1, 1),
    stand("trellis", "upgrades/decor-flowers-09", "Flower trellis", 5, 1.0, 1, 1),
    stand("bouquet-cart", "upgrades/decor-flowers-10", "Bouquet cart", 5, 1.0, 2, 1),

    // Hangings. The tall north and west walls hold these.
    hangs("window-blooms", "upgrades/decor-flowers-01", "Window blooms", 1, 0.8, 1.2),
    hangs("wisteria-swag", "upgrades/decor-flowers-03", "Wisteria swag", 1, 0.55, 1.5),
    hangs("hanging-basket", "upgrades/decor-flowers-04", "Hanging basket", 1, 1.0, 1.0),
    hangs("string-lights", "upgrades/decor-accents-09", "String lights", 1, 0.55, 1.8),
    hangs("wall-shelf", "home/wall-shelf", "Wall shelf", 3, 1.0, 0.95),
    hangs("poster-bloom", "upgrades/decor-poster-01", "Bloom print", 1, 0.85, 0.95),
    hangs("poster-tide", "upgrades/decor-poster-02", "High Tide print", 1, 0.85, 0.95),
    hangs("poster-solstice", "upgrades/decor-poster-03", "Solstice print", 1, 0.85, 0.95),
    hangs("poster-night", "upgrades/decor-poster-04", "Night Sky print", 1, 0.85, 0.95),
    hangs("poster-grove", "upgrades/decor-poster-05", "The Grove print", 1, 0.85, 0.95),
    hangs("poster-citrus", "upgrades/decor-poster-06", "Citrus print", 1, 0.85, 0.95),
    hangs("poster-peaks", "upgrades/decor-poster-07", "Peaks print", 1, 0.85, 0.95),
    hangs("poster-orchard", "upgrades/decor-poster-08", "Orchard print", 1, 0.85, 0.95),
    hangs("poster-moonrise", "upgrades/decor-poster-09", "Moonrise print", 1, 0.85, 0.95),
    hangs("poster-botanica", "upgrades/decor-poster-10", "Botanica print", 1, 0.85, 0.95),
    hangs("neon-open", "upgrades/decor-neon-01", "Open neon", 1, 0.62, 1.38),
    hangs("neon-grow", "upgrades/decor-neon-02", "Grow neon", 1, 0.62, 1.38),
    hangs("neon-love", "upgrades/decor-neon-04", "Love neon", 1, 0.62, 1.38),
    hangs("neon-leaf", "upgrades/decor-neon-05", "Leaf neon", 1, 0.62, 1.38),
    hangs("neon-bloom", "upgrades/decor-neon-06", "Bloom neon", 1, 0.62, 1.38),
    hangs("neon-sun", "upgrades/decor-neon-07", "Sun neon", 1, 0.62, 1.38),

    // Mountain lodge.
    stand("lodge-bed", "home/lodge-bed", "Lodge bed", 2, 1.0, 2, 2),
    stand("hearth", "home/hearth", "Stone hearth", 4, 1.0, 2, 1),
    stand("log-rack", "home/log-rack", "Log rack", 3, 1.0, 1, 1),
    hangs("pine-weave", "home/pine-weave", "Pine tapestry", 1, 1.0, 1.32),

    // Coastal cottage.
    surface("tide-chest", "home/tide-chest", "Tide chest", 3, 1.0, 1, 1, 0.61, 0.0),
    rug("shore-rug", "home/shore-rug", "Shore rug", 1.0, 2, 1),
    top("model-boat", "home/model-boat", "Sailboat", 2, 1.0),
    hangs("ships-wheel", "home/ships-wheel", "Ship’s wheel", 1, 1.0, 1.38),

    // Garden room.
    stand("rose-seat", "home/rose-seat", "Rose seat", 2, 1.0, 2, 1),
    stand("herb-steps", "home/herb-steps", "Herb stand", 5, 1.0, 1, 1),
    top("bell-jar", "home/bell-jar", "Bloom lantern", 4, 1.0),
    hangs("wreath", "home/wreath", "Rose wreath", 1, 1.0, 1.38),

    // Greenhouse. Nursery tables stand only in a greenhouse, as many as its room has space for.
    surface("nursery-table", "yard/nursery-table", "Nursery table", 6, 1.0, 2, 1, 0.95, 0.0),
    stand("breeding-table", "home/breeding-table", "Breeding table", 6, 1.0, 2, 1),
    stand("floor-planter", "yard/floor-planter", "Floor planter", 6, 1.0, 1, 1),
    stand("seed-shelf", "yard/seed-shelf", "Seed shelf", 6, 1.0, 2, 1),
    surface("potting-bench", "yard/potting-bench", "Potting bench", 6, 1.0, 2, 1, 0.92, 0.0),
    stand("herb-cauldron", "yard/herb-cauldron", "Herb cauldron", 6, 1.0, 1, 1),
    stand("bulb-lamp", "yard/bulb-lamp", "Bulb lamp", 4, 1.0, 1, 1),
    stand("vine-trellis", "yard/vine-trellis", "Vine trellis", 6, 1.0, 1, 1),
    stand("glazed-urn", "yard/glazed-urn", "Glazed urn", 6, 1.0, 1, 1),

    // Retro. Made by `scripts/model-retro.py`; what lights the room is in `lamps.rs`.
    stand("console-tv", "home/console-tv", "Console TV", 7, 1.0, 2, 1),
    top("game-console", "home/game-console", "Game console", 7, 1.0),
    stand("computer-desk", "home/computer-desk", "Desktop computer", 7, 1.0, 2, 1),
    stand("hifi", "home/hifi", "Record player", 7, 1.0, 2, 1),
    top("record-crate", "home/record-crate", "Record crate", 7, 1.0),
    top("boombox", "home/boombox", "Boombox", 7, 1.0),
    stand("arcade", "home/arcade", "Arcade cabinet", 7, 1.0, 1, 1),
    stand("jukebox", "home/jukebox", "Jukebox", 7, 1.0, 1, 1),
    top("rotary-phone", "home/rotary-phone", "Dial telephone", 7, 1.0),
    stand("retro-fridge", "home/retro-fridge", "Mint fridge", 7, 1.0, 1, 1),
    stand("fish-tank", "home/fish-tank", "Fish tank", 7, 1.0, 1, 1),
    stand("bean-bag", "home/bean-bag", "Bean bag", 7, 1.0, 1, 1),
    stand("papasan", "home/papasan", "Papasan chair", 7, 1.0, 1, 1),
    top("lava-lamp", "home/lava-lamp", "Lava lamp", 7, 1.0),
    top("mushroom-lamp", "home/mushroom-lamp", "Mushroom lamp", 7, 1.0),
    stand("arc-lamp", "home/arc-lamp", "Arc lamp", 7, 1.0, 1, 1),
    e("sunset-rug", "home/sunset-rug", "Sunset rug", 7, Rug, 1.0, 3, 2),
    hangs("record-wall", "home/record-wall", "Framed records", 7, 1.0, 1.32),
    hangs("sun-clock", "home/sun-clock", "Sunburst clock", 7, 1.0, 1.42),
    hangs("photo-string", "home/photo-string", "Instant photos", 7, 1.0, 1.38),

    // House plants.
    stand("monstera", "home/monstera", "Monstera", 5, 1.0, 1, 1),
    stand("snake-plant", "home/snake-plant", "Snake plant", 5, 1.0, 1, 1),
    hangs("pothos-shelf", "home/pothos-shelf", "Trailing pothos", 5, 1.0, 1.5),
    hangs("macrame", "home/macrame", "Macramé planter", 5, 1.0, 1.9),
    hangs("ivy-garland", "home/ivy-garland", "Ivy garland", 5, 1.0, 1.92),
    hangs("vine-lights", "home/vine-lights", "Vine lights", 5, 1.0, 1.92),

    // Beds, couches, shelves and dividers. Made by `scripts/model-lounge.py`.
    stand("single-bed", "home/single-bed", "Single bed", 2, 1.0, 1, 2),
    stand("arched-bed", "home/arched-bed", "Drawer bed", 2, 1.0, 1, 2),
    stand("canopy-bed", "home/canopy-bed", "Canopy bed", 2, 1.0, 1, 2),
    stand("platform-bed", "home/platform-bed", "Platform bed", 2, 1.0, 1, 2),
    stand("brass-bed", "home/brass-bed", "Brass bed", 2, 1.0, 1, 2),
    stand("daybed", "home/daybed", "Daybed", 2, 1.0, 2, 1),
    stand("leather-couch", "home/leather-couch", "Leather couch", 2, 1.0, 2, 1),
    stand("leather-armchair", "home/leather-armchair", "Leather armchair", 2, 1.0, 1, 1),
    surface("ottoman", "home/ottoman", "Leather ottoman", 2, 1.0, 1, 1, 0.415, 0.0),
    stand("corduroy-sofa", "home/corduroy-sofa", "Corduroy sofa", 2, 1.0, 3, 1),
    stand("velvet-loveseat", "home/velvet-loveseat", "Velvet loveseat", 2, 1.0, 2, 1),
    stand("rocking-chair", "home/rocking-chair", "Rocking chair", 2, 1.0, 1, 1),
    surface("coffee-table", "home/coffee-table", "Coffee table", 2, 1.0, 2, 1, 0.42, 0.0),
    surface("pedestal-table", "home/pedestal-table", "Pedestal table", 2, 1.0, 1, 1, 0.72, 0.0),
    stand("slat-divider", "home/slat-divider", "Slat divider", 2, 1.0, 2, 1),
    stand("rattan-divider", "home/rattan-divider", "Cane divider", 2, 1.0, 2, 1),
    stand("bead-curtain", "home/bead-curtain", "Bead curtain", 2, 1.0, 2, 1),
    stand("cube-shelf", "home/cube-shelf", "Cube shelf", 3, 1.0, 2, 1),
    stand("ladder-shelf", "home/ladder-shelf", "Ladder shelf", 3, 1.0, 1, 1),
    stand("arched-bookcase", "home/arched-bookcase", "Arched bookcase", 3, 1.0, 1, 1),
    surface("low-bookcase", "home/low-bookcase", "Low bookcase", 3, 1.0, 2, 1, 0.78, 0.0),

    // More lamps, rugs and decor from the same script.
    stand("paper-lamp", "home/paper-lamp", "Paper lantern", 4, 1.0, 1, 1),
    top("globe-lamp", "home/globe-lamp", "Globe lamp", 4, 1.0),
    top("candle-trio", "home/candle-trio", "Three candles", 4, 1.0),
    hangs("wall-sconce", "home/wall-sconce", "Wall sconce", 4, 1.0, 1.4),
    stand("aquarium", "home/aquarium", "Aquarium", 7, 1.0, 2, 1),
    stand("grandfather-clock", "home/grandfather-clock", "Grandfather clock", 7, 1.0, 1, 1),
    stand("guitar-stand", "home/guitar-stand", "Guitar", 7, 1.0, 1, 1),
    stand("floor-globe", "home/floor-globe", "Globe", 7, 1.0, 1, 1),
    top("typewriter", "home/typewriter", "Typewriter", 7, 1.0),
    top("book-stack", "home/book-stack", "Books and tea", 7, 1.0),
    top("instant-camera", "home/instant-camera", "Instant camera", 7, 1.0),
    hangs("gallery-wall", "home/gallery-wall", "Small frames", 1, 1.0, 1.36),
    hangs("round-mirror", "home/round-mirror", "Round mirror", 1, 1.0, 1.34),
    hangs("yarn-hanging", "home/yarn-hanging", "Yarn hanging", 1, 1.0, 1.36),
    rug("shag-rug", "home/shag-rug", "Shag rug", 1.0, 3, 2),
    rug("checker-rug", "home/checker-rug", "Checkered rug", 1.0, 2, 2),

    // Boho and Scandinavian. Made by `scripts/model-styles.py`.
    stand("rattan-bed", "home/rattan-bed", "Rattan bed", 8, 1.0, 1, 2),
    stand("peacock-chair", "home/peacock-chair", "Peacock chair", 8, 1.0, 1, 1),
    stand("egg-chair", "home/egg-chair", "Hanging chair", 8, 1.0, 1, 1),
    stand("floor-cushions", "home/floor-cushions", "Floor cushions", 8, 1.0, 1, 1),
    surface("leather-pouf", "home/leather-pouf", "Leather pouf", 8, 1.0, 1, 1, 0.375, 0.0),
    surface("carved-table", "home/carved-table", "Tray table", 8, 1.0, 1, 1, 0.444, 0.0),
    surface("cane-sideboard", "home/cane-sideboard", "Cane sideboard", 8, 1.0, 2, 1, 0.8025, 0.0),
    stand("pampas-grass", "home/pampas-grass", "Pampas grass", 8, 1.0, 1, 1),
    stand("wicker-lamp", "home/wicker-lamp", "Wicker lamp", 8, 1.0, 1, 1),
    top("pierced-lanterns", "home/pierced-lanterns", "Pierced lanterns", 8, 1.0),
    hangs("macrame-wall", "home/macrame-wall", "Macrame hanging", 8, 1.0, 1.3),
    hangs("basket-wall", "home/basket-wall", "Woven baskets", 8, 1.0, 1.36),
    hangs("sunburst-mirror", "home/sunburst-mirror", "Sunburst mirror", 8, 1.0, 1.36),
    Entry {
        tab: 8,
        ..rug("kilim-rug", "home/kilim-rug", "Kilim rug", 1.0, 3, 2)
    },
    Entry {
        tab: 8,
        ..rug("jute-rug", "home/jute-rug", "Jute rug", 1.0, 2, 2)
    },
    stand("birch-bed", "home/birch-bed", "Birch bed", 9, 1.0, 1, 2),
    stand("wool-sofa", "home/wool-sofa", "Wool sofa", 9, 1.0, 2, 1),
    stand("fleece-chair", "home/fleece-chair", "Sheepskin chair", 9, 1.0, 1, 1),
    stand("wishbone-chair", "home/wishbone-chair", "Wishbone chair", 9, 1.0, 1, 1),
    surface("birch-table", "home/birch-table", "Birch table", 9, 1.0, 2, 1, 0.72, 0.0),
    surface("birch-sideboard", "home/birch-sideboard", "Birch sideboard", 9, 1.0, 2, 1, 0.72, 0.0),
    stand("cone-fireplace", "home/cone-fireplace", "Cone fireplace", 9, 1.0, 1, 1),
    stand("tripod-lamp", "home/tripod-lamp", "Tripod lamp", 9, 1.0, 1, 1),
    top("candle-arch", "home/candle-arch", "Candle arch", 9, 1.0),
    hangs("paper-star", "home/paper-star", "Paper star", 9, 1.0, 1.36),
    hangs("string-shelf", "home/string-shelf", "Wire shelf", 9, 1.0, 1.36),
    top("painted-horse", "home/painted-horse", "Painted horse", 9, 1.0),
    stand("olive-tree", "home/olive-tree", "Olive tree", 9, 1.0, 1, 1),
    Entry {
        tab: 9,
        ..rug("sheepskin", "home/sheepskin", "Sheepskin", 1.0, 2, 1)
    },
    Entry {
        tab: 9,
        ..rug("lattice-rug", "home/lattice-rug", "Lattice rug", 1.0, 3, 2)
    },

    // The kitchen, and fireplaces. Made by `scripts/model-kitchen.py`.
    surface("drawer-counter", "home/drawer-counter", "Teal counter", 10, 1.0, 1, 1, 0.95, 0.0),
    stand("farm-sink", "home/farm-sink", "Farmhouse sink", 10, 1.0, 1, 1),
    stand("enamel-stove", "home/enamel-stove", "Enamel range", 10, 1.0, 1, 1),
    stand("plate-hutch", "home/plate-hutch", "Plate hutch", 10, 1.0, 2, 1),
    surface("kitchen-island", "home/kitchen-island", "Butcher's block", 10, 1.0, 2, 1, 0.95, 0.0),
    surface("dinette-table", "home/dinette-table", "Diner table", 10, 1.0, 2, 1, 0.7425, 0.0),
    stand("dinette-chair", "home/dinette-chair", "Diner chair", 10, 1.0, 1, 1),
    stand("diner-stool", "home/diner-stool", "Diner stool", 10, 1.0, 1, 1),
    hangs("range-hood", "home/range-hood", "Range hood", 10, 1.0, 1.52),
    hangs("glass-cupboard", "home/glass-cupboard", "Glass cupboard", 10, 1.0, 1.58),
    hangs("pan-rail", "home/pan-rail", "Copper pans", 10, 1.0, 1.5),
    hangs("spice-shelf", "home/spice-shelf", "Spice shelf", 10, 1.0, 1.5),
    hangs("plate-wall", "home/plate-wall", "Painted plates", 10, 1.0, 1.42),
    top("toaster", "home/toaster", "Toaster", 10, 1.0),
    top("stand-mixer", "home/stand-mixer", "Stand mixer", 10, 1.0),
    top("bread-bin", "home/bread-bin", "Bread bin", 10, 1.0),
    top("percolator", "home/percolator", "Coffee pot", 10, 1.0),
    top("fruit-bowl", "home/fruit-bowl", "Fruit bowl", 10, 1.0),
    top("canisters", "home/canisters", "Canisters", 10, 1.0),
    surface("brick-fireplace", "home/brick-fireplace", "Brick fireplace", 4, 1.0, 2, 1, 1.33, 0.0),
    stand("brick-chimney", "home/brick-chimney", "Brick chimney", 4, 1.0, 2, 1),
    surface("marble-fireplace", "home/marble-fireplace", "Marble fireplace", 4, 1.0, 2, 1, 1.25, 0.0),
    stand("potbelly-stove", "home/potbelly-stove", "Potbelly stove", 4, 1.0, 1, 1),

    // Dining sets in six woods, speakers, records and the varsity corner. Made by
    // `scripts/model-den.py`.
    surface("oak-table", "home/oak-table", "Oak table", 11, 1.0, 3, 1, 0.74, 0.0),
    stand("oak-chair", "home/oak-chair", "Oak chair", 11, 1.0, 1, 1),
    surface("maple-table", "home/maple-table", "Maple table", 11, 1.0, 2, 1, 0.74, 0.0),
    stand("maple-chair", "home/maple-chair", "Maple chair", 11, 1.0, 1, 1),
    surface("walnut-table", "home/walnut-table", "Walnut table", 11, 1.0, 2, 2, 0.74, 0.0),
    stand("walnut-chair", "home/walnut-chair", "Walnut chair", 11, 1.0, 1, 1),
    surface("cherry-table", "home/cherry-table", "Cherry table", 11, 1.0, 2, 1, 0.74, 0.0),
    stand("cherry-chair", "home/cherry-chair", "Cherry chair", 11, 1.0, 1, 1),
    surface("pine-table", "home/pine-table", "Pine table", 11, 1.0, 3, 1, 0.74, 0.0),
    stand("pine-bench", "home/pine-bench", "Pine bench", 11, 1.0, 2, 1),
    surface("mahogany-table", "home/mahogany-table", "Mahogany table", 11, 1.0, 3, 1, 0.745, 0.0),
    stand("mahogany-chair", "home/mahogany-chair", "Mahogany chair", 11, 1.0, 1, 1),
    stand("tower-speaker", "home/tower-speaker", "Floor speaker", 7, 1.0, 1, 1),
    top("shelf-speakers", "home/shelf-speakers", "Shelf speakers", 7, 1.0),
    stand("horn-speaker", "home/horn-speaker", "Horn speaker", 7, 1.0, 1, 1),
    top("gramophone", "home/gramophone", "Gramophone", 7, 1.0),
    top("vinyl-sunset", "home/vinyl-sunset", "Sunset record", 7, 1.0),
    top("vinyl-splatter", "home/vinyl-splatter", "Splatter record", 7, 1.0),
    top("vinyl-swirl", "home/vinyl-swirl", "Swirl record", 7, 1.0),
    top("vinyl-leaf", "home/vinyl-leaf", "Leaf record", 7, 1.0),
    hangs("rainbow-records", "home/rainbow-records", "Color records", 7, 1.0, 1.36),
    hangs("gold-record", "home/gold-record", "Gold record", 7, 1.0, 1.36),
    stand("record-browser", "home/record-browser", "Record bins", 7, 1.0, 2, 1),
    stand("trophy-case", "home/trophy-case", "Trophy case", 12, 1.0, 2, 1),
    top("trophy-cup", "home/trophy-cup", "Trophy cup", 12, 1.0),
    top("game-balls", "home/game-balls", "Game balls", 12, 1.0),
    hangs("varsity-pennants", "home/varsity-pennants", "Pennants", 12, 1.0, 1.5),
    hangs("letterman-jacket", "home/letterman-jacket", "Letterman jacket", 12, 1.0, 1.36),
    hangs("varsity-letter", "home/varsity-letter", "Varsity letter", 12, 1.0, 1.36),
    hangs("scoreboard", "home/scoreboard", "Scoreboard", 12, 1.0, 1.5),
    hangs("gym-hoop", "home/gym-hoop", "Basketball hoop", 12, 1.0, 1.4),
    stand("gym-lockers", "home/gym-lockers", "Gym lockers", 12, 1.0, 1, 1),
    stand("locker-bench", "home/locker-bench", "Team bench", 12, 1.0, 2, 1),
    Entry {
        tab: 12,
        ..rug("varsity-rug", "home/varsity-rug", "Varsity rug", 1.0, 2, 2)
    },

    // Walls between rooms, and lower floors. Made by `scripts/model-rooms.py`.
    divider("plaster-wall", "home/plaster-wall", "Plaster wall"),
    divider("panel-wall", "home/panel-wall", "Panelled wall"),
    divider("brick-wall", "home/brick-wall", "Brick wall"),
    divider("glass-block-wall", "home/glass-block-wall", "Glass blocks"),
    divider("breeze-wall", "home/breeze-wall", "Breeze blocks"),
    divider("slat-wall", "home/slat-wall", "Slatted wall"),
    divider("spindle-rail", "home/spindle-rail", "Spindle rail"),
    divider("doorway", "home/doorway", "Doorway"),
    divider("archway", "home/archway", "Archway"),
    divider("bead-doorway", "home/bead-doorway", "Beaded doorway"),
    pit("sunken-lounge", "home/sunken-lounge", "Sunken lounge", 5, 4),
    pit("sunken-lounge-moss", "home/sunken-lounge-moss", "Avocado lounge", 5, 4),
    pit("grand-lounge", "home/grand-lounge", "Grand lounge", 6, 5),
    pit("sunken-floor", "home/sunken-floor", "Sunken floor", 4, 3),
    stand("work-table", "home/craft-table", "Workbench", 3, 1.0, 2, 1),
];
