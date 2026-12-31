use bevy::prelude::*;
use serde::{Deserialize, Deserializer, Serialize, de::Error};

use super::{
    Farm, coast, dock_at, horizontal, moored, near_pond,
    species::{self, SPECIES, Temper},
};

pub(super) const BOAT_MIN: Vec3 = Vec3::new(
    5.98 + super::shore::GAIN,
    super::shore::WATER_LEVEL + 0.18,
    -55.0,
);
pub(super) const BOAT_MAX: Vec3 = Vec3::new(
    66.0 + super::shore::GAIN,
    super::shore::WATER_LEVEL + 0.18,
    45.0,
);
const BITE_WINDOW: f32 = 4.5;
/// Metres from the port where offshore water begins, and where it turns deep.
const OFFSHORE_FROM: f32 = 25.0;
const DEEP_FROM: f32 = 50.0;
/// How far whoever casts may walk or drift before the line comes in.
const DRIFT: f32 = 8.0;
/// How close to the bank counts as beside the water.
const BANK: f32 = 1.4;
/// Seconds of holding for the longest throw.
const CHARGE: f32 = 1.2;
/// The shortest and longest wait for a bite, in seconds.
const BITE_AFTER: (f32, f32) = (2.0, 6.0);
/// Catches in a day before the fish turn wary, and how much slower they then bite.
const WARY_AFTER: u32 = 12;
const WARY_WAIT: f32 = 3.0;
/// A hook set this soon after the bite starts the fish part way in.
const PERFECT: f32 = 0.9;
/// Seconds a fish shudders before it runs or jumps.
const TELL: f32 = 0.45;
const LEAP: f32 = 0.8;
/// Reeling a line strained this much, short of breaking, brings the fish in faster.
const TAUT: (f32, f32) = (0.5, 0.85);
/// Seconds added to the wait by striking at a nibble.
const SPOOKED: f32 = 2.5;
/// Rain above this brings the rarer fish up.
const DRIZZLING: f32 = 0.2;

/// What bites depends on how far out the line goes in. In `Species::waters` order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Water {
    /// Anything cast from on foot: the bank, the dock and the pond.
    Shore,
    Coastal,
    Offshore,
    Deep,
}

impl Water {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Shore => "Shore",
            Self::Coastal => "Coastal water",
            Self::Offshore => "Offshore",
            Self::Deep => "Deep water",
        }
    }
}

/// Whether someone on foot can reach the sea or the pond from here.
pub(super) fn by_water(position: Vec2) -> bool {
    position.x >= coast(position.y) - BANK
        || near_pond(position)
        || crate::world::sculpt::rock(position)
        || position.distance(dock_at()) < 1.42
}

/// On boulders stacked well out from the coast.
fn far_rock(at: Vec2) -> bool {
    crate::world::sculpt::rock(at) && at.x > coast(at.y) + 6.0
}

/// The water a line would land in: all of it can be fished.
pub(super) fn water_at(position: Vec2, sailing: bool) -> Option<Water> {
    if !sailing {
        return by_water(position).then_some(
            if super::tideflat::far_out(position) || far_rock(position) {
                Water::Coastal
            } else {
                Water::Shore
            },
        );
    }
    Some(match position.distance(dock_at()) {
        out if out < OFFSHORE_FROM => Water::Coastal,
        out if out < DEEP_FROM => Water::Offshore,
        _ => Water::Deep,
    })
}

#[derive(Clone, Copy, Debug, Deref, DerefMut, PartialEq, Eq)]
pub(super) struct FishCounts([u32; species::COUNT]);

impl Default for FishCounts {
    fn default() -> Self {
        Self([0; species::COUNT])
    }
}

impl Serialize for FishCounts {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.as_slice().serialize(serializer)
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub(super) struct Waters {
    /// Fish landed before they had weights. No more are added.
    pub(super) mackerel: u32,
    pub(super) snapper: u32,
    /// Catches taken today in each water, in `Water` order.
    #[serde(default)]
    pub(super) today: [u8; 4],
    /// Weighed fish not yet sold, by species, and what they will fetch.
    #[serde(default, deserialize_with = "every_species")]
    pub(super) basket: FishCounts,
    #[serde(default)]
    pub(super) basket_value: u32,
    /// Cooked dishes not yet sold, and what they will fetch.
    #[serde(default)]
    pub(super) meals: u32,
    #[serde(default)]
    pub(super) meals_value: u32,
    /// The journal: how many of each were ever landed, and the heaviest in grams.
    #[serde(default, deserialize_with = "every_species")]
    pub(super) caught: FishCounts,
    #[serde(default, deserialize_with = "every_species")]
    pub(super) best: FishCounts,
    /// The day each heaviest was landed, or 0 for a record from before days were kept.
    #[serde(default, deserialize_with = "every_species")]
    pub(super) best_day: FishCounts,
}

/// A save from before a species was added lists fewer.
fn every_species<'de, D: Deserializer<'de>>(deserializer: D) -> Result<FishCounts, D::Error> {
    let stored = Vec::<u32>::deserialize(deserializer)?;
    if stored.len() > species::COUNT {
        return Err(D::Error::custom("unexpected species count"));
    }
    let mut counts = [0; species::COUNT];
    counts[..stored.len()].copy_from_slice(&stored);
    Ok(FishCounts(counts))
}

/// What the hooked fish is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Move {
    #[default]
    Calm,
    /// About to run or jump.
    Tell,
    Run,
    Leap,
}

/// The struggle once a fish is hooked. Tension and progress run from 0 to 1.
#[derive(Clone, Copy)]
pub(super) struct Fight {
    species: usize,
    grams: u32,
    /// The line snaps when this fills.
    pub(super) tension: f32,
    /// The fish is landed when this fills and lost when it empties.
    pub(super) progress: f32,
    pub(super) act: Move,
    /// Seconds left of it, and how long it lasts in all.
    left: f32,
    lasts: f32,
    /// Runs and jumps made so far.
    bout: u32,
    seed: f32,
    elapsed: f32,
    last: f32,
    /// How much of the usual strain the rod lets through.
    strain: f32,
    holding: bool,
    perfect: bool,
}

impl Fight {
    fn new(species: usize, grams: u32, now: f32) -> Self {
        Self {
            species,
            grams,
            tension: 0.2,
            progress: 0.3,
            act: Move::Calm,
            // The first run comes early, before the line can be hauled in.
            left: 0.7,
            lasts: 0.7,
            bout: 0,
            seed: now,
            elapsed: 0.0,
            last: now,
            strain: 1.0,
            holding: false,
            perfect: false,
        }
    }

    /// Whether the fish is pulling: a run or a jump.
    pub(super) fn surging(&self) -> bool {
        matches!(self.act, Move::Run | Move::Leap)
    }

    /// The line is strained just enough to bring the fish in fast.
    pub(super) fn taut(&self) -> bool {
        (TAUT.0..TAUT.1).contains(&self.tension)
    }

    /// Set in time, for the first second of the fight.
    pub(super) fn struck_well(&self) -> bool {
        self.perfect && self.elapsed < 1.0
    }

    /// How far through the current move the fish is.
    pub(super) fn through(&self) -> f32 {
        (1.0 - self.left / self.lasts).clamp(0.0, 1.0)
    }

    fn next_move(&mut self) {
        let temper = SPECIES[self.species].temper;
        let (act, lasts) = match self.act {
            Move::Calm => (Move::Tell, TELL),
            Move::Tell if temper == Temper::Leaper && self.bout % 2 == 1 => (Move::Leap, LEAP),
            Move::Tell => {
                let lasts = match temper {
                    Temper::Steady => 0.6,
                    Temper::Darter => 0.55,
                    Temper::Diver => 1.5,
                    Temper::Leaper => 0.9,
                };
                (Move::Run, lasts)
            }
            Move::Run | Move::Leap => {
                self.bout += 1;
                let (short, long) = match temper {
                    Temper::Steady => (1.6, 2.6),
                    Temper::Darter => (0.7, 1.5),
                    Temper::Diver => (1.8, 2.6),
                    Temper::Leaper => (1.1, 2.0),
                };
                let rest = short + (long - short) * roll(self.seed, 10 + u64::from(self.bout));
                (Move::Calm, rest)
            }
        };
        (self.act, self.left, self.lasts) = (act, lasts, lasts);
    }

    fn step(&mut self, dt: f32, holding: bool) {
        let fish = &SPECIES[self.species];
        let rank = fish.rarity as u8 as f32;
        // Where this one sits between the lightest and the heaviest of its kind.
        let size =
            self.grams.saturating_sub(fish.grams.0) as f32 / (fish.grams.1 - fish.grams.0) as f32;
        self.elapsed += dt;
        self.left -= dt;
        if self.left <= 0.0 {
            self.next_move();
        }
        self.holding = holding;
        let drag = match (self.act, fish.temper) {
            (Move::Run, Temper::Steady) => 1.6,
            (Move::Run, Temper::Darter) => 2.2,
            (Move::Run, _) => 2.0,
            _ => 1.0,
        };
        if holding {
            let rise = if self.act == Move::Leap {
                // Hanging on to a jumping fish all but breaks the line.
                1.6
            } else {
                (0.34 + 0.05 * rank) * (1.0 + 0.25 * size) * drag
            };
            let gain =
                (0.26 - 0.02 * rank) * (1.0 - 0.2 * size) * if self.taut() { 1.5 } else { 1.0 };
            self.progress += match self.act {
                Move::Calm | Move::Tell => gain,
                Move::Run => gain * 0.4,
                Move::Leap => 0.0,
            } * dt;
            self.tension += rise * self.strain * dt;
        } else {
            let ease = if self.surging() { 0.45 } else { 0.7 };
            self.tension = (self.tension - ease * dt).max(0.0);
            // A running fish takes line back; a jumping one is let be.
            let slip = match self.act {
                Move::Calm | Move::Tell => 0.04 + 0.006 * rank,
                Move::Run => 0.07 + 0.012 * rank,
                Move::Leap => 0.0,
            };
            self.progress -= slip * dt;
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Stage {
    /// Winding up: the longer the hold, the farther the throw.
    Charging,
    Waiting {
        bite: f32,
    },
    Reeling(Fight),
}

#[derive(Clone, Copy)]
pub(super) struct Cast {
    water: Water,
    /// Where it was thrown from, and whether from the boat.
    from: Vec2,
    sailing: bool,
    /// When the wind-up began, or once thrown, when the float left.
    since: f32,
    power: f32,
    /// Which way the player pointed the throw; straight ahead if they did not.
    toward: Option<Vec2>,
    pub(super) stage: Stage,
}

/// What the rod and line are doing this frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tackle {
    pub(crate) charging: bool,
    /// Seconds since the throw.
    pub(crate) out: f32,
    pub(crate) power: f32,
    /// Rises and falls as the fish tries the bait, before it bites.
    pub(crate) nibble: f32,
    pub(crate) biting: bool,
    /// Line tension once hooked.
    pub(crate) tension: Option<f32>,
    pub(crate) act: Move,
    /// How far through that move the fish is, and which fish it is.
    pub(crate) through: f32,
    pub(crate) species: usize,
    pub(crate) reeling: bool,
}

/// A fish that got away, for the splash and the message.
#[derive(Clone, Copy)]
pub(super) struct Loss {
    pub(super) snapped: bool,
    pub(super) at: f32,
    /// Where on the water it was.
    pub(super) reach: f32,
}

/// The fish just landed, for the card and the model held up.
#[derive(Clone, Copy)]
pub(super) struct Catch {
    pub(super) species: usize,
    pub(super) grams: u32,
    pub(super) coins: u32,
    /// The first of its kind, or the heaviest yet.
    pub(super) first: bool,
    pub(super) record: bool,
    pub(super) at: f32,
    /// Where on the water it came from.
    pub(super) reach: f32,
    /// When the player put it away.
    pub(super) stowed: Option<f32>,
}

/// A number from 0 to 1 that differs from moment to moment.
fn roll(now: f32, salt: u64) -> f32 {
    let mut x = (u64::from(now.to_bits()) ^ (salt << 32)).wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    (((x ^ (x >> 31)) >> 40) as f32) / (1u64 << 24) as f32
}

/// Seconds a catch is held before it can be put away; the card's "F" appears then.
const CARD_HOLD: f32 = 1.6;
/// Seconds it stays up if left alone.
pub(super) const CARD_SHOWN: f32 = 10.0;
/// Seconds after putting it away before the rod can be thrown again.
const CARD_REST: f32 = 0.6;

fn reach(power: f32) -> f32 {
    1.6 + 7.2 * power
}

impl Farm {
    pub(crate) fn tackle(&self, now: f32) -> Option<Tackle> {
        let cast = self.cast?;
        let mut tackle = Tackle {
            charging: false,
            out: now - cast.since,
            power: cast.power,
            nibble: 0.0,
            biting: false,
            tension: None,
            act: Move::Calm,
            through: 0.0,
            species: 0,
            reeling: false,
        };
        match cast.stage {
            Stage::Charging => {
                tackle.charging = true;
                tackle.out = 0.0;
                tackle.power = ((now - cast.since) / CHARGE).clamp(0.0, 1.0);
            }
            Stage::Waiting { bite } => {
                tackle.biting = now >= bite;
                // Two tries at the bait before it takes it.
                tackle.nibble = [1.1, 0.55]
                    .into_iter()
                    .map(|early| (now - (bite - early)) / 0.22)
                    .find(|part| (0.0..1.0).contains(part))
                    .map_or(0.0, |part| (part * std::f32::consts::PI).sin());
            }
            Stage::Reeling(fight) => {
                tackle.biting = true;
                tackle.tension = Some(fight.tension);
                tackle.act = fight.act;
                tackle.through = fight.through();
                tackle.species = fight.species;
                tackle.reeling = fight.holding;
            }
        }
        Some(tackle)
    }

    /// Whether a click should hook or reel: something has the bait.
    pub(super) fn on_the_line(&self, now: f32) -> bool {
        self.cast.is_some_and(|cast| match cast.stage {
            Stage::Waiting { bite } => now >= bite,
            Stage::Reeling(_) => true,
            Stage::Charging => false,
        })
    }

    pub(crate) fn cast_toward(&self) -> Option<Vec2> {
        self.cast.and_then(|cast| cast.toward)
    }

    /// Points the throw while it is still winding up.
    pub(super) fn aim_cast(&mut self, toward: Vec2) -> bool {
        let Some(cast) = self
            .cast
            .as_mut()
            .filter(|cast| matches!(cast.stage, Stage::Charging))
        else {
            return false;
        };
        cast.toward = toward.try_normalize();
        true
    }

    /// How far out the float is, drawn in as the fish is reeled.
    pub(super) fn float_distance(&self) -> f32 {
        self.cast.map_or(0.0, |cast| match cast.stage {
            Stage::Reeling(fight) => reach(cast.power) * (1.0 - 0.6 * fight.progress),
            _ => reach(cast.power),
        })
    }

    /// How full the throw is while winding up.
    pub(super) fn wind_up(&self, now: f32) -> Option<f32> {
        self.cast
            .filter(|cast| matches!(cast.stage, Stage::Charging))
            .map(|cast| ((now - cast.since) / CHARGE).clamp(0.0, 1.0))
    }

    pub(super) fn update_fishing(&mut self, at: Vec2, sailing: bool, now: f32, holding: bool) {
        let Some(mut cast) = self.cast else {
            return;
        };
        if sailing != cast.sailing
            || water_at(at, sailing).is_none()
            || at.distance(cast.from) > DRIFT
        {
            self.cast = None;
            self.message = "Line reeled in as you moved off.";
            return;
        }
        match cast.stage {
            Stage::Charging if !holding => {
                cast.power = ((now - cast.since) / CHARGE).clamp(0.0, 1.0);
                cast.since = now;
                let mut wait = BITE_AFTER.0 + (BITE_AFTER.1 - BITE_AFTER.0) * roll(now, 1);
                wait *= self.gear.ease();
                if self.caught_today() >= WARY_AFTER {
                    wait *= WARY_WAIT;
                }
                cast.stage = Stage::Waiting { bite: now + wait };
                self.message = "";
            }
            Stage::Charging => (),
            Stage::Waiting { bite } if now > bite + BITE_WINDOW + self.hook_grace() => {
                self.cast = None;
                self.lose(&cast, false, now);
                return;
            }
            Stage::Waiting { .. } => (),
            Stage::Reeling(mut fight) => {
                let dt = (now - fight.last).clamp(0.0, 0.1);
                fight.last = now;
                fight.step(dt, holding);
                if fight.tension >= 1.0 {
                    self.lose(&cast, true, now);
                    return;
                }
                if fight.progress <= 0.0 {
                    self.lose(&cast, false, now);
                    return;
                }
                if fight.progress >= 1.0 {
                    self.cast = None;
                    self.land(cast.water, fight, reach(cast.power), now);
                    return;
                }
                cast.stage = Stage::Reeling(fight);
            }
        }
        self.cast = Some(cast);
    }

    fn lose(&mut self, cast: &Cast, snapped: bool, now: f32) {
        self.lost = Some(Loss {
            snapped,
            at: now,
            reach: self.float_distance(),
        });
        self.cast = None;
        self.message = if snapped {
            "The line snapped!"
        } else if cast.water == Water::Shore {
            "It slipped the hook."
        } else {
            "It got away."
        };
    }

    fn caught_today(&self) -> u32 {
        self.waters.today.iter().copied().map(u32::from).sum()
    }

    /// F pressed by the water: wind up a throw, or set the hook.
    pub(super) fn fish_at(&mut self, at: Vec2, sailing: bool, now: f32) {
        match self.cast {
            None => {
                let Some(water) = water_at(at, sailing) else {
                    return;
                };
                // A fresh catch is never fished over: the card holds, a press only puts it
                // away, and the next throw waits a moment so that mashing does nothing.
                if let Some(catch) = &mut self.catch {
                    if let Some(stowed) = catch.stowed {
                        if now - stowed < CARD_REST {
                            return;
                        }
                    } else if now - catch.at < CARD_HOLD {
                        return;
                    } else if now - catch.at < CARD_SHOWN {
                        catch.stowed = Some(now);
                        return;
                    }
                }
                self.catch = None;
                self.lost = None;
                self.cast = Some(Cast {
                    water,
                    from: at,
                    sailing,
                    since: now,
                    power: 0.0,
                    toward: None,
                    stage: Stage::Charging,
                });
                self.message = "";
            }
            Some(mut cast) => match cast.stage {
                Stage::Waiting { bite } if now >= bite => {
                    // The same wrapped clock the sky is drawn from.
                    let rain = crate::weather::at(now.rem_euclid(3600.0)).rain > DRIZZLING;
                    let index = species::pick(
                        cast.water as usize,
                        cast.power,
                        rain,
                        self.hidden_water,
                        !cast.sailing
                            && (super::port::far_out(cast.from)
                                || super::tideflat::far_out(cast.from)
                                || far_rock(cast.from)),
                        roll(now, 2),
                    );
                    let grams = species::weigh(&SPECIES[index], roll(now, 3));
                    let mut fight = Fight::new(index, grams, now);
                    // Developer mode never snaps a line.
                    fight.strain = if self.dev { 0.0 } else { self.gear.ease() };
                    if now - bite <= PERFECT {
                        fight.perfect = true;
                        fight.progress += 0.15;
                    }
                    cast.stage = Stage::Reeling(fight);
                    self.cast = Some(cast);
                    self.message = "";
                }
                // Striking at a nibble spooks it; an early click otherwise does nothing.
                Stage::Waiting { bite } => {
                    if self.tackle(now).is_some_and(|tackle| tackle.nibble > 0.0) {
                        cast.stage = Stage::Waiting {
                            bite: bite + SPOOKED,
                        };
                        self.cast = Some(cast);
                        self.message = "Too soon!";
                    }
                }
                // Reeling is held, not pressed.
                Stage::Reeling(_) | Stage::Charging => (),
            },
        }
    }

    fn land(&mut self, water: Water, fight: Fight, reach: f32, now: f32) {
        let Fight { species, grams, .. } = fight;
        let fish = &SPECIES[species];
        let coins = species::value(fish, grams);
        let level = self.fishing_level();
        let waters = &mut self.waters;
        let first = waters.caught[species] == 0;
        let record = !first && grams > waters.best[species];
        if first || record {
            waters.best_day[species] = self.day;
        }
        waters.caught[species] = waters.caught[species].saturating_add(1);
        waters.best[species] = waters.best[species].max(grams);
        waters.basket[species] = waters.basket[species].saturating_add(1);
        waters.basket_value = waters.basket_value.saturating_add(coins);
        let today = &mut waters.today[water as usize];
        *today = today.saturating_add(1);
        self.message = if self.caught_today() == WARY_AFTER {
            "The fish are wary now. Bites are slower until tomorrow."
        } else {
            // The catch card says the rest.
            ""
        };
        self.fishing_grew(level);
        self.catch = Some(Catch {
            species,
            grams,
            coins,
            first,
            record,
            at: now,
            reach,
            stowed: None,
        });
    }
}

/// The way home.
pub(super) fn route(position: Vec2) -> String {
    bearing("Port", position, horizontal(moored()))
}

pub(super) fn bearing(name: &str, from: Vec2, to: Vec2) -> String {
    let offset = to - from;
    let distance = offset.length().round() as u32;
    if distance < 1 {
        return format!("{name} · here");
    }
    format!("{name} · {distance} m {}", compass(offset))
}

pub(super) fn compass(offset: Vec2) -> &'static str {
    const DIRECTIONS: [&str; 8] = ["E", "SE", "S", "SW", "W", "NW", "N", "NE"];
    let octant = (offset.y.atan2(offset.x) / std::f32::consts::FRAC_PI_4).round() as i32;
    DIRECTIONS[octant.rem_euclid(8) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    /// Casts from the boat at `at`, hooks and reels, holding whenever `hold` says to.
    /// Returns when it ended.
    fn play(farm: &mut Farm, at: Vec2, mut now: f32, hold: impl Fn(&Fight) -> bool) -> f32 {
        farm.catch = None;
        farm.fish_at(at, true, now);
        now += FRAME;
        farm.update_fishing(at, true, now, false);
        while let Some(cast) = farm.cast {
            now += FRAME;
            match cast.stage {
                Stage::Waiting { bite } if now >= bite => farm.fish_at(at, true, now),
                Stage::Reeling(fight) => farm.update_fishing(at, true, now, hold(&fight)),
                _ => farm.update_fishing(at, true, now, false),
            }
        }
        now
    }

    fn careful(fight: &Fight) -> bool {
        fight.tension < 0.7 && fight.act != Move::Leap
    }

    fn landed(farm: &Farm) -> u32 {
        farm.waters.basket.iter().sum()
    }

    const AT: Vec2 = Vec2::new(20.0, -20.0);

    #[test]
    fn holding_reels_it_in_but_holding_through_every_pull_snaps_the_line() {
        let mut eased = Fight::new(0, 100, 0.0);
        let mut greedy = Fight::new(0, 100, 0.0);
        for _ in 0..2000 {
            if eased.progress < 1.0 {
                let hold = careful(&eased) && !eased.surging();
                eased.step(1.0 / 60.0, hold);
                assert!(eased.tension < 1.0 && eased.progress > 0.0);
            }
            if greedy.tension < 1.0 && greedy.progress < 1.0 {
                greedy.step(1.0 / 60.0, true);
            }
        }
        assert!(eased.progress >= 1.0);
        assert!(greedy.tension >= 1.0);
    }

    #[test]
    fn any_water_can_be_fished_and_it_deepens_away_from_port() {
        for (out, water) in [
            (5.0, Water::Coastal),
            (30.0, Water::Offshore),
            (60.0, Water::Deep),
        ] {
            assert_eq!(water_at(dock_at() + Vec2::X * out, true), Some(water));
        }
        for bank in [
            dock_at(),
            Vec2::new(coast(0.0) - 0.2, 0.0),
            super::super::POND,
        ] {
            assert_eq!(water_at(bank, false), Some(Water::Shore));
        }
        assert_eq!(water_at(Vec2::ZERO, false), None);
    }

    #[test]
    fn a_longer_hold_throws_farther() {
        for (held, expected) in [(0.0, reach(0.0)), (CHARGE * 3.0, reach(1.0))] {
            let mut farm = Farm::default();
            farm.fish_at(AT, true, 0.0);
            farm.update_fishing(AT, true, held, true);
            farm.update_fishing(AT, true, held, false);
            assert_eq!(farm.float_distance(), expected);
        }
    }

    #[test]
    fn drifting_far_or_mooring_reels_the_line_in() {
        for (at, sailing) in [(AT + Vec2::X * (DRIFT + 1.0), true), (dock_at(), false)] {
            let mut farm = Farm::default();
            farm.fish_at(AT, true, 0.0);
            farm.update_fishing(AT + Vec2::X, true, 0.1, true);
            assert!(farm.cast.is_some());
            farm.update_fishing(at, sailing, 1.0, false);
            assert!(farm.cast.is_none());
        }
    }

    #[test]
    fn easing_off_lands_even_the_strongest_fish() {
        for (species, fish, grams) in every_size() {
            let mut farm = Farm::default();
            let mut fight = Fight::new(species, grams, 0.0);
            for _ in 0..3600 {
                let holding = careful(&fight);
                fight.step(FRAME, holding);
                assert!(fight.tension < 1.0 && fight.progress > 0.0);
                if fight.progress >= 1.0 {
                    break;
                }
            }
            assert!(fight.progress >= 1.0, "{}", fish.name);
            farm.land(Water::Shore, fight, 2.0, 0.0);
            assert_eq!(farm.waters.caught[species], 1);
        }
    }

    fn every_size() -> impl Iterator<Item = (usize, &'static species::Species, u32)> {
        SPECIES.iter().enumerate().flat_map(|(index, fish)| {
            [fish.grams.0, fish.grams.1].map(|grams| (index, fish, grams))
        })
    }

    #[test]
    fn no_fish_can_simply_be_hauled_in() {
        for (species, fish, grams) in every_size() {
            let mut fight = Fight::new(species, grams, 0.0);
            // Even with the head start of a perfect hook.
            fight.progress += 0.15;
            while fight.tension < 1.0 && fight.progress < 1.0 {
                fight.step(FRAME, true);
            }
            assert!(fight.tension >= 1.0, "{}", fish.name);
        }
    }

    #[test]
    fn only_leapers_jump_and_every_move_is_told_first() {
        for (species, fish, grams) in every_size() {
            let mut fight = Fight::new(species, grams, 3.0);
            let (mut before, mut leapt) = (fight.act, false);
            for _ in 0..1200 {
                fight.step(FRAME, false);
                if fight.act != before && fight.surging() {
                    assert_eq!(before, Move::Tell, "{}", fish.name);
                }
                leapt |= fight.act == Move::Leap;
                before = fight.act;
            }
            assert_eq!(leapt, fish.temper == Temper::Leaper, "{}", fish.name);
        }
    }

    #[test]
    fn a_quick_hook_is_rewarded_and_an_early_one_spooks() {
        for (late, head_start) in [(0.1, true), (PERFECT + 0.5, false)] {
            let mut farm = Farm::default();
            farm.fish_at(AT, true, 0.0);
            farm.update_fishing(AT, true, 0.1, false);
            let Some(Stage::Waiting { bite }) = farm.cast.map(|cast| cast.stage) else {
                panic!("waiting");
            };
            farm.fish_at(AT, true, bite + late);
            let Some(Stage::Reeling(fight)) = farm.cast.map(|cast| cast.stage) else {
                panic!("hooked");
            };
            assert_eq!(fight.struck_well(), head_start);
        }
        let mut farm = Farm::default();
        farm.fish_at(AT, true, 0.0);
        farm.update_fishing(AT, true, 0.1, false);
        let Some(Stage::Waiting { bite }) = farm.cast.map(|cast| cast.stage) else {
            panic!("waiting");
        };
        // Partway through the second nibble.
        farm.fish_at(AT, true, bite - 0.45);
        assert!(matches!(
            farm.cast.map(|cast| cast.stage),
            Some(Stage::Waiting { bite: later }) if later == bite + SPOOKED
        ));
    }

    #[test]
    fn the_reel_says_when_to_hold_and_when_to_let_go() {
        for (act, tension, word) in [
            (Move::Calm, 0.4, "Hold"),
            (Move::Calm, 0.85, "Let go"),
            (Move::Run, 0.4, "Let go"),
            (Move::Leap, 0.4, "Let go"),
        ] {
            let mut farm = Farm::default();
            farm.fish_at(AT, true, 0.0);
            let mut fight = Fight::new(0, 100, 0.0);
            (fight.act, fight.tension) = (act, tension);
            farm.cast.as_mut().unwrap().stage = Stage::Reeling(fight);
            let reel = farm.reel(1.0).unwrap();
            assert_eq!((reel.word, reel.pulling), (word, word == "Let go"));
            assert_eq!(reel.fill, tension);
        }
    }

    #[test]
    fn hauling_snaps_the_line_and_idling_loses_the_fish() {
        for hauling in [true, false] {
            let mut farm = Farm::default();
            play(&mut farm, AT, 0.0, |_| hauling);
            assert_eq!((landed(&farm), farm.caught_today()), (0, 0));
            assert_eq!(farm.lost.map(|lost| lost.snapped), Some(hauling));
        }
    }

    #[test]
    fn mashing_f_cannot_throw_the_catch_away() {
        let mut farm = Farm::default();
        let landed = play(&mut farm, AT, 0.0, careful);
        farm.fish_at(AT, true, landed + 0.2);
        assert!(farm.cast.is_none() && farm.showing_catch(landed + 0.2));
        farm.fish_at(AT, true, landed + CARD_HOLD + 0.1);
        assert!(farm.cast.is_none() && !farm.showing_catch(landed + CARD_HOLD + 0.1));
        farm.fish_at(AT, true, landed + CARD_HOLD + 0.2);
        assert!(farm.cast.is_none());
        farm.fish_at(AT, true, landed + CARD_HOLD + 0.2 + CARD_REST);
        assert!(farm.cast.is_some());
    }

    #[test]
    fn a_catch_is_weighed_priced_and_recorded() {
        let mut farm = Farm::default();
        play(&mut farm, AT, 0.0, careful);
        let catch = farm.catch.expect("a fish");
        let fish = &SPECIES[catch.species];
        assert!(catch.first && !catch.record);
        assert!((fish.grams.0..=fish.grams.1).contains(&catch.grams));
        assert_eq!(farm.waters.basket_value, species::value(fish, catch.grams));
        assert_eq!(farm.waters.best[catch.species], catch.grams);
        assert_eq!(farm.waters.best_day[catch.species], farm.day);
    }

    #[test]
    fn a_full_day_slows_the_bites_but_never_stops_them() {
        let mut farm = Farm::default();
        let mut now = 0.0;
        for _ in 0..WARY_AFTER + 2 {
            now = play(&mut farm, AT, now + 1.0, careful);
        }
        assert_eq!(landed(&farm), WARY_AFTER + 2);
        farm.sleep();
        assert_eq!(farm.caught_today(), 0);
    }

    #[test]
    fn twelve_species_saves_keep_their_slots_and_round_trip_new_fish() {
        let mut waters = Waters::default();
        let mut saved = serde_json::to_value(waters).unwrap();
        saved["caught"] = serde_json::json!([2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3]);
        waters = serde_json::from_value(saved).unwrap();
        assert_eq!(
            (waters.caught[0], waters.caught[11], waters.caught[12]),
            (2, 3, 0)
        );
        waters.best[47] = 42000;
        waters.basket[47] = 1;
        let encoded = serde_json::to_string(&waters).unwrap();
        assert_eq!(serde_json::from_str::<Waters>(&encoded).unwrap(), waters);
    }

    #[test]
    fn old_saves_load_with_an_empty_journal() {
        let waters: Waters =
            serde_json::from_str(r#"{"mackerel":2,"snapper":1,"charted":[true,false,false]}"#)
                .expect("old waters");
        assert_eq!((waters.mackerel, waters.snapper), (2, 1));
        assert_eq!(*waters.caught, [0; species::COUNT]);
    }
}
