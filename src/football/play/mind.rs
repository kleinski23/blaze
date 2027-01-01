//! Those nobody is playing: where they run, whom they mark, and what they do with the ball. All
//! of it is thought out from the end their own side attacks from, so both sides think alike and
//! only their skill differs.

use bevy::math::{Vec2, Vec3Swizzles};

use super::{
    AWAY, Act, HOME, Holder, JOG, Play, SPRINT, STEP, Style, Timing, Trick, Waiting, What, keeps,
    outfield, side,
};
use crate::football::field::{self, HALF};

/// How hard the other side plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Level {
    Easy,
    #[default]
    Normal,
    Hard,
    Legend,
}

impl Level {
    pub(crate) const ALL: [Self; 4] = [Self::Easy, Self::Normal, Self::Hard, Self::Legend];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Easy => "Easy",
            Self::Normal => "Normal",
            Self::Hard => "Hard",
            Self::Legend => "Legend",
        }
    }

    /// How often one of the town goes for a trick.
    pub(super) fn falls_for(self) -> f32 {
        match self {
            Self::Easy => 0.95,
            Self::Normal => 0.80,
            Self::Hard => 0.65,
            Self::Legend => 0.50,
        }
    }

    pub(super) fn skill(self) -> Skill {
        match self {
            Self::Easy => Skill {
                pace: 0.84,
                think: 0.70,
                steal: 0.55,
                eager: 0.25,
                slide: 0.0,
                gold: 0.05,
                good: 0.42,
                astray: 1.5,
                range: 7.0,
                flair: 0.0,
                keeper: -0.35,
            },
            Self::Normal => Skill {
                pace: 0.93,
                think: 0.45,
                steal: 1.15,
                eager: 0.46,
                slide: 0.08,
                gold: 0.12,
                good: 0.60,
                astray: 0.7,
                range: 8.5,
                flair: 0.08,
                keeper: 0.0,
            },
            Self::Hard => Skill {
                pace: 0.98,
                think: 0.32,
                steal: 1.8,
                eager: 0.75,
                slide: 0.25,
                gold: 0.20,
                good: 0.75,
                astray: 0.4,
                range: 9.0,
                flair: 0.3,
                keeper: 0.2,
            },
            Self::Legend => Skill {
                pace: 1.04,
                think: 0.22,
                steal: 2.6,
                eager: 0.95,
                slide: 0.45,
                gold: 0.32,
                good: 0.88,
                astray: 0.2,
                range: 10.0,
                flair: 0.6,
                keeper: 0.35,
            },
        }
    }
}

/// What tells a good player from a poor one.
#[derive(Clone, Copy, Debug)]
pub(super) struct Skill {
    /// How fast they run, against the one being played.
    pub(super) pace: f32,
    /// How long they take to make up their mind on the ball.
    think: f32,
    /// How often in a second beside the ball they win it, and how eagerly they slide for it.
    pub(super) steal: f32,
    /// How much of the time they step in for it, and do not hang off.
    pub(super) eager: f32,
    slide: f32,
    /// How many of their shots are perfect, and how many at least good.
    gold: f32,
    good: f32,
    /// How far off their passes go.
    pub(super) astray: f32,
    /// How far out they shoot from.
    range: f32,
    /// How fond they are of tricks.
    flair: f32,
    /// How much sharper their keeper is than usual.
    pub(super) keeper: f32,
}

/// The player's own teammates are the same however hard the others play.
const MATES: Skill = Skill {
    pace: 1.0,
    think: 0.3,
    steal: 1.5,
    eager: 0.8,
    slide: 0.0,
    gold: 0.3,
    good: 0.8,
    astray: 0.25,
    range: 9.0,
    flair: 0.0,
    keeper: 0.45,
};

/// How near an opponent is felt.
const PRESSED: f32 = 1.9;
/// How near the ball those who are not after it come.
const ROOM: f32 = 2.9;

impl Play {
    pub(super) fn skill(&self, side: usize) -> Skill {
        if side == HOME {
            MATES
        } else {
            let mut skill = self.level.skill();
            match self.tactic {
                super::Tactic::Balanced => {}
                super::Tactic::Press => {
                    skill.eager = (skill.eager + 0.12).min(1.0);
                    skill.think *= 0.85;
                }
                super::Tactic::Counter => {
                    skill.slide += 0.12;
                    skill.range += 1.2;
                }
                super::Tactic::Possession => {
                    skill.flair += 0.2;
                    skill.astray *= 0.65;
                }
            }
            skill
        }
    }

    /// How far from `at` the nearest outfield player of `side` is.
    pub(super) fn room(&self, side: usize, at: Vec2) -> f32 {
        outfield(side)
            .map(|who| self.bodies[who].at.distance(at))
            .fold(f32::MAX, f32::min)
    }

    /// How far the way from one place to another keeps from everyone on `side`.
    pub(super) fn lane(&self, side: usize, from: Vec2, to: Vec2) -> f32 {
        let along = to - from;
        outfield(side)
            .map(|who| {
                let gap = self.bodies[who].at - from;
                let share = gap.dot(along) / along.length_squared().max(0.01);
                if share < 0.05 {
                    return 9.0;
                }
                (gap - along * share.min(1.0)).length()
            })
            .fold(9.0, f32::min)
    }

    /// Closest approach while the ball travels. Extrapolate only the first few
    /// strides, since a defender can change direction once the pass is played.
    fn passing_room(&self, other: usize, from: Vec2, to: Vec2) -> f32 {
        let path = to - from;
        let speed = super::ball::roll_speed(path.length(), super::ARRIVAL).min(15.0);
        let travel = path.length() * 2.0 / (speed + super::ARRIVAL);
        outfield(other)
            .map(|who| {
                let marker = &self.bodies[who];
                let gap = marker.at - from;
                let horizon = (0.48 / travel.max(0.01)).min(1.0);
                let separation = |delta: Vec2, motion: Vec2, start: f32, end: f32| {
                    let t =
                        (delta.dot(motion) / motion.length_squared().max(0.01)).clamp(start, end);
                    (delta - motion * t).length()
                };
                let step = marker.velocity * travel;
                let moving = separation(gap, path - step, 0.0, horizon);
                moving.min(separation(gap + step * horizon, path, horizon, 1.0))
            })
            .fold(9.0, f32::min)
    }

    fn run_in_behind(&self, who: usize, mate: usize) -> bool {
        let runner = &self.bodies[mate];
        let from = self.ball.spot();
        let target = super::through_target(runner, 0.0);
        let other = 1 - side(who);
        runner.velocity.x > 1.6
            && runner.at.x > from.x
            && target.x > runner.at.x + 2.0
            && self.passing_room(other, from, target) > 1.1
            && self.room(other, target) > runner.at.distance(target) + 0.5
    }

    /// Who on each side goes to the ball. They change only for someone clearly nearer.
    pub(super) fn send_pressers(&mut self) {
        let ball = self.ball.spot() + (self.ball.velocity.xz() * 0.22).clamp_length_max(2.0);
        for side in [HOME, AWAY] {
            let now = self.presser[side];
            let far = |who: usize| {
                let bias = if who == now { 0.8 } else { 0.0 };
                self.bodies[who].at.distance(ball) - bias
            };
            let nearest = outfield(side).min_by(|&a, &b| far(a).total_cmp(&far(b)));
            self.presser[side] = nearest.unwrap_or(now);
        }
    }

    /// Someone nobody plays has the ball: they shoot, pass, turn past somebody, or run on.
    pub(super) fn think(&mut self) {
        let Holder::Feet(who) = self.holder else {
            return;
        };
        if side(who) == HOME
            || self.training.is_some()
            || self.kick.is_some()
            || self.bodies[who].act != Act::Move
        {
            return;
        }
        self.mull += STEP;
        let mine = side(who);
        let skill = self.skill(mine);
        if self.mull < skill.think {
            return;
        }
        self.mull = 0.0;
        self.facing(mine, |play| play.decide(who));
    }

    fn decide(&mut self, who: usize) {
        let (mine, other) = (side(who), 1 - side(who));
        let skill = self.skill(mine);
        let at = self.bodies[who].at;
        let far = at.distance(field::goal());
        let pressed = self.room(other, at);
        let sight = self.lane(other, self.ball.spot(), field::goal());
        let square = (HALF.x - at.x) > at.y.abs() * 0.45;
        let mut eager = if far < skill.range * 0.62 { 0.55 } else { 0.2 };
        if self.tactic == super::Tactic::Possession {
            eager *= 0.65;
        }
        if self.tactic == super::Tactic::Counter && far < 8.0 {
            eager *= 1.3;
        }
        if far < skill.range && square && sight > 0.45 && self.roll() < eager {
            let (timing, star) = self.pick_shot(skill);
            let knuckle = far > 7.0 && self.roll() < skill.flair * 0.7;
            let style = if knuckle { Style::Knuckle } else { Style::Curl };
            self.shoot(who, timing, star, style);
            return;
        }
        // The best of the others, by how far on they are and how much room they have.
        let worth = |mate: usize| {
            let spot = self.lead_pass(self.ball.spot(), &self.bodies[mate], 0.0);
            let on = (at.distance(field::goal()) - spot.distance(field::goal())).clamp(-4.0, 8.0);
            let room = self.room(other, spot).min(4.0);
            let clear = self.passing_room(other, self.ball.spot(), spot).min(1.5);
            let near = if at.distance(spot) < 2.5 { 3.0 } else { 0.0 };
            on * 0.3 + room * 0.5 + clear * 1.4 - near - if clear < 0.65 { 2.6 } else { 0.0 }
        };
        let best = outfield(mine)
            .filter(|&mate| mate != who)
            .max_by(|&a, &b| worth(a).total_cmp(&worth(b)));
        let Some(best) = best else { return };
        let (value, spot) = (worth(best), self.bodies[best].at);
        let hurried = pressed < PRESSED;
        if hurried && self.flair == 0.0 {
            let fancy = self.roll() / 0.35;
            if fancy < skill.flair {
                let trick = if fancy < skill.flair * 0.5 {
                    Trick::Scissors
                } else {
                    Trick::Spin
                };
                self.perform(who, trick, Vec2::ZERO);
                return;
            }
        }
        if hurried && self.may_dash(who) && self.roll() < skill.flair * 0.3 {
            self.dash(who, self.dribble(who));
            return;
        }
        // In front and with nobody near, they let it be known.
        let ahead = self.goals[mine] > self.goals[other];
        if ahead && pressed > 4.5 && self.roll() < skill.flair * 0.12 {
            self.taunt(who);
            return;
        }
        let threshold = if self.tactic == super::Tactic::Possession {
            3.0
        } else {
            3.9
        };
        let wanted = (hurried && value > 1.6) || (value > threshold && self.roll() < 0.4);
        if !wanted {
            return;
        }
        // Over the top to someone in front of goal, for them to meet in the air.
        let ahead = spot.distance(field::goal()) < 8.0 && at.distance(spot) > 4.5;
        let through = self.run_in_behind(who, best);
        let lob = !through && ahead && self.roll() < skill.flair;
        let what = if through {
            What::Through(best)
        } else if lob {
            What::Lob(best)
        } else {
            What::Pass(best)
        };
        self.kick_to(who, what, 0.0);
        if lob {
            let (timing, star) = self.pick_shot(skill);
            let trick = self.roll() < skill.flair * 0.6;
            self.waiting = Some(Waiting {
                curve: false,
                drive: false,
                who: best,
                timing,
                star,
                trick,
            });
        }
    }

    fn pick_shot(&mut self, skill: Skill) -> (Timing, f32) {
        let luck = self.roll();
        let timing = if luck < skill.gold {
            Timing::Gold
        } else if luck < skill.good {
            Timing::Good
        } else if self.roll() < 0.5 {
            Timing::Early
        } else {
            Timing::Late
        };
        (timing, self.open_corner() * (0.75 + 0.25 * self.roll()))
    }

    /// The way someone nobody plays runs with the ball: at the goal, round whoever is in it.
    pub(super) fn dribble(&self, who: usize) -> Vec2 {
        let at = self.bodies[who].at;
        let aim = field::goal() - Vec2::X * 1.5;
        let on = (aim - at).normalize_or(Vec2::X);
        let mut way = on;
        for other in outfield(1 - side(who)) {
            let gap = self.bodies[other].at - at;
            let far = gap.length();
            if far > 3.2 || gap.dot(on) < -0.4 {
                continue;
            }
            // Past them on the side they are not.
            let aside = if on.perp_dot(gap) > 0.0 {
                -on.perp()
            } else {
                on.perp()
            };
            way += aside * (3.2 - far) * 0.55;
        }
        // Not along the boards.
        way.y -= (at.y.abs() - (HALF.y - 1.4)).max(0.0) * at.y.signum() * 1.5;
        way.normalize_or(on)
    }

    /// Where someone without the ball should be, and how fast to get there.
    pub(super) fn post(&self, who: usize) -> (Vec2, f32) {
        let mine = side(who);
        let ball = self.ball.spot();
        let ours = match self.holder {
            Holder::Feet(holder) => side(holder) == mine,
            Holder::Hands(holder) => holder == mine,
            Holder::Nobody => self.bound.map_or(self.touched, side) == mine,
        };
        let loose = self.holder == Holder::Nobody && self.bound.is_none();
        if loose && self.seen.iter().all(Option::is_none) && self.fetches(who) {
            return (self.meet(&self.bodies[who], SPRINT).0, SPRINT);
        }
        let (spot, pace) = if ours {
            self.support(who, ball)
        } else {
            self.defend(who, ball)
        };
        let idle = self.presser[mine] != who && mine == AWAY && self.skill(mine).flair > 0.2;
        match self.pad_near(who) {
            Some(pad) if idle => (pad, SPRINT),
            _ => (spot, pace),
        }
    }

    /// Whether they are the one of their side to go for a loose ball.
    fn fetches(&self, who: usize) -> bool {
        let time = |who: usize| self.meet(&self.bodies[who], SPRINT).1;
        let mine = time(who);
        outfield(side(who)).all(|mate| mate == who || (time(mate), mate) > (mine, who))
    }

    /// Room ahead of the ball and to both sides of it, with one always behind.
    fn support(&self, who: usize, ball: Vec2) -> (Vec2, f32) {
        if let Some((runner, at, _)) = self.called
            && runner == who
        {
            return (at, SPRINT);
        }
        // Nearer the goal the wings come inside, for a ball across it.
        let near = ((ball.x - 2.0) / 7.0).clamp(0.0, 1.0);
        let lean = if ball.y > 0.0 { -1.0 } else { 1.0 };
        let mut spot = match who % 5 {
            0 => Vec2::new(ball.x + 5.2, lean * 1.6),
            1 => Vec2::new(ball.x + 2.6, -6.4 + 2.8 * near),
            2 => Vec2::new(ball.x + 2.6, 6.4 - 2.8 * near),
            _ => Vec2::new(ball.x - 5.0, ball.y * 0.35),
        };
        if side(who) == AWAY {
            match self.tactic {
                super::Tactic::Counter if who % 5 == 3 => spot.x -= 1.5,
                super::Tactic::Possession if who % 5 != 3 => spot.x -= 1.0,
                _ => {}
            }
        }
        if matches!(self.holder, Holder::Hands(_)) {
            spot = [(4.0, 0.0), (-5.0, -5.8), (-5.0, 5.8), (-7.6, 1.5)][who % 5].into();
        }
        // Off the toes of whoever marks them.
        for other in outfield(1 - side(who)) {
            let gap = spot - self.bodies[other].at;
            let far = gap.length();
            if far < 2.2 {
                spot += gap.normalize_or(Vec2::Y) * (2.2 - far);
            }
        }
        let inside = |p: Vec2| p.clamp(Vec2::new(-10.0, -7.6), Vec2::new(HALF.x - 3.2, 7.6));
        let mut spot = inside(spot);
        // Leave a moving marker's shadow and avoid offering the same lane as a teammate.
        let other = 1 - side(who);
        let spacing = |p: Vec2| {
            outfield(side(who))
                .filter(|&mate| mate != who)
                .map(|mate| p.distance(self.bodies[mate].at))
                .fold(4.0, f32::min)
        };
        if !matches!(self.holder, Holder::Hands(_))
            && (self.passing_room(other, ball, spot) < 0.95 || spacing(spot) < 2.0)
        {
            let across = (spot - ball).normalize_or_zero().perp() * 1.8;
            let score = |p: Vec2| {
                self.passing_room(other, ball, p).min(1.5)
                    + self.room(other, p).min(2.2) * 0.5
                    + spacing(p).min(2.4) * 0.5
            };
            let mut best = score(spot) + 0.35;
            for candidate in [inside(spot + across), inside(spot - across)] {
                let value = score(candidate);
                if value > best {
                    best = value;
                    spot = candidate;
                }
            }
        }
        let pace = if spot.distance(self.bodies[who].at) > 3.5 {
            SPRINT
        } else {
            JOG
        };
        (spot, pace)
    }

    /// One goes to the ball. The others each stand between somebody and the goal.
    fn defend(&self, who: usize, ball: Vec2) -> (Vec2, f32) {
        let own = -field::goal();
        let body = &self.bodies[who];
        let goalside = |at: Vec2, off: f32| at + (own - at).clamp_length_max(off);
        let presser = self.presser[side(who)];
        let held = matches!(self.holder, Holder::Hands(_));
        if who == presser && !held {
            // Behind it they cut the way off first; in front of it they go in.
            let ahead = (ball - body.at).dot(own - ball) < 0.0;
            // Face to face they hang off, then step in.
            let beat = self.clock * 0.55 + (who % 5) as f32 * 0.37;
            let waits = matches!(self.holder, Holder::Feet(_))
                && beat.fract() > self.skill(side(who)).eager;
            let waits = waits && !(side(who) == AWAY && self.tactic == super::Tactic::Press);
            let off = match (ahead, waits) {
                (false, _) => 1.6,
                (true, true) => 1.3,
                (true, false) => 0.25,
            };
            let going = self.ball.velocity.xz() * 0.18;
            return (goalside(ball + going, off), SPRINT);
        }
        // Forward marks back and wing marks wing; whoever has the ball is the presser's.
        let opposite = |who: usize| {
            let place = [3, 2, 1, 0][who % 5];
            (1 - side(who)) * 5 + place
        };
        let mut marked = opposite(who);
        if self.holder == Holder::Feet(marked) {
            marked = opposite(presser);
        }
        let off = if held { 3.4 } else { 1.9 };
        let runner = &self.bodies[marked];
        // Track a run toward goal without being pulled out by a retreating attacker.
        let closing = runner.velocity.dot((own - runner.at).normalize_or_zero());
        let movement = runner.velocity * (closing * 0.06).clamp(0.0, 0.30);
        let spot = goalside(runner.at + movement, off);
        // The last of them stays home.
        let spot = if who % 5 == 3 {
            let cover = goalside(ball, ball.distance(own) * 0.45);
            spot.lerp(cover, 0.5).min(Vec2::new(3.0, 9.0))
        } else {
            spot + (ball - spot) * 0.12
        };
        // One at the ball is enough. The rest leave room about it.
        let gap = spot - ball;
        let spot = ball + gap.normalize_or(own - ball) * gap.length().max(ROOM);
        let pace = if spot.distance(body.at) > 2.5 {
            SPRINT
        } else {
            JOG
        };
        (spot, pace)
    }

    /// Somebody of the other side goes to ground for the ball.
    pub(super) fn lunge(&mut self) {
        let Holder::Feet(holder) = self.holder else {
            return;
        };
        let who = self.presser[1 - side(holder)];
        if who == self.lead || keeps(who) {
            return;
        }
        let skill = self.skill(side(who));
        let body = &self.bodies[who];
        let gap = self.ball.spot() - body.at;
        let near = (1.0..2.1).contains(&gap.length());
        let toward = gap.normalize_or_zero().dot(body.heading) > 0.85;
        if near && toward && body.act == Act::Move && self.roll() < skill.slide * STEP * 1.4 {
            self.slide(who);
        }
    }

    /// The best of the side to give the ball to for a keeper: one with room, and not too near.
    pub(super) fn outlet(&self, side: usize, from: Vec2) -> usize {
        let worth = |who: usize| {
            let at = self.bodies[who].at;
            let near = (5.0 - at.distance(from)).max(0.0);
            let mine = if who == self.lead { 0.8 } else { 0.0 };
            self.room(1 - side, at).min(4.0) + self.passing_room(1 - side, from, at).min(2.0) + mine
                - near * 2.0
        };
        outfield(side)
            .max_by(|&a, &b| worth(a).total_cmp(&worth(b)))
            .unwrap_or(side * 5)
    }

    /// Who a ball sent `way` from `who` is meant for: with more `power`, somebody further off.
    pub(crate) fn target(&self, who: usize, way: Vec2, power: f32) -> usize {
        let from = self.bodies[who].at;
        let way = way.try_normalize().unwrap_or(self.bodies[who].heading);
        let worth = |mate: usize| {
            let gap = self.bodies[mate].at - from;
            let to = self.lead_pass(from, &self.bodies[mate], power);
            let clear = self.passing_room(1 - side(who), from, to).min(1.0);
            gap.normalize_or_zero().dot(way) * 3.0
                + clear * if self.assist { 0.7 } else { 0.0 }
                + gap.length() * (0.17 * power - 0.05)
        };
        outfield(side(who))
            .filter(|&mate| mate != who)
            .max_by(|&a, &b| worth(a).total_cmp(&worth(b)))
            .unwrap_or(who)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rival_clubs_change_decisions_without_speed_bonuses() {
        let mut play = Play::new(4, Level::Normal);
        let ordinary = play.skill(AWAY);
        play.tactic = super::super::Tactic::Press;
        assert!(play.skill(AWAY).eager > ordinary.eager);
        assert_eq!(play.skill(AWAY).pace, ordinary.pace);
        play.tactic = super::super::Tactic::Counter;
        assert!(play.skill(AWAY).slide > ordinary.slide);
        play.tactic = super::super::Tactic::Possession;
        assert!(play.skill(AWAY).astray < ordinary.astray);
        assert_eq!(play.skill(HOME).pace, MATES.pace);
    }
    #[test]
    fn support_moves_out_of_a_teammates_passing_lane() {
        let mut play = Play::new(4, Level::Normal);
        for who in outfield(AWAY) {
            play.bodies[who].at = Vec2::new(12.0, 7.0);
        }
        let ball = Vec2::ZERO;
        play.bodies[2].at = Vec2::new(2.6, -6.4);
        let (spot, _) = play.support(1, ball);
        assert!(spot.distance(play.bodies[2].at) >= 1.7, "{spot}");
        assert!(spot.y < -3.0, "the runner must keep their wing");
        assert!(
            play.support(3, ball).0.x < ball.x,
            "keep a safe outlet behind"
        );
    }

    #[test]
    fn a_crossing_defender_closes_a_pass_before_arriving() {
        let mut play = Play::new(4, Level::Normal);
        for who in outfield(AWAY) {
            play.bodies[who].at = Vec2::new(12.0, 7.0);
        }
        let from = play.ball.spot();
        let to = from + Vec2::X * 9.0;
        play.bodies[5].at = from + Vec2::new(5.0, 1.8);
        assert!(play.passing_room(AWAY, from, to) > 1.5);
        play.bodies[5].velocity = -Vec2::Y * 4.0;
        assert!(play.passing_room(AWAY, from, to) < 0.65);
    }

    #[test]
    fn a_through_ball_needs_a_runner_and_space_to_win_it() {
        let mut play = Play::new(4, Level::Normal);
        for who in outfield(AWAY) {
            play.bodies[who].at = Vec2::new(12.0, 7.0);
        }
        play.bodies[1].at = Vec2::new(2.0, -2.0);
        assert!(!play.run_in_behind(0, 1));
        play.bodies[1].velocity = Vec2::X * 4.0;
        assert!(play.run_in_behind(0, 1));
        play.bodies[5].at = super::super::through_target(&play.bodies[1], 0.0);
        assert!(!play.run_in_behind(0, 1));
    }
}
