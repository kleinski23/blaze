//! The match's rules: five a side, played out sixty times a second from what is pressed. Nothing
//! here is drawn, so whole matches can be played in a test.
//!
//! The player's side attacks +X. Whatever the other side does is worked out with the pitch turned
//! half round (see [`Play::facing`]), so each rule is written once, for a side attacking +X.

mod free_kick;
mod mind;
mod modes;
mod power;
mod show;

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::{
    ball::{self, Ball, Knocks, RADIUS},
    field::{self, BAR, HALF, MOUTH},
};

use super::matchday::Tactic;
pub(crate) use free_kick::FreeTap;
#[cfg(target_arch = "wasm32")]
pub(crate) use free_kick::{FlightGuide, GuideKey};
pub(crate) use mind::Level;
use modes::Advantage;
pub(crate) use modes::{Pair, Stats, Training};
pub(crate) use power::{Pad, Power, WAITS};
pub(crate) use show::{DASH_TIME, Mime, TAUNT_TIME};

pub(crate) const STEP: f32 = 1.0 / 60.0;

/// The two sides. Everybody has a number: the player's side first, each with its keeper last.
pub(crate) const HOME: usize = 0;
pub(crate) const AWAY: usize = 1;
pub(crate) const FIVE: usize = 5;
pub(crate) const ALL: usize = FIVE * 2;

pub(crate) fn side(who: usize) -> usize {
    who / FIVE
}

pub(crate) fn keeps(who: usize) -> bool {
    who % FIVE == FIVE - 1
}

pub(crate) fn keeper_of(side: usize) -> usize {
    side * FIVE + FIVE - 1
}

/// Everyone on a side but its keeper.
pub(crate) fn outfield(side: usize) -> std::ops::Range<usize> {
    side * FIVE..keeper_of(side)
}

/// How long a match lasts, in seconds of play.
pub(crate) const MATCH: f32 = 90.0;
/// The first side to score this many has won it before that.
const FIRST_TO: u32 = 3;

const JOG: f32 = 4.0;
const SPRINT: f32 = 5.7;
/// How fast the one being played runs.
const RUN: f32 = 5.4;
/// How much of their speed a player keeps with the ball at their feet, and lining up a shot.
const DRIBBLING: f32 = 0.92;
const AIMING: f32 = 0.45;
/// From a player's middle to their side.
const GIRTH: f32 = 0.28;
/// How near a loose ball must come, how low and how slow, before a player has it.
const REACH: f32 = 0.62;
const KNEE: f32 = 0.95;
/// How near the goal a high ball is headed at it, and not volleyed.
const HEADS: f32 = 8.0;
/// How far out a ball in the air is worth striking at all.
const STRIKES: f32 = 13.0;
const TAME: f32 = 11.0;
/// How long a kicker waits before they may touch the ball again.
const LET_GO: f32 = 0.38;
/// From the kick being asked for to the foot meeting the ball.
pub(crate) const PASS_CONTACT: f32 = 0.07;
pub(crate) const SHOT_CONTACT: f32 = 0.11;
/// The same for a ball met in the air. The clips keep the same time.
const VOLLEY_CONTACT: f32 = 0.24;
const HEADER_CONTACT: f32 = 0.30;
pub(crate) const BICYCLE_CONTACT: f32 = 0.44;
/// How far a slide reaches in front, how fast it sets off, and how long it can win the ball.
const SLIDE: f32 = 7.4;
const SLIDES: f32 = 0.46;
const SLIDE_TIME: f32 = 1.10;
const ADVANTAGE: f32 = 0.9;
/// A stab at the ball on their feet: how fast it sets off, when it can win it, and all of it.
const POKE: f32 = 6.6;
const POKES: (f32, f32) = (0.03, 0.24);
const POKE_TIME: f32 = 0.38;
/// How far in front of a runner a through ball is meant to be met.
const THROUGH: f32 = 4.4;

fn through_target(runner: &Body, power: f32) -> Vec2 {
    let to = runner.at + runner.velocity * 0.35 + Vec2::X * THROUGH * (1.0 + 0.5 * power);
    Vec2::new(to.x.min(HALF.x - 3.0), to.y * 0.92)
}
/// How long a turn on the ball lasts, and until the next.
pub(crate) const SPIN_TIME: f32 = 0.48;
const SPIN_AGAIN: f32 = 1.1;
pub(crate) const SCISSORS_TIME: f32 = 0.50;
pub(crate) const FEINT_TIME: f32 = 0.42;
pub(crate) const CUT_TIME: f32 = 0.38;
pub(crate) const FOOLED_TIME: f32 = 0.60;
/// How far into a trick they can already do the next thing.
const TRICKED: f32 = 0.25;
/// How long the way they ran is remembered, to tell a turn by.
const RECALL: f32 = 0.45;
/// How near somebody has to be to fall for a trick.
const TAKEN_IN: f32 = 2.6;
/// How much harder a curved shot bends than its spin alone would have it.
const SWERVE: f32 = 3.6;
/// How hard the air shoves a ball struck without spin.
const SWIMS: f32 = 34.0;
/// How long a kick keeps the kicker busy, foot to ground again.
pub(crate) const PASS_TIME: f32 = 0.34;
pub(crate) const SHOT_TIME: f32 = 0.52;
/// How much faster a perfect shot goes for every metre it is taken from past the ninth.
const HARDER: f32 = 0.5;
/// How fast a pass is still going when it arrives.
const ARRIVAL: f32 = 5.6;
/// How much faster with all the power there is, and how fast a ball meant for them somebody can
/// still bring down.
const HARD: f32 = 4.2;
const TAKES: f32 = 19.0;
/// A pass held for less than this is a plain one. From there on it takes so long to fill up.
const TAP: f32 = 0.12;
const WINDS: f32 = 0.45;

/// How long the bar takes to fill, and where on it the gold lies.
pub(crate) const FILL: f32 = 0.65 / 1.4;
pub(crate) const GOLD: (f32, f32) = (0.54, 0.92);
/// Around the gold a shot is still a good one.
pub(crate) const GOOD: (f32, f32) = (0.32, 1.0);
/// Held past this the shot goes off by itself, too late.
pub(crate) const SPENT: f32 = 1.32;
/// How fast the star crosses the goal, and how far in from the posts it stays.
const STEER: f32 = 6.0 * 1.4;
const STAR_EDGE: f32 = 0.27;
/// How much more room there must be in the near corner for the star to start there.
const NEARER: f32 = 0.12;

/// The keeper: how long they usually take to read a shot, and how fast they shuffle and rush.
const REACTION: f32 = 0.2;
const SHUFFLE: f32 = 2.8;
const RUSH: f32 = 3.9;
/// How far their gloves get from where they stood in the best of dives, and how long it takes.
const STRETCH: f32 = 1.55;
pub(crate) const DIVE: f32 = 0.42;
/// How far from their feet the gloves are then, and how far those slip the other way when the
/// ball was nearer than that.
const SPAN: f32 = 0.744;
const SLIP: f32 = 0.3;
/// The height a dive is posed at, and how much further up or down it can be taken.
const POSED: f32 = 0.62;
const RAISED: (f32, f32) = (-0.34, 0.75);
/// How near the gloves or the body the ball must pass to be stopped.
const GLOVES: f32 = 0.17;
/// How far to each side they hold their arms while they are set for a shot.
const SPREAD: f32 = 0.42;
/// How far in front of them they hug the ball, and how high.
const HUGGED: (f32, f32) = (0.25, 0.92);
/// A slower ball than this sticks in the gloves.
const HOLDS: f32 = 13.5;
/// The parts of a save, one after the other.
pub(crate) const DOWN: f32 = 0.62;
pub(crate) const RISE: f32 = 0.55;
const KEEPS: f32 = 0.9;
/// How long the player has to say what their keeper does with the ball.
const ASKED: f32 = 4.0;
pub(crate) const THROW_CONTACT: f32 = 0.45;
pub(crate) const THROW_TIME: f32 = 0.85;
/// The same for a keeper who puts the ball down and passes it, and one who kicks it long.
pub(crate) const PLACE_CONTACT: f32 = 0.50;
const PLACE_TIME: f32 = 0.85;
pub(crate) const PUNT_CONTACT: f32 = 0.50;
const PUNT_TIME: f32 = 1.0;

/// How long a goal is enjoyed.
const CHEERS: f32 = 4.8;

/// What is held down. Ways are over the ground: +X toward the goal, +Y toward the camera.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Input {
    pub(crate) way: Vec2,
    /// Without the ball, goes after it for as long as this is held.
    pub(crate) pass: bool,
    /// Into the space in front of a teammate. Without the ball, slides for it.
    pub(crate) through: bool,
    /// Without the ball, stabs at it.
    pub(crate) shoot: bool,
    /// A high ball to a teammate. Without the ball, plays somebody else.
    pub(crate) lob: bool,
    /// Beats somebody, one way or another by where they turn; with a shot, makes it a knuckleball
    /// or a bicycle kick. With a shot, a lob makes it bend.
    pub(crate) trick: bool,
    /// Off like a shot for a few steps.
    pub(crate) dash: bool,
    /// Shows off. After a goal, another celebration.
    pub(crate) taunt: bool,
    pub(crate) run: bool,
}

/// How a shot is struck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Style {
    /// Round the keeper with the inside of the foot.
    Curl,
    /// Far out round whoever is in the way, and back in.
    Curve,
    /// Without any spin, so it swims about in the air.
    Knuckle,
    Drive,
    Volley,
    Header,
    Bicycle,
}

impl Style {
    /// From the start of the move to meeting the ball.
    pub(crate) fn contact(self) -> f32 {
        match self {
            Self::Curl | Self::Curve | Self::Knuckle | Self::Drive => SHOT_CONTACT,
            Self::Volley => VOLLEY_CONTACT,
            Self::Header => HEADER_CONTACT,
            Self::Bicycle => BICYCLE_CONTACT,
        }
    }

    /// How high the ball is met, and how far in front of them toward the goal.
    fn meets(self) -> (f32, f32) {
        match self {
            Self::Bicycle => (1.62, -0.10),
            Self::Header => (1.55, 0.24),
            _ => (0.72, 0.52),
        }
    }

    fn act(self) -> Act {
        match self {
            Self::Curl | Self::Curve | Self::Knuckle | Self::Drive => Act::Shoot,
            Self::Volley => Act::Volley,
            Self::Header => Act::Header,
            Self::Bicycle => Act::Bicycle,
        }
    }
}

/// A way past somebody with the ball.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Trick {
    /// Right round with it.
    Spin,
    /// One foot and then the other round the front of it.
    Scissors,
    /// A shoulder dropped one way, and off the other.
    Feint,
    /// Stopped dead, and back the way they came.
    Cut,
}

/// How well a shot was timed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Timing {
    Early,
    Good,
    Gold,
    Late,
}

impl Timing {
    pub(crate) fn of(fill: f32) -> Self {
        match fill {
            fill if fill < GOOD.0 => Self::Early,
            fill if (GOLD.0..=GOLD.1).contains(&fill) => Self::Gold,
            fill if fill <= GOOD.1 => Self::Good,
            _ => Self::Late,
        }
    }
}

/// Something that happened during a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Event {
    Pass,
    Lob,
    Shot(Timing),
    /// The ball was brought under control.
    Control,
    /// Taken off somebody by this side.
    Steal(usize),
    Slide(usize),
    SlideHit,
    SlideMiss(usize),
    /// Body before ball; this player's opponent keeps possession under advantage.
    Foul(usize),
    FreeKick(usize),
    Run(usize),
    Poke,
    Trick(Trick),
    /// This side sent somebody the wrong way.
    Beaten(usize),
    /// A shot met somebody on its way.
    Block,
    /// A keeper stopped it, and whether it stuck.
    Save(bool),
    Post,
    /// By this side.
    Goal(usize),
    /// Off the wire over the boards.
    Fence,
    /// A keeper sends it back into play.
    Throw,
    /// This side ran over one.
    Power(usize, Power),
    Dash(usize),
    Taunt(usize),
    /// This side got away with a taunt, or lost the ball over one.
    ShowOff(usize),
    Caught(usize),
    /// The match is over.
    Over,
}

/// What a body is doing. `since` in [`Body`] counts from the start of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Act {
    /// On their feet: standing, jogging or sprinting by how fast they go.
    Move,
    Pass,
    Shoot,
    /// The keeper throws themselves across the goal for a ball this high.
    Dive(Dive),
    /// The keeper gathers a ball that comes to them, this high.
    Gather {
        height: f32,
    },
    /// The keeper gets up again after this dive.
    Rise(Dive),
    /// The keeper stands with the ball.
    Hold,
    Throw,
    /// The keeper puts it down and passes it, or kicks it out of their hands.
    Place,
    Punt,
    Cheer,
    Lob,
    Volley,
    Header,
    Bicycle,
    /// Down on one side after the ball.
    Slide,
    /// One foot out for it.
    Poke,
    /// Right round with the ball at their feet.
    Spin,
    Scissors,
    /// Off this way, and whether that is to their right.
    Feint {
        to: Vec2,
        right: bool,
    },
    Cut(Vec2),
    /// Taken in by one of those, and going the wrong way.
    Fooled(Vec2),
    /// Brought down.
    Tumble,
    Dash,
    /// Showing off, or showing how they feel.
    Mime(Mime),
}

impl Act {
    /// How long it keeps somebody from running on.
    pub(crate) fn lasts(self) -> f32 {
        match self {
            Self::Pass => PASS_TIME,
            Self::Shoot | Self::Lob => SHOT_TIME,
            Self::Volley => 0.56,
            Self::Header => 0.64,
            Self::Bicycle => 1.25,
            Self::Slide => SLIDE_TIME,
            Self::Poke => POKE_TIME,
            Self::Spin => SPIN_TIME,
            Self::Scissors => SCISSORS_TIME,
            Self::Feint { .. } => FEINT_TIME,
            Self::Cut(_) => CUT_TIME,
            Self::Fooled(_) => FOOLED_TIME,
            Self::Tumble => 0.95,
            Self::Dash => DASH_TIME,
            Self::Mime(_) => TAUNT_TIME,
            _ => 0.0,
        }
    }

    /// When a keeper giving the ball away lets go of it, and when they are done.
    fn gives(self) -> Option<(f32, f32)> {
        match self {
            Self::Throw => Some((THROW_CONTACT, THROW_TIME)),
            Self::Place => Some((PLACE_CONTACT, PLACE_TIME)),
            Self::Punt => Some((PUNT_CONTACT, PUNT_TIME)),
            _ => None,
        }
    }
}

/// A dive across the goal, by how far along it things are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Dive {
    /// Where their feet left the ground.
    from: f32,
    /// Where they judged the ball to pass, from there.
    pub(crate) gap: f32,
    pub(crate) height: f32,
    /// The furthest this dive could take their gloves.
    limit: f32,
}

impl Dive {
    /// How much of the stretch is done after `since`. It starts fast and ends slowly.
    fn stretched(since: f32) -> f32 {
        let left = 1.0 - (since / DIVE).min(1.0);
        1.0 - left * left
    }

    /// How far to the side their gloves have got.
    fn covered(&self, since: f32) -> f32 {
        (self.limit * Self::stretched(since)).min(self.gap.abs())
    }

    /// How far their feet went with them. They slip out from under a keeper who goes down for a
    /// ball close by.
    fn carried(&self, since: f32) -> f32 {
        let out = Self::stretched(since);
        (self.covered(since) - SPAN * out).max(-SLIP * out)
    }

    /// How far it is off the height it was posed at.
    fn raised(&self) -> f32 {
        (self.height - POSED).clamp(RAISED.0, RAISED.1)
    }

    /// How long until they are on the ground, from higher up a little longer.
    fn down(&self) -> f32 {
        DOWN + 0.22 * (self.raised() / RAISED.1).max(0.0)
    }

    /// How much of the way down is done, slowly at first as anything falls.
    fn fallen(&self, since: f32) -> f32 {
        let share = ((since - DIVE) / (self.down() - DIVE)).clamp(0.0, 1.0);
        share * share
    }

    /// How far to lift the pose for the gloves to be where the ball is.
    pub(crate) fn lift(&self, since: f32) -> f32 {
        self.raised() * Self::stretched(since) * (1.0 - self.fallen(since))
    }

    /// When in the clip of a dive this is. That one falls from the height it was posed at.
    pub(crate) fn pose(&self, since: f32) -> f32 {
        let pace = (DOWN - DIVE) / (self.down() - DIVE);
        since.min(DIVE) + (since - DIVE).max(0.0) * pace
    }

    /// How high the gloves lie when it is over.
    fn landed(&self) -> f32 {
        self.height.min(0.24)
    }
}

/// From none to one, starting and stopping softly.
fn eased(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// How a keeper reads one shot, better or worse.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Read {
    /// How long until they move.
    delay: f32,
    /// How far to the side they misjudge it.
    astray: f32,
    /// How much of their best dive they manage.
    effort: f32,
}

impl Read {
    const PLAIN: Self = Self {
        delay: REACTION,
        astray: 0.0,
        effort: 1.0,
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Body {
    /// Over the ground, with Y toward the camera.
    pub(crate) at: Vec2,
    pub(crate) velocity: Vec2,
    /// The way they face, one long.
    pub(crate) heading: Vec2,
    /// How many strides they have run, which keeps their feet in step with the ball.
    pub(crate) strides: f32,
    pub(crate) act: Act,
    pub(crate) since: f32,
    /// How long until they may touch the ball again.
    rest: f32,
    /// How long until they have the breath for another dash.
    wind: f32,
}

impl Body {
    fn standing(at: Vec2, heading: Vec2) -> Self {
        Self {
            at,
            velocity: Vec2::ZERO,
            heading,
            strides: 0.0,
            act: Act::Move,
            since: 0.0,
            rest: 0.0,
            wind: 0.0,
        }
    }

    fn start(&mut self, act: Act) {
        self.act = act;
        self.since = 0.0;
    }

    /// Whether they can do something with the ball now.
    fn is_free(&self) -> bool {
        match self.act {
            Act::Move | Act::Dash => true,
            Act::Scissors | Act::Feint { .. } | Act::Cut(_) => self.since > TRICKED,
            _ => false,
        }
    }

    /// To their right, seen from behind.
    pub(crate) fn right(&self) -> Vec2 {
        self.heading.perp()
    }

    /// The same seen from the other end of the pitch.
    fn turned(mut self) -> Self {
        self.at = -self.at;
        self.velocity = -self.velocity;
        self.heading = -self.heading;
        if let Act::Dive(dive) | Act::Rise(dive) = &mut self.act {
            dive.from = -dive.from;
            dive.gap = -dive.gap;
        }
        if let Act::Feint { to, .. } | Act::Cut(to) | Act::Fooled(to) = &mut self.act {
            *to = -*to;
        }
        self
    }

    /// Part of the way from here to where they are a step later.
    pub(crate) fn toward(&self, next: &Self, share: f32) -> Self {
        // Put back in their place, they do not slide there.
        if self.at.distance(next.at) > 0.5 {
            return *next;
        }
        let mix = |from: f32, to: f32| from + (to - from) * share;
        let same = std::mem::discriminant(&self.act) == std::mem::discriminant(&next.act)
            && self.since < next.since;
        Self {
            at: self.at.lerp(next.at, share),
            velocity: self.velocity.lerp(next.velocity, share),
            heading: self
                .heading
                .lerp(next.heading, share)
                .normalize_or(next.heading),
            strides: mix(self.strides, next.strides),
            since: if same {
                mix(self.since, next.since)
            } else {
                next.since
            },
            ..*next
        }
    }

    /// Runs to `spot` and stops there.
    fn run_to(&mut self, spot: Vec2, pace: f32, grip: f32) {
        let gap = spot - self.at;
        let far = gap.length();
        let wish = if far > 0.3 {
            gap / far * pace.min(far * 3.6)
        } else {
            Vec2::ZERO
        };
        self.go(wish, grip, 10.0);
    }

    /// Speeds up toward `wish`, then moves and turns to face the way they go.
    fn go(&mut self, wish: Vec2, grip: f32, turn: f32) {
        self.velocity += (wish - self.velocity).clamp_length_max(grip * STEP);
        let from = self.at;
        self.at = field::keep_in(self.at + self.velocity * STEP, GIRTH);
        self.strides += from.distance(self.at) / stride(self.velocity.length());
        if wish.length() > 0.3 {
            self.face(wish, turn);
        }
    }

    fn face(&mut self, way: Vec2, turn: f32) {
        let Some(way) = way.try_normalize() else {
            return;
        };
        let angle = self.heading.angle_to(way);
        let step = angle.clamp(-turn * STEP, turn * STEP);
        self.heading = Vec2::from_angle(step).rotate(self.heading).normalize();
    }
}

/// Who has the ball.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Holder {
    Nobody,
    /// One of the outfield players, at their feet.
    Feet(usize),
    /// The keeper of this side.
    Hands(usize),
}

/// A shot being lined up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Aim {
    /// How long shoot has been held.
    pub(crate) held: f32,
    /// Where in the goal the star is, across it.
    pub(crate) star: f32,
    /// Whether it is to be a trick shot.
    pub(crate) trick: bool,
    /// Whether it is to go round whoever is in the way.
    pub(crate) curve: bool,
    pub(crate) drive: bool,
    /// The way they were going when they began.
    way: Vec2,
}

impl Aim {
    /// How full the bar is. One is full.
    pub(crate) fn fill(&self) -> f32 {
        self.held / FILL
    }

    /// How it is struck from the ground.
    pub(crate) fn target(&self) -> Vec3 {
        let target = star(self.star);
        if self.drive {
            target.with_y(RADIUS + 0.04)
        } else {
            target
        }
    }

    pub(crate) fn style(&self) -> Style {
        grounded(self.trick, self.curve, self.drive)
    }
}

fn grounded(trick: bool, curve: bool, drive: bool) -> Style {
    match (trick, curve, drive) {
        (_, _, true) => Style::Drive,
        (true, _, _) => Style::Knuckle,
        (_, true, _) => Style::Curve,
        _ => Style::Curl,
    }
}

/// Where the star shows in the goal, `across` it: high in the corners and low in the middle.
pub(crate) fn star(across: f32) -> Vec3 {
    let share = (across.abs() / (MOUTH - STAR_EDGE)).min(1.0);
    Vec3::new(HALF.x, 0.62 + (BAR - 0.34 - 0.62) * share * share, across)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum What {
    Pass(usize),
    Through(usize),
    Lob(usize),
    Shot(Timing, f32, Style),
}

/// A kick begun but not yet struck.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Kick {
    who: usize,
    what: What,
    /// Behind a pass or a lob, from none to one.
    power: f32,
}

/// A pass being wound up, for as long as its button is held.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Wind {
    kind: Given,
    held: f32,
}

impl Wind {
    /// How much power there is behind it. One is all there is.
    pub(crate) fn fill(&self) -> f32 {
        ((self.held - TAP) / WINDS).clamp(0.0, 1.0)
    }
}

/// How the ball is given to somebody. A keeper throws a through ball, by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Given {
    Pass,
    Through,
    Lob,
}

/// A shot decided on before the ball arrived, struck when it does.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Waiting {
    who: usize,
    timing: Timing,
    star: f32,
    trick: bool,
    curve: bool,
    drive: bool,
}

/// The last shot there was.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shot {
    pub(crate) who: usize,
    pub(crate) style: Style,
    pub(crate) timing: Timing,
    pub(crate) fire: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Phase {
    Play,
    /// A goal by this one, so long ago.
    Goal(usize, f32),
    Over,
}

/// What one player does better than the others of their side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Gift {
    /// Runs faster.
    Pace,
    /// Is harder to save from.
    Shot,
    /// Wins the ball more often.
    Tackle,
    /// Reaches more, in goal.
    Gloves,
}

impl Gift {
    pub(crate) fn named(name: &str) -> Option<Self> {
        Some(match name {
            "pace" => Self::Pace,
            "shot" => Self::Shot,
            "tackle" => Self::Tackle,
            "gloves" => Self::Gloves,
            _ => return None,
        })
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Pace => "Pace",
            Self::Shot => "Shot",
            Self::Tackle => "Tackle",
            Self::Gloves => "Gloves",
        }
    }
}

/// How much faster, sharper and keener a gift makes them.
const SWIFT: f32 = 1.07;
const KEEN: f32 = 1.5;
const SHARP: f32 = 0.22;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Play {
    pub(crate) gifts: [Option<Gift>; ALL],
    pub(crate) ball: Ball,
    pub(crate) bodies: [Body; ALL],
    /// Which of the home side is being played.
    pub(crate) lead: usize,
    pub(crate) holder: Holder,
    pub(crate) aim: Option<Aim>,
    pub(crate) phase: Phase,
    pub(crate) level: Level,
    pub(crate) tactic: Tactic,
    pub(crate) assist: bool,
    pub(crate) stats: [Stats; 2],
    pub(crate) pair: Option<Pair>,
    pub(crate) training: Option<Training>,
    called: Option<(usize, Vec2, f32)>,
    advantage: Option<Advantage>,
    restart: Option<(usize, f32)>,
    /// Goals by each side, and shots by the player's.
    pub(crate) goals: [u32; 2],
    pub(crate) shots: u32,
    /// How much of the match is left.
    pub(crate) clock: f32,
    /// How many goals win it outright.
    pub(crate) first_to: u32,
    /// Whether nobody has moved yet since the last kick-off.
    pub(crate) fresh: bool,
    pub(crate) shot: Shot,
    pub(crate) pads: Vec<Pad>,
    /// What happened in the last step.
    pub(crate) events: Vec<Event>,
    /// How long each side still has the good of each power.
    powers: [[f32; 4]; 2],
    /// How long until another lies on the pitch.
    due: f32,
    /// The side attacking +X, as things are looked at now.
    attack: usize,
    kick: Option<Kick>,
    pub(crate) wind: Option<Wind>,
    waiting: Option<Waiting>,
    /// Who a pass or a throw is on its way to.
    pub(crate) bound: Option<usize>,
    /// Where a through ball is meant to be met.
    onto: Option<Vec2>,
    /// Where a loose ball is going to be, every other step from now.
    path: Vec<Vec3>,
    /// How long each side's keeper has been watching a ball come at their goal.
    seen: [Option<f32>; 2],
    read: Read,
    /// How long the ball has been loose, and how long this one has been played.
    loose: f32,
    led: f32,
    /// How long until the ball may be taken off whoever has it, and until they may turn again.
    safe: f32,
    flair: f32,
    /// The way the one being played has been running.
    going: Vec2,
    /// What was last acted out.
    party: Mime,
    /// How long somebody has been making up their mind.
    mull: f32,
    /// Who goes to the ball on each side.
    presser: [usize; 2],
    /// Who a keeper with the ball means to give it to.
    thrown_to: usize,
    /// How hard they mean to.
    thrown: f32,
    /// Which side touched it last.
    touched: usize,
    /// How warmed up the away keeper is. Every goal wakes them a little, from none toward one.
    sharp: f32,
    was: Input,
    dice: u32,
}

impl Play {
    pub(crate) fn new(seed: u32, level: Level) -> Self {
        let mut play = Self {
            gifts: [None; ALL],
            ball: Ball::resting(Vec2::ZERO),
            bodies: [Body::standing(Vec2::ZERO, Vec2::X); ALL],
            lead: 0,
            holder: Holder::Nobody,
            aim: None,
            phase: Phase::Play,
            level,
            tactic: Tactic::Balanced,
            assist: true,
            stats: [Stats::default(); 2],
            pair: None,
            training: None,
            called: None,
            advantage: None,
            restart: None,
            goals: [0; 2],
            shots: 0,
            clock: MATCH,
            first_to: FIRST_TO,
            fresh: true,
            shot: Shot {
                who: 0,
                style: Style::Curl,
                timing: Timing::Early,
                fire: false,
            },
            pads: Vec::new(),
            events: Vec::new(),
            powers: [[0.0; 4]; 2],
            due: 5.0,
            attack: HOME,
            kick: None,
            wind: None,
            waiting: None,
            bound: None,
            onto: None,
            path: Vec::new(),
            seen: [None; 2],
            read: Read::PLAIN,
            loose: 0.0,
            led: 0.0,
            safe: 0.0,
            flair: 0.0,
            going: Vec2::X,
            party: Mime::Bow,
            mull: 0.0,
            presser: [0, FIVE],
            thrown_to: 0,
            thrown: 0.0,
            touched: HOME,
            sharp: 0.0,
            was: Input::default(),
            dice: seed.max(1),
        };
        play.kick_off(HOME);
        play
    }

    fn is(&self, who: usize, gift: Gift) -> bool {
        self.gifts[who] == Some(gift)
    }

    /// Everyone back to their places, the ball at the feet of the side that starts.
    fn kick_off(&mut self, first: usize) {
        self.advantage = None;
        self.restart = None;
        self.called = None;
        if let Some(pair) = &mut self.pair {
            pair.players = [0, 1];
        }
        let own = [(-3.6, 0.6), (-2.55, -4.6), (-3.4, 4.6), (-9.0, 0.0)];
        for side in [HOME, AWAY] {
            let turn = if side == HOME { 1.0 } else { -1.0 };
            for (who, at) in outfield(side).zip(own) {
                self.bodies[who] = Body::standing(Vec2::from(at) * turn, Vec2::X * turn);
            }
            let home = (field::goal() - Vec2::X * 1.2) * -turn;
            self.bodies[keeper_of(side)] = Body::standing(home, Vec2::X * turn);
        }
        let turn = if first == HOME { 1.0 } else { -1.0 };
        let starts = first * FIVE;
        self.bodies[starts].at = Vec2::new(-0.9 * turn, 0.0);
        self.lead = 0;
        self.led = 0.0;
        self.ball = Ball::resting(Vec2::new(-0.4 * turn, 0.0));
        self.holder = Holder::Feet(starts);
        self.touched = first;
        self.presser = [0, FIVE];
        self.phase = Phase::Play;
        self.settle();
        self.safe = 1.0;
        self.mull = -0.5;
        self.fresh = true;
    }

    /// Forgets whatever was being tried.
    fn settle(&mut self) {
        self.aim = None;
        self.kick = None;
        self.wind = None;
        self.waiting = None;
        self.bound = None;
        self.onto = None;
        self.seen = [None; 2];
        self.read = Read::PLAIN;
        self.loose = 0.0;
    }

    fn roll(&mut self) -> f32 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        (self.dice >> 8) as f32 / (1 << 24) as f32
    }

    /// Anything from -1 to 1, the middle likelier than the ends.
    fn stray(&mut self) -> f32 {
        self.roll() + self.roll() - 1.0
    }

    /// Does something with the pitch turned so that `side` attacks +X.
    fn facing<R>(&mut self, side: usize, act: impl FnOnce(&mut Self) -> R) -> R {
        let turn = self.attack != side;
        if turn {
            self.turn_round();
        }
        let done = act(self);
        if turn {
            self.turn_round();
        }
        done
    }

    fn turn_round(&mut self) {
        self.attack = 1 - self.attack;
        self.ball = self.ball.turned();
        for body in &mut self.bodies {
            *body = body.turned();
        }
        for spot in &mut self.path {
            *spot = ball::about(*spot);
        }
        self.onto = self.onto.map(|spot| -spot);
        for pad in &mut self.pads {
            pad.at = -pad.at;
        }
    }

    /// The side whose goal is at +X now.
    fn guarded(&self) -> usize {
        1 - self.attack
    }

    fn keeper(&self) -> &Body {
        &self.bodies[keeper_of(self.guarded())]
    }

    fn keeper_mut(&mut self) -> &mut Body {
        &mut self.bodies[keeper_of(1 - self.attack)]
    }

    /// Each keeper in turn, with their own goal at +X.
    fn keep_both(&mut self) {
        for attack in [AWAY, HOME] {
            self.facing(attack, Self::keep);
        }
    }

    /// Who the one being played would pass to, going by what is held.
    pub(crate) fn mate(&self) -> usize {
        if let Some((mate, _)) = self.pass_preview() {
            return mate;
        }
        let who = if self.asks_keeper() {
            keeper_of(HOME)
        } else {
            self.lead
        };
        self.target(who, self.was.way, self.wound())
    }

    /// The receiver and destination of the pass being prepared, including its locked wind-up.
    pub(crate) fn pass_preview(&self) -> Option<(usize, Vec2)> {
        if self.phase != Phase::Play || self.holder != Holder::Feet(self.lead) || self.aim.is_some()
        {
            return None;
        }
        let (what, power) = if let Some(kick) = self.kick {
            (kick.what, kick.power)
        } else {
            let wind = self.wind?;
            let power = wind.fill();
            let mate = self.target(self.lead, self.was.way, power);
            let what = match wind.kind {
                Given::Pass => What::Pass(mate),
                Given::Through => What::Through(mate),
                Given::Lob => What::Lob(mate),
            };
            (what, power)
        };
        let (mate, to) = match what {
            What::Pass(mate) => (
                mate,
                self.lead_pass(self.ball.spot(), &self.bodies[mate], power),
            ),
            What::Through(mate) => (
                mate,
                field::keep_in(through_target(&self.bodies[mate], power), 1.2),
            ),
            What::Lob(mate) => (mate, self.lob_target(self.lead, mate, power).0),
            What::Shot(..) => return None,
        };
        Some((mate, to))
    }

    /// Whether the player's keeper has the ball and waits to be told what to do with it.
    pub(crate) fn asks_keeper(&self) -> bool {
        self.phase == Phase::Play
            && self.holder == Holder::Hands(HOME)
            && self.bodies[keeper_of(HOME)].act == Act::Hold
    }

    fn wound(&self) -> f32 {
        self.wind.map_or(0.0, |wind| wind.fill())
    }

    /// Whether a shot is on its way to a goal.
    pub(crate) fn is_shot(&self) -> bool {
        self.seen.iter().any(Option::is_some)
    }

    /// The same, or it has just gone in.
    pub(crate) fn is_shot_or_goal(&self) -> bool {
        self.is_shot() || matches!(self.phase, Phase::Goal(_, since) if since < 0.4)
    }

    /// Where a high ball comes down, while one is on its way to the player's side.
    pub(crate) fn landing(&self) -> Option<Vec2> {
        if !self.is_cross() {
            return None;
        }
        self.crossing_at(KNEE).map(|(spot, _)| spot.xz())
    }

    /// Whether the ball is in the air on its way to the one being played, near enough to the goal
    /// for them to strike it from there.
    pub(crate) fn is_cross(&self) -> bool {
        let near = self.bodies[self.lead].at.distance(field::goal()) < STRIKES;
        self.bound == Some(self.lead) && self.ball.at.y > KNEE && near
    }

    /// Whether the player's side has the ball, or it is on its way to one of them.
    pub(crate) fn is_ours(&self) -> bool {
        match self.holder {
            Holder::Feet(who) => side(who) == HOME,
            Holder::Hands(held) => held == HOME,
            Holder::Nobody => self.bound.is_some_and(|who| side(who) == HOME),
        }
    }

    pub(crate) fn step(&mut self, input: Input) {
        self.events.clear();
        let input = self.route_input(input);
        if let Some((who, at, left)) = self.called {
            self.called = (left > STEP).then_some((who, at, left - STEP));
        }
        if self.training.is_some_and(|drill| drill.pause > 0.0) {
            self.train();
            self.was = input;
            return;
        }
        // The dice never rest. What a shot meets depends on the very moment it is taken.
        self.roll();
        for body in &mut self.bodies {
            body.since += STEP;
            body.rest = (body.rest - STEP).max(0.0);
        }
        self.breathe();
        match self.phase {
            Phase::Play => self.play(input),
            Phase::Goal(scorer, since) => {
                self.phase = Phase::Goal(scorer, since + STEP);
                self.cheer(scorer, since, input);
                self.keep_both();
                // A tap after the first moment skips the rest.
                if since > CHEERS || (since > 0.9 && self.taps(input)) {
                    self.resume();
                }
            }
            Phase::Over => {
                for body in &mut self.bodies {
                    if body.since >= body.act.lasts() && !matches!(body.act, Act::Mime(_)) {
                        body.act = Act::Move;
                    }
                    body.go(Vec2::ZERO, 12.0, 0.0);
                }
            }
        }
        self.move_ball();
        self.part();
        self.note_stats();
        self.train();
        self.was = input;
        if let Some(pair) = &mut self.pair {
            pair.previous = pair.inputs;
        }
    }

    /// What follows a goal: another kick-off, or the end.
    pub(crate) fn resume(&mut self) {
        let Phase::Goal(scorer, _) = self.phase else {
            return;
        };
        if self.clock > 0.0 && self.goals[side(scorer)] < self.first_to {
            self.kick_off(1 - self.touched);
        } else {
            self.finish();
        }
    }

    /// Whether pass or shoot has just been pressed.
    pub(crate) fn taps(&self, input: Input) -> bool {
        (input.pass && !self.was.pass) || (input.shoot && !self.was.shoot)
    }

    /// Takes what is held now as nothing new.
    pub(crate) fn release(&mut self, input: Input) {
        self.was = input;
    }

    /// Whether the player has yet to kick off.
    pub(crate) fn awaits(&self) -> bool {
        self.fresh && self.phase == Phase::Play && self.holder == Holder::Feet(self.lead)
    }

    fn play(&mut self, input: Input) {
        if self.restart_after_foul(input) {
            return;
        }
        self.fresh = false;
        self.clock = (self.clock - STEP).max(0.0);
        self.safe = (self.safe - STEP).max(0.0);
        self.flair = (self.flair - STEP).max(0.0);
        // Never cut off a shot that is on its way.
        if self.clock == 0.0 && !self.is_shot() && self.kick.is_none() {
            self.finish();
            return;
        }
        let body = &self.bodies[self.lead];
        let now = body.velocity.try_normalize().unwrap_or(body.heading);
        self.going = self.going.lerp(now, STEP / RECALL);
        self.foresee();
        self.send_pressers();
        self.pick_lead();
        self.free_controls(input);
        self.take_aim(input);
        self.listen(input);
        self.partner_actions();
        if input.run && !self.was.run {
            self.call_run(self.lead);
        }
        self.think();
        self.lunge();
        self.meet_in_air();
        self.move_all(input);
        self.strike();
        self.keep_both();
        self.tackle();
        self.gather(input);
        self.power_up();
    }

    fn finish(&mut self) {
        self.advantage = None;
        self.restart = None;
        self.settle();
        self.phase = Phase::Over;
        self.farewell();
        self.events.push(Event::Over);
    }

    /// Works out once where a loose ball is going, for everyone who wants to know.
    fn foresee(&mut self) {
        self.path.clear();
        if self.holder != Holder::Nobody {
            return;
        }
        let mut ball = self.ball;
        for _ in 0..75 {
            self.path.push(ball.at);
            ball.step(STEP * 2.0);
        }
    }

    /// Hands the player whoever is best placed, when the one they have is out of it.
    fn pick_lead(&mut self) {
        if self.pair.is_some() {
            return;
        }
        let free = self.holder == Holder::Nobody && self.bound.is_none();
        self.loose = if free { self.loose + STEP } else { 0.0 };
        self.led += STEP;
        if self.aim.is_some() || self.waiting.is_some() || self.bodies[self.lead].act != Act::Move {
            return;
        }
        if self.loose > 0.25 && self.led > 0.5 {
            let time = |who: usize| self.meet(&self.bodies[who], SPRINT).1;
            let first = outfield(HOME).min_by(|&a, &b| time(a).total_cmp(&time(b)));
            if let Some(first) = first.filter(|&who| time(who) < time(self.lead) - 0.35) {
                self.play_as(first);
            }
        }
        if matches!(self.holder, Holder::Feet(who) if side(who) == AWAY) && self.led > 1.4 {
            let ball = self.ball.spot();
            let far = |who: usize| self.bodies[who].at.distance(ball);
            let nearest = self.presser[HOME];
            if far(nearest) < far(self.lead) - 4.0 {
                self.play_as(nearest);
            }
        }
    }

    fn play_as(&mut self, who: usize) {
        if let Some(pair) = &mut self.pair
            && !pair.players.contains(&who)
        {
            let slot = usize::from(pair.players[1] == self.lead);
            pair.players[slot] = who;
        }
        self.lead = who;
        self.led = 0.0;
        self.going = self.bodies[who].heading;
    }

    fn take_aim(&mut self, input: Input) {
        let free = self.is_free_kick();
        let technique = self.training.map_or(Style::Curl, |drill| drill.technique);
        let mine = self.holder == Holder::Feet(self.lead);
        let coming = self.bound == Some(self.lead) && self.holder == Holder::Nobody;
        if !(mine || coming) || self.kick.is_some() {
            if !mine && !coming {
                self.aim = None;
                self.waiting = self.waiting.filter(|shot| self.bound == Some(shot.who));
            }
            return;
        }
        let body = self.bodies[self.lead];
        if mine && !body.is_free() {
            return;
        }
        if let Some(shot) = &mut self.waiting {
            shot.trick |= input.trick && shot.who == self.lead;
            shot.curve |= input.lob && shot.who == self.lead;
            shot.drive |= input.through && shot.who == self.lead;
        }
        let Some(aim) = &mut self.aim else {
            if input.shoot && !self.was.shoot && self.waiting.is_none() {
                let way = body.velocity.try_normalize().unwrap_or(body.heading);
                self.bodies[self.lead].act = Act::Move;
                self.aim = Some(Aim {
                    held: 0.0,
                    star: if free {
                        self.free_aim_at()
                    } else if self.assist {
                        self.open_corner() * 0.8
                    } else {
                        0.0
                    },
                    trick: input.trick && !free,
                    curve: input.lob || (free && technique == Style::Curve),
                    drive: input.through || (free && technique == Style::Drive),
                    way,
                });
            }
            return;
        };
        aim.held += STEP;
        // The last one asked for is the one they get.
        if !free && input.trick && !self.was.trick {
            (aim.trick, aim.curve, aim.drive) = (true, false, false);
        } else if input.lob && !self.was.lob {
            (aim.trick, aim.curve, aim.drive) = (false, true, false);
        } else if input.through && !self.was.through {
            (aim.trick, aim.curve, aim.drive) = (false, false, true);
        }
        let edge = MOUTH - STAR_EDGE;
        aim.star = (aim.star + input.way.y * STEER * STEP).clamp(-edge, edge);
        if input.shoot && aim.fill() < SPENT {
            return;
        }
        let aim = *aim;
        let timing = Timing::of(aim.fill());
        self.aim = None;
        if mine {
            self.shoot(self.lead, timing, aim.star, aim.style());
        } else {
            self.waiting = Some(Waiting {
                who: self.lead,
                timing,
                star: aim.star,
                trick: aim.trick,
                curve: aim.curve,
                drive: aim.drive,
            });
        }
    }

    /// Where across the goal the corner is that the keeper will leave more open, when a shot
    /// begun now is struck.
    fn open_corner(&self) -> f32 {
        let ball = self.ball.spot();
        // Until then they go on moving into place.
        let place = ball + (field::goal() - ball) * self.cover(ball);
        let step = (place - self.keeper().at).clamp_length_max(SHUFFLE * FILL * GOLD.0);
        let keeper = self.keeper().at + step - ball;
        // How far from them the ball passes on its way to each.
        let room = |corner: f32| {
            let way = Vec2::new(HALF.x, corner) - ball;
            corner.signum() * keeper.perp_dot(way.normalize_or(Vec2::X))
        };
        let far = -ball.y.signum() * (MOUTH - STAR_EDGE);
        if room(-far) > room(far) + NEARER {
            -far
        } else {
            far
        }
    }

    /// How far along the way from the ball to the goal the keeper likes to stand.
    fn cover(&self, ball: Vec2) -> f32 {
        let far = ball.distance(field::goal());
        1.0 - (Self::advance(far) / far.max(0.5)).min(0.6)
    }

    /// How far off their line the keeper comes for a ball this far off: near enough to narrow
    /// the goal, but not so near that they cannot move.
    fn advance(far: f32) -> f32 {
        (3.2 - far * 0.15).min(far - 2.5).clamp(0.6, 2.3)
    }

    fn shoot(&mut self, who: usize, timing: Timing, star: f32, style: Style) {
        let what = What::Shot(timing, star, style);
        self.kick = Some(Kick {
            who,
            what,
            power: 0.0,
        });
        self.bodies[who].start(style.act());
    }

    /// Everything pressed but the shot.
    fn listen(&mut self, input: Input) {
        if self.is_free_kick() {
            return;
        }
        let who = self.lead;
        let pressed = |now: bool, before: bool| now && !before;
        let pass = pressed(input.pass, self.was.pass);
        let lob = pressed(input.lob, self.was.lob);
        let through = pressed(input.through, self.was.through);
        let ready = self.kick.is_none() && self.bodies[who].is_free();
        let asks = self.asks_keeper();
        if !asks && self.holder != Holder::Feet(who) {
            self.wind = None;
        }
        let free = self.aim.is_none() && self.bound != Some(who);
        if free && self.kick.is_none() && self.bodies[who].act == Act::Move {
            if pressed(input.dash, self.was.dash) && self.may_dash(who) {
                self.dash(who, input.way);
                return;
            }
            if pressed(input.taunt, self.was.taunt) {
                self.taunt(who);
                return;
            }
        }
        if asks {
            // The shot button kicks it long too: it is the nearest to hand.
            let shoot = pressed(input.shoot, self.was.shoot);
            let given = [
                (pass, Given::Pass),
                (through, Given::Through),
                (lob || shoot, Given::Lob),
            ];
            if let Some((kind, power)) = self.wind_up(input, given) {
                self.thrown_to = self.target(keeper_of(HOME), input.way, power);
                self.thrown = power;
                self.bodies[keeper_of(HOME)].start(match kind {
                    Given::Pass => Act::Place,
                    Given::Through => Act::Throw,
                    Given::Lob => Act::Punt,
                });
            }
            return;
        }
        if self.holder == Holder::Feet(who) {
            if !ready {
                return;
            }
            // With a shot lined up, that button bends it instead.
            let lob = lob && self.aim.is_none();
            let through = through && self.aim.is_none();
            if pass || lob || through {
                self.aim = None;
            } else if self.aim.is_some() {
                self.wind = None;
            } else if pressed(input.trick, self.was.trick)
                && (self.flair == 0.0 || self.may_follow(who))
            {
                self.wind = None;
                self.perform(who, self.trick(input.way), input.way);
                return;
            }
            let given = [
                (pass, Given::Pass),
                (through, Given::Through),
                (lob, Given::Lob),
            ];
            if let Some((kind, power)) = self.wind_up(input, given) {
                let mate = self.target(who, input.way, power);
                let what = match kind {
                    Given::Pass => What::Pass(mate),
                    Given::Through => What::Through(mate),
                    Given::Lob => What::Lob(mate),
                };
                self.kick_to(who, what, power);
            }
            return;
        }
        if self.bound == Some(who) {
            return;
        }
        if pass || lob {
            // Whoever else is nearest to it, but to go after it only if that is nearer.
            let ball = self.ball.spot();
            let far = |who: usize| self.bodies[who].at.distance(ball);
            let next = outfield(HOME)
                .filter(|&other| other != who)
                .min_by(|&a, &b| far(a).total_cmp(&far(b)));
            if let Some(next) = next.filter(|&next| lob || far(next) < far(who) - 1.0) {
                self.play_as(next);
            }
            return;
        }
        if !self.may_press() || !ready {
            return;
        }
        if through {
            self.slide(who);
        } else if pressed(input.shoot, self.was.shoot) {
            self.poke(who);
        }
    }

    /// Fills up whichever pass is held, begun by whichever is `given`. Let go, it is that one, with
    /// so much power.
    fn wind_up(&mut self, input: Input, given: [(bool, Given); 3]) -> Option<(Given, f32)> {
        if let Some((_, kind)) = given.into_iter().find(|(now, _)| *now) {
            self.wind = Some(Wind { kind, held: 0.0 });
        }
        let wind = self.wind.as_mut()?;
        let held = match wind.kind {
            Given::Pass => input.pass,
            Given::Through => input.through,
            Given::Lob => input.lob || input.shoot,
        };
        if held {
            wind.held += STEP;
            return None;
        }
        self.wind.take().map(|wind| (wind.kind, wind.fill()))
    }

    fn kick_to(&mut self, who: usize, what: What, power: f32) {
        self.kick = Some(Kick { who, what, power });
        self.bodies[who].start(if matches!(what, What::Lob(_)) {
            Act::Lob
        } else {
            Act::Pass
        });
    }

    /// The trick the one being played would do now, pushing `way`: on past somebody, off to one
    /// side, back again, or round on the spot. Out of the middle of another it is always a spin.
    pub(crate) fn trick(&self, way: Vec2) -> Trick {
        let ran = self.going.normalize_or(self.bodies[self.lead].heading);
        let on = way.normalize_or_zero().dot(ran);
        if way == Vec2::ZERO || self.may_follow(self.lead) {
            Trick::Spin
        } else if on > 0.6 {
            Trick::Scissors
        } else if on > -0.5 {
            Trick::Feint
        } else {
            Trick::Cut
        }
    }

    fn may_follow(&self, who: usize) -> bool {
        matches!(self.bodies[who].act, Act::Scissors | Act::Feint { .. })
    }

    /// Nobody gets the ball off them meanwhile.
    fn perform(&mut self, who: usize, trick: Trick, way: Vec2) {
        let ran = self.going.normalize_or(self.bodies[who].heading);
        let to = way.normalize_or(self.bodies[who].heading);
        let act = match trick {
            Trick::Spin => Act::Spin,
            Trick::Scissors => Act::Scissors,
            Trick::Feint => Act::Feint {
                to,
                right: to.dot(ran.perp()) > 0.0,
            },
            Trick::Cut => Act::Cut(to),
        };
        self.flair = SPIN_AGAIN;
        self.safe = act.lasts() + 0.15;
        self.bodies[who].start(act);
        self.events.push(Event::Trick(trick));
        // The player's own are not taken in: nobody likes to lose hold of the reins.
        if side(who) == HOME && trick != Trick::Spin {
            let wrong = match trick {
                Trick::Feint => -to,
                Trick::Cut => ran,
                _ => ran.perp() * self.stray().signum(),
            };
            self.take_in(who, wrong);
        }
    }

    /// Whoever is nearest to `who` may go for it, and off `wrong`.
    fn take_in(&mut self, who: usize, wrong: Vec2) {
        let at = self.bodies[who].at;
        let far = |other: usize| self.bodies[other].at.distance(at);
        let nearest = outfield(1 - side(who))
            .filter(|&other| matches!(self.bodies[other].act, Act::Move | Act::Poke))
            .min_by(|&a, &b| far(a).total_cmp(&far(b)))
            .filter(|&other| far(other) < TAKEN_IN);
        let Some(other) = nearest else { return };
        if self.roll() < self.level.falls_for() {
            self.bodies[other].start(Act::Fooled(wrong));
            self.bodies[other].rest = FOOLED_TIME;
            self.events.push(Event::Beaten(side(who)));
        }
    }

    /// Whether the ball is there to be won from the other side.
    fn may_press(&self) -> bool {
        !self.is_ours() && !matches!(self.holder, Holder::Hands(_))
    }

    /// Turned to the ball if it is anywhere near, and off at it.
    fn go_in(&mut self, who: usize, pace: f32) {
        let body = &mut self.bodies[who];
        let ball = self.ball.spot();
        if body.at.distance(ball) < 3.0 {
            body.heading = (ball - body.at).normalize_or(body.heading);
        }
        body.velocity = body.heading * pace;
    }

    fn poke(&mut self, who: usize) {
        if !self.bodies[who].is_free() || self.bodies[who].rest > 0.0 {
            return;
        }
        self.go_in(who, POKE);
        self.bodies[who].start(Act::Poke);
        self.events.push(Event::Poke);
    }

    fn slide(&mut self, who: usize) {
        if !self.bodies[who].is_free() || self.bodies[who].rest > 0.0 {
            return;
        }
        self.go_in(who, SLIDE);
        self.bodies[who].start(Act::Slide);
        self.events.push(Event::Slide(who));
    }

    /// The foot meets the ball.
    fn strike(&mut self) {
        let Some(Kick { who, what, power }) = self.kick else {
            return;
        };
        let contact = if self.is_free_kick() && matches!(what, What::Shot(..)) {
            free_kick::CONTACT
        } else {
            match what {
                What::Pass(_) | What::Through(_) => PASS_CONTACT,
                What::Lob(_) => SHOT_CONTACT,
                What::Shot(_, _, style) => style.contact(),
            }
        };
        if self.bodies[who].since < contact {
            return;
        }
        self.kick = None;
        self.holder = Holder::Nobody;
        self.touched = side(who);
        self.bodies[who].rest = LET_GO;
        self.facing(side(who), |play| match what {
            What::Pass(mate) => {
                let to = play.lead_pass(play.ball.spot(), &play.bodies[mate], power);
                let to = to + play.off_by(who, to);
                play.roll_to(to, power);
                play.send(mate);
                play.events.push(Event::Pass);
            }
            What::Through(mate) => {
                let to = through_target(&play.bodies[mate], power);
                let to = field::keep_in(to + play.off_by(who, to), 1.2);
                play.roll_to(to, power);
                play.send(mate);
                play.onto = Some(to);
                play.events.push(Event::Pass);
            }
            What::Lob(mate) => play.lob(who, mate, power),
            What::Shot(timing, star, style) => play.launch(who, timing, star, style),
        });
    }

    /// How far a pass to `to` goes wrong.
    fn off_by(&mut self, who: usize, to: Vec2) -> Vec2 {
        let far = self.bodies[who].at.distance(to);
        let astray = self.skill(side(who)).astray;
        let astray = if who == self.lead { 0.0 } else { astray };
        Vec2::new(self.stray(), self.stray()) * astray * far * 0.13
    }

    /// The ball is on its way to `mate`, who is played from now on if they can be.
    fn send(&mut self, mate: usize) {
        self.bound = Some(mate);
        self.onto = None;
        self.foresee();
        if side(mate) == HOME {
            self.play_as(mate);
        }
    }

    /// Over everybody's head, to come down in front of a teammate on the run. The more power, the
    /// further on and the higher.
    fn lob(&mut self, who: usize, mate: usize, power: f32) {
        let (to, time) = self.lob_target(who, mate, power);
        let to = to + self.off_by(who, to);
        self.ball.velocity = ball::lofted(self.ball.at, Vec3::new(to.x, 0.8, to.y), time);
        self.ball.spin = Vec3::ZERO;
        self.send(mate);
        self.events.push(Event::Lob);
    }

    fn lob_target(&self, who: usize, mate: usize, power: f32) -> (Vec2, f32) {
        let body = self.bodies[mate];
        let time = 0.95 + (0.03 + 0.012 * power) * self.ball.spot().distance(body.at);
        // No further on than they can still strike it from.
        let ahead = body.at + body.velocity * time * 0.7 + Vec2::X * (0.8 + 3.6 * power);
        let to = Vec2::new(ahead.x.min(HALF.x - 4.2), ahead.y * 0.9);
        // With somebody near the goal, to where they can run on to it and head it in.
        let header = Vec2::new(HALF.x - 4.6, to.y.clamp(-1.8, 1.8));
        let to = if side(who) == HOME && body.at.distance(field::goal()) < 10.0 {
            to + (header - to).clamp_length_max(1.6)
        } else {
            to
        };
        (field::keep_in(to, 1.4), time)
    }

    /// A spot far enough ahead of a runner for them to meet a pass there.
    fn lead_pass(&self, from: Vec2, mate: &Body, power: f32) -> Vec2 {
        let arrival = ARRIVAL + HARD * power;
        let mut to = mate.at;
        for _ in 0..3 {
            let distance = from.distance(to);
            let speed = ball::roll_speed(distance, arrival);
            let time = distance / ((speed + arrival) * 0.5);
            to = field::keep_in(mate.at + mate.velocity * time * 0.85, 0.9);
        }
        to
    }

    fn roll_to(&mut self, to: Vec2, power: f32) {
        let way = to - self.ball.spot();
        let speed = ball::roll_speed(way.length(), ARRIVAL + HARD * power).min(15.0 + 4.0 * power);
        let way = way.normalize_or(Vec2::X) * speed;
        self.ball.velocity = Vec3::new(way.x, 0.0, way.y);
        self.ball.spin = Vec3::Y.cross(self.ball.velocity) / RADIUS;
    }

    fn launch(&mut self, who: usize, timing: Timing, across: f32, style: Style) {
        let (mine, guard) = (self.attack, self.guarded());
        let fire = self.has(mine, Power::Fire);
        self.powers[mine][Power::Fire as usize] = 0.0;
        self.shot = Shot {
            who,
            style,
            timing,
            fire,
        };
        self.shots += u32::from(mine == HOME);
        self.bound = None;
        self.waiting = None;
        self.seen[guard] = Some(0.0);
        // A ball struck cleanly is the hardest to read and to reach. So is any ball while they
        // are still on their way across the goal.
        let (delay, effort, spread) = match timing {
            Timing::Gold => (0.03, 0.92, 0.36),
            Timing::Good => (0.01, 0.94, 0.42),
            Timing::Early | Timing::Late => (0.0, 1.0, 0.2),
        };
        let mut target = star(across);
        let from = self.ball.at;
        let distance = self.ball.spot().distance(target.xz());
        // Nobody expects one of these, unless there is time to see it coming.
        let close = (2.0 - distance / 7.0).clamp(0.0, 1.0);
        let shock = match style {
            Style::Curl | Style::Knuckle | Style::Drive => 0.0,
            // It takes longer to get there, and they see that.
            Style::Curve => -0.05,
            Style::Volley | Style::Header => 0.03,
            Style::Bicycle => 0.10 * close - 0.03,
        } + if fire { 0.05 } else { 0.0 };
        let sharp = self.skill(guard).keeper + if guard == AWAY { self.sharp } else { 0.0 };
        let sharp = sharp + SHARP * f32::from(self.is(keeper_of(guard), Gift::Gloves))
            - SHARP * f32::from(self.is(who, Gift::Shot));
        let caught = (self.keeper().velocity.length() / SHUFFLE).min(1.0);
        self.read = Read {
            delay: REACTION + delay + shock + 0.12 * caught - 0.08 * sharp + self.stray() * 0.05,
            astray: self.stray() * 0.3,
            effort: effort + 0.34 * sharp - 0.55 * caught - shock * 2.0 + self.stray() * spread,
        };
        let far = (distance / 9.0).clamp(0.5, 1.6);
        let (wide, high) = (self.stray(), self.stray());
        // It starts out wide of the keeper and bends back in.
        let bend = across.signum();
        let (speed, spin) = match timing {
            Timing::Gold => {
                target.z += wide * 0.07;
                target.y += high * 0.06;
                // From further out it is hit harder, or they would have all the time they need.
                let speed = 22.0 + HARDER * (distance - 9.0).clamp(0.0, 7.0);
                (speed, Vec3::new(0.0, bend * 34.0, 0.0))
            }
            Timing::Good => {
                // A quick release still rewards aiming at the open corner.
                let accuracy = if mine == HOME { 0.96 } else { 0.90 };
                target.z = target.z * accuracy + wide * 0.62 * far;
                target.y = (target.y * 0.82 + high * 0.42 * far).max(0.25);
                let speed = if mine == HOME { 19.0 } else { 17.5 };
                (speed, Vec3::new(0.0, bend * 16.0, 0.0))
            }
            Timing::Early => {
                target.z = target.z * 0.75 + wide * 0.8 * far;
                target.y = 0.2;
                (10.5, Vec3::ZERO)
            }
            Timing::Late => {
                target.z += wide * 1.1 * far;
                target.y = BAR + 0.5 + high * 0.75;
                (19.0, Vec3::ZERO)
            }
        };
        let clean = matches!(timing, Timing::Gold | Timing::Good);
        if style == Style::Drive {
            target.y = RADIUS + 0.04;
        }
        let (pace, spin, wobble) = match style {
            Style::Drive => (if clean { 1.15 } else { 0.9 }, Vec3::ZERO, 0.0),
            Style::Curl => (1.0, spin, 0.0),
            Style::Curve if clean => (0.80, Vec3::Y * bend * 45.0, 0.0),
            Style::Curve => (1.0, spin, 0.0),
            Style::Knuckle if clean => (1.06, Vec3::ZERO, SWIMS),
            Style::Knuckle => (1.0, spin, 0.0),
            Style::Volley => (1.05, spin * 0.4, 0.0),
            Style::Header => (0.78, Vec3::ZERO, 0.0),
            Style::Bicycle => (1.08, spin * 0.3, 0.0),
        };
        let swerve = if style == Style::Curve && clean {
            SWERVE
        } else {
            1.0
        };
        let speed = speed * pace * if fire { 1.3 } else { 1.0 };
        self.ball.velocity = if style == Style::Drive && clean {
            (target - from).with_y(0.0).normalize_or(Vec3::X) * speed + Vec3::Y * 0.35
        } else if timing == Timing::Early {
            // Scuffed along the ground.
            let way = (target - from).with_y(0.0).normalize_or(Vec3::X);
            way * speed + Vec3::Y * 0.6
        } else {
            ball::swerving(from, target, speed, spin, wobble, swerve)
        };
        self.ball.spin = spin;
        (self.ball.wobble, self.ball.swerve) = (wobble, swerve);
        if self.is_free_kick() && style == Style::Knuckle {
            self.ball.wobble *= 1.25;
            self.read.delay += 0.06;
        }
        self.events.push(Event::Shot(timing));
    }

    /// Whoever means to shoot from a high ball gets under it, and starts the move just in time.
    fn meet_in_air(&mut self) {
        let Some(who) = self.bound else { return };
        if self.holder != Holder::Nobody || self.kick.is_some() {
            return;
        }
        let Some(style) = self.air_style(who) else {
            return;
        };
        let Some((spot, time)) = self.crossing_at(style.meets().0) else {
            return;
        };
        if time > style.contact() {
            return;
        }
        let stand = self.stand_for(who, style, spot);
        if self.bodies[who].at.distance(stand) > 0.9 + time * SPRINT {
            return;
        }
        let aimed = self.aim.take().filter(|_| who == self.lead);
        let shot = self.waiting.take();
        let (timing, star) = match (shot, aimed) {
            (Some(shot), _) => (shot.timing, shot.star),
            // Still held: it goes as it is, and holding on is not punished.
            (_, Some(aim)) => (Timing::of(aim.fill().min(GOOD.1)), aim.star),
            _ => return,
        };
        self.shoot(who, timing, star, style);
        self.bodies[who].since = style.contact() - time;
    }

    /// Whether the one being played would head the ball that is on its way to them.
    pub(crate) fn heads(&self) -> bool {
        self.bodies[self.lead].at.distance(field::goal()) < HEADS
    }

    /// How `who` would shoot from the ball in the air, if they mean to and it is high enough.
    fn air_style(&self, who: usize) -> Option<Style> {
        let trick = match (self.waiting, self.aim) {
            (Some(shot), _) if shot.who == who => shot.trick,
            (_, Some(aim)) if who == self.lead => aim.trick,
            _ => return None,
        };
        let peak = self.path.iter().take(60).map(|at| at.y).fold(0.0, f32::max);
        let turn = if side(who) == self.attack { 1.0 } else { -1.0 };
        let near = self.bodies[who].at.distance(field::goal() * turn) < HEADS;
        let style = if trick {
            Style::Bicycle
        } else if near {
            Style::Header
        } else {
            Style::Volley
        };
        (peak > style.meets().0 + 0.05).then_some(style)
    }

    /// Where the ball comes down through `height`, and how long until then.
    fn crossing_at(&self, height: f32) -> Option<(Vec3, f32)> {
        let index = self
            .path
            .windows(2)
            .position(|pair| pair[1].y <= height && pair[1].y < pair[0].y && pair[0].y > height)?;
        let (high, low) = (self.path[index], self.path[index + 1]);
        let share = (high.y - height) / (high.y - low.y).max(1.0e-4);
        Some((high.lerp(low, share), (index as f32 + share) * STEP * 2.0))
    }

    /// Where to stand to meet a ball at `spot`.
    fn stand_for(&self, who: usize, style: Style, spot: Vec3) -> Vec2 {
        let turn = if side(who) == self.attack { 1.0 } else { -1.0 };
        let way = (field::goal() * turn - spot.xz()).normalize_or(Vec2::X * turn);
        field::keep_in(spot.xz() - way * style.meets().1, GIRTH)
    }

    fn move_all(&mut self, input: Input) {
        for side in [HOME, AWAY] {
            self.facing(side, |play| {
                for who in outfield(side) {
                    play.move_one(who, input);
                }
            });
        }
    }

    /// Moves someone whose side attacks +X.
    fn move_one(&mut self, who: usize, input: Input) {
        if self.is_free_kick() || (self.training.is_some() && who != self.lead) {
            return;
        }
        let input = self.input_for(who, input);
        let mut body = self.bodies[who];
        let swift = if self.is(who, Gift::Pace) { SWIFT } else { 1.0 };
        let haste = self.haste(side(who)) * swift;
        if body.act != Act::Move && body.since >= body.act.lasts() {
            if matches!(body.act, Act::Mime(_)) {
                self.taunted(who);
                body = self.bodies[who];
            }
            body.start(Act::Move);
        }
        if body.act == Act::Slide
            && body.rest == 0.0
            && body.since >= SLIDES
            && body.since - STEP < SLIDES
        {
            self.events.push(Event::SlideMiss(who));
            body.rest = (SLIDE_TIME - body.since).max(0.0);
        }
        let kick = self.kick.filter(|kick| kick.who == who);
        match body.act {
            Act::Move => {
                if self.controlled(who) {
                    let active = self.lead;
                    self.lead = who;
                    self.steer(&mut body, input, haste);
                    self.lead = active;
                } else {
                    let pace = haste * self.skill(side(who)).pace;
                    self.wander(who, &mut body, pace);
                }
            }
            Act::Slide => {
                let left = (1.0 - body.since / 0.62).max(0.0);
                body.go(body.heading * SLIDE * left, 40.0, 0.0);
            }
            Act::Poke => {
                let left = (1.0 - body.since / POKE_TIME).max(0.0);
                body.go(body.heading * POKE * left, 40.0, 0.0);
            }
            Act::Spin => {
                let way = if who == self.lead && input.way != Vec2::ZERO {
                    input.way
                } else {
                    body.heading
                };
                body.go(way * SPRINT * 1.08 * haste, 26.0, 9.0);
            }
            Act::Scissors => {
                let way = if who == self.lead && input.way != Vec2::ZERO {
                    input.way
                } else {
                    body.heading
                };
                body.go(way * JOG * 0.9 * haste, 22.0, 6.0);
            }
            Act::Feint { to, .. } if body.since < 0.13 => {
                let ran = self.going.normalize_or_zero();
                body.go((ran * JOG * 0.7 - to * 1.8) * haste, 30.0, 0.0);
            }
            Act::Feint { to, .. } => body.go(to * SPRINT * 1.15 * haste, 48.0, 16.0),
            Act::Cut(_) if body.since < 0.10 => body.go(Vec2::ZERO, 45.0, 0.0),
            Act::Cut(to) => body.go(to * SPRINT * 1.1 * haste, 50.0, 24.0),
            Act::Fooled(way) => {
                let left = (1.0 - body.since / FOOLED_TIME).max(0.0);
                body.go(way * 2.8 * left, 16.0, 0.0);
            }
            Act::Dash => Self::dashing(&mut body, haste),
            Act::Mime(_) => body.go(Vec2::ZERO, 30.0, 0.0),
            Act::Volley | Act::Header | Act::Bicycle => {
                self.leap(who, &mut body, kick);
            }
            _ => {
                // The kick carries them on, slowing.
                body.go(body.velocity * 0.9, 9.0, 0.0);
                match kick.map(|kick| kick.what) {
                    Some(What::Shot(_, star, _)) => {
                        body.face(Vec2::new(HALF.x, star) - body.at, 22.0);
                    }
                    Some(What::Pass(mate) | What::Through(mate) | What::Lob(mate)) => {
                        body.face(self.bodies[mate].at - body.at, 22.0);
                    }
                    None => {}
                }
            }
        }
        self.bodies[who] = body;
    }

    /// Under a ball in the air: they drift to where it will be, turned the way the move needs.
    fn leap(&self, who: usize, body: &mut Body, kick: Option<Kick>) {
        let Some(What::Shot(_, star, style)) = kick.map(|kick| kick.what) else {
            body.go(body.velocity * 0.86, 14.0, 0.0);
            return;
        };
        let left = (style.contact() - body.since).max(STEP);
        if let Some((spot, _)) = self.crossing_at(style.meets().0) {
            let gap = self.stand_for(who, style, spot) - body.at;
            body.go((gap / left).clamp_length_max(SPRINT * 1.2), 90.0, 0.0);
        }
        let way = Vec2::new(HALF.x, star) - body.at;
        // Over their head, with their back to the goal.
        let way = if style == Style::Bicycle { -way } else { way };
        body.face(way, 26.0);
    }

    /// Moves the one being played.
    fn steer(&self, body: &mut Body, input: Input, haste: f32) {
        let way = input.way.clamp_length_max(1.0);
        let pace = RUN * haste;
        if let Some(aim) = self.aim
            && self.holder == Holder::Feet(self.lead)
        {
            // Lining up a shot they run on, and the keys move the star.
            body.go(aim.way * JOG * AIMING * haste, 14.0, 0.0);
            body.face(Vec2::new(HALF.x, aim.star) - body.at, 5.0);
        } else if self.holder == Holder::Feet(self.lead) {
            body.go(way * pace * DRIBBLING, 31.0, 15.0);
        } else if self.bound == Some(self.lead) {
            // A pass is met without being asked; the keys only lean them.
            let lean = if self.aim.is_some() { Vec2::ZERO } else { way };
            self.receive(self.lead, body, haste, lean);
        } else if input.pass && self.may_press() {
            let going = self.ball.velocity.xz() * 0.15;
            let gap = self.ball.spot() + going - body.at;
            body.go(gap.normalize_or_zero() * SPRINT * haste, 26.0, 14.0);
        } else if way == Vec2::ZERO {
            // Left alone, they do what any of the others would.
            self.wander(self.lead, body, haste);
        } else {
            body.go(way * pace, 32.0, 17.0);
        }
    }

    /// Goes to where a ball on its way to them can be met.
    fn receive(&self, who: usize, body: &mut Body, pace: f32, lean: Vec2) {
        let style = self.air_style(who);
        let high = style.and_then(|style| {
            let (spot, time) = self.crossing_at(style.meets().0)?;
            Some((self.stand_for(who, style, spot), time))
        });
        // On to a through ball, not back for it.
        let onto = self.onto.and_then(|to| {
            let left = self.path.iter().position(|at| at.xz().distance(to) < 1.0)?;
            Some((to, left as f32 * STEP * 2.0))
        });
        let meet = || self.meet(body, SPRINT * pace);
        let (spot, time) = high.or(onto).unwrap_or_else(meet);
        let gap = spot - body.at;
        let hurry = (gap.length() / time.max(0.08)).min(SPRINT * pace * 1.05);
        body.go(gap.normalize_or_zero() * hurry + lean * 1.2, 24.0, 12.0);
        body.face(self.ball.spot() - body.at, 9.0);
    }

    /// Moves someone nobody is playing.
    fn wander(&self, who: usize, body: &mut Body, pace: f32) {
        if self.holder == Holder::Feet(who) {
            let wish = if self.kick.is_some() || self.mull < 0.0 {
                Vec2::ZERO
            } else {
                self.dribble(who) * SPRINT * 0.86 * pace
            };
            body.go(wish, 18.0, 10.0);
            return;
        }
        if self.bound == Some(who) {
            self.receive(who, body, pace, Vec2::ZERO);
            return;
        }
        let (spot, hurry) = self.post(who);
        body.run_to(spot, hurry * pace, 17.0);
        if body.velocity.length() < 1.6 {
            body.face(self.ball.spot() - body.at, 8.0);
        }
    }

    /// Where someone going at `pace` first gets to the ball, and how long until they do.
    fn meet(&self, body: &Body, pace: f32) -> (Vec2, f32) {
        let mut time = 0.0;
        for at in &self.path {
            let near = body.at.distance(at.xz()) - REACH * 0.5 <= pace * time;
            if near && at.y < KNEE {
                return (at.xz(), time);
            }
            time += STEP * 2.0;
        }
        let last = self.path.last().map_or(self.ball.spot(), |at| at.xz());
        (last, time)
    }

    /// Slides can clear a loose ball; held balls may also be poked or barged away.
    fn tackle(&mut self) {
        let holder = match self.holder {
            Holder::Feet(who) => Some(who),
            Holder::Hands(_) => return,
            Holder::Nobody => None,
        };
        if (holder.is_some() && self.safe > 0.0) || self.ball.is_in_goal() {
            return;
        }
        let ball = self.ball.spot();
        for who in 0..ALL {
            if keeps(who) || holder.is_some_and(|holder| side(holder) == side(who)) {
                continue;
            }
            let body = self.bodies[who];
            let others = side(who);
            if body.act == Act::Slide {
                if body.rest > 0.0
                    || !(0.04..SLIDES).contains(&body.since)
                    || self.ball.at.y >= KNEE
                {
                    continue;
                }
                let foot = body.at + body.heading * 0.5;
                let ball_gap = foot.distance(ball);
                let clipped =
                    holder.filter(|&holder| foot.distance(self.bodies[holder].at) < GIRTH + 0.22);
                let body_first = clipped.is_some_and(|holder| {
                    foot.distance(self.bodies[holder].at) - GIRTH < ball_gap - RADIUS
                });
                let caught = ball_gap < 0.78 && (ball - body.at).dot(body.heading) > 0.0;
                if body_first || (!caught && clipped.is_some()) {
                    // Keep the victim's next pass or shot intact: this is advantage, not a restart.
                    self.safe = ADVANTAGE;
                    if let Some(victim) = holder {
                        self.advantage = Some(Advantage {
                            who: victim,
                            at: self.bodies[victim].at,
                            left: ADVANTAGE,
                        });
                    }
                    self.bodies[who].rest = (SLIDE_TIME - body.since).max(0.0) + 0.25;
                    self.events.push(Event::Foul(who));
                    return;
                }
                if !caught {
                    continue;
                }
                if let Some(holder) = holder {
                    if matches!(self.bodies[holder].act, Act::Mime(_)) {
                        self.events.push(Event::Caught(side(holder)));
                        self.bodies[holder].start(Act::Tumble);
                    }
                    self.lose(holder, 0.18);
                    self.events.push(Event::Steal(others));
                } else {
                    self.settle();
                }
                self.bodies[who].rest = (SLIDE_TIME - body.since).max(0.0);
                let way = body.heading * 5.5;
                self.ball.velocity = Vec3::new(way.x, 1.2, way.y);
                self.ball.wobble = 0.0;
                self.ball.swerve = 1.0;
                self.touched = others;
                self.events.push(Event::SlideHit);
                return;
            }
            let Some(holder) = holder else { continue };
            if body.act == Act::Poke {
                let foot = body.at + body.heading * 0.42;
                let time = (POKES.0..POKES.1).contains(&body.since);
                if time && foot.distance(ball) < 0.62 {
                    self.win(who, holder);
                    return;
                }
                continue;
            }
            // Mid-kick it has all but gone.
            let dashes = body.act == Act::Dash;
            let reach = if dashes { 0.85 } else { 0.66 };
            let near = body.at.distance(ball) < reach && self.kick.is_none();
            if !near || !(dashes || body.act == Act::Move) || body.rest > 0.0 {
                continue;
            }
            let rate = if who == self.lead {
                2.6
            } else {
                self.skill(others).steal
            };
            let rate = if self.is(who, Gift::Tackle) {
                rate * KEEN
            } else {
                rate
            };
            let rate = if self.has(1 - others, Power::Frost) {
                rate * 0.4
            } else {
                rate
            };
            // Barged off it.
            let rate = if dashes { rate * 4.0 } else { rate };
            if self.roll() < rate * STEP {
                self.win(who, holder);
                return;
            }
        }
    }

    /// `who` takes it cleanly off `holder`.
    fn win(&mut self, who: usize, holder: usize) {
        let showing = matches!(self.bodies[holder].act, Act::Mime(_));
        self.lose(holder, 0.7);
        if showing {
            self.bodies[holder].start(Act::Tumble);
            self.events.push(Event::Caught(side(holder)));
        }
        self.take(who);
        self.events.push(Event::Steal(side(who)));
    }

    /// `who` no longer has the ball, and is out of it for a moment.
    fn lose(&mut self, who: usize, rest: f32) {
        self.settle();
        self.holder = Holder::Nobody;
        self.bodies[who].rest = rest;
    }

    /// The ball is at the feet of `who` now.
    fn take(&mut self, who: usize) {
        self.holder = Holder::Feet(who);
        self.touched = side(who);
        self.bound = None;
        self.seen = [None; 2];
        self.safe = 0.45;
        self.mull = 0.0;
        if side(who) == HOME && who != self.lead {
            self.play_as(who);
        }
    }

    /// Someone in reach of a loose ball takes it.
    fn gather(&mut self, input: Input) {
        if self.is_free_kick() {
            return;
        }
        let loose = self.holder == Holder::Nobody && self.kick.is_none();
        if !loose || self.ball.is_in_goal() {
            return;
        }
        let ball = self.ball.at;
        // A shot flies past them.
        let fast = self.ball.velocity.length();
        if ball.y >= KNEE || fast >= TAKES {
            return;
        }
        let far = |who: usize| {
            let body = &self.bodies[who];
            // Only whoever it is meant for is ready for a hard one.
            let ready = (fast < TAME || self.bound == Some(who))
                && body.rest == 0.0
                && !matches!(body.act, Act::Tumble | Act::Slide | Act::Fooled(_));
            // Cutting out a pass meant for somebody else is harder than taking your own.
            let cut = self.bound.is_some_and(|mate| side(mate) != side(who));
            let reach = if cut { REACH * 0.72 } else { REACH };
            let far = body.at.distance(ball.xz());
            (ready && far < reach).then_some(far)
        };
        let nearest = (0..ALL)
            .filter(|&who| !keeps(who))
            .filter_map(|who| Some((who, far(who)?)))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((who, _)) = nearest else { return };
        let receiving = self.bound == Some(who) && who == self.lead && self.waiting.is_none();
        self.take(who);
        if receiving && let Some(heading) = self.input_for(who, input).way.try_normalize() {
            self.bodies[who].heading = heading;
        }
        self.events.push(Event::Control);
        if let Some(shot) = self.waiting.take()
            && shot.who == who
        {
            // Struck first time.
            let style = grounded(shot.trick, shot.curve, shot.drive);
            self.shoot(who, shot.timing, shot.star, style);
            self.bodies[who].since = SHOT_CONTACT * 0.6;
        }
    }

    fn move_ball(&mut self) {
        match self.holder {
            Holder::Feet(who) => {
                let body = &self.bodies[who];
                let speed = body.velocity.length();
                // Pushed ahead with every other step, then caught up with.
                let push = (body.strides * std::f32::consts::TAU).sin();
                let ahead = 0.40 + 0.045 * speed + 0.022 * speed * push;
                let to = body.at + body.heading * ahead + body.right() * 0.09;
                let to = field::keep_in(to, RADIUS);
                self.ball.carry(to, body.velocity, STEP);
            }
            Holder::Hands(held) => {
                self.facing(1 - held, |play| {
                    let hands = play.keeper_hands();
                    play.ball.held(hands, STEP);
                });
            }
            Holder::Nobody => {
                let before = self.ball.at;
                let knocks = self.ball.step(STEP);
                self.block_wall(before);
                self.note(knocks);
                self.block();
                self.facing(HOME, |play| play.save(before));
                self.facing(AWAY, |play| play.save(ball::about(before)));
            }
        }
    }

    /// A shot may meet somebody of the other side on its way. They get one try at it.
    fn block(&mut self) {
        if self.phase != Phase::Play || !self.is_shot() || self.ball.at.y > 1.5 {
            return;
        }
        for who in outfield(1 - side(self.shot.who)) {
            if self.wall_member(who) {
                continue;
            }
            let body = self.bodies[who];
            let near = body.at.distance(self.ball.spot()) < GIRTH + RADIUS;
            if !near || body.rest > 0.0 {
                continue;
            }
            self.bodies[who].rest = 0.35;
            // A well-placed drive is harder to stop with a last-second block.
            let block = match (side(who), self.shot.timing) {
                (AWAY, Timing::Gold) => 0.12 + self.level.skill().eager * 0.42,
                (AWAY, Timing::Good) => 0.27 + self.level.skill().eager * 0.30,
                _ => 0.55,
            };
            if self.shot.fire || self.roll() > block {
                continue;
            }
            let (aside, up) = (self.stray(), self.roll());
            let velocity = self.ball.velocity;
            let across = velocity.cross(Vec3::Y).normalize_or_zero();
            self.ball.velocity = velocity * -0.22 + across * aside * 5.0 + Vec3::Y * 2.0 * up;
            self.ball.spin *= 0.2;
            (self.ball.wobble, self.ball.swerve) = (0.0, 1.0);
            self.seen = [None; 2];
            self.touched = side(who);
            self.events.push(Event::Block);
            return;
        }
    }

    fn note(&mut self, knocks: Knocks) {
        if knocks.frame > 1.5 {
            self.events.push(Event::Post);
        }
        if knocks.wire > 2.0 {
            self.events.push(Event::Fence);
        }
        if self.phase != Phase::Play {
            return;
        }
        if self.ball.is_in_goal() {
            let by = if self.ball.at.x > 0.0 { HOME } else { AWAY };
            // Off somebody of the other side, it is given to the forward.
            let scorer = if side(self.shot.who) == by {
                self.shot.who
            } else {
                by * FIVE
            };
            self.goals[by] += 1;
            if by == HOME {
                self.warm(1);
            }
            self.settle();
            self.pick_party(by);
            self.touched = by;
            self.phase = Phase::Goal(scorer, 0.0);
            self.events.push(Event::Goal(by));
        }
    }

    /// Every goal let in sharpens the away keeper, each a little less than the last.
    pub(crate) fn warm(&mut self, goals: u32) {
        for _ in 0..goals {
            self.sharp += (1.0 - self.sharp) * 0.09;
        }
    }

    /// Nobody stands inside anybody else.
    fn part(&mut self) {
        for first in 0..ALL {
            let (before, after) = self.bodies.split_at_mut(first + 1);
            let one = &mut before[first];
            for (gap, other) in after.iter_mut().enumerate() {
                let low = |act| matches!(act, Act::Slide | Act::Tumble);
                if low(one.act) || low(other.act) {
                    continue;
                }
                // A keeper gives way less than others do.
                let share = match (keeps(first), keeps(first + 1 + gap)) {
                    (true, false) => 0.25,
                    (false, true) => 0.75,
                    _ => 0.5,
                };
                push_apart(one, other, share, 1.0 - share);
            }
        }
    }
}

/// How far one whole stride, left and right, takes someone going this fast.
fn stride(speed: f32) -> f32 {
    (0.95 + 0.33 * speed).min(2.6)
}

fn push_apart(one: &mut Body, other: &mut Body, first: f32, second: f32) {
    let gap = other.at - one.at;
    let room = GIRTH * 2.0 - gap.length();
    if room > 0.0 {
        let way = gap.normalize_or(Vec2::Y);
        one.at = field::keep_in(one.at - way * room * first, GIRTH);
        other.at = field::keep_in(other.at + way * room * second, GIRTH);
    }
}

/// A keeper, seen with the goal they guard at +X: `facing` whichever side attacks it.
impl Play {
    /// Where the ball sits when the keeper has it.
    fn keeper_hands(&self) -> Vec3 {
        let body = self.keeper();
        match body.act {
            Act::Dive(_) => self.gloves().1,
            Act::Gather { height } => {
                // Scooped up from where it came to the chest.
                let share = (body.since / 0.3).min(1.0);
                let low = height.clamp(RADIUS, 1.5);
                let at = body.at + body.heading * (0.34 + (HUGGED.0 - 0.34) * share);
                Vec3::new(at.x, low + (HUGGED.1 - low) * share, at.y)
            }
            Act::Rise(dive) => {
                // Pulled in from where it was caught, and up with them.
                let share = (body.since / RISE).min(1.0);
                let at = body.at + body.heading * (0.2 + (HUGGED.0 - 0.2) * share);
                let hugged = Vec3::new(at.x, 0.3 + (HUGGED.1 - 0.3) * share, at.y);
                let across = dive.from + dive.covered(DOWN) * dive.gap.signum();
                let caught = Vec3::new(body.at.x - 0.12, dive.landed(), across);
                let near = eased(body.since / 0.26);
                // Round the front of them, not through them.
                let round = body.heading * 0.26 * (near * std::f32::consts::PI).sin();
                caught.lerp(hugged, near) + Vec3::new(round.x, 0.0, round.y)
            }
            Act::Throw => {
                // Drawn back from the chest, then swung low past the hip.
                let share = body.since / THROW_CONTACT;
                let (back, through) = (eased(share / 0.55), eased((share - 0.5) / 0.5));
                let ahead = HUGGED.0 - (HUGGED.0 + 0.42) * back + 0.86 * through;
                let low = HUGGED.1 - 0.14 * back - 0.60 * through;
                let at = body.at + body.heading * ahead + body.right() * 0.22 * back;
                Vec3::new(at.x, low, at.y)
            }
            Act::Place => {
                // Bent down with it, and left lying there for the foot.
                let share = eased(body.since / (PLACE_CONTACT * 0.6));
                let at = body.at + body.heading * (HUGGED.0 + 0.23 * share);
                Vec3::new(at.x, HUGGED.1 + (RADIUS - HUGGED.1) * share, at.y)
            }
            Act::Punt => {
                // Held out, then let fall on to the foot that swings up at it.
                let share = body.since / PUNT_CONTACT;
                let (out, fallen) = (eased(share / 0.5), ((share - 0.55) / 0.45).clamp(0.0, 1.0));
                let at =
                    body.at + body.heading * (HUGGED.0 + 0.45 * out) + body.right() * 0.08 * out;
                let up = HUGGED.1 + 0.06 * out - 0.52 * fallen * fallen;
                Vec3::new(at.x, up, at.y)
            }
            _ => {
                let at = body.at + body.heading * HUGGED.0;
                Vec3::new(at.x, HUGGED.1, at.y)
            }
        }
    }

    /// Everything of the keeper's that stops a ball, as lines through their body and arms.
    fn shape(&self) -> [(Vec3, Vec3); 2] {
        let (chest, gloves) = self.gloves();
        let feet = Vec3::new(self.keeper().at.x, 0.15, self.keeper().at.y);
        if self.keeper().act == Act::Move {
            let arms = self.keeper().right() * SPREAD;
            let arms = Vec3::new(arms.x, 0.0, arms.y);
            let at = chest + Vec3::Y * 0.05;
            return [(feet, chest + Vec3::Y * 0.45), (at - arms, at + arms)];
        }
        [(feet.lerp(chest, 0.5), chest), (chest, gloves)]
    }

    /// The keeper's middle, and how far their gloves have got.
    fn gloves(&self) -> (Vec3, Vec3) {
        let body = self.keeper();
        let chest = Vec3::new(body.at.x, 0.75, body.at.y);
        match body.act {
            Act::Dive(dive) => {
                let up = (dive.height - 0.75) * Dive::stretched(body.since);
                let across = dive.from + dive.covered(body.since) * dive.gap.signum();
                // Down to the ground again once it has been stretched for.
                let high = 0.75 + up;
                let tip = high + (dive.landed().min(high) - high) * dive.fallen(body.since);
                let tip = Vec3::new(body.at.x - 0.12, tip, across);
                (chest.with_y(0.75 + up * 0.6), tip)
            }
            Act::Gather { height } => (chest, Vec3::new(body.at.x - 0.2, height, body.at.y)),
            _ => (chest, chest + Vec3::new(-0.15, 0.1, 0.0)),
        }
    }

    fn keep(&mut self) {
        let body = *self.keeper();
        match body.act {
            Act::Dive(dive) => {
                let across = dive.from + dive.carried(body.since) * dive.gap.signum();
                let at = field::keep_in(Vec2::new(body.at.x, across), GIRTH);
                self.keeper_mut().velocity = (at - body.at) / STEP;
                self.keeper_mut().at = at;
                if body.since > dive.down() {
                    self.keeper_mut().velocity = Vec2::ZERO;
                    self.keeper_mut().start(Act::Rise(dive));
                }
            }
            Act::Gather { .. } if body.since > 0.4 => self.stand(),
            Act::Rise(_) if body.since > RISE => self.stand(),
            Act::Hold => self.hold(),
            Act::Throw | Act::Place | Act::Punt => {
                let Some((contact, over)) = body.act.gives() else {
                    return;
                };
                let holding = self.holder == Holder::Hands(self.guarded());
                if body.since > over {
                    self.keeper_mut().start(Act::Move);
                } else if body.since > contact && holding {
                    self.give(body.act);
                } else {
                    self.keeper_mut().velocity *= 0.8;
                    if holding {
                        let gap = self.bodies[self.thrown_to].at - body.at;
                        self.keeper_mut().face(gap, 14.0);
                    }
                }
            }
            Act::Gather { .. } | Act::Rise(_) => {
                self.keeper_mut().velocity *= 0.8;
            }
            _ => self.guard(),
        }
    }

    fn stand(&mut self) {
        let holding = self.holder == Holder::Hands(self.guarded());
        self.keeper_mut()
            .start(if holding { Act::Hold } else { Act::Move });
    }

    /// A fresh ball for the keeper.
    #[cfg(test)]
    fn hand_over(&mut self) {
        self.keeper_mut().start(Act::Hold);
        self.holder = Holder::Hands(self.guarded());
        self.ball = Ball::resting(self.keeper().at);
        self.ball.at = self.keeper_hands();
    }

    /// Waits for the others to move off, then finds one of them. The player's keeper waits a while
    /// longer, to be told.
    fn hold(&mut self) {
        let home = field::goal() - Vec2::X * 1.6;
        let gap = home - self.keeper().at;
        self.keeper_mut()
            .go(gap.clamp_length_max(1.0) * 1.6, 12.0, 0.0);
        let (mine, at, since) = (self.guarded(), self.keeper().at, self.keeper().since);
        self.thrown_to = self.outlet(mine, at);
        let gap = self.bodies[self.thrown_to].at - at;
        self.keeper_mut().face(gap, 6.0);
        if mine == HOME && (since < ASKED || self.wind.is_some()) {
            return;
        }
        if since < KEEPS || (gap.length() <= 5.0 && since <= KEEPS * 3.0) {
            return;
        }
        // Long when nobody is free nearby, and now and then for a change.
        let crowded = self.room(1 - mine, self.bodies[self.thrown_to].at) < 1.8;
        let how = self.roll();
        self.thrown = 0.0;
        let act = if crowded || how < 0.25 {
            self.thrown_to = self.furthest(mine);
            self.thrown = 0.5;
            Act::Punt
        } else if how < 0.6 {
            Act::Place
        } else {
            Act::Throw
        };
        self.keeper_mut().start(act);
    }

    /// Whoever of a side is furthest from the goal its keeper stands in.
    fn furthest(&self, side: usize) -> usize {
        let far = |who: usize| self.bodies[who].at.distance(self.keeper().at);
        outfield(side)
            .max_by(|&a, &b| far(a).total_cmp(&far(b)))
            .unwrap_or(self.thrown_to)
    }

    /// Rolled out underarm, passed from the ground, or kicked up the pitch.
    fn give(&mut self, how: Act) {
        let (mine, mate, power) = (self.guarded(), self.thrown_to, self.thrown);
        self.holder = Holder::Nobody;
        self.keeper_mut().rest = 1.2;
        self.touched = mine;
        self.ball.at.y = self.ball.at.y.max(RADIUS);
        if how == Act::Punt {
            self.facing(mine, |play| play.lob(keeper_of(mine), mate, power));
            return;
        }
        let to = self.lead_pass(self.ball.spot(), &self.bodies[mate], power);
        self.roll_to(to, power);
        self.send(mate);
        self.events.push(if how == Act::Place {
            Event::Pass
        } else {
            Event::Throw
        });
    }

    /// On their feet: covers the goal, watches for shots and comes for what is theirs.
    fn guard(&mut self) {
        let ball = self.ball.spot();
        let mine = self.phase == Phase::Play && self.keeper().rest == 0.0;
        if mine && self.holder == Holder::Nobody && self.answer() {
            return;
        }
        let far = ball.distance(field::goal());
        let loose = self.holder == Holder::Nobody && self.bound.is_none();
        let rushes = mine
            && !self.ball.is_in_goal()
            && match self.holder {
                // Someone coming this close gets closed down, unless a shot is coming: then the
                // keeper holds their ground until the ball is almost at their feet.
                Holder::Feet(who) if side(who) != self.attack => false,
                Holder::Feet(_) if self.aim.is_some() => self.keeper().at.distance(ball) < 1.0,
                Holder::Feet(_) => far < 4.4,
                _ => loose && far < 5.0 && self.first_to_it(),
            };
        if rushes {
            let gap = ball - self.keeper().at;
            self.keeper_mut()
                .go(gap.normalize_or_zero() * RUSH, 13.0, 8.0);
            let near = self.keeper().at.distance(ball) < 0.72;
            // At a dribbler's feet they need a moment to get a hand on it.
            if near && self.ball.at.y < 1.2 && self.kick.is_none() {
                self.claim();
            }
            return;
        }
        let anticipated = if matches!(self.holder, Holder::Feet(_)) && self.kick.is_none() {
            ball + (self.ball.velocity.xz() * 0.12).clamp_length_max(0.9)
        } else {
            ball
        };
        let spot = field::goal()
            + (anticipated - field::goal()).normalize_or(Vec2::NEG_X) * Self::advance(far);
        let spot = Vec2::new(spot.x.min(HALF.x - 0.45), spot.y.clamp(-MOUTH, MOUTH));
        let gap = spot - self.keeper().at;
        self.keeper_mut().go(
            gap.normalize_or_zero() * SHUFFLE.min(gap.length() * 6.0),
            13.0,
            0.0,
        );
        let gap = ball - self.keeper().at;
        self.keeper_mut().face(gap, 9.0);
    }

    /// Whether the keeper beats all who attack them to a loose ball.
    fn first_to_it(&self) -> bool {
        let time = |body: &Body, pace| self.meet(body, pace).1;
        let keeper = time(self.keeper(), RUSH);
        outfield(self.attack).all(|who| keeper < time(&self.bodies[who], SPRINT))
    }

    fn claim(&mut self) {
        let height = self.ball.at.y;
        self.settle();
        self.holder = Holder::Hands(self.guarded());
        self.keeper_mut().start(Act::Gather { height });
        self.events.push(Event::Save(true));
    }

    /// Reads a ball coming at the goal and goes to stop it. True once they have committed.
    fn answer(&mut self) -> bool {
        if self.ball.velocity.x < 3.0 || self.ball.at.x > self.keeper().at.x + 0.1 {
            self.seen[self.guarded()] = None;
            return false;
        }
        let Some((at, time)) = self.crossing() else {
            self.seen[self.guarded()] = None;
            return false;
        };
        let seen = self.seen[self.guarded()].get_or_insert(0.0);
        *seen += STEP;
        if *seen < self.read.delay {
            // Not yet read: they hold their ground.
            self.keeper_mut().go(Vec2::ZERO, 13.0, 0.0);
            return true;
        }
        // The nearer it is, the better they judge it.
        let gap = at.z + self.read.astray * (time * 2.5).min(1.0) - self.keeper().at.y;
        let grown = if self.has(self.guarded(), Power::Wall) {
            1.25
        } else {
            1.0
        };
        let limit = stretch(at.y) * self.read.effort * grown;
        // Up to a high one or down to a low one takes a while too.
        let climb = (at.y - 0.75).abs();
        let need = dive_time(gap.abs() - GLOVES, limit).max(dive_time(climb - GLOVES, climb));
        if gap.abs() < 0.34 {
            if time < 0.16 {
                self.keeper_mut().start(Act::Gather { height: at.y });
            } else {
                self.keeper_mut().go(
                    Vec2::new(0.0, (gap * 9.0).clamp(-SHUFFLE, SHUFFLE)),
                    16.0,
                    0.0,
                );
            }
        } else if time > need + 0.06 {
            // Time enough to step across first.
            self.keeper_mut()
                .go(Vec2::new(0.0, gap.signum() * SHUFFLE), 16.0, 0.0);
        } else {
            self.keeper_mut().heading = Vec2::NEG_X;
            let from = self.keeper().at.y;
            self.keeper_mut().start(Act::Dive(Dive {
                from,
                gap,
                height: at.y.clamp(0.22, 1.75),
                limit,
            }));
        }
        true
    }

    /// Where the ball will pass the keeper on its way to the goal, and when.
    fn crossing(&self) -> Option<(Vec3, f32)> {
        // How it will swim nobody can tell.
        let mut ball = self.ball;
        ball.wobble = 0.0;
        let line = self.keeper().at.x - 0.15;
        let mut pass = None;
        for tick in 1..=75 {
            let before = ball.at;
            ball.step(STEP);
            if pass.is_none() && ball.at.x >= line {
                let share = (line - before.x) / (ball.at.x - before.x).max(1.0e-4);
                let at = before.lerp(ball.at, share.clamp(0.0, 1.0));
                pass = Some((at, tick as f32 * STEP));
            }
            if ball.at.x >= HALF.x {
                // Only what would go in, or nearly, is worth diving for.
                let close = ball.at.z.abs() < MOUTH + 0.35 && ball.at.y < BAR + 0.3;
                return pass.filter(|_| close);
            }
        }
        None
    }

    /// Whether the ball met the keeper on its way from `before`.
    fn save(&mut self, before: Vec3) {
        if self.phase != Phase::Play || self.keeper().rest > 0.0 || self.ball.at.x > HALF.x {
            return;
        }
        let shape = self.shape();
        let gloves = self.gloves().1;
        let grown = self.has(self.guarded(), Power::Wall);
        let reach = GLOVES + RADIUS + if grown { 0.10 } else { 0.0 };
        // Fast enough to jump past them within a step, so the whole way is looked at.
        let (mut hit, mut least) = (self.ball.at, f32::MAX);
        for slice in 0..=6 {
            let at = before.lerp(self.ball.at, slice as f32 / 6.0);
            for (from, to) in shape {
                let gap = ball::nearest(from, to, at).distance(at);
                if gap < least {
                    (hit, least) = (at, gap);
                }
            }
        }
        if least > reach {
            return;
        }
        let speed = self.ball.velocity.length();
        let burns = self.shot.fire && self.is_shot();
        let clean = hit.distance(gloves) < reach || speed < HOLDS * 0.7;
        self.seen[self.guarded()] = None;
        self.bound = None;
        self.waiting = None;
        self.aim = None;
        self.touched = self.guarded();
        if speed < HOLDS && clean && !burns {
            self.holder = Holder::Hands(self.guarded());
            if !matches!(self.keeper().act, Act::Dive(_)) {
                self.keeper_mut().start(Act::Gather { height: hit.y });
            }
            self.events.push(Event::Save(true));
            return;
        }
        // Pushed away, wide of the goal where they can.
        let side = match self.keeper().act {
            Act::Dive(dive) => dive.gap.signum(),
            _ if hit.z.abs() > 0.3 => hit.z.signum(),
            _ => self.stray().signum(),
        };
        let safe_side =
            |sign: f32| self.room(self.attack, Vec2::new(HALF.x - 4.0, sign * (MOUTH + 2.0)));
        let side = if safe_side(-side) > safe_side(side) + 0.8 {
            -side
        } else {
            side
        };
        let (up, out) = (self.roll(), self.roll());
        self.ball.at = hit;
        self.ball.velocity = Vec3::new(
            -(1.6 + speed * (0.10 + 0.14 * out)),
            1.0 + 2.2 * up,
            side * (2.2 + speed * 0.16),
        );
        self.ball.spin *= 0.3;
        self.keeper_mut().rest = 0.5;
        self.events.push(Event::Save(false));
    }
}

/// How far to the side the best of dives gets the gloves. The higher the ball, the less far.
fn stretch(height: f32) -> f32 {
    let up = ((height - 0.7) / 1.45).clamp(0.0, 1.0);
    STRETCH * (0.5 + 0.5 * (1.0 - up * up).sqrt())
}

/// How long a dive that could reach `limit` takes to cover `gap`.
fn dive_time(gap: f32, limit: f32) -> f32 {
    let share = (gap / limit).clamp(0.0, 1.0);
    DIVE * (1.0 - (1.0 - share).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Someone on the ball at `from`, facing the goal, with the keeper set for them.
    fn facing_goal(seed: u32, from: Vec2) -> Play {
        let mut play = Play::new(seed, Level::Normal);
        let heading = (field::goal() - from).normalize();
        for who in outfield(AWAY) {
            // Too far off to get in the way.
            play.bodies[who].at = Vec2::new(-12.0, who as f32 - 6.5);
        }
        play.bodies[0] = Body::standing(from, heading);
        play.bodies[1] = Body::standing(Vec2::new(from.x - 6.0, -from.y), heading);
        play.due = f32::MAX;
        play.safe = 0.0;
        play.bodies[KEEPER].at = field::goal() - heading * 1.8;
        play.ball = Ball::resting(from + heading * 0.45);
        play
    }

    #[test]
    fn keeper_parries_toward_the_wing_without_attackers_and_cannot_save_twice() {
        let mut play = facing_goal(4, Vec2::new(5.0, 1.0));
        for who in outfield(HOME) {
            play.bodies[who].at = Vec2::new(HALF.x - 4.0, MOUTH + 2.0);
        }
        let at = play.gloves().1;
        play.ball = Ball::struck(at, Vec3::X * 22.0, Vec3::ZERO);
        play.shot.fire = true;
        play.seen[AWAY] = Some(0.2);
        play.save(at - Vec3::X * 0.2);
        assert!(play.events.contains(&Event::Save(false)));
        assert!(play.ball.velocity.z < 0.0);
        assert!(play.ball.velocity.x < 0.0);
        let ball = play.ball;
        play.events.clear();
        play.save(at);
        assert_eq!(play.ball, ball);
        assert!(play.events.is_empty());
    }
    #[test]
    fn shot_meter_reaches_gold_within_three_tenths_of_a_second() {
        let mut play = facing_goal(3, Vec2::new(4.0, 1.0));
        let input = Input {
            shoot: true,
            ..Input::default()
        };
        assert!(hold(&mut play, input, 0.30, |play| {
            play.aim
                .is_some_and(|aim| Timing::of(aim.fill()) == Timing::Gold)
        }));
        play.step(Input::default());
        assert!(hold(
            &mut play,
            Input::default(),
            0.3,
            happened(Event::Shot(Timing::Gold))
        ));
    }

    const KEEPER: usize = 9;

    /// Holds `input` until `done`, and says whether it ever was.
    fn hold(
        play: &mut Play,
        input: Input,
        seconds: f32,
        mut done: impl FnMut(&Play) -> bool,
    ) -> bool {
        for _ in 0..(seconds / STEP) as usize {
            play.step(input);
            if done(play) {
                return true;
            }
        }
        false
    }

    /// Presses what `input` presses for `held` seconds, lets go, and waits.
    fn press(
        play: &mut Play,
        input: Input,
        held: f32,
        seconds: f32,
        done: impl FnMut(&Play) -> bool,
    ) -> bool {
        for _ in 0..((held / STEP) as usize).max(1) {
            play.step(input);
        }
        let way = Input {
            way: input.way,
            ..Input::default()
        };
        hold(play, way, seconds, done)
    }

    /// Whether a keeper has just given the ball away, whichever way.
    fn given(play: &Play) -> bool {
        play.events
            .iter()
            .any(|event| matches!(event, Event::Throw | Event::Pass | Event::Lob))
    }

    fn happened(event: Event) -> impl Fn(&Play) -> bool {
        move |play| play.events.contains(&event)
    }

    /// Shoots once the bar is this full, steering the star `steer`.
    fn shoot(play: &mut Play, fill: f32, steer: f32) {
        let input = Input {
            way: Vec2::new(0.0, steer),
            shoot: true,
            ..Input::default()
        };
        let full = |play: &Play| play.aim.is_some_and(|aim| aim.fill() >= fill - STEP / FILL);
        assert!(hold(play, input, 2.0, full), "the bar never filled");
        play.step(Input::default());
    }

    #[test]
    fn a_shot_is_judged_by_how_full_the_bar_was() {
        for (fill, timing) in [
            (0.0, Timing::Early),
            (GOOD.0 - 0.01, Timing::Early),
            (GOOD.0, Timing::Good),
            (GOLD.0, Timing::Gold),
            (GOLD.1, Timing::Gold),
            (GOOD.1, Timing::Good),
            (GOOD.1 + 0.01, Timing::Late),
        ] {
            assert_eq!(Timing::of(fill), timing, "{fill}");
        }
    }

    #[test]
    fn pass_previews_match_the_kick_and_keep_the_receiver_after_release() {
        for kind in [Given::Pass, Given::Through, Given::Lob] {
            for power in [0.0, 1.0] {
                let mut play = facing_goal(7, Vec2::new(-2.0, 0.0));
                assert!(play.pass_preview().is_none());
                play.bodies[1] = Body::standing(Vec2::new(4.0, -2.0), Vec2::X);
                play.bodies[1].velocity = Vec2::X * 3.0;
                play.was.way = Vec2::new(1.0, -0.4);
                play.wind = Some(Wind {
                    kind,
                    held: TAP + WINDS * power,
                });
                let (mate, to) = play.pass_preview().unwrap();
                assert_eq!(play.mate(), mate);
                assert!(to.is_finite() && to.x.abs() < HALF.x && to.y.abs() < HALF.y);
                let what = match kind {
                    Given::Pass => What::Pass(mate),
                    Given::Through => What::Through(mate),
                    Given::Lob => What::Lob(mate),
                };
                let from = play.ball.at;
                let expected_lob = play.lob_target(0, mate, power);
                play.wind = None;
                play.kick_to(0, what, power);
                play.was.way = -Vec2::X;
                assert_eq!(play.pass_preview(), Some((mate, to)));
                play.bodies[0].since = SHOT_CONTACT;
                play.strike();
                assert_eq!(play.bound, Some(mate));
                if kind == Given::Lob {
                    let velocity = ball::lofted(from, Vec3::new(to.x, 0.8, to.y), expected_lob.1);
                    assert!(play.ball.velocity.distance(velocity) < 0.001);
                } else {
                    let way = (to - from.xz()).normalize();
                    assert!(play.ball.velocity.xz().normalize().dot(way) > 0.999);
                }
                assert!(play.pass_preview().is_none());
            }
        }
    }

    #[test]
    fn a_receiver_takes_the_first_touch_in_the_players_direction() {
        let mut play = facing_goal(7, Vec2::new(2.0, 1.0));
        play.lead = 1;
        play.bound = Some(1);
        play.holder = Holder::Nobody;
        play.bodies[1] = Body::standing(Vec2::ZERO, Vec2::X);
        play.ball = Ball::struck(Vec3::new(0.25, RADIUS, 0.0), Vec3::NEG_X * 6.0, Vec3::ZERO);
        let before = play.ball.at;
        play.step(Input {
            way: Vec2::Y,
            ..Input::default()
        });
        assert_eq!(play.holder, Holder::Feet(1));
        assert!(play.bodies[1].heading.dot(Vec2::Y) > 0.99);
        assert!(
            play.ball.at.distance(before) < 0.3,
            "the first touch must not teleport the ball"
        );
    }

    #[test]
    fn a_pass_finds_the_teammate_and_hands_them_over() {
        let mut play = facing_goal(3, Vec2::new(-5.0, 1.6));
        let run = Input {
            way: Vec2::X,
            ..Input::default()
        };
        assert!(!hold(&mut play, run, 0.8, |play| !play.events.is_empty()));
        let pass = Input { pass: true, ..run };
        assert!(press(&mut play, pass, STEP, 0.2, happened(Event::Pass)));
        let mate = play.lead;
        assert!(mate != 0 && play.holder == Holder::Nobody);
        assert!(hold(&mut play, run, 2.0, happened(Event::Control)));
        assert_eq!((play.lead, play.holder), (mate, Holder::Feet(mate)));
    }

    #[test]
    fn a_pass_held_goes_faster_and_further_and_is_still_brought_down() {
        let sent = |held: f32, lob: bool| {
            let mut play = facing_goal(3, Vec2::new(-9.0, 0.0));
            play.bodies[1].at = Vec2::new(-4.0, 0.6);
            play.bodies[2].at = Vec2::new(5.0, -0.6);
            play.bodies[3].at = Vec2::new(-12.0, 6.0);
            let input = Input {
                way: Vec2::X,
                pass: !lob,
                lob,
                ..Input::default()
            };
            let event = if lob { Event::Lob } else { Event::Pass };
            assert!(press(&mut play, input, held, 0.3, happened(event)));
            let (speed, mate) = (play.ball.velocity.length(), play.lead);
            let got = hold(&mut play, input_of(Vec2::ZERO), 4.0, |play| {
                play.holder == Holder::Feet(mate)
            });
            assert!(got, "{held} {lob} never reached {mate}");
            (speed, mate)
        };
        for lob in [false, true] {
            let (soft, near) = sent(STEP, lob);
            let (hard, far) = sent(TAP + WINDS, lob);
            assert_eq!((near, far), (1, 2));
            assert!(hard > soft + 2.0, "{soft} {hard}");
        }
    }

    fn input_of(way: Vec2) -> Input {
        Input {
            way,
            ..Input::default()
        }
    }

    #[test]
    fn the_players_keeper_does_as_they_are_told() {
        let keeper = keeper_of(HOME);
        let none = Input::default();
        for (input, act, event) in [
            (Input { pass: true, ..none }, Act::Place, Event::Pass),
            (
                Input {
                    through: true,
                    ..none
                },
                Act::Throw,
                Event::Throw,
            ),
            (Input { lob: true, ..none }, Act::Punt, Event::Lob),
            (
                Input {
                    shoot: true,
                    ..none
                },
                Act::Punt,
                Event::Lob,
            ),
        ] {
            let mut play = Play::new(5, Level::Normal);
            play.settle();
            play.facing(AWAY, Play::hand_over);
            assert_eq!(play.holder, Holder::Hands(HOME));
            // Time to say so, and for the others to move up.
            assert!(!hold(&mut play, none, 2.0, given));
            let from = play.bodies[keeper].at;
            let told = Input {
                way: Vec2::X,
                ..input
            };
            assert!(press(&mut play, told, TAP + WINDS, 0.8, happened(event)));
            assert_eq!(play.bodies[keeper].act, act);
            assert_eq!(play.holder, Holder::Nobody);
            if act == Act::Punt {
                let mut high = 0.0_f32;
                hold(&mut play, none, 3.0, |play| {
                    high = high.max(play.ball.at.y);
                    high > 1.0 && play.ball.at.y < 0.4
                });
                let far = play.ball.spot().distance(from);
                assert!(high > 2.5 && far > 14.0, "{high} up and {far} away");
            }
        }
    }

    #[test]
    fn a_keeper_left_alone_gives_the_ball_away_in_every_way() {
        for side in [HOME, AWAY] {
            let mut seen = [false; 3];
            for seed in 1..=30 {
                let mut play = Play::new(seed, Level::Normal);
                play.settle();
                play.facing(1 - side, Play::hand_over);
                assert!(hold(&mut play, Input::default(), ASKED + 3.0, given));
                match play.bodies[keeper_of(side)].act {
                    Act::Throw => seen[0] = true,
                    Act::Place => seen[1] = true,
                    Act::Punt => seen[2] = true,
                    _ => {}
                }
            }
            assert_eq!(seen, [true; 3], "{side}");
        }
    }

    #[test]
    fn a_short_hold_and_a_longer_one_both_hit_gold() {
        for seconds in [FILL * 0.62, FILL * 0.85] {
            let mut play = facing_goal(5, Vec2::new(6.0, 1.0));
            let shot = Input {
                shoot: true,
                ..Input::default()
            };
            for _ in 0..(seconds / STEP).round() as usize {
                play.step(shot);
            }
            assert!(hold(
                &mut play,
                Input::default(),
                0.3,
                happened(Event::Shot(Timing::Gold))
            ));
        }
    }

    #[test]
    fn good_unsteered_finishes_are_viable_from_nine_metres() {
        for level in [Level::Easy, Level::Normal] {
            let mut goals = 0;
            for seed in 1..=40 {
                let mut play = facing_goal(seed * 7919, Vec2::new(5.0, 1.5));
                play.level = level;
                shoot(&mut play, 0.36, 0.0);
                goals += u32::from(hold(
                    &mut play,
                    Input::default(),
                    1.5,
                    happened(Event::Goal(HOME)),
                ));
            }
            assert!(goals >= 18, "{level:?}: {goals} of 40 good finishes");
        }
    }

    #[test]
    fn gold_into_the_corner_beats_the_keeper() {
        for seed in 1..=40 {
            for steer in [-1.0, 1.0] {
                let mut play = facing_goal(seed, Vec2::new(5.5, 1.0));
                shoot(&mut play, 0.75, steer);
                let none = Input::default();
                assert!(
                    hold(&mut play, none, 1.5, happened(Event::Goal(HOME))),
                    "{seed}"
                );
                assert_eq!((play.goals, play.shots), ([1, 0], 1));
            }
        }
    }

    /// Close in there is no spot from which a shot struck perfectly is hopeless, wherever the
    /// keeper has got to.
    #[test]
    fn perfect_shots_from_close_in_are_goals_from_either_side() {
        for (x, y) in [(6.0, 0.5), (7.0, 3.0), (9.0, 3.0), (5.0, 5.0), (7.0, 6.0)] {
            for side in [-1.0, 1.0] {
                let from = Vec2::new(x, y * side);
                for caught in [false, true] {
                    let mut goals = 0;
                    for seed in 1..=20 {
                        let mut play = facing_goal(seed * 7919, from);
                        if caught {
                            // The ball has just come across to the shooter.
                            play.bodies[KEEPER].at.y = -play.bodies[KEEPER].at.y;
                        }
                        shoot(&mut play, 0.75, 0.0);
                        let none = Input::default();
                        goals += u32::from(hold(&mut play, none, 1.5, happened(Event::Goal(HOME))));
                    }
                    assert!(goals >= 16, "{goals} of 20 from {from}, {caught}");
                }
            }
        }
    }

    /// Every game may begin alike, but not every shot in it.
    #[test]
    fn the_same_shot_a_moment_later_meets_another_keeper() {
        let goals = (0..60)
            .filter(|&wait| {
                let mut play = facing_goal(1, Vec2::new(1.0, 0.5));
                let none = Input::default();
                hold(&mut play, none, 1.0 + wait as f32 * STEP, |_| false);
                shoot(&mut play, 0.75, 0.0);
                hold(&mut play, none, 1.5, happened(Event::Goal(HOME)))
            })
            .count();
        assert!((10..=50).contains(&goals), "{goals} of 60");
    }

    #[test]
    fn the_star_starts_in_the_corner_with_more_room() {
        let star = |from: Vec2, keeper: Option<Vec2>| {
            let mut play = facing_goal(2, from);
            play.bodies[KEEPER].at = keeper.unwrap_or(play.bodies[KEEPER].at);
            play.step(Input {
                shoot: true,
                ..Input::default()
            });
            play.aim.unwrap().star
        };
        // With little in it, across the keeper.
        assert!(star(Vec2::new(2.0, 1.5), None) < -1.0);
        assert!(star(Vec2::new(2.0, -1.5), None) > 1.0);
        // From the side and close in, the near corner is the open one.
        assert!(star(Vec2::new(9.0, 3.0), None) > 1.0);
        assert!(star(Vec2::new(9.0, -3.0), None) < -1.0);
        // Nor is it where the keeper still is.
        let left_behind = Vec2::new(HALF.x - 1.0, -MOUTH);
        assert!(star(Vec2::new(6.0, 1.0), Some(left_behind)) > 1.0);
    }

    #[test]
    fn a_perfect_shot_bends_round_the_keeper() {
        for steer in [-1.0, 1.0] {
            let mut play = facing_goal(9, Vec2::new(2.0, 0.0));
            shoot(&mut play, 0.75, steer);
            let none = Input::default();
            assert!(hold(
                &mut play,
                none,
                0.5,
                happened(Event::Shot(Timing::Gold))
            ));
            let (from, way) = (play.ball.spot(), play.ball.velocity.xz());
            let mut ball = play.ball;
            while ball.at.x < HALF.x {
                ball.step(STEP);
            }
            let straight = from + way * ((HALF.x - from.x) / way.x);
            let bent = (straight.y - ball.at.z) * steer;
            assert!((0.2..1.0).contains(&bent), "{bent}");
        }
    }

    /// Near or far, high or low, the hands of a keeper drawn diving are where the rules have them.
    #[test]
    fn a_dive_is_drawn_with_the_gloves_where_the_ball_is_stopped() {
        for (gap, height) in [(0.4, 0.3), (0.6, 1.6), (1.1, 0.9), (1.5, 0.3), (-1.4, 1.2)] {
            let mut play = Play::new(1, Level::Normal);
            let from = play.bodies[KEEPER].at.y;
            let dive = Dive {
                from,
                gap,
                height,
                limit: STRETCH,
            };
            play.bodies[KEEPER].start(Act::Dive(dive));
            let mut last = 0.0;
            while let Act::Dive(dive) = play.bodies[KEEPER].act {
                let since = play.bodies[KEEPER].since;
                let drawn = play.bodies[KEEPER].at.y + SPAN * Dive::stretched(since) * gap.signum();
                let gloves = play.gloves().1;
                assert!((drawn - gloves.z).abs() < 0.13, "{gap} {since}");
                let lift = dive.lift(since);
                assert!((RAISED.0..=RAISED.1).contains(&lift) && dive.pose(since) >= last);
                last = dive.pose(since);
                play.bodies[KEEPER].since += STEP;
                play.keep();
            }
            assert!((last - DOWN).abs() < 0.03, "{last}");
            assert!((play.bodies[KEEPER].at.y - from).abs() < 1.0);
        }
    }

    #[test]
    fn a_scuffed_shot_is_held_and_thrown_back() {
        let mut play = facing_goal(5, Vec2::new(2.0, 0.0));
        shoot(&mut play, 0.2, 0.0);
        let none = Input::default();
        assert!(hold(&mut play, none, 2.5, happened(Event::Save(true))));
        assert_eq!(play.holder, Holder::Hands(AWAY));
        assert!(hold(&mut play, none, 4.0, given));
        assert!(hold(&mut play, none, 4.0, happened(Event::Control)));
        assert!(matches!(play.holder, Holder::Feet(who) if side(who) == AWAY));
        assert_eq!(play.goals, [0, 0]);
    }

    #[test]
    fn a_goal_counts_once_and_play_starts_again() {
        let mut play = facing_goal(8, Vec2::new(6.0, 1.0));
        shoot(&mut play, 0.75, -1.0);
        let none = Input::default();
        assert!(hold(&mut play, none, 1.5, happened(Event::Goal(HOME))));
        let again = |play: &Play| play.phase == Phase::Play;
        assert!(hold(&mut play, none, CHEERS + 0.5, again));
        // Whoever let it in starts.
        assert_eq!((play.goals, play.holder), ([1, 0], Holder::Feet(FIVE)));
        assert!(play.ball.at.x > 0.0);
    }

    #[test]
    fn a_shot_held_too_long_comes_back_off_the_wire() {
        let mut over = 0;
        for seed in 1..=20 {
            let mut play = facing_goal(seed, Vec2::new(3.0, 0.0));
            let shoot = Input {
                shoot: true,
                ..Input::default()
            };
            let late = happened(Event::Shot(Timing::Late));
            assert!(hold(&mut play, shoot, 2.0, late));
            if hold(&mut play, Input::default(), 1.5, happened(Event::Fence)) {
                over += 1;
                // It is anybody's, and play goes on.
                assert_eq!((play.phase, play.goals), (Phase::Play, [0, 0]));
                let taken = |play: &Play| play.holder != Holder::Nobody;
                assert!(hold(&mut play, Input::default(), 6.0, taken));
            }
        }
        assert!(over > 10, "{over} of 20 went over");
    }

    #[test]
    fn a_shot_let_go_before_the_pass_arrives_is_struck_first_time() {
        let mut play = facing_goal(4, Vec2::new(5.0, 4.0));
        play.bodies[1].at = Vec2::new(8.0, -3.5);
        let pass = Input {
            pass: true,
            ..Input::default()
        };
        assert!(press(&mut play, pass, STEP, 0.3, happened(Event::Pass)));
        let shoot = Input {
            shoot: true,
            ..Input::default()
        };
        hold(&mut play, shoot, 0.45, |_| false);
        assert!(play.aim.is_some() && play.holder == Holder::Nobody);
        play.step(Input::default());
        assert!(play.aim.is_none() && play.waiting.is_some());
        let mut touch = None;
        for tick in 0..120 {
            play.step(Input::default());
            if play.events.contains(&Event::Control) {
                touch = Some(tick);
            }
            if play
                .events
                .iter()
                .any(|event| matches!(event, Event::Shot(_)))
            {
                assert!(
                    touch.is_some_and(|touch| tick - touch <= 4),
                    "{touch:?} {tick}"
                );
                return;
            }
        }
        panic!("it was never struck");
    }

    #[test]
    fn the_star_keeps_between_the_posts() {
        for steer in [-1.0, 1.0] {
            let mut play = facing_goal(6, Vec2::new(3.0, 0.5));
            let input = Input {
                way: Vec2::new(0.0, steer),
                shoot: true,
                ..Input::default()
            };
            hold(&mut play, input, FILL * 1.2, |_| false);
            let at = star(play.aim.unwrap().star);
            assert!((at.z - steer * (MOUTH - STAR_EDGE)).abs() < 0.01, "{at}");
            assert!((1.4..BAR - 0.2).contains(&at.y), "{at}");
        }
        assert!(star(0.0).y < 0.8);
    }

    /// Whatever is pressed, nobody leaves the pitch and the ball is always in play again soon.
    #[test]
    fn mashing_the_keys_never_stops_play() {
        for seed in 1..=12 {
            let mut play = Play::new(seed, Level::Normal);
            let mut dice = Play::new(seed * 77, Level::Normal);
            (play.first_to, play.clock) = (u32::MAX, 180.0);
            let (mut input, mut lying) = (Input::default(), 0.0);
            for _ in 0..(90.0 / STEP) as usize {
                if dice.roll() < 0.08 {
                    let way = Vec2::new(dice.roll(), dice.roll()) * 3.0;
                    input.way = way.floor() - Vec2::ONE;
                }
                input.pass ^= dice.roll() < 0.05;
                input.shoot ^= dice.roll() < 0.05;
                input.through ^= dice.roll() < 0.05;
                let before = play.ball.at;
                play.step(input);
                let idle = play.holder == Holder::Nobody && play.ball.at == before;
                lying = if idle { lying + STEP } else { 0.0 };
                assert!(lying < 12.0, "seed {seed}: {:?}", play.ball);
                assert!(play.ball.at.length() < 80.0, "{:?}", play.ball);
                for body in &play.bodies {
                    assert!((body.heading.length() - 1.0).abs() < 0.001, "{body:?}");
                    let kept = field::keep_in(body.at, GIRTH);
                    assert!(kept.distance(body.at) < 0.001, "{body:?}");
                }
            }
            assert!(play.shots > 0);
        }
    }

    #[test]
    fn the_pitch_turned_round_and_back_is_the_same() {
        let mut play = Play::new(3, Level::Hard);
        for step in 0..600 {
            play.step(Input::default());
            if step % 50 == 0 {
                let before = play.clone();
                play.facing(AWAY, |play| assert_eq!(play.attack, AWAY));
                assert_eq!(play, before);
            }
        }
    }

    /// Lobs the ball to a teammate in front of goal, who has a trick in mind or not.
    fn cross(seed: u32, trick: bool) -> Play {
        let mut play = facing_goal(seed, Vec2::new(4.0, -5.5));
        play.bodies[1].at = Vec2::new(9.0, 2.0);
        play.bodies[2].at = Vec2::new(-6.0, 5.0);
        play.bodies[3].at = Vec2::new(-8.0, 0.0);
        let lob = Input {
            way: Vec2::new(0.6, 1.0),
            lob: true,
            ..Input::default()
        };
        assert!(press(&mut play, lob, STEP, 0.3, happened(Event::Lob)));
        assert_eq!(play.lead, 1);
        assert!(!hold(&mut play, Input::default(), 0.15, |_| false));
        let shoot = Input {
            shoot: true,
            trick,
            ..Input::default()
        };
        hold(&mut play, shoot, FILL * 0.75, |play| play.aim.is_none());
        play
    }

    #[test]
    fn a_high_ball_is_met_in_the_air() {
        for (trick, style) in [(true, Style::Bicycle), (false, Style::Header)] {
            let mut goals = 0;
            for seed in 1..=20 {
                let mut play = cross(seed * 31, trick);
                let shot = |play: &Play| {
                    let event = |event: &Event| matches!(event, Event::Shot(_));
                    play.events.iter().any(event)
                };
                assert!(hold(&mut play, Input::default(), 1.5, shot), "{seed}");
                assert_eq!(play.shot.style, style);
                // The foot or the head is drawn where the ball is.
                let (high, ahead) = style.meets();
                let body = play.bodies[1];
                let toward = (field::goal() - body.at).normalize();
                let met = body.at + toward * ahead;
                assert!(met.distance(play.ball.spot()) < 0.47, "{seed}: {met}");
                assert!((play.ball.at.y - high).abs() < 0.35, "{}", play.ball.at.y);
                let back = body.heading.dot(toward) < -0.5;
                assert_eq!(back, trick, "{seed}: {}", body.heading);
                let goal = happened(Event::Goal(HOME));
                goals += u32::from(hold(&mut play, Input::default(), 1.5, goal));
            }
            assert!(goals >= 8, "{goals} of 20 by {style:?}");
        }
    }

    #[test]
    fn a_trick_shot_from_the_ground_flies_without_spin() {
        let mut play = facing_goal(3, Vec2::new(4.0, 1.0));
        let input = Input {
            shoot: true,
            trick: true,
            ..Input::default()
        };
        // Pressed together with the shot it is the shot that counts.
        let full = |play: &Play| play.aim.is_some_and(|aim| aim.fill() >= 0.75);
        hold(
            &mut play,
            Input {
                trick: false,
                ..input
            },
            0.05,
            |_| false,
        );
        assert!(hold(&mut play, input, 1.0, full));
        let shot = happened(Event::Shot(Timing::Gold));
        assert!(hold(&mut play, Input::default(), 0.3, shot));
        assert_eq!(play.shot.style, Style::Knuckle);
        assert!(play.ball.wobble > 0.0 && play.ball.spin == Vec3::ZERO);
    }

    #[test]
    fn a_curved_shot_goes_round_somebody_and_still_ends_in_the_goal() {
        let (mut goals, mut out) = (0, 0.0_f32);
        for seed in 1..=40 {
            let mut play = facing_goal(seed * 17, Vec2::new(4.0, 0.0));
            let input = Input {
                shoot: true,
                ..Input::default()
            };
            hold(&mut play, input, 0.05, |_| false);
            let curve = Input { lob: true, ..input };
            let full = |play: &Play| play.aim.is_some_and(|aim| aim.fill() >= 0.75);
            assert!(hold(&mut play, curve, 1.0, full), "it must not lob");
            let shot = happened(Event::Shot(Timing::Gold));
            assert!(hold(&mut play, Input::default(), 0.3, shot));
            assert_eq!(play.shot.style, Style::Curve);
            let mut path = vec![play.ball.spot()];
            let goal = hold(&mut play, Input::default(), 1.2, |play| {
                path.push(play.ball.spot());
                play.events.contains(&Event::Goal(HOME))
            });
            if goal {
                let (from, to) = (path[0], path[path.len() - 1]);
                let along = (to - from).normalize();
                let bend = |at: &Vec2| along.perp_dot(*at - from).abs();
                out = out.max(path.iter().map(bend).fold(0.0, f32::max));
            }
            goals += u32::from(goal);
        }
        assert!(out > 0.6, "it only bent {out} m");
        assert!(goals >= 20, "{goals} of 40");
    }

    #[test]
    fn the_way_they_push_picks_the_trick() {
        for (way, trick, kind) in [
            (Vec2::X, Trick::Scissors, Act::Scissors),
            (Vec2::NEG_X, Trick::Cut, Act::Cut(Vec2::NEG_X)),
            (Vec2::ZERO, Trick::Spin, Act::Spin),
            (
                Vec2::Y,
                Trick::Feint,
                Act::Feint {
                    to: Vec2::Y,
                    right: true,
                },
            ),
        ] {
            let mut play = facing_goal(4, Vec2::new(-4.0, 0.0));
            let mut run = Input {
                way: Vec2::X,
                ..Input::default()
            };
            hold(&mut play, run, 0.6, |_| false);
            // A moment after the stick has turned, as thumbs are.
            run.way = way;
            hold(&mut play, run, 0.1, |_| false);
            run.trick = true;
            play.step(run);
            assert!(play.events.contains(&Event::Trick(trick)), "{way}");
            assert_eq!(play.bodies[0].act, kind);
            run.trick = false;
            hold(&mut play, run, 0.6, |_| false);
            assert_eq!(play.holder, Holder::Feet(0), "{trick:?}");
            if way != Vec2::ZERO {
                assert!(play.bodies[0].velocity.dot(way) > 3.0, "{trick:?}");
            }
        }
    }

    #[test]
    fn a_defender_falls_for_a_trick_more_often_than_not() {
        for way in [Vec2::X, Vec2::Y, Vec2::NEG_X] {
            let mut fell = 0;
            for seed in 1..=40 {
                let mut play = facing_goal(seed * 13, Vec2::new(-4.0, 0.0));
                let mut run = Input {
                    way: Vec2::X,
                    ..Input::default()
                };
                hold(&mut play, run, 0.4, |_| false);
                let at = play.bodies[0].at + Vec2::new(1.7, 0.1);
                play.bodies[5] = Body::standing(at, Vec2::NEG_X);
                (run.way, run.trick) = (way, true);
                play.step(run);
                fell += u32::from(play.events.contains(&Event::Beaten(HOME)));
                let fooled = matches!(play.bodies[5].act, Act::Fooled(_));
                assert_eq!(fooled, play.events.contains(&Event::Beaten(HOME)));
            }
            assert!((24..40).contains(&fell), "{fell} of 40 by {way}");
        }
    }

    #[test]
    fn a_lob_and_a_shot_make_a_header_from_all_over_the_box() {
        let (mut headed, mut goals) = (0, 0);
        for seed in 1..=30_u32 {
            let mut play = facing_goal(seed * 7, Vec2::new(3.0, -5.0));
            let across = (seed % 7) as f32 * 0.9 - 2.4;
            play.bodies[1].at = Vec2::new(6.0 + (seed % 4) as f32, across);
            play.bodies[2].at = Vec2::new(-6.0, 5.0);
            play.bodies[3].at = Vec2::new(-8.0, 0.0);
            let lob = Input {
                way: Vec2::new(0.6, 1.0),
                lob: true,
                ..Input::default()
            };
            assert!(press(&mut play, lob, STEP, 0.3, happened(Event::Lob)));
            hold(&mut play, Input::default(), 0.15, |_| false);
            let shoot = Input {
                shoot: true,
                ..Input::default()
            };
            hold(&mut play, shoot, FILL * 0.75, |play| play.aim.is_none());
            let goal = hold(
                &mut play,
                Input::default(),
                2.5,
                happened(Event::Goal(HOME)),
            );
            headed += u32::from(play.shot.style == Style::Header);
            goals += u32::from(goal);
        }
        assert!(headed >= 27, "{headed} of 30 were headed");
        assert!(goals >= 12, "{goals} of 30 went in");
    }

    #[test]
    fn nobody_takes_the_ball_off_someone_turning() {
        let beside = |spin: bool, seed: u32| {
            let mut play = facing_goal(seed, Vec2::new(0.0, 0.0));
            play.bodies[5] = Body::standing(Vec2::new(0.9, 0.0), Vec2::NEG_X);
            let run = Input {
                way: Vec2::X,
                trick: spin,
                ..Input::default()
            };
            hold(&mut play, run, SPIN_TIME, happened(Event::Steal(AWAY)))
        };
        assert!((1..=40).all(|seed| !beside(true, seed)));
        assert!((1..=40).any(|seed| beside(false, seed)));
    }

    #[test]
    fn sliding_body_first_gives_advantage_without_cancelling_the_victims_pass() {
        for who in [0, 5] {
            let mut play = facing_goal(4, Vec2::new(-8.0, -5.0));
            let holder = if who == 0 { 5 } else { 0 };
            let turn = if who == 0 { 1.0 } else { -1.0 };
            play.holder = Holder::Feet(holder);
            play.bodies[holder] = Body::standing(Vec2::X * 0.9 * turn, Vec2::X * turn);
            play.bodies[who] = Body::standing(Vec2::ZERO, Vec2::X * turn);
            play.bodies[who].start(Act::Slide);
            play.bodies[who].since = 0.1;
            play.ball = Ball::resting(Vec2::X * 1.3 * turn);
            let mate = if holder == 0 { 1 } else { 6 };
            play.kick = Some(Kick {
                who: holder,
                what: What::Pass(mate),
                power: 0.5,
            });
            play.tackle();
            assert!(play.events.contains(&Event::Foul(who)));
            assert_eq!(play.holder, Holder::Feet(holder));
            assert_eq!(play.bodies[holder].act, Act::Move);
            assert_eq!(play.kick.unwrap().who, holder);
            assert!(play.safe >= ADVANTAGE);
            assert!(play.bodies[who].rest > SLIDE_TIME - 0.1);
            play.events.clear();
            play.tackle();
            assert!(play.events.is_empty(), "one whistle per foul");
        }
    }

    #[test]
    fn sliding_miss_is_reported_once_and_cannot_touch_a_high_ball() {
        let mut play = facing_goal(4, Vec2::ZERO);
        play.holder = Holder::Nobody;
        play.bodies[0].start(Act::Slide);
        play.bodies[0].heading = Vec2::X;
        play.bodies[0].since = 0.1;
        play.ball = Ball::struck(Vec3::new(0.7, KNEE + 0.1, 0.0), Vec3::ZERO, Vec3::ZERO);
        play.tackle();
        assert!(play.events.is_empty());
        play.bodies[0].since = SLIDES + STEP * 0.25;
        play.move_one(0, Input::default());
        assert_eq!(play.events, vec![Event::SlideMiss(0)]);
        play.events.clear();
        play.move_one(0, Input::default());
        assert!(play.events.is_empty());
        assert!(!play.bodies[0].is_free());
        play.bodies[0].since = SLIDE_TIME;
        play.bodies[0].rest = 0.0;
        play.move_one(0, Input::default());
        assert!(play.bodies[0].is_free());
    }

    #[test]
    fn sliding_can_clear_a_loose_ball() {
        let mut play = facing_goal(4, Vec2::ZERO);
        play.holder = Holder::Nobody;
        play.bodies[0].start(Act::Slide);
        play.bodies[0].heading = Vec2::X;
        play.bodies[0].since = 0.1;
        play.ball = Ball::resting(Vec2::new(0.7, 0.0));
        play.tackle();
        assert!(play.events.contains(&Event::SlideHit));
        assert!(play.ball.velocity.x > 4.0);
    }

    #[test]
    fn sliding_ball_first_leaves_the_carrier_on_their_feet() {
        let mut play = facing_goal(4, Vec2::ZERO);
        play.holder = Holder::Feet(5);
        play.bodies[5] = Body::standing(Vec2::new(1.2, 0.0), Vec2::NEG_X);
        play.bodies[0].start(Act::Slide);
        play.bodies[0].heading = Vec2::X;
        play.bodies[0].since = 0.1;
        play.ball = Ball::resting(Vec2::new(0.7, 0.0));
        play.tackle();
        assert!(play.events.contains(&Event::SlideHit));
        assert_eq!(play.bodies[5].act, Act::Move);
        assert_eq!(play.holder, Holder::Nobody);
    }

    #[test]
    fn sliding_cannot_restart_during_recovery() {
        let mut play = facing_goal(4, Vec2::ZERO);
        play.bodies[0].rest = 0.2;
        play.slide(0);
        assert_eq!(play.bodies[0].act, Act::Move);
        assert!(
            !play
                .events
                .iter()
                .any(|event| matches!(event, Event::Slide(_)))
        );
    }

    #[test]
    fn a_slide_knocks_the_ball_free_without_tripping_the_carrier() {
        let mut won = 0;
        for seed in 1..=20 {
            let mut play = facing_goal(seed, Vec2::new(-6.0, 0.0));
            play.bodies[5] = Body::standing(Vec2::new(-3.6, 0.0), Vec2::NEG_X);
            play.holder = Holder::Feet(5);
            play.ball = Ball::resting(Vec2::new(-4.0, 0.0));
            let slide = Input {
                through: true,
                ..Input::default()
            };
            if hold(&mut play, slide, 0.5, happened(Event::Steal(HOME))) {
                won += 1;
                assert_ne!(play.bodies[5].act, Act::Tumble);
                assert!(
                    play.events.contains(&Event::SlideHit)
                        || play.holder == Holder::Feet(play.lead)
                );
            }
        }
        assert!(won >= 16, "{won} of 20");
    }

    #[test]
    fn a_power_run_over_works_for_that_side_until_it_runs_out() {
        for power in Power::ALL {
            let mut play = facing_goal(2, Vec2::new(-4.0, 0.0));
            play.pads.push(Pad {
                at: play.bodies[0].at + Vec2::X * 0.5,
                power,
                age: 0.0,
            });
            play.step(Input::default());
            assert!(play.events.contains(&Event::Power(HOME, power)));
            assert!(play.has(HOME, power) && !play.has(AWAY, power));
            assert!(play.pads.is_empty());
            let (ours, theirs) = (play.haste(HOME), play.haste(AWAY));
            assert_eq!(ours > 1.0, power == Power::Boots);
            assert_eq!(theirs < 1.0, power == Power::Frost);
            for _ in 0..(power.lasts() / STEP) as usize + 2 {
                play.power_up();
            }
            assert!(!play.has(HOME, power));
        }
    }

    #[test]
    fn a_burning_shot_is_faster_and_burns_once() {
        let mut play = facing_goal(6, Vec2::new(3.0, 0.5));
        play.powers[HOME][Power::Fire as usize] = 9.0;
        shoot(&mut play, 0.75, 1.0);
        let shot = happened(Event::Shot(Timing::Gold));
        assert!(hold(&mut play, Input::default(), 0.3, shot));
        assert!(play.shot.fire && !play.has(HOME, Power::Fire));
        assert!(play.ball.velocity.length() > 26.0);
    }

    /// Someone who plays fairly well: runs at the goal, passes when crowded, and lets go of a shot
    /// near enough to gold.
    fn plays(play: &Play, dice: &mut Play) -> Input {
        let at = play.bodies[play.lead].at;
        let mut input = Input::default();
        if let Some(aim) = play.aim {
            input.shoot = aim.fill() < 0.55 + 0.4 * dice.roll().max(dice.roll());
        } else if play.holder == Holder::Feet(play.lead) {
            let gap = field::goal() - at;
            input.way = play.dribble(play.lead);
            input.shoot = gap.length() < 8.5 && dice.roll() < 0.08;
            let near = |who: usize| play.bodies[who].at.distance(at) < 1.8;
            input.pass = outfield(AWAY).any(near) && dice.roll() < 0.04;
        }
        input
    }

    /// The goals for and against over some whole matches, played like that or not at all.
    fn matches(level: Level, played: bool, gifts: [Option<Gift>; ALL]) -> [u32; 2] {
        let mut goals = [0; 2];
        for seed in 1..=24 {
            let mut play = Play::new(seed * 101, level);
            play.gifts = gifts;
            play.first_to = u32::MAX;
            let mut dice = Play::new(seed * 7, level);
            let mut steps = 0;
            while play.phase != Phase::Over {
                let input = if played {
                    plays(&play, &mut dice)
                } else {
                    Input::default()
                };
                play.step(input);
                steps += 1;
                assert!(steps < 60 * 60 * 8, "{level:?} {seed} never ended");
            }
            goals = [goals[0] + play.goals[0], goals[1] + play.goals[1]];
        }
        goals
    }

    #[test]
    fn the_harder_the_level_the_harder_the_match() {
        let idle = Level::ALL.map(|level| matches(level, false, [None; ALL])[AWAY]);
        let played = Level::ALL.map(|level| matches(level, true, [None; ALL]));
        println!("over 24 matches, left alone: {idle:?}, played: {played:?}");
        let harder = |ahead: [i32; 4]| ahead.windows(2).all(|pair| pair[0] > pair[1]);
        assert!(harder(
            played.map(|[ours, theirs]| ours as i32 - theirs as i32)
        ));
        assert!(idle.windows(2).all(|pair| pair[0] < pair[1]), "{idle:?}");
        // Easy is won by anyone who tries, and nobody walks through the hardest.
        assert!(played[0][HOME] > played[0][AWAY] * 2, "{played:?}");
        assert!(played[3][HOME] < played[3][AWAY], "{played:?}");
        // Scores as football has them, or nearly.
        for [ours, theirs] in played {
            assert!((24..=24 * 14).contains(&(ours + theirs)), "{played:?}");
        }
    }

    #[test]
    fn gifts_help_the_side_that_has_them_without_settling_the_match() {
        let squad = [
            Gift::Shot,
            Gift::Pace,
            Gift::Pace,
            Gift::Tackle,
            Gift::Gloves,
        ];
        let of = |side: usize| {
            std::array::from_fn(|who| (self::side(who) == side).then(|| squad[who % FIVE]))
        };
        let ahead = |gifts| {
            let [ours, theirs] = matches(Level::Normal, true, gifts);
            ours as i32 - theirs as i32
        };
        let (with, even, against) = (ahead(of(HOME)), ahead([None; ALL]), ahead(of(AWAY)));
        println!("goals ahead over 24 matches: {with}, {even}, {against}");
        assert!(with > even && even > against);
        // No more than two goals a match either way.
        assert!(with - even < 48 && even - against < 48);
    }

    /// With everybody in the way, too, most lobs that are waited for get struck in the air.
    #[test]
    fn bicycle_kicks_come_off_in_a_real_match() {
        let (mut lobs, mut kicks, mut goals) = (0, 0, 0);
        for seed in 1..=6 {
            let mut play = Play::new(seed * 13, Level::Normal);
            play.first_to = u32::MAX;
            let mut held = 0.0;
            while play.phase != Phase::Over {
                let mut input = Input::default();
                if play.holder == Holder::Feet(play.lead) {
                    held += STEP;
                    input.way = play.dribble(play.lead);
                    input.lob = (0.6..0.64).contains(&held);
                } else {
                    held = 0.0;
                    if play.is_cross() {
                        let fill = play.aim.map_or(0.0, |aim| aim.fill());
                        input.shoot = play.waiting.is_none() && fill < 0.75;
                        input.trick = true;
                    }
                }
                play.step(input);
                let ours = play.shot.style == Style::Bicycle && side(play.shot.who) == HOME;
                for event in &play.events {
                    let punt = play.bodies[keeper_of(HOME)].act == Act::Punt;
                    lobs += u32::from(*event == Event::Lob && play.touched == HOME && !punt);
                    kicks += u32::from(matches!(event, Event::Shot(_)) && ours);
                    goals += u32::from(*event == Event::Goal(HOME) && ours);
                }
            }
        }
        println!("over 8: {lobs} lobs, {kicks} bicycle kicks, {goals} goals");
        assert!(kicks * 2 > lobs, "{kicks} of {lobs}");
        assert!(goals > 0);
    }

    #[test]
    fn a_dash_covers_ground_keeps_the_ball_and_needs_a_breather() {
        let dash = Input {
            way: Vec2::X,
            dash: true,
            ..Input::default()
        };
        let run = Input {
            dash: false,
            ..dash
        };
        let far = |first: Input| {
            let mut play = facing_goal(4, Vec2::new(-6.0, 0.0));
            play.bodies[5].at = Vec2::new(-4.6, 0.3);
            play.step(first);
            assert!(!hold(&mut play, run, 0.5, happened(Event::Steal(AWAY))));
            assert_eq!(play.holder, Holder::Feet(0));
            play.bodies[0].at.x
        };
        assert!(far(dash) > far(run) + 0.9);

        let mut play = facing_goal(4, Vec2::new(-6.0, 0.0));
        let mut dashes = 0;
        for step in 0..60 {
            // Hammered on, it still goes only once in that time.
            play.step(if step % 4 == 0 { dash } else { run });
            dashes += u32::from(play.events.contains(&Event::Dash(0)));
        }
        assert_eq!(dashes, 1);
        assert!(play.breath() < 1.0);
    }

    #[test]
    fn a_shot_can_come_straight_out_of_a_dash() {
        let mut play = facing_goal(4, Vec2::new(0.0, 0.0));
        play.step(Input {
            way: Vec2::X,
            dash: true,
            ..Input::default()
        });
        assert_eq!(play.bodies[0].act, Act::Dash);
        play.step(Input {
            shoot: true,
            ..Input::default()
        });
        assert!(play.aim.is_some());
    }

    #[test]
    fn a_taunt_pays_only_with_somebody_near_and_the_ball_still_there() {
        let taunt = Input {
            taunt: true,
            ..Input::default()
        };
        let try_it = |rival: Vec2| {
            let mut play = facing_goal(8, Vec2::new(-4.0, 0.0));
            for who in outfield(AWAY) {
                play.bodies[who].at = rival + Vec2::Y * (who as f32 - 5.0) * 0.7;
            }
            hold(&mut play, taunt, 1.5, |play| {
                let done = |event: &Event| matches!(event, Event::ShowOff(_) | Event::Caught(_));
                play.events.iter().any(done)
            });
            play
        };
        let alone = try_it(Vec2::new(11.0, -6.0));
        assert!(alone.events.is_empty() && !alone.has(HOME, Power::Boots));
        let caught = try_it(Vec2::new(-2.6, 0.0));
        assert!(caught.events.contains(&Event::Caught(HOME)));
        assert_eq!(caught.bodies[0].act, Act::Tumble);
        let cheeky = try_it(Vec2::new(1.6, 0.0));
        assert!(cheeky.events.contains(&Event::ShowOff(HOME)));
        assert!(cheeky.has(HOME, Power::Boots));
    }

    /// A goal by this side, `time` seconds ago.
    fn celebrated(seed: u32, by: usize, time: f32) -> Play {
        let mut play = Play::new(seed, Level::Normal);
        play.shot.who = by * FIVE;
        let end = if by == HOME { 1.0 } else { -1.0 };
        play.bodies[by * FIVE].at = Vec2::new(5.0 * end, 0.0);
        play.holder = Holder::Nobody;
        play.ball.at = Vec3::new((HALF.x + 0.5) * end, 0.5, 0.0);
        hold(&mut play, Input::default(), time, |_| false);
        play
    }

    #[test]
    fn a_goal_is_danced_together_in_many_ways_and_the_others_sulk() {
        let mut seen = std::collections::HashSet::new();
        for seed in 1..=24 {
            let by = seed as usize % 2;
            let play = celebrated(seed * 77, by, 3.0);
            assert!(matches!(play.phase, Phase::Goal(..)), "{:?}", play.phase);
            let star = play.bodies[by * FIVE];
            for who in outfield(by) {
                assert_eq!(play.bodies[who].act, star.act, "{seed}: {who}");
                assert!((play.bodies[who].since - star.since).abs() < 0.001);
            }
            seen.insert((by, format!("{:?}", star.act)));
            let sulks = [Mime::Despair, Mime::Stomp, Mime::Pound].map(Act::Mime);
            assert!(outfield(1 - by).all(|who| sulks.contains(&play.bodies[who].act)));
        }
        assert!(seen.len() >= 12, "{seen:?}");
    }

    #[test]
    fn another_celebration_can_be_asked_for_and_play_goes_on() {
        let mut play = celebrated(5, HOME, 2.0);
        let first = play.bodies[0].act;
        let taunt = Input {
            taunt: true,
            ..Input::default()
        };
        play.step(taunt);
        assert_ne!(play.bodies[0].act, first);
        assert!(hold(&mut play, Input::default(), CHEERS + 1.0, |play| {
            play.phase == Phase::Play
        }));
        assert!(play.bodies.iter().all(|body| body.act == Act::Move));
    }

    #[test]
    fn a_through_ball_is_run_on_to() {
        let mut play = facing_goal(5, Vec2::new(-6.0, 0.0));
        play.bodies[1].at = Vec2::new(-3.0, -4.0);
        let input = Input {
            way: Vec2::new(0.6, -0.8),
            through: true,
            ..Input::default()
        };
        assert!(press(&mut play, input, STEP, 0.2, happened(Event::Pass)));
        assert_eq!(play.lead, 1);
        let from = play.bodies[1].at.x;
        let mine = |play: &Play| play.holder == Holder::Feet(1);
        assert!(hold(&mut play, Input::default(), 2.0, mine));
        assert!(play.bodies[1].at.x > from + 2.0, "{}", play.bodies[1].at);
    }

    #[test]
    fn the_ball_is_chased_down_and_poked_away() {
        let mut won = 0;
        for seed in 1..=20 {
            let mut play = facing_goal(seed, Vec2::new(-7.0, 0.0));
            play.bodies[5] = Body::standing(Vec2::new(-3.0, 0.0), Vec2::NEG_X);
            play.holder = Holder::Feet(5);
            play.ball = Ball::resting(Vec2::new(-3.4, 0.0));
            let press = Input {
                pass: true,
                ..Input::default()
            };
            let near = |play: &Play| play.bodies[play.lead].at.distance(play.ball.spot()) < 1.1;
            let poke = Input {
                shoot: true,
                ..press
            };
            let ours = happened(Event::Steal(HOME));
            assert!(hold(&mut play, press, 1.5, |play| near(play) || ours(play)));
            won += u32::from(ours(&play) || hold(&mut play, poke, 0.3, &ours));
            let down = play.bodies[5].act == Act::Tumble;
            if down {
                assert!(play.events.contains(&Event::SlideHit));
            }
            assert!(!down, "a poke brings nobody down");
        }
        assert!(won >= 13, "{won} of 20");
    }

    #[test]
    fn the_third_goal_ends_it() {
        let mut play = facing_goal(5, Vec2::new(5.5, 1.0));
        play.goals = [2, 1];
        shoot(&mut play, 0.75, 1.0);
        assert!(hold(
            &mut play,
            Input::default(),
            1.5,
            happened(Event::Goal(HOME))
        ));
        assert!(hold(
            &mut play,
            Input::default(),
            CHEERS + 1.0,
            happened(Event::Over)
        ));
        assert!(play.clock > 0.0 && play.goals == [3, 1]);
    }
}
