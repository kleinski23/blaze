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
    pub(super) legacy: Option<&'static str>,
    pub(super) name: &'static str,
    pub(super) rarity: Rarity,
    /// Stem of the model files under `assets/farm/crops`, or, for a strain that is `like`
    /// another, of its flowering plant under `assets/farm/wild`.
    model: &'static str,
    /// The strain it looks like until it flowers, by its place in the list.
    pub(super) like: Option<usize>,
    /// The cross that makes it, and how often in a hundred. Either can be the mother.
    pub(super) recipe: Option<Recipe>,
    /// Watered nights from seed to full bloom.
    pub(super) days: u8,
    /// Fewest and most plants a single seed packet grows in a bed.
    pub(super) bunch: (u8, u8),
    /// What the greenhouse asks for a seed. Bred strains are not sold there.
    pub(super) seed_price: Option<u32>,
    /// Coins for one loose plant.
    pub(super) price: u64,
    pub(super) perk: Perk,
    pub(super) tasting: &'static str,
    pub(super) in_hand: &'static str,
    pub(super) bought: &'static str,
    pub(super) bred: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Recipe {
    pub(super) parents: [usize; 2],
    pub(super) chance: u8,
}

impl Strain {
    /// The model it wears at a stage: `seedling`, `young` or `flowering`.
    pub(super) fn plant(&self, stage: &str) -> String {
        match self.like {
            Some(_) if stage == "flowering" => format!("farm/wild/{}.glb#Scene0", self.model),
            like => {
                let model = like.map_or(self.model, |like| all()[like].model);
                format!("farm/crops/{model}-{stage}.glb#Scene0")
            }
        }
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
    legacy: Option<String>,
    name: String,
    rarity: String,
    model: String,
    like: Option<String>,
    parents: Option<[String; 2]>,
    chance: Option<u8>,
    days: u8,
    bunch: (u8, u8),
    seed_price: Option<u32>,
    price: u64,
    perk: String,
    tasting: String,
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
        let Some(rarity) = Rarity::from_name(&entry.rarity) else {
            return fail("unknown rarity");
        };
        let legacy = entry.legacy.as_deref();
        if strains.iter().any(|seen| {
            seen.id == entry.id
                || seen.legacy == Some(entry.id.as_str())
                || legacy.is_some_and(|name| seen.id == name || seen.legacy == Some(name))
        }) || legacy == Some(entry.id.as_str())
        {
            return fail("id or legacy name used twice");
        }
        // Only strains listed above count, so a strain can never descend from itself.
        let earlier = |id: &str| strains.iter().position(|seen| seen.id == id);
        let like = match &entry.like {
            None => None,
            Some(id) => match earlier(id) {
                Some(at) if strains[at].like.is_none() => Some(at),
                _ => return fail("like must name an earlier strain with models of its own"),
            },
        };
        let recipe = match (&entry.parents, entry.chance) {
            (None, None) => None,
            (Some([one, other]), Some(chance @ 1..=100)) => match (earlier(one), earlier(other)) {
                (Some(one), Some(other)) if one != other => Some(Recipe {
                    parents: [one, other],
                    chance,
                }),
                _ => return fail("parents must be two different strains listed before it"),
            },
            _ => return fail("parents need a chance from 1 to 100, and a chance needs parents"),
        };
        if recipe.is_none() && entry.seed_price.is_none() {
            return fail("nothing sells it and no cross makes it");
        }
        if let Some(recipe) = recipe {
            let same = |seen: &Strain| {
                seen.recipe
                    .is_some_and(|other| recipe.parents.iter().all(|p| other.parents.contains(p)))
            };
            if strains.iter().any(same) {
                return fail("another strain has the same parents");
            }
        }
        strains.push(Strain {
            id: keep(entry.id),
            legacy: entry.legacy.map(keep),
            name: keep(entry.name.clone()),
            rarity,
            model: keep(entry.model),
            like,
            recipe,
            days: entry.days,
            bunch: entry.bunch,
            seed_price: entry.seed_price,
            price: entry.price,
            perk,
            tasting: keep(format!("{}: {}", entry.name, entry.tasting)),
            bred: keep(format!(
                "A new strain: {}! Its seeds are in your pouch.",
                entry.name
            )),
            in_hand: keep(format!("{} seed in hand.", entry.name)),
            bought: keep(format!("{} seed purchased.", entry.name)),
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
        .position(|strain| strain.id == key || strain.legacy == Some(key))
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

/// A table with the eight strains on sale as given, and none of the bred ones.
#[cfg(test)]
pub(super) fn first(eight: [u32; 8]) -> [u32; Crop::COUNT] {
    std::array::from_fn(|i| eight.get(i).copied().unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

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
        ];
        assert_eq!(all().len(), Crop::COUNT);
        assert!(
            all()[order.len()..]
                .iter()
                .all(|bred| bred.legacy.is_none())
        );
        for (crop, (legacy, name)) in Crop::ALL.into_iter().zip(order) {
            assert_eq!(crop.strain().legacy, Some(legacy));
            assert_eq!(crop.name(), name);
            assert_eq!(index_of(crop.strain().id), Some(crop as usize));
            assert_eq!(index_of(legacy), Some(crop as usize));
        }
    }

    #[test]
    fn a_bad_strain_file_says_which_entry_is_wrong() {
        let good = r#"{"schema":1,"pack":"x","strains":[
            {"id":"x:a","legacy":"a","name":"A","rarity":"Common","model":"m","days":2,"bunch":[1,2],"seed_price":1,"price":1,"perk":"sight","tasting":"t."}]}"#;
        assert_eq!(parse(good).unwrap().len(), 1);
        for (from, to, why) in [
            ("\"x:a\"", "\"a\"", "pack:name"),
            ("\"x:a\"", "\"X:a\"", "lowercase"),
            ("\"days\":2", "\"days\":0", "at least one"),
            ("[1,2]", "[3,2]", "smallest first"),
            ("sight", "dizzy", "unknown perk"),
            ("Common", "Shiny", "unknown rarity"),
            ("\"seed_price\":1,", "", "nothing sells it"),
            ("\"price\":1,", "\"price\":1,\"chance\":5,", "needs parents"),
            (
                "\"price\":1,",
                "\"price\":1,\"chance\":5,\"parents\":[\"x:a\",\"x:b\"],",
                "listed before",
            ),
            ("\"schema\":1", "\"schema\":2", "schema"),
            ("\"seed_price\":1", "\"seed_price\":1,\"oops\":1", "oops"),
        ] {
            let error = parse(&good.replace(from, to)).err().unwrap();
            assert!(error.contains(why), "{error} should mention {why}");
        }
        let twice = good.replace("]}", ",{\"id\":\"x:a\",\"legacy\":\"b\",\"name\":\"B\",\"rarity\":\"Common\",\"model\":\"m\",\"days\":1,\"bunch\":[1,1],\"seed_price\":1,\"price\":1,\"perk\":\"speed\",\"tasting\":\"t.\"}]}");
        assert!(parse(&twice).unwrap_err().contains("used twice"));
    }

    #[test]
    fn a_bred_strain_has_its_models_and_is_at_most_a_step_above_its_parents() {
        for strain in all() {
            for stage in ["seedling", "young", "flowering"] {
                let model = strain.plant(stage);
                let file = format!(
                    "{}/assets/{}",
                    env!("CARGO_MANIFEST_DIR"),
                    model.trim_end_matches("#Scene0")
                );
                assert!(std::path::Path::new(&file).is_file(), "{file}");
            }
            if let Some(recipe) = strain.recipe {
                let best = recipe.parents.map(|p| all()[p].rarity as u8);
                let best = best[0].max(best[1]);
                // Nothing is Uncommon yet, so the first step from Common is to Rare.
                assert!(strain.rarity as u8 <= (best + 1).max(2), "{}", strain.id);
                assert!(strain.rarity as u8 > best, "{}", strain.id);
            }
        }
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Pouch(#[serde(with = "by_strain")] [u32; Crop::COUNT]);

    #[test]
    fn a_table_is_written_by_id_and_read_back() {
        let pouch = Pouch(first([3, 2, 2, 0, 0, 0, 0, 9]));
        let text = serde_json::to_string(&pouch).unwrap();
        assert!(text.contains("\"base:blue_dream\":3") && text.contains("\"base:hang_krarok\":9"));
        assert_eq!(serde_json::from_str::<Pouch>(&text).unwrap(), pouch);
    }

    #[test]
    fn older_lists_and_names_still_read() {
        let old = |text: &str| serde_json::from_str::<Pouch>(text).unwrap().0;
        // Versions 1-5 kept three strains, 6-8 kept six, later ones eight.
        assert_eq!(old("[4,5,6]"), first([4, 5, 6, 0, 0, 0, 0, 0]));
        assert_eq!(old("[1,2,3,4,5,6]"), first([1, 2, 3, 4, 5, 6, 0, 0]));
        assert_eq!(old("[1,2,3,4,5,6,7,8]"), first([1, 2, 3, 4, 5, 6, 7, 8]));
        // A list from a build with strains this one lacks is fine while they are empty.
        let longer = |last: u32| {
            let mut list = first([1, 2, 3, 4, 5, 6, 7, 8]).to_vec();
            list.extend([0, last]);
            serde_json::to_string(&list).unwrap()
        };
        assert_eq!(old(&longer(0)), first([1, 2, 3, 4, 5, 6, 7, 8]));
        assert!(serde_json::from_str::<Pouch>(&longer(1)).is_err());
        assert!(serde_json::from_str::<Pouch>("[]").is_err());
        // The names saves used before IDs, and strains from a pack this build lacks.
        assert_eq!(
            old(r#"{"bean":7,"base:og_kush":2,"winter:frost_crown":99}"#),
            first([0, 7, 0, 0, 0, 2, 0, 0])
        );
    }
}
