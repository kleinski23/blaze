//! What moves on the reef, and how it answers the diver and a click in the water.

use bevy::{ecs::schedule::ScheduleConfigs, ecs::system::ScheduleSystem, prelude::*};
use bevy::{light::NotShadowCaster, window::PrimaryWindow};

use super::{
    Farm,
    diving::{AWAY, FLOOR, SURFACE},
    horizontal, pointer,
};
use crate::{character::Player, world::YardCamera};

/// A fish circling its patch, which darts off from anything that comes close.
#[derive(Component)]
pub(super) struct Fish {
    pub(super) center: Vec3,
    pub(super) radius: Vec2,
    pub(super) speed: f32,
    pub(super) phase: f32,
    pub(super) fright: Vec3,
}

#[derive(Component)]
pub(super) struct Tail(pub(super) f32);

/// One length of a strand of kelp, bending from its foot.
#[derive(Component)]
pub(super) struct Frond {
    pub(super) foot: Vec2,
    pub(super) phase: f32,
}

#[derive(Component)]
pub(super) struct Jelly {
    pub(super) home: Vec3,
    pub(super) phase: f32,
}

#[derive(Component)]
pub(super) struct Turtle;

#[derive(Component)]
pub(super) struct Flipper(pub(super) f32);

/// Pulls in its tentacles when the diver reaches it.
#[derive(Component)]
pub(super) struct Anemone(pub(super) Vec2);

#[derive(Component)]
pub(super) struct Crab {
    pub(super) home: Vec2,
    pub(super) phase: f32,
    pub(super) fled: Vec2,
}

#[derive(Component)]
pub(super) struct ClamLid;

/// A plant or soft coral rooted at `at`, leaning from its resting turn.
#[derive(Component)]
pub(super) struct Surge {
    pub(super) rest: Quat,
    pub(super) at: Vec2,
    pub(super) give: f32,
}

/// The swell rolling over the reef, from -1 to 1. The shaders light the water by the same wave.
fn swell(at: Vec2, now: f32) -> f32 {
    let roll = now * 1.1 - at.x * 0.55 - at.y * 0.35;
    (roll.sin() + 0.3 * (roll * 2.3 + at.y).sin()) / 1.3
}

fn surge(farm: Res<Farm>, time: Res<Time>, mut plants: Query<(&mut Transform, &Surge)>) {
    if !farm.is_diving() {
        return;
    }
    let now = time.elapsed_secs();
    for (mut transform, plant) in &mut plants {
        let lean = swell(plant.at, now) * plant.give;
        transform.rotation =
            Quat::from_rotation_z(lean) * Quat::from_rotation_x(lean * 0.6) * plant.rest;
    }
}

/// Cruises an ellipse, nose first.
#[derive(Component)]
pub(super) struct Glide {
    pub(super) home: Vec3,
    pub(super) radius: Vec2,
    pub(super) speed: f32,
}

/// Stays about home: easing to and fro along `reach`, and breathing by `swell`.
#[derive(Component)]
pub(super) struct Idle {
    pub(super) home: Vec3,
    pub(super) reach: Vec3,
    pub(super) swell: f32,
    pub(super) rate: f32,
}

#[derive(Component)]
pub(super) struct Sparkle;

#[derive(Component)]
pub(super) struct Bubble {
    rise: f32,
    phase: f32,
}

#[derive(Resource)]
pub(super) struct Froth {
    pub(super) mesh: Handle<Mesh>,
    pub(super) glass: Handle<StandardMaterial>,
}

/// Where the water was last clicked, and how long ago.
#[derive(Resource)]
pub(super) struct Splash {
    at: Vec3,
    age: f32,
}

impl Default for Splash {
    fn default() -> Self {
        Self {
            at: Vec3::ZERO,
            age: f32::MAX,
        }
    }
}

/// Where the clam rests and breathes out its bubbles.
pub(super) const CLAM: Vec3 = Vec3::new(AWAY + 16.0, FLOOR, 2.3);
/// Cracks in the seabed that trickle air.
const VENTS: [Vec2; 3] = [
    Vec2::new(AWAY + 13.4, -2.0),
    Vec2::new(AWAY + 18.9, 0.4),
    Vec2::new(AWAY + 14.6, 3.9),
];

fn scatter(seed: f32) -> f32 {
    ((seed * 12.9898).sin() * 43_758.547).fract().abs()
}

fn bubble(commands: &mut Commands, froth: &Froth, at: Vec3, size: f32, seed: f32) {
    commands.spawn((
        Bubble {
            rise: 0.55 + scatter(seed) * 0.6,
            phase: scatter(seed + 1.0) * 6.3,
        },
        Mesh3d(froth.mesh.clone()),
        MeshMaterial3d(froth.glass.clone()),
        Transform::from_translation(at).with_scale(Vec3::splat(size)),
        NotShadowCaster,
        super::Unpainted,
    ));
}

// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
fn splash(
    farm: Res<Farm>,
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Option<Res<Touches>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<YardCamera>>,
    player: Query<&Transform, With<Player>>,
    froth: Res<Froth>,
    mut splash: ResMut<Splash>,
    mut commands: Commands,
) {
    splash.age = (splash.age + time.delta_secs()).min(1e6);
    let touch = touches.and_then(|touches| {
        touches
            .iter_just_pressed()
            .next()
            .map(|touch| touch.position())
    });
    if !farm.is_diving() || !(mouse.just_pressed(MouseButton::Left) || touch.is_some()) {
        return;
    }
    let Some((window, (camera, at))) = windows.single().ok().zip(cameras.single().ok()) else {
        return;
    };
    let Some(ray) = pointer::ray(window, camera, at, touch) else {
        return;
    };
    // The click lands in the water level with the diver, right under the pointer.
    let Ok(diver) = player.single() else {
        return;
    };
    let level = diver.translation.z;
    let Some(distance) = ray.intersect_plane(Vec3::Z * level, InfinitePlane3d::new(Vec3::Z)) else {
        return;
    };
    let point = ray.get_point(distance);
    *splash = Splash {
        at: point,
        age: 0.0,
    };
    for n in 0..14 {
        let seed = time.elapsed_secs() * 7.0 + n as f32;
        let spread = Vec3::new(
            scatter(seed) - 0.5,
            scatter(seed + 2.0) * 0.4 - 0.2,
            scatter(seed + 3.0) - 0.5,
        );
        bubble(
            &mut commands,
            &froth,
            point + spread * 0.55,
            0.04 + scatter(seed + 4.0) * 0.09,
            seed,
        );
    }
}

/// The diver's breath, the vents and the clam.
fn breathe(
    farm: Res<Farm>,
    time: Res<Time>,
    froth: Res<Froth>,
    player: Query<(&Transform, &Player)>,
    mut due: Local<(f32, f32, u32)>,
    mut commands: Commands,
) {
    if !farm.is_diving() {
        return;
    }
    let Ok((at, diver)) = player.single() else {
        return;
    };
    let dt = time.delta_secs();
    due.0 -= dt;
    due.1 -= dt;
    let now = time.elapsed_secs();
    if due.0 <= 0.0 {
        due.2 = due.2.wrapping_add(1);
        // Swimming leaves a trail; resting, a breath now and then.
        let swimming = diver.speed() > 0.2;
        due.0 = if swimming { 0.09 } else { 0.55 };
        let seed = due.2 as f32;
        let head = at.translation + at.rotation * Vec3::new(0.0, 0.35, 0.45);
        let jitter = Vec3::new(scatter(seed) - 0.5, 0.0, scatter(seed + 9.0) - 0.5) * 0.18;
        bubble(
            &mut commands,
            &froth,
            head + jitter,
            0.035 + scatter(seed + 5.0) * 0.05,
            seed,
        );
    }
    if due.1 <= 0.0 {
        due.1 = 0.32;
        let turn = (now * 3.0) as usize;
        let vent = VENTS[turn % VENTS.len()];
        let mut at = Vec3::new(vent.x, FLOOR + 0.05, vent.y);
        if now % 7.0 < 1.6 {
            at = CLAM + Vec3::Y * 0.35;
        }
        bubble(&mut commands, &froth, at, 0.03 + scatter(now) * 0.06, now);
    }
}

fn rise(
    farm: Res<Farm>,
    time: Res<Time>,
    mut bubbles: Query<(Entity, &Bubble, &mut Transform)>,
    mut commands: Commands,
) {
    let (now, dt) = (time.elapsed_secs(), time.delta_secs());
    for (entity, bubble, mut transform) in &mut bubbles {
        transform.translation.y += bubble.rise * dt;
        let carried = swell(horizontal(transform.translation), now) * 0.22;
        transform.translation.x += ((now * 3.0 + bubble.phase).sin() * 0.16 + carried) * dt;
        if !farm.is_diving() || transform.translation.y > SURFACE - 0.05 {
            commands.entity(entity).despawn();
        }
    }
}

// The filters are what keep these queries from overlapping.
#[allow(clippy::type_complexity)]
fn swim(
    farm: Res<Farm>,
    time: Res<Time>,
    splash: Res<Splash>,
    player: Query<&Transform, (With<Player>, Without<Fish>)>,
    mut fish: Query<(&mut Transform, &mut Fish)>,
    mut tails: Query<(&mut Transform, &Tail), (Without<Fish>, Without<Player>)>,
) {
    if !farm.is_diving() {
        return;
    }
    let Ok(diver) = player.single() else {
        return;
    };
    let (now, dt) = (time.elapsed_secs(), time.delta_secs());
    for (mut transform, mut fish) in &mut fish {
        let turn = now * fish.speed + fish.phase;
        let path = fish.center
            + Vec3::new(
                turn.cos() * fish.radius.x,
                (turn * 2.0 + fish.phase).sin() * 0.14,
                turn.sin() * fish.radius.y,
            );
        let here = path + fish.fright;
        let mut push = Vec3::ZERO;
        for (threat, reach) in [
            (diver.translation, 1.25),
            (splash.at, if splash.age < 0.4 { 2.2 } else { 0.0 }),
        ] {
            let away = here - threat;
            let distance = away.length();
            if distance < reach {
                push += away.normalize_or(Vec3::X) * (reach - distance) * 4.5;
            }
        }
        fish.fright = (fish.fright + push * dt) * (-0.8 * dt).exp();
        let mut next = path + fish.fright;
        next.y = next.y.clamp(FLOOR + 0.25, SURFACE - 0.6);
        let heading = next - transform.translation;
        if heading.length_squared() > 1e-8 {
            let want = Transform::IDENTITY.looking_to(-heading, Vec3::Y).rotation;
            transform.rotation = transform.rotation.slerp(want, (10.0 * dt).min(1.0));
        }
        transform.translation = next;
    }
    for (mut transform, tail) in &mut tails {
        transform.rotation = Quat::from_rotation_y((now * 9.0 + tail.0).sin() * 0.45);
    }
}

// The filters are what keep these queries from overlapping.
#[allow(clippy::type_complexity)]
fn sway(
    farm: Res<Farm>,
    time: Res<Time>,
    player: Query<&Transform, (With<Player>, Without<Frond>, Without<Anemone>)>,
    mut fronds: Query<(&mut Transform, &Frond), Without<Anemone>>,
    mut anemones: Query<(&mut Transform, &Anemone), Without<Frond>>,
) {
    if !farm.is_diving() {
        return;
    }
    let Ok(diver) = player.single() else {
        return;
    };
    let now = time.elapsed_secs();
    let at = horizontal(diver.translation);
    for (mut transform, frond) in &mut fronds {
        let from = frond.foot - at;
        let part = (1.0 - from.length() / 1.3).max(0.0);
        let drift = swell(frond.foot, now - frond.phase) * 0.13;
        transform.rotation = Quat::from_rotation_z(drift - from.x.signum() * part * 0.28)
            * Quat::from_rotation_x((now * 0.9 + frond.phase).cos() * 0.07);
    }
    let ease = (8.0 * time.delta_secs()).min(1.0);
    for (mut transform, anemone) in &mut anemones {
        let shy = if anemone.0.distance(at) < 0.9 {
            0.25
        } else {
            1.0
        };
        transform.scale.y += (shy - transform.scale.y) * ease;
        transform.rotation = Quat::from_rotation_z((now * 1.6 + anemone.0.x).sin() * 0.12);
    }
}

// The filters are what keep these queries from overlapping.
#[allow(clippy::type_complexity)]
fn drift(
    farm: Res<Farm>,
    time: Res<Time>,
    player: Query<&Transform, (With<Player>, Without<Jelly>, Without<Turtle>, Without<Crab>)>,
    mut jellies: Query<(&mut Transform, &Jelly), (Without<Turtle>, Without<Crab>)>,
    mut turtles: Query<&mut Transform, (With<Turtle>, Without<Jelly>, Without<Crab>)>,
    mut flippers: Query<
        (&mut Transform, &Flipper),
        (
            Without<Turtle>,
            Without<Jelly>,
            Without<Crab>,
            Without<Player>,
        ),
    >,
    mut crabs: Query<(&mut Transform, &mut Crab), (Without<Turtle>, Without<Jelly>)>,
) {
    if !farm.is_diving() {
        return;
    }
    let Ok(diver) = player.single() else {
        return;
    };
    let (now, dt) = (time.elapsed_secs(), time.delta_secs());
    for (mut transform, jelly) in &mut jellies {
        let pulse = (now * 2.2 + jelly.phase).sin();
        let mut at = jelly.home
            + Vec3::new(
                (now * 0.21 + jelly.phase).sin() * 0.8,
                (now * 0.55 + jelly.phase).sin() * 0.45 + pulse * 0.05,
                0.0,
            );
        // It bobs out of the diver's way.
        let away = at - diver.translation;
        if away.length() < 1.1 {
            at += away.normalize_or(Vec3::Y) * (1.1 - away.length());
        }
        transform.translation = transform.translation.lerp(at, (3.0 * dt).min(1.0));
        transform.scale = Vec3::new(1.0 - pulse * 0.1, 1.0 + pulse * 0.13, 1.0 - pulse * 0.1);
    }
    for mut transform in &mut turtles {
        let turn = now * 0.11;
        transform.translation = Vec3::new(
            AWAY + 16.0 + turn.sin() * 6.5,
            FLOOR + 1.9 + (now * 0.5).sin() * 0.25,
            -2.6,
        );
        // Face the way it is going, rolling through the turn at each end.
        let heading = (turn.cos() * 5.0).clamp(-1.0, 1.0);
        transform.rotation = Quat::from_rotation_y(heading * std::f32::consts::FRAC_PI_2);
    }
    for (mut transform, flipper) in &mut flippers {
        transform.rotation = Quat::from_rotation_z((now * 2.0).sin() * 0.45 * flipper.0);
    }
    for (mut transform, mut crab) in &mut crabs {
        let here = crab.home + crab.fled;
        let away = here - horizontal(diver.translation);
        if away.length() < 1.0 {
            crab.fled += away.normalize_or(Vec2::X) * 1.6 * dt;
        }
        crab.fled = (crab.fled * (-0.35 * dt).exp()).clamp_length_max(1.2);
        let scuttle = (now * 0.7 + crab.phase).sin() * 0.45;
        transform.translation.x = crab.home.x + crab.fled.x + scuttle;
        transform.translation.z = crab.home.y + crab.fled.y;
        transform.translation.y = FLOOR + (now * 11.0 + crab.phase).sin().abs() * 0.02;
    }
}

fn cruise(farm: Res<Farm>, time: Res<Time>, mut gliders: Query<(&mut Transform, &Glide)>) {
    if !farm.is_diving() {
        return;
    }
    let now = time.elapsed_secs();
    for (mut transform, glide) in &mut gliders {
        let turn = now * glide.speed;
        let next = glide.home
            + Vec3::new(
                turn.cos() * glide.radius.x,
                (turn * 3.0).sin() * 0.06,
                turn.sin() * glide.radius.y,
            );
        let ahead = Vec2::new(-turn.sin() * glide.radius.x, turn.cos() * glide.radius.y)
            * glide.speed.signum();
        transform.translation = next;
        transform.rotation = Quat::from_rotation_y(ahead.x.atan2(ahead.y));
    }
}

fn idle(farm: Res<Farm>, time: Res<Time>, mut idlers: Query<(&mut Transform, &Idle)>) {
    if !farm.is_diving() {
        return;
    }
    let now = time.elapsed_secs();
    for (mut transform, idle) in &mut idlers {
        // Each on its own beat, by where it lives.
        let beat = now * idle.rate + idle.home.x * 2.3 + idle.home.z;
        transform.translation = idle.home + idle.reach * beat.sin();
        let breath = (beat * 1.7).sin() * idle.swell;
        transform.scale = Vec3::new(1.0 + breath, 1.0 - breath, 1.0 + breath);
    }
}

fn shimmer(
    farm: Res<Farm>,
    time: Res<Time>,
    mut lids: Query<&mut Transform, (With<ClamLid>, Without<Sparkle>)>,
    mut sparkles: Query<&mut Transform, (With<Sparkle>, Without<ClamLid>)>,
) {
    if !farm.is_diving() {
        return;
    }
    let now = time.elapsed_secs();
    // In step with the bubbles it lets out.
    let open = if now % 7.0 < 1.6 {
        (now % 7.0 / 1.6 * std::f32::consts::PI).sin()
    } else {
        0.0
    };
    for mut transform in &mut lids {
        transform.rotation = Quat::from_rotation_x(-0.12 - open * 0.9);
    }
    for mut transform in &mut sparkles {
        let glint = 0.6 + 0.4 * (now * 4.0 + transform.translation.x).sin();
        transform.scale = Vec3::splat(glint);
        transform.rotation = Quat::from_rotation_y(now * 2.0);
    }
}

pub(super) fn systems() -> ScheduleConfigs<ScheduleSystem> {
    (
        splash, breathe, rise, swim, sway, surge, drift, cruise, idle, shimmer,
    )
        .into_configs()
}
