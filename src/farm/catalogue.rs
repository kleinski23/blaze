//! Everything that can go in the farmhouse. Order is what the panel and keys walk through.
//!
//! The room uses square tiles, so every piece covers a whole number of them. A piece is
//! modelled about the middle of its footprint with its front toward +Z, which is what
//! `scripts/model-interior.py` builds and what `home::placed` turns into the room.

use Layer::{Rug, Stand, Top, Wall};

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
pub(super) const TABS: [&str; 7] = [
    "Floors",
    "Walls",
    "Furniture",
    "Storage",
    "Light",
    "Plants",
    "Greenhouse",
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
pub(super) const CATALOG: [Entry; 92] = [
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
];
