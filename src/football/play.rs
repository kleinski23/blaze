//! The kickabout's rules: two on a team against a keeper, played out sixty times a second from
//! what is pressed. Nothing here is drawn, so whole kickabouts can be played in a test.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::{
    ball::{self, Ball, Knocks, RADIUS},
    field::{self, BAR, HALF, MOUTH},
};

pub(crate) const STEP: f32 = 1.0 / 60.0;

const JOG: f32 = 4.0;
const SPRINT: f32 = 5.7;
/// How much of their speed a player keeps with the ball at their feet, and lining up a shot.
const DRIBBLING: f32 = 0.92;
const AIMING: f32 = 0.45;
/// From a player's middle to their side.
const GIRTH: f32 = 0.28;
/// How near a loose ball must come, how low and how slow, before a player has it.
const REACH: f32 = 0.62;
const KNEE: f32 = 0.95;
const TAME: f32 = 11.0;
/// How long a ball lies loose before the teammate fetches it.
const FORGOTTEN: f32 = 3.0;
/// How long a kicker waits before they may touch the ball again.
const LET_GO: f32 = 0.38;
/// From the kick being asked for to the foot meeting the ball.
pub(crate) const PASS_CONTACT: f32 = 0.07;
pub(crate) const SHOT_CONTACT: f32 = 0.11;
/// How long a kick keeps the kicker busy, foot to ground again.
pub(crate) const PASS_TIME: f32 = 0.34;
pub(crate) const SHOT_TIME: f32 = 0.52;
/// How much faster a perfect shot goes for every metre it is taken from past the ninth.
const HARDER: f32 = 0.5;
/// How fast a pass is still going when it arrives.
const ARRIVAL: f32 = 5.6;

/// How long the bar takes to fill, and where on it the gold lies.
pub(crate) const FILL: f32 = 0.85;
pub(crate) const GOLD: (f32, f32) = (0.66, 0.84);
/// Around the gold a shot is still a good one.
pub(crate) const GOOD: (f32, f32) = (0.44, 1.0);
/// Held past this the shot goes off by itself, too late.
pub(crate) const SPENT: f32 = 1.32;
/// How fast the star crosses the goal, and how far in from the posts it stays.
const STEER: f32 = 4.6;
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
pub(crate) const THROW_CONTACT: f32 = 0.45;
pub(crate) const THROW_TIME: f32 = 0.85;

/// How long a goal is enjoyed, and how long a ball gone out of play is mourned.
const CHEERS: f32 = 2.6;
const OUT: f32 = 0.9;

/// What is held down. Ways are over the ground: +X toward the goal, +Y toward the camera.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Input {
    pub(crate) way: Vec2,
    pub(crate) sprint: bool,
    pub(crate) pass: bool,
    pub(crate) shoot: bool,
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
    Shot(Timing),
    /// The ball was brought under control.
    Control,
    /// The keeper stopped it, and whether it stuck.
    Save(bool),
    Post,
    Goal,
    /// Over the bar or the boards.
    Out,
    /// The keeper sends it back into play.
    Throw,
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
    Cheer,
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
        }
    }

    fn start(&mut self, act: Act) {
        self.act = act;
        self.since = 0.0;
    }

    /// To their right, seen from behind.
    pub(crate) fn right(&self) -> Vec2 {
        self.heading.perp()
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
    /// One of the team, at their feet.
    Feet(usize),
    Keeper,
}

/// A shot being lined up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Aim {
    /// How long shoot has been held.
    pub(crate) held: f32,
    /// Where in the goal the star is, across it.
    pub(crate) star: f32,
    /// The way they were going when they began.
    way: Vec2,
}

impl Aim {
    /// How full the bar is. One is full.
    pub(crate) fn fill(&self) -> f32 {
        self.held / FILL
    }
}

/// Where the star shows in the goal, `across` it: high in the corners and low in the middle.
pub(crate) fn star(across: f32) -> Vec3 {
    let share = (across.abs() / (MOUTH - STAR_EDGE)).min(1.0);
    Vec3::new(HALF.x, 0.62 + (BAR - 0.34 - 0.62) * share * share, across)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kick {
    Pass,
    Shot(Timing, f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Phase {
    Play,
    /// A goal by this one of the team, so long ago.
    Goal(usize, f32),
    Out(f32),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Play {
    pub(crate) ball: Ball,
    pub(crate) team: [Body; 2],
    pub(crate) keeper: Body,
    /// Which of the team is being played.
    pub(crate) lead: usize,
    pub(crate) holder: Holder,
    pub(crate) aim: Option<Aim>,
    pub(crate) phase: Phase,
    pub(crate) goals: u32,
    pub(crate) shots: u32,
    /// What happened in the last step.
    pub(crate) events: Vec<Event>,
    /// A kick begun but not yet struck.
    kick: Option<Kick>,
    /// A shot let go of before the ball arrived, struck the moment it does.
    waiting: Option<(Timing, f32)>,
    /// Who a pass or a throw is on its way to.
    pub(crate) bound: Option<usize>,
    /// How long the keeper has been watching a ball come at the goal.
    seen: Option<f32>,
    read: Read,
    /// Which side of the ball the teammate runs on.
    flank: f32,
    /// How long the ball has been loose, and how long this one has been played.
    loose: f32,
    led: f32,
    /// How warmed up the keeper is. Every goal wakes them a little, from none toward one.
    sharp: f32,
    shooter: usize,
    was: Input,
    dice: u32,
}

impl Play {
    pub(crate) fn new(seed: u32) -> Self {
        let mut play = Self {
            ball: Ball::resting(Vec2::ZERO),
            team: [Body::standing(Vec2::ZERO, Vec2::X); 2],
            keeper: Body::standing(field::goal(), Vec2::NEG_X),
            lead: 0,
            holder: Holder::Nobody,
            aim: None,
            phase: Phase::Play,
            goals: 0,
            shots: 0,
            events: Vec::new(),
            kick: None,
            waiting: None,
            bound: None,
            seen: None,
            read: Read::PLAIN,
            flank: -1.0,
            loose: 0.0,
            led: 0.0,
            sharp: 0.0,
            shooter: 0,
            was: Input::default(),
            dice: seed.max(1),
        };
        play.kick_off();
        play
    }

    /// Everyone back to their places, the ball at the player's feet.
    fn kick_off(&mut self) {
        self.team = [
            Body::standing(Vec2::new(-5.0, 1.6), Vec2::X),
            Body::standing(Vec2::new(-2.0, -3.6), Vec2::X),
        ];
        self.keeper = Body::standing(field::goal() - Vec2::X * 1.2, Vec2::NEG_X);
        self.lead = 0;
        self.flank = -1.0;
        self.ball = Ball::resting(self.team[0].at + Vec2::X * 0.5);
        self.holder = Holder::Feet(0);
        self.phase = Phase::Play;
        self.settle();
    }

    /// Forgets whatever was being tried.
    fn settle(&mut self) {
        self.aim = None;
        self.kick = None;
        self.waiting = None;
        self.bound = None;
        self.seen = None;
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

    pub(crate) fn mate(&self) -> usize {
        1 - self.lead
    }

    /// Who took the last shot.
    pub(crate) fn shooter(&self) -> usize {
        self.shooter
    }

    /// Whether a shot is on its way to the goal.
    pub(crate) fn is_shot(&self) -> bool {
        self.seen.is_some()
    }

    /// The same, or it has just gone in.
    pub(crate) fn is_shot_or_goal(&self) -> bool {
        self.is_shot() || matches!(self.phase, Phase::Goal(_, since) if since < 0.4)
    }

    pub(crate) fn step(&mut self, input: Input) {
        self.events.clear();
        // The dice never rest. What a shot meets depends on the very moment it is taken.
        self.roll();
        let bodies = self.team.iter_mut().chain([&mut self.keeper]);
        for body in bodies {
            body.since += STEP;
            body.rest = (body.rest - STEP).max(0.0);
        }
        match self.phase {
            Phase::Play => self.play(input),
            Phase::Goal(scorer, since) => {
                self.phase = Phase::Goal(scorer, since + STEP);
                self.cheer(scorer, since);
                self.keep();
                // A tap after the first moment skips the rest.
                let tapped = (input.pass && !self.was.pass) || (input.shoot && !self.was.shoot);
                if since > CHEERS || (since > 0.9 && tapped) {
                    self.kick_off();
                }
            }
            Phase::Out(since) => {
                self.phase = Phase::Out(since + STEP);
                self.move_team(Input::default());
                self.keep();
                if since > OUT {
                    self.phase = Phase::Play;
                    self.settle();
                    self.hand_over();
                }
            }
        }
        self.move_ball();
        self.part();
        self.was = input;
    }

    fn play(&mut self, input: Input) {
        self.pick_lead();
        self.take_aim(input);
        self.ask_for_pass(input);
        self.move_team(input);
        self.strike();
        self.keep();
        self.gather();
    }

    /// Hands the player whoever will get to a loose ball first.
    fn pick_lead(&mut self) {
        let free = self.holder == Holder::Nobody && self.bound.is_none();
        self.loose = if free { self.loose + STEP } else { 0.0 };
        self.led += STEP;
        // Left lying, the ball is fetched by the other instead.
        let settled = (0.25..FORGOTTEN).contains(&self.loose) && self.led > 0.5;
        if !settled || self.aim.is_some() || self.waiting.is_some() {
            return;
        }
        let other = self.mate();
        let time = |body: &Body| self.meet(body, SPRINT).1;
        if time(&self.team[other]) < time(&self.team[self.lead]) - 0.35 {
            self.lead = other;
            self.led = 0.0;
        }
    }

    fn take_aim(&mut self, input: Input) {
        let mine = self.holder == Holder::Feet(self.lead);
        let coming = self.bound == Some(self.lead) && self.holder == Holder::Nobody;
        if !(mine || coming) || self.kick.is_some() {
            if !mine && !coming {
                self.aim = None;
                self.waiting = None;
            }
            return;
        }
        let body = self.team[self.lead];
        let Some(aim) = &mut self.aim else {
            if input.shoot && !self.was.shoot && self.waiting.is_none() {
                let way = body.velocity.try_normalize().unwrap_or(body.heading);
                self.aim = Some(Aim {
                    held: 0.0,
                    star: self.open_corner() * 0.8,
                    way,
                });
            }
            return;
        };
        aim.held += STEP;
        let edge = MOUTH - STAR_EDGE;
        aim.star = (aim.star + input.way.y * STEER * STEP).clamp(-edge, edge);
        if input.shoot && aim.fill() < SPENT {
            return;
        }
        let (timing, star) = (Timing::of(aim.fill()), aim.star);
        self.aim = None;
        if mine {
            self.shoot(timing, star);
        } else {
            self.waiting = Some((timing, star));
        }
    }

    /// Where across the goal the corner is that the keeper will leave more open, when a shot
    /// begun now is struck.
    fn open_corner(&self) -> f32 {
        let ball = self.ball.spot();
        // Until then they go on moving into place.
        let place = ball + (field::goal() - ball) * self.cover(ball);
        let step = (place - self.keeper.at).clamp_length_max(SHUFFLE * FILL * GOLD.0);
        let keeper = self.keeper.at + step - ball;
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

    fn shoot(&mut self, timing: Timing, star: f32) {
        self.kick = Some(Kick::Shot(timing, star));
        self.team[self.lead].start(Act::Shoot);
    }

    fn ask_for_pass(&mut self, input: Input) {
        let asked = input.pass && !self.was.pass;
        if !asked || self.kick.is_some() {
            return;
        }
        if self.holder == Holder::Feet(self.lead) {
            self.aim = None;
            self.kick = Some(Kick::Pass);
            self.team[self.lead].start(Act::Pass);
        } else if self.holder == Holder::Nobody && self.bound.is_none() {
            self.lead = self.mate();
            self.led = 0.0;
        }
    }

    /// The foot meets the ball.
    fn strike(&mut self) {
        let Some(kick) = self.kick else { return };
        let kicker = self.lead;
        let contact = match kick {
            Kick::Pass => PASS_CONTACT,
            Kick::Shot(..) => SHOT_CONTACT,
        };
        if self.team[kicker].since < contact {
            return;
        }
        self.kick = None;
        self.holder = Holder::Nobody;
        self.team[kicker].rest = LET_GO;
        match kick {
            Kick::Pass => {
                let mate = 1 - kicker;
                let to = self.lead_pass(self.ball.spot(), &self.team[mate]);
                self.roll_to(to);
                self.bound = Some(mate);
                self.lead = mate;
                self.events.push(Event::Pass);
            }
            Kick::Shot(timing, star) => self.launch(kicker, timing, star),
        }
    }

    /// A spot far enough ahead of a runner for them to meet a pass there.
    fn lead_pass(&self, from: Vec2, mate: &Body) -> Vec2 {
        let mut to = mate.at;
        for _ in 0..3 {
            let distance = from.distance(to);
            let speed = ball::roll_speed(distance, ARRIVAL);
            let time = distance / ((speed + ARRIVAL) * 0.5);
            to = field::keep_in(mate.at + mate.velocity * time * 0.85, 0.9);
        }
        to
    }

    fn roll_to(&mut self, to: Vec2) {
        let way = to - self.ball.spot();
        let speed = ball::roll_speed(way.length(), ARRIVAL).min(15.0);
        let way = way.normalize_or(Vec2::X) * speed;
        self.ball.velocity = Vec3::new(way.x, 0.0, way.y);
        self.ball.spin = Vec3::Y.cross(self.ball.velocity) / RADIUS;
    }

    fn launch(&mut self, kicker: usize, timing: Timing, across: f32) {
        self.shots += 1;
        self.shooter = kicker;
        self.bound = None;
        self.waiting = None;
        self.seen = Some(0.0);
        // A ball struck cleanly is the hardest to read and to reach. So is any ball while they
        // are still on their way across the goal.
        let (delay, effort, spread) = match timing {
            Timing::Gold => (0.03, 0.92, 0.36),
            Timing::Good => (0.01, 0.94, 0.42),
            Timing::Early | Timing::Late => (0.0, 1.0, 0.2),
        };
        let caught = (self.keeper.velocity.length() / SHUFFLE).min(1.0);
        self.read = Read {
            delay: REACTION + delay + 0.12 * caught - 0.08 * self.sharp + self.stray() * 0.05,
            astray: self.stray() * 0.3,
            effort: effort + 0.34 * self.sharp - 0.55 * caught + self.stray() * spread,
        };
        let mut target = star(across);
        let from = self.ball.at;
        let distance = self.ball.spot().distance(target.xz());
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
                target.z = target.z * 0.9 + wide * 0.62 * far;
                target.y = (target.y * 0.82 + high * 0.42 * far).max(0.25);
                (17.5, Vec3::new(0.0, bend * 16.0, 0.0))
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
        self.ball.velocity = if timing == Timing::Early {
            // Scuffed along the ground.
            let way = (target - from).with_y(0.0).normalize_or(Vec3::X);
            way * speed + Vec3::Y * 0.6
        } else {
            ball::toward(from, target, speed, spin)
        };
        self.ball.spin = spin;
        self.events.push(Event::Shot(timing));
    }

    fn move_team(&mut self, input: Input) {
        for index in 0..2 {
            let mut body = self.team[index];
            let busy = match body.act {
                Act::Pass => body.since < PASS_TIME,
                Act::Shoot => body.since < SHOT_TIME,
                _ => false,
            };
            if !busy && body.act != Act::Move {
                body.start(Act::Move);
            }
            if busy {
                // The kick carries them on, slowing.
                body.go(body.velocity * 0.9, 9.0, 0.0);
                if let (Act::Shoot, Some(Kick::Shot(_, star))) = (body.act, self.kick) {
                    body.face(Vec2::new(HALF.x, star) - body.at, 22.0);
                } else if body.act == Act::Pass && self.kick.is_some() {
                    body.face(self.team[1 - index].at - body.at, 22.0);
                }
            } else if index == self.lead {
                self.steer(&mut body, input);
            } else {
                self.support(&mut body);
            }
            self.team[index] = body;
        }
    }

    /// Moves the one being played.
    fn steer(&self, body: &mut Body, input: Input) {
        let way = input.way.clamp_length_max(1.0);
        let pace = if input.sprint { SPRINT } else { JOG };
        if let Some(aim) = self.aim
            && self.holder == Holder::Feet(self.lead)
        {
            // Lining up a shot they run on, and the keys move the star.
            body.go(aim.way * JOG * AIMING, 14.0, 0.0);
            body.face(Vec2::new(HALF.x, aim.star) - body.at, 5.0);
        } else if self.holder == Holder::Feet(self.lead) {
            let turn = if input.sprint { 8.5 } else { 12.0 };
            body.go(way * pace * DRIBBLING, 20.0, turn);
        } else if self.bound == Some(self.lead) {
            // A pass is met without being asked; the keys only lean them.
            let (spot, time) = self.meet(body, SPRINT);
            let gap = spot - body.at;
            let hurry = (gap.length() / time.max(0.08)).min(SPRINT);
            let lean = if self.aim.is_some() { Vec2::ZERO } else { way };
            body.go(gap.normalize_or_zero() * hurry + lean * 1.2, 24.0, 12.0);
            body.face(self.ball.spot() - body.at, 9.0);
        } else if self.holder == Holder::Nobody && way == Vec2::ZERO {
            // Left alone, they go after a loose ball.
            let (spot, _) = self.meet(body, JOG);
            let gap = spot - body.at;
            body.go(
                gap.normalize_or_zero() * JOG.min(gap.length() * 8.0),
                20.0,
                12.0,
            );
        } else if self.holder == Holder::Keeper && way == Vec2::ZERO {
            self.drop_back(body, 1.8);
        } else {
            body.go(way * pace, 24.0, 14.0);
        }
    }

    /// Back to where the keeper can find them.
    fn drop_back(&self, body: &mut Body, across: f32) {
        let gap = Vec2::new(3.0, across * -self.flank) - body.at;
        let pace = JOG.min(gap.length() * 3.0);
        if gap.length() > 0.5 {
            body.go(gap.normalize_or_zero() * pace, 16.0, 9.0);
        } else {
            body.go(Vec2::ZERO, 16.0, 9.0);
            body.face(self.ball.spot() - body.at, 8.0);
        }
    }

    /// The teammate finds room on the far side of the ball, ahead of it and off the keeper.
    fn support(&self, body: &mut Body) {
        if self.holder == Holder::Keeper {
            self.drop_back(body, -3.6);
            return;
        }
        if self.loose > FORGOTTEN {
            // Somebody has to fetch it.
            let gap = self.meet(body, JOG).0 - body.at;
            body.go(gap.normalize_or_zero() * JOG, 16.0, 9.0);
            return;
        }
        let ball = self.ball.spot();
        let ahead = (ball.x + 3.2).clamp(-5.0, HALF.x - 4.0);
        // Nearer the goal they come inside, for a pass across it.
        let near = ((ahead - 5.0) / 5.0).clamp(0.0, 1.0);
        let spot = Vec2::new(ahead, self.flank * (4.6 - 1.9 * near));
        let gap = spot - body.at;
        let pace = if gap.length() > 4.0 { SPRINT } else { JOG };
        if gap.length() > 0.45 {
            let wish = gap.normalize_or_zero() * pace.min(gap.length() * 3.2);
            body.go(wish, 16.0, 9.0);
        } else {
            body.go(Vec2::ZERO, 16.0, 9.0);
        }
        if body.velocity.length() < 1.6 {
            body.face(ball - body.at, 8.0);
        }
    }

    /// Where someone going at `pace` first gets to the ball, and how long until they do.
    fn meet(&self, body: &Body, pace: f32) -> (Vec2, f32) {
        let mut ball = self.ball;
        let mut time = 0.0;
        while time < 2.5 {
            let near = body.at.distance(ball.spot()) - REACH * 0.5 <= pace * time;
            if near && ball.at.y < KNEE {
                break;
            }
            ball.step(STEP * 2.0);
            time += STEP * 2.0;
        }
        (ball.spot(), time)
    }

    /// Someone in reach of a loose ball takes it.
    fn gather(&mut self) {
        if self.holder != Holder::Nobody || self.ball.out || self.ball.is_in_goal() {
            return;
        }
        let ball = self.ball.at;
        // A shot flies past them.
        let tame = ball.y < KNEE && self.ball.velocity.length() < TAME;
        let near = |body: &Body| tame && body.rest == 0.0 && body.at.distance(ball.xz()) < REACH;
        // The one being played has first call on it.
        let Some(who) = [self.lead, self.mate()]
            .into_iter()
            .find(|&index| near(&self.team[index]))
        else {
            return;
        };
        self.lead = who;
        self.bound = None;
        self.seen = None;
        self.holder = Holder::Feet(who);
        self.events.push(Event::Control);
        if let Some((timing, star)) = self.waiting.take() {
            // Struck first time.
            self.shoot(timing, star);
            self.team[who].since = SHOT_CONTACT * 0.6;
        }
    }

    fn move_ball(&mut self) {
        match self.holder {
            Holder::Feet(who) => {
                let body = &self.team[who];
                let speed = body.velocity.length();
                // Pushed ahead with every other step, then caught up with.
                let push = (body.strides * std::f32::consts::TAU).sin();
                let ahead = 0.40 + 0.045 * speed + 0.022 * speed * push;
                let to = body.at + body.heading * ahead + body.right() * 0.09;
                let to = field::keep_in(to, RADIUS);
                self.ball.carry(to, body.velocity, STEP);
            }
            Holder::Keeper => {
                let hands = self.keeper_hands();
                self.ball.held(hands, STEP);
            }
            Holder::Nobody => {
                let before = self.ball.at;
                let knocks = self.ball.step(STEP);
                self.note(knocks);
                self.save(before);
            }
        }
    }

    fn note(&mut self, knocks: Knocks) {
        if knocks.frame > 1.5 {
            self.events.push(Event::Post);
        }
        if self.phase != Phase::Play {
            return;
        }
        if self.ball.is_in_goal() {
            self.goals += 1;
            self.warm(1);
            self.settle();
            self.phase = Phase::Goal(self.shooter, 0.0);
            self.events.push(Event::Goal);
        } else if self.ball.out {
            self.settle();
            self.phase = Phase::Out(0.0);
            self.events.push(Event::Out);
        }
    }

    /// Every goal let in sharpens the keeper, each a little less than the last.
    pub(crate) fn warm(&mut self, goals: u32) {
        for _ in 0..goals {
            self.sharp += (1.0 - self.sharp) * 0.09;
        }
    }

    /// Nobody stands inside anybody else.
    fn part(&mut self) {
        let [first, second] = &mut self.team;
        push_apart(first, second, 0.5, 0.5);
        push_apart(first, &mut self.keeper, 0.75, 0.25);
        push_apart(second, &mut self.keeper, 0.75, 0.25);
    }

    /// The scorer runs off with their arms out and the other comes after them.
    fn cheer(&mut self, scorer: usize, since: f32) {
        if since < 0.25 {
            self.move_team(Input::default());
            return;
        }
        let corner = Vec2::new(8.6, 6.2);
        let target = self.team[scorer].at;
        for index in 0..2 {
            let body = &mut self.team[index];
            if body.act != Act::Cheer {
                body.start(Act::Cheer);
            }
            let (spot, near) = if index == scorer {
                (corner, 0.4)
            } else {
                (target, 1.1)
            };
            let gap = spot - body.at;
            let pace = if gap.length() > near { 4.6 } else { 0.0 };
            body.go(gap.normalize_or_zero() * pace, 14.0, 9.0);
            if pace == 0.0 {
                // To the camera.
                body.face(Vec2::Y, 9.0);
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

/// The keeper.
impl Play {
    /// Where the ball sits when the keeper has it.
    fn keeper_hands(&self) -> Vec3 {
        let body = &self.keeper;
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
            _ => {
                let at = body.at + body.heading * HUGGED.0;
                Vec3::new(at.x, HUGGED.1, at.y)
            }
        }
    }

    /// Everything of the keeper's that stops a ball, as lines through their body and arms.
    fn shape(&self) -> [(Vec3, Vec3); 2] {
        let (chest, gloves) = self.gloves();
        let feet = Vec3::new(self.keeper.at.x, 0.15, self.keeper.at.y);
        if self.keeper.act == Act::Move {
            let arms = self.keeper.right() * SPREAD;
            let arms = Vec3::new(arms.x, 0.0, arms.y);
            let at = chest + Vec3::Y * 0.05;
            return [(feet, chest + Vec3::Y * 0.45), (at - arms, at + arms)];
        }
        [(feet.lerp(chest, 0.5), chest), (chest, gloves)]
    }

    /// The keeper's middle, and how far their gloves have got.
    fn gloves(&self) -> (Vec3, Vec3) {
        let body = &self.keeper;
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
        let body = self.keeper;
        match body.act {
            Act::Dive(dive) => {
                let across = dive.from + dive.carried(body.since) * dive.gap.signum();
                let at = field::keep_in(Vec2::new(body.at.x, across), GIRTH);
                self.keeper.velocity = (at - body.at) / STEP;
                self.keeper.at = at;
                if body.since > dive.down() {
                    self.keeper.velocity = Vec2::ZERO;
                    self.keeper.start(Act::Rise(dive));
                }
            }
            Act::Gather { .. } if body.since > 0.4 => self.stand(),
            Act::Rise(_) if body.since > RISE => self.stand(),
            Act::Hold => self.hold(),
            Act::Throw => {
                if body.since > THROW_TIME {
                    self.keeper.start(Act::Move);
                } else if body.since > THROW_CONTACT && self.holder == Holder::Keeper {
                    self.throw();
                }
            }
            Act::Gather { .. } | Act::Rise(_) => {
                self.keeper.velocity *= 0.8;
            }
            _ => self.guard(),
        }
    }

    fn stand(&mut self) {
        let holding = self.holder == Holder::Keeper;
        self.keeper
            .start(if holding { Act::Hold } else { Act::Move });
    }

    /// A fresh ball for the keeper, after one went out of play.
    fn hand_over(&mut self) {
        self.keeper.start(Act::Hold);
        self.holder = Holder::Keeper;
        self.ball = Ball::resting(self.keeper.at);
        self.ball.at = self.keeper_hands();
    }

    /// Waits for the others to move off, then finds one of them.
    fn hold(&mut self) {
        let home = field::goal() - Vec2::X * 1.6;
        let gap = home - self.keeper.at;
        self.keeper.go(gap.clamp_length_max(1.0) * 1.6, 12.0, 0.0);
        self.keeper
            .face(self.team[self.lead].at - self.keeper.at, 6.0);
        if self.keeper.since < KEEPS {
            return;
        }
        let far = |index: usize| self.team[index].at.distance(self.keeper.at);
        let to = if far(self.lead) > 5.0 || far(self.lead) > far(self.mate()) {
            self.lead
        } else {
            self.mate()
        };
        if far(to) > 5.0 || self.keeper.since > KEEPS * 3.0 {
            self.lead = to;
            self.keeper.start(Act::Throw);
        }
    }

    /// Rolled out underarm.
    fn throw(&mut self) {
        self.holder = Holder::Nobody;
        self.keeper.rest = 1.2;
        self.ball.at.y = self.ball.at.y.max(RADIUS);
        let to = self.lead_pass(self.ball.spot(), &self.team[self.lead]);
        self.roll_to(to);
        self.bound = Some(self.lead);
        self.events.push(Event::Throw);
    }

    /// On their feet: covers the goal, watches for shots and comes for what is theirs.
    fn guard(&mut self) {
        let ball = self.ball.spot();
        let mine = self.phase == Phase::Play && self.keeper.rest == 0.0;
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
                Holder::Feet(_) if self.aim.is_some() => self.keeper.at.distance(ball) < 1.0,
                Holder::Feet(_) => far < 4.4,
                _ => loose && far < 5.0 && self.first_to_it(),
            };
        if rushes {
            let gap = ball - self.keeper.at;
            self.keeper.go(gap.normalize_or_zero() * RUSH, 13.0, 8.0);
            let near = self.keeper.at.distance(ball) < 0.72;
            // At a dribbler's feet they need a moment to get a hand on it.
            if near && self.ball.at.y < 1.2 && self.kick.is_none() {
                self.claim();
            }
            return;
        }
        let spot =
            field::goal() + (ball - field::goal()).normalize_or(Vec2::NEG_X) * Self::advance(far);
        let spot = Vec2::new(spot.x.min(HALF.x - 0.45), spot.y.clamp(-MOUTH, MOUTH));
        let gap = spot - self.keeper.at;
        self.keeper.go(
            gap.normalize_or_zero() * SHUFFLE.min(gap.length() * 6.0),
            13.0,
            0.0,
        );
        self.keeper.face(ball - self.keeper.at, 9.0);
    }

    /// Whether the keeper beats both of the team to a loose ball.
    fn first_to_it(&self) -> bool {
        let time = |body: &Body, pace| self.meet(body, pace).1;
        let keeper = time(&self.keeper, RUSH);
        self.team.iter().all(|body| keeper < time(body, SPRINT))
    }

    fn claim(&mut self) {
        let height = self.ball.at.y;
        self.settle();
        self.holder = Holder::Keeper;
        self.keeper.start(Act::Gather { height });
        self.events.push(Event::Save(true));
    }

    /// Reads a ball coming at the goal and goes to stop it. True once they have committed.
    fn answer(&mut self) -> bool {
        if self.ball.velocity.x < 3.0 || self.ball.out || self.ball.at.x > self.keeper.at.x + 0.1 {
            self.seen = None;
            return false;
        }
        let Some((at, time)) = self.crossing() else {
            self.seen = None;
            return false;
        };
        let seen = self.seen.get_or_insert(0.0);
        *seen += STEP;
        if *seen < self.read.delay {
            // Not yet read: they hold their ground.
            self.keeper.go(Vec2::ZERO, 13.0, 0.0);
            return true;
        }
        // The nearer it is, the better they judge it.
        let gap = at.z + self.read.astray * (time * 2.5).min(1.0) - self.keeper.at.y;
        let limit = stretch(at.y) * self.read.effort;
        // Up to a high one or down to a low one takes a while too.
        let climb = (at.y - 0.75).abs();
        let need = dive_time(gap.abs() - GLOVES, limit).max(dive_time(climb - GLOVES, climb));
        if gap.abs() < 0.34 {
            if time < 0.16 {
                self.keeper.start(Act::Gather { height: at.y });
            } else {
                self.keeper.go(
                    Vec2::new(0.0, (gap * 9.0).clamp(-SHUFFLE, SHUFFLE)),
                    16.0,
                    0.0,
                );
            }
        } else if time > need + 0.06 {
            // Time enough to step across first.
            self.keeper
                .go(Vec2::new(0.0, gap.signum() * SHUFFLE), 16.0, 0.0);
        } else {
            self.keeper.heading = Vec2::NEG_X;
            self.keeper.start(Act::Dive(Dive {
                from: self.keeper.at.y,
                gap,
                height: at.y.clamp(0.22, 1.75),
                limit,
            }));
        }
        true
    }

    /// Where the ball will pass the keeper on its way to the goal, and when.
    fn crossing(&self) -> Option<(Vec3, f32)> {
        let mut ball = self.ball;
        let line = self.keeper.at.x - 0.15;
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
        if self.phase != Phase::Play || self.keeper.rest > 0.0 || self.ball.at.x > HALF.x {
            return;
        }
        let shape = self.shape();
        let gloves = self.gloves().1;
        let reach = GLOVES + RADIUS;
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
        let clean = hit.distance(gloves) < reach || speed < HOLDS * 0.7;
        self.seen = None;
        self.bound = None;
        self.waiting = None;
        self.aim = None;
        if speed < HOLDS && clean {
            self.holder = Holder::Keeper;
            if !matches!(self.keeper.act, Act::Dive(_)) {
                self.keeper.start(Act::Gather { height: hit.y });
            }
            self.events.push(Event::Save(true));
            return;
        }
        // Pushed away, wide of the goal where they can.
        let side = match self.keeper.act {
            Act::Dive(dive) => dive.gap.signum(),
            _ if hit.z.abs() > 0.3 => hit.z.signum(),
            _ => self.stray().signum(),
        };
        let (up, out) = (self.roll(), self.roll());
        self.ball.at = hit;
        self.ball.velocity = Vec3::new(
            -(1.6 + speed * (0.10 + 0.14 * out)),
            1.0 + 2.2 * up,
            side * (2.2 + speed * 0.16),
        );
        self.ball.spin *= 0.3;
        self.keeper.rest = 0.5;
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
        let mut play = Play::new(seed);
        let heading = (field::goal() - from).normalize();
        play.team[0] = Body::standing(from, heading);
        play.team[1] = Body::standing(Vec2::new(from.x - 6.0, -from.y), heading);
        play.keeper.at = field::goal() - heading * 1.8;
        play.ball = Ball::resting(from + heading * 0.45);
        play
    }

    /// Holds `input` until `done`, and says whether it ever was.
    fn hold(play: &mut Play, input: Input, seconds: f32, done: impl Fn(&Play) -> bool) -> bool {
        for _ in 0..(seconds / STEP) as usize {
            play.step(input);
            if done(play) {
                return true;
            }
        }
        false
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
    fn a_pass_finds_the_teammate_and_hands_them_over() {
        let mut play = Play::new(3);
        let run = Input {
            way: Vec2::X,
            ..Input::default()
        };
        assert!(!hold(&mut play, run, 0.8, |play| !play.events.is_empty()));
        let pass = Input { pass: true, ..run };
        assert!(hold(&mut play, pass, 0.2, happened(Event::Pass)));
        assert_eq!((play.lead, play.holder), (1, Holder::Nobody));
        assert!(hold(&mut play, run, 2.0, happened(Event::Control)));
        assert_eq!((play.lead, play.holder), (1, Holder::Feet(1)));
    }

    #[test]
    fn gold_into_the_corner_beats_the_keeper() {
        for seed in 1..=40 {
            for steer in [-1.0, 1.0] {
                let mut play = facing_goal(seed, Vec2::new(5.5, 1.0));
                shoot(&mut play, 0.75, steer);
                let none = Input::default();
                assert!(hold(&mut play, none, 1.5, happened(Event::Goal)), "{seed}");
                assert_eq!((play.goals, play.shots), (1, 1));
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
                            play.keeper.at.y = -play.keeper.at.y;
                        }
                        shoot(&mut play, 0.75, 0.0);
                        let none = Input::default();
                        goals += u32::from(hold(&mut play, none, 1.5, happened(Event::Goal)));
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
                hold(&mut play, none, 1.5, happened(Event::Goal))
            })
            .count();
        assert!((10..=50).contains(&goals), "{goals} of 60");
    }

    #[test]
    fn the_star_starts_in_the_corner_with_more_room() {
        let star = |from: Vec2, keeper: Option<Vec2>| {
            let mut play = facing_goal(2, from);
            play.keeper.at = keeper.unwrap_or(play.keeper.at);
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
            let mut play = Play::new(1);
            let from = play.keeper.at.y;
            let dive = Dive {
                from,
                gap,
                height,
                limit: STRETCH,
            };
            play.keeper.start(Act::Dive(dive));
            let mut last = 0.0;
            while let Act::Dive(dive) = play.keeper.act {
                let since = play.keeper.since;
                let drawn = play.keeper.at.y + SPAN * Dive::stretched(since) * gap.signum();
                let gloves = play.gloves().1;
                assert!((drawn - gloves.z).abs() < 0.13, "{gap} {since}");
                let lift = dive.lift(since);
                assert!((RAISED.0..=RAISED.1).contains(&lift) && dive.pose(since) >= last);
                last = dive.pose(since);
                play.keeper.since += STEP;
                play.keep();
            }
            assert!((last - DOWN).abs() < 0.03, "{last}");
            assert!((play.keeper.at.y - from).abs() < 1.0);
        }
    }

    #[test]
    fn a_scuffed_shot_is_held_and_thrown_back() {
        let mut play = facing_goal(5, Vec2::new(2.0, 0.0));
        shoot(&mut play, 0.2, 0.0);
        let none = Input::default();
        assert!(hold(&mut play, none, 2.5, happened(Event::Save(true))));
        assert_eq!(play.holder, Holder::Keeper);
        assert!(hold(&mut play, none, 4.0, happened(Event::Throw)));
        assert!(hold(&mut play, none, 4.0, happened(Event::Control)));
        assert_eq!(play.holder, Holder::Feet(play.lead));
        assert_eq!(play.goals, 0);
    }

    #[test]
    fn a_goal_counts_once_and_play_starts_again() {
        let mut play = facing_goal(8, Vec2::new(6.0, 1.0));
        shoot(&mut play, 0.75, -1.0);
        let none = Input::default();
        assert!(hold(&mut play, none, 1.5, happened(Event::Goal)));
        let again = |play: &Play| play.phase == Phase::Play;
        assert!(hold(&mut play, none, CHEERS + 0.5, again));
        assert_eq!((play.goals, play.holder), (1, Holder::Feet(0)));
        assert!(play.ball.at.x < 0.0);
    }

    #[test]
    fn a_shot_held_too_long_goes_off_and_over() {
        let mut over = 0;
        for seed in 1..=20 {
            let mut play = facing_goal(seed, Vec2::new(3.0, 0.0));
            let shoot = Input {
                shoot: true,
                ..Input::default()
            };
            let late = happened(Event::Shot(Timing::Late));
            assert!(hold(&mut play, shoot, 2.0, late));
            if hold(&mut play, Input::default(), 1.5, happened(Event::Out)) {
                over += 1;
                // The keeper has a fresh ball and play goes on.
                assert!(hold(
                    &mut play,
                    Input::default(),
                    4.0,
                    happened(Event::Throw)
                ));
            }
        }
        assert!(over > 10, "{over} of 20 went over");
    }

    #[test]
    fn a_shot_let_go_before_the_pass_arrives_is_struck_first_time() {
        let mut play = facing_goal(4, Vec2::new(5.0, 4.0));
        play.team[1].at = Vec2::new(8.0, -3.5);
        let pass = Input {
            pass: true,
            ..Input::default()
        };
        assert!(hold(&mut play, pass, 0.3, happened(Event::Pass)));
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
            hold(&mut play, input, 0.9, |_| false);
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
            let mut play = Play::new(seed);
            let mut dice = Play::new(seed * 77);
            let (mut input, mut lying) = (Input::default(), 0.0);
            for _ in 0..(90.0 / STEP) as usize {
                if dice.roll() < 0.08 {
                    let way = Vec2::new(dice.roll(), dice.roll()) * 3.0;
                    input.way = way.floor() - Vec2::ONE;
                }
                input.pass ^= dice.roll() < 0.05;
                input.shoot ^= dice.roll() < 0.05;
                input.sprint ^= dice.roll() < 0.02;
                let before = play.ball.at;
                play.step(input);
                let idle = play.holder == Holder::Nobody && play.ball.at == before;
                lying = if idle { lying + STEP } else { 0.0 };
                assert!(lying < 12.0, "seed {seed}: {:?}", play.ball);
                assert!(play.ball.at.length() < 80.0, "{:?}", play.ball);
                for body in play.team.iter().chain([&play.keeper]) {
                    assert!((body.heading.length() - 1.0).abs() < 0.001, "{body:?}");
                    let kept = field::keep_in(body.at, GIRTH);
                    assert!(kept.distance(body.at) < 0.001, "{body:?}");
                }
            }
            assert!(play.shots > 0);
        }
    }
}
