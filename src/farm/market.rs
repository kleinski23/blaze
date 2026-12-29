use serde::{Deserialize, Serialize};

use super::{Crop, Farm, PLANTERS};

pub(super) const PLANTER_PRICE: u32 = 30;
/// Per plant picked for the strains, then fruit, fish and eggs.
const SALE_PRICES: [u64; Crop::COUNT + 6] = [
    4,
    7,
    10,
    6,
    12,
    18,
    8,
    12,
    // The bred strains: rare, epic, then legendary.
    22,
    24,
    24,
    26,
    36,
    38,
    40,
    42,
    64,
    68,
    72,
    5,
    7,
    6,
    9,
    14,
    super::coop::EGG_PRICE,
];

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(super) struct Market {
    pub(super) coins: u32,
    #[serde(with = "super::strain::by_strain")]
    pub(super) seeds: [u32; Crop::COUNT],
}

impl Default for Market {
    fn default() -> Self {
        Self {
            coins: 12,
            seeds: std::array::from_fn(|i| [3, 2, 2].get(i).copied().unwrap_or(0)),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub(super) struct Packs {
    pub(super) bags: u32,
    pub(super) jars: u32,
}

#[derive(Clone, Copy)]
pub(crate) enum Package {
    Bag,
    Jar,
}

impl Package {
    pub(super) fn plants(self) -> u32 {
        match self {
            Self::Bag => 1,
            Self::Jar => 2,
        }
    }

    /// What one pack sells for, at `plant` coins a plant.
    pub(super) fn price(self, plant: u64) -> u64 {
        let bonus = match self {
            Self::Bag => 1,
            Self::Jar => 3,
        };
        plant * u64::from(self.plants()) + bonus
    }
}

impl Farm {
    /// What a plant of the strain at `index` sells for, its bred potency included.
    pub(super) fn plant_price(&self, index: usize) -> u64 {
        SALE_PRICES[index] + u64::from(self.lab.lines[index].potency)
    }

    /// `SALE_PRICES` with every strain's potency in.
    fn prices(&self) -> [u64; Crop::COUNT + 6] {
        let mut prices = SALE_PRICES;
        for (i, price) in prices.iter_mut().enumerate().take(Crop::COUNT) {
            *price = self.plant_price(i);
        }
        prices
    }

    pub(super) fn pack(&mut self, package: Package) {
        let i = self.packing;
        let Some(left) = self.harvest[i].checked_sub(package.plants()) else {
            self.message = "Not enough loose plants. Choose another strain.";
            return;
        };
        let count = match package {
            Package::Bag => &mut self.packed[i].bags,
            Package::Jar => &mut self.packed[i].jars,
        };
        let Some(next) = count.checked_add(1) else {
            self.message = "Storage full. Sell the basket first.";
            return;
        };
        *count = next;
        self.harvest[i] = left;
        self.message = match package {
            Package::Bag => "Zip-lock sealed.",
            Package::Jar => "Jar sealed.",
        };
    }

    pub(super) fn product_value(&self) -> u64 {
        let base = (0..Crop::COUNT)
            .map(|i| {
                u64::from(self.joints[i]) * (self.plant_price(i) + 2)
                    + u64::from(self.packed[i].bags) * Package::Bag.price(self.plant_price(i))
                    + u64::from(self.packed[i].jars) * Package::Jar.price(self.plant_price(i))
            })
            .sum::<u64>();
        base + self.shop.bonus(self.day, base)
    }

    pub(super) fn sell_products(&mut self) {
        let value = self.product_value();
        if value == 0 {
            self.message = "No finished products. Roll joints or pack your harvest first.";
            return;
        }
        let Ok(balance) = u32::try_from(u64::from(self.market.coins) + value) else {
            self.message = "Spend some coins before selling these products.";
            return;
        };
        self.market.coins = balance;
        self.joints = [0; Crop::COUNT];
        self.packed = Default::default();
        self.errands.sold += value;
        self.shop.claim(self.day);
        self.message = "Finished products sold.";
        self.earn(value / 4);
    }

    pub(super) fn basket_value(&self) -> u64 {
        let packed = self
            .packed
            .iter()
            .enumerate()
            .map(|(i, stock)| {
                u64::from(stock.bags) * Package::Bag.price(self.plant_price(i))
                    + u64::from(stock.jars) * Package::Jar.price(self.plant_price(i))
            })
            .sum::<u64>();
        let cured = self
            .shed
            .cured
            .into_iter()
            .zip(self.prices())
            .map(|(quantity, price)| u64::from(quantity) * (price * 3 / 2))
            .sum::<u64>();
        let base = packed
            + cured
            + self
                .harvest
                .into_iter()
                .chain(self.fruit)
                .chain([
                    self.fish,
                    self.waters.mackerel,
                    self.waters.snapper,
                    self.coop.eggs,
                ])
                .zip(self.prices())
                .map(|(quantity, price)| u64::from(quantity) * price)
                .sum::<u64>();
        let base = base + u64::from(self.waters.basket_value) + u64::from(self.waters.meals_value);
        base + self.shop.bonus(self.day, base)
    }

    pub(super) fn sell_basket(&mut self) {
        let value = self.basket_value();
        if value == 0 {
            self.message = "The basket is empty.";
            return;
        }
        let Ok(balance) = u32::try_from(u64::from(self.market.coins) + value) else {
            self.message = "Spend some coins before selling this basket.";
            return;
        };
        self.market.coins = balance;
        self.errands.sold += value;
        let tip = self.shop.claim(self.day);
        self.harvest = [0; Crop::COUNT];
        self.packed = Default::default();
        self.shed.cured = [0; Crop::COUNT];
        self.fruit = [0; 2];
        self.fish = 0;
        self.waters.mackerel = 0;
        self.waters.snapper = 0;
        self.waters.basket = Default::default();
        self.waters.basket_value = 0;
        self.waters.meals = 0;
        self.waters.meals_value = 0;
        self.dishes.clear();
        self.coop.eggs = 0;
        self.message = if tip {
            "Basket sold. Customer paid an extra 3 coins."
        } else {
            "Basket sold. Coins added."
        };
        self.earn(value / 4);
    }

    pub(super) fn buy_planter(&mut self) {
        // One already paid for and taken down goes back first.
        if self.planters_gone != 0 {
            self.planters_gone &= self.planters_gone - 1;
            self.message = "Planter bed put back beside the garden.";
            return;
        }
        if self.planters >= PLANTERS {
            self.message = "All three planter beds are built.";
            return;
        }
        let Some(coins) = self.market.coins.checked_sub(PLANTER_PRICE) else {
            self.message = "You don’t have enough coins.";
            return;
        };
        self.market.coins = coins;
        self.planters += 1;
        self.message = "Planter bed built beside the garden.";
    }

    pub(super) fn buy_seed(&mut self, crop: Crop) {
        let index = crop as usize;
        let price = crop.strain().seed_price;
        let Some(coins) = self.market.coins.checked_sub(price) else {
            self.message = "You don’t have enough coins.";
            return;
        };
        let Some(seeds) = self.market.seeds[index].checked_add(1) else {
            self.message = "Your seed pouch is full.";
            return;
        };
        self.market.coins = coins;
        self.market.seeds[index] = seeds;
        self.message = crop.strain().bought;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finished_product_sale_preserves_other_inventory_and_pays_once() {
        let mut farm = Farm::default();
        farm.harvest[0] = 4;
        farm.joints[0] = 2;
        farm.packed[1].bags = 1;
        farm.packed[2].jars = 1;
        farm.fruit = [2, 3];
        let seeds = farm.market.seeds;
        let coins = farm.market.coins;
        let value = farm.product_value();
        assert_eq!(value, 12 + 8 + 23);
        farm.sell_products();
        farm.sell_products();
        assert_eq!(u64::from(farm.market.coins - coins), value);
        assert_eq!(farm.product_value(), 0);
        assert_eq!(farm.harvest[0], 4);
        assert_eq!(farm.fruit, [2, 3]);
        assert_eq!(farm.market.seeds, seeds);
    }

    #[test]
    fn failed_product_sale_keeps_stock() {
        let mut farm = Farm::default();
        farm.market.coins = u32::MAX;
        farm.joints[0] = 1;
        farm.packed[0].bags = 1;
        let value = farm.product_value();
        farm.sell_products();
        assert_eq!(farm.market.coins, u32::MAX);
        assert_eq!(farm.product_value(), value);
    }

    #[test]
    fn packing_preserves_strains_and_pays_once() {
        let mut farm = Farm {
            harvest: crate::farm::sold([3, 1, 0, 0, 0, 0, 0, 0]),
            ..Farm::default()
        };
        farm.pack(Package::Jar);
        farm.pack(Package::Jar);
        assert_eq!(farm.harvest[..2], [1, 1]);
        farm.pack(Package::Bag);
        assert_eq!(farm.packed[0], Packs { bags: 1, jars: 1 });
        assert_eq!(farm.basket_value(), 11 + 5 + 7);
        farm.sell_basket();
        farm.sell_basket();
        assert_eq!(farm.market.coins, 35);
        assert_eq!(farm.basket_value(), 0);
    }

    #[test]
    fn sales_pay_once_and_seed_purchases_are_atomic() {
        let mut farm = Farm {
            harvest: crate::farm::sold([1, 0, 0, 0, 0, 0, 0, 0]),
            fruit: [1, 0],
            picked: [true, false],
            fish: 1,
            waters: crate::farm::Waters {
                mackerel: 1,
                snapper: 1,
                today: Default::default(),
                ..Default::default()
            },
            ..Default::default()
        };
        farm.sell_basket();
        assert_eq!(farm.market.coins, 50);
        assert_eq!(farm.basket_value(), 0);
        assert!(farm.picked[0]);
        farm.sell_basket();
        assert_eq!(farm.market.coins, 50);
        farm.buy_seed(Crop::Tomato);
        assert_eq!(
            farm.market,
            Market {
                coins: 44,
                seeds: crate::farm::sold([3, 2, 3, 0, 0, 0, 0, 0])
            }
        );
        farm.market.coins = 2;
        farm.buy_seed(Crop::Radish);
        assert_eq!(
            farm.market,
            Market {
                coins: 2,
                seeds: crate::farm::sold([3, 2, 3, 0, 0, 0, 0, 0])
            }
        );
    }

    #[test]
    fn planters_cost_coins_and_stop_at_three() {
        let mut farm = Farm::default();
        farm.buy_planter();
        assert_eq!((farm.planters, farm.market.coins), (0, 12));
        farm.market.coins = 100;
        for _ in 0..4 {
            farm.buy_planter();
        }
        assert_eq!((farm.planters, farm.market.coins), (3, 10));
        assert!(farm.has_bed(11) && !super::super::raised(12));
        assert!(!farm.has_bed(super::super::BEDS));
    }

    #[test]
    fn a_sale_that_would_overflow_keeps_the_produce() {
        let mut farm = Farm {
            harvest: crate::farm::sold([1, 0, 0, 0, 0, 0, 0, 0]),
            market: Market {
                coins: u32::MAX,
                ..Default::default()
            },
            ..Default::default()
        };
        farm.sell_basket();
        assert_eq!(farm.harvest[0], 1);
        assert_eq!(farm.market.coins, u32::MAX);
    }
}
