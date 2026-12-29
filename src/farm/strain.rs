//! The strain registry: what each strain is, read from the base pack's `strains.json`.
//!
//! Saves name strains by text ID (`base:blue_dream`), never by position, so the list can
//! grow without moving anyone's data. The older snake_case names (`radish`, `bean`, ...)
//! still read, and so do the plain lists that older saves kept in strain order.

use std::{fmt, marker::PhantomData, sync::OnceLock};

use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error as _, IgnoredAny, MapAccess, SeqAccess, Visitor},
    ser::SerializeMap,
};

use super::{Crop, high::Perk, species::Rarity};

const BASE_PACK: &str = include_str!("../../assets/farm/packs/base/strains.json");
/// The file layout this build reads.
const SCHEMA: u32 = 1;

#[derive(Debug)]
pub(super) struct Strain {
    /// Permanent and namespaced by pack. Saves and recipes refer to a strain by this.
    pub(super) id: &'static str,
    /// What saves from before the registry called it, so they still load.
    pub(super) legacy: &'static str,
    pub(super) name: &'static str,
    /// Stem of the model files under `assets/farm/crops`.
    pub(super) model: &'static str,
    /// Watered nights from seed to full bloom.
    pub(super) days: u8,
    /// Fewest and most plants a single seed packet grows in a bed.
    pub(super) bunch: (u8, u8),
    pub(super) seed_price: u32,
    pub(super) perk: Perk,
    pub(super) in_hand: &'static str,
    pub(super) bought: &'static str,
    /// Set for a strain that only comes from the breeding table.
    pub(super) bred: Option<Bred>,
}

#[derive(Debug)]
pub(super) struct Bred {
    pub(super) rarity: Rarity,
    /// The strain model it wears until it flowers.
    young: &'static str,
    /// The two strains most likely to give it, by ID.
    parents: [&'static str; 2],
}

impl Strain {
    /// The model of one plant at `stage`: seedling, young or flowering.
    pub(super) fn scene(&self, stage: &str) -> String {
        match &self.bred {
            Some(_) if stage == "flowering" => format!("farm/wild/{}.glb#Scene0", self.model),
            Some(bred) => format!("farm/crops/{}-{stage}.glb#Scene0", bred.young),
            None => format!("farm/crops/{}-{stage}.glb#Scene0", self.model),
        }
    }

    /// Whether `a` and `b`, either way round, are the pair that favours this strain.
    pub(super) fn springs_from(&self, a: Crop, b: Crop) -> bool {
        let pair = [a.strain().id, b.strain().id];
        self.bred
            .as_ref()
            .is_some_and(|bred| bred.parents == pair || bred.parents == [pair[1], pair[0]])
    }
}

#[derive(Deserialize)]
struct File {
    schema: u32,
    strains: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: String,
    legacy: String,
    name: String,
    model: String,
    days: u8,
    bunch: (u8, u8),
    seed_price: u32,
    perk: String,
    #[serde(default)]
    bred: Option<BredEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BredEntry {
    rarity: String,
    young: String,
    parents: [String; 2],
}

/// Strings live as long as the game, so the messages can stay `&'static str`.
fn keep(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// Reads and checks a strain file. A bad file names the entry at fault.
fn parse(text: &str) -> Result<Vec<Strain>, String> {
    let file: File = serde_json::from_str(text).map_err(|error| error.to_string())?;
    if file.schema != SCHEMA {
        return Err(format!(
            "strain file schema {} is not {SCHEMA}",
            file.schema
        ));
    }
    let mut strains = Vec::<Strain>::new();
    for entry in file.strains {
        let at = entry.id.clone();
        let fail = |why: &str| Err(format!("strain {at}: {why}"));
        let Some((pack, name)) = entry.id.split_once(':') else {
            return fail("the id must look like pack:name");
        };
        let tidy = |part: &str| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        };
        if !tidy(pack) || !tidy(name) {
            return fail("ids use lowercase letters, digits and underscores");
        }
        if entry.days == 0 || entry.bunch.0 == 0 || entry.bunch.0 > entry.bunch.1 {
            return fail("days and bunch must be at least one, smallest first");
        }
        let Some(perk) = Perk::from_key(&entry.perk) else {
            return fail("unknown perk");
        };
        if strains
            .iter()
            .any(|seen| seen.id == entry.id || seen.legacy == entry.id || seen.id == entry.legacy)
            || entry.id == entry.legacy
        {
            return fail("id or legacy name used twice");
        }
        if strains.iter().any(|seen| seen.legacy == entry.legacy) {
            return fail("legacy name used twice");
        }
        let bred = match entry.bred {
            None => None,
            Some(bred) => {
                let Some(rarity) = [Rarity::Rare, Rarity::Epic, Rarity::Legendary]
                    .into_iter()
                    .find(|rarity| rarity.name().eq_ignore_ascii_case(&bred.rarity))
                else {
                    return fail("a bred strain is rare, epic or legendary");
                };
                // Parents come first in the list, so no strain can lead back to itself.
                if bred.parents[0] == bred.parents[1]
                    || !bred
                        .parents
                        .iter()
                        .all(|id| strains.iter().any(|seen| seen.id == id))
                {
                    return fail("needs two different parents listed before it");
                }
                Some(Bred {
                    rarity,
                    young: keep(bred.young),
                    parents: bred.parents.map(keep),
                })
            }
        };
        strains.push(Strain {
            id: keep(entry.id),
            legacy: keep(entry.legacy),
            name: keep(entry.name.clone()),
            model: keep(entry.model),
            days: entry.days,
            bunch: entry.bunch,
            seed_price: entry.seed_price,
            perk,
            in_hand: keep(format!("{} seed in hand.", entry.name)),
            bought: keep(format!("{} seed purchased.", entry.name)),
            bred,
        });
    }
    Ok(strains)
}

/// Every strain the game knows, in the order of `Crop`.
pub(super) fn all() -> &'static [Strain] {
    static STRAINS: OnceLock<Vec<Strain>> = OnceLock::new();
    STRAINS.get_or_init(|| {
        let strains = parse(BASE_PACK).unwrap_or_else(|why| panic!("the base strains: {why}"));
        assert_eq!(
            strains.len(),
            Crop::COUNT,
            "the base pack must list exactly the strains `Crop` names"
        );
        strains
    })
}

/// A strain by its ID, or by the name older saves used.
pub(super) fn index_of(key: &str) -> Option<usize> {
    all()
        .iter()
        .position(|strain| strain.id == key || strain.legacy == key)
}

/// A table written under each key and read back by key, so its place in the list never
/// matters. Older saves wrote a plain list in order, which still reads: it may be shorter
/// than today's (strains added since) and may not name any that no longer exist.
pub(super) fn write_keyed<S: Serializer, T: Serialize>(
    keys: impl Iterator<Item = &'static str>,
    items: &[T],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut map = serializer.serialize_map(Some(items.len()))?;
    for (key, item) in keys.zip(items) {
        map.serialize_entry(key, item)?;
    }
    map.end()
}

pub(super) fn read_keyed<'de, D, T, const N: usize>(
    deserializer: D,
    index_of: fn(&str) -> Option<usize>,
) -> Result<[T; N], D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Copy + Default + PartialEq,
{
    struct Table<T, const N: usize>(fn(&str) -> Option<usize>, PhantomData<T>);

    impl<'de, T, const N: usize> Visitor<'de> for Table<T, N>
    where
        T: Deserialize<'de> + Copy + Default + PartialEq,
    {
        type Value = [T; N];

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("a table by id, or a list in the old order")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut items = [T::default(); N];
            let mut count = 0;
            while let Some(item) = seq.next_element::<T>()? {
                if count < N {
                    items[count] = item;
                } else if item != T::default() {
                    // Entries for strains that are gone are fine only while empty.
                    return Err(A::Error::custom("more entries than strains"));
                }
                count += 1;
            }
            if count == 0 {
                return Err(A::Error::custom("no entries"));
            }
            Ok(items)
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut items = [T::default(); N];
            while let Some(key) = map.next_key::<String>()? {
                match (self.0)(&key).filter(|&index| index < N) {
                    Some(index) => items[index] = map.next_value()?,
                    // From a pack this build lacks.
                    None => {
                        map.next_value::<IgnoredAny>()?;
                    }
                }
            }
            Ok(items)
        }
    }

    deserializer.deserialize_any(Table::<T, N>(index_of, PhantomData))
}

/// For a field holding one value per strain: `#[serde(with = "...strain::by_strain")]`.
pub(crate) mod by_strain {
    use super::*;

    pub(crate) fn serialize<S: Serializer, T: Serialize>(
        items: &[T; Crop::COUNT],
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        write_keyed(all().iter().map(|strain| strain.id), items, serializer)
    }

    pub(crate) fn deserialize<'de, D, T>(deserializer: D) -> Result<[T; Crop::COUNT], D::Error>
    where
        D: Deserializer<'de>,
        T: Deserialize<'de> + Copy + Default + PartialEq,
    {
        read_keyed(deserializer, index_of)
    }
}

#[cfg(test)]
mod tests {
    use super::{super::sold, *};

    #[test]
    fn the_base_pack_matches_the_crop_list() {
        let order = [
            ("radish", "Blue Dream"),
            ("bean", "Acapulco Gold"),
            ("tomato", "Purple Haze"),
            ("tide_citrus", "Sour Diesel"),
            ("berry_hollow", "Strawberry Cough"),
            ("pine_ridge", "OG Kush"),
            ("filipino", "Cedar Haze"),
            ("hang_krarok", "Hang Krarok"),
            ("pale_laurel", "Pale Laurel"),
            ("teal_lantern", "Teal Lantern"),
            ("honey_crown", "Honey Crown"),
            ("lemon_grove", "Lemon Grove"),
            ("ember_marigold", "Ember Marigold"),
            ("orchid_dusk", "Orchid Dusk"),
            ("firecracker", "Firecracker"),
            ("glacier", "Glacier"),
            ("royal_violet", "Royal Violet"),
            ("midnight_indigo", "Midnight Indigo"),
            ("ruby_thistle", "Ruby Thistle"),
        ];
        assert_eq!(all().len(), Crop::COUNT);
        for (crop, (legacy, name)) in Crop::ALL.into_iter().zip(order) {
            assert_eq!(crop.strain().legacy, legacy);
            assert_eq!(crop.name(), name);
            assert_eq!(index_of(crop.strain().id), Some(crop as usize));
            assert_eq!(index_of(legacy), Some(crop as usize));
            // Only the strains past the ones on sale are bred, and every stage has a model.
            assert_eq!(crop.strain().bred.is_some(), crop as usize >= Crop::SOLD);
            for stage in ["seedling", "young", "flowering"] {
                let scene = crop.strain().scene(stage);
                let file = format!("assets/{}", scene.trim_end_matches("#Scene0"));
                assert!(std::path::Path::new(&file).is_file(), "{file}");
            }
        }
    }

    #[test]
    fn a_bad_strain_file_says_which_entry_is_wrong() {
        let good = r#"{"schema":1,"pack":"x","strains":[
            {"id":"x:a","legacy":"a","name":"A","model":"m","days":2,"bunch":[1,2],"seed_price":1,"perk":"sight"}]}"#;
        assert_eq!(parse(good).unwrap().len(), 1);
        for (from, to, why) in [
            ("\"x:a\"", "\"a\"", "pack:name"),
            ("\"x:a\"", "\"X:a\"", "lowercase"),
            ("\"days\":2", "\"days\":0", "at least one"),
            ("[1,2]", "[3,2]", "smallest first"),
            ("sight", "dizzy", "unknown perk"),
            ("\"schema\":1", "\"schema\":2", "schema"),
            ("\"seed_price\":1", "\"seed_price\":1,\"oops\":1", "oops"),
            (
                "\"seed_price\":1",
                "\"seed_price\":1,\"bred\":{\"rarity\":\"rare\",\"young\":\"m\",\"parents\":[\"x:a\",\"x:b\"]}",
                "two different parents",
            ),
        ] {
            let error = parse(&good.replace(from, to)).err().unwrap();
            assert!(error.contains(why), "{error} should mention {why}");
        }
        let twice = good.replace("]}", ",{\"id\":\"x:a\",\"legacy\":\"b\",\"name\":\"B\",\"model\":\"m\",\"days\":1,\"bunch\":[1,1],\"seed_price\":1,\"perk\":\"speed\"}]}");
        assert!(parse(&twice).unwrap_err().contains("used twice"));
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Pouch(#[serde(with = "by_strain")] [u32; Crop::COUNT]);

    #[test]
    fn a_table_is_written_by_id_and_read_back() {
        let pouch = Pouch(sold([3, 2, 2, 0, 0, 0, 0, 9]));
        let text = serde_json::to_string(&pouch).unwrap();
        assert!(text.contains("\"base:blue_dream\":3") && text.contains("\"base:hang_krarok\":9"));
        assert_eq!(serde_json::from_str::<Pouch>(&text).unwrap(), pouch);
    }

    #[test]
    fn older_lists_and_names_still_read() {
        let old = |text: &str| serde_json::from_str::<Pouch>(text).unwrap().0;
        // Versions 1-5 kept three strains, 6-8 kept six, later ones eight.
        assert_eq!(old("[4,5,6]"), sold([4, 5, 6, 0, 0, 0, 0, 0]));
        assert_eq!(old("[1,2,3,4,5,6]"), sold([1, 2, 3, 4, 5, 6, 0, 0]));
        assert_eq!(old("[1,2,3,4,5,6,7,8]"), sold([1, 2, 3, 4, 5, 6, 7, 8]));
        // A list from a build with strains this one lacks is fine while they are empty.
        let mut longer = vec![0; Crop::COUNT + 2];
        longer[0] = 4;
        let list = |items: &[u32]| serde_json::to_string(items).unwrap();
        assert_eq!(old(&list(&longer)), sold([4, 0, 0, 0, 0, 0, 0, 0]));
        longer[Crop::COUNT + 1] = 1;
        assert!(serde_json::from_str::<Pouch>(&list(&longer)).is_err());
        assert!(serde_json::from_str::<Pouch>("[]").is_err());
        // The names saves used before IDs, and strains from a pack this build lacks.
        assert_eq!(
            old(r#"{"bean":7,"base:og_kush":2,"winter:frost_crown":99}"#),
            sold([0, 7, 0, 0, 0, 2, 0, 0])
        );
    }
}
