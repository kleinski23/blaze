use super::{
    Player,
    animate::{Joints, aim},
};
use bevy::prelude::*;

// Matching pivots in scripts/model-bike.py, in the farmer's local metre space.
const HUB: Vec3 = Vec3::new(0.0, 0.29, 0.13);
const WHEEL_RADIUS: f32 = 0.30;
const DRIVE_RATIO: f32 = 2.0;

pub(super) fn advance(angle: f32, distance: f32) -> f32 {
    (angle + distance / (WHEEL_RADIUS * DRIVE_RATIO)) % std::f32::consts::TAU
}

fn pedal(angle: f32, side: f32) -> Vec3 {
    HUB + Quat::from_rotation_x(angle) * Vec3::new(0.18, 0.0, 0.115) * side
}

#[derive(Component)]
pub(crate) enum Drive {
    Wheel,
    Crank,
    Pedal(f32),
}

pub(crate) fn identify(mut commands: Commands, nodes: Query<(Entity, &Name), Added<Name>>) {
    for (node, name) in &nodes {
        // Blender adds numeric suffixes to repeated names in the same export session.
        let part = match name.split('.').next() {
            Some("BikeWheelBack" | "BikeWheelFront") => Drive::Wheel,
            Some("BikeCrank") => Drive::Crank,
            Some("BikePedalLeft") => Drive::Pedal(1.0),
            Some("BikePedalRight") => Drive::Pedal(-1.0),
            _ => continue,
        };
        commands.entity(node).insert(part);
    }
}

pub(crate) fn spin(players: Query<&Player>, mut parts: Query<(&Drive, &mut Transform)>) {
    let Some(angle) = players.single().ok().and_then(|p| p.bike) else {
        return;
    };
    for (part, mut pose) in &mut parts {
        match part {
            Drive::Wheel => pose.rotation = Quat::from_rotation_x(angle * DRIVE_RATIO),
            Drive::Crank => pose.rotation = Quat::from_rotation_x(angle),
            Drive::Pedal(side) => pose.translation = pedal(angle, *side),
        }
    }
}

// Intersect the two bone-length spheres in the plane selected by the bend direction.
fn bend(delta: Vec3, upper: f32, lower: f32, pole: Vec3) -> Vec3 {
    let distance = delta
        .length()
        .clamp((upper - lower).abs().max(0.0001), upper + lower);
    let axis = delta.normalize_or_zero();
    let along = (distance * distance + upper * upper - lower * lower) / (2.0 * distance);
    let out = (upper * upper - along * along).max(0.0).sqrt();
    axis * along + (pole - axis * axis.dot(pole)).normalize_or_zero() * out
}

pub(super) fn pose(
    angle: f32,
    farmer: Entity,
    mut bone: impl FnMut(&'static str) -> Option<Entity>,
    parents: &Query<&ChildOf>,
    joints: &mut Joints,
) {
    // Read this frame's animation before GlobalTransform propagation.
    let parent_of = |id, joints: &Joints| {
        let mut parent = Transform::IDENTITY;
        for up in parents.iter_ancestors(id).take_while(|&e| e != farmer) {
            if let Ok(t) = joints.get(up) {
                parent = t.mul_transform(parent);
            }
        }
        parent
    };
    if let Some(hips) = bone("Hips") {
        let parent = parent_of(hips, joints);
        if let Ok(mut t) = joints.get_mut(hips) {
            t.translation = parent
                .compute_affine()
                .inverse()
                .transform_point3(Vec3::new(0., 0.895, -0.018));
        }
    }
    if let Some(spine) = bone("Spine") {
        let parent = parent_of(spine, joints).rotation;
        if let Ok(mut t) = joints.get_mut(spine) {
            t.rotation = parent.inverse() * Quat::from_rotation_x(0.30) * parent * t.rotation;
        }
    }
    for (side, leg, arm) in [
        (
            1.,
            ["LeftUpLeg", "LeftLeg", "LeftFoot", "LeftToeBase"],
            ["LeftArm", "LeftForeArm", "LeftHand", "LeftHandMiddle1"],
        ),
        (
            -1.,
            ["RightUpLeg", "RightLeg", "RightFoot", "RightToeBase"],
            ["RightArm", "RightForeArm", "RightHand", "RightHandMiddle1"],
        ),
    ] {
        let grip = Vec3::new(side * 0.24, 0.885, 0.35);
        let wrist = grip + Vec3::new(-side * 0.01, 0.04, -0.065);
        let ankle = pedal(angle, side) + Vec3::new(-side * 0.018, 0.126, -0.062);
        for (names, target, pole, tip) in [
            (
                leg,
                ankle,
                Vec3::new(side * 0.16, 0., 1.),
                Vec3::new(side * 0.06, -0.65, 1.),
            ),
            (arm, wrist, Vec3::new(side * 0.45, -0.5, -1.), grip - wrist),
        ] {
            let [Some(a), Some(b), Some(c), Some(d)] = names.map(&mut bone) else {
                continue;
            };
            let parent = parent_of(a, joints);
            let Ok([root, mid, end, last]) = joints.get_many([a, b, c, d]) else {
                continue;
            };
            let start = parent.mul_transform(*root);
            let delta = target - start.translation;
            let first = bend(
                delta,
                (start.scale * mid.translation).length(),
                (start.scale * mid.scale * end.translation).length(),
                pole,
            );
            let mut rotation = parent.rotation;
            for (id, child, way) in [
                (a, mid.translation, first),
                (b, end.translation, delta - first),
                (c, last.translation, tip),
            ] {
                if let Ok(mut t) = joints.get_mut(id) {
                    t.rotation = aim(rotation, t.rotation, child, way);
                    rotation *= t.rotation;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pedals_stay_opposite_and_reachable_through_the_whole_stroke() {
        for i in 0..72 {
            let angle = std::f32::consts::TAU * i as f32 / 72.;
            assert!((pedal(angle, 1.) + pedal(angle, -1.) - 2. * HUB).length() < 1e-6);
            let delta = pedal(angle, 1.) + Vec3::new(-0.018, 0.126, -0.062)
                - Vec3::new(0.072, 0.893, -0.018);
            let thigh = bend(delta, 0.332, 0.323, Vec3::Z);
            assert!((thigh.length() - 0.332).abs() < 1e-5);
            assert!(((delta - thigh).length() - 0.323).abs() < 1e-5);
            assert!(thigh.z > 0.);
        }
    }

    #[test]
    fn rolling_one_wheel_turn_moves_the_crank_half_a_turn() {
        let angle = advance(0., std::f32::consts::TAU * WHEEL_RADIUS);
        assert!(pedal(angle, 1.).z < HUB.z);
        assert_eq!(advance(angle, 0.), angle);
        assert!((angle * DRIVE_RATIO - std::f32::consts::TAU).abs() < 1e-5);
    }
}
