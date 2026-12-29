//! Wild cannabis: a couple of grows come up somewhere new each day. Finding one fills the
//! basket, and the first of each variety goes in the field notes.

use bevy::prelude::*;
use serde::{Deserialize, Deserializer, Serialize};

use super::{Crop, Farm, species::Rarity};
use crate::{character::Player, visual};

pub(super) struct Variety {
    /// Permanent. Saves count finds under it, so a variety can be added anywhere.
    pub(super) id: &'static str,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) name: &'static str,
    /// The strain it gives, and whose plant it wears.
    pub(super) crop: Crop,
    /// A model of its own under `farm/wild`, for a find that looks like no strain on sale.
    pub(super) model: Option<&'static str>,
    pub(super) rarity: Rarity,
    /// Plants gathered from one grow.
    pub(super) plants: u32,
    /// Coins for the first find.
    pub(super) bonus: u32,
}

const fn variety(
    id: &'static str,
    name: &'static str,
    crop: Crop,
    rarity: Rarity,
    plants: u32,
    bonus: u32,
) -> Variety {
    Variety {
        id,
        name,
        crop,
        model: None,
        rarity,
        plants,
        bonus,
    }
}

/// A find with a plant of its own.
const fn specimen(
    id: &'static str,
    name: &'static str,
    crop: Crop,
    rarity: Rarity,
    plants: u32,
    bonus: u32,
    model: &'static str,
) -> Variety {
    Variety {
        model: Some(model),
        ..variety(id, name, crop, rarity, plants, bonus)
    }
}

pub(super) const COUNT: usize = 19;

/// Saves count finds by each variety's `id`, so one can be added anywhere.
pub(super) const VARIETIES: [Variety; COUNT] = [
    variety(
        "base:creekside_blue",
        "Creekside Blue",
        Crop::Radish,
        Rarity::Common,
        2,
        20,
    ),
    variety(
        "base:meadow_gold",
        "Meadow Gold",
        Crop::Bean,
        Rarity::Common,
        2,
        20,
    ),
    variety(
        "base:dusk_haze",
        "Dusk Haze",
        Crop::Tomato,
        Rarity::Uncommon,
        3,
        40,
    ),
    variety(
        "base:saltwind_diesel",
        "Saltwind Diesel",
        Crop::TideCitrus,
        Rarity::Uncommon,
        3,
        40,
    ),
    variety(
        "base:bramble_cough",
        "Bramble Cough",
        Crop::BerryHollow,
        Rarity::Rare,
        4,
        80,
    ),
    variety(
        "base:ridgeback_kush",
        "Ridgeback Kush",
        Crop::PineRidge,
        Rarity::Rare,
        4,
        80,
    ),
    variety(
        "base:island_landrace",
        "Island Landrace",
        Crop::Filipino,
        Rarity::Epic,
        5,
        150,
    ),
    variety(
        "base:temple_krarok",
        "Temple Krarok",
        Crop::HangKrarok,
        Rarity::Legendary,
        6,
        300,
    ),
    // Specimens: finds with a plant of their own.
    specimen(
        "base:pale_laurel",
        "Pale Laurel",
        Crop::TideCitrus,
        Rarity::Rare,
        4,
        90,
        "pale-laurel",
    ),
    specimen(
        "base:teal_lantern",
        "Teal Lantern",
        Crop::TideCitrus,
        Rarity::Rare,
        4,
        90,
        "teal-lantern",
    ),
    specimen(
        "base:honey_crown",
        "Honey Crown",
        Crop::BerryHollow,
        Rarity::Rare,
        4,
        90,
        "honey-crown",
    ),
    specimen(
        "base:lemon_grove",
        "Lemon Grove",
        Crop::BerryHollow,
        Rarity::Rare,
        4,
        90,
        "lemon-grove",
    ),
    specimen(
        "base:ember_marigold",
        "Ember Marigold",
        Crop::PineRidge,
        Rarity::Epic,
        5,
        160,
        "ember-marigold",
    ),
    specimen(
        "base:orchid_dusk",
        "Orchid Dusk",
        Crop::Filipino,
        Rarity::Epic,
        5,
        160,
        "orchid-dusk",
    ),
    specimen(
        "base:firecracker",
        "Firecracker",
        Crop::PineRidge,
        Rarity::Epic,
        5,
        160,
        "firecracker",
    ),
    specimen(
        "base:glacier",
        "Glacier",
        Crop::Filipino,
        Rarity::Epic,
        5,
        160,
        "glacier",
    ),
    specimen(
        "base:royal_violet",
        "Royal Violet",
        Crop::HangKrarok,
        Rarity::Legendary,
        6,
        320,
        "royal-violet",
    ),
    specimen(
        "base:midnight_indigo",
        "Midnight Indigo",
        Crop::HangKrarok,
        Rarity::Legendary,
        6,
        320,
        "midnight-indigo",
    ),
    specimen(
        "base:ruby_thistle",
        "Ruby Thistle",
        Crop::Filipino,
        Rarity::Legendary,
        6,
        320,
        "ruby-thistle",
    ),
];

/// Out-of-the-way places a grow can come up.
pub(super) const SPOTS: [(f32, f32); 20] = [
    (-30.5, 16.8),
    (-25.6, 4.3),
    (-27.2, 19.9),
    (-28.8, 35.5),
    (-12.3, -8.1),
    (-15.25, -18.75),
    (-20.9, -2.7),
    (-23.35, -17.85),
    (-26.6, 13.3),
    (-24.0, 26.4),
    (-16.1, 27.5),
    (-17.9, 2.0),
    (-33.7, 5.2),
    (-28.0, -10.8),
    (-19.9, -11.7),
    (-17.8, 41.4),
    (-6.15, -28.65),
    (-10.9, 32.5),
    (5.55, 10.05),
    (-22.6, 46.7),
];

/// How many grows come up in a day.
pub(super) const GROWS: usize = 2;
/// How near the farmer must be to gather one, and to catch its scent.
const REACH: f32 = 1.1;
const SCENT: f32 = 5.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Wild {
    /// How many grows of each variety were ever gathered.
    #[serde(serialize_with = "write_found", deserialize_with = "read_found")]
    pub(super) found: [u16; COUNT],
    /// Today's grows already taken.
    pub(super) picked: [bool; GROWS],
}

fn variety_index(key: &str) -> Option<usize> {
    VARIETIES.iter().position(|variety| variety.id == key)
}

/// Finds are kept under each variety's ID, so adding one never shifts the rest. Older saves
/// kept a list in the order of `VARIETIES` (eight before the specimens, nineteen after),
/// which still reads.
fn write_found<S: serde::Serializer>(
    found: &[u16; COUNT],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    super::strain::write_keyed(
        VARIETIES.iter().map(|variety| variety.id),
        found,
        serializer,
    )
}

fn read_found<'de, D: Deserializer<'de>>(deserializer: D) -> Result<[u16; COUNT], D::Error> {
    super::strain::read_keyed(deserializer, variety_index)
}

impl Wild {
    pub(super) fn discovered(&self) -> usize {
        self.found.iter().filter(|n| **n > 0).count()
    }
}

/// The last grow gathered, for its card.
#[derive(Clone, Copy, Debug)]
pub(super) struct Discovery {
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) variety: usize,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) first: bool,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) at: f32,
}

fn hash(day: u32, salt: u32) -> u32 {
    let mut x = day.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^ (x >> 13)
}

/// Where today's grows are and what they are: the same day always gives the same hunt.
pub(super) fn grows(day: u32) -> [(Vec2, usize); GROWS] {
    let first = hash(day, 1) as usize % SPOTS.len();
    // A step of at least one, so the two never share a spot.
    let second = (first + 1 + hash(day, 2) as usize % (SPOTS.len() - 1)) % SPOTS.len();
    let odds = |variety: &Variety| variety.rarity.odds();
    let total: f32 = VARIETIES.iter().map(odds).sum();
    std::array::from_fn(|slot| {
        let mut left = (hash(day, 3 + slot as u32) % 10_000) as f32 / 10_000.0 * total;
        let variety = VARIETIES
            .iter()
            .position(|variety| {
                left -= odds(variety);
                left < 0.0
            })
            .unwrap_or(0);
        (SPOTS[[first, second][slot]].into(), variety)
    })
}

impl Farm {
    /// Today's grow within `reach` of `at` that is still standing.
    fn grow_within(&self, at: Vec2, reach: f32) -> Option<usize> {
        grows(self.day)
            .iter()
            .enumerate()
            .position(|(slot, (spot, _))| !self.wild.picked[slot] && spot.distance(at) < reach)
    }

    pub(super) fn wild_near(&self, at: Vec2) -> Option<usize> {
        self.grow_within(at, REACH)
    }

    pub(super) fn gather_wild(&mut self, slot: usize, now: f32) {
        let (_, index) = grows(self.day)[slot];
        let find = &VARIETIES[index];
        let first = self.wild.found[index] == 0;
        self.wild.picked[slot] = true;
        self.wild.found[index] = self.wild.found[index].saturating_add(1);
        let crop = find.crop as usize;
        self.harvest[crop] = self.harvest[crop].saturating_add(find.plants);
        // A seed comes home too, so a find can be grown on.
        self.market.seeds[crop] = self.market.seeds[crop].saturating_add(1);
        self.xp = self.xp.saturating_add(find.plants * 3);
        if first {
            self.market.coins = self.market.coins.saturating_add(find.bonus);
        }
        self.discovery = Some(Discovery {
            variety: index,
            first,
            at: now,
        });
        self.message = match (first, self.wild.discovered()) {
            (true, 1) => "Achievement: First wild find.",
            (true, 4) => "Achievement: Trail forager, four wild strains.",
            (true, COUNT) => "Achievement: Every wild strain found.",
            (true, _) => "New wild strain in your field notes.",
            _ => "Wild grow gathered.",
        };
    }

    /// Says so once when the farmer comes close enough to smell a grow.
    pub(super) fn sniff(&mut self, at: Vec2) {
        let close = self.grow_within(at, SCENT).is_some();
        if close && !self.scented {
            self.message = "Something skunky is growing nearby.";
        }
        self.scented = close;
    }
}

/// Catches the scent of a grow as the farmer walks.
pub(crate) fn sniff(mut farm: ResMut<Farm>, farmer: Query<&Transform, With<Player>>) {
    let Ok(farmer) = farmer.single() else {
        return;
    };
    let at = super::horizontal(farmer.translation);
    // Only touched when there is something to change, so the farm is not marked changed.
    if farm.grow_within(at, SCENT).is_some() != farm.scented {
        farm.sniff(at);
    }
}

/// A grow standing on the farm.
#[derive(Component)]
pub(crate) struct WildPlant;

/// Stands today's grows where they came up, and takes away the gathered ones.
pub(crate) fn sprout(
    mut commands: Commands,
    assets: Res<AssetServer>,
    farm: Res<Farm>,
    plants: Query<Entity, With<WildPlant>>,
    mut shown: Local<Option<(u32, [bool; GROWS])>>,
) {
    let now = (farm.day, farm.wild.picked);
    if *shown == Some(now) {
        return;
    }
    *shown = Some(now);
    for plant in &plants {
        commands.entity(plant).despawn();
    }
    for (slot, (at, index)) in grows(farm.day).into_iter().enumerate() {
        if farm.wild.picked[slot] {
            continue;
        }
        let variety = &VARIETIES[index];
        let model = match variety.model {
            Some(own) => format!("farm/wild/{own}.glb#Scene0"),
            None => format!(
                "farm/crops/{}-flowering.glb#Scene0",
                variety.crop.strain().model
            ),
        };
        // One tall plant with two young ones seeded about it.
        for (i, (x, z, size)) in [(0.0, 0.0, 1.8), (0.42, 0.18, 1.25), (-0.3, 0.36, 1.0)]
            .into_iter()
            .enumerate()
        {
            let spot = at + Vec2::new(x, z);
            let plant = visual::scene(
                &mut commands,
                &assets,
                model.clone(),
                Transform::from_xyz(spot.x, crate::world::relief::lift(spot.x, spot.y), spot.y)
                    .with_rotation(Quat::from_rotation_y((farm.day as usize + i) as f32 * 2.4))
                    .with_scale(Vec3::splat(size)),
                None,
            );
            commands
                .entity(plant)
                .insert((WildPlant, crate::world::Land));
        }
    }
}

/// Feeds the page the discovery card and the field notes.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wild_hud(time: Res<Time>, farm: Res<Farm>, mut written: Local<(Option<f32>, u64)>) {
    const SHOWN: f32 = 6.0;
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let find = |id| document.get_element_by_id(id);
    // The notes are only rewritten when they change. The page may not be up on the first try.
    let total: u64 = 1 + farm.wild.found.iter().map(|n| u64::from(*n)).sum::<u64>();
    if written.1 != total
        && let (Some(list), Some(count)) = (find("wild-log"), find("wild-count"))
    {
        written.1 = total;
        count.set_text_content(Some(&format!(
            "{} of {COUNT} found",
            farm.wild.discovered()
        )));
        // Fixed names and numbers only.
        let rows: String = VARIETIES
            .iter()
            .zip(farm.wild.found)
            .map(|(variety, found)| {
                let rarity = variety.rarity.name();
                if found == 0 {
                    format!("<li data-found=\"false\"><b>Unknown</b><span>{rarity}</span></li>")
                } else {
                    format!(
                        "<li data-found=\"true\"><b>{}</b><span>{rarity} · ×{found}</span></li>",
                        variety.name
                    )
                }
            })
            .collect();
        list.set_inner_html(&rows);
    }
    let Some(card) = find("farm-wild") else {
        return;
    };
    let discovery = farm
        .discovery
        .filter(|found| time.elapsed_secs() - found.at < SHOWN);
    let _ = if discovery.is_some() {
        card.remove_attribute("hidden")
    } else {
        card.set_attribute("hidden", "")
    };
    let Some(discovery) = discovery.filter(|found| written.0 != Some(found.at)) else {
        return;
    };
    written.0 = Some(discovery.at);
    let variety = &VARIETIES[discovery.variety];
    let crop = variety.crop as usize;
    let gathered = format!("+{} {} and a seed", variety.plants, variety.crop.name());
    let note = if discovery.first {
        format!("New strain · {} coins", variety.bonus)
    } else {
        String::new()
    };
    for (id, text) in [
        ("wild-name", variety.name),
        ("wild-rarity", variety.rarity.name()),
        ("wild-gathered", &gathered),
        ("wild-note", &note),
    ] {
        if let Some(element) = find(id) {
            element.set_text_content(Some(text));
        }
    }
    let _ = card.set_attribute("data-rarity", &(variety.rarity as u8).to_string());
    if let Some(art) = find("wild-art") {
        // The harvest art: three strains to a row, from the sheet's fifth row on.
        let _ = art.set_attribute(
            "style",
            &format!(
                "background-image: url(\"assets/farm/items/kush-rarity/r{:02}-c{:02}.png\")",
                crop / 3 + 5,
                crop % 3 + 1
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_variety_has_its_own_permanent_id() {
        for (i, variety) in VARIETIES.iter().enumerate() {
            assert!(variety.id.starts_with("base:"), "{}", variety.name);
            assert_eq!(variety_index(variety.id), Some(i), "{}", variety.id);
        }
    }

    #[test]
    fn finds_are_kept_by_id_and_older_lists_still_read() {
        let wild = |found: &str| {
            serde_json::from_str::<Wild>(&format!(r#"{{"found":{found},"picked":[false,false]}}"#))
        };
        // Before the specimens there were eight; the rest start empty.
        assert_eq!(
            wild("[1,2,3,4,5,6,7,8]").unwrap().found[..8],
            [1, 2, 3, 4, 5, 6, 7, 8]
        );
        let mut found = [0; COUNT];
        found[1] = 5;
        found[COUNT - 1] = 2;
        let saved = serde_json::to_string(&Wild {
            found,
            picked: [false; GROWS],
        })
        .unwrap();
        assert!(saved.contains("\"base:meadow_gold\":5"));
        assert!(saved.contains("\"base:ruby_thistle\":2"));
        assert_eq!(serde_json::from_str::<Wild>(&saved).unwrap().found, found);
        // A shorter list from an older build and a longer one from a newer build both read.
        let mut longer = vec![0; COUNT + 3];
        longer[1] = 5;
        assert_eq!(
            wild(&serde_json::to_string(&longer).unwrap())
                .unwrap()
                .found[1],
            5
        );
        longer[COUNT + 1] = 1;
        assert!(wild(&serde_json::to_string(&longer).unwrap()).is_err());
    }

    #[test]
    fn a_dropped_variety_never_gathered_does_not_spoil_the_save() {
        let load = |found: Vec<u16>| {
            serde_json::from_value::<Wild>(
                serde_json::json!({"found": found, "picked": [false, false]}),
            )
        };
        assert!(load(vec![0; COUNT + 1]).is_ok());
        let mut kept = vec![0; COUNT + 1];
        kept[COUNT] = 1;
        assert!(load(kept).is_err());
    }

    #[test]
    fn grows_move_about_on_open_ground_and_are_found_once() {
        let mut farm = Farm::default();
        let blocked: Vec<_> = SPOTS
            .into_iter()
            .filter(|&(x, z)| {
                let at = Vec2::new(x, z);
                // Out in the open: not among the beds, nor under a crown.
                !farm.walkable(at)
                    || crate::farm::in_field(at)
                    || crate::world::town::trees()
                        .iter()
                        .any(|&(x, z, ..)| at.distance(Vec2::new(x, z)) < 2.4)
            })
            .collect();
        assert!(blocked.is_empty(), "{blocked:?}");
        for day in 1..400 {
            let [a, b] = grows(day);
            assert_ne!(a.0, b.0, "day {day}");
        }
        assert!((0..COUNT).all(|v| (1..20_000).any(|day| grows(day)[0].1 == v)));
        let (at, variety) = grows(farm.day)[0];
        let crop = VARIETIES[variety].crop as usize;
        let (held, coins) = (farm.harvest[crop], farm.market.coins);
        let slot = farm.wild_near(at).unwrap();
        farm.gather_wild(slot, 0.0);
        assert_eq!(farm.harvest[crop], held + VARIETIES[variety].plants);
        assert_eq!(farm.market.coins, coins + VARIETIES[variety].bonus);
        assert_eq!(farm.wild.discovered(), 1);
        assert_eq!(farm.wild_near(at), None);
    }

    #[test]
    fn saves_from_before_the_specimens_still_load() {
        let old: Wild =
            serde_json::from_str(r#"{"found":[1,0,2,0,0,0,0,3],"picked":[false,true]}"#).unwrap();
        assert_eq!(old.found[..8], [1, 0, 2, 0, 0, 0, 0, 3]);
        assert_eq!(old.found[8..], [0; COUNT - 8]);
        let round: Wild = serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap();
        assert_eq!(round, old);
    }

    #[test]
    fn every_specimen_has_its_model() {
        for own in VARIETIES.iter().filter_map(|variety| variety.model) {
            let file = format!("{}/assets/farm/wild/{own}.glb", env!("CARGO_MANIFEST_DIR"));
            assert!(std::path::Path::new(&file).is_file(), "{file}");
        }
    }
}
