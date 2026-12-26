//! The little court by the shore road, where the town plays. Asking there opens the real match.

use bevy::{light::NotShadowCaster, prelude::*};

use super::{
    ball::RADIUS,
    field::HALF as PITCH,
    pitch::{self, Work},
};
use crate::world::mottle;

/// The middle of the court, and from there to its touchlines and its goal lines.
const MIDDLE: Vec2 = Vec2::new(8.7, 33.7);
const HALF: Vec2 = Vec2::new(3.0, 4.4);
/// From the middle to the fence, which stands clear of the nets.
const FENCE: Vec2 = Vec2::new(3.5, 5.4);
/// Half the way in, on the side of the road.
const GATE: f32 = 1.0;
/// How large the goals are beside those of the match.
const GOAL: f32 = 0.6;
/// How far the turf lies above the ground, so neither shows through the other.
const LIFT: f32 = 0.02;
/// How high the flags hang.
const FLAGS: f32 = 2.3;

/// How far outside the fence `at` is; below zero once inside.
pub(crate) fn gap(at: Vec2) -> f32 {
    let out = (at - MIDDLE).abs() - FENCE;
    out.max(Vec2::ZERO).length() + out.max_element().min(0.0)
}

/// The fence from end to end, open toward the road.
fn fence() -> [(Vec2, Vec2); 5] {
    let Vec2 { x, y } = FENCE;
    [
        (Vec2::new(-x, -GATE), Vec2::new(-x, -y)),
        (Vec2::new(-x, -y), Vec2::new(x, -y)),
        (Vec2::new(x, -y), Vec2::new(x, y)),
        (Vec2::new(x, y), Vec2::new(-x, y)),
        (Vec2::new(-x, y), Vec2::new(-x, GATE)),
    ]
}

/// What stops a walker: the middle and half the size of each stretch of fence and each goal.
pub(crate) fn slabs() -> impl Iterator<Item = (Vec2, Vec2)> {
    let rails = fence().map(|(from, to)| (from.midpoint(to), (to - from).abs() / 2.0 + 0.04));
    let deep = super::field::DEPTH * GOAL / 2.0;
    let wide = super::field::MOUTH * GOAL + 0.05;
    let goals = [-1.0, 1.0].map(|end| {
        let at = Vec2::new(0.0, end * (HALF.y + deep));
        (at, Vec2::new(wide, deep))
    });
    rails
        .into_iter()
        .chain(goals)
        .map(|(at, half)| (MIDDLE + at, half))
}

/// Mown in strips across, like the pitch.
fn turf(at: Vec2) -> Vec3 {
    let strip = ((at.y + HALF.y) / 1.1).floor() as i32;
    pitch::mown(strip, at + MIDDLE)
}

fn grass() -> Mesh {
    let xs = pitch::marks(&[(-FENCE.x, 0.35)], FENCE.x);
    // A narrow step across the edge of each strip, where the green changes.
    let zs: Vec<f32> = std::iter::once(-FENCE.y)
        .chain((0..=8).flat_map(|strip| {
            let edge = strip as f32 * 1.1 - HALF.y;
            [edge - 0.03, edge + 0.03, edge + 0.55]
        }))
        .filter(|z| *z < FENCE.y)
        .chain([FENCE.y])
        .collect();
    let mut work = pitch::sheet([&xs, &zs], 0.0, None, turf);
    let Vec2 { x, y } = HALF;
    let mut chalk = |path| pitch::chalk(&mut work, path, |at| (turf(at), 0.0));
    let corners = [
        Vec2::new(-x, -y),
        Vec2::new(x, -y),
        Vec2::new(x, y),
        Vec2::new(-x, y),
    ];
    for index in 0..4 {
        chalk(pitch::straight(corners[index], corners[(index + 1) % 4]));
    }
    chalk(pitch::straight(Vec2::new(-x, 0.0), Vec2::new(x, 0.0)));
    chalk(pitch::arc(Vec2::ZERO, 0.95, -180.0, 180.0));
    // Before each goal, half a circle that opens onto the court.
    chalk(pitch::arc(Vec2::new(0.0, -y), 1.75, 0.0, 180.0));
    chalk(pitch::arc(Vec2::new(0.0, y), 1.75, 180.0, 360.0));
    work.mesh()
}

fn woodwork() -> Mesh {
    let mut work = Work::default();
    for (from, to) in fence() {
        pitch::rails(&mut work, from, to);
    }
    // Along the shore and the far end, out of the way of the view from the south.
    let Vec2 { x, y } = FENCE;
    for (index, (from, to)) in [
        (Vec2::new(-x, -y), Vec2::new(x, -y)),
        (Vec2::new(x, -y), Vec2::new(x, 0.0)),
        (Vec2::new(x, 0.0), Vec2::new(x, y)),
    ]
    .into_iter()
    .enumerate()
    {
        let ends = [from, to].map(|at| Vec3::new(at.x, 0.0, at.y));
        pitch::pole(&mut work, ends[0], FLAGS);
        pitch::flags(&mut work, ends, FLAGS, 13, index);
        pitch::pole(&mut work, ends[1], FLAGS);
    }
    work.mesh()
}

/// Turns the goal of the match, which stands at the end of its pitch, to stand at an end of the
/// court: -1 for the far one, 1 for the near.
fn goal(end: f32) -> Transform {
    let turn = Quat::from_rotation_y(-end * std::f32::consts::FRAC_PI_2);
    let line = Vec3::new(MIDDLE.x, LIFT, MIDDLE.y + end * HALF.y);
    Transform::from_translation(line - turn * Vec3::X * PITCH.x * GOAL)
        .with_rotation(turn)
        .with_scale(Vec3::splat(GOAL))
}

pub(crate) fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let plain = materials.add(StandardMaterial {
        perceptual_roughness: 0.95,
        ..default()
    });
    let middle = Transform::from_xyz(MIDDLE.x, 0.0, MIDDLE.y);
    commands.spawn((
        Mesh3d(meshes.add(grass())),
        MeshMaterial3d(plain.clone()),
        middle.with_translation(middle.translation + Vec3::Y * LIFT),
        NotShadowCaster,
    ));
    commands.spawn((
        Mesh3d(meshes.add(woodwork())),
        MeshMaterial3d(plain.clone()),
        middle,
    ));
    let mut frame = Work::default();
    pitch::frame(&mut frame);
    let frame = meshes.add(frame.mesh());
    let net = meshes.add(pitch::net().0);
    let string = materials.add(pitch::string(&mut images));
    for end in [-1.0, 1.0] {
        commands.spawn((
            Mesh3d(frame.clone()),
            MeshMaterial3d(plain.clone()),
            goal(end),
        ));
        commands.spawn((
            Mesh3d(net.clone()),
            MeshMaterial3d(string.clone()),
            goal(end),
            NotShadowCaster,
        ));
    }
    let spot = MIDDLE + Vec2::new(0.35, 0.25);
    commands.spawn((
        Mesh3d(meshes.add(pitch::ball())),
        MeshMaterial3d(plain),
        Transform::from_xyz(spot.x, LIFT + RADIUS, spot.y)
            .with_rotation(Quat::from_rotation_x(mottle(spot.x, spot.y) * 3.0)),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{character::villagers, farm, world};

    #[test]
    fn the_court_lies_on_dry_ground_clear_of_the_roads_and_the_town() {
        for (from, to) in fence() {
            for step in 0..=20 {
                let at = MIDDLE + from.lerp(to, step as f32 / 20.0);
                assert!(at.x < farm::coast(at.y) - 0.5, "{at} is in the sea");
                assert!(world::lane_distance(at) > 0.9, "{at} is on the road");
                for house in &world::town::layout().buildings {
                    let away = at.distance(Vec2::from(house.at));
                    assert!(away > 4.0, "{at} is against {}", house.model);
                }
                for &(x, z, ..) in world::town::trees() {
                    assert!(gap(Vec2::new(x, z)) > 0.5, "a tree at {x}, {z}");
                }
            }
        }
    }

    #[test]
    fn both_goals_face_the_middle_and_stand_inside_the_fence() {
        for end in [-1.0, 1.0] {
            let place = goal(end);
            let line = place * Vec3::new(PITCH.x, 0.0, 0.0);
            let back = place * Vec3::new(PITCH.x + super::super::field::DEPTH, 0.0, 0.0);
            assert!((line.xz() - MIDDLE - Vec2::Y * end * HALF.y).length() < 0.001);
            assert!((back.z - line.z) * end > 0.5);
            assert!(gap(back.xz()) < 0.0);
        }
    }

    #[test]
    fn whoever_starts_a_match_stands_by_the_way_in() {
        let at = villagers::captain();
        assert!(gap(at) > villagers::GIRTH);
        assert!(at.distance(MIDDLE - Vec2::X * FENCE.x) < 2.5);
    }
}
