//! Showing off: dashes, taunts, what the scorers do after a goal and how the others take it.

use bevy::math::Vec2;

use super::{
    ALL, Act, Body, Event, FIVE, HOME, Holder, Input, Phase, Play, Power, STEP, keeps, outfield,
    side,
};

/// How fast a dash goes, for how long, and until the next.
const DASH: f32 = 11.0;
pub(crate) const DASH_TIME: f32 = 0.24;
const DASH_AGAIN: f32 = 1.4;
/// How long a taunt takes.
pub(crate) const TAUNT_TIME: f32 = 1.15;
/// How near somebody must be for a taunt to count, and how long it puts a spring in the step.
const WATCHED: f32 = 6.0;
const SPRING: f32 = 4.0;
/// How long the scorers run before they begin, and how long after them at most the last joins in.
const RUN_OFF: f32 = 1.1;
const LATEST: f32 = 0.9;

/// Something acted out on the spot. The clips follow the same order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Mime {
    // After a goal.
    Knees,
    Robot,
    Chicken,
    /// All in one boat.
    Row,
    Flip,
    /// Rocking a baby.
    Baby,
    Floss,
    /// Asleep, that was so easy.
    Nap,
    Bow,
    // At somebody.
    Laugh,
    Beckon,
    Kiss,
    /// The behind, at whoever is nearest.
    Wiggle,
    // Taking it badly.
    Despair,
    Stomp,
    /// On their knees, beating the ground.
    Pound,
}

impl Mime {
    #[cfg(test)]
    pub(crate) const ALL: [Self; 16] = [
        Self::Knees,
        Self::Robot,
        Self::Chicken,
        Self::Row,
        Self::Flip,
        Self::Baby,
        Self::Floss,
        Self::Nap,
        Self::Bow,
        Self::Laugh,
        Self::Beckon,
        Self::Kiss,
        Self::Wiggle,
        Self::Despair,
        Self::Stomp,
        Self::Pound,
    ];
    /// What the player's side does after a goal.
    const PARTIES: [Self; 9] = [
        Self::Knees,
        Self::Robot,
        Self::Chicken,
        Self::Row,
        Self::Flip,
        Self::Baby,
        Self::Floss,
        Self::Nap,
        Self::Bow,
    ];
    /// The town rubs it in.
    const GLOATS: [Self; 6] = [
        Self::Laugh,
        Self::Chicken,
        Self::Nap,
        Self::Wiggle,
        Self::Floss,
        Self::Bow,
    ];
    const TAUNTS: [Self; 4] = [Self::Beckon, Self::Kiss, Self::Wiggle, Self::Laugh];
    const SULKS: [Self; 3] = [Self::Despair, Self::Stomp, Self::Pound];
}

impl Play {
    fn pick(&mut self, from: &[Mime]) -> Mime {
        let last = self.party;
        let index = (self.roll() * from.len() as f32) as usize % from.len();
        // Never the same twice running.
        if from[index] == last {
            from[(index + 1) % from.len()]
        } else {
            from[index]
        }
    }

    /// What this side will do about the goal it has just scored.
    pub(super) fn pick_party(&mut self, by: usize) {
        self.party = if by == HOME {
            self.pick(&Mime::PARTIES)
        } else {
            self.pick(&Mime::GLOATS)
        };
    }

    /// Off like a shot, `way` or straight on. Nobody gets the ball off them meanwhile.
    pub(super) fn dash(&mut self, who: usize, way: Vec2) {
        let body = &mut self.bodies[who];
        body.heading = way.normalize_or(body.heading);
        body.velocity = body.heading * DASH;
        body.wind = DASH_AGAIN;
        body.start(Act::Dash);
        if self.holder == Holder::Feet(who) {
            self.safe = self.safe.max(DASH_TIME + 0.08);
        }
        self.events.push(Event::Dash(who));
    }

    pub(super) fn dashing(body: &mut Body, haste: f32) {
        body.go(body.heading * DASH * haste.min(1.1), 90.0, 0.0);
    }

    /// The nearest outfield player of the other side.
    fn rival(&self, who: usize) -> Vec2 {
        let at = self.bodies[who].at;
        outfield(1 - side(who))
            .map(|other| self.bodies[other].at)
            .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
            .unwrap_or(at + Vec2::Y)
    }

    pub(super) fn taunt(&mut self, who: usize) {
        let mime = self.pick(&Mime::TAUNTS);
        self.party = mime;
        self.act_out(who, mime);
    }

    fn act_out(&mut self, who: usize, mime: Mime) {
        let toward = self.rival(who) - self.bodies[who].at;
        let toward = if mime == Mime::Wiggle {
            -toward
        } else {
            toward
        };
        let body = &mut self.bodies[who];
        body.heading = toward.normalize_or(body.heading);
        body.start(Act::Mime(mime));
        self.events.push(Event::Taunt(who));
    }

    /// Got to the end of a taunt with the ball still theirs and somebody there to see it.
    pub(super) fn taunted(&mut self, who: usize) {
        let near = self.rival(who).distance(self.bodies[who].at) < WATCHED;
        if self.holder != Holder::Feet(who) || !near {
            return;
        }
        let mine = side(who);
        let left = &mut self.powers[mine][Power::Boots as usize];
        *left = left.max(SPRING);
        self.bodies[who].wind = 0.0;
        self.events.push(Event::ShowOff(mine));
    }

    /// The player's side put it over: the nearest of the others finds that funny.
    pub(super) fn mock(&mut self) {
        if side(self.shot.who) != HOME || self.touched != HOME {
            return;
        }
        let at = self.bodies[self.shot.who].at;
        let far = |who: &usize| self.bodies[*who].at.distance(at);
        let nearest = outfield(1 - HOME).min_by(|a, b| far(a).total_cmp(&far(b)));
        if let Some(who) = nearest.filter(|&who| self.bodies[who].act == Act::Move) {
            self.act_out(who, Mime::Laugh);
        }
    }

    /// The scorers run toward the camera, get into place and do their piece together. The others
    /// sulk. Asked for another, they change to that.
    pub(super) fn cheer(&mut self, scorer: usize, since: f32, input: Input) {
        if since < 0.25 {
            self.move_all(Input::default());
            return;
        }
        let by = side(scorer);
        if since < 0.25 + STEP {
            // Whatever they were acting out before the ball went in is over.
            for body in &mut self.bodies {
                if matches!(body.act, Act::Mime(_)) {
                    body.start(Act::Move);
                }
            }
        }
        if input.taunt && !self.was.taunt && by == HOME && since > RUN_OFF {
            self.pick_party(by);
            // With all the time there was for the first, and the others back to their places.
            self.phase = Phase::Goal(scorer, RUN_OFF + STEP);
            for who in outfield(by) {
                self.bodies[who].start(if who == scorer {
                    Act::Mime(self.party)
                } else {
                    Act::Cheer
                });
            }
        }
        for who in 0..ALL {
            if keeps(who) {
                continue;
            }
            // Down from a bicycle kick first.
            let body = &mut self.bodies[who];
            let busy = !matches!(body.act, Act::Move | Act::Cheer | Act::Mime(_));
            if busy && body.since < body.act.lasts() {
                body.go(body.velocity * 0.86, 14.0, 0.0);
            } else if side(who) == by {
                self.party_on(who, scorer, since);
            } else {
                self.sulk(who, since);
            }
        }
    }

    fn party_on(&mut self, who: usize, scorer: usize, since: f32) {
        let party = self.party;
        let turn = if side(scorer) == HOME { 1.0 } else { -1.0 };
        let star = self.bodies[scorer].at;
        // The scorer to the front, near the corner; the rest beside and behind.
        let spot = if who == scorer {
            Vec2::new(8.0 * turn, 3.4)
        } else {
            let mates = outfield(side(who)).filter(|&mate| mate != scorer);
            let mate = 1 + mates.take_while(|&mate| mate != who).count();
            let place = match (party, mate) {
                (Mime::Row, mate) => Vec2::new(-0.85 * mate as f32, 0.0),
                (_, 1) => Vec2::new(-1.35, -0.45),
                (_, 2) => Vec2::new(1.35, -0.45),
                _ => Vec2::new(0.0, -1.3),
            };
            star + place
        };
        let body = &mut self.bodies[who];
        match body.act {
            Act::Mime(_) => {
                // On their knees they slide to a stop.
                let slides = party == Mime::Knees;
                let keep = if slides { 0.965 } else { 0.7 };
                body.go(body.velocity * keep, 60.0, 0.0);
                if !slides || body.velocity.length() < 1.0 {
                    body.face(Self::faces(party), 9.0);
                }
            }
            Act::Cheer => {
                let gap = spot - body.at;
                let there = gap.length() < 0.35;
                let time = self.bodies[scorer].since;
                let began = matches!(self.bodies[scorer].act, Act::Mime(_));
                let ready = if who == scorer {
                    since > RUN_OFF
                } else {
                    began && (there || time > LATEST)
                };
                let body = &mut self.bodies[who];
                if ready {
                    body.start(Act::Mime(party));
                    if who != scorer {
                        // In step with the one who began it.
                        body.since = time;
                    }
                    return;
                }
                let pace = if there { 0.0 } else { 5.2 };
                body.go(gap.normalize_or_zero() * pace, 22.0, 10.0);
            }
            _ => body.start(Act::Cheer),
        }
    }

    /// To the camera, but a boat is seen from its side.
    fn faces(party: Mime) -> Vec2 {
        match party {
            Mime::Row => Vec2::X,
            Mime::Wiggle => Vec2::NEG_Y,
            _ => Vec2::Y,
        }
    }

    fn sulk(&mut self, who: usize, since: f32) {
        let mime = Mime::SULKS[(who + self.goals.iter().sum::<u32>() as usize) % 3];
        let body = &mut self.bodies[who];
        body.go(body.velocity * 0.8, 30.0, 0.0);
        body.face(Vec2::Y, 5.0);
        // Not all of them take it in at the same moment.
        if since > 0.5 + 0.12 * (who % FIVE) as f32 && !matches!(body.act, Act::Mime(_)) {
            body.start(Act::Mime(mime));
        }
    }

    /// The end of a match: the winners dance and the losers do not.
    pub(super) fn farewell(&mut self) {
        let [ours, theirs] = self.goals;
        if ours == theirs {
            return;
        }
        let won = usize::from(theirs > ours);
        self.pick_party(won);
        for who in (0..ALL).filter(|&who| !keeps(who)) {
            let mime = if side(who) == won {
                self.party
            } else {
                Mime::SULKS[who % 3]
            };
            self.bodies[who].start(Act::Mime(mime));
            self.bodies[who].heading = Self::faces(mime);
        }
    }

    /// How much of the wait for the next dash is over for the one being played.
    pub(crate) fn breath(&self) -> f32 {
        1.0 - (self.bodies[self.lead].wind / DASH_AGAIN).clamp(0.0, 1.0)
    }

    pub(super) fn breathe(&mut self) {
        for body in &mut self.bodies {
            body.wind = (body.wind - STEP).max(0.0);
        }
    }

    pub(super) fn may_dash(&self, who: usize) -> bool {
        let body = &self.bodies[who];
        body.wind == 0.0 && body.act == Act::Move
    }
}
