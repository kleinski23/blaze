//! What is laid over the game to read it by: a ring and an arrow for whoever is being played,
//! the star that is aimed, soft shadows, and the streak behind a hard shot. The ball too.

use std::f32::consts::FRAC_PI_2;

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::{
    Kickabout, TRAIL,
    ball::RADIUS,
    paint::{Finish, Paint},
    pitch,
    play::{self, ALL, Aim, Holder, Phase, Power, Style, Timing, WAITS},
    sparks,
};
use crate::{quality, startup::Session, world::YardCamera};

#[derive(Component, Clone, Copy, PartialEq)]
pub(crate) enum Mark {
    Ball,
    /// Under and over the one being played.
    Ring,
    Arrow,
    /// Under the one a pass would go to.
    Mate,
    /// In the goal, while a shot is lined up.
    Star,
    /// Closes on the star, and meets it when the bar turns gold.
    Closing,
    /// The dark patch under the ball, then under everybody.
    BallShade,
    Shade(usize),
    /// Where a high ball comes down.
    Landing,
    /// A power that waits to be run over, and the ring on the ground under it.
    Emblem(usize, Power),
    Under(usize),
}

/// A mark that turns to the camera.
#[derive(Component)]
pub(crate) struct Facing;

/// The streak behind the ball.
#[derive(Component)]
pub(crate) struct Streak;

const GOLD: Color = Color::linear_rgb(3.0, 1.95, 0.05);

pub(crate) fn lay(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Paint>>,
) {
    let marks = [
        (
            Mark::Ring,
            pitch::ring(0.45, 0.10, 0),
            GOLD.with_alpha(0.95),
        ),
        (Mark::Arrow, pitch::pointer(), GOLD),
        (
            Mark::Mate,
            pitch::ring(0.36, 0.05, 6),
            Color::srgba(1.0, 0.98, 0.90, 0.75),
        ),
        (
            Mark::Landing,
            pitch::ring(0.34, 0.07, 4),
            Color::srgba(1.0, 0.82, 0.24, 0.9),
        ),
        (
            Mark::Under(0),
            pitch::ring(0.62, 0.07, 0),
            Color::srgba(1.0, 0.97, 0.86, 0.8),
        ),
        (
            Mark::Under(1),
            pitch::ring(0.62, 0.07, 0),
            Color::srgba(1.0, 0.97, 0.86, 0.8),
        ),
        (Mark::Star, pitch::star(5, 0.52, GOLD), Color::WHITE),
        (
            Mark::Closing,
            pitch::ring(1.0, 0.09, 0),
            Color::srgba(1.0, 0.97, 0.86, 0.95),
        ),
    ];
    for (mark, mesh, color) in marks {
        let mut laid = commands.spawn((
            mark,
            DespawnOnExit(Session::Pitch),
            NotShadowCaster,
            NoFrustumCulling,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(paints.add(Paint::flat(color))),
            Transform::default(),
            Visibility::Hidden,
        ));
        if matches!(mark, Mark::Arrow | Mark::Star | Mark::Closing) {
            laid.insert(Facing);
        }
    }
    let bright = paints.add(Paint::flat(Color::WHITE));
    for power in Power::ALL {
        let mesh = meshes.add(pitch::emblem(power));
        for slot in 0..2 {
            commands.spawn((
                Mark::Emblem(slot, power),
                DespawnOnExit(Session::Pitch),
                NotShadowCaster,
                NoFrustumCulling,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(bright.clone()),
                Transform::default(),
                Visibility::Hidden,
            ));
        }
    }
    // Low graphics has no sun shadows, so everyone gets a patch there, and a darker one.
    let (bodies, dark) = if quality::low() {
        (ALL, 0.75)
    } else {
        (0, 0.28)
    };
    let shade = paints.add(Paint::flat(Color::WHITE.with_alpha(dark)));
    commands.spawn((
        Streak,
        DespawnOnExit(Session::Pitch),
        NotShadowCaster,
        NoFrustumCulling,
        Mesh3d(meshes.add(ribbon())),
        MeshMaterial3d(paints.add(Paint::flat(Color::WHITE.with_alpha(0.999)))),
        Visibility::Hidden,
    ));
    let leather = StandardMaterial {
        perceptual_roughness: 0.5,
        ..default()
    };
    commands.spawn((
        Mark::Ball,
        DespawnOnExit(Session::Pitch),
        Mesh3d(meshes.add(pitch::ball())),
        MeshMaterial3d(paints.add(Paint::like(&leather, Finish::Smooth))),
        Transform::default(),
    ));
    let patch = meshes.add(pitch::shade());
    let shades = std::iter::once(Mark::BallShade).chain((0..bodies).map(Mark::Shade));
    for mark in shades {
        commands.spawn((
            mark,
            DespawnOnExit(Session::Pitch),
            NotShadowCaster,
            Mesh3d(patch.clone()),
            MeshMaterial3d(shade.clone()),
            Transform::default(),
        ));
    }
}

/// How big the closing ring is about the star: wide at first, and just round it at the gold.
fn closing(aim: &Aim) -> f32 {
    let left = (1.0 - aim.fill() / play::GOLD.0).max(0.0);
    0.30 + 0.95 * left
}

/// Flat on the ground at `at`, a hair above whatever lies there already.
fn flat(at: Vec2, up: f32, size: f32) -> Transform {
    Transform::from_xyz(at.x, up, at.y)
        .with_rotation(Quat::from_rotation_x(-FRAC_PI_2))
        .with_scale(Vec3::splat(size))
}

pub(crate) fn show(
    game: Res<Kickabout>,
    time: Res<Time>,
    mut marks: Query<(&Mark, &mut Transform, &mut Visibility)>,
) {
    let play = &game.now;
    // Nobody is being played while a goal is shown again.
    let playing = play.phase == Phase::Play && game.replay.is_none();
    let beat = time.elapsed_secs();
    let (lead, mate) = (game.body(play.lead), game.body(play.mate()));
    // Grows as it lands, blinks before it goes.
    let waiting = |slot: usize| {
        let pad = play.pads.get(slot).filter(|_| playing)?;
        let left = WAITS - pad.age;
        let shown = left > 3.0 || (left * 5.0).sin() > -0.4;
        shown.then_some((pad, (pad.age / 0.3).min(1.0)))
    };
    for (mark, mut at, mut shown) in &mut marks {
        let place = match *mark {
            Mark::Ball => {
                let ball = game.ball_at();
                let turn = game.before.ball.turn.slerp(play.ball.turn, game.share());
                Some(Transform::from_translation(ball).with_rotation(turn))
            }
            Mark::BallShade => {
                let ball = game.ball_at();
                let up = (ball.y - RADIUS).clamp(0.0, 4.0);
                Some(flat(ball.xz(), 0.022, 0.64 + up * 0.16))
            }
            Mark::Shade(who) => Some(flat(game.body(who).at, 0.016, 1.2)),
            Mark::Landing => play
                .landing()
                .filter(|_| playing)
                .map(|at| flat(at, 0.027, 1.0 + 0.10 * (beat * 9.0).sin())),
            Mark::Emblem(slot, power) => {
                waiting(slot)
                    .filter(|(pad, _)| pad.power == power)
                    .map(|(pad, size)| {
                        let bob = 0.07 * (beat * 2.6 + slot as f32).sin();
                        Transform::from_xyz(pad.at.x, 0.78 + bob, pad.at.y)
                            .with_rotation(
                                Quat::from_rotation_y(0.5 * (beat * 1.7 + slot as f32).sin())
                                    * Quat::from_rotation_x(-0.22),
                            )
                            .with_scale(Vec3::splat(0.78 * size))
                    })
            }
            Mark::Under(slot) => waiting(slot)
                .map(|(pad, size)| flat(pad.at, 0.025, size * (1.0 + 0.05 * (beat * 4.0).sin()))),
            Mark::Ring => playing.then(|| {
                let pulse = 1.0 + 0.04 * (beat * 5.0).sin();
                flat(lead.at, 0.028, pulse)
            }),
            Mark::Arrow => playing.then(|| {
                let bob = 0.05 * (beat * 4.4).sin();
                Transform::from_xyz(lead.at.x, 1.64 + bob, lead.at.y)
            }),
            Mark::Mate => {
                let useful = play.holder == Holder::Feet(play.lead);
                (playing && useful).then(|| flat(mate.at, 0.026, 1.0))
            }
            Mark::Star => play.aim.map(|aim| {
                let gold = Timing::of(aim.fill()) == Timing::Gold;
                let size = if gold {
                    0.40 + 0.04 * (beat * 26.0).sin()
                } else {
                    0.30
                };
                Transform::from_translation(play::star(aim.star)).with_scale(Vec3::splat(size))
            }),
            Mark::Closing => play
                .aim
                .filter(|aim| aim.fill() <= play::GOLD.1)
                .map(|aim| {
                    Transform::from_translation(play::star(aim.star))
                        .with_scale(Vec3::splat(closing(&aim)))
                }),
        };
        shown.set_if_neq(if place.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(place) = place {
            *at = place;
        }
    }
}

type FacingMark = (With<Facing>, Without<YardCamera>);

/// Turns the star and its ring to the camera, and draws them over the net and the posts.
pub(crate) fn face(
    cameras: Query<&GlobalTransform, With<YardCamera>>,
    mut marks: Query<(&Transform, &mut GlobalTransform), FacingMark>,
) {
    let Ok(camera) = cameras.single() else {
        return;
    };
    let (_, turn, eye) = camera.to_scale_rotation_translation();
    for (at, mut drawn) in &mut marks {
        // Brought a little nearer, and that much smaller, it covers the same of the picture.
        let near = 0.86;
        *drawn = GlobalTransform::from(
            Transform::from_translation(eye.lerp(at.translation, near))
                .with_rotation(turn)
                .with_scale(at.scale * near),
        );
    }
}

/// A strip of paper-thin quads, as many as the ball has places to be remembered.
fn ribbon() -> Mesh {
    let points = TRAIL * 2;
    let indices = (0..TRAIL as u32 - 1)
        .flat_map(|step| {
            let a = step * 2;
            [a, a + 1, a + 3, a, a + 3, a + 2]
        })
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0; 3]; points])
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; points])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0; 4]; points])
    .with_inserted_indices(Indices::U32(indices))
}

/// Draws the ball's last places as a streak that thins out behind it, when it goes fast enough.
pub(crate) fn streak(
    game: Res<Kickabout>,
    cameras: Query<&Transform, With<YardCamera>>,
    mut streaks: Query<(&Mesh3d, &mut Visibility), With<Streak>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (Ok(camera), Ok((mesh, mut shown))) = (cameras.single(), streaks.single_mut()) else {
        return;
    };
    let mut places = game.trail.clone();
    if let Some(last) = places.last_mut() {
        *last = game.ball_at();
    }
    // Only as far back as it has flown without a break.
    let speed = |pair: &[Vec3]| pair[0].distance(pair[1]) / play::STEP;
    let flown = places
        .windows(2)
        .rev()
        .skip(1)
        .take_while(|pair| (9.0..60.0).contains(&speed(pair)))
        .count();
    let pass = game.now.bound.is_some() && !game.now.is_shot_or_goal();
    let fast = flown >= 2 && (game.now.is_shot_or_goal() || pass);
    shown.set_if_neq(if fast {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if !fast {
        return;
    }
    let Some(mut mesh) = meshes.get_mut(&mesh.0) else {
        return;
    };
    let shot = &game.now.shot;
    let ([red, green, blue], strength) = match shot.style {
        _ if pass => ([0.96, 0.98, 1.0], 0.36),
        _ if shot.fire => ([1.0, 0.30, 0.05], 0.85),
        Style::Knuckle => ([0.72, 0.90, 1.0], 0.70),
        Style::Bicycle => ([1.0, 0.72, 0.18], 0.80),
        _ => ([1.0, 0.86, 0.52], 0.55),
    };
    let length = if pass { flown.min(5) } else { flown };
    let first = places.len().saturating_sub(length + 2);
    let (mut positions, mut colors) = (Vec::new(), Vec::new());
    for index in 0..TRAIL {
        // What has not been flown is folded up at the tail.
        let index = (index + places.len()).saturating_sub(TRAIL).max(first);
        let at = places[index.min(places.len() - 1)];
        let next = places[(index + 1).min(places.len() - 1)];
        let last = places[index.saturating_sub(1)];
        let share = (index - first) as f32 / (places.len() - 1 - first).max(1) as f32;
        let side = (next - last)
            .cross(camera.translation - at)
            .normalize_or_zero()
            * RADIUS
            * (0.15 + 0.75 * share)
            * if pass { 0.55 } else { 1.0 };
        let glow = share * share * strength;
        // A bicycle kick leaves a rainbow.
        let [red, green, blue] = if !pass && shot.style == Style::Bicycle && !shot.fire {
            sparks::rainbow(share).truncate().to_array()
        } else {
            [red, green, blue]
        };
        for at in [at - side, at + side] {
            positions.push(at.to_array());
            colors.push([red, green, blue, glow]);
        }
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ring_meets_the_star_when_the_bar_turns_gold() {
        let mut game = super::super::play::Play::new(1, play::Level::Normal);
        let hold = play::Input {
            shoot: true,
            ..Default::default()
        };
        let mut last = f32::MAX;
        for _ in 0..200 {
            game.step(hold);
            let Some(aim) = game.aim else { break };
            let size = closing(&aim);
            assert!(size <= last);
            last = size;
            if Timing::of(aim.fill()) == Timing::Gold {
                assert!((size - 0.30).abs() < 0.01);
                return;
            }
            assert!(size > 0.30);
        }
        panic!("never gold");
    }
}
