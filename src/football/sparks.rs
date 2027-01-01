//! Everything that flies about for a moment: what gathers round a ball about to be struck and
//! trails behind it, turf under a slide, frost, fireworks for a goal, and the hearts, notes and
//! snores of whoever is showing off. All of it is one mesh, made again every frame.

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    image::Image,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::{
    Card, Kickabout, Teams,
    ball::RADIUS,
    paint::{Finish, Paint},
    play::{self, AWAY, Act, Body, Event, HOME, Holder, Mime, Phase, Power, Style, Timing},
};
use crate::character::villagers::club_color;
use crate::{quality, startup::Session, world::YardCamera};

/// The most there are at once.
const MOST: usize = 760;

/// What one looks like. The first eight are the pictures in [`pictures`], in that order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    Dot,
    /// Grows as it goes, and lies across `facing` if that is any way at all.
    Ring,
    Star,
    Heart,
    Snore,
    Note,
    Impact,
    Sweep,
    /// Drawn out along the way it flies.
    Streak,
    /// A scrap of paper, which turns over as it falls.
    Paper,
}

const PICTURES: u32 = 8;

#[derive(Clone, Copy)]
struct Spark {
    at: Vec3,
    velocity: Vec3,
    age: f32,
    lasts: f32,
    size: f32,
    color: Vec4,
    /// How fast it falls, or rises if less than none.
    weight: f32,
    look: Look,
    facing: Vec3,
}

#[derive(Component)]
pub(crate) struct Sparks {
    live: Vec<Spark>,
    dice: u32,
    /// Time not yet turned into something that comes steadily.
    owed: f32,
}

impl Sparks {
    fn roll(&mut self) -> f32 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        (self.dice >> 8) as f32 / (1 << 24) as f32
    }

    /// Any way at all, up to one long.
    fn any(&mut self) -> Vec3 {
        Vec3::new(self.roll(), self.roll(), self.roll()) * 2.0 - Vec3::ONE
    }

    fn add(&mut self, spark: Spark) {
        if self.live.len() < MOST {
            self.live.push(spark);
        }
    }

    /// `count` thrown out from one place.
    fn burst(&mut self, count: usize, at: Vec3, like: Spark, speed: f32) {
        let count = if quality::low() { count / 2 } else { count };
        for _ in 0..count {
            let way = self.any();
            let spark = Spark {
                at: at + way * 0.08,
                velocity: like.velocity + way * speed,
                lasts: like.lasts * (0.6 + 0.6 * self.roll()),
                size: like.size * (0.6 + 0.8 * self.roll()),
                ..like
            };
            self.add(spark);
        }
    }

    /// A ring that opens up at `at`, across `facing`.
    fn ring(&mut self, at: Vec3, facing: Vec3, color: Vec4, size: f32, lasts: f32) {
        self.add(Spark {
            at,
            facing,
            look: Look::Ring,
            weight: 0.0,
            ..soft(color, size, lasts)
        });
    }

    /// Lines thrown out from one place, `count` of them.
    fn flash(&mut self, count: usize, at: Vec3, color: Vec4, speed: f32) {
        let like = Spark {
            look: Look::Streak,
            weight: 0.0,
            ..soft(color, 0.05, 0.26)
        };
        self.burst(count, at, like, speed);
    }

    // Two offset cuts of the same silhouette leave a dark edge against sunlit grass.
    fn impact(&mut self, at: Vec3, size: f32, color: Vec4) {
        for (scale, tint) in [
            (1.09, Vec4::new(0.03, 0.025, 0.06, 0.95)),
            (1.0, color),
            (0.72, PALE),
        ] {
            self.add(Spark {
                at,
                weight: 0.0,
                look: Look::Impact,
                ..soft(tint, size * scale, 0.21)
            });
        }
    }

    fn sweep(&mut self, body: &Body, color: Vec4) {
        let way = Vec3::new(body.heading.x, 0.0, body.heading.y);
        let boot = Vec3::new(body.at.x, 0.14, body.at.y) + way * 0.42;
        for (size, tint) in [(1.18, color), (0.95, PALE)] {
            self.add(Spark {
                at: boot,
                velocity: way * 5.4,
                weight: 0.0,
                look: Look::Sweep,
                facing: way,
                ..soft(tint, size, 0.32)
            });
        }
    }

    /// Contact with the ball.
    fn struck(&mut self, ball: Vec3, shot: play::Shot, timing: Timing) {
        let color = tint(shot);
        let clean = timing == Timing::Gold || shot.fire;
        let header = shot.style == Style::Header;
        let air = header || matches!(shot.style, Style::Volley | Style::Bicycle);
        if header {
            self.ring(ball, Vec3::ZERO, ICE, 1.42, 0.34);
            self.impact(ball, 1.08, WATER);
        } else {
            self.impact(
                ball,
                if clean || air { 1.38 } else { 0.92 },
                if clean { FLAME } else { color },
            );
        }
        let big = if clean || air { 1.0 } else { 0.55 };
        let still = Spark {
            at: ball,
            weight: 0.0,
            ..soft(PALE, 0.95 * big, 0.13)
        };
        self.add(still);
        let ground = ball.with_y(0.05);
        if !header {
            self.ring(ground, Vec3::Y, color, 1.7 * big, 0.42);
        }
        self.flash(if clean || air { 22 } else { 8 }, ball, color, 9.0 * big);
        if clean || air {
            self.ring(ball, Vec3::ZERO, PALE, 1.1, 0.24);
            let star = Spark {
                look: Look::Star,
                ..soft(GOLD, 0.15, 0.6)
            };
            self.burst(9, ball, star, 4.6);
        }
        if ball.y < 0.4 {
            self.burst(10, ball, clod(), 1.8);
        }
    }

    fn hear(&mut self, game: &Kickabout, thrown: [Vec4; 3]) {
        let ball = game.now.ball.at;
        let play = &game.now;
        for &event in &game.happened {
            if !game.flashes && matches!(event, Event::Shot(_) | Event::Goal(_) | Event::ShowOff(_))
            {
                continue;
            }
            match event {
                Event::Shot(timing) => self.struck(ball, play.shot, timing),
                Event::Pass | Event::Lob | Event::Throw => {
                    let lofted = event != Event::Pass;
                    let color = if lofted { ICE } else { PALE };
                    self.ring(
                        ball,
                        play.ball.velocity,
                        color,
                        if lofted { 0.95 } else { 0.7 },
                        0.28,
                    );
                    self.flash(8, ball, color, 3.2);
                    self.burst(4, ball.with_y(0.05), clod(), 1.2);
                }
                Event::Slide(who) => {
                    let color = if play::side(who) == HOME {
                        FLAME
                    } else {
                        WATER
                    };
                    self.sweep(&play.bodies[who], color);
                    let body = &play.bodies[who];
                    self.burst(12, Vec3::new(body.at.x, 0.08, body.at.y), clod(), 2.8);
                }
                Event::SlideMiss(who) => {
                    let body = &play.bodies[who];
                    self.burst(8, Vec3::new(body.at.x, 0.06, body.at.y), clod(), 1.1);
                }
                Event::Foul(who) => {
                    let body = &play.bodies[who];
                    let at = Vec3::new(body.at.x, 0.08, body.at.y);
                    self.ring(at, Vec3::Y, ROSE, 1.0, 0.45);
                    self.flash(6, at + Vec3::Y * 0.3, ROSE, 2.6);
                }
                Event::SlideHit => {
                    self.impact(ball.with_y(0.36), 0.94, GOLD);
                    self.flash(10, ball, PALE, 6.0);
                }
                Event::Dash(who) => {
                    let body = &play.bodies[who];
                    let back = Vec3::new(-body.heading.x, 0.25, -body.heading.y);
                    let at = Vec3::new(body.at.x, 0.15, body.at.y);
                    let puff = Spark {
                        velocity: back * 2.2,
                        weight: -0.4,
                        ..soft(PALE, 0.34, 0.5)
                    };
                    self.burst(16, at, puff, 1.3);
                    let ring = at + Vec3::Y * 0.5;
                    self.ring(ring, back.with_y(0.0), PALE, 0.9, 0.3);
                }
                Event::ShowOff(_) => {
                    let star = Spark {
                        look: Look::Star,
                        velocity: Vec3::Y * 2.0,
                        ..soft(GOLD, 0.16, 0.9)
                    };
                    self.burst(16, ball + Vec3::Y, star, 3.0);
                }
                Event::Caught(_) => {
                    let star = Spark {
                        look: Look::Star,
                        ..soft(PALE, 0.15, 0.7)
                    };
                    self.burst(12, ball + Vec3::Y * 0.6, star, 3.2);
                }
                // Shown again, the ball is to be seen.
                Event::Goal(by) if game.replay.is_none() => {
                    let at = Vec3::new(ball.x, 1.2, 0.0);
                    let colors = if by == HOME { OURS } else { thrown };
                    let count = if by == HOME { 44 } else { 14 };
                    for color in colors {
                        let paper = Spark {
                            velocity: Vec3::new(-ball.x.signum() * 1.6, 5.2, 0.6),
                            lasts: 2.4,
                            size: 0.085,
                            weight: 4.2,
                            look: Look::Paper,
                            ..soft(color, 0.085, 2.4)
                        };
                        self.burst(count, at, paper, 3.4);
                    }
                }
                Event::Save(_) | Event::Block => {
                    self.burst(12, ball, soft(PALE, 0.18, 0.35), 3.0);
                }
                Event::Fence => self.burst(8, ball, soft(PALE, 0.16, 0.3), 2.2),
                Event::Post => self.burst(14, ball, soft(GOLD, 0.17, 0.4), 3.6),
                Event::Steal(_) => self.burst(10, ball, soft(PALE, 0.18, 0.35), 2.6),
                Event::Trick(_) => self.burst(12, ball, clod(), 2.0),
                Event::Power(side, power) => {
                    let near = play::outfield(side)
                        .map(|who| play.bodies[who].at)
                        .min_by(|a, b| {
                            let far = |at: &Vec2| game.collected.distance(*at);
                            far(a).total_cmp(&far(b))
                        })
                        .unwrap_or_default();
                    let at = Vec3::new(near.x, 0.8, near.y);
                    let color = power.color().to_linear().to_vec4();
                    self.burst(34, at, soft(color, 0.26, 0.7), 4.0);
                    let affected = if power == Power::Frost {
                        1 - side
                    } else {
                        side
                    };
                    for who in play::outfield(affected) {
                        let body = &play.bodies[who];
                        self.ring(
                            Vec3::new(body.at.x, 0.08, body.at.y),
                            Vec3::Y,
                            color,
                            1.5,
                            0.6,
                        );
                    }
                }
                _ => {}
            }
        }
    }

    /// What keeps coming for as long as something lasts.
    fn drift(&mut self, game: &Kickabout, dt: f32) {
        const EVERY: f32 = 1.0 / 60.0;
        self.owed = (self.owed + dt).min(EVERY * 4.0);
        while self.owed >= EVERY {
            self.owed -= EVERY;
            self.once(game);
        }
    }

    fn once(&mut self, game: &Kickabout) {
        let play = &game.now;
        let ball = game.ball_at();
        let burning = game.flashes && play.shot.fire && play.is_shot_or_goal();
        let armed = game.flashes
            && match play.holder {
                Holder::Feet(who) => play.has(play::side(who), Power::Fire),
                _ => false,
            };
        if burning || armed {
            for _ in 0..if burning { 3 } else { 1 } {
                let way = self.any();
                let hot = self.roll();
                self.add(Spark {
                    at: ball + way * RADIUS,
                    velocity: way * 0.6 + Vec3::Y * 0.9,
                    weight: -2.4,
                    ..soft(
                        FLAME.lerp(GOLD, hot),
                        if burning { 0.34 } else { 0.20 },
                        0.42,
                    )
                });
            }
        }
        if game.flashes {
            self.charge(game, ball);
        }
        self.trail(game, ball);
        if let Phase::Goal(scorer, since) = play.phase
            && game.flashes
            && play::side(scorer) == HOME
            && (0.5..3.6).contains(&since)
            && self.roll() < 0.06
        {
            self.firework(ball.x.signum());
        }
        for body in &play.bodies {
            self.act(body);
        }
        for (who, body) in play.bodies.iter().enumerate() {
            let side = play::side(who);
            let foot = Vec3::new(body.at.x, 0.06, body.at.y);
            let previous = game.before.bodies[who];
            if body.act == Act::Move
                && previous.velocity.length_squared() > 12.0
                && (body.velocity - previous.velocity).length_squared() > 0.14
                && self.roll() < 0.32
            {
                let skid = previous.velocity * 0.45;
                self.add(Spark {
                    at: foot,
                    velocity: Vec3::new(skid.x, 1.1, skid.y),
                    ..clod()
                });
            }
            if body.act == Act::Slide && body.velocity.length() > 2.0 {
                let ahead = body.heading * 0.5;
                let at = foot + Vec3::new(ahead.x, 0.0, ahead.y);
                self.burst(3, at, clod(), 2.1);
                self.add(Spark {
                    at,
                    velocity: Vec3::new(-body.velocity.x, 0.2, -body.velocity.y) * 0.35,
                    look: Look::Streak,
                    weight: 0.0,
                    ..soft(PALE.with_w(0.5), 0.045, 0.23)
                });
            }
            if play::keeps(who) && play.has(side, Power::Wall) && self.roll() < 0.10 {
                self.ring(
                    foot + Vec3::Y * 1.0,
                    Vec3::new(body.heading.x, 0.0, body.heading.y),
                    Power::Wall.color().to_linear().to_vec4(),
                    2.2,
                    0.5,
                );
            }
            let quick = play.has(side, Power::Boots) && body.velocity.length() > 2.5;
            if quick && self.roll() < 0.7 {
                let way = self.any() * 0.12;
                let color = Power::Boots.color().to_linear().to_vec4();
                self.add(Spark {
                    at: foot + way + Vec3::Y * 0.1,
                    velocity: Vec3::new(-body.velocity.x, 0.1, -body.velocity.y) * 0.55,
                    look: Look::Streak,
                    weight: 0.0,
                    ..soft(color, 0.065, 0.35)
                });
            }
            let cold = play.has(if side == HOME { AWAY } else { HOME }, Power::Frost);
            if cold && self.roll() < 0.07 {
                self.ring(foot, Vec3::Y, WATER.with_w(0.7), 1.15, 0.65);
            }
            if cold && self.roll() < 0.6 {
                let way = self.any();
                self.add(Spark {
                    at: foot + Vec3::new(way.x * 0.4, 0.8 + way.y * 0.7, way.z * 0.4),
                    velocity: Vec3::new(way.z * 0.2, -0.3, way.x * 0.2),
                    weight: 0.3,
                    look: Look::Star,
                    ..soft(ICE, 0.17, 0.85)
                });
            }
        }
    }

    /// Gathers round the ball while a shot is lined up, thicker as the bar fills and gold with it.
    fn charge(&mut self, game: &Kickabout, ball: Vec3) {
        let Some(aim) = game.now.aim else { return };
        let gold = Timing::of(aim.fill()) == Timing::Gold;
        let color = if gold { GOLD } else { PALE };
        if self.roll() < 0.25 + 0.6 * aim.fill() {
            let way = self.any().normalize_or(Vec3::Y);
            let way = way.with_y(way.y.abs());
            self.add(Spark {
                at: ball + way * 0.75,
                velocity: way * -3.0,
                look: if gold { Look::Star } else { Look::Dot },
                weight: 0.0,
                ..soft(color, if gold { 0.10 } else { 0.07 }, 0.26)
            });
        }
        if gold && self.roll() < 0.16 {
            self.ring(ball.with_y(0.05), Vec3::Y, GOLD, 0.8, 0.3);
        }
    }

    /// Left behind by a shot, each kind its own.
    fn trail(&mut self, game: &Kickabout, ball: Vec3) {
        let play = &game.now;
        let shot = play.shot;
        let speed = play.ball.velocity.length();
        if speed < 8.0 || play.holder != Holder::Nobody {
            return;
        }
        if !play.is_shot() {
            if play.phase == Phase::Play {
                let lofted = ball.y > 0.65;
                self.add(Spark {
                    at: ball,
                    velocity: play.ball.velocity * 0.08,
                    look: Look::Streak,
                    weight: 0.0,
                    ..soft(if lofted { ICE } else { PALE }, 0.035, 0.18)
                });
            }
            return;
        }
        let color = tint(shot);
        let clean = shot.timing == Timing::Gold || shot.fire;
        let way = self.any();
        match shot.style {
            // It pushes the air aside, now here and now there.
            Style::Knuckle => {
                if self.roll() < 0.5 {
                    self.ring(ball + way * 0.22, play.ball.velocity, ICE, 0.95, 0.4);
                }
                let aside = Vec3::Y.cross(play.ball.velocity).normalize_or_zero();
                for sign in [-1.0, 1.0] {
                    self.add(Spark {
                        at: ball + aside * sign * RADIUS * 1.6,
                        velocity: aside * sign * 1.8 - play.ball.velocity * 0.08,
                        look: Look::Streak,
                        weight: 0.0,
                        ..soft(ICE, 0.055, 0.32)
                    });
                }
            }
            Style::Bicycle => {
                let hue = self.roll();
                self.add(Spark {
                    at: ball + way * RADIUS,
                    velocity: way * 0.8,
                    look: Look::Star,
                    weight: 0.6,
                    ..soft(rainbow(hue), 0.13, 0.7)
                });
            }
            _ => {}
        }
        if clean {
            if self.roll() < 0.2 {
                self.ring(ball, play.ball.velocity, color, 0.6, 0.3);
            }
            self.add(Spark {
                at: ball + way * RADIUS * 1.4,
                velocity: play.ball.velocity * 0.12 + way * 0.5,
                look: Look::Streak,
                weight: 0.0,
                ..soft(color, 0.04, 0.32)
            });
        }
    }

    /// One goes off over the goal at this end.
    fn firework(&mut self, end: f32) {
        let hue = self.roll();
        let at = Vec3::new(
            end * (8.0 + 5.0 * self.roll()),
            2.6 + 1.4 * self.roll(),
            -4.0 + 6.0 * self.roll(),
        );
        let color = rainbow(hue);
        let spark = Spark {
            look: Look::Star,
            weight: 2.0,
            ..soft(color, 0.13, 0.9)
        };
        self.burst(18, at, spark, 5.2);
        self.flash(12, at, color.lerp(PALE, 0.5), 8.0);
        self.ring(at, Vec3::ZERO, color, 1.3, 0.35);
    }

    /// What goes with something acted out, or with a dash.
    fn act(&mut self, body: &Body) {
        let foot = Vec3::new(body.at.x, 0.06, body.at.y);
        let ahead = Vec3::new(body.heading.x, 0.0, body.heading.y);
        let over = foot + Vec3::Y * 1.65;
        if body.act == Act::Dash {
            for _ in 0..3 {
                let way = self.any();
                self.add(Spark {
                    at: foot + Vec3::Y * (0.75 + 0.65 * way.y) + way.with_y(0.0) * 0.26,
                    velocity: -ahead * 5.0,
                    look: Look::Streak,
                    weight: 0.0,
                    ..soft(PALE, 0.045, 0.3)
                });
            }
            return;
        }
        let Act::Mime(mime) = body.act else { return };
        let (often, like) = match mime {
            Mime::Robot | Mime::Floss | Mime::Bow => {
                let hue = self.roll();
                (0.05, rising(Look::Note, rainbow(hue), 0.15))
            }
            Mime::Nap => (0.03, rising(Look::Snore, PALE, 0.17)),
            Mime::Baby | Mime::Kiss => (0.07, rising(Look::Heart, ROSE, 0.14)),
            Mime::Chicken => (
                0.10,
                Spark {
                    at: Vec3::Y * -0.8,
                    velocity: Vec3::Y * 0.8,
                    look: Look::Paper,
                    weight: 1.4,
                    ..soft(PALE.with_w(1.0), 0.07, 1.1)
                },
            ),
            Mime::Row => (0.22, drop_at(-1.4)),
            Mime::Knees if body.velocity.length() > 1.2 => (0.8, clod()),
            // Steam out of both ears.
            Mime::Stomp => (
                0.22,
                Spark {
                    velocity: Vec3::Y * 1.3,
                    weight: -0.6,
                    ..soft(STEAM, 0.16, 0.6)
                },
            ),
            Mime::Pound | Mime::Despair => (0.10, drop_at(-0.4)),
            _ => return,
        };
        if self.roll() < often {
            let way = self.any();
            let at = if mime == Mime::Nap {
                over - Vec3::Y
            } else {
                over
            };
            let at = if mime == Mime::Knees { foot } else { at };
            self.add(Spark {
                at: at + like.at + way.with_y(0.0) * 0.32,
                velocity: like.velocity + way * 0.5,
                ..like
            });
        }
    }

    fn fly(&mut self, dt: f32) {
        for spark in &mut self.live {
            spark.age += dt;
            spark.velocity.y -= spark.weight * dt;
            // Paper hardly carries on through the air.
            spark.velocity *= (-dt * if spark.look == Look::Paper { 1.6 } else { 2.6 }).exp();
            spark.at += spark.velocity * dt;
            if spark.at.y < 0.03 {
                spark.at.y = 0.03;
                spark.velocity = Vec3::ZERO;
            }
        }
        self.live.retain(|spark| spark.age < spark.lasts);
    }
}

const FLAME: Vec4 = Vec4::new(1.0, 0.24, 0.03, 0.9);
const GOLD: Vec4 = Vec4::new(1.0, 0.72, 0.20, 0.9);
const ICE: Vec4 = Vec4::new(0.66, 0.87, 1.0, 0.85);
const PALE: Vec4 = Vec4::new(1.0, 0.95, 0.84, 0.8);
const TURF: Vec4 = Vec4::new(0.16, 0.20, 0.06, 1.0);
/// The paper thrown for each side, in the colours of its shirts.
const OURS: [Vec4; 3] = [
    Vec4::new(0.74, 0.15, 0.03, 1.0),
    Vec4::new(0.93, 0.85, 0.68, 1.0),
    Vec4::new(1.0, 0.60, 0.08, 1.0),
];
fn theirs(club: &str) -> [Vec4; 3] {
    let color = Srgba::hex(club_color(club)).expect("the cast has hex colours");
    let color = LinearRgba::from(color).to_vec4();
    [color * 0.8, OURS[1], color.lerp(Vec4::ONE, 0.18)].map(|color| color.with_w(1.0))
}

const ROSE: Vec4 = Vec4::new(0.92, 0.16, 0.24, 1.0);
const WATER: Vec4 = Vec4::new(0.24, 0.55, 0.92, 0.95);
const STEAM: Vec4 = Vec4::new(0.92, 0.92, 0.94, 0.7);

/// The colour a shot leaves in the air.
fn tint(shot: play::Shot) -> Vec4 {
    match shot.style {
        _ if shot.fire => FLAME,
        Style::Knuckle => ICE,
        _ => GOLD,
    }
}

/// Once round, from red through to violet, a little dusty.
pub(super) fn rainbow(share: f32) -> Vec4 {
    LinearRgba::from(Hsla::hsl(share * 300.0, 0.82, 0.58))
        .to_vec4()
        .with_w(0.95)
}

/// Floats up from over somebody's head.
fn rising(look: Look, color: Vec4, size: f32) -> Spark {
    Spark {
        velocity: Vec3::Y * 1.3,
        look,
        weight: -0.2,
        ..soft(color, size, 1.3)
    }
}

/// Water thrown up `below` the top of somebody's head.
fn drop_at(below: f32) -> Spark {
    Spark {
        at: Vec3::Y * below,
        velocity: Vec3::Y * 1.6,
        weight: 7.0,
        ..soft(WATER, 0.09, 0.6)
    }
}

fn soft(color: Vec4, size: f32, lasts: f32) -> Spark {
    Spark {
        at: Vec3::ZERO,
        velocity: Vec3::ZERO,
        age: 0.0,
        lasts,
        size,
        color,
        weight: 1.5,
        look: Look::Dot,
        facing: Vec3::ZERO,
    }
}

/// A bit of torn-up grass.
fn clod() -> Spark {
    Spark {
        velocity: Vec3::Y * 1.8,
        weight: 9.0,
        look: Look::Paper,
        ..soft(TURF, 0.045, 0.5)
    }
}

pub(crate) fn lay(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Paint>>,
    mut images: ResMut<Assets<Image>>,
) {
    let indices = (0..MOST as u32)
        .flat_map(|index| {
            let a = index * 4;
            [a, a + 1, a + 2, a, a + 2, a + 3]
        })
        .collect();
    let points = MOST * 4;
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0; 3]; points])
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; points])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.5; 2]; points])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0; 4]; points])
    .with_inserted_indices(Indices::U32(indices));
    let dot = StandardMaterial {
        base_color_texture: Some(images.add(pictures())),
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    };
    commands.spawn((
        Sparks {
            live: Vec::with_capacity(MOST),
            dice: 0x51ab,
            owed: 0.0,
        },
        DespawnOnExit(Session::Pitch),
        NotShadowCaster,
        NoFrustumCulling,
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(paints.add(Paint::like(&dot, Finish::Flat))),
    ));
}

/// The pictures side by side, white, for each to be given its colour.
fn pictures() -> Image {
    const ACROSS: u32 = 48;
    let wide = ACROSS * PICTURES;
    let data = (0..wide * ACROSS)
        .flat_map(|index| {
            let (x, y) = (index % wide, index / wide);
            let at = Vec2::new((x % ACROSS) as f32, y as f32) + 0.5;
            let at = (at / ACROSS as f32 * 2.0 - 1.0) * Vec2::new(1.0, -1.0) * 1.06;
            let there = drawn(x / ACROSS, at).clamp(0.0, 1.0);
            [255, 255, 255, (there * 255.0) as u8]
        })
        .collect();
    Image::new(
        Extent3d {
            width: wide,
            height: ACROSS,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// How much of picture `which` there is at `at`, from -1 to 1 each way with Y up.
fn drawn(which: u32, at: Vec2) -> f32 {
    /// From nothing to all of it over about a pixel.
    const EDGE: f32 = 16.0;
    let line = |from: Vec2, to: Vec2, thick: f32| {
        let along = to - from;
        let share = ((at - from).dot(along) / along.length_squared()).clamp(0.0, 1.0);
        (thick - at.distance(from + along * share)) * EDGE
    };
    let far = at.length();
    match which {
        0 => (1.0 - far) * 2.6,
        1 => 1.0 - (far - 0.82).abs() * 7.0,
        2 => {
            // From the tips in to the notches between them.
            let fifth = std::f32::consts::TAU / 5.0;
            let turn = (at.x.atan2(at.y) / fifth).rem_euclid(1.0);
            let notch = 1.0 - (turn * 2.0 - 1.0).abs();
            (0.98 / (1.0 + 1.35 * notch) - far) * EDGE
        }
        3 => {
            let (x, y) = (at.x * 1.25, at.y * 1.25 + 0.12);
            let round = x * x + y * y - 1.0;
            -(round * round * round - x * x * y * y * y) * EDGE
        }
        4 => {
            let corner = |x: f32, y: f32| Vec2::new(x * 0.58, y * 0.66);
            line(corner(-1.0, 1.0), corner(1.0, 1.0), 0.17)
                .max(line(corner(1.0, 1.0), corner(-1.0, -1.0), 0.17))
                .max(line(corner(-1.0, -1.0), corner(1.0, -1.0), 0.17))
        }
        6 => {
            // Alternating long and short points around an open centre.
            let angle = at.y.atan2(at.x);
            let tooth = (angle * 12.0).cos().max(0.0);
            let reach = 0.52 + tooth * (0.34 + 0.12 * (angle * 6.0).cos());
            (reach - far).min(far - 0.31) * EDGE
        }
        7 => {
            // The offset inner edge tapers to a point on either side of the boot.
            let inside = (at + Vec2::Y * 0.46).length();
            (0.97 - far).min(inside - 0.96) * EDGE
        }
        _ => {
            let head = (at - Vec2::new(-0.24, -0.56)) * Vec2::new(0.8, 1.05);
            ((0.30 - head.length()) * EDGE)
                .max(line(Vec2::new(0.08, -0.5), Vec2::new(0.08, 0.80), 0.09))
                .max(line(Vec2::new(0.08, 0.80), Vec2::new(0.60, 0.36), 0.14))
        }
    }
}

pub(crate) fn show(
    game: Res<Kickabout>,
    teams: Res<Teams>,
    time: Res<Time>,
    cameras: Query<&Transform, With<YardCamera>>,
    mut sparks: Query<(&mut Sparks, &Mesh3d)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drawn: Local<bool>,
) {
    let (Ok(camera), Ok((mut sparks, mesh))) = (cameras.single(), sparks.single_mut()) else {
        return;
    };
    // They hang in the air while the game is paused.
    let paused = game.card == Some(Card::Paused);
    let dt = if paused {
        0.0
    } else {
        time.delta_secs().min(0.05) * game.pace()
    };
    sparks.hear(&game, theirs(teams.club));
    if game.card.is_none() && game.pace() > 0.0 {
        sparks.drift(&game, dt);
    }
    sparks.fly(dt);
    // Once empty it only has to be told so once.
    let any = !sparks.live.is_empty();
    if !any && !*drawn {
        return;
    }
    *drawn = any;
    let Some(mut mesh) = meshes.get_mut(&mesh.0) else {
        return;
    };
    let (right, up) = (*camera.right(), *camera.up());
    let mut positions = Vec::with_capacity(MOST * 4);
    let mut uvs = Vec::with_capacity(MOST * 4);
    let mut colors = Vec::with_capacity(MOST * 4);
    for (index, spark) in sparks.live.iter().enumerate() {
        let left = 1.0 - spark.age / spark.lasts;
        let (mut wide, mut high) = (right * spark.size, up * spark.size);
        let mut color = spark.color;
        let mut picture = spark.look as u32;
        match spark.look {
            Look::Paper => {
                // Over and over, each at its own pace.
                let turn = spark.age * (5.0 + (index % 7) as f32);
                wide *= turn.cos();
                high = high * 0.7 + right * spark.size * 0.3 * turn.sin();
                color.w *= (left * 4.0).min(1.0);
            }
            Look::Ring => {
                if let Some(facing) = spark.facing.try_normalize() {
                    let (one, other) = facing.any_orthonormal_pair();
                    (wide, high) = (one * spark.size, other * spark.size);
                }
                // Fast to open, then slower.
                let open = 1.0 - left * left * 0.85;
                (wide, high) = (wide * open, high * open);
                color.w *= left;
            }
            Look::Impact => {
                let radius = 1.0 - 0.62 * left.powi(3);
                wide *= radius;
                high *= radius;
                color.w *= (left * 2.5).min(1.0);
            }
            Look::Sweep => {
                let across = spark.facing.cross(Vec3::Y);
                wide = across * spark.size * (1.0 - 0.55 * left * left);
                high = spark.facing * spark.size * (0.38 + left * 0.23);
                color.w *= (left * 2.0).min(1.0);
            }
            Look::Streak => {
                let along = spark.velocity.normalize_or(up);
                let aside = along.cross(camera.back().as_vec3()).normalize_or(right);
                let long = 0.08 + spark.velocity.length() * 0.05;
                (wide, high) = (aside * spark.size * left, along * long);
                color.w *= left;
                picture = Look::Dot as u32;
            }
            Look::Star => {
                let turn = spark.age * 4.0 + index as f32;
                let (sin, cos) = turn.sin_cos();
                let size = left.sqrt();
                (wide, high) = (
                    (wide * cos + high * sin) * size,
                    (high * cos - wide * sin) * size,
                );
            }
            Look::Heart | Look::Snore | Look::Note => {
                // Out of nothing, then swaying off.
                let size = (spark.age * 7.0).min(1.0);
                let sway = (spark.age * 5.0 + index as f32).sin() * 0.25;
                (wide, high) = ((wide + high * sway) * size, (high - wide * sway) * size);
                color.w *= (left * 3.0).min(1.0);
            }
            Look::Dot => {
                (wide, high) = (wide * (0.4 + 0.6 * left), high * (0.4 + 0.6 * left));
                color.w *= left;
            }
        }
        for (across, along) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            positions.push((spark.at + wide * across + high * along).to_array());
            uvs.push(if spark.look == Look::Paper {
                [0.5 / PICTURES as f32, 0.5]
            } else {
                let x = 0.5 + 0.49 * across;
                [(picture as f32 + x) / PICTURES as f32, 0.5 - 0.49 * along]
            });
            colors.push(color.to_array());
        }
    }
    positions.resize(MOST * 4, [0.0; 3]);
    uvs.resize(MOST * 4, [0.0; 2]);
    colors.resize(MOST * 4, [0.0; 4]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::football::play::{Input, Level, STEP};

    #[test]
    fn a_missed_slide_has_turf_while_a_foul_has_a_red_warning() {
        let mut game = Kickabout::new(4, Level::Normal);
        let mut sparks = Sparks {
            live: Vec::new(),
            dice: 3,
            owed: 0.0,
        };
        game.happened = vec![Event::SlideMiss(0)];
        sparks.hear(&game, theirs("town"));
        assert!(!sparks.live.is_empty());
        assert!(
            sparks
                .live
                .iter()
                .all(|s| s.look == Look::Paper && s.color == TURF)
        );
        sparks.live.clear();
        game.happened = vec![Event::Foul(0)];
        sparks.hear(&game, theirs("town"));
        assert!(
            sparks
                .live
                .iter()
                .any(|s| s.look == Look::Ring && s.color == ROSE)
        );
        assert!(!sparks.live.iter().any(|s| s.look == Look::Impact));
        sparks.fly(1.0);
        assert!(sparks.live.is_empty());
    }

    #[test]
    fn impacts_leave_the_ball_clear_and_slides_follow_the_boot() {
        let mut game = Kickabout::new(4, Level::Normal);
        let mut sparks = Sparks {
            live: Vec::new(),
            dice: 3,
            owed: 0.0,
        };
        assert!(drawn(Look::Impact as u32, Vec2::ZERO) <= 0.0);
        for style in [Style::Curl, Style::Header] {
            sparks.live.clear();
            game.now.shot.style = style;
            game.happened = vec![Event::Shot(Timing::Good)];
            sparks.hear(&game, theirs("town"));
            assert!(sparks.live.iter().any(|s| s.look == Look::Impact));
            assert_eq!(
                sparks
                    .live
                    .iter()
                    .any(|s| s.look == Look::Ring && s.color == ICE),
                style == Style::Header
            );
        }
        sparks.live.clear();
        game.happened = vec![Event::Slide(0)];
        sparks.hear(&game, theirs("town"));
        let sweep = sparks.live.iter().find(|s| s.look == Look::Sweep).unwrap();
        assert!(sweep.velocity.x > 0.0 && sweep.at.y < 0.2);
        assert!(!sparks.live.iter().any(|s| s.look == Look::Impact));
        game.happened = vec![Event::SlideHit];
        sparks.hear(&game, theirs("town"));
        assert!(sparks.live.iter().any(|s| s.look == Look::Impact));
        sparks.fly(0.6);
        assert!(sparks.live.is_empty());
    }

    #[test]
    fn passes_lobs_and_throws_have_contact_and_flight_effects() {
        let mut game = Kickabout::new(4, Level::Normal);
        let mut sparks = Sparks {
            live: Vec::new(),
            dice: 3,
            owed: 0.0,
        };
        for event in [Event::Pass, Event::Lob, Event::Throw] {
            sparks.live.clear();
            game.happened = vec![event];
            sparks.hear(&game, theirs("town"));
            assert!(sparks.live.iter().any(|s| s.look == Look::Ring));
            assert!(sparks.live.iter().any(|s| s.look == Look::Streak));
        }
        sparks.live.clear();
        game.now.holder = Holder::Nobody;
        game.now.ball.velocity = Vec3::new(12.0, 3.0, 0.0);
        game.now.ball.at.y = 1.0;
        sparks.trail(&game, game.now.ball.at);
        assert!(sparks.live.iter().any(|s| s.color == ICE));
        sparks.fly(1.0);
        assert!(sparks.live.is_empty());
    }

    #[test]
    fn each_power_marks_its_players_and_expires_within_the_particle_budget() {
        for power in Power::ALL {
            let mut game = Kickabout::new(4, Level::Normal);
            game.now.pads.clear();
            game.now.pads.push(play::Pad {
                at: game.now.bodies[0].at,
                power,
                age: 0.0,
            });
            game.now.step(Input::default());
            assert!(game.now.has(HOME, power));
            game.now.holder = Holder::Feet(0);
            game.now.bodies[0].velocity = Vec2::X * 4.0;
            let mut sparks = Sparks {
                live: Vec::new(),
                dice: 3,
                owed: 0.0,
            };
            for _ in 0..60 {
                sparks.once(&game);
                sparks.fly(STEP);
            }
            assert!(!sparks.live.is_empty(), "{power:?}");
            assert!(sparks.live.len() < MOST, "{power:?}");
            if power == Power::Frost {
                assert!(
                    sparks
                        .live
                        .iter()
                        .any(|s| s.look == Look::Star && s.color == ICE)
                );
            }
            if power == Power::Wall {
                assert!(sparks.live.iter().any(|s| s.look == Look::Ring));
            }
            sparks.fly(4.0);
            assert!(sparks.live.is_empty());
        }
    }

    #[test]
    fn whatever_flies_about_is_soon_gone_and_never_too_much() {
        let mut game = Kickabout::new(4, Level::Legend);
        let mut sparks = Sparks {
            live: Vec::new(),
            dice: 3,
            owed: 0.0,
        };
        let mut most = 0;
        for _ in 0..60 * 90 {
            let input = Input {
                taunt: (game.now.clock as u32).is_multiple_of(9),
                ..default()
            };
            game.play(STEP, input);
            sparks.hear(&game, theirs("town"));
            sparks.drift(&game, STEP);
            sparks.fly(STEP);
            most = most.max(sparks.live.len());
        }
        assert!((20..=MOST).contains(&most), "{most}");
        for _ in 0..60 * 4 {
            sparks.fly(STEP);
        }
        assert!(sparks.live.is_empty());
    }

    #[test]
    fn every_picture_is_there_and_keeps_off_its_neighbours() {
        for which in 0..PICTURES {
            let spots = (0..400).map(|index| {
                let at = Vec2::new((index % 20) as f32, (index / 20) as f32);
                at / 9.5 - 1.0
            });
            let filled = spots.filter(|&at| drawn(which, at) > 0.5).count();
            assert!((40..340).contains(&filled), "{which}: {filled}");
            for along in -10..=10 {
                let at = Vec2::new(1.06, along as f32 * 0.106);
                assert!(
                    drawn(which, at) <= 0.0 && drawn(which, -at) <= 0.0,
                    "{which}"
                );
            }
        }
    }
}
