//! The Fishing panel: every species with its count and heaviest catch, the fishing level,
//! and achievements. Everything is worked out from the saved journal, so past catches count.
#![cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]

use super::{
    Farm,
    species::{COUNT, Rarity, SPECIES},
};

/// A fish this heavy or more earns the heavyweight achievement.
const HEAVY: u32 = 50_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Achievement {
    pub(super) name: &'static str,
    pub(super) goal: &'static str,
    pub(super) have: u32,
    pub(super) need: u32,
}

impl Achievement {
    pub(super) fn done(&self) -> bool {
        self.have >= self.need
    }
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

    /// Caught and total, among the species of one rarity.
    fn caught_of(&self, rarity: Rarity) -> (u32, u32) {
        SPECIES
            .iter()
            .zip(self.waters.caught.iter())
            .filter(|(fish, _)| fish.rarity == rarity)
            .fold((0, 0), |(have, all), (_, n)| {
                (have + u32::from(*n > 0), all + 1)
            })
    }

    pub(super) fn achievements(&self) -> Vec<Achievement> {
        let landed = self.landed_fish();
        let caught = |name| u32::from(self.waters.caught[index(name)] > 0);
        let heavy = u32::from(self.waters.best.iter().any(|grams| *grams >= HEAVY));
        let (commons, all_commons) = self.caught_of(Rarity::Common);
        let (legends, all_legends) = self.caught_of(Rarity::Legendary);
        let feat = |name, goal, have: u32, need| Achievement {
            name,
            goal,
            have: have.min(need),
            need,
        };
        vec![
            feat("First catch", "Land your first fish", landed, 1),
            feat("Ten in the basket", "Land 10 fish", landed, 10),
            feat("Old salt", "Land 100 fish", landed, 100),
            feat("Harbour legend", "Land 500 fish", landed, 500),
            feat(
                "Every common",
                "Land every common species",
                commons,
                all_commons,
            ),
            feat("Heavyweight", "Land a fish of 50 kg or more", heavy, 1),
            feat("Golden koi", "Land a golden koi", caught("Golden koi"), 1),
            feat(
                "Blue marlin",
                "Land a blue marlin",
                caught("Blue marlin"),
                1,
            ),
            feat(
                "Living legends",
                "Land every legendary species",
                legends,
                all_legends,
            ),
            feat(
                "Master angler",
                "Reach fishing level 5",
                u32::from(self.fishing_level()),
                5,
            ),
            feat(
                "Complete log",
                "Land every species",
                self.species_caught(),
                COUNT as u32,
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
        .fold(u64::from(farm.dev) + 1, |sum, n| {
            sum.wrapping_mul(31).wrapping_add(u64::from(*n))
        });
    if *written == key {
        return;
    }
    let find = |id| document.get_element_by_id(id);
    let (Some(species), Some(feats)) = (find("angler-species"), find("angler-feats")) else {
        return;
    };
    *written = key;
    let landed = farm.landed_fish();
    let level = farm.fishing_level();
    if let Some(head) = find("angler-level") {
        head.set_text_content(Some(&format!("Fishing level {level}")));
    }
    if let Some(next) = find("angler-next") {
        let text = match farm.next_fishing_level_at() {
            Some(at) => format!(
                "{landed} fish landed · {} more to level {}",
                at - landed.min(at),
                level + 1
            ),
            None => format!("{landed} fish landed · top level"),
        };
        next.set_text_content(Some(&text));
    }
    if let Some(meter) = find("angler-progress") {
        let (value, max) = farm
            .next_fishing_level_at()
            .map_or((1, 1), |at| (landed, at));
        let _ = meter.set_attribute("max", &max.to_string());
        let _ = meter.set_attribute("value", &value.to_string());
    }
    if let Some(count) = find("angler-count") {
        count.set_text_content(Some(&format!("{} of {COUNT} found", farm.species_caught())));
    }
    // Fixed names and numbers only.
    let mut rows = String::new();
    for (i, fish) in SPECIES.iter().enumerate() {
        let caught = farm.waters.caught[i];
        let rarity = fish.rarity.name();
        let art = format!("assets/farm/icons/catch/{}.webp?v=6", fish.portrait);
        if caught == 0 {
            let _ = write!(
                rows,
                "<li data-caught=\"false\" data-rarity=\"{r}\" title=\"Not caught yet · {rarity}\"><img src=\"{art}\" alt=\"\" loading=\"lazy\"><b>???</b><span>{rarity}</span></li>",
                r = fish.rarity as u8,
            );
        } else {
            let best = farm.waters.best[i];
            let day = farm.waters.best_day[i];
            let when = if day > 0 {
                format!(" on day {day}")
            } else {
                String::new()
            };
            let heaviest = if best > 0 { weight(best) } else { "—".into() };
            let _ = write!(
                rows,
                "<li data-caught=\"true\" data-rarity=\"{r}\" title=\"{name} · {rarity} · heaviest {heaviest}{when}\"><img src=\"{art}\" alt=\"\" loading=\"lazy\"><b>{name}</b><span>×{caught} · {heaviest}</span></li>",
                r = fish.rarity as u8,
                name = fish.name,
            );
        }
    }
    species.set_inner_html(&rows);
    let achievements = farm.achievements();
    if let Some(count) = find("angler-feat-count") {
        let done = achievements.iter().filter(|a| a.done()).count();
        count.set_text_content(Some(&format!("{done} of {}", achievements.len())));
    }
    let mut rows = String::new();
    for feat in &achievements {
        let _ = write!(
            rows,
            "<li data-done=\"{done}\"><b>{name}</b><span>{goal}</span><progress max=\"{need}\" value=\"{have}\" aria-label=\"{name}\"></progress><small>{have}/{need}</small></li>",
            done = feat.done(),
            name = feat.name,
            goal = feat.goal,
            need = feat.need,
            have = feat.have,
        );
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
        assert_eq!(farm.species_caught(), 0);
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
        assert!(named(&feats, "Blue marlin").done());
        assert!(named(&feats, "Golden koi").done());
        let legends = named(&feats, "Living legends");
        assert_eq!((legends.have, legends.done()), (2, false));
        assert_eq!(named(&feats, "Complete log").have, 3);
    }

    #[test]
    fn every_species_completes_the_log() {
        let mut farm = Farm::default();
        farm.waters.caught = Default::default();
        for n in farm.waters.caught.iter_mut() {
            *n = 1;
        }
        let feats = farm.achievements();
        assert!(named(&feats, "Complete log").done());
        assert!(named(&feats, "Every common").done());
        assert!(named(&feats, "Living legends").done());
    }

    #[test]
    fn weights_read_in_grams_or_kilograms() {
        assert_eq!(weight(140), "140 g");
        assert_eq!(weight(12_345), "12.3 kg");
    }
}
