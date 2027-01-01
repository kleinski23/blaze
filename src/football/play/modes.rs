//! Human pairs, drills, requested runs, and advantage restarts.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Stats {
    pub(crate) shots: u16,
    pub(crate) saves: u16,
    pub(crate) wins: u16,
    pub(crate) passes: u16,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pair {
    pub(crate) players: [usize; 2],
    pub(super) inputs: [Input; 2],
    pub(super) previous: [Input; 2],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Training {
    pub(crate) kind: usize,
    pub(crate) score: u8,
    pub(crate) attempts: u8,
    pub(crate) technique: Style,
    pub(crate) free_aim: Option<f32>,
    pub(crate) touch: Option<FreeTap>,
    pub(super) flight: f32,
    pub(super) pause: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Advantage {
    pub(super) who: usize,
    pub(super) at: Vec2,
    pub(super) left: f32,
}

impl Play {
    pub(crate) fn two_players(&mut self) {
        self.pair = Some(Pair {
            players: [self.lead, 1],
            inputs: [Input::default(); 2],
            previous: [Input::default(); 2],
        });
    }
    pub(crate) fn second_active(&self) -> bool {
        self.pair
            .is_some_and(|pair| pair.inputs[1] != Input::default())
    }
    pub(crate) fn second_input(&mut self, input: Input) {
        if let Some(pair) = &mut self.pair {
            pair.inputs[1] = input;
        }
    }
    pub(crate) fn human_number(&self, who: usize) -> Option<usize> {
        self.pair
            .and_then(|pair| pair.players.iter().position(|&player| player == who))
            .map(|i| i + 1)
    }
    pub(crate) fn partner(&self) -> Option<usize> {
        self.pair
            .and_then(|pair| pair.players.into_iter().find(|&who| who != self.lead))
    }
    pub(super) fn controlled(&self, who: usize) -> bool {
        who == self.lead || self.human_number(who).is_some()
    }
    pub(super) fn input_for(&self, who: usize, fallback: Input) -> Input {
        self.pair
            .and_then(|pair| {
                pair.players
                    .iter()
                    .position(|&player| player == who)
                    .map(|slot| pair.inputs[slot])
            })
            .unwrap_or(fallback)
    }
    pub(super) fn route_input(&mut self, input: Input) -> Input {
        let Some(mut pair) = self.pair else {
            return input;
        };
        pair.inputs[0] = input;
        let owner = match self.holder {
            Holder::Feet(who) if pair.players.contains(&who) => Some(who),
            _ => self.bound.filter(|who| pair.players.contains(who)),
        };
        if let Some(who) = owner {
            self.lead = who;
        }
        let slot = usize::from(self.lead == pair.players[1]);
        self.was = pair.previous[slot];
        self.pair = Some(pair);
        pair.inputs[slot]
    }
    pub(super) fn partner_actions(&mut self) {
        let Some(pair) = self.pair else { return };
        let slot = usize::from(self.lead == pair.players[0]);
        let (who, input, was) = (pair.players[slot], pair.inputs[slot], pair.previous[slot]);
        if input.run && !was.run {
            self.call_run(who);
        }
        if input.dash && !was.dash && self.may_dash(who) {
            self.dash(who, input.way);
        }
        if self.bodies[who].is_free() && self.may_press() {
            if input.through && !was.through {
                self.slide(who);
            } else if input.shoot && !was.shoot {
                self.poke(who);
            }
        }
        if input.lob && !was.lob && self.holder != Holder::Feet(who) {
            let ball = self.ball.spot();
            let next = outfield(HOME)
                .filter(|candidate| !pair.players.contains(candidate))
                .min_by(|&a, &b| {
                    self.bodies[a]
                        .at
                        .distance_squared(ball)
                        .total_cmp(&self.bodies[b].at.distance_squared(ball))
                });
            if let Some(next) = next
                && let Some(pair) = &mut self.pair
            {
                pair.players[slot] = next;
            }
        }
    }
    pub(crate) fn called_run(&self) -> Option<(usize, Vec2, f32)> {
        self.called
    }
    pub(super) fn call_run(&mut self, who: usize) {
        if !matches!(self.holder, Holder::Feet(holder) if side(holder) == HOME) {
            return;
        }
        let from = self.bodies[who].at;
        let mate = outfield(HOME)
            .filter(|&mate| mate != who && !self.controlled(mate))
            .max_by(|&a, &b| self.bodies[a].at.x.total_cmp(&self.bodies[b].at.x));
        let Some(mate) = mate else { return };
        let start = self.bodies[mate].at;
        let target = field::keep_in(
            start + Vec2::X * 5.0 + Vec2::Y * (start.y - from.y).signum() * 0.8,
            1.3,
        );
        self.called = Some((mate, target, 2.5));
        self.events.push(Event::Run(mate));
    }
    pub(super) fn restart_after_foul(&mut self, input: Input) -> bool {
        if let Some((who, left)) = self.restart {
            self.restart = (left > STEP && input == Input::default()).then_some((who, left - STEP));
            if self.restart.is_some() {
                return true;
            }
        }
        let Some(mut advantage) = self.advantage else {
            return false;
        };
        advantage.left -= STEP;
        if advantage.left <= 0.0 || self.phase != Phase::Play {
            self.advantage = None;
            return false;
        }
        let lost = matches!(self.holder, Holder::Feet(who) if side(who) != side(advantage.who))
            || matches!(self.holder, Holder::Hands(team) if team != side(advantage.who));
        if !lost {
            self.advantage = Some(advantage);
            return false;
        }
        self.settle();
        self.advantage = None;
        let at = field::keep_in(advantage.at, 2.0);
        for other in outfield(1 - side(advantage.who)) {
            let gap = self.bodies[other].at - at;
            if gap.length() < 3.0 {
                self.bodies[other].at = field::keep_in(at + gap.normalize_or(Vec2::Y) * 3.0, GIRTH);
                self.bodies[other].velocity = Vec2::ZERO;
            }
        }
        self.bodies[advantage.who] = Body::standing(
            at,
            Vec2::X
                * if side(advantage.who) == HOME {
                    1.0
                } else {
                    -1.0
                },
        );
        self.ball = Ball::resting(at + self.bodies[advantage.who].heading * 0.4);
        self.take(advantage.who);
        self.safe = 1.0;
        self.restart = Some((advantage.who, 0.7));
        self.events.push(Event::FreeKick(side(advantage.who)));
        true
    }
    pub(super) fn note_stats(&mut self) {
        for event in &self.events {
            match *event {
                Event::Shot(_) => {
                    let row = &mut self.stats[side(self.shot.who)];
                    row.shots = row.shots.saturating_add(1);
                }
                Event::Save(_) => {
                    let row = &mut self.stats[self.touched];
                    row.saves = row.saves.saturating_add(1);
                }
                Event::Steal(team) => {
                    let row = &mut self.stats[team];
                    row.wins = row.wins.saturating_add(1);
                }
                Event::Pass | Event::Lob => {
                    let row = &mut self.stats[self.touched];
                    row.passes = row.passes.saturating_add(1);
                }
                _ => {}
            }
        }
    }
    pub(crate) fn start_training(&mut self, kind: usize) {
        if kind > 3 {
            return;
        }
        self.training = Some(Training {
            kind,
            score: 0,
            attempts: 0,
            technique: Style::Curl,
            free_aim: None,
            touch: None,
            flight: 0.0,
            pause: 0.0,
        });
        self.clock = if kind == 3 { 90.0 } else { 60.0 };
        self.first_to = u32::MAX;
        self.due = f32::MAX;
        self.pads.clear();
        self.reset_training(kind);
    }
    pub(super) fn reset_training(&mut self, kind: usize) {
        self.settle();
        if let Some(drill) = &mut self.training {
            drill.touch = None;
            drill.free_aim = None;
        }
        self.phase = Phase::Play;
        self.fresh = false;
        self.lead = 0;
        self.safe = 0.0;
        for who in 0..ALL {
            self.bodies[who] = Body::standing(
                Vec2::new(-10.0, if side(who) == HOME { -7.0 } else { 7.0 }),
                Vec2::X,
            );
        }
        self.bodies[4] = Body::standing(Vec2::new(-HALF.x + 1.0, 0.0), Vec2::X);
        self.bodies[9] = Body::standing(Vec2::new(HALF.x - 1.2, 0.0), Vec2::NEG_X);
        match kind {
            0 => {
                self.bodies[0] = Body::standing(Vec2::new(5.0, 0.0), Vec2::X);
                self.holder = Holder::Feet(0);
                self.ball = Ball::resting(Vec2::new(5.4, 0.0));
            }
            1 => {
                self.bodies[0] = Body::standing(Vec2::new(-4.0, 0.0), Vec2::X);
                self.bodies[1] = Body::standing(Vec2::new(4.0, -2.0), Vec2::X);
                self.holder = Holder::Feet(0);
                self.ball = Ball::resting(Vec2::new(-3.6, 0.0));
            }
            3 => self.reset_free_kick(),
            _ => {
                self.bodies[0] = Body::standing(Vec2::new(-1.0, 0.0), Vec2::X);
                self.bodies[5] = Body::standing(Vec2::new(1.2, 0.0), Vec2::NEG_X);
                self.holder = Holder::Feet(5);
                self.ball = Ball::resting(Vec2::new(0.8, 0.0));
            }
        }
        self.was = Input::default();
        self.seen = [None; 2];
        self.foresee();
    }
    pub(crate) fn training_target(&self) -> Option<Vec3> {
        let drill = self.training?;
        (drill.kind == 0 || drill.kind == 3).then_some(Vec3::new(
            HALF.x,
            if self.aim.is_some_and(|aim| aim.style() == Style::Drive) {
                0.3
            } else {
                1.1
            },
            if self.target_left() { -1.5 } else { 1.5 },
        ))
    }
    pub(super) fn train(&mut self) {
        let Some(mut drill) = self.training else {
            return;
        };
        if self.phase == Phase::Over {
            return;
        }
        if drill.pause > 0.0 {
            self.clock = (self.clock - STEP).max(0.0);
            drill.pause = (drill.pause - STEP).max(0.0);
            if drill.pause == 0.0 {
                drill.touch = None;
                drill.free_aim = None;
                self.training = Some(drill);
                self.reset_training(drill.kind);
            }
        } else {
            let begun = self.events.iter().any(|event| {
                matches!(
                    (drill.kind, event),
                    (0 | 3, Event::Shot(_))
                        | (1, Event::Pass | Event::Lob)
                        | (2, Event::Slide(0) | Event::Poke)
                )
            });
            if begun && drill.flight == 0.0 {
                drill.attempts += 1;
                drill.flight = STEP;
            }
            let good = match drill.kind {
                0 | 3 => {
                    self.events.contains(&Event::Goal(HOME))
                        && self.ball.at.z * if self.target_left() { -1.0 } else { 1.0 } > 0.7
                }
                1 => self.events.contains(&Event::Control) && self.holder == Holder::Feet(1),
                _ => {
                    self.events.contains(&Event::Steal(HOME))
                        || self.events.contains(&Event::SlideHit)
                }
            };
            let failed = (drill.kind == 3 && self.events.contains(&Event::Block))
                || drill.flight > 2.8
                || self
                    .events
                    .iter()
                    .any(|event| matches!(event, Event::Foul(0) | Event::Goal(_) | Event::Save(_)));
            if good || failed {
                drill.score += u8::from(good);
                drill.pause = 0.7;
                drill.flight = 0.0;
                self.phase = Phase::Play;
                self.settle();
            } else if drill.flight > 0.0 {
                drill.flight += STEP;
            }
        }
        self.goals = [
            u32::from(drill.score),
            u32::from(drill.attempts.saturating_sub(drill.score)),
        ];
        self.training = Some(drill);
        if self.clock <= 0.0 || drill.score >= 5 || (drill.attempts >= 10 && drill.pause > 0.0) {
            self.finish();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_drill_accepts_the_real_buttons_and_resolves_a_trial() {
        for kind in 0..3 {
            let mut play = Play::new(4, Level::Normal);
            play.start_training(kind);
            let input = match kind {
                0 => Input {
                    shoot: true,
                    way: Vec2::NEG_Y,
                    ..Input::default()
                },
                1 => Input {
                    pass: true,
                    ..Input::default()
                },
                _ => Input {
                    through: true,
                    ..Input::default()
                },
            };
            if kind == 0 {
                for _ in 0..21 {
                    play.step(input);
                }
            } else {
                play.step(input);
            }
            for _ in 0..240 {
                play.step(Input::default());
                if play.training.unwrap().pause > 0.0 || play.phase == Phase::Over {
                    break;
                }
            }
            let drill = play.training.unwrap();
            assert!(drill.attempts > 0, "{kind}: trial never began");
            assert_eq!(
                drill.score, 1,
                "{kind}: the drill should be possible with its basic action"
            );
            assert!(play.clock < 60.0 && play.clock > 50.0);
        }
    }
    #[test]
    fn a_drill_times_out_without_awarding_a_point() {
        let mut play = Play::new(4, Level::Normal);
        play.start_training(0);
        for _ in 0..3601 {
            play.step(Input::default());
        }
        assert_eq!(play.phase, Phase::Over);
        assert_eq!(play.training.unwrap().score, 0);
    }
    #[test]
    fn the_second_human_can_charge_and_release_a_shot() {
        let mut play = Play::new(4, Level::Easy);
        play.two_players();
        play.take(1);
        for _ in 0..22 {
            play.second_input(Input {
                shoot: true,
                ..Input::default()
            });
            play.step(Input::default());
        }
        assert!(play.aim.is_some());
        play.second_input(Input::default());
        let mut shot = false;
        for _ in 0..20 {
            play.step(Input::default());
            shot |= play
                .events
                .iter()
                .any(|event| matches!(event, Event::Shot(_)));
        }
        assert!(shot);
        assert_eq!(play.shot.who, 1);
        assert_eq!(play.pair.unwrap().players, [0, 1]);
    }
    #[test]
    fn a_called_run_moves_a_teammate_ahead_and_expires() {
        let mut play = Play::new(4, Level::Normal);
        play.call_run(0);
        let (who, target, _) = play.called.unwrap();
        assert!(target.x > play.bodies[who].at.x);
        for _ in 0..160 {
            play.step(Input::default());
        }
        assert!(play.called.is_none());
    }
    #[test]
    fn both_humans_move_independently_and_remain_distinct_after_a_pass() {
        let mut play = Play::new(4, Level::Easy);
        play.two_players();
        let before = play.bodies;
        for _ in 0..12 {
            play.second_input(Input {
                way: Vec2::Y,
                ..Input::default()
            });
            play.step(Input {
                way: Vec2::NEG_X,
                ..Input::default()
            });
        }
        let pair = play.pair.unwrap();
        assert_ne!(pair.players[0], pair.players[1]);
        assert!(play.bodies[pair.players[0]].at.x < before[0].at.x);
        assert!(play.bodies[pair.players[1]].at.y > before[1].at.y);
        play.send(pair.players[1]);
        assert_eq!(play.pair.unwrap().players, pair.players);
    }
    #[test]
    fn lost_advantage_awards_a_free_kick_and_space_for_the_kicker() {
        let mut play = Play::new(3, Level::Normal);
        play.advantage = Some(Advantage {
            who: 0,
            at: Vec2::ZERO,
            left: 0.8,
        });
        play.holder = Holder::Feet(5);
        assert!(play.restart_after_foul(Input::default()));
        assert_eq!(play.holder, Holder::Feet(0));
        assert!(play.events.contains(&Event::FreeKick(HOME)));
        assert!(outfield(AWAY).all(|who| play.bodies[who].at.length() >= 2.9));
        assert!(!play.restart_after_foul(Input {
            shoot: true,
            ..Input::default()
        }));
    }
    #[test]
    fn drills_reset_without_resetting_the_clock_and_end_at_five() {
        for kind in 0..3 {
            let mut play = Play::new(4, Level::Normal);
            play.start_training(kind);
            assert_eq!(play.clock, 60.0);
            assert!(play.pads.is_empty());
            let mut drill = play.training.unwrap();
            drill.score = 4;
            drill.attempts = 5;
            drill.flight = 0.1;
            play.training = Some(drill);
            play.events = match kind {
                0 => {
                    play.ball.at.z = -1.5;
                    vec![Event::Goal(HOME)]
                }
                1 => {
                    play.holder = Holder::Feet(1);
                    vec![Event::Control]
                }
                _ => vec![Event::SlideHit],
            };
            play.train();
            assert_eq!(play.training.unwrap().score, 5);
            assert_eq!(play.phase, Phase::Over);
        }
    }
}
