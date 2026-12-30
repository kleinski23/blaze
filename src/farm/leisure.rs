//! Time off: put some music on, lie back, or smoke the harvest.

use super::{Crop, Farm, high::Perk};
use crate::character::Player;
#[cfg(test)]
use bevy::math::Vec2;

/// How long a clip takes to fade in over sitting, and out again.
const FADE: f32 = 0.4;
/// How long the camera takes to come in on the farmer, and to draw back.
const CLOSE_IN: f32 = 0.8;
/// A joint burns for this many goes round its clip.
pub(super) const LAPS: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Leisure {
    Music,
    Relax,
    Joint,
    Bong,
    Gravity,
    /// Rolling a joint: not one of the wheel's pastimes, and over once it is rolled.
    Roll,
}

impl Leisure {
    /// In the order of the number keys.
    pub(super) const ALL: [Self; 5] = [
        Self::Music,
        Self::Relax,
        Self::Joint,
        Self::Bong,
        Self::Gravity,
    ];

    pub(crate) fn clip(self) -> &'static str {
        match self {
            Self::Music => "music",
            Self::Relax => "relax",
            Self::Joint => "joint",
            Self::Bong => "bong",
            Self::Gravity => "gravity",
            Self::Roll => "roll",
        }
    }

    /// The length of the clip; music and lounging go round until the farmer gets up.
    fn seconds(self) -> f32 {
        match self {
            Self::Music | Self::Relax => 6.0,
            Self::Joint => LAPS * 10.0,
            Self::Bong => 9.0,
            Self::Gravity => 12.0,
            Self::Roll => 5.0,
        }
    }

    /// How far one go fills the highness meter.
    fn hit(self) -> f32 {
        match self {
            Self::Music | Self::Relax | Self::Roll => 0.0,
            Self::Joint => 0.4,
            Self::Bong => 0.55,
            Self::Gravity => 0.7,
        }
    }

    /// Whether it can be had on one's feet.
    pub(crate) fn standing_ok(self) -> bool {
        matches!(self, Self::Music | Self::Joint | Self::Bong | Self::Roll)
    }

    pub(super) fn smokes(self) -> bool {
        !matches!(self, Self::Music | Self::Relax | Self::Roll)
    }

    /// Whether it runs its course, where music and lounging go on.
    fn ends(self) -> bool {
        self.smokes() || self == Self::Roll
    }

    /// How thick the smoke standing in the glass is, from 0 to 1: it gathers while the bowl
    /// burns and goes as it is drawn down.
    pub(super) fn chamber(self, at: f32) -> f32 {
        let (rise, full, draw, empty) = match self {
            Self::Bong => (1.2, 3.8, 4.3, 5.8),
            Self::Gravity => (1.2, 3.8, 6.4, 8.2),
            _ => return 0.0,
        };
        let ramp = |from: f32, to: f32| ((at - from) / (to - from)).clamp(0.0, 1.0);
        ramp(rise, full) - ramp(draw, empty)
    }

    /// When smoke leaves the lips.
    pub(super) fn breathes_out(self, at: f32) -> bool {
        let spans: &[(f32, f32)] = match self {
            Self::Music | Self::Relax | Self::Roll => &[],
            Self::Joint => &[(3.2, 4.4), (7.8, 9.0)],
            Self::Bong => &[(6.6, 8.2)],
            Self::Gravity => &[(9.6, 11.2)],
        };
        spans.iter().any(|&(from, to)| (from..to).contains(&at))
    }
}

/// What the farmer is doing with their time off, and for how long.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Spell {
    pub(crate) what: Leisure,
    pub(crate) elapsed: f32,
    /// On their feet rather than sitting; only music, joints and the bong can be had that way.
    pub(crate) standing: bool,
    /// Whether they have walked off with it: only the arm then plays the clip.
    pub(crate) strolled: bool,
}

impl Spell {
    /// The animation clip to play.
    pub(crate) fn clip(self) -> &'static str {
        match (self.what, self.standing) {
            (Leisure::Music, true) => "music_stand",
            (Leisure::Joint, true) => "joint_stand",
            (Leisure::Bong, true) => "bong_stand",
            (Leisure::Roll, true) => "roll_stand",
            (what, _) => what.clip(),
        }
    }

    pub(crate) fn clip_time(self) -> f32 {
        if self.what == Leisure::Joint && self.elapsed < self.what.seconds() {
            self.elapsed % (self.what.seconds() / LAPS)
        } else if self.what == Leisure::Joint {
            self.what.seconds() / LAPS
        } else if self.what.ends() {
            self.elapsed.min(self.what.seconds())
        } else {
            self.elapsed % self.what.seconds()
        }
    }

    pub(crate) fn weight(self) -> f32 {
        let left = if self.what.ends() {
            self.what.seconds() - self.elapsed
        } else {
            FADE
        };
        (self.elapsed.min(left) / FADE).clamp(0.0, 1.0)
    }

    fn over(self) -> bool {
        self.what.ends() && self.elapsed >= self.what.seconds()
    }
}

fn tasting_note(crop: Crop) -> &'static str {
    match crop {
        Crop::Radish => "Blue Dream: sweet berry, clear-headed.",
        Crop::Bean => "Acapulco Gold: toffee and earth, warm.",
        Crop::Tomato => "Purple Haze: grape and spice, dreamy.",
        Crop::TideCitrus => "Sour Diesel: sharp fuel and lemon, lively.",
        Crop::BerryHollow => "Strawberry Cough: ripe berry, tickles.",
        Crop::PineRidge => "OG Kush: pine and pepper, heavy.",
        Crop::Filipino => "Cedar Haze: fresh cut grass, easy.",
        Crop::HangKrarok => "Hang Krarok: citrus and herbs, bright.",
        Crop::PaleLaurel => "Pale Laurel: bay leaf and cream, soft.",
        Crop::TealLantern => "Teal Lantern: sea mint, glowing.",
        Crop::HoneyCrown => "Honey Crown: warm honeycomb, golden.",
        Crop::LemonGrove => "Lemon Grove: candied peel, sunny.",
        Crop::EmberMarigold => "Ember Marigold: smoke and orange, toasty.",
        Crop::OrchidDusk => "Orchid Dusk: vanilla and plum, velvety.",
        Crop::Firecracker => "Firecracker: ginger and chilli, sparkling.",
        Crop::Glacier => "Glacier: cold pine, wide awake.",
        Crop::RoyalViolet => "Royal Violet: violets and cognac, regal.",
        Crop::MidnightIndigo => "Midnight Indigo: blackcurrant, starlit.",
        Crop::RubyThistle => "Ruby Thistle: cherry and heather, glowing.",
    }
}

impl Farm {
    pub(crate) fn spell(&self) -> Option<Spell> {
        self.leisure
    }

    /// The spell to show in their hands: work has the joint put by until it is done.
    pub(crate) fn in_hand(&self) -> Option<Spell> {
        self.leisure
            .filter(|spell| spell.what != Leisure::Joint || self.acting().is_none())
    }

    /// Rolls one plant of `strain` into a joint to smoke later. Cured ones go first.
    pub(super) fn roll(&mut self, strain: usize) {
        if !self.take_bud(strain) {
            self.message = "None of that strain to roll.";
            return;
        }
        self.joints[strain] = self.joints[strain].saturating_add(1);
        self.message = "Rolled a joint.";
    }

    /// The wheel's and the page's Roll joint: rolls `strain`, or whatever there is when none is
    /// named, and has the farmer work it in their hands.
    pub(super) fn roll_up(&mut self, strain: usize, player: &mut Player) {
        let stocked = (0..Crop::COUNT)
            .find(|&i| self.shed.cured[i] > 0)
            .or_else(|| (0..Crop::COUNT).find(|&i| self.harvest[i] > 0));
        let Some(strain) = Some(strain).filter(|&i| i < Crop::COUNT).or(stocked) else {
            self.message = "Harvest a plant first.";
            return;
        };
        let before = self.joints[strain];
        self.roll(strain);
        // Nothing to show at sea, on a ladder or on all fours, nor over a smoke under way.
        let busy = self.sailing
            || self.is_diving()
            || self.is_indoors()
            || player.crawling()
            || player.climbing().is_some()
            || self.leisure.is_some_and(|spell| spell.what.smokes());
        if self.joints[strain] == before || busy {
            return;
        }
        player.stop();
        self.job = None;
        self.leisure = Some(Spell {
            what: Leisure::Roll,
            elapsed: 0.0,
            standing: !player.sitting(),
            strolled: false,
        });
    }

    fn take_bud(&mut self, strain: usize) -> bool {
        for stock in [&mut self.shed.cured, &mut self.harvest] {
            if stock[strain] > 0 {
                stock[strain] -= 1;
                return true;
            }
        }
        false
    }

    /// The first strain there is to smoke with `what`: a rolled joint, else a cured
    /// plant, else a fresh one.
    fn stash(&self, what: Leisure) -> Option<usize> {
        let pick = |stock: &[u32]| stock.iter().position(|&count| count > 0);
        (what == Leisure::Joint)
            .then(|| pick(&self.joints))
            .flatten()
            .or_else(|| pick(&self.shed.cured))
            .or_else(|| pick(&self.harvest))
    }

    /// Starts `what` with whatever comes to hand.
    pub(super) fn unwind(&mut self, what: Leisure, player: &mut Player) {
        self.settle(what, self.stash(what), player);
    }

    /// Smokes a rolled joint of `strain`.
    pub(super) fn light(&mut self, strain: usize, player: &mut Player) {
        let strain = (self.joints[strain] > 0).then_some(strain);
        self.settle(Leisure::Joint, strain, player);
    }

    fn settle(&mut self, what: Leisure, strain: Option<usize>, player: &mut Player) {
        if self.sailing || self.is_diving() {
            self.message = "Unwind on dry land.";
            return;
        }
        // Lying in bed is that already.
        if what == Leisure::Relax && player.lying_at().is_some() {
            return;
        }
        let standing = !player.sitting();
        if standing && !what.standing_ok() {
            self.message = "Sit down for that.";
            return;
        }
        if what == Leisure::Gravity && player.seated() {
            self.message = "No room for the bucket on a bench.";
            return;
        }
        if what.smokes() {
            // Developer mode can try one strain after another.
            if self.high.full() && !self.dev {
                self.message = "High enough for now.";
                return;
            }
            let Some(strain) = strain else {
                self.message = "Harvest a plant first.";
                return;
            };
            if what == Leisure::Joint && self.joints[strain] > 0 {
                self.joints[strain] -= 1;
            } else {
                self.take_bud(strain);
            }
            let crop = Crop::ALL[strain];
            self.high.take(what.hit(), Perk::of(crop));
            self.message = tasting_note(crop);
            player.rest();
        } else {
            self.message = "";
        }
        self.job = None;
        self.leisure = Some(Spell {
            what,
            elapsed: 0.0,
            standing,
            strolled: false,
        });
    }

    /// How far the camera has come in on the farmer, from 0 to 1.
    pub(crate) fn chill_focus(&self) -> f32 {
        self.focus * self.focus * (3.0 - 2.0 * self.focus)
    }

    /// How far the close-up is framed for a standing farmer rather than a sitting one.
    pub(crate) fn chill_upright(&self) -> f32 {
        self.upright
    }

    /// Whether there is time off under way, or a camera still drawing back from it.
    pub(super) fn restless(&self) -> bool {
        self.leisure.is_some()
            || self.cooking.is_some()
            || self.eating.is_some()
            || self.focus > 0.0
    }

    /// Runs the clock on the time off; getting up or setting off ends it.
    /// Sitting spells need the farmer to stay sat; standing ones to stay put on their feet.
    pub(super) fn tick_leisure(&mut self, sitting: bool, moving: bool, dt: f32) {
        let working = self.acting().is_some();
        if let Some(mut spell) = self.leisure {
            // None of it burns away while their hands are full.
            if !working {
                spell.elapsed += dt;
            }
            // A joint goes wherever they do; everything else keeps them where they are.
            let posture = if spell.what == Leisure::Joint {
                spell.standing = !sitting;
                spell.strolled = moving || working || (spell.strolled && !sitting);
                true
            } else if working {
                false
            } else if spell.standing {
                !sitting && !moving
            } else {
                sitting
            };
            self.leisure =
                (posture && !spell.over() && !self.sailing && !self.is_diving()).then_some(spell);
        }
        let step = dt / CLOSE_IN;
        // Kept while the camera draws back; snapped while it is all the way out.
        if let Some(spell) = self.leisure {
            let to = f32::from(spell.standing);
            self.upright = if self.focus > 0.0 {
                self.upright + (to - self.upright).clamp(-step, step)
            } else {
                to
            };
        }
        // Cooking and eating are both done on their feet.
        let at_the_fire = self.cooking.is_some() || self.eating.is_some();
        if at_the_fire {
            self.upright = 1.0;
        }
        // The camera comes in on a still farmer and stays out once they are exploring.
        self.focus = if at_the_fire || self.leisure.is_some_and(|spell| !spell.strolled) {
            (self.focus + step).min(1.0)
        } else {
            (self.focus - step).max(0.0)
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_glass_fills_while_lit_and_is_empty_before_the_breath_out() {
        for what in [Leisure::Bong, Leisure::Gravity] {
            assert_eq!((what.chamber(0.5), what.chamber(3.8)), (0.0, 1.0));
            assert!(
                (0..120)
                    .map(|step| step as f32 * 0.1)
                    .all(|at| !what.breathes_out(at) || what.chamber(at) == 0.0)
            );
        }
    }

    #[test]
    fn a_rolled_joint_is_smoked_before_loose_plants() {
        let mut farm = Farm::default();
        let mut player = Player::default();
        farm.unwind(Leisure::Joint, &mut player);
        assert!(farm.spell().is_none());
        farm.harvest[0] = 1;
        farm.shed.cured[1] = 1;
        farm.roll(0);
        farm.roll(0);
        assert_eq!((farm.joints[0], farm.harvest[0]), (1, 0));
        farm.unwind(Leisure::Joint, &mut player);
        assert_eq!((farm.joints[0], farm.shed.cured[1]), (0, 1));
        assert!(farm.spell().is_some() && farm.high.level() > 0.0);
        farm.light(0, &mut player);
        assert_eq!(farm.shed.cured[1], 1);
    }

    #[test]
    fn no_more_once_high_enough_until_morning() {
        let mut farm = Farm::default();
        let mut player = Player::default();
        player.sit(true);
        farm.harvest[0] = 5;
        farm.unwind(Leisure::Gravity, &mut player);
        farm.unwind(Leisure::Gravity, &mut player);
        farm.unwind(Leisure::Gravity, &mut player);
        assert_eq!(farm.harvest[0], 3);
        farm.sleep();
        farm.unwind(Leisure::Gravity, &mut player);
        assert_eq!(farm.harvest[0], 2);
    }

    #[test]
    fn the_gravity_bong_is_not_for_benches() {
        let mut farm = Farm::default();
        let mut player = Player::default();
        farm.harvest[0] = 2;
        player.take_seat(
            crate::visual::Rest {
                at: Vec2::ZERO,
                yaw: 0.0,
                height: 0.5,
                bed: false,
            },
            Vec2::Y,
        );
        farm.unwind(Leisure::Gravity, &mut player);
        assert!(farm.spell().is_none() && farm.harvest[0] == 2);
        farm.unwind(Leisure::Bong, &mut player);
        assert!(farm.spell().is_some());
    }

    #[test]
    fn standing_only_has_music_joints_and_the_bong_and_ends_on_moving() {
        let mut farm = Farm::default();
        let mut player = Player::default();
        farm.harvest[0] = 3;
        farm.unwind(Leisure::Relax, &mut player);
        farm.unwind(Leisure::Gravity, &mut player);
        assert!(farm.spell().is_none() && farm.harvest[0] == 3);
        farm.unwind(Leisure::Bong, &mut player);
        assert!(
            farm.spell()
                .is_some_and(|spell| spell.standing && spell.clip() == "bong_stand")
        );
        farm.tick_leisure(false, false, 1.0);
        assert!(farm.spell().is_some());
        farm.tick_leisure(false, true, 0.1);
        assert!(farm.spell().is_none());
    }

    #[test]
    fn rolling_from_the_wheel_takes_what_there_is_standing_or_sat() {
        let mut farm = Farm::default();
        let mut player = Player::default();
        farm.roll_up(usize::MAX, &mut player);
        assert!(farm.spell().is_none());
        farm.harvest[2] = 2;
        farm.roll_up(usize::MAX, &mut player);
        assert_eq!((farm.joints[2], farm.harvest[2]), (1, 1));
        assert!(
            farm.spell()
                .is_some_and(|spell| spell.clip() == "roll_stand")
        );
        farm.tick_leisure(false, false, 6.0);
        assert!(farm.spell().is_none());
        player.sit(true);
        farm.roll_up(usize::MAX, &mut player);
        assert!(farm.spell().is_some_and(|spell| spell.clip() == "roll"));
    }

    #[test]
    fn a_joint_is_smoked_on_the_move() {
        let mut farm = Farm::default();
        let mut player = Player::default();
        farm.harvest[0] = 1;
        farm.unwind(Leisure::Joint, &mut player);
        farm.tick_leisure(false, true, 2.0);
        assert!(
            farm.spell()
                .is_some_and(|spell| spell.standing && spell.strolled)
        );
        assert_eq!(farm.chill_focus(), 0.0);
        farm.tick_leisure(false, false, 1.0);
        assert!(farm.spell().is_some_and(|spell| spell.strolled));
        farm.tick_leisure(true, false, 1.0);
        assert!(
            farm.spell()
                .is_some_and(|spell| spell.clip() == "joint" && !spell.strolled)
        );
    }

    #[test]
    fn work_puts_the_joint_by_without_burning_it() {
        let mut farm = Farm::default();
        let mut player = Player::default();
        farm.harvest[0] = 1;
        farm.unwind(Leisure::Joint, &mut player);
        farm.tick_leisure(false, false, 2.0);
        let bed = 4;
        farm.plots[bed] = Default::default();
        farm.order(bed, Vec2::ZERO);
        farm.arrive_at_work();
        assert!(farm.acting().is_some() && farm.in_hand().is_none());
        farm.tick_leisure(false, false, 30.0);
        assert!(
            farm.spell()
                .is_some_and(|spell| spell.elapsed == 2.0 && spell.strolled)
        );
    }

    #[test]
    fn the_camera_frames_the_pose() {
        let mut farm = Farm::default();
        let mut player = Player::default();
        farm.unwind(Leisure::Music, &mut player);
        farm.tick_leisure(false, false, 0.1);
        assert_eq!(farm.chill_upright(), 1.0);
        farm.tick_leisure(true, false, 0.1);
        assert_eq!(farm.chill_upright(), 1.0);
        farm.tick_leisure(true, false, 2.0);
        player.sit(true);
        farm.unwind(Leisure::Music, &mut player);
        farm.tick_leisure(true, false, 0.1);
        assert_eq!(farm.chill_upright(), 0.0);
    }

    #[test]
    fn music_costs_nothing_and_ends_on_getting_up() {
        let mut farm = Farm::default();
        let mut player = Player::default();
        player.sit(true);
        farm.unwind(Leisure::Music, &mut player);
        farm.tick_leisure(true, false, 30.0);
        assert!(farm.spell().is_some_and(|spell| spell.clip_time() < 6.0));
        farm.tick_leisure(false, false, 0.1);
        assert!(farm.spell().is_none());
    }

    #[test]
    fn the_camera_eases_in_on_time_off_and_back_out() {
        let mut farm = Farm::default();
        let mut player = Player::default();
        player.sit(true);
        farm.unwind(Leisure::Music, &mut player);
        farm.tick_leisure(true, false, 2.0);
        assert_eq!(farm.chill_focus(), 1.0);
        farm.tick_leisure(false, false, 2.0);
        assert!(!farm.restless());
    }
}
