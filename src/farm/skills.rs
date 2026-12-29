//! Skills and tool upgrades. Farming level unlocks better hoes, cans and baskets, which
//! work more beds at once; fishing level unlocks better rods and gives more time to hook.

use serde::{Deserialize, Serialize};

use super::{Farm, Plot, Tool, neighbours};

/// Coins and skill level each upgrade past the starter tool asks for.
const UPGRADES: [(u32, u8); 3] = [(40, 2), (120, 3), (320, 4)];
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(super) const TIERS: [&str; 4] = ["Wooden", "Copper", "Steel", "Iron"];
/// Beds one swing reaches, by tier.
const REACH: [usize; 4] = [1, 2, 4, 9];
/// Waterings the can holds, by tier.
const CAPACITY: [u8; 4] = [super::CAN, 30, 45, 70];
/// How much of the usual bite wait and line strain a rod leaves.
const EASE: [f32; 4] = [1.0, 0.85, 0.72, 0.6];

/// Fish landed at which each fishing level starts.
const FISHING_LEVELS: [u32; 5] = [0, 5, 15, 35, 70];
const FISHING_REACHED: [&str; 4] = [
    "Fishing level 2 reached.",
    "Fishing level 3 reached.",
    "Fishing level 4 reached.",
    "Fishing level 5 reached.",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Hoe,
    Can,
    Basket,
    Rod,
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
impl Kind {
    pub(super) const ALL: [Self; 4] = [Self::Hoe, Self::Can, Self::Basket, Self::Rod];

    pub(super) fn key(self) -> &'static str {
        ["hoe", "can", "basket", "rod"][self as usize]
    }

    fn of(tool: Tool) -> Option<Self> {
        match tool {
            Tool::Hoe => Some(Self::Hoe),
            Tool::Water => Some(Self::Can),
            Tool::Harvest => Some(Self::Basket),
            _ => None,
        }
    }
}

/// The tier of each tool, in `Kind` order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Gear([u8; 4]);

impl Gear {
    pub(super) const BEST: Self = Self([3; 4]);

    pub(super) fn clamped(self) -> Self {
        Self(self.0.map(|tier| tier.min(3)))
    }

    /// How far the hoe has been upgraded.
    pub(super) fn clearing_tier(self) -> usize {
        Kind::of(Tool::Hoe).map_or(0, |kind| self.tier(kind))
    }

    pub(super) fn tier(self, kind: Kind) -> usize {
        usize::from(self.0[kind as usize].min(3))
    }

    pub(super) fn capacity(self) -> u8 {
        CAPACITY[self.tier(Kind::Can)]
    }

    pub(super) fn ease(self) -> f32 {
        EASE[self.tier(Kind::Rod)]
    }
}

/// What one tool's card shows.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(super) struct Offer {
    /// What the upgrade changes, such as `1 → 2 beds`.
    pub(super) change: String,
    /// The coins asked, the level still needed, or `Best`.
    pub(super) price: String,
    pub(super) open: bool,
}

impl Farm {
    pub(super) fn fishing_level(&self) -> u8 {
        if self.dev {
            return FISHING_LEVELS.len() as u8;
        }
        FISHING_LEVELS
            .iter()
            .filter(|start| self.landed_fish() >= **start)
            .count() as u8
    }

    pub(super) fn landed_fish(&self) -> u32 {
        self.waters
            .caught
            .iter()
            .fold(0, |sum, count| sum.saturating_add(*count))
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn next_fishing_level_at(&self) -> Option<u32> {
        FISHING_LEVELS
            .get(usize::from(self.fishing_level()))
            .copied()
    }

    /// Says so when the fish just landed brought a new level.
    pub(super) fn fishing_grew(&mut self, before: u8) {
        let after = self.fishing_level();
        if after > before {
            self.message = FISHING_REACHED[usize::from(after) - 2];
        }
    }

    /// Extra seconds a skilled angler has to set the hook.
    pub(super) fn hook_grace(&self) -> f32 {
        f32::from(self.fishing_level() - 1) * 0.5
    }

    fn skill_for(&self, kind: Kind) -> (&'static str, u8) {
        match kind {
            Kind::Rod => ("Fishing", self.fishing_level()),
            _ => ("Farming", self.level()),
        }
    }

    pub(super) fn offer(&self, kind: Kind) -> Offer {
        let tier = self.gear.tier(kind);
        let next = (tier + 1).min(3);
        let step = |from: String, unit: &str| {
            if next == tier {
                format!("{from} {unit}")
            } else {
                from
            }
        };
        let change = match kind {
            Kind::Can if next == tier => step(CAPACITY[tier].to_string(), "water"),
            Kind::Can => format!("{} → {} water", CAPACITY[tier], CAPACITY[next]),
            Kind::Rod => {
                let calm = |tier: usize| ((1.0 - EASE[tier]) * 100.0).round() as u32;
                if next == tier {
                    format!("{}% calmer", calm(tier))
                } else {
                    format!("{}% → {}% calmer", calm(tier), calm(next))
                }
            }
            _ if next == tier => step(REACH[tier].to_string(), "beds"),
            _ => format!("{} → {} beds", REACH[tier], REACH[next]),
        };
        let Some(&(coins, level)) = UPGRADES.get(tier) else {
            return Offer {
                change,
                price: "Best".into(),
                open: false,
            };
        };
        let (skill, have) = self.skill_for(kind);
        if have < level {
            Offer {
                change,
                price: format!("{skill} {level}"),
                open: false,
            }
        } else {
            Offer {
                change,
                price: coins.to_string(),
                open: self.market.coins >= coins,
            }
        }
    }

    pub(super) fn upgrade(&mut self, kind: Kind) {
        let tier = self.gear.tier(kind);
        let Some(&(price, level)) = UPGRADES.get(tier) else {
            self.message = "That tool is as good as it gets.";
            return;
        };
        if self.skill_for(kind).1 < level {
            self.message = "Raise the skill first.";
            return;
        }
        let Some(coins) = self.market.coins.checked_sub(price) else {
            self.message = "You don’t have enough coins.";
            return;
        };
        self.market.coins = coins;
        self.gear.0[kind as usize] = tier as u8 + 1;
        if kind == Kind::Can {
            self.can = self.gear.capacity();
        }
        self.message = "Tool upgraded.";
    }

    /// Whether a wider swing should carry on to `bed`.
    fn takes(&self, tool: Tool, bed: usize) -> bool {
        let plot: Plot = self.plots[bed];
        self.has_bed(bed)
            && plot.clear()
            && self.can_plant(bed, tool).is_ok()
            && match tool {
                Tool::Hoe => !plot.tilled,
                Tool::Water => plot.tilled && !plot.ready() && plot.moisture < super::SOAKED,
                Tool::Harvest => plot.ready(),
                _ => false,
            }
    }

    /// Uses the tool on the target bed, then on as many beside it as its tier reaches.
    pub(super) fn tend_area(&mut self, tool: Tool) {
        let bed = self.target;
        let before = self.plots[bed];
        self.tend(tool);
        let Some(kind) = Kind::of(tool) else {
            return;
        };
        // Clearing and lifting stay one bed at a time, as does a swing that did nothing.
        if !before.clear() || self.plots[bed] == before {
            return;
        }
        let more: Vec<usize> = neighbours(bed)
            .filter(|beside| self.takes(tool, *beside))
            .take(REACH[self.gear.tier(kind)] - 1)
            .collect();
        let message = self.message;
        let picked = (self.picked_crop, self.picked_plants);
        let level = self.level();
        for beside in more {
            self.target = beside;
            self.tend(tool);
        }
        self.target = bed;
        (self.picked_crop, self.picked_plants) = picked;
        self.message = message;
        self.announce_level(level);
    }

    /// Developer mode: keeps coins, stock, rolled joints and skills full. Returns whether anything was short.
    pub(super) fn short_of_anything(&self) -> bool {
        const PLENTY: u32 = 999;
        self.market.coins != DEV_COINS
            || self
                .market
                .seeds[..super::Crop::SOLD]
                .iter()
                .any(|seeds| u32::from(*seeds) != PLENTY)
            || self.gear != Gear::BEST
            || self.can != Gear::BEST.capacity()
            || self.xp < super::level::MAX_XP
            || self.planters != super::PLANTERS
            || self.flowers != super::habitat::MAX_COVER
            || self.hedges != super::habitat::MAX_COVER
            || u32::from(self.finds.kelp) != PLENTY
            || [self.finds.shells, self.finds.glass, self.coop.eggs] != [PLENTY; 3]
            || self.joints[..super::Crop::SOLD] != [PLENTY; super::Crop::SOLD]
    }

    pub(super) fn top_up(&mut self) {
        self.market.coins = DEV_COINS;
        // Bred strains are left to be bred.
        self.market.seeds[..super::Crop::SOLD].fill(999);
        self.gear = Gear::BEST;
        self.can = Gear::BEST.capacity();
        self.xp = self.xp.max(super::level::MAX_XP);
        self.planters = super::PLANTERS;
        self.flowers = super::habitat::MAX_COVER;
        self.hedges = super::habitat::MAX_COVER;
        self.finds.kelp = 999;
        self.finds.shells = 999;
        self.finds.glass = 999;
        self.coop.eggs = 999;
        self.joints[..super::Crop::SOLD].fill(999);
    }
}

pub(super) const DEV_COINS: u32 = 999_999;

#[cfg(test)]
mod tests {
    use super::*;

    fn beds(farm: &Farm, test: impl Fn(&Plot) -> bool) -> usize {
        farm.plots.iter().filter(|plot| test(plot)).count()
    }

    #[test]
    fn an_upgrade_asks_for_the_level_and_the_coins() {
        let mut farm = Farm::default();
        farm.upgrade(Kind::Hoe);
        assert_eq!(farm.gear.tier(Kind::Hoe), 0);
        assert_eq!(farm.offer(Kind::Hoe).price, "Farming 2");
        farm.earn(20);
        farm.market.coins = 39;
        farm.upgrade(Kind::Hoe);
        assert_eq!(farm.gear.tier(Kind::Hoe), 0);
        farm.market.coins = 40;
        assert!(farm.offer(Kind::Hoe).open);
        farm.upgrade(Kind::Hoe);
        assert_eq!((farm.gear.tier(Kind::Hoe), farm.market.coins), (1, 0));
    }

    #[test]
    fn a_better_tool_works_more_beds_at_once() {
        let mut farm = Farm {
            gear: Gear::BEST,
            ..Farm::default()
        };
        farm.can = farm.gear.capacity();
        farm.target = 4;
        // Open ground all round, so only the tool's reach limits the swing.
        for bed in neighbours(4) {
            farm.plots[bed] = Plot::default();
        }
        farm.tend_area(Tool::Hoe);
        let tilled = beds(&farm, |plot| plot.tilled);
        assert_eq!(
            tilled,
            1 + neighbours(4).filter(|bed| farm.has_bed(*bed)).count()
        );
        assert!(tilled > 4);
        farm.tend_area(Tool::Water);
        assert_eq!(beds(&farm, |plot| plot.watered()), tilled);
        assert_eq!(usize::from(farm.can), 70 - tilled);
        assert_eq!(farm.target, 4);
    }

    #[test]
    fn developer_mode_fills_everything_and_stays_full() {
        let mut farm = Farm {
            dev: true,
            ..Farm::default()
        };
        farm.top_up();
        assert!(!farm.short_of_anything());
        assert_eq!(
            (farm.market.coins, farm.level(), farm.fishing_level()),
            (999_999, 5, 5)
        );
        farm.market.coins -= 1;
        assert!(farm.short_of_anything());
        // Smoked ones are restocked, and no amount of smoking is too much.
        farm.top_up();
        let mut player = crate::character::Player::default();
        for _ in 0..4 {
            farm.light(3, &mut player);
        }
        assert_eq!(farm.joints[3], 995);
        assert!(farm.short_of_anything());
    }
}
