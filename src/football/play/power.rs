//! What lies about the pitch to be run over, and what it does for the side that does.

use bevy::{color::Color, math::Vec2};

use super::{AWAY, Act, Event, HOME, Holder, Play, STEP, outfield};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Power {
    /// The side's next shot burns: faster, and too hot to hold.
    Fire,
    /// The whole side runs faster.
    Boots,
    /// The other side is slowed to a crawl.
    Frost,
    /// The side's keeper grows.
    Wall,
}

impl Power {
    pub(crate) const ALL: [Self; 4] = [Self::Fire, Self::Boots, Self::Frost, Self::Wall];

    /// How long it lasts, in seconds.
    pub(crate) fn lasts(self) -> f32 {
        match self {
            Self::Fire => 15.0,
            Self::Boots => 9.0,
            Self::Frost => 5.0,
            Self::Wall => 16.0,
        }
    }

    pub(crate) fn color(self) -> Color {
        match self {
            Self::Fire => Color::srgb(0.95, 0.42, 0.13),
            Self::Boots => Color::srgb(0.96, 0.74, 0.18),
            Self::Frost => Color::srgb(0.42, 0.72, 0.90),
            Self::Wall => Color::srgb(0.50, 0.66, 0.36),
        }
    }
}

/// One waiting to be run over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pad {
    pub(crate) at: Vec2,
    pub(crate) power: Power,
    pub(crate) age: f32,
}

/// How long one waits, how near someone must come, and how many there are at once.
pub(crate) const WAITS: f32 = 16.0;
const NEAR: f32 = 0.85;
const MOST: usize = 2;

impl Play {
    /// How much longer `side` has the good of `power`.
    pub(crate) fn left(&self, side: usize, power: Power) -> f32 {
        self.powers[side][power as usize]
    }

    pub(crate) fn has(&self, side: usize, power: Power) -> bool {
        self.left(side, power) > 0.0
    }

    pub(super) fn power_up(&mut self) {
        for left in self.powers.iter_mut().flatten() {
            *left = (*left - STEP).max(0.0);
        }
        for pad in &mut self.pads {
            pad.age += STEP;
        }
        self.pads.retain(|pad| pad.age < WAITS);
        self.due -= STEP;
        if self.due <= 0.0 {
            self.due = 7.0 + 5.0 * self.roll();
            if self.pads.len() < MOST {
                let power = Power::ALL[(self.roll() * 4.0) as usize % 4];
                let at = Vec2::new(self.stray() * 9.0, self.stray() * 6.5);
                self.pads.push(Pad {
                    at,
                    power,
                    age: -2.0,
                });
            }
        }
        for side in [HOME, AWAY] {
            for who in outfield(side) {
                let at = self.bodies[who].at;
                let Some(index) = self
                    .pads
                    .iter()
                    .position(|pad| pad.age >= 0.0 && pad.at.distance(at) < NEAR)
                else {
                    continue;
                };
                let power = self.pads.remove(index).power;
                self.powers[side][power as usize] = power.lasts();
                self.events.push(Event::Power(side, power));
            }
        }
    }

    /// How much faster or slower than usual this side goes.
    pub(super) fn haste(&self, side: usize) -> f32 {
        let boots = if self.has(side, Power::Boots) {
            1.24
        } else {
            1.0
        };
        let frost = if self.has(1 - side, Power::Frost) {
            if self.has(side, Power::Boots) {
                0.70
            } else {
                0.45
            }
        } else {
            1.0
        };
        boots * frost
    }

    /// Whether someone is free to turn aside for one of these.
    pub(super) fn pad_near(&self, who: usize) -> Option<Vec2> {
        let body = &self.bodies[who];
        if body.act != Act::Move || matches!(self.holder, Holder::Hands(_)) {
            return None;
        }
        let near = |pad: &&Pad| pad.at.distance(body.at) < 4.5;
        self.pads.iter().find(near).map(|pad| pad.at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::football::play::Level;
    #[test]
    fn a_pickup_cannot_be_collected_during_its_warning() {
        let mut play = Play::new(4, Level::Normal);
        play.due = f32::MAX;
        play.pads.push(Pad {
            at: play.bodies[0].at,
            power: Power::Fire,
            age: -0.5,
        });
        play.power_up();
        assert!(!play.has(HOME, Power::Fire));
        assert_eq!(play.pads.len(), 1);
        play.pads[0].age = 0.0;
        play.power_up();
        assert!(play.has(HOME, Power::Fire));
        assert!(play.pads.is_empty());
    }
    #[test]
    fn quick_boots_mitigate_frost_without_making_it_faster_than_normal() {
        let mut play = Play::new(4, Level::Normal);
        play.powers[AWAY][Power::Frost as usize] = 2.0;
        let cold = play.haste(HOME);
        play.powers[HOME][Power::Boots as usize] = 2.0;
        assert!(play.haste(HOME) > cold && play.haste(HOME) < 1.0);
    }
}
