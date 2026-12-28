//! The ball: a light sphere that flies, curls, bounces, rolls and catches in the net. It is worked
//! out in plain numbers, so a kickabout can be played through without drawing it.

use bevy::math::{Quat, Vec2, Vec3, Vec3Swizzles};

use super::field::{BAR, BOARDS, DEPTH, HALF, MOUTH, POST, ROOF, boards};

pub(crate) const RADIUS: f32 = 0.135;

const GRAVITY: f32 = 9.8;
/// How hard the air holds it back, for each metre a second squared.
const DRAG: f32 = 0.011;
/// How hard its spin bends its path. Past a certain spin the air takes no more notice.
const CURL: f32 = 0.0075;
const CURLED: f32 = 55.0;
/// How much of its speed a bounce gives back.
const BOUNCE: f32 = 0.60;
const BOARD_BOUNCE: f32 = 0.62;
const POST_BOUNCE: f32 = 0.72;
/// The wire gives, and takes a good part of it.
const WIRE_BOUNCE: f32 = 0.45;
/// How well it grips the ground and the woodwork. The boards are smooth: gripped, a rolling ball
/// would climb over them.
const GRIP: f32 = 0.45;
/// A slower fall than this does not bounce.
const SETTLE: f32 = 0.7;
/// What mown grass takes from a rolling ball: a steady part, and a part that grows with speed.
const ROLL: f32 = 1.25;
const ROLL_DRAG: f32 = 0.16;
/// How fast a ball struck without spin swims from side to side, in radians a second.
const SWIM: f32 = 13.0;
/// The ball crosses its own width in less than one step at full speed, so each is cut up.
const SLICES: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ball {
    pub(crate) at: Vec3,
    pub(crate) velocity: Vec3,
    /// The axis it turns about, as long as its speed in radians a second.
    pub(crate) spin: Vec3,
    /// How it lies, for the one drawing it.
    pub(crate) turn: Quat,
    /// How hard the air shoves it about when it was struck without any spin, until it touches
    /// something, and how long that has gone on.
    pub(crate) wobble: f32,
    /// How many times harder than usual its spin bends it, until it touches something.
    pub(crate) swerve: f32,
    aired: f32,
}

/// How hard it struck each kind of thing during a step, in metres a second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Knocks {
    pub(crate) ground: f32,
    pub(crate) frame: f32,
    pub(crate) boards: f32,
    /// The wire over the boards.
    pub(crate) wire: f32,
    pub(crate) net: f32,
}

impl Ball {
    pub(crate) fn resting(at: Vec2) -> Self {
        Self::struck(Vec3::new(at.x, RADIUS, at.y), Vec3::ZERO, Vec3::ZERO)
    }

    pub(crate) fn struck(at: Vec3, velocity: Vec3, spin: Vec3) -> Self {
        Self {
            at,
            velocity,
            spin,
            turn: Quat::IDENTITY,
            wobble: 0.0,
            swerve: 1.0,
            aired: 0.0,
        }
    }

    /// The same seen from the other end of the pitch, but for how it lies.
    pub(crate) fn turned(&self) -> Self {
        Self {
            at: about(self.at),
            velocity: about(self.velocity),
            spin: about(self.spin),
            ..*self
        }
    }

    /// Where it is, seen from above.
    pub(crate) fn spot(&self) -> Vec2 {
        self.at.xz()
    }

    /// The whole of the ball is over a goal line, between the posts and under the bar.
    pub(crate) fn is_in_goal(&self) -> bool {
        self.at.x.abs() > HALF.x + RADIUS
    }

    pub(crate) fn step(&mut self, dt: f32) -> Knocks {
        let mut knocks = Knocks::default();
        let slice = dt / SLICES as f32;
        for _ in 0..SLICES {
            let before = self.at;
            self.fly(slice);
            self.land(slice, &mut knocks);
            self.strike_boards(before, &mut knocks);
            // Both goals are worked out as the one at +X.
            let far = self.at.x < 0.0;
            if far {
                *self = self.turned();
            }
            self.strike_frame(&mut knocks);
            self.strike_net(slice, &mut knocks);
            if far {
                *self = self.turned();
            }
        }
        self.turn = (Quat::from_scaled_axis(self.spin * dt) * self.turn).normalize();
        knocks
    }

    /// Weight, air and spin, with nothing in the way.
    fn fly(&mut self, dt: f32) {
        let air = -self.velocity * self.velocity.length() * DRAG;
        let bend = self.spin.clamp_length_max(CURLED).cross(self.velocity) * CURL * self.swerve;
        let mut push = Vec3::NEG_Y * GRAVITY + air + bend;
        if self.wobble > 0.0 {
            let aside = Vec3::Y.cross(self.velocity).normalize_or_zero();
            let beat = self.aired * SWIM;
            push += (aside * beat.sin() + Vec3::Y * 0.45 * (beat * 1.6).sin()) * self.wobble;
            self.aired += dt;
        }
        self.velocity += push * dt;
        self.at += self.velocity * dt;
    }

    fn land(&mut self, dt: f32, knocks: &mut Knocks) {
        if self.at.y > RADIUS {
            return;
        }
        self.at.y = RADIUS;
        (self.wobble, self.swerve) = (0.0, 1.0);
        let fall = -self.velocity.y;
        if fall > SETTLE {
            knocks.ground = knocks.ground.max(fall);
            self.rebound(Vec3::Y, BOUNCE, GRIP);
            return;
        }
        // It rolls: the grass slows it, and its spin comes round to match.
        self.velocity.y = 0.0;
        let speed = self.velocity.length();
        let slower = (speed - (ROLL + ROLL_DRAG * speed) * dt).max(0.0);
        self.velocity *= if speed > 0.0 { slower / speed } else { 0.0 };
        let rolling = Vec3::Y.cross(self.velocity) / RADIUS;
        self.spin = rolling + (self.spin - rolling) * (-14.0 * dt).exp();
    }

    /// Bounces off something facing `faces`, trading spin and speed where it grips.
    fn rebound(&mut self, faces: Vec3, bounce: f32, grip: f32) {
        let into = -self.velocity.dot(faces);
        if into <= 0.0 {
            return;
        }
        (self.wobble, self.swerve) = (0.0, 1.0);
        self.velocity += faces * into * (1.0 + bounce);
        // A hollow ball stops slipping after two fifths of the slip has gone into its spin.
        let arm = -faces * RADIUS;
        let slip = self.velocity + self.spin.cross(arm);
        let slip = slip - faces * slip.dot(faces);
        let push = (-slip * 0.4).clamp_length_max(grip * into * (1.0 + bounce));
        self.velocity += push;
        self.spin += arm.cross(push) / (RADIUS * RADIUS * 2.0 / 3.0);
    }

    /// The posts and the crossbar, as three round bars.
    fn strike_frame(&mut self, knocks: &mut Knocks) {
        let (side, top) = (MOUTH + POST, BAR + POST);
        for (from, to) in [
            (Vec3::new(HALF.x, 0.0, -side), Vec3::new(HALF.x, top, -side)),
            (Vec3::new(HALF.x, 0.0, side), Vec3::new(HALF.x, top, side)),
            (Vec3::new(HALF.x, top, -side), Vec3::new(HALF.x, top, side)),
        ] {
            let away = self.at - nearest(from, to, self.at);
            let gap = away.length();
            if gap >= RADIUS + POST || gap <= 0.0 {
                continue;
            }
            let faces = away / gap;
            self.at += faces * (RADIUS + POST - gap);
            knocks.frame = knocks.frame.max(-self.velocity.dot(faces));
            self.rebound(faces, POST_BOUNCE, GRIP);
        }
    }

    /// The boards, and the wire over them. Nothing gets over it, however high.
    fn strike_boards(&mut self, before: Vec3, knocks: &mut Knocks) {
        // Inside a goal there is only the net.
        if before.x.abs() > HALF.x && before.y < BAR + POST + RADIUS * 0.9 {
            return;
        }
        for (index, (faces, reach)) in boards().into_iter().enumerate() {
            let gap = self.spot().dot(faces) + reach;
            if gap >= RADIUS {
                continue;
            }
            let mouth = index < 2 && self.at.z.abs() < MOUTH && self.at.y < BAR;
            if mouth {
                continue;
            }
            if self.at.y - RADIUS * 0.3 > BOARDS {
                if gap < 0.0 {
                    let faces = Vec3::new(faces.x, 0.0, faces.y);
                    self.at -= faces * gap;
                    knocks.wire = knocks.wire.max(-self.velocity.dot(faces));
                    self.rebound(faces, WIRE_BOUNCE, 0.0);
                    self.spin *= 0.2;
                }
                continue;
            }
            let faces = Vec3::new(faces.x, 0.0, faces.y);
            self.at += faces * (RADIUS - gap);
            knocks.boards = knocks.boards.max(-self.velocity.dot(faces));
            self.rebound(faces, BOARD_BOUNCE, 0.0);
            self.spin *= 0.2;
        }
    }

    /// The net gives, holds the ball, and lets it drop.
    fn strike_net(&mut self, dt: f32, knocks: &mut Knocks) {
        if self.at.x < HALF.x || self.at.y > BAR + POST + RADIUS * 0.9 {
            return;
        }
        for (faces, at) in net() {
            let gap = (self.at - at).dot(faces) - RADIUS;
            if gap >= 0.0 {
                continue;
            }
            let into = -self.velocity.dot(faces);
            if into > 0.0 {
                knocks.net = knocks.net.max(into);
                self.velocity += faces * into * (1.0 - (-38.0 * dt).exp());
            }
            self.velocity -= faces * gap * 26.0 * dt;
            self.velocity *= (-9.0 * dt).exp();
            self.spin *= (-8.0 * dt).exp();
        }
    }

    /// Runs with someone: it keeps to `to` as they move at `velocity`.
    pub(crate) fn carry(&mut self, to: Vec2, velocity: Vec2, dt: f32) {
        let gap = to - self.spot();
        let wish = velocity + gap * 13.0;
        let now = self.velocity.xz();
        let next = now + (wish - now).clamp_length_max(150.0 * dt);
        self.velocity = Vec3::new(next.x, self.velocity.y - GRAVITY * dt, next.y);
        self.at += self.velocity * dt;
        if self.at.y <= RADIUS {
            self.at.y = RADIUS;
            self.velocity.y = 0.0;
        }
        let rolling = Vec3::Y.cross(self.velocity) / RADIUS;
        self.spin += (rolling - self.spin) * (1.0 - (-24.0 * dt).exp());
        self.turn = (Quat::from_scaled_axis(self.spin * dt) * self.turn).normalize();
    }

    /// Held still in someone's hands.
    pub(crate) fn held(&mut self, at: Vec3, dt: f32) {
        self.velocity = (at - self.at) / dt;
        self.at = at;
        self.spin = Vec3::ZERO;
    }
}

/// Turned half round about the middle of the pitch.
pub(crate) fn about(at: Vec3) -> Vec3 {
    Vec3::new(-at.x, at.y, -at.z)
}

/// The inside of the net at +X: the way each side faces, and a point on it.
pub(crate) fn net() -> [(Vec3, Vec3); 4] {
    // The back slopes from the ground up to the roof.
    let back = Vec3::new(-BAR, ROOF - DEPTH, 0.0).normalize();
    [
        (back, Vec3::new(HALF.x + DEPTH, 0.0, 0.0)),
        (Vec3::Z, Vec3::new(HALF.x, 0.0, -MOUTH - POST)),
        (Vec3::NEG_Z, Vec3::new(HALF.x, 0.0, MOUTH + POST)),
        (Vec3::NEG_Y, Vec3::new(HALF.x, BAR + POST, 0.0)),
    ]
}

/// The point nearest `at` on the line from `from` to `to`.
pub(crate) fn nearest(from: Vec3, to: Vec3, at: Vec3) -> Vec3 {
    let along = to - from;
    let share = (at - from).dot(along) / along.length_squared().max(1.0e-6);
    from + along * share.clamp(0.0, 1.0)
}

/// How to strike a ball lying at `from` so that it passes through `target` at about `speed`,
/// allowing for its weight, the air and its spin.
#[cfg(test)]
fn toward(from: Vec3, target: Vec3, speed: f32, spin: Vec3, wobble: f32) -> Vec3 {
    swerving(from, target, speed, spin, wobble, 1.0)
}

/// The same for a ball its spin bends `swerve` times as hard.
pub(crate) fn swerving(
    from: Vec3,
    target: Vec3,
    speed: f32,
    spin: Vec3,
    wobble: f32,
    swerve: f32,
) -> Vec3 {
    let flat = (target - from).with_y(0.0);
    let distance = flat.length().max(0.05);
    let way = flat / distance;
    let mut aim = target;
    let mut velocity = way * speed;
    for _ in 0..8 {
        velocity = (aim - from).normalize_or(way) * speed;
        let mut ball = Ball::struck(from, velocity, spin);
        (ball.wobble, ball.swerve) = (wobble, swerve);
        let (mut before, mut gone) = (from, 0.0);
        // Two seconds is far longer than any shot takes.
        for _ in 0..480 {
            (before, gone) = (ball.at, (ball.at - from).dot(way));
            ball.fly(1.0 / 240.0);
            if (ball.at - from).dot(way) >= distance {
                break;
            }
        }
        let step = (ball.at - from).dot(way) - gone;
        let share = ((distance - gone) / step.max(1.0e-5)).clamp(0.0, 1.0);
        aim += target - before.lerp(ball.at, share);
    }
    velocity
}

/// How to lift a ball so that it comes down through `target` after `time` seconds.
pub(crate) fn lofted(from: Vec3, target: Vec3, time: f32) -> Vec3 {
    let mut velocity = (target - from) / time + Vec3::Y * GRAVITY * time * 0.5;
    let slices = (time * 120.0).ceil();
    for _ in 0..5 {
        let mut ball = Ball::struck(from, velocity, Vec3::ZERO);
        for _ in 0..slices as usize {
            ball.fly(time / slices);
        }
        velocity += (target - ball.at) / time;
    }
    velocity
}

/// How fast a ball must set off along the ground to have `arrival` left after `distance`.
pub(crate) fn roll_speed(distance: f32, arrival: f32) -> f32 {
    let (mut speed, step) = (arrival, 0.1);
    for _ in 0..(distance / step) as usize {
        // Undo the grass and the air over each stretch, from the far end back.
        let slowed = ROLL + ROLL_DRAG * speed + DRAG * speed * speed;
        speed += slowed * step / speed.max(1.0);
    }
    speed
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 60.0;

    fn run(ball: &mut Ball, seconds: f32) -> Knocks {
        let mut all = Knocks::default();
        for _ in 0..(seconds / STEP) as usize {
            let knocks = ball.step(STEP);
            all.ground = all.ground.max(knocks.ground);
            all.frame = all.frame.max(knocks.frame);
            all.boards = all.boards.max(knocks.boards);
            all.wire = all.wire.max(knocks.wire);
            all.net = all.net.max(knocks.net);
        }
        all
    }

    #[test]
    fn a_dropped_ball_bounces_lower_each_time_and_comes_to_rest() {
        let mut ball = Ball::struck(Vec3::new(0.0, 2.0, 0.0), Vec3::ZERO, Vec3::ZERO);
        let (mut peaks, mut rising) = (Vec::new(), false);
        for _ in 0..600 {
            let before = ball.at.y;
            ball.step(STEP);
            if rising && ball.at.y < before {
                peaks.push(before);
            }
            rising = ball.at.y > before;
        }
        assert!(peaks.len() >= 3, "{peaks:?}");
        assert!(peaks.windows(2).all(|pair| pair[1] < pair[0]), "{peaks:?}");
        assert!((0.6..1.0).contains(&peaks[0]), "{peaks:?}");
        assert_eq!((ball.at.y, ball.velocity), (RADIUS, Vec3::ZERO));
    }

    #[test]
    fn a_rolling_ball_turns_with_the_ground_and_stops() {
        let mut ball = Ball::struck(
            Vec3::new(-8.0, RADIUS, 0.0),
            Vec3::new(6.0, 0.0, 0.0),
            Vec3::ZERO,
        );
        run(&mut ball, 1.0);
        // Rolling toward +X is turning about -Z.
        let expected = -ball.velocity.x / RADIUS;
        assert!((ball.spin.z - expected).abs() < 1.5, "{}", ball.spin.z);
        run(&mut ball, 9.0);
        assert_eq!(ball.velocity, Vec3::ZERO);
        assert!((-1.0..8.0).contains(&ball.at.x), "{}", ball.at.x);
    }

    #[test]
    fn spin_bends_a_ball_the_way_it_turns() {
        let from = Vec3::new(0.0, 1.0, 0.0);
        let mut left = Ball::struck(from, Vec3::X * 18.0, Vec3::Y * 40.0);
        let mut right = Ball::struck(from, Vec3::X * 18.0, Vec3::Y * -40.0);
        run(&mut left, 0.4);
        run(&mut right, 0.4);
        assert!(left.at.z < -0.2 && right.at.z > 0.2, "{left:?} {right:?}");
    }

    #[test]
    fn an_aimed_ball_passes_through_its_target_whatever_its_spin() {
        for (from, spin, speed) in [
            (Vec2::new(4.0, 3.0), Vec3::new(0.0, 45.0, 0.0), 19.0),
            (Vec2::new(8.0, -6.0), Vec3::new(5.0, -30.0, -20.0), 16.0),
            (Vec2::new(0.0, 0.0), Vec3::ZERO, 20.0),
        ] {
            for target in [
                Vec3::new(HALF.x, 1.6, -1.8),
                Vec3::new(HALF.x, 0.5, 1.8),
                Vec3::new(HALF.x, 1.0, 0.0),
            ] {
                let start = Vec3::new(from.x, RADIUS, from.y);
                let velocity = toward(start, target, speed, spin, 0.0);
                assert!((velocity.length() - speed).abs() < 0.01);
                let mut ball = Ball::struck(start, velocity, spin);
                let mut closest = f32::MAX;
                for _ in 0..90 {
                    let before = ball.at;
                    ball.step(STEP);
                    closest = closest.min(nearest(before, ball.at, target).distance(target));
                }
                assert!(
                    closest < 0.06,
                    "{closest} from {target} shooting from {from}"
                );
            }
        }
    }

    #[test]
    fn a_ball_without_spin_swims_but_still_arrives() {
        let (from, target) = (Vec3::new(3.0, RADIUS, 1.0), Vec3::new(HALF.x, 1.3, -1.4));
        let mut ball = Ball::struck(
            from,
            toward(from, target, 23.0, Vec3::ZERO, 24.0),
            Vec3::ZERO,
        );
        ball.wobble = 24.0;
        let flat = (target - from).with_y(0.0).normalize();
        let (mut closest, mut astray) = (f32::MAX, 0.0_f32);
        while ball.at.x < HALF.x && closest > 0.0 {
            let before = ball.at;
            ball.step(STEP);
            closest = closest.min(nearest(before, ball.at, target).distance(target));
            let gone = (ball.at - from).with_y(0.0);
            astray = astray.max((gone - flat * gone.dot(flat)).length());
        }
        assert!(closest < 0.1, "{closest}");
        assert!(astray > 0.15, "{astray}");
    }

    #[test]
    fn a_lofted_ball_comes_down_where_it_was_sent() {
        let (from, to) = (Vec3::new(-4.0, RADIUS, 5.0), Vec3::new(8.0, 1.0, -2.0));
        let mut ball = Ball::struck(from, lofted(from, to, 1.2), Vec3::ZERO);
        for _ in 0..72 {
            ball.step(STEP);
        }
        assert!(ball.at.distance(to) < 0.15, "{ball:?}");
        assert!(ball.velocity.y < 0.0);
    }

    #[test]
    fn both_goals_are_alike() {
        let from = Vec3::new(5.0, RADIUS, 0.5);
        let to = Vec3::new(HALF.x, 1.0, -1.1);
        let mut ball = Ball::struck(from, toward(from, to, 20.0, Vec3::ZERO, 0.0), Vec3::ZERO);
        let mut other = ball.turned();
        run(&mut ball, 2.0);
        run(&mut other, 2.0);
        assert!(ball.is_in_goal() && other.is_in_goal());
        assert!(other.at.distance(about(ball.at)) < 0.01);
    }

    #[test]
    fn a_shot_between_the_posts_is_a_goal_and_the_net_holds_it() {
        let targets = [-1.7, -0.6, 0.0, 1.1, 1.75].map(|z| [0.3, 1.0, 1.7].map(|y| (y, z)));
        // From near by, and the hardest there is from far out.
        for (start, speed) in [(5.0, 21.0), (-2.0, 29.0)] {
            for (y, z) in targets.into_iter().flatten() {
                let from = Vec3::new(start, RADIUS, 0.5);
                let to = Vec3::new(HALF.x, y, z);
                let mut ball =
                    Ball::struck(from, toward(from, to, speed, Vec3::ZERO, 0.0), Vec3::ZERO);
                let knocks = run(&mut ball, 3.0);
                assert!(ball.is_in_goal(), "{ball:?}");
                assert!(knocks.net > 5.0);
                assert!(
                    ball.at.x < HALF.x + DEPTH + 0.1,
                    "through the net: {ball:?}"
                );
                assert!(ball.at.z.abs() < MOUTH + 0.3, "through the side: {ball:?}");
                assert!(ball.velocity.length() < 1.0 && ball.at.y < 0.3, "{ball:?}");
            }
        }
    }

    #[test]
    fn the_net_gives_but_not_far() {
        let from = Vec3::new(8.0, 0.8, 0.0);
        let mut ball = Ball::struck(from, Vec3::X * 24.0, Vec3::ZERO);
        let mut deepest = 0.0_f32;
        for _ in 0..60 {
            ball.step(STEP);
            deepest = deepest.max(ball.at.x + RADIUS - HALF.x);
        }
        assert!((DEPTH - 0.2..DEPTH + 0.6).contains(&deepest), "{deepest}");
    }

    #[test]
    fn the_woodwork_and_the_boards_send_it_back() {
        let post = Vec3::new(HALF.x, 0.8, MOUTH + POST);
        let from = Vec3::new(6.0, RADIUS, 1.0);
        let mut ball = Ball::struck(from, toward(from, post, 20.0, Vec3::ZERO, 0.0), Vec3::ZERO);
        let knocks = run(&mut ball, 0.6);
        assert!(knocks.frame > 5.0, "{knocks:?}");
        assert!(ball.velocity.x < 0.0 && !ball.is_in_goal());

        let mut wide = Ball::struck(
            Vec3::new(6.0, RADIUS, 4.5),
            Vec3::new(18.0, 0.0, 0.0),
            Vec3::ZERO,
        );
        let knocks = run(&mut wide, 0.8);
        assert!(knocks.boards > 5.0, "{knocks:?}");
        assert!(wide.at.x < HALF.x);
    }

    #[test]
    fn the_wire_sends_a_high_ball_back_on_every_side() {
        for turn in 0..90 {
            let way = Vec2::from_angle(turn as f32 / 90.0 * std::f32::consts::TAU);
            for up in [3.0, 6.0, 10.0] {
                let velocity = Vec3::new(way.x * 20.0, up, way.y * 20.0);
                let mut ball = Ball::struck(Vec3::new(1.0, RADIUS, 2.0), velocity, Vec3::ZERO);
                for _ in 0..240 {
                    ball.step(1.0 / 60.0);
                    let inside = boards()
                        .iter()
                        .all(|(faces, reach)| ball.spot().dot(*faces) + reach > -0.01);
                    let over = ball.at.x.abs() > HALF.x && ball.at.y < BAR + POST + RADIUS;
                    assert!(inside || over, "{turn} {up}: {ball:?}");
                }
            }
        }
        // Over the bar, too, and that is no goal.
        let from = Vec3::new(3.0, RADIUS, 0.0);
        let over = toward(from, Vec3::new(HALF.x, 2.9, 0.0), 18.0, Vec3::ZERO, 0.0);
        let mut ball = Ball::struck(from, over, Vec3::ZERO);
        assert!(run(&mut ball, 1.2).wire > 3.0);
        assert!(!ball.is_in_goal() && ball.at.x < HALF.x, "{ball:?}");
    }

    #[test]
    fn nothing_low_gets_through_the_boards() {
        for turn in 0..180 {
            let way = Vec2::from_angle(turn as f32 / 180.0 * std::f32::consts::TAU);
            let velocity = Vec3::new(way.x, 0.0, way.y) * 26.0;
            let mut ball = Ball::struck(Vec3::new(1.0, RADIUS, 2.0), velocity, Vec3::ZERO);
            // Off a post it may fly anywhere.
            if run(&mut ball, 4.0).frame > 0.0 {
                continue;
            }
            let inside = boards()
                .iter()
                .all(|(faces, reach)| ball.spot().dot(*faces) + reach > 0.0);
            assert!(inside || ball.is_in_goal(), "{turn}: {ball:?}");
        }
    }

    #[test]
    fn a_pass_arrives_at_the_speed_asked_for() {
        for distance in [4.0, 9.0, 15.0] {
            let speed = roll_speed(distance, 5.0);
            let from = Vec3::new(-7.0, RADIUS, 0.0);
            let mut ball = Ball::struck(from, Vec3::X * speed, Vec3::Z * -speed / RADIUS);
            while ball.at.x < from.x + distance {
                ball.step(STEP);
            }
            assert!((ball.velocity.x - 5.0).abs() < 0.4, "{distance}: {ball:?}");
        }
    }
}
