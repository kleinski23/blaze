use std::f32::consts::{PI, TAU};

pub(super) const THIGH: f32 = 0.453;
pub(super) const SHIN: f32 = 0.371;
pub(super) const HIP_DROP: f32 = 0.08;
pub(super) const SOLE_HEIGHT: f32 = 0.102;
pub(super) const STAND_HEIGHT: f32 = 0.988;
pub(super) const CYCLE_METERS: f32 = 1.28;
const STANCE: f32 = 0.60;
const REACH: f32 = THIGH + SHIN - 0.002;
const HEEL: f32 = -0.084;
const TOE: f32 = 0.211;

struct FootTarget {
    forward: f32,
    height: f32,
    pitch: f32,
}

pub(super) struct LegPose {
    pub hip: f32,
    pub knee: f32,
    pub roll: f32,
    pub foot: f32,
}

pub(super) struct WalkPose {
    pub pelvis_height: f32,
    pub pelvis_shift: f32,
    legs: [LegPose; 2],
}

impl WalkPose {
    pub(super) fn leg(&self, side: f32) -> &LegPose {
        &self.legs[usize::from(side > 0.0)]
    }
}

fn ease(value: f32) -> f32 {
    value * value * (3.0 - 2.0 * value)
}

fn sample(keys: &[(f32, f32)], phase: f32) -> f32 {
    let end = keys
        .partition_point(|(time, _)| *time < phase)
        .clamp(1, keys.len() - 1);
    let start = end - 1;
    let slope =
        |left: usize, right: usize| (keys[right].1 - keys[left].1) / (keys[right].0 - keys[left].0);
    let tangent = |index| {
        if index == 0 || index == keys.len() - 1 {
            return 0.0;
        }
        let before = slope(index - 1, index);
        let after = slope(index, index + 1);
        if before * after > 0.0 {
            2.0 * before * after / (before + after)
        } else {
            0.0
        }
    };
    let duration = keys[end].0 - keys[start].0;
    let t = ((phase - keys[start].0) / duration).clamp(0.0, 1.0);
    let blend = ease(t);
    let drift = t * (1.0 - t);
    keys[start].1 * (1.0 - blend)
        + keys[end].1 * blend
        + duration * drift * ((1.0 - t) * tangent(start) - t * tangent(end))
}

fn foot_target(phase: f32, blend: f32) -> FootTarget {
    let half_stride = CYCLE_METERS * STANCE * 0.5;
    let pitch = sample(
        &[
            (0.0, -0.21),
            (0.14, 0.0),
            (0.39, 0.0),
            (STANCE, 0.48),
            (0.72, 0.28),
            (0.86, -0.03),
            (1.0, -0.21),
        ],
        phase,
    ) * blend;
    let (sin, cos) = pitch.sin_cos();
    let contact = if pitch < 0.0 { HEEL } else { TOE };
    // Roll around the active point on the sole rather than around the ankle.
    let roll_offset = SOLE_HEIGHT * sin + contact * (1.0 - cos);
    let contact_height = SOLE_HEIGHT * cos + contact * sin;

    let (forward, lift) = if phase < STANCE {
        (half_stride - phase * CYCLE_METERS, 0.0)
    } else {
        let swing = (phase - STANCE) / (1.0 - STANCE);
        let follow_through = swing * (1.0 - swing) * (1.0 - 2.0 * swing);
        let forward = -half_stride + 2.0 * half_stride * ease(swing)
            - CYCLE_METERS * (1.0 - STANCE) * follow_through;
        let lift = (PI * swing).sin().powi(2) * (0.137 - swing * 0.042);
        (forward, lift)
    };
    FootTarget {
        forward: forward * blend + roll_offset,
        height: contact_height + lift * blend,
        pitch,
    }
}

pub(super) fn walk_pose(phase: f32, blend: f32, brace: f32) -> WalkPose {
    let feet = [
        foot_target(phase, blend),
        foot_target((phase + 0.5).fract(), blend),
    ];
    let pelvis_shift = -((phase - 0.035) * TAU).sin() * 0.049 * blend;
    let step = (phase * 2.0).fract();
    let rise = sample(
        &[
            (0.0, 0.0),
            (0.20, -0.026),
            (0.53, 0.013),
            (0.77, 0.035),
            (1.0, 0.0),
        ],
        step,
    );
    let mut pelvis_height = STAND_HEIGHT + (0.954 + rise - STAND_HEIGHT) * blend - brace * 0.045;
    for foot in &feet {
        let reach = (REACH.powi(2) - foot.forward.powi(2) - pelvis_shift.powi(2)).sqrt();
        pelvis_height = pelvis_height.min(HIP_DROP + foot.height + reach);
    }

    let legs = feet.map(|foot| {
        let vertical = pelvis_height - HIP_DROP - foot.height;
        let down = vertical.hypot(pelvis_shift);
        let distance_squared = down.powi(2) + foot.forward.powi(2);
        let cosine = (distance_squared - THIGH.powi(2) - SHIN.powi(2)) / (2.0 * THIGH * SHIN);
        let knee = cosine.clamp(-1.0, 1.0).acos();
        let hip = -foot.forward.atan2(down) - (SHIN * knee.sin()).atan2(THIGH + SHIN * knee.cos());
        LegPose {
            hip,
            knee,
            roll: (-pelvis_shift).atan2(vertical),
            foot: foot.pitch,
        }
    });
    WalkPose {
        pelvis_height,
        pelvis_shift,
        legs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sole_point(foot: &FootTarget, contact: f32) -> (f32, f32) {
        let (sin, cos) = foot.pitch.sin_cos();
        (
            foot.forward - SOLE_HEIGHT * sin + contact * cos,
            foot.height - SOLE_HEIGHT * cos - contact * sin,
        )
    }

    #[test]
    fn stance_rolls_from_heel_to_toe_without_driving_the_sole_below_ground() {
        for phase in [0.0, 0.04, 0.20, 0.50, 0.59] {
            let foot = foot_target(phase, 1.0);
            let contact = if foot.pitch < 0.0 { HEEL } else { TOE };
            let (forward, height) = sole_point(&foot, contact);
            assert!(height.abs() < 0.0001);
            assert!(
                (forward - contact + phase * CYCLE_METERS - CYCLE_METERS * STANCE * 0.5).abs()
                    < 0.0001
            );
        }
        assert!(foot_target(0.0, 1.0).pitch < 0.0);
        assert!(foot_target(0.59, 1.0).pitch > 0.0);
    }

    #[test]
    fn knee_solver_keeps_each_foot_under_its_own_hip_line_during_weight_transfer() {
        for frame in 0..100 {
            let phase = frame as f32 * 0.01;
            for blend in [0.0, 0.5, 1.0] {
                let pose = walk_pose(phase, blend, 0.5);
                for (leg, foot) in pose.legs.iter().zip([
                    foot_target(phase, blend),
                    foot_target((phase + 0.5).fract(), blend),
                ]) {
                    let shin = leg.hip + leg.knee;
                    let forward = -THIGH * leg.hip.sin() - SHIN * shin.sin();
                    let down = THIGH * leg.hip.cos() + SHIN * shin.cos();
                    assert!((forward - foot.forward).abs() < 0.0001);
                    assert!((pose.pelvis_shift + down * leg.roll.sin()).abs() < 0.0001);
                    let height = pose.pelvis_height - HIP_DROP - down * leg.roll.cos();
                    assert!((height - foot.height).abs() < 0.0001);
                }
            }
        }
    }
}
