//! Everything that flies about for a moment: flames behind a burning ball, turf under a slide,
//! frost, and paper when somebody scores. All of it is one mesh, made again every frame.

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
    Kickabout,
    ball::RADIUS,
    paint::{Finish, Paint},
    play::{self, AWAY, Act, Event, HOME, Holder, Power, Style, Timing},
};
use crate::{quality, startup::Session, world::YardCamera};

/// The most there are at once.
const MOST: usize = 420;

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
    /// A scrap of paper, which turns over as it falls, and not a soft dot.
    paper: bool,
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

    fn hear(&mut self, game: &Kickabout) {
        let ball = game.now.ball.at;
        let play = &game.now;
        for &event in &game.happened {
            match event {
                Event::Shot(timing) => {
                    let shot = play.shot;
                    let color = if shot.fire {
                        FLAME
                    } else if shot.style == Style::Knuckle {
                        ICE
                    } else {
                        GOLD
                    };
                    let hard = timing == Timing::Gold || shot.fire;
                    let air = matches!(shot.style, Style::Volley | Style::Bicycle);
                    let count = if air || hard { 26 } else { 6 };
                    self.burst(count, ball, soft(color, 0.24, 0.5), 4.4);
                    if ball.y < 0.4 {
                        self.burst(8, ball, clod(), 1.6);
                    }
                }
                Event::Goal(by) => {
                    let at = Vec3::new(ball.x, 1.2, 0.0);
                    let colors = if by == HOME { OURS } else { THEIRS };
                    let count = if by == HOME { 44 } else { 14 };
                    for color in colors {
                        let paper = Spark {
                            velocity: Vec3::new(-ball.x.signum() * 1.6, 5.2, 0.6),
                            lasts: 2.4,
                            size: 0.085,
                            weight: 4.2,
                            paper: true,
                            ..soft(color, 0.085, 2.4)
                        };
                        self.burst(count, at, paper, 3.4);
                    }
                }
                Event::Save(_) | Event::Block => {
                    self.burst(12, ball, soft(PALE, 0.18, 0.35), 3.0);
                }
                Event::Post => self.burst(14, ball, soft(GOLD, 0.17, 0.4), 3.6),
                Event::Steal(_) => self.burst(10, ball, soft(PALE, 0.18, 0.35), 2.6),
                Event::Spin => self.burst(12, ball, clod(), 2.0),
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
        let burning = play.shot.fire && play.is_shot_or_goal();
        let armed = match play.holder {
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
        for (who, body) in play.bodies.iter().enumerate() {
            let side = play::side(who);
            let foot = Vec3::new(body.at.x, 0.06, body.at.y);
            if body.act == Act::Slide && body.velocity.length() > 2.0 {
                let ahead = body.heading * 0.5;
                let at = foot + Vec3::new(ahead.x, 0.0, ahead.y);
                self.burst(2, at, clod(), 1.5);
            }
            if play::keeps(who) {
                continue;
            }
            let quick = play.has(side, Power::Boots) && body.velocity.length() > 2.5;
            if quick && self.roll() < 0.7 {
                let way = self.any() * 0.12;
                let color = Power::Boots.color().to_linear().to_vec4();
                self.add(Spark {
                    at: foot + way + Vec3::Y * 0.1,
                    weight: -0.6,
                    ..soft(color, 0.21, 0.55)
                });
            }
            let cold = play.has(if side == HOME { AWAY } else { HOME }, Power::Frost);
            if cold && self.roll() < 0.5 {
                let way = self.any();
                self.add(Spark {
                    at: foot + Vec3::new(way.x * 0.4, 0.8 + way.y * 0.7, way.z * 0.4),
                    velocity: Vec3::new(way.z * 0.2, -0.3, way.x * 0.2),
                    weight: 0.3,
                    ..soft(ICE, 0.19, 0.8)
                });
            }
        }
    }

    fn fly(&mut self, dt: f32) {
        for spark in &mut self.live {
            spark.age += dt;
            spark.velocity.y -= spark.weight * dt;
            // Paper hardly carries on through the air.
            spark.velocity *= (-dt * if spark.paper { 1.6 } else { 2.6 }).exp();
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
const THEIRS: [Vec4; 3] = [
    Vec4::new(0.04, 0.12, 0.33, 1.0),
    Vec4::new(0.93, 0.85, 0.68, 1.0),
    Vec4::new(0.20, 0.40, 0.62, 1.0),
];

fn soft(color: Vec4, size: f32, lasts: f32) -> Spark {
    Spark {
        at: Vec3::ZERO,
        velocity: Vec3::ZERO,
        age: 0.0,
        lasts,
        size,
        color,
        weight: 1.5,
        paper: false,
    }
}

/// A bit of torn-up grass.
fn clod() -> Spark {
    Spark {
        velocity: Vec3::Y * 1.8,
        weight: 9.0,
        paper: true,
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
        base_color_texture: Some(images.add(dot())),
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

/// A white dot, solid in the middle and gone at the edge.
fn dot() -> Image {
    const ACROSS: u32 = 32;
    let data = (0..ACROSS * ACROSS)
        .flat_map(|index| {
            let at = Vec2::new((index % ACROSS) as f32, (index / ACROSS) as f32);
            let far = (at + 0.5).distance(Vec2::splat(ACROSS as f32 / 2.0)) / (ACROSS as f32 / 2.0);
            let there = (1.0 - far).clamp(0.0, 1.0) * 2.6;
            [255, 255, 255, (there.min(1.0) * 255.0) as u8]
        })
        .collect();
    Image::new(
        Extent3d {
            width: ACROSS,
            height: ACROSS,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

pub(crate) fn show(
    game: Res<Kickabout>,
    time: Res<Time>,
    cameras: Query<&Transform, With<YardCamera>>,
    mut sparks: Query<(&mut Sparks, &Mesh3d)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drawn: Local<bool>,
) {
    let (Ok(camera), Ok((mut sparks, mesh))) = (cameras.single(), sparks.single_mut()) else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    sparks.hear(&game);
    if game.card.is_none() {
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
        if spark.paper {
            // Over and over, each at its own pace.
            let turn = spark.age * (5.0 + (index % 7) as f32);
            wide *= turn.cos();
            high = high * 0.7 + right * spark.size * 0.3 * turn.sin();
            color.w *= (left * 4.0).min(1.0);
        } else {
            (wide, high) = (wide * (0.4 + 0.6 * left), high * (0.4 + 0.6 * left));
            color.w *= left;
        }
        for (across, along) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            positions.push((spark.at + wide * across + high * along).to_array());
            uvs.push(if spark.paper {
                [0.5, 0.5]
            } else {
                [0.5 + 0.5 * across, 0.5 + 0.5 * along]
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
    fn whatever_flies_about_is_soon_gone_and_never_too_much() {
        let mut game = Kickabout::new(4, Level::Legend);
        let mut sparks = Sparks {
            live: Vec::new(),
            dice: 3,
            owed: 0.0,
        };
        let mut most = 0;
        for _ in 0..60 * 90 {
            game.play(STEP, Input::default());
            sparks.hear(&game);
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
}
