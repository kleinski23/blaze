//! What the townsfolk ask for, and how far the town trusts the farmer. Orders have no deadline:
//! one left a week makes way for another, and costs nothing.

use std::f32::consts::TAU;

use bevy::math::Vec2;
use serde::{Deserialize, Serialize};

use super::{Crop, Farm, Market, Package};
use crate::{character::villagers, football::Terms};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Want {
    Fresh(Crop),
    Cured(Crop),
    Jar(Crop),
    Joint(Crop),
    Apple,
    Pear,
    Egg,
    /// Anything cooked at the fire.
    Dish,
    Shell,
    Glass,
}
use Want::*;

impl Want {
    fn count(self) -> u32 {
        match self {
            Fresh(_) => 3,
            Cured(_) | Joint(_) | Egg => 2,
            _ => 1,
        }
    }

    /// Such as `3 Blue Dream` or `a cooked fish`.
    pub(super) fn label(self) -> String {
        let n = self.count();
        match self {
            Fresh(crop) => format!("{n} {}", crop.name()),
            Cured(crop) => format!("{n} cured {}", crop.name()),
            Jar(crop) => format!("a jar of {}", crop.name()),
            Joint(crop) => format!("{n} {} joints", crop.name()),
            Apple => "an apple".into(),
            Pear => "a pear".into(),
            Egg => format!("{n} eggs"),
            Dish => "a cooked fish".into(),
            Shell => "a fan shell".into(),
            Glass => "some sea glass".into(),
        }
    }
}

struct Patron {
    /// As in `assets/farm/people/cast.json`. Saves keep it.
    id: &'static str,
    name: &'static str,
    place: &'static str,
    /// How far the town must trust the farmer before they ask.
    rank: usize,
    wants: &'static [Want],
}

const fn patron(
    id: &'static str,
    name: &'static str,
    place: &'static str,
    rank: usize,
    wants: &'static [Want],
) -> Patron {
    Patron {
        id,
        name,
        place,
        rank,
        wants,
    }
}

const PATRONS: [Patron; 16] = [
    patron(
        "kenji",
        "Kenji",
        "garden",
        0,
        &[Fresh(Crop::Radish), Fresh(Crop::Bean)],
    ),
    patron("nia", "Nia", "town", 0, &[Apple, Pear, Egg]),
    patron(
        "sol",
        "Sol",
        "garden",
        0,
        &[Cured(Crop::Radish), Fresh(Crop::TideCitrus)],
    ),
    patron("marva", "Marva", "town", 0, &[Dish]),
    patron(
        "otis",
        "Otis",
        "town",
        0,
        &[Cured(Crop::Tomato), Jar(Crop::Bean)],
    ),
    patron(
        "juna",
        "Juna",
        "shore road",
        0,
        &[Joint(Crop::TideCitrus), Joint(Crop::Radish)],
    ),
    patron("pascal", "Pascal", "town", 1, &[Egg, Dish, Pear]),
    patron(
        "juniper",
        "Juniper",
        "greenhouse",
        1,
        &[Fresh(Crop::Tomato), Fresh(Crop::Filipino)],
    ),
    patron(
        "wren",
        "Wren",
        "town",
        1,
        &[Joint(Crop::BerryHollow), Joint(Crop::Bean)],
    ),
    patron(
        "saffron",
        "Saffron",
        "town",
        1,
        &[Shell, Fresh(Crop::Tomato)],
    ),
    patron(
        "winston",
        "Winston",
        "west hills",
        2,
        &[Fresh(Crop::PineRidge), Cured(Crop::Filipino)],
    ),
    patron(
        "willow",
        "Willow",
        "town",
        2,
        &[Joint(Crop::Tomato), Jar(Crop::BerryHollow)],
    ),
    patron("zion", "Zion", "town", 2, &[Joint(Crop::HangKrarok), Dish]),
    patron(
        "odette",
        "Odette",
        "northwest",
        3,
        &[Cured(Crop::HangKrarok), Cured(Crop::Filipino)],
    ),
    patron("luna", "Luna", "north", 3, &[Glass, Jar(Crop::PineRidge)]),
    patron(
        "fern",
        "Fern",
        "water tower",
        3,
        &[Cured(Crop::PineRidge), Apple],
    ),
];

/// Trust at which each rank starts, and what the farmer hears on reaching it.
const RANKS: [(u32, &str, &str); 5] = [
    (0, "Stranger", ""),
    (
        3,
        "Familiar face",
        "A letter with no stamp. It says: “You did see it.”",
    ),
    (
        8,
        "Neighbour",
        "Ines: “We needed someone to blame that night. It was easier than asking about the smoke.”",
    ),
    (
        15,
        "Friend",
        "Odette: “It was violet, wasn’t it? My leaves have glowed at dusk ever since.”",
    ),
    (
        25,
        "One of us",
        "Luna: “Every seventh day the sea pulls out, and something lights up below. Come and look with me.”",
    ),
];
/// Orders open at once, by rank.
const OPEN: [usize; 5] = [2, 3, 3, 4, 4];
/// How far from the middle of the fire its guests stand.
const FIRESIDE: f32 = 2.1;
/// Days before an order nobody filled makes way.
const WEEK: u32 = 7;

/// Those living near enough to walk over to the campfire of an evening.
const NEIGHBOURS: [&str; 8] = [
    "kenji", "sol", "marisol", "juniper", "clover", "juna", "dusty", "winston",
];

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
struct Order {
    who: String,
    want: Want,
    since: u32,
}

impl Order {
    fn patron(&self) -> Option<&'static Patron> {
        PATRONS.iter().find(|patron| patron.id == self.who)
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub(super) struct Errands {
    trust: u32,
    open: Vec<Order>,
    /// The last day new orders came in, so that a reload brings no more.
    stocked: u32,
    /// The last day a football win was talked about.
    cheered: u32,
    /// Plants picked, coins taken and orders filled today.
    pub(super) grown: u32,
    pub(super) sold: u64,
    filled: u32,
}

fn hash(day: u32, salt: u32) -> usize {
    let mut x = day.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    (x ^ (x >> 13)) as usize
}

/// Who comes to the fire on the evening of `day`.
pub(crate) fn guests(day: u32) -> [&'static str; 2] {
    let first = hash(day, 41) % NEIGHBOURS.len();
    let second = first + 1 + hash(day, 42) % (NEIGHBOURS.len() - 1);
    [NEIGHBOURS[first], NEIGHBOURS[second % NEIGHBOURS.len()]]
}

impl Errands {
    fn rank(&self) -> usize {
        RANKS
            .iter()
            .filter(|(from, ..)| self.trust >= *from)
            .count()
            - 1
    }

    /// Takes in the morning's new orders, last night's guests first.
    pub(super) fn restock(&mut self, day: u32) {
        if self.stocked >= day {
            return;
        }
        self.stocked = day;
        self.open
            .retain(|order| order.patron().is_some() && day.saturating_sub(order.since) < WEEK);
        let rank = self.rank();
        let last_night = guests(day.saturating_sub(1));
        while self.open.len() < OPEN[rank] {
            let free: Vec<_> = PATRONS
                .iter()
                .filter(|patron| {
                    patron.rank <= rank && !self.open.iter().any(|order| order.who == patron.id)
                })
                .collect();
            let salt = self.open.len() as u32;
            let Some(patron) = free
                .iter()
                .find(|patron| last_night.contains(&patron.id))
                .or_else(|| free.get(hash(day, salt) % free.len().max(1)))
            else {
                return;
            };
            self.open.push(Order {
                who: patron.id.into(),
                want: patron.wants[hash(day, salt + 9) % patron.wants.len()],
                since: day,
            });
        }
    }

    pub(super) fn next_day(&mut self, day: u32) {
        (self.grown, self.sold, self.filled) = (0, 0, 0);
        self.restock(day);
    }

    /// Adds trust, and gives what is heard if it brings a new rank.
    fn earn(&mut self) -> Option<&'static str> {
        let before = self.rank();
        self.trust = self.trust.saturating_add(1);
        let after = self.rank();
        (after > before).then_some(RANKS[after].2)
    }
}

impl Farm {
    fn held(&self, want: Want) -> u32 {
        match want {
            Fresh(crop) => self.harvest[crop as usize],
            Cured(crop) => self.shed.cured[crop as usize],
            Jar(crop) => self.packed[crop as usize].jars,
            Joint(crop) => self.joints[crop as usize],
            Apple => self.fruit[0],
            Pear => self.fruit[1],
            Egg => self.coop.eggs,
            Dish => self.dishes.len() as u32,
            Shell => self.finds.shells,
            Glass => self.finds.glass,
        }
    }

    pub(crate) fn is_late(&self) -> bool {
        self.late
    }

    /// The way from `at` to where the evening's guest number `seat` stands by the fire, the next
    /// step last.
    pub(crate) fn way_to_fire(&self, at: Vec2, seat: usize) -> Option<Vec<Vec2>> {
        let fire = crate::world::campfire_at();
        (0..12).find_map(|turn| {
            let round = Vec2::from_angle((turn * 5 + seat * 4) as f32 * TAU / 12.0);
            self.stroll_route(at, fire + round * FIRESIDE)
        })
    }

    fn can_fill(&self, order: &Order) -> bool {
        self.held(order.want) >= order.want.count()
    }

    pub(super) fn can_fill_any(&self) -> bool {
        self.errands.open.iter().any(|order| self.can_fill(order))
    }

    /// Takes what was asked for out of the bag, and says what the stand would have paid.
    fn hand_over(&mut self, want: Want) -> u64 {
        let n = want.count();
        let plant = |farm: &Self, crop: Crop| farm.plant_price(crop as usize);
        match want {
            Fresh(crop) => {
                self.harvest[crop as usize] -= n;
                plant(self, crop) * u64::from(n)
            }
            Cured(crop) => {
                self.shed.cured[crop as usize] -= n;
                plant(self, crop) * 3 / 2 * u64::from(n)
            }
            Jar(crop) => {
                self.packed[crop as usize].jars -= n;
                Package::Jar.price(plant(self, crop)) * u64::from(n)
            }
            Joint(crop) => {
                self.joints[crop as usize] -= n;
                (plant(self, crop) + 2) * u64::from(n)
            }
            Apple | Pear => {
                self.fruit[usize::from(want == Pear)] -= n;
                7
            }
            Egg => {
                self.coop.eggs -= n;
                super::coop::EGG_PRICE * u64::from(n)
            }
            Dish => {
                // The plainest one goes, so a prized fish is kept.
                let plainest = (0..self.dishes.len()).min_by_key(|i| self.dishes[*i].coins);
                let Some(dish) = plainest.map(|i| self.dishes.remove(i)) else {
                    return 0;
                };
                self.waters.meals = self.waters.meals.saturating_sub(1);
                self.waters.meals_value = self.waters.meals_value.saturating_sub(dish.coins);
                u64::from(dish.coins)
            }
            Shell => {
                self.finds.shells -= n;
                8
            }
            Glass => {
                self.finds.glass -= n;
                8
            }
        }
    }

    /// The player beside the farmer, if they would play them or join them.
    pub(super) fn player_here(&self) -> Option<(&'static str, Terms)> {
        let who = self.company?;
        if self.sailing || self.is_diving() || self.is_indoors() {
            return None;
        }
        let terms = self.league.terms(who)?;
        matches!(terms, Terms::Play(_) | Terms::Willing).then_some((who, terms))
    }

    /// Goes to play their club, or takes them into Blaze.
    pub(super) fn ask_player(&mut self) {
        match self.player_here() {
            Some((_, Terms::Play(club))) => {
                self.rival = Some(club);
                self.kickoff = true;
            }
            Some((who, _)) if self.league.join(who) => {
                let (name, thanks) = (villagers::name(who), villagers::thanks(who));
                super::reward::say(&format!("{name}: {thanks}"));
                self.message = "A new player for Blaze. Line-ups are picked before a match.";
            }
            _ => {}
        }
    }

    /// The order the villager beside the farmer is waiting for, if the bag holds it.
    fn order_here(&self) -> Option<usize> {
        let who = self.company?;
        if self.sailing || self.is_diving() || self.is_indoors() {
            return None;
        }
        self.errands
            .open
            .iter()
            .position(|order| order.who == who && self.can_fill(order))
    }

    pub(super) fn order_ready(&self) -> bool {
        self.order_here().is_some()
    }

    /// What F does for the villager beside the farmer.
    pub(super) fn order_label(&self) -> Option<String> {
        if let Some(at) = self.order_here() {
            return Some(format!("Give {}", self.errands.open[at].want.label()));
        }
        Some(match self.player_here()? {
            (_, Terms::Play(club)) => format!("Play {}", villagers::club_names(club)[0]),
            (who, _) => format!("Recruit {}", villagers::name(who)),
        })
    }

    /// Gives the villager beside the farmer what they asked for. They pay half as much again
    /// as the stand, and the town hears of it.
    pub(super) fn fill_order(&mut self) -> Option<String> {
        let order = self.errands.open.remove(self.order_here()?);
        let coins = self.hand_over(order.want) * 3 / 2 + 2;
        let paid = u32::try_from(coins).unwrap_or(u32::MAX);
        let Market { coins: purse, .. } = &mut self.market;
        *purse = purse.saturating_add(paid);
        self.errands.sold += coins;
        self.errands.filled += 1;
        self.message = "Order filled. The town trusts you more.";
        let heard = self.errands.earn();
        self.earn(coins / 4 + 2);
        Some(match heard {
            Some(news) => news.into(),
            None => format!("{}: Just right. +{coins} coins", order.patron()?.name),
        })
    }

    /// What `who` says when the farmer walks up, if it is more than small talk.
    pub(crate) fn asks(&self, who: &str, by_the_fire: bool) -> Option<String> {
        if let Some(order) = self.errands.open.iter().find(|order| order.who == who) {
            let want = order.want.label();
            return Some(if self.can_fill(order) {
                format!("You brought {want}? For me?")
            } else {
                format!("I could use {want}, whenever you have it.")
            });
        }
        if self.league.terms(who) == Some(Terms::Willing) {
            return Some(villagers::offer(who).into());
        }
        by_the_fire.then(|| {
            let lines = [
                "Good fire. Mind if I sit a while?",
                "You can see the whole burn from here. It’s greener than last year.",
                "Quiet out tonight. I like it.",
                "I’ll think of something I need by morning.",
            ];
            lines[hash(self.day, who.len() as u32) % lines.len()].into()
        })
    }

    /// Word of a win gets round once a day.
    pub(crate) fn won_match(&mut self) {
        if self.errands.cheered == self.day {
            return;
        }
        self.errands.cheered = self.day;
        self.message = self
            .errands
            .earn()
            .unwrap_or("The town is talking about your win.");
    }

    /// Open orders as `ready|what|who|where` lines, those that can be filled first.
    pub(super) fn order_lines(&self) -> String {
        let mut orders: Vec<_> = self.errands.open.iter().collect();
        orders.sort_by_key(|order| !self.can_fill(order));
        orders
            .into_iter()
            .filter_map(|order| {
                let patron = order.patron()?;
                let ready = self.can_fill(order);
                let want = order.want.label();
                Some(format!("{ready}|{want}|{}|{}", patron.name, patron.place))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The farmer's standing, how much trust the next rank takes, then what was heard so far.
    pub(super) fn trust_lines(&self) -> String {
        let rank = self.errands.rank();
        let next = RANKS.get(rank + 1).map_or(String::new(), |(at, ..)| {
            format!("{}/{at}", self.errands.trust)
        });
        let mut lines = vec![RANKS[rank].1.to_string(), next];
        lines.extend(
            RANKS[1..=rank]
                .iter()
                .rev()
                .map(|(.., news)| news.to_string()),
        );
        lines.join("\n")
    }

    /// The day-end card: the day, `what|how many` for all that was done, then `>` and a line
    /// for each thing waiting tomorrow.
    pub(super) fn day_report(&self) -> String {
        let [trees, herbs, fish, finds] = self.daily_counts().map(|n| n as u64);
        let mut lines = vec![self.day.to_string()];
        let done = [
            ("Plants harvested", u64::from(self.errands.grown)),
            ("Coins earned", self.errands.sold),
            ("Orders filled", u64::from(self.errands.filled)),
            ("Fruit picked", trees),
            ("Wild plants found", herbs),
            ("Fish caught", fish),
            ("Sea finds", finds),
        ];
        lines.extend(
            done.into_iter()
                .filter(|(_, n)| *n > 0)
                .map(|(what, n)| format!("{what}|{n}")),
        );
        lines.push(format!(">{}", crate::weather::forecast(self.day + 1)));
        let beds = |n: usize| {
            if n == 1 {
                "1 bed".into()
            } else {
                format!("{n} beds")
            }
        };
        let ripe = self
            .plots
            .iter()
            .filter(|plot| plot.ripens_tonight())
            .count();
        if ripe > 0 {
            lines.push(format!(">{} ready to harvest", beds(ripe)));
        }
        let dry = self.thirsty_beds();
        if dry > 0 {
            lines.push(format!(">{} too dry to grow tonight", beds(dry)));
        }
        if !self.shed.is_empty() {
            lines.push(">Cured harvest to collect".into());
        }
        if self.lab.brewing() {
            lines.push(">A cross under the bell in the greenhouse".into());
        }
        if self.coop.fed > 0 {
            lines.push(">Eggs in the coop".into());
        }
        lines.extend(self.errands.open.iter().take(2).filter_map(|order| {
            Some(format!(
                ">{} wants {}",
                order.patron()?.name,
                order.want.label()
            ))
        }));
        lines.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(who: &str, want: Want) -> Farm {
        let mut farm = Farm::default();
        farm.errands.open = vec![Order {
            who: who.into(),
            want,
            since: 1,
        }];
        farm
    }

    #[test]
    fn everyone_who_asks_lives_in_the_valley() {
        let cast: serde_json::Value =
            serde_json::from_str(include_str!("../../assets/farm/people/cast.json")).unwrap();
        let folk = cast["villagers"].as_array().unwrap();
        for patron in &PATRONS {
            let who = folk.iter().find(|who| who["id"] == patron.id);
            assert_eq!(who.expect(patron.id)["name"], patron.name);
        }
        for id in NEIGHBOURS {
            assert!(folk.iter().any(|who| who["id"] == id), "{id}");
        }
        for day in 0..400 {
            let [a, b] = guests(day);
            assert_ne!(a, b);
        }
    }

    #[test]
    fn an_order_takes_what_was_asked_pays_above_the_stand_and_is_filled_once() {
        let mut farm = asked("kenji", Fresh(Crop::Radish));
        farm.company = Some("kenji");
        farm.harvest[0] = 2;
        assert!(farm.fill_order().is_none());
        assert!(!farm.can_fill_any());
        farm.harvest[0] = 5;
        assert_eq!(farm.objective(), "Deliver an order");
        let (coins, stand) = (farm.market.coins, 3 * farm.plant_price(0));
        assert!(farm.fill_order().is_some());
        assert_eq!(farm.harvest[0], 2);
        assert!(u64::from(farm.market.coins - coins) > stand);
        assert_eq!(farm.errands.trust, 1);
        assert!(farm.fill_order().is_none());
    }

    #[test]
    fn only_the_one_who_asked_takes_it() {
        let mut farm = asked("nia", Apple);
        farm.fruit[0] = 1;
        farm.company = Some("kenji");
        assert!(!farm.order_ready());
        farm.company = Some("nia");
        assert!(farm.order_ready());
    }

    #[test]
    fn a_dish_leaves_the_bag_with_its_worth() {
        use super::super::{cooking::Method, dining};
        let mut farm = asked("marva", Dish);
        farm.company = Some("marva");
        for coins in [40, 9] {
            farm.dishes.push(dining::Dish {
                method: Method::Grill,
                species: 0,
                coins,
            });
        }
        (farm.waters.meals, farm.waters.meals_value) = (2, 49);
        farm.fill_order();
        assert_eq!((farm.waters.meals, farm.waters.meals_value), (1, 40));
        assert_eq!(farm.dishes.len(), 1);
    }

    #[test]
    fn orders_come_once_a_day_never_twice_from_one_person_and_make_way_after_a_week() {
        let mut errands = Errands::default();
        errands.restock(1);
        assert_eq!(errands.open.len(), OPEN[0]);
        errands.open.clear();
        errands.restock(1);
        assert!(errands.open.is_empty());
        errands.trust = 99;
        for day in 2..200 {
            errands.next_day(day);
            assert_eq!(errands.open.len(), OPEN[4]);
            let mut who: Vec<_> = errands.open.iter().map(|order| &order.who).collect();
            who.sort();
            who.dedup();
            assert_eq!(who.len(), OPEN[4]);
            assert!(errands.open.iter().all(|order| day - order.since < WEEK));
        }
    }

    #[test]
    fn a_win_counts_once_a_day_and_trust_brings_news() {
        let mut farm = Farm::default();
        farm.won_match();
        farm.won_match();
        assert_eq!(farm.errands.trust, 1);
        for day in 2..4 {
            farm.day = day;
            farm.won_match();
        }
        assert_eq!(farm.message, RANKS[1].2);
        assert!(farm.trust_lines().starts_with("Familiar face\n3/8\n"));
    }

    #[test]
    fn the_card_leaves_out_what_was_not_done() {
        let mut farm = Farm::default();
        farm.errands.grown = 4;
        let report = farm.day_report();
        assert!(report.starts_with("1\nPlants harvested|4\n>"));
        assert!(!report.contains("|0"));
    }
}
