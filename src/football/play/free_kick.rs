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
        if !self.wall_member(who) || !self.station().jumps {
            return 0.;
        }
        let t = self.training.map_or(0., |drill| drill.flight);
        let jump = ((t - 0.05) / 0.5).clamp(0., 1.);
        (jump * std::f32::consts::PI).sin().max(0.) * 0.48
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
    pub(super) fn block_wall(&mut self, before: Vec3) {
        if !self.is_free_kick() || !self.is_shot() {
            return;
        }
        let after = self.ball.at;
        let path = after.xz() - before.xz();
        for who in 5..9 {
            if !self.wall_member(who) {
                continue;
            }
            let at = self.bodies[who].at;
            let share =
                ((at - before.xz()).dot(path) / path.length_squared().max(1e-8)).clamp(0., 1.);
            let hit = before.lerp(after, share);
            let bottom = self.wall_height(who);
            if hit.xz().distance(at) > 0.29 + RADIUS
                || hit.y + RADIUS < bottom
                || hit.y - RADIUS > bottom + 1.48
            {
                continue;
            }
            self.ball.at = hit;
            self.ball.velocity *= -0.28;
            self.ball.velocity.y = self.ball.velocity.y.abs() + 1.;
            self.ball.spin *= 0.2;
            self.ball.wobble = 0.;
            self.ball.swerve = 1.;
            self.touched = AWAY;
            self.events.push(Event::Block);
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
        for _ in 0..20 {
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
