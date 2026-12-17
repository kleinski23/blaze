//! The rod, reel, line and float, built in code so they bend, sag and bob.

use bevy::{light::NotShadowCaster, prelude::*};

use super::{
    Farm,
    effects::{Flecks, Prop, Tip, spray},
    fishing::Move,
    pond, ripples, shore,
    species::SPECIES,
};
use crate::character::{CAST_RELEASE, Player};

/// Where the fist closes on the authored rod, in that node's own space.
const GRIP: Vec3 = Vec3::new(-0.1345, 0.445, 0.0073);
/// How much longer than the authored rod this one is.
const LENGTH: f32 = 1.15;
const SEGMENTS: usize = 6;
const POINTS: usize = 16;
/// How hard the blank springs back, and how quickly it stops shaking.
const STIFFNESS: f32 = 130.0;
const DAMPING: f32 = 9.0;
/// Line hanging from the tip before it is thrown.
const DANGLE: f32 = 0.7;
const STEP: f32 = 1.0 / 60.0;

#[derive(Component)]
pub(crate) struct Gear;

type Placed = (
    &'static mut Transform,
    &'static mut GlobalTransform,
    &'static mut Visibility,
);

pub(crate) struct Parts {
    blank: [Entity; SEGMENTS],
    line: [Entity; POINTS - 1],
    handle: Entity,
    reel: Entity,
    crank: Entity,
    float: [Entity; 3],
}

#[derive(Default)]
pub(crate) struct Sway {
    /// How far the tip is bent off straight, and how fast it is moving.
    bend: Vec3,
    swing: Vec3,
    /// Where an unbent tip was, and its speed, so the rod whips when the hand does.
    tip: Vec3,
    carried: Vec3,
    /// The line, now and a step ago.
    rope: [Vec3; POINTS],
    before: [Vec3; POINTS],
    due: f32,
    turn: f32,
    thrown: bool,
    landed: bool,
    live: bool,
    /// What the fish was doing last frame, and when the next splash is due.
    act: Move,
    splash: f32,
    /// The last catch and the last loss already splashed.
    caught: f32,
    lost: f32,
}

fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Parts {
    let mut paint = |r, g, b, rough| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            perceptual_roughness: rough,
            ..default()
        })
    };
    let wood = paint(0.45, 0.27, 0.13, 0.7);
    let cork = paint(0.66, 0.50, 0.31, 0.95);
    let steel = paint(0.60, 0.62, 0.64, 0.4);
    let red = paint(0.78, 0.20, 0.14, 0.6);
    let white = paint(0.93, 0.91, 0.84, 0.6);
    // Faint and fine, so the water shows through it.
    let thread = materials.add(StandardMaterial {
        base_color: Color::srgba(0.90, 0.88, 0.80, 0.55),
        perceptual_roughness: 0.8,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let rod = meshes.add(Cylinder::new(0.5, 1.0));
    let ball = meshes.add(Sphere::new(0.5));
    let mut part = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>| {
        commands
            .spawn((
                Gear,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Visibility::Hidden,
                NotShadowCaster,
            ))
            .id()
    };
    Parts {
        // Each piece of the blank is thinner than the one below it.
        blank: std::array::from_fn(|i| {
            let width = |at: usize| 0.034 - 0.026 * at as f32 / SEGMENTS as f32;
            let mesh = meshes.add(ConicalFrustum {
                radius_bottom: width(i),
                radius_top: width(i + 1),
                height: 1.0,
            });
            part(&mesh, &wood)
        }),
        line: std::array::from_fn(|_| part(&rod, &thread)),
        handle: part(&rod, &cork),
        reel: part(&rod, &steel),
        crank: part(&rod, &cork),
        float: [part(&ball, &red), part(&ball, &white), part(&rod, &wood)],
    }
}

fn place(entity: Entity, at: Transform, shown: &mut Query<Placed, With<Gear>>) {
    if let Ok((mut transform, mut global, mut visibility)) = shown.get_mut(entity) {
        // Placed after propagation, so the drawn pose is written directly.
        *transform = at;
        *global = GlobalTransform::from(at);
        visibility.set_if_neq(Visibility::Inherited);
    }
}

/// A unit-high rod of the given width laid from one point to another.
fn between(from: Vec3, to: Vec3, width: f32) -> Transform {
    let span = to - from;
    Transform::from_translation(from.midpoint(to))
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, span.normalize_or(Vec3::Y)))
        .with_scale(Vec3::new(width, span.length(), width))
}

fn wet(at: Vec3) -> bool {
    at.x > shore::coast(at.z) || pond::within(at.xz()) >= 0.0
}

/// Verlet steps for the line: gravity and wind, then every link pulled back to length.
fn swing_line(sway: &mut Sway, from: Vec3, to: Option<Vec3>, length: f32, wind: Vec3) {
    let link = length / (POINTS - 1) as f32;
    for i in 1..POINTS {
        let at = sway.rope[i];
        let drift = (at - sway.before[i]) * 0.9;
        sway.before[i] = at;
        sway.rope[i] = at + drift + (Vec3::NEG_Y * 9.0 + wind) * STEP * STEP;
    }
    for _ in 0..12 {
        sway.rope[0] = from;
        if let Some(to) = to {
            sway.rope[POINTS - 1] = to;
        }
        for i in 0..POINTS - 1 {
            let span = sway.rope[i + 1] - sway.rope[i];
            let extra = span - span.normalize_or_zero() * link;
            let pinned = i + 1 == POINTS - 1 && to.is_some();
            match (i == 0, pinned) {
                (true, true) => (),
                (true, false) => sway.rope[i + 1] -= extra,
                (false, true) => sway.rope[i] += extra,
                (false, false) => {
                    sway.rope[i] += extra * 0.5;
                    sway.rope[i + 1] -= extra * 0.5;
                }
            }
        }
    }
    // A line with next to no slack is drawn tight; the solver alone leaves it drooping.
    if let Some(to) = to {
        let straight = from.distance(to).max(f32::EPSILON);
        let tight = ((1.02 - length / straight) / 0.02).clamp(0.0, 1.0);
        for i in 1..POINTS - 1 {
            let chord = from.lerp(to, i as f32 / (POINTS - 1) as f32);
            sway.rope[i] = sway.rope[i].lerp(chord, tight * 0.9);
        }
    }
    for point in &mut sway.rope[1..] {
        if wet(*point) {
            point.y = point.y.max(shore::WATER_LEVEL + 0.01);
        }
    }
}

/// The rod in the farmer's fist, its line, and the float on the water.
// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
pub(crate) fn angle(
    mut commands: Commands,
    farm: Res<Farm>,
    time: Res<Time>,
    flecks: Res<Flecks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    farmer: Query<&Transform, (With<Player>, Without<Gear>)>,
    tips: Query<(&Tip, &GlobalTransform), Without<Gear>>,
    props: Query<(&Prop, &GlobalTransform), Without<Gear>>,
    mut parts: Local<Option<Parts>>,
    mut sway: Local<Sway>,
    mut ripples: ResMut<ripples::Ripples>,
    mut shown: Query<Placed, With<Gear>>,
) {
    let parts = parts.get_or_insert_with(|| spawn(&mut commands, &mut meshes, &mut materials));
    // A landed fish bursts from the water; a lost one leaves a swirl.
    if let Ok(farmer) = farmer.single() {
        let catch = farm
            .catch
            .map(|catch| (catch.at, catch.reach, Some(catch.species)));
        let lost = farm.lost.map(|lost| (lost.at, lost.reach, None));
        for (at, reach, species) in [catch, lost].into_iter().flatten() {
            let done = if species.is_some() {
                &mut sway.caught
            } else {
                &mut sway.lost
            };
            if std::mem::replace(done, at) == at {
                continue;
            }
            let mut from = farmer.translation + farmer.rotation * Vec3::Z * reach;
            from.y = shore::WATER_LEVEL + 0.05;
            let rank = species.map_or(0, |species| SPECIES[species].rarity as u32);
            ripples.poke(from.xz(), 0.2);
            spray(
                &mut commands,
                &flecks,
                &flecks.water,
                from,
                if species.is_some() {
                    24 + rank * 10
                } else {
                    12
                },
                2.4 + rank as f32 * 0.4,
                1.2,
                0.07,
            );
        }
    }
    let held = farm
        .tackle(time.elapsed_secs())
        .filter(|_| farm.acting().is_none());
    let hand = props.iter().find(|(prop, _)| **prop == Prop::Rod);
    let end = tips.iter().find(|(tip, _)| matches!(tip, Tip::Rod));
    let (Ok(farmer), Some(tackle), Some((_, hand)), Some((_, end))) =
        (farmer.single(), held, hand, end)
    else {
        for (_, _, mut visibility) in &mut shown {
            visibility.set_if_neq(Visibility::Hidden);
        }
        sway.live = false;
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let now = time.elapsed_secs_wrapped();
    let grip = hand.transform_point(GRIP);
    let along = end.translation() - grip;
    let aim = along.normalize_or(Vec3::Y);
    let length = along.length() * LENGTH;
    let straight = grip + aim * length;

    let toward = farm.cast_toward().map_or(farmer.rotation * Vec3::Z, |way| {
        Vec3::new(way.x, 0.0, way.y)
    });
    let mut rest = farmer.translation + toward * farm.float_distance();
    rest.y = shore::WATER_LEVEL + shore::swell(rest.xz(), now) + 0.03;
    // The float is thrown as the rod snaps forward, and farther throws hang longer.
    let flight = if tackle.charging {
        0.0
    } else {
        ((tackle.out - CAST_RELEASE) / (0.4 + 0.55 * tackle.power)).clamp(0.0, 1.0)
    };
    let thrown = !tackle.charging && tackle.out >= CAST_RELEASE;
    let landed = thrown && flight >= 1.0;
    let bob = if tackle.biting && tackle.tension.is_none() {
        0.09 * (now * 13.0).sin().abs()
    } else {
        0.09 * tackle.nibble
    };
    rest.y -= bob;
    // A hooked fish tows the float about; hardest as it runs.
    if tackle.tension.is_some() {
        let across = Vec3::new(toward.z, 0.0, -toward.x);
        let (sweep, rate) = match tackle.act {
            Move::Calm => (0.08, 3.0),
            Move::Tell => (0.06, 34.0),
            Move::Run => (0.45, 7.0),
            Move::Leap => (0.0, 0.0),
        };
        rest += across * sweep * (now * rate).sin();
    }

    if !sway.live {
        (sway.bend, sway.swing, sway.carried) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
        sway.tip = straight;
        sway.rope = std::array::from_fn(|i| straight - Vec3::Y * DANGLE * i as f32 / POINTS as f32);
        sway.before = sway.rope;
        (sway.thrown, sway.landed, sway.live) = (thrown, landed, true);
    }

    // The rod is loaded toward the fish, and dips as it nibbles.
    let load = tackle.tension.map_or(0.0, |tension| {
        0.25 + 0.75 * tension
            + if matches!(tackle.act, Move::Run | Move::Leap) {
                0.15
            } else {
                0.0
            }
    });
    let pull = (sway.rope[1] - straight).normalize_or(Vec3::NEG_Y);
    let mut bent = (pull - aim * pull.dot(aim)) * length * 0.45 * load + Vec3::NEG_Y * 0.03;
    bent += Vec3::NEG_Y * 0.16 * tackle.nibble;
    if tackle.biting {
        bent += Vec3::NEG_Y * (0.08 + 0.06 * (now * 22.0).sin());
    }
    if dt > 0.0 {
        let carried = (straight - sway.tip) / dt;
        // The tip is left behind when the hand starts, and runs on when it stops.
        let kick = (carried - sway.carried).clamp_length_max(20.0);
        sway.swing -= kick * 0.35;
        (sway.tip, sway.carried) = (straight, carried);
    }
    let wind = crate::weather::at(now).wind;
    let wind = Vec3::new(wind, 0.0, wind * 0.3) * 1.6;
    sway.due = (sway.due + dt).min(STEP * 4.0);
    while sway.due >= STEP {
        sway.due -= STEP;
        let spring = (bent - sway.bend) * STIFFNESS - sway.swing * DAMPING;
        sway.swing += spring * STEP;
        let swing = sway.swing;
        sway.bend = (sway.bend + swing * STEP).clamp_length_max(length * 0.6);
        let tip = straight + sway.bend;
        let to = thrown.then(|| tip.lerp(rest, flight) + Vec3::Y * flight * (1.0 - flight) * 2.4);
        let out = to.map_or(DANGLE, |to| {
            let slack = match tackle.tension {
                Some(tension) => 0.02 * (1.0 - tension),
                None if tackle.biting || tackle.nibble > 0.0 => 0.004,
                None => 0.03,
            };
            tip.distance(to) * (1.0 + if landed { slack } else { 0.0 })
        });
        swing_line(&mut sway, tip, to, out, wind);
    }

    let point = |s: f32| grip + aim * length * s + sway.bend * s.powf(2.2);
    for (i, &segment) in parts.blank.iter().enumerate() {
        let (from, to) = (
            point(i as f32 / SEGMENTS as f32),
            point((i + 1) as f32 / SEGMENTS as f32),
        );
        let mut at = between(from, to, 1.0);
        // The frustum already carries its own width.
        at.scale = Vec3::new(1.0, from.distance(to), 1.0);
        place(segment, at, &mut shown);
    }
    place(
        parts.handle,
        between(grip - aim * 0.16, grip + aim * 0.16, 0.085),
        &mut shown,
    );
    // The reel hangs under the grip and its crank turns as line comes in.
    let down = (Vec3::NEG_Y - aim * -aim.y).normalize_or(Vec3::X);
    let across = aim.cross(down).normalize_or(Vec3::Z);
    let spool = grip + aim * 0.22 + down * 0.07;
    place(
        parts.reel,
        between(spool - across * 0.04, spool + across * 0.04, 0.12),
        &mut shown,
    );
    let speed = match tackle.tension {
        Some(tension) if tackle.reeling => 9.0 + 14.0 * (1.0 - tension),
        // Line paying out on the throw.
        _ if thrown && !landed => 30.0,
        _ => 0.0,
    };
    sway.turn += speed * dt;
    let arm = aim * sway.turn.cos() + down * sway.turn.sin();
    place(
        parts.crank,
        between(
            spool + across * 0.06,
            spool + across * 0.06 + arm * 0.09,
            0.028,
        ),
        &mut shown,
    );

    // A hairline in either view: thinner than this it breaks up from far off.
    let width = if farm.close_view { 0.006 } else { 0.012 };
    for (i, &link) in parts.line.iter().enumerate() {
        place(
            link,
            between(sway.rope[i], sway.rope[i + 1], width),
            &mut shown,
        );
    }
    let float = sway.rope[POINTS - 1];
    let [cap, belly, stem] = parts.float;
    place(
        cap,
        Transform::from_translation(float + Vec3::Y * 0.035).with_scale(Vec3::new(0.13, 0.1, 0.13)),
        &mut shown,
    );
    place(
        belly,
        Transform::from_translation(float - Vec3::Y * 0.02).with_scale(Vec3::new(0.12, 0.11, 0.12)),
        &mut shown,
    );
    place(
        stem,
        between(float + Vec3::Y * 0.07, float + Vec3::Y * 0.2, 0.022),
        &mut shown,
    );

    if landed && !sway.landed {
        ripples.poke(rest.xz(), 0.09);
        spray(
            &mut commands,
            &flecks,
            &flecks.water,
            rest,
            7,
            1.2,
            0.6,
            0.05,
        );
    } else if landed && tackle.tension.is_some() {
        // Water thrown up where the fish turns, runs, jumps and falls back.
        sway.splash -= dt;
        let jumped = (sway.act == Move::Leap) != (tackle.act == Move::Leap);
        let running = tackle.act == Move::Run;
        if jumped || (running && sway.splash <= 0.0) {
            sway.splash = 0.18;
            spray(
                &mut commands,
                &flecks,
                &flecks.water,
                rest,
                if jumped { 18 } else { 5 },
                if jumped { 2.2 } else { 1.0 },
                1.0,
                0.05,
            );
        }
        let stir = if running { 0.06 } else { 0.014 };
        ripples.poke(rest.xz(), stir * (now * 13.0).sin());
    } else if landed && tackle.biting {
        ripples.poke(rest.xz(), 0.014 * (now * 13.0).sin());
    } else if landed && tackle.nibble > 0.0 {
        ripples.poke(rest.xz(), 0.01 * tackle.nibble);
    }
    (sway.thrown, sway.landed, sway.act) = (thrown, landed, tackle.act);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grip_sits_where_the_authored_rod_is_held() {
        let bytes = std::fs::read("assets/farm/supplier-rig.glb").unwrap();
        let len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        let glb: serde_json::Value = serde_json::from_slice(&bytes[20..20 + len]).unwrap();
        let tip = glb["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|node| node["name"] == "Tip_Rod")
            .unwrap()["translation"]
            .as_array()
            .unwrap()
            .clone();
        let tip = Vec3::from_array(std::array::from_fn(|i| tip[i].as_f64().unwrap() as f32));
        assert!((tip.distance(GRIP) - 0.82).abs() < 0.005);
    }

    #[test]
    fn a_slack_line_sags_and_a_tight_one_runs_straight() {
        let (from, to) = (Vec3::new(10.0, 2.0, 0.0), Vec3::new(14.0, 2.0, 0.0));
        let hang = |length: f32| {
            let mut sway = Sway {
                rope: std::array::from_fn(|i| from.lerp(to, i as f32 / (POINTS - 1) as f32)),
                ..default()
            };
            sway.before = sway.rope;
            for _ in 0..240 {
                swing_line(&mut sway, from, Some(to), length, Vec3::ZERO);
            }
            assert_eq!((sway.rope[0], sway.rope[POINTS - 1]), (from, to));
            from.y - sway.rope[POINTS / 2].y
        };
        assert!(hang(4.4) > 0.5);
        assert!(hang(4.0) < 0.1);
    }
}
