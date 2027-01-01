//! Ember Market on the desktop: the rules of `assets/farm/ui/store-rules.js`, kept under the same
//! name and in the same shape as in the browser. `hud/store.rs` draws it.
//!
//! Every change takes the kept state and keeps the new one before anything is shown, so closing
//! the game never loses or repeats a capsule.
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    character::farmer::{self, Made, in_order, is_color},
    desktop_settings,
};

const KEPT: &str = "orchard-store";
pub(crate) const RARITIES: [&str; 4] = ["common", "rare", "epic", "legendary"];

type Paints = BTreeMap<String, String>;

#[derive(Deserialize)]
pub(crate) struct Coin {
    pub(crate) many: String,
}

#[derive(Deserialize)]
struct Pull {
    price: u64,
    ten: u64,
}

#[derive(Deserialize)]
pub(crate) struct Pity {
    pub(crate) rare: u64,
    pub(crate) legendary: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Rarity {
    pub(crate) name: String,
    pub(crate) odds: f64,
    pub(crate) price: u64,
    refund: u64,
    /// Takes any colour, not only the store's dyes.
    #[serde(default)]
    pub(crate) any_color: bool,
    pub(crate) threads: u64,
}

#[derive(Deserialize)]
pub(crate) struct Pack {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) coins: u64,
}

#[derive(Deserialize)]
pub(crate) struct Slot {
    pub(crate) name: String,
    replaces: Vec<String>,
}

#[derive(Deserialize)]
pub(crate) struct Design {
    pub(crate) id: String,
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) threads: u64,
}

#[derive(Deserialize)]
struct UnderHat {
    hides: String,
    wears: String,
    colors: Paints,
}

#[derive(Deserialize)]
struct Upgrade {
    #[serde(default)]
    parts: Vec<String>,
    glow: Option<serde_json::Value>,
}

#[derive(Deserialize)]
pub(crate) struct Item {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) note: String,
    pub(crate) set: Option<String>,
    pub(crate) slot: String,
    pub(crate) rarity: String,
    parts: Vec<String>,
    pub(crate) colors: Paints,
    /// The parts that take a dye, by paint.
    #[serde(deserialize_with = "in_order")]
    pub(crate) areas: Vec<(String, String)>,
    /// Which of those take a print.
    #[serde(default)]
    pub(crate) prints: Vec<String>,
    #[serde(default)]
    upgrades: Vec<Upgrade>,
    #[serde(default)]
    covers: bool,
}

impl Item {
    pub(crate) fn steps(&self) -> usize {
        self.upgrades.len()
    }

    /// Whether a print lies otherwise on this design than on the first.
    pub(crate) fn relaid(&self, step: usize) -> bool {
        step.checked_sub(1)
            .and_then(|step| self.upgrades.get(step))
            .is_some_and(|more| !more.parts.is_empty())
    }

    fn takes(&self, area: &str) -> bool {
        self.areas.iter().any(|(paint, _)| paint == area)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Catalog {
    pub(crate) coin: Coin,
    thread: Coin,
    pull: Pull,
    pub(crate) pity: Pity,
    pub(crate) rarities: BTreeMap<String, Rarity>,
    pub(crate) packs: Vec<Pack>,
    #[serde(deserialize_with = "in_order")]
    pub(crate) slots: Vec<(String, Slot)>,
    #[serde(deserialize_with = "in_order")]
    pub(crate) sets: Vec<(String, String)>,
    #[serde(deserialize_with = "in_order")]
    pub(crate) dyes: Vec<(String, String)>,
    #[serde(deserialize_with = "in_order")]
    pub(crate) prints: Vec<(String, String)>,
    pub(crate) designs: Vec<Design>,
    under_hat: UnderHat,
    pub(crate) items: Vec<Item>,
}

pub(crate) static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/farm/store/catalog.json"))
        .expect("the catalogue can be read")
});

impl Catalog {
    pub(crate) fn item(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|item| item.id == id)
    }

    pub(crate) fn slot(&self, key: &str) -> Option<&Slot> {
        let found = self.slots.iter().find(|(slot, _)| slot == key);
        found.map(|(_, slot)| slot)
    }

    pub(crate) fn price(&self, times: u64) -> u64 {
        if times == 10 {
            self.pull.ten
        } else {
            self.pull.price * times
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct Put {
    pub(crate) print: String,
    pub(crate) color: String,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub(crate) struct Got {
    /// The last design bought, and the one in use. 0 is the first.
    pub(crate) owned: usize,
    pub(crate) on: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct State {
    version: u32,
    pub(crate) embers: u64,
    pub(crate) threads: u64,
    pub(crate) owned: Vec<String>,
    pub(crate) worn: BTreeMap<String, String>,
    #[serde(default)]
    dyes: BTreeMap<String, Paints>,
    #[serde(default)]
    prints: BTreeMap<String, BTreeMap<String, Put>>,
    #[serde(default)]
    designs: BTreeMap<String, Got>,
    pub(crate) since_rare: u64,
    pub(crate) since_legendary: u64,
    opened: u64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            version: 1,
            embers: 0,
            threads: 0,
            owned: vec![],
            worn: default_map(),
            dyes: default_map(),
            prints: default_map(),
            designs: default_map(),
            since_rare: 0,
            since_legendary: 0,
            opened: 0,
        }
    }
}

fn default_map<T>() -> BTreeMap<String, T> {
    BTreeMap::new()
}

/// What came out of one capsule.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Drop {
    pub(crate) id: String,
    /// Owned already, and turned into this many threads.
    pub(crate) again: Option<u64>,
}

/// A change, or a line for the player that says why not.
type Change<T = State> = Result<T, String>;

fn pay(purse: &mut u64, price: u64, name: &str) -> Change<()> {
    if *purse < price {
        return Err(format!("You need {} more {name}.", price - *purse));
    }
    *purse -= price;
    Ok(())
}

impl State {
    /// A saved state, or `None` if it is not one.
    fn read(text: &str) -> Option<Self> {
        let mut state: Self = serde_json::from_str(text).ok()?;
        let paints = state.dyes.values().flat_map(BTreeMap::values);
        let inks = state.prints.values().flat_map(BTreeMap::values);
        let whole = state.version == 1
            && paints
                .chain(inks.map(|put| &put.color))
                .all(|code| is_color(code))
            && state.designs.values().all(|got| got.on <= got.owned);
        if !whole {
            return None;
        }
        // An item taken out of the catalogue stays owned, in case it comes back.
        let mut seen = BTreeSet::new();
        state.owned.retain(|id| seen.insert(id.clone()));
        // One may have moved to another slot since it was put on.
        state.worn = std::mem::take(&mut state.worn)
            .into_values()
            .filter(|id| seen.contains(id))
            .filter_map(|id| Some((CATALOG.item(&id)?.slot.clone(), id)))
            .collect();
        Some(state)
    }

    pub(crate) fn owns(&self, id: &str) -> bool {
        self.owned.iter().any(|own| own == id)
    }

    pub(crate) fn wears(&self, item: &Item) -> bool {
        self.worn.get(&item.slot) == Some(&item.id)
    }

    fn own(&self, id: &str) -> Change<&'static Item> {
        let item = CATALOG.item(id).ok_or("That item is not in the store.")?;
        if !self.owns(id) {
            return Err("You do not own this yet.".into());
        }
        Ok(item)
    }

    pub(crate) fn buy(mut self, id: &str, with_threads: bool) -> Change {
        let item = CATALOG.item(id).ok_or("That item is not in the store.")?;
        if self.owns(id) {
            return Err("You already own this.".into());
        }
        let rarity = &CATALOG.rarities[&item.rarity];
        if with_threads {
            pay(&mut self.threads, rarity.threads, &CATALOG.thread.many)?;
        } else {
            pay(&mut self.embers, rarity.price, &CATALOG.coin.many)?;
        }
        self.owned.push(id.into());
        Ok(self)
    }

    /// Puts an owned item on, or takes it off if it is already worn.
    pub(crate) fn wear(mut self, id: &str) -> Change {
        let item = self.own(id)?;
        if self.wears(item) {
            self.worn.remove(&item.slot);
        } else {
            self.worn.insert(item.slot.clone(), id.into());
        }
        Ok(self)
    }

    pub(crate) fn top_up(mut self, pack: &str) -> Change {
        let pack = CATALOG.packs.iter().find(|one| one.id == pack);
        self.embers += pack.ok_or("That pack is not for sale.")?.coins;
        Ok(self)
    }

    /// Opens one capsule or ten.
    pub(crate) fn pull(
        mut self,
        times: u64,
        mut random: impl FnMut() -> f64,
    ) -> Change<(Self, Vec<Drop>)> {
        if !matches!(times, 1 | 10) {
            return Err("Open one capsule or ten.".into());
        }
        pay(&mut self.embers, CATALOG.price(times), &CATALOG.coin.many)?;
        let drops = (0..times).map(|_| self.open(&mut random)).collect();
        Ok((self, drops))
    }

    fn open(&mut self, random: &mut impl FnMut() -> f64) -> Drop {
        // The promised capsule keeps the usual odds between the rarities it can still be.
        let can = if self.since_legendary + 1 >= CATALOG.pity.legendary {
            &RARITIES[3..]
        } else if self.since_rare + 1 >= CATALOG.pity.rare {
            &RARITIES[1..]
        } else {
            &RARITIES
        };
        let odds = |key: &&str| CATALOG.rarities[*key].odds;
        let mut at = random() * can.iter().map(odds).sum::<f64>();
        let rarity = can
            .iter()
            .find(|key| {
                at -= odds(key);
                at < 0.0
            })
            .unwrap_or(&can[can.len() - 1]);
        let choices: Vec<_> = CATALOG
            .items
            .iter()
            .filter(|item| item.rarity == *rarity)
            .collect();
        let id = &choices[(random() * choices.len() as f64) as usize].id;
        let again = self.owns(id).then(|| CATALOG.rarities[*rarity].refund);
        match again {
            Some(refund) => self.threads += refund,
            None => self.owned.push(id.clone()),
        }
        self.since_rare = if *rarity == "common" {
            self.since_rare + 1
        } else {
            0
        };
        self.since_legendary = if *rarity == "legendary" {
            0
        } else {
            self.since_legendary + 1
        };
        self.opened += 1;
        Drop {
            id: id.clone(),
            again,
        }
    }

    /// An item's colours, with whatever the player dyed.
    pub(crate) fn colors(&self, item: &Item) -> Paints {
        let mut colors = item.colors.clone();
        let dyed = self.dyes.get(&item.id).into_iter().flatten();
        colors.extend(
            dyed.filter(|(paint, _)| item.takes(paint))
                .map(|(paint, code)| (paint.clone(), code.clone())),
        );
        colors
    }

    /// The prints on an item, by area.
    pub(crate) fn printed(&self, item: &Item) -> BTreeMap<String, Put> {
        let put = self.prints.get(&item.id).into_iter().flatten();
        put.filter(|(area, put)| {
            item.prints.contains(area) && CATALOG.prints.iter().any(|(id, _)| *id == put.print)
        })
        .map(|(area, put)| (area.clone(), put.clone()))
        .collect()
    }

    /// Dyes and prints an owned item. What is left out goes back to how it came.
    pub(crate) fn finish(
        mut self,
        id: &str,
        colors: &Paints,
        prints: &BTreeMap<String, Put>,
    ) -> Change {
        let item = self.own(id)?;
        let any = CATALOG.rarities[&item.rarity].any_color;
        let sold = |code: &String| {
            any && is_color(code) || CATALOG.dyes.iter().any(|(_, dye)| dye == code)
        };
        let first = |paint: &String, code: &String| item.colors.get(paint) == Some(code);
        let kept: Paints = colors
            .iter()
            .filter(|(paint, code)| item.takes(paint) && !first(paint, code))
            .map(|(paint, code)| (paint.clone(), code.clone()))
            .collect();
        if !kept
            .values()
            .chain(prints.values().map(|put| &put.color))
            .all(sold)
        {
            return Err("That dye is not in the store.".into());
        }
        if prints.keys().any(|area| !item.prints.contains(area)) {
            return Err("That part takes no print.".into());
        }
        self.dyes.remove(id);
        if !kept.is_empty() {
            self.dyes.insert(id.into(), kept);
        }
        self.prints.remove(id);
        if !prints.is_empty() {
            self.prints.insert(id.into(), prints.clone());
        }
        Ok(self)
    }

    /// How far an item is upgraded.
    pub(crate) fn design(&self, item: &Item) -> Got {
        let got = self.designs.get(&item.id).copied().unwrap_or_default();
        Got {
            owned: got.owned.min(item.steps()),
            on: got.on.min(item.steps()),
        }
    }

    /// Buys the next design of an owned item with threads, and puts it to use.
    pub(crate) fn upgrade(mut self, id: &str) -> Change {
        let item = self.own(id)?;
        let next = self.design(item).owned + 1;
        if next > item.steps() {
            return Err("There is no further design.".into());
        }
        let price = CATALOG.designs[next].threads;
        pay(&mut self.threads, price, &CATALOG.thread.many)?;
        let got = Got {
            owned: next,
            on: next,
        };
        self.designs.insert(id.into(), got);
        Ok(self)
    }

    /// Goes back to an earlier design, or forward again to one already bought.
    pub(crate) fn use_design(mut self, id: &str, on: usize) -> Change {
        let Got { owned, .. } = self.design(self.own(id)?);
        if on > owned {
            return Err("You do not own that design yet.".into());
        }
        self.designs.insert(id.into(), Got { owned, on });
        Ok(self)
    }

    /// What the game has to do to the farmer: parts to hide, and parts to add with their paints.
    fn look(&self, made: Option<&Made>) -> serde_json::Value {
        let mut hide = BTreeSet::new();
        let mut wear = BTreeMap::new();
        let mut prints = BTreeMap::new();
        let mut glow = BTreeMap::new();
        let mut cast = made.map(|made| made.cast.clone()).unwrap_or_default();
        for (slot, id) in &self.worn {
            let Some(item) = CATALOG.item(id) else {
                continue;
            };
            for part in CATALOG.slot(slot).iter().flat_map(|slot| &slot.replaces) {
                if made.is_none() {
                    hide.insert(part.clone());
                }
                let kind = part.split('.').next().unwrap_or_default();
                cast.retain(|own, _| own.split('.').next() != Some(kind));
            }
            if slot == "face" {
                let glasses = made.iter().flat_map(|made| &made.glasses);
                glasses.for_each(|own| drop(cast.remove(own)));
            }
            let more = self
                .design(item)
                .on
                .checked_sub(1)
                .and_then(|step| item.upgrades.get(step));
            let printed = self.printed(item);
            for part in item
                .parts
                .iter()
                .chain(more.iter().flat_map(|up| &up.parts))
            {
                wear.insert(part.clone(), self.colors(item));
                if !printed.is_empty() {
                    prints.insert(part.clone(), printed.clone());
                }
                if let Some(light) = more.and_then(|up| up.glow.clone()) {
                    glow.insert(part.clone(), light);
                }
            }
            if !item.covers {
                continue;
            }
            if let Some(made) = made {
                cast.retain(|own, _| !own.starts_with("hair."));
                if let Some(hair) = &made.under_hat {
                    cast.insert(hair.clone(), Paints::new());
                }
            } else {
                let under = &CATALOG.under_hat;
                hide.insert(under.hides.clone());
                wear.insert(under.wears.clone(), under.colors.clone());
            }
        }
        let mut all = json!({ "hide": hide, "wear": wear, "prints": prints, "glow": glow });
        if let Some(made) = made {
            all["body"] = json!(made.body);
            all["cast"] = json!(cast);
            all["bones"] = made.bones.clone();
        }
        all
    }
}

/// The kept state. One that cannot be read is set aside, so that it can still be rescued by hand.
pub(crate) fn current() -> State {
    let Some(text) = desktop_settings::kept(KEPT) else {
        return State::default();
    };
    State::read(&text).unwrap_or_else(|| {
        desktop_settings::keep(&format!("{KEPT}-damaged"), &text);
        desktop_settings::keep(KEPT, &serde_json::to_string(&State::default()).unwrap());
        State::default()
    })
}

/// Keeps a new state, and dresses the farmer in it.
pub(crate) fn keep(state: &State) {
    let text = serde_json::to_string(state).expect("the store's state is plain");
    desktop_settings::keep(KEPT, &text);
    farmer::show(&farmer::current(), false);
}

/// The look of the farmer with the store's clothes on, if they wear any.
pub(crate) fn worn(made: Option<&Made>) -> Option<String> {
    let state = current();
    (!state.worn.is_empty()).then(|| state.look(made).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rich() -> State {
        State {
            embers: 100_000,
            threads: 10_000,
            ..State::default()
        }
    }

    #[test]
    fn a_purchase_costs_its_price_once() {
        let item = &CATALOG.items[0];
        let price = CATALOG.rarities[&item.rarity].price;
        let state = rich().buy(&item.id, false).unwrap();
        assert_eq!(state.embers, 100_000 - price);
        assert!(state.clone().buy(&item.id, false).is_err());
        assert!(State::default().buy(&item.id, false).is_err());
        assert!(State::default().wear(&item.id).is_err());
        let worn = state.wear(&item.id).unwrap();
        assert!(worn.wears(item));
        assert!(!worn.wear(&item.id).unwrap().wears(item));
    }

    #[test]
    fn the_promised_capsules_come() {
        // The commonest capsule every time it is left to chance.
        let mut state = rich();
        let mut best = Vec::new();
        for _ in 0..CATALOG.pity.legendary {
            let (next, drops) = state.pull(1, || 0.0).unwrap();
            state = next;
            best.push(CATALOG.item(&drops[0].id).unwrap().rarity.as_str());
        }
        assert_eq!(best[9], "rare");
        assert_eq!(best.iter().filter(|key| **key == "legendary").count(), 1);
        assert_eq!(best.last(), Some(&"legendary"));
        assert!(state.threads > 10_000, "repeats become threads");
    }

    #[test]
    fn what_is_kept_reads_back_and_damage_is_noticed() {
        let item = CATALOG.items.iter().find(|item| !item.prints.is_empty());
        let item = item.unwrap();
        let state = rich().buy(&item.id, false).unwrap();
        let mut colors = state.colors(item);
        colors.insert(item.prints[0].clone(), CATALOG.dyes[3].1.clone());
        let put = Put {
            print: CATALOG.prints[0].0.clone(),
            color: CATALOG.dyes[0].1.clone(),
        };
        let prints = BTreeMap::from([(item.prints[0].clone(), put)]);
        let state = state.finish(&item.id, &colors, &prints).unwrap();
        assert_eq!(state.colors(item), colors);
        assert_eq!(state.printed(item), prints);
        let text = serde_json::to_string(&state).unwrap();
        assert_eq!(State::read(&text), Some(state));
        assert_eq!(State::read("{}"), None);
        assert_eq!(
            State::read(&text.replace("\"version\":1", "\"version\":2")),
            None
        );
    }

    #[test]
    fn a_hat_covers_the_hair_of_any_farmer() {
        let hat = CATALOG.items.iter().find(|item| item.covers).unwrap();
        let state = rich().buy(&hat.id, false).unwrap().wear(&hat.id).unwrap();
        let first = state.look(None);
        assert!(
            first["hide"]
                .as_array()
                .unwrap()
                .iter()
                .any(|part| part == "hair.swept")
        );
        let made = Made {
            body: BTreeMap::new(),
            cast: BTreeMap::from([("hair.locs".into(), Paints::new())]),
            bones: json!({}),
            under_hat: Some("hair.cropped".into()),
            glasses: vec![],
        };
        let cast = state.look(Some(&made))["cast"].clone();
        assert!(cast["hair.locs"].is_null() && !cast["hair.cropped"].is_null());
    }

    #[test]
    fn a_design_is_bought_in_order() {
        let item = CATALOG.items.iter().find(|item| item.steps() > 1).unwrap();
        let state = rich().buy(&item.id, false).unwrap();
        assert!(state.clone().use_design(&item.id, 1).is_err());
        let state = state.upgrade(&item.id).unwrap();
        assert_eq!(state.design(item), Got { owned: 1, on: 1 });
        let state = state.use_design(&item.id, 0).unwrap();
        assert_eq!(state.design(item), Got { owned: 1, on: 0 });
    }
}
