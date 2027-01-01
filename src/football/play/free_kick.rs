//! Set pieces on the small pitch: fixed taker, live keeper and a solid, timed wall.
use super::*;

#[derive(Clone, Copy)]
struct Station {
    ball: Vec2,
    count: usize,
    jumps: bool,
    left: bool,
}
const STATIONS: [Station; 5] = [
    Station {
        ball: Vec2::new(2., -4.5),
        count: 2,
        jumps: false,
        left: false,
    },
    Station {
        ball: Vec2::new(0., 5.),
        count: 3,
        jumps: true,
        left: true,
    },
    Station {
        ball: Vec2::new(-3., -1.5),
        count: 4,
        jumps: false,
        left: false,
    },
    Station {
        ball: Vec2::new(-4., 3.),
        count: 3,
        jumps: true,
        left: true,
    },
    Station {
        ball: Vec2::new(3., -6.),
        count: 4,
        jumps: true,
        left: false,
    },
];
pub(super) const CONTACT: f32 = 0.62;
const TAP_WINDOW: f32 = 0.14;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FreeTap {
    Early,
    Perfect,
    Late,
    Weak,
}
#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct GuideKey {
    from: Vec3,
    timing: Timing,
    across: f32,
    style: Style,
    wall: [Vec2; 4],
    jumps: bool,
}
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) struct FlightGuide {
    pub(crate) points: Vec<Vec3>,
    pub(crate) target: Vec3,
    pub(crate) blocked: Option<Vec3>,
    pub(crate) style: Style,
}
fn lift(jumps: bool, time: f32) -> f32 {
    if !jumps {
        return 0.;
    }
    (((time - 0.05) / 0.5).clamp(0., 1.) * std::f32::consts::PI)
        .sin()
        .max(0.)
        * 0.48
}
impl Play {
    pub(crate) fn is_free_kick(&self) -> bool {
        self.training.is_some_and(|drill| drill.kind == 3)
    }
    fn station(&self) -> Station {
        let drill = self.training.expect("free-kick station requires training");
        let index = drill.attempts.saturating_sub(u8::from(drill.flight > 0.));
        STATIONS[index as usize % STATIONS.len()]
    }
    pub(super) fn target_left(&self) -> bool {
        self.training.is_some_and(|drill| {
            if drill.kind == 3 {
                self.station().left
            } else {
                drill.score.is_multiple_of(2)
            }
        })
    }
    pub(crate) fn wall_member(&self, who: usize) -> bool {
        self.is_free_kick() && (5..5 + self.station().count).contains(&who)
    }
    pub(crate) fn wall_height(&self, who: usize) -> f32 {
        if !self.wall_member(who) {
            return 0.;
        }
        lift(
            self.station().jumps,
            self.training.map_or(0., |drill| drill.flight),
        )
    }

    pub(crate) fn free_kick_description(&self) -> String {
        let station = self.station();
        format!(
            "{:.0} m · {}-player wall{}",
            station.ball.distance(field::goal()),
            station.count,
            if station.jumps { " · Jumping" } else { "" }
        )
    }
    pub(super) fn reset_free_kick(&mut self) {
        let station = self.station();
        let toward = (field::goal() - station.ball).normalize_or(Vec2::X);
        self.bodies[0] = Body::standing(station.ball - toward * 0.42, toward);
        self.holder = Holder::Feet(0);
        self.ball = Ball::resting(station.ball);
        let wall = station.ball + toward * 4.8;
        let across = Vec2::new(-toward.y, toward.x);
        for i in 0..station.count {
            let offset = (i as f32 - (station.count - 1) as f32 * 0.5) * 0.64;
            self.bodies[5 + i] = Body::standing(wall + across * offset, -toward);
        }
        // Keep the remaining players out of the flight path and away from each other.
        for who in 1..4 {
            self.bodies[who].at = Vec2::new(-11. + who as f32, -7.5);
        }
        for who in 5 + station.count..9 {
            self.bodies[who].at = Vec2::new(-11. + (who - 5) as f32, 7.5);
        }
    }
    fn wall_intersection(&self, before: Vec3, after: Vec3, time: f32) -> Option<Vec3> {
        let path = after.xz() - before.xz();
        for who in 5..9 {
            if !self.wall_member(who) {
                continue;
            }
            let at = self.bodies[who].at;
            let share =
                ((at - before.xz()).dot(path) / path.length_squared().max(1e-8)).clamp(0., 1.);
            let hit = before.lerp(after, share);
            let bottom = lift(self.station().jumps, time);
            if hit.xz().distance(at) <= 0.29 + RADIUS
                && hit.y + RADIUS >= bottom
                && hit.y - RADIUS <= bottom + 1.48
            {
                return Some(hit);
            }
        }
        None
    }
    pub(super) fn block_wall(&mut self, before: Vec3) {
        if !self.is_free_kick() || !self.is_shot() {
            return;
        }
        let time = self.training.map_or(0., |drill| drill.flight);
        let Some(hit) = self.wall_intersection(before, self.ball.at, time) else {
            return;
        };
        self.ball.at = hit;
        self.ball.velocity *= -0.28;
        self.ball.velocity.y = self.ball.velocity.y.abs() + 1.;
        self.ball.spin *= 0.2;
        self.ball.wobble = 0.;
        self.ball.swerve = 1.;
        self.touched = AWAY;
        self.events.push(Event::Block);
    }
    pub(super) fn free_aim_at(&self) -> f32 {
        self.training
            .and_then(|drill| drill.free_aim)
            .unwrap_or_else(|| {
                if !self.assist {
                    0.
                } else if self.target_left() {
                    -1.35
                } else {
                    1.35
                }
            })
    }
    pub(crate) fn select_free_technique(&mut self, style: Style) -> bool {
        if !self.is_free_kick()
            || self.kick.is_some()
            || self.holder != Holder::Feet(self.lead)
            || !matches!(style, Style::Curl | Style::Curve | Style::Drive)
        {
            return false;
        }
        if let Some(drill) = &mut self.training {
            drill.technique = style;
        }
        if let Some(aim) = &mut self.aim {
            (aim.trick, aim.curve, aim.drive) =
                (false, style == Style::Curve, style == Style::Drive);
        }
        true
    }
    pub(crate) fn free_shot_clock(&self, since: f32) -> f32 {
        if since < CONTACT {
            since / CONTACT * SHOT_CONTACT
        } else {
            SHOT_CONTACT + since - CONTACT
        }
    }
    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn free_contact_progress(&self) -> Option<f32> {
        self.kick
            .filter(|kick| self.is_free_kick() && matches!(kick.what, What::Shot(..)))
            .map(|kick| (self.bodies[kick.who].since / CONTACT).clamp(0., 1.))
    }
    pub(super) fn free_controls(&mut self, input: Input) {
        if !self.is_free_kick() {
            return;
        }
        if self.kick.is_none() && self.holder == Holder::Feet(self.lead) {
            let before = self.free_aim_at();
            let across = self.aim.map(|aim| aim.star).or_else(|| {
                (input.way.y != 0.).then_some(
                    (before + input.way.y * STEER * STEP)
                        .clamp(-MOUTH + STAR_EDGE, MOUTH - STAR_EDGE),
                )
            });
            if let Some(across) = across
                && let Some(drill) = &mut self.training
            {
                drill.free_aim = Some(across);
            }
        }
        if input.lob && !self.was.lob {
            self.select_free_technique(Style::Curve);
        } else if input.through && !self.was.through {
            self.select_free_technique(Style::Drive);
        } else if input.pass && !self.was.pass {
            self.select_free_technique(Style::Curl);
        }
        if !input.shoot
            || self.was.shoot
            || self.training.is_some_and(|drill| drill.touch.is_some())
        {
            return;
        }
        let Some(kick) = &mut self.kick else {
            if self.is_shot()
                && let Some(drill) = &mut self.training
            {
                drill.touch = Some(FreeTap::Late);
            }
            return;
        };
        let What::Shot(timing, _, style) = &mut kick.what else {
            return;
        };
        let since = self.bodies[kick.who].since;
        let result = if since < CONTACT - TAP_WINDOW {
            FreeTap::Early
        } else if since > CONTACT {
            FreeTap::Late
        } else if !matches!(timing, Timing::Gold | Timing::Good) {
            FreeTap::Weak
        } else {
            *style = Style::Knuckle;
            FreeTap::Perfect
        };
        if let Some(drill) = &mut self.training {
            drill.touch = Some(result);
        }
    }
    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn free_target_zone(&self) -> Option<[Vec3; 4]> {
        if !self.is_free_kick() {
            return None;
        }
        let (left, right) = if self.target_left() {
            (-MOUTH + RADIUS, -0.7)
        } else {
            (0.7, MOUTH - RADIUS)
        };
        Some([
            Vec3::new(HALF.x, RADIUS, left),
            Vec3::new(HALF.x, BAR - RADIUS, left),
            Vec3::new(HALF.x, BAR - RADIUS, right),
            Vec3::new(HALF.x, RADIUS, right),
        ])
    }
    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn free_flight_key(&self) -> Option<GuideKey> {
        let drill = self
            .training
            .filter(|drill| drill.kind == 3 && drill.pause == 0.)?;
        if self.phase != Phase::Play || self.holder != Holder::Feet(self.lead) {
            return None;
        }
        let (timing, across, style) = match self.kick.map(|kick| kick.what) {
            Some(What::Shot(timing, across, style)) => (timing, across, style),
            Some(_) => return None,
            None => (
                Timing::Gold,
                self.aim.map_or_else(|| self.free_aim_at(), |aim| aim.star),
                self.aim.map_or(drill.technique, |aim| aim.style()),
            ),
        };
        Some(GuideKey {
            from: self.ball.at,
            timing,
            across,
            style,
            wall: std::array::from_fn(|i| self.bodies[5 + i].at),
            jumps: self.station().jumps,
        })
    }
    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn free_flight_guide(&self) -> Option<FlightGuide> {
        let GuideKey {
            timing,
            across,
            style,
            ..
        } = self.free_flight_key()?;
        // A representative flight, not foreknowledge of release error or the keeper's save.
        let mut preview = self.clone();
        preview.dice = 0x71c59e;
        preview.launch(self.lead, timing, across, style);
        let mut ball = preview.ball;
        let mut guide = FlightGuide {
            points: vec![ball.at],
            target: star(across),
            blocked: None,
            style,
        };
        if style == Style::Drive {
            guide.target.y = RADIUS + 0.04;
        }
        for i in 1..=180 {
            let before = ball.at;
            ball.step(STEP);
            if guide.blocked.is_none() {
                guide.blocked = self.wall_intersection(before, ball.at, i as f32 * STEP);
            }
            if i % 3 == 0 || ball.at.x >= HALF.x - RADIUS {
                guide.points.push(ball.at);
            }
            if ball.at.x >= HALF.x - RADIUS || ball.velocity.length() < 0.3 {
                break;
            }
        }
        Some(guide)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn charged(style: Style, frames: usize) -> Play {
        let mut play = Play::new(4, Level::Normal);
        play.start_training(3);
        assert!(play.select_free_technique(style));
        for _ in 0..frames {
            play.step(Input {
                shoot: true,
                ..Input::default()
            });
        }
        play.step(Input::default());
        play
    }
    fn wait_for_contact(play: &mut Play, progress: f32) {
        for _ in 0..60 {
            if play
                .free_contact_progress()
                .is_some_and(|value| value >= progress)
            {
                return;
            }
            play.step(Input::default());
        }
        panic!("no contact window");
    }
    fn launched(play: &mut Play) {
        for _ in 0..60 {
            play.step(Input::default());
            if play
                .events
                .iter()
                .any(|event| matches!(event, Event::Shot(_)))
            {
                return;
            }
        }
        panic!("shot did not launch");
    }
    #[test]
    fn clean_release_and_a_single_contact_tap_make_a_knuckleball() {
        let mut play = charged(Style::Curl, 21);
        wait_for_contact(&mut play, 0.83);
        play.step(Input {
            shoot: true,
            ..Input::default()
        });
        assert_eq!(play.training.unwrap().touch, Some(FreeTap::Perfect));
        assert!(!play.select_free_technique(Style::Drive));
        launched(&mut play);
        assert_eq!(play.shot.style, Style::Knuckle);
        assert_eq!(play.ball.spin, Vec3::ZERO);
        assert!(play.ball.wobble > SWIMS);
    }
    #[test]
    fn early_taps_cannot_be_retried_by_spamming() {
        let mut play = charged(Style::Curve, 21);
        play.step(Input {
            shoot: true,
            ..Input::default()
        });
        assert_eq!(play.training.unwrap().touch, Some(FreeTap::Early));
        play.step(Input::default());
        wait_for_contact(&mut play, 0.85);
        play.step(Input {
            shoot: true,
            ..Input::default()
        });
        launched(&mut play);
        assert_eq!(play.training.unwrap().touch, Some(FreeTap::Early));
        assert_eq!(play.shot.style, Style::Curve);
    }
    #[test]
    fn late_or_scuffed_second_taps_do_not_award_a_knuckleball() {
        let mut weak = charged(Style::Curl, 3);
        wait_for_contact(&mut weak, 0.83);
        weak.step(Input {
            shoot: true,
            ..Input::default()
        });
        assert_eq!(weak.training.unwrap().touch, Some(FreeTap::Weak));
        launched(&mut weak);
        assert_eq!(weak.shot.style, Style::Curl);
        let mut late = charged(Style::Drive, 21);
        launched(&mut late);
        late.step(Input {
            shoot: true,
            ..Input::default()
        });
        assert_eq!(late.training.unwrap().touch, Some(FreeTap::Late));
        assert_eq!(late.shot.style, Style::Drive);
    }
    #[test]
    fn the_old_trick_modifier_cannot_bypass_free_kick_timing() {
        let mut play = Play::new(4, Level::Normal);
        play.start_training(3);
        for _ in 0..21 {
            play.step(Input {
                shoot: true,
                trick: true,
                ..Input::default()
            });
        }
        assert_eq!(play.aim.unwrap().style(), Style::Curl);
        play.step(Input::default());
        launched(&mut play);
        assert_eq!(play.shot.style, Style::Curl);
    }
    #[test]
    fn shot_animation_contact_matches_the_timed_window() {
        let play = charged(Style::Curl, 21);
        assert_eq!(play.free_shot_clock(0.), 0.);
        assert!((play.free_shot_clock(CONTACT) - SHOT_CONTACT).abs() < 1e-6);
        assert!((play.free_shot_clock(CONTACT + 0.2) - SHOT_CONTACT - 0.2).abs() < 1e-6);
    }
    #[test]
    fn assisted_planning_starts_inside_the_scoring_zone() {
        let mut play = Play::new(4, Level::Normal);
        play.start_training(3);
        for attempt in 0..5 {
            play.training.as_mut().unwrap().attempts = attempt;
            play.reset_training(3);
            let guide = play.free_flight_guide().unwrap();
            assert!(if play.target_left() {
                guide.target.z < -0.7
            } else {
                guide.target.z > 0.7
            });
        }
        play.assist = false;
        assert_eq!(play.free_flight_guide().unwrap().target.z, 0.);
    }
    #[test]
    fn pre_aim_and_technique_selection_change_the_cached_flight_key() {
        let mut play = Play::new(4, Level::Normal);
        play.start_training(3);
        let before = play.free_flight_key();
        play.dice = 12345;
        assert!(before == play.free_flight_key());
        let at = play.bodies[0].at;
        for _ in 0..10 {
            play.step(Input {
                way: Vec2::Y,
                ..Input::default()
            });
        }
        let across = play.training.unwrap().free_aim.unwrap();
        assert_eq!(play.bodies[0].at, at);
        assert!(before != play.free_flight_key());
        let moved = play.free_flight_key();
        play.select_free_technique(Style::Curve);
        assert!(moved != play.free_flight_key());
        play.step(Input {
            shoot: true,
            ..Input::default()
        });
        assert!((play.aim.unwrap().star - across).abs() < 1e-6);
    }
    #[test]
    fn the_guide_uses_ball_physics_without_changing_match_state() {
        let mut play = Play::new(4, Level::Normal);
        play.start_training(3);
        play.select_free_technique(Style::Curve);
        let (dice, at, velocity, events) = (
            play.dice,
            play.ball.at,
            play.ball.velocity,
            play.events.clone(),
        );
        let guide = play.free_flight_guide().unwrap();
        assert_eq!(
            (play.dice, play.ball.at, play.ball.velocity, &play.events),
            (dice, at, velocity, &events)
        );
        assert_eq!(guide.style, Style::Curve);
        assert_eq!(guide.target.x, HALF.x);
        let mut expected = play.clone();
        expected.dice = 0x71c59e;
        expected.launch(0, Timing::Gold, play.free_aim_at(), Style::Curve);
        for _ in 0..3 {
            expected.ball.step(STEP);
        }
        assert!(guide.points[1].distance(expected.ball.at) < 1e-5);
        let deviation = |points: &[Vec3]| {
            let start = points[0].xz();
            let way = (points.last().unwrap().xz() - start).normalize();
            points
                .iter()
                .map(|point| (point.xz() - start).perp_dot(way).abs())
                .fold(0., f32::max)
        };
        play.select_free_technique(Style::Curl);
        assert!(
            deviation(&guide.points) > deviation(&play.free_flight_guide().unwrap().points) + 0.05
        );
        // A central low shot is visibly blocked by the stationary wall.
        play.assist = false;
        play.select_free_technique(Style::Drive);
        let low = play.free_flight_guide().unwrap();
        assert!(low.blocked.is_some());
        assert!(low.points.iter().all(|point| point.y < 0.3));
    }
    #[test]
    fn the_scoring_target_matches_the_marked_corner_rule() {
        let mut play = Play::new(4, Level::Normal);
        play.start_training(3);
        for attempt in 0..5 {
            play.training.as_mut().unwrap().attempts = attempt;
            play.reset_training(3);
            let zone = play.free_target_zone().unwrap();
            assert!(
                zone.iter()
                    .all(|point| point.x == HALF.x && point.y >= RADIUS && point.y <= BAR - RADIUS)
            );
            assert!(zone.iter().all(|point| if play.target_left() {
                point.z <= -0.7
            } else {
                point.z >= 0.7
            }));
        }
    }
    #[test]
    fn contact_feedback_resets_for_the_next_attempt() {
        let mut play = charged(Style::Curve, 21);
        play.step(Input {
            shoot: true,
            ..Input::default()
        });
        for _ in 0..360 {
            play.step(Input::default());
            let drill = play.training.unwrap();
            if drill.attempts == 1
                && drill.pause == 0.
                && play.holder == Holder::Feet(0)
                && play.kick.is_none()
            {
                assert_eq!(drill.touch, None);
                assert_eq!(drill.technique, Style::Curve);
                return;
            }
        }
        panic!("next attempt never became ready");
    }
    #[test]
    fn ten_attempts_visit_five_positions_with_clear_walls() {
        let mut play = Play::new(1, Level::Hard);
        play.start_training(3);
        assert_eq!(play.clock, 90.);
        for attempt in 0..10 {
            play.training.as_mut().unwrap().attempts = attempt;
            play.reset_training(3);
            let station = play.station();
            assert_eq!(play.ball.spot(), STATIONS[attempt as usize % 5].ball);
            assert_eq!(
                (5..9).filter(|&who| play.wall_member(who)).count(),
                station.count
            );
            assert!(
                (5..9)
                    .filter(|&who| play.wall_member(who))
                    .all(|who| play.bodies[who].at.distance(play.ball.spot()) > 4.4)
            );
        }
    }
    #[test]
    fn a_wall_blocks_a_fast_swept_shot_and_counts_a_miss() {
        let mut play = Play::new(1, Level::Hard);
        play.start_training(3);
        let wall = play.bodies[5].at;
        play.holder = Holder::Nobody;
        play.launch(0, Timing::Gold, 1.65, Style::Knuckle);
        play.training.as_mut().unwrap().attempts = 1;
        play.training.as_mut().unwrap().flight = STEP;
        play.ball.at = Vec3::new(wall.x + 1., 0.8, wall.y);
        play.ball.velocity = Vec3::X * 40.;
        play.block_wall(Vec3::new(wall.x - 1., 0.8, wall.y));
        assert!(play.events.contains(&Event::Block));
        play.train();
        assert_eq!(play.training.unwrap().score, 0);
        assert!(play.training.unwrap().pause > 0.);
    }
    #[test]
    fn jumping_wall_allows_low_ball_but_stops_chest_height() {
        let mut play = Play::new(1, Level::Hard);
        play.start_training(3);
        play.training.as_mut().unwrap().attempts = 1;
        play.reset_training(3);
        play.training.as_mut().unwrap().attempts = 2;
        play.training.as_mut().unwrap().flight = 0.3;
        play.holder = Holder::Nobody;
        play.launch(0, Timing::Gold, 1.65, Style::Drive);
        let wall = play.bodies[6].at;
        for (height, blocked) in [(RADIUS, false), (1., true), (2.5, false)] {
            play.events.clear();
            play.ball.at = Vec3::new(wall.x + 0.6, height, wall.y);
            play.block_wall(Vec3::new(wall.x - 0.6, height, wall.y));
            assert_eq!(
                play.events.contains(&Event::Block),
                blocked,
                "height {height}"
            );
        }
    }
    #[test]
    fn every_station_and_each_shot_type_has_a_scoring_route() {
        let mut styles_scored = [false; 3];
        for station in 0..5 {
            let mut scored = false;
            for (index, style) in [Style::Curve, Style::Knuckle, Style::Drive]
                .into_iter()
                .enumerate()
            {
                for seed in 1..=8 {
                    let mut play = Play::new(seed, Level::Normal);
                    play.start_training(3);
                    play.training.as_mut().unwrap().attempts = station;
                    play.reset_training(3);
                    let across = if play.target_left() { -1.65 } else { 1.65 };
                    play.shoot(0, Timing::Gold, across, style);
                    for _ in 0..180 {
                        play.step(Input::default());
                        if play.training.unwrap().score > 0 {
                            scored = true;
                            styles_scored[index] = true;
                            break;
                        }
                        if play.training.unwrap().pause > 0. {
                            break;
                        }
                    }
                }
            }
            assert!(scored, "station {station} has no scoring route");
        }
        assert!(
            styles_scored.into_iter().all(|scored| scored),
            "{styles_scored:?}"
        );
    }
    #[test]
    fn wall_players_cannot_collect_a_low_ball_while_airborne() {
        let mut play = Play::new(1, Level::Normal);
        play.start_training(3);
        play.training.as_mut().unwrap().attempts = 1;
        play.reset_training(3);
        play.training.as_mut().unwrap().attempts = 2;
        play.training.as_mut().unwrap().flight = 0.3;
        play.holder = Holder::Nobody;
        play.ball = Ball::resting(play.bodies[6].at);
        play.ball.velocity = Vec3::X * 3.;
        assert!(play.wall_height(6) > 0.4);
        play.gather(Input::default());
        assert_eq!(play.holder, Holder::Nobody);
        assert!(!play.events.contains(&Event::Control));
    }
    #[test]
    fn free_kick_taker_cannot_dribble_and_low_modifier_fires_a_power_shot() {
        let mut play = Play::new(1, Level::Easy);
        play.start_training(3);
        let start = play.bodies[0].at;
        for _ in 0..30 {
            play.step(Input {
                way: Vec2::X,
                ..Input::default()
            });
        }
        assert_eq!(play.bodies[0].at, start);
        for _ in 0..21 {
            play.step(Input {
                shoot: true,
                through: true,
                ..Input::default()
            });
        }
        for _ in 0..50 {
            play.step(Input::default());
            if play.events.iter().any(|e| matches!(e, Event::Shot(_))) {
                assert_eq!(play.shot.style, Style::Drive);
                assert!(play.ball.velocity.xz().length() > 24.);
                assert!(play.ball.velocity.y < 1.);
                return;
            }
        }
        panic!("the low power shot never launched");
    }
}
