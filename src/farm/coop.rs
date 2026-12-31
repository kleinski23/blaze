use super::Farm;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub(crate) fn gate() -> Vec2 {
    run() + Vec2::Y * 1.65
}
/// The middle of the fenced run, behind the gate.
pub(crate) fn run() -> Vec2 {
    crate::world::town::structure("coop")
}
/// Fenced ground in model-buildings.py: x -1.38..2.28, z -1.25..0.95.
pub(crate) fn grounds() -> (Vec2, Vec2) {
    let scale = super::BUILDING_SCALE;
    (
        run() + Vec2::new(0.45, -0.15) * scale,
        Vec2::new(1.83, 1.1) * scale,
    )
}

pub(crate) fn clearing() -> (Vec2, f32) {
    let (at, half) = grounds();
    (at, half.length() + 0.12)
}

pub(super) const CAPACITY: u8 = 3;
pub(super) const CHICKEN_PRICE: u32 = 9;
pub(super) const EGG_PRICE: u64 = 5;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub(super) struct Coop {
    pub(super) hens: u8,
    pub(super) fed: u8,
    pub(super) nest: u32,
    pub(super) eggs: u32,
}

impl Coop {
    pub(super) fn in_reach(position: Vec2) -> bool {
        position.distance(gate()) < 1.35
    }

    pub(super) fn feed_cost(self) -> u32 {
        u32::from(self.hens - self.fed)
    }

    pub(super) fn next_day(&mut self) {
        self.nest = self.nest.saturating_add(u32::from(self.fed));
        self.fed = 0;
    }
}

#[derive(Clone, Copy)]
pub(super) enum CoopAction {
    Buy,
    Feed,
    Collect,
}

impl Farm {
    pub(super) fn tend_coop(&mut self, action: CoopAction, position: Vec2) {
        if self.sailing || !Coop::in_reach(position) {
            self.message = "Walk to the chicken coop southeast of the garden.";
            return;
        }
        self.message = match action {
            CoopAction::Buy if self.coop.hens == CAPACITY => "The coop is full.",
            CoopAction::Buy => {
                if let Some(coins) = self.market.coins.checked_sub(CHICKEN_PRICE) {
                    self.market.coins = coins;
                    self.coop.hens += 1;
                    "Chicken bought. Feed it before bed."
                } else {
                    "You don’t have enough coins."
                }
            }
            CoopAction::Feed if self.coop.hens == 0 => "Buy a chicken first.",
            CoopAction::Feed if self.coop.feed_cost() == 0 => "The chickens are fed for today.",
            CoopAction::Feed => {
                if let Some(coins) = self.market.coins.checked_sub(self.coop.feed_cost()) {
                    self.market.coins = coins;
                    self.coop.fed = self.coop.hens;
                    "Chickens fed. Check the nest tomorrow."
                } else {
                    "You don’t have enough coins for feed."
                }
            }
            CoopAction::Collect if self.coop.nest == 0 => "The nest is empty.",
            CoopAction::Collect => {
                if let Some(total) = self.coop.eggs.checked_add(self.coop.nest) {
                    self.coop.eggs = total;
                    self.coop.nest = 0;
                    "Eggs added to the basket."
                } else {
                    "Sell some eggs before collecting more."
                }
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chickens_lay_only_after_feeding_and_eggs_sell_once() {
        let mut farm = Farm::default();
        farm.tend_coop(CoopAction::Buy, Vec2::ZERO);
        assert_eq!(farm.coop.hens, 0);
        farm.tend_coop(CoopAction::Buy, gate());
        farm.tend_coop(CoopAction::Buy, gate());
        assert_eq!((farm.coop.hens, farm.market.coins), (1, 3));
        farm.sleep();
        assert_eq!(farm.coop.nest, 0);
        farm.tend_coop(CoopAction::Feed, gate());
        farm.tend_coop(CoopAction::Feed, gate());
        assert_eq!(farm.market.coins, 2);
        farm.sleep();
        farm.sleep();
        assert_eq!((farm.coop.fed, farm.coop.nest), (0, 1));
        farm.tend_coop(CoopAction::Collect, gate());
        farm.tend_coop(CoopAction::Collect, gate());
        assert_eq!((farm.coop.nest, farm.coop.eggs), (0, 1));
        farm.sell_basket();
        farm.sell_basket();
        assert_eq!((farm.coop.eggs, farm.market.coins), (0, 7));
    }
}
