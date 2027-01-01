//! The farmer the player made, on the desktop: the rules of `assets/farm/ui/farmer-rules.js`, and
//! what `assets/farm/ui/farmer.js` keeps and tells the game.
use std::{
    collections::BTreeMap,
    fmt,
    hash::{BuildHasher, Hasher, RandomState},
    sync::{LazyLock, Mutex},
};

use serde::{
    Deserialize, Deserializer,
    de::{MapAccess, Visitor},
};
use serde_json::{Value, json};

use crate::desktop_settings;

/// Every choice by its name, as the browser saves it.
pub(crate) type Farmer = BTreeMap<String, String>;

const KEPT: &str = "orchard-farmer";
const COLORS: [&str; 6] = [
    "eyeColor",
    "hairColor",
    "topColor",
    "secondColor",
    "bottomColor",
    "shoesColor",
];
const HEAD: [&str; 9] = [
    "head", "eyes", "brows", "nose", "mouth", "cheeks", "glasses", "hair", "beard",
];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Choice {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) parts: Vec<String>,
    #[serde(default)]
    colors: BTreeMap<String, String>,
    /// The paint that the trim is, if it has one.
    pub(crate) second: Option<String>,
    /// Comes with its own skirt.
    #[serde(default)]
    pub(crate) whole: bool,
    under_hat: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct Build {
    pub(crate) id: String,
    pub(crate) name: String,
    bones: Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Choices {
    default: Farmer,
    pub(crate) builds: Vec<Build>,
    pub(crate) skins: Vec<BTreeMap<String, String>>,
    #[serde(deserialize_with = "in_order")]
    pub(crate) hair_colors: Vec<(String, String)>,
    #[serde(deserialize_with = "in_order")]
    pub(crate) eye_colors: Vec<(String, String)>,
    #[serde(deserialize_with = "in_order")]
    pub(crate) cloth_colors: Vec<(String, String)>,
    pub(crate) options: BTreeMap<String, Vec<Choice>>,
}

/// The entries of a map as they are written down.
pub(crate) fn in_order<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    from: D,
) -> Result<Vec<(String, T)>, D::Error> {
    struct Entries<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for Entries<T> {
        type Value = Vec<(String, T)>;
        fn expecting(&self, to: &mut fmt::Formatter) -> fmt::Result {
            to.write_str("a map")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut all = Vec::new();
            while let Some(entry) = map.next_entry()? {
                all.push(entry);
            }
            Ok(all)
        }
    }
    from.deserialize_map(Entries(std::marker::PhantomData))
}

pub(crate) static CHOICES: LazyLock<Choices> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/farm/people/creator.json"))
        .expect("the choices can be read")
});

pub(crate) fn is_color(code: &str) -> bool {
    code.len() == 7
        && code.starts_with('#')
        && code[1..]
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

impl Choices {
    pub(crate) fn picked<'a>(&'a self, farmer: &Farmer, kind: &str) -> &'a Choice {
        let list = &self.options[kind];
        list.iter()
            .find(|choice| choice.id == farmer[kind])
            .unwrap_or(&list[0])
    }

    /// A saved farmer. What is missing, or is no longer a choice, goes back to the first one's.
    fn read(&self, saved: &str) -> Farmer {
        let mut farmer = self.default.clone();
        let Ok(Value::Object(saved)) = serde_json::from_str(saved) else {
            return farmer;
        };
        for (key, value) in &mut farmer {
            let Some(new) = saved.get(key).and_then(Value::as_str) else {
                continue;
            };
            let known = match key.as_str() {
                "build" => self.builds.iter().any(|build| build.id == new),
                "skin" => self.skins.iter().any(|skin| skin["skin"] == new),
                color if COLORS.contains(&color) => is_color(new),
                kind => self
                    .options
                    .get(kind)
                    .is_some_and(|list| list.iter().any(|choice| choice.id == new)),
            };
            if known {
                *value = new.into();
            }
        }
        farmer
    }

    fn body(&self, farmer: &Farmer) -> BTreeMap<String, String> {
        let mut body = self
            .skins
            .iter()
            .find(|skin| skin["skin"] == farmer["skin"])
            .unwrap_or(&self.skins[0])
            .clone();
        body.remove("name");
        body.insert("hair".into(), farmer["hairColor"].clone());
        body.insert("eyes".into(), farmer["eyeColor"].clone());
        body
    }

    fn bones(&self, farmer: &Farmer) -> Value {
        let build = self.builds.iter().find(|build| build.id == farmer["build"]);
        build.map_or_else(|| json!({}), |build| build.bones.clone())
    }

    /// What the game has to dress the farmer in, or `None` for the first farmer, whose model is
    /// ready made.
    fn compose(&self, farmer: &Farmer) -> Option<Made> {
        if *farmer == self.default {
            return None;
        }
        let whole = self.picked(farmer, "top").whole;
        let mut cast = BTreeMap::new();
        for kind in self.options.keys() {
            if kind == "bottom" && whole {
                continue;
            }
            let choice = self.picked(farmer, kind);
            let mut paints = BTreeMap::new();
            match kind.as_str() {
                "top" => {
                    paints.extend(choice.colors.clone());
                    paints.insert("top".into(), farmer["topColor"].clone());
                    if let Some(second) = &choice.second {
                        paints.insert(second.clone(), farmer["secondColor"].clone());
                    }
                }
                "bottom" | "shoes" => {
                    paints.insert(kind.clone(), farmer[&format!("{kind}Color")].clone());
                }
                _ => (),
            }
            for part in &choice.parts {
                cast.insert(part.clone(), paints.clone());
            }
        }
        Some(Made {
            body: self.body(farmer),
            cast,
            bones: self.bones(farmer),
            under_hat: self.picked(farmer, "hair").under_hat.clone(),
            glasses: self.picked(farmer, "glasses").parts.clone(),
        })
    }

    /// What shows of them in a football shirt.
    fn head(&self, farmer: &Farmer) -> String {
        if *farmer == self.default {
            return String::new();
        }
        let parts: Vec<_> = HEAD
            .iter()
            .flat_map(|kind| &self.picked(farmer, kind).parts)
            .collect();
        json!({ "parts": parts, "colors": self.body(farmer), "bones": self.bones(farmer) })
            .to_string()
    }

    /// Somebody new. Beards and glasses are for the few.
    fn anyone(&self, mut random: impl FnMut() -> f64) -> Farmer {
        let mut farmer = Farmer::new();
        for key in self.default.keys() {
            let mut at = |count: usize| (random() * count as f64) as usize;
            let value = match key.as_str() {
                "build" => &self.builds[at(self.builds.len())].id,
                "skin" => &self.skins[at(self.skins.len())]["skin"],
                "eyeColor" => &self.eye_colors[at(self.eye_colors.len())].1,
                "hairColor" => &self.hair_colors[at(self.hair_colors.len())].1,
                color if COLORS.contains(&color) => {
                    &self.cloth_colors[at(self.cloth_colors.len())].1
                }
                kind => {
                    let list = &self.options[kind];
                    let plain = matches!(kind, "beard" | "glasses") && at(10) < 7;
                    let plain = plain.then(|| list.iter().find(|choice| choice.id == "none"));
                    &plain.flatten().unwrap_or(&list[at(list.len())]).id
                }
            };
            farmer.insert(key.clone(), value.clone());
        }
        farmer
    }
}

/// The farmer as the store's clothes go on them.
#[derive(Clone)]
pub(crate) struct Made {
    pub(crate) body: BTreeMap<String, String>,
    pub(crate) cast: BTreeMap<String, BTreeMap<String, String>>,
    pub(crate) bones: Value,
    pub(crate) under_hat: Option<String>,
    pub(crate) glasses: Vec<String>,
}

/// An even number from 0 up to but not including 1.
pub(crate) fn random() -> f64 {
    (RandomState::new().build_hasher().finish() >> 11) as f64 / (1_u64 << 53) as f64
}

/// What the browser's page says under `data-look` and `data-head`.
#[derive(Default)]
struct Said {
    look: String,
    head: String,
}

static SAID: Mutex<Said> = Mutex::new(Said {
    look: String::new(),
    head: String::new(),
});

pub(super) fn said(name: &str) -> String {
    let said = SAID.lock().unwrap();
    match name {
        "data-look" => said.look.clone(),
        "data-head" => said.head.clone(),
        _ => String::new(),
    }
}

pub(crate) fn current() -> Farmer {
    CHOICES.read(&desktop_settings::kept(KEPT).unwrap_or_default())
}

pub(crate) fn anyone() -> Farmer {
    CHOICES.anyone(random)
}

/// Dresses the farmer: in the store's clothes, or without them while the farmer is being made.
pub(crate) fn show(farmer: &Farmer, plain: bool) {
    let made = CHOICES.compose(farmer);
    let worn = (!plain)
        .then(|| crate::farm::store::worn(made.as_ref()))
        .flatten();
    let look = worn.or_else(|| {
        let Made {
            body, cast, bones, ..
        } = made?;
        let look = json!({ "body": body, "cast": cast, "bones": bones, "hide": [], "wear": {} });
        Some(look.to_string())
    });
    *SAID.lock().unwrap() = Said {
        look: look.unwrap_or_default(),
        head: CHOICES.head(farmer),
    };
}

/// Changes the farmer for good.
pub(crate) fn change(farmer: &Farmer) {
    show(farmer, true);
    let text = serde_json::to_string(farmer).expect("a farmer is only words");
    desktop_settings::keep(KEPT, &text);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(changes: &[(&str, &str)]) -> Farmer {
        let mut farmer = CHOICES.default.clone();
        for (key, value) in changes {
            farmer.insert((*key).into(), (*value).into());
        }
        farmer
    }

    #[test]
    fn the_first_farmer_needs_nothing_from_the_game() {
        assert!(CHOICES.compose(&CHOICES.default).is_none());
        assert_eq!(CHOICES.head(&CHOICES.default), "");
    }

    #[test]
    fn a_damaged_or_older_farmer_keeps_what_can_be_kept() {
        for saved in ["", "3", "[]", "{}", "{"] {
            assert_eq!(CHOICES.read(saved), CHOICES.default);
        }
        let saved = r##"{"hair":"locs","hairColor":"red","skin":"#123456","build":"giant","top":"gone","eyes":"cat","extra":1}"##;
        assert_eq!(
            CHOICES.read(saved),
            with(&[("hair", "locs"), ("eyes", "cat")])
        );
    }

    #[test]
    fn a_dress_leaves_no_room_for_trousers() {
        let made = CHOICES.compose(&with(&[("top", "dress")])).unwrap();
        assert!(made.cast.contains_key("top.dress"));
        assert!(made.cast.keys().all(|part| !part.starts_with("bottom.")));
    }

    #[test]
    fn somebody_new_is_always_a_farmer_who_can_be_saved() {
        for _ in 0..50 {
            let farmer = anyone();
            let saved = serde_json::to_string(&farmer).unwrap();
            assert_eq!(CHOICES.read(&saved), farmer);
        }
    }
}
