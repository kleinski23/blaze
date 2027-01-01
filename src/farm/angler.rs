//! The Fishing panel: a summary of everything landed, the species library sorted by rarity,
//! the fishing level, and achievements. Everything is worked out from the saved journal, so
//! past catches count.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use super::{
    Farm,
    species::{COUNT, Rarity, SPECIES},
};

/// A fish this heavy or more earns the heavyweight achievement, and the second the sea monster.
const HEAVY: u32 = 50_000;
const MONSTER: u32 = 150_000;
/// Every rarity, rarest last.
pub(super) const RARITIES: [Rarity; 5] = [
    Rarity::Common,
    Rarity::Uncommon,
    Rarity::Rare,
    Rarity::Epic,
    Rarity::Legendary,
];
/// The waters by name, in `Species::waters` order.
const WATERS: [&str; 4] = ["Shore", "Coastal", "Offshore", "Deep"];

/// Which shelf of the achievement list one belongs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Group {
    Catches,
    Rarities,
    Waters,
    Trophies,
}

impl Group {
    pub(super) const ALL: [Self; 4] = [Self::Catches, Self::Rarities, Self::Waters, Self::Trophies];

    pub(super) fn name(self) -> &'static str {
        ["Catches", "Rarity", "Waters", "Trophies"][self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Achievement {
    pub(super) name: &'static str,
    pub(super) goal: &'static str,
    pub(super) group: Group,
    pub(super) have: u32,
    pub(super) need: u32,
}

impl Achievement {
    pub(super) fn done(&self) -> bool {
        self.have >= self.need
    }

    /// How far along, from 0 to 1.
    pub(super) fn share(&self) -> f32 {
        self.have as f32 / self.need.max(1) as f32
    }
}

/// The headline numbers at the top of the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Summary {
    pub(super) landed: u32,
    pub(super) species: u32,
    /// The heaviest fish ever landed, as its species and grams.
    pub(super) biggest: Option<(usize, u32)>,
    /// The rarest kind ever landed.
    pub(super) rarest: Option<usize>,
    /// Fish in the basket, not sold yet.
    pub(super) basket: u32,
}

/// Where a species sits in `SPECIES`.
fn index(name: &str) -> usize {
    SPECIES
        .iter()
        .position(|fish| fish.name == name)
        .unwrap_or_else(|| panic!("no species called {name}"))
}

impl Farm {
    /// How many species have been landed at least once.
    pub(super) fn species_caught(&self) -> u32 {
        self.waters.caught.iter().filter(|n| **n > 0).count() as u32
    }

    /// Caught and total, among the species that pass `keep`.
    fn caught_where(&self, keep: impl Fn(usize) -> bool) -> (u32, u32) {
        (0..COUNT)
            .filter(|i| keep(*i))
            .fold((0, 0), |(have, all), i| {
                (have + u32::from(self.waters.caught[i] > 0), all + 1)
            })
    }

    /// Caught and total, among the species of one rarity.
    pub(super) fn caught_of(&self, rarity: Rarity) -> (u32, u32) {
        self.caught_where(|i| SPECIES[i].rarity == rarity)
    }

    pub(super) fn summary(&self) -> Summary {
        let caught = |i: &usize| self.waters.caught[*i] > 0;
        Summary {
            landed: self.landed_fish(),
            species: self.species_caught(),
            biggest: (0..COUNT)
                .filter(caught)
                .map(|i| (i, self.waters.best[i]))
                .filter(|(_, grams)| *grams > 0)
                .max_by_key(|(_, grams)| *grams),
            rarest: (0..COUNT)
                .filter(caught)
                .max_by_key(|i| (SPECIES[*i].rarity as u8, SPECIES[*i].price)),
            basket: self.waters.basket.iter().sum(),
        }
    }

    pub(super) fn achievements(&self) -> Vec<Achievement> {
        use Group::*;
        let landed = self.landed_fish();
        let caught = |name| u32::from(self.waters.caught[index(name)] > 0);
        let over = |grams| u32::from(self.waters.best.iter().any(|best| *best >= grams));
        let water = |w: usize| self.caught_where(|i| SPECIES[i].waters[w]);
        let feat = |name, goal, group, have: u32, need| Achievement {
            name,
            goal,
            group,
            have: have.min(need),
            need,
        };
        let all = |name, goal, group, (have, need): (u32, u32)| feat(name, goal, group, have, need);
        vec![
            feat("First catch", "Land your first fish", Catches, landed, 1),
            feat("Ten in the basket", "Land 10 fish", Catches, landed, 10),
            feat("Fifty strong", "Land 50 fish", Catches, landed, 50),
            feat("Old salt", "Land 100 fish", Catches, landed, 100),
            feat("Harbour legend", "Land 500 fish", Catches, landed, 500),
            feat("Thousand hooks", "Land 1,000 fish", Catches, landed, 1_000),
            all(
                "Every common",
                "Land every common species",
                Rarities,
                self.caught_of(Rarity::Common),
            ),
            all(
                "Every uncommon",
                "Land every uncommon species",
                Rarities,
                self.caught_of(Rarity::Uncommon),
            ),
            all(
                "Every rare",
                "Land every rare species",
                Rarities,
                self.caught_of(Rarity::Rare),
            ),
            all(
                "Every epic",
                "Land every epic species",
                Rarities,
                self.caught_of(Rarity::Epic),
            ),
            all(
                "Living legends",
                "Land every legendary species",
                Rarities,
                self.caught_of(Rarity::Legendary),
            ),
            all(
                "Shore keeper",
                "Land every fish found from the shore",
                Waters,
                water(0),
            ),
            all(
                "Coastal charts",
                "Land every coastal fish",
                Waters,
                water(1),
            ),
            all("Open water", "Land every offshore fish", Waters, water(2)),
            all(
                "Into the deep",
                "Land every deep-water fish",
                Waters,
                water(3),
            ),
            feat(
                "Heavyweight",
                "Land a fish of 50 kg or more",
                Trophies,
                over(HEAVY),
                1,
            ),
            feat(
                "Sea monster",
                "Land a fish of 150 kg or more",
                Trophies,
                over(MONSTER),
                1,
            ),
            feat(
                "Golden koi",
                "Land a golden koi",
                Trophies,
                caught("Golden koi"),
                1,
            ),
            feat(
                "Blue marlin",
                "Land a blue marlin",
                Trophies,
                caught("Blue marlin"),
                1,
            ),
            feat(
                "Master angler",
                "Reach fishing level 5",
                Trophies,
                u32::from(self.fishing_level()),
                5,
            ),
            all(
                "Complete log",
                "Land every species",
                Trophies,
                (self.species_caught(), COUNT as u32),
            ),
        ]
    }
}

/// Kilograms to one place, or grams for the smallest fish.
pub(super) fn weight(grams: u32) -> String {
    if grams < 1_000 {
        format!("{grams} g")
    } else {
        format!("{:.1} kg", grams as f32 / 1000.0)
    }
}

/// Where a species can be caught, such as `Shore · Coastal`.
pub(super) fn found_in(species: usize) -> String {
    WATERS
        .iter()
        .zip(SPECIES[species].waters)
        .filter(|(_, lives)| *lives)
        .map(|(name, _)| *name)
        .collect::<Vec<_>>()
        .join(" · ")
}

/// Feeds the page the Fishing panel, rewriting it only when the journal changes.
#[cfg(target_arch = "wasm32")]
pub(crate) fn angler_hud(farm: bevy::prelude::Res<Farm>, mut written: bevy::prelude::Local<u64>) {
    use std::fmt::Write;
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    // Anything the panel shows moves one of these.
    let key = farm
        .waters
        .caught
        .iter()
        .chain(farm.waters.best.iter())
        .chain(farm.waters.basket.iter())
        .fold(u64::from(farm.dev) + 1, |sum, n| {
            sum.wrapping_mul(31).wrapping_add(u64::from(*n))
        });
    if *written == key {
        return;
    }
    let find = |id: &str| document.get_element_by_id(id);
    let (Some(library), Some(feats)) = (find("angler-species"), find("angler-feats")) else {
        return;
    };
    *written = key;
    let text = |id: &str, value: &str| {
        if let Some(element) = find(id) {
            element.set_text_content(Some(value));
        }
    };
    let summary = farm.summary();
    let level = farm.fishing_level();
    let landed = summary.landed;
    text(
        "angler-level",
        &match farm.next_fishing_level_at() {
            Some(at) => format!(
                "Level {level} · {} more fish to level {}",
                at - landed.min(at),
                level + 1
            ),
            None => format!("Level {level} · top level"),
        },
    );
    if let Some(meter) = find("angler-progress") {
        let (value, max) = farm
            .next_fishing_level_at()
            .map_or((1, 1), |at| (landed, at));
        let _ = meter.set_attribute("max", &max.to_string());
        let _ = meter.set_attribute("value", &value.to_string());
    }
    text("angler-landed", &landed.to_string());
    text("angler-found", &format!("{}/{COUNT}", summary.species));
    text("angler-basket", &summary.basket.to_string());
    text(
        "angler-biggest",
        &summary.biggest.map_or("—".into(), |(i, grams)| {
            format!("{} · {}", SPECIES[i].name, weight(grams))
        }),
    );
    text(
        "angler-rarest",
        &summary.rarest.map_or("—".into(), |i| {
            format!("{} · {}", SPECIES[i].name, SPECIES[i].rarity.name())
        }),
    );
    // The rarity chips and the library, a shelf per rarity. Fixed names and numbers only.
    let mut shelves = String::new();
    for rarity in RARITIES {
        let r = rarity as u8;
        let (have, all) = farm.caught_of(rarity);
        text(&format!("angler-r{r}"), &format!("{have}/{all}"));
        let _ = write!(
            shelves,
            "<section data-rarity=\"{r}\"><h4>{name}<span>{have} of {all}</span></h4><ul>",
            name = rarity.name(),
        );
        for (i, fish) in SPECIES
            .iter()
            .enumerate()
            .filter(|(_, fish)| fish.rarity == rarity)
        {
            let caught = farm.waters.caught[i];
            let art = format!("assets/farm/icons/catch/{}.webp?v=6", fish.portrait);
            let waters = found_in(i);
            if caught == 0 {
                let _ = write!(
                    shelves,
                    "<li data-caught=\"false\" title=\"Not caught yet · lives {waters}\"><img src=\"{art}\" alt=\"\" loading=\"lazy\"><b>???</b><span>{waters}</span></li>",
                );
            } else {
                let best = farm.waters.best[i];
                let day = farm.waters.best_day[i];
                let heaviest = if best > 0 { weight(best) } else { "—".into() };
                let when = if day > 0 {
                    format!("Record on day {day}")
                } else {
                    String::new()
                };
                let _ = write!(
                    shelves,
                    "<li data-caught=\"true\" title=\"{name} · grows {low} to {high} · lives {waters}\"><img src=\"{art}\" alt=\"\" loading=\"lazy\"><b>{name}</b><span>×{caught} · best {heaviest}</span><small>{when}</small></li>",
                    name = fish.name,
                    low = weight(fish.grams.0),
                    high = weight(fish.grams.1),
                );
            }
        }
        shelves.push_str("</ul></section>");
    }
    library.set_inner_html(&shelves);
    // Achievements: the closest few first, then a shelf per group, done ones last.
    let achievements = farm.achievements();
    let done = achievements.iter().filter(|a| a.done()).count();
    text(
        "angler-feat-count",
        &format!("{done} of {}", achievements.len()),
    );
    let row = |rows: &mut String, feat: &Achievement| {
        let _ = write!(
            rows,
            "<li data-done=\"{done}\"><b>{name}</b><span>{goal}</span><progress max=\"{need}\" value=\"{have}\" aria-label=\"{name}\"></progress><small>{have}/{need}</small></li>",
            done = feat.done(),
            name = feat.name,
            goal = feat.goal,
            need = feat.need,
            have = feat.have,
        );
    };
    let mut rows = String::new();
    let mut next: Vec<&Achievement> = achievements.iter().filter(|a| !a.done()).collect();
    next.sort_by(|a, b| b.share().total_cmp(&a.share()));
    if !next.is_empty() {
        rows.push_str("<section class=\"next\"><h4>Next up</h4><ul>");
        for feat in next.iter().take(3) {
            row(&mut rows, feat);
        }
        rows.push_str("</ul></section>");
    }
    for group in Group::ALL {
        let mut shelf: Vec<&Achievement> =
            achievements.iter().filter(|a| a.group == group).collect();
        shelf.sort_by_key(|a| a.done());
        let finished = shelf.iter().filter(|a| a.done()).count();
        let _ = write!(
            rows,
            "<details><summary>{name}<span>{finished} of {all}</span></summary><ul>",
            name = group.name(),
            all = shelf.len(),
        );
        for feat in shelf {
            row(&mut rows, feat);
        }
        rows.push_str("</ul></details>");
    }
    feats.set_inner_html(&rows);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named<'a>(feats: &'a [Achievement], name: &str) -> &'a Achievement {
        feats.iter().find(|a| a.name == name).expect(name)
    }

    #[test]
    fn a_new_farm_has_nothing_yet() {
        let farm = Farm::default();
        let feats = farm.achievements();
        assert!(feats.iter().all(|a| !a.done() && a.need > 0));
        let summary = farm.summary();
        assert_eq!((summary.landed, summary.species), (0, 0));
        assert_eq!((summary.biggest, summary.rarest), (None, None));
    }

    #[test]
    fn past_catches_count_toward_achievements() {
        let mut farm = Farm::default();
        farm.waters.caught[index("Perch")] = 7;
        farm.waters.caught[index("Blue marlin")] = 1;
        farm.waters.best[index("Blue marlin")] = 120_000;
        farm.waters.caught[index("Golden koi")] = 2;
        let feats = farm.achievements();
        assert!(named(&feats, "First catch").done());
        assert_eq!(named(&feats, "Ten in the basket").have, 10);
        assert!(named(&feats, "Ten in the basket").done());
        assert!(!named(&feats, "Old salt").done());
        assert!(named(&feats, "Heavyweight").done());
        assert!(!named(&feats, "Sea monster").done());
        assert!(named(&feats, "Blue marlin").done());
        assert!(named(&feats, "Golden koi").done());
        let legends = named(&feats, "Living legends");
        assert_eq!((legends.have, legends.done()), (2, false));
        assert_eq!(named(&feats, "Complete log").have, 3);
        assert!(named(&feats, "Shore keeper").have >= 1);
    }

    #[test]
    fn the_summary_names_the_biggest_and_rarest() {
        let mut farm = Farm::default();
        farm.waters.caught[index("Perch")] = 4;
        farm.waters.best[index("Perch")] = 900;
        farm.waters.caught[index("Catfish")] = 1;
        farm.waters.best[index("Catfish")] = 6_000;
        farm.waters.basket[index("Perch")] = 2;
        let summary = farm.summary();
        assert_eq!(summary.landed, 5);
        assert_eq!(summary.species, 2);
        assert_eq!(summary.biggest, Some((index("Catfish"), 6_000)));
        assert_eq!(summary.rarest, Some(index("Catfish")));
        assert_eq!(summary.basket, 2);
    }

    #[test]
    fn every_species_completes_every_shelf() {
        let mut farm = Farm::default();
        for n in farm.waters.caught.iter_mut() {
            *n = 1;
        }
        let feats = farm.achievements();
        for feat in feats.iter().filter(|a| a.group != Group::Catches) {
            let weight_or_level =
                matches!(feat.name, "Heavyweight" | "Sea monster" | "Master angler");
            assert!(feat.done() || weight_or_level, "{}", feat.name);
        }
    }

    #[test]
    fn every_water_and_rarity_has_species() {
        let farm = Farm::default();
        for water in 0..WATERS.len() {
            assert!(SPECIES.iter().any(|fish| fish.waters[water]), "{water}");
        }
        for rarity in RARITIES {
            assert!(farm.caught_of(rarity).1 > 0);
        }
        assert_eq!(found_in(index("Perch")), "Shore · Coastal");
    }

    #[test]
    fn weights_read_in_grams_or_kilograms() {
        assert_eq!(weight(140), "140 g");
        assert_eq!(weight(12_345), "12.3 kg");
    }
}
