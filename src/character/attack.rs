use bevy::prelude::*;

const DURATION: f32 = 0.70;

#[derive(Default)]
pub(super) struct Attack {
    elapsed: Option<f32>,
    queued: bool,
}

impl Attack {
    pub(super) fn advance(&mut self, pressed: bool, dt: f32) {
        match self.elapsed {
            Some(elapsed) => {
                self.queued |= pressed && elapsed >= 0.32;
                let next = elapsed + dt;
                if next >= DURATION {
                    self.elapsed = self.queued.then_some((next - DURATION).min(DURATION));
                    self.queued = false;
                } else {
                    self.elapsed = Some(next);
                }
            }
            None if pressed => self.elapsed = Some(0.0),
            None => (),
        }
    }

    pub(super) fn pose(&self) -> SlashPose {
        self.elapsed.map_or(SlashPose::default(), slash_at)
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct SlashPose {
    /// Rotation offsets in yaw, pitch, roll order.
    pub chest: Vec3,
    pub shoulder: Vec3,
    pub elbow: f32,
    pub wrist: Vec3,
    pub brace: f32,
}

impl SlashPose {
    fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            chest: self.chest.lerp(other.chest, t),
            shoulder: self.shoulder.lerp(other.shoulder, t),
            elbow: self.elbow + (other.elbow - self.elbow) * t,
            wrist: self.wrist.lerp(other.wrist, t),
            brace: self.brace + (other.brace - self.brace) * t,
        }
    }
}

fn slash_at(elapsed: f32) -> SlashPose {
    let idle = SlashPose::default();
    let windup = SlashPose {
        chest: Vec3::new(-0.40, -0.07, 0.07),
        shoulder: Vec3::new(-0.55, -0.88, -0.62),
        elbow: -0.74,
        wrist: Vec3::new(-0.15, -0.28, -0.20),
        brace: 0.72,
    };
    let follow_through = SlashPose {
        chest: Vec3::new(0.46, 0.15, -0.10),
        shoulder: Vec3::new(0.58, -0.92, 0.27),
        elbow: 0.13,
        wrist: Vec3::new(0.23, 0.34, 0.38),
        brace: 0.95,
    };
    let recovery = SlashPose {
        chest: Vec3::new(0.27, 0.07, -0.04),
        shoulder: Vec3::new(0.38, -0.33, 0.13),
        elbow: -0.26,
        wrist: Vec3::new(0.16, 0.18, 0.21),
        brace: 0.38,
    };
    for (start, end, from, to) in [
        (0.00, 0.20, idle, windup),
        (0.20, 0.36, windup, follow_through),
        (0.36, 0.50, follow_through, recovery),
        (0.50, DURATION, recovery, idle),
    ] {
        if elapsed <= end {
            let t = ((elapsed - start) / (end - start)).clamp(0.0, 1.0);
            return from.lerp(to, t * t * (3.0 - 2.0 * t));
        }
    }
    idle
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slash_crosses_the_body_and_returns_to_neutral() {
        let windup = slash_at(0.20);
        let strike = slash_at(0.36);
        assert!(windup.chest.x < 0.0 && strike.chest.x > 0.0);
        assert!(windup.shoulder.z < 0.0 && strike.shoulder.z > 0.0);
        assert!(windup.elbow < strike.elbow);
        assert_eq!(slash_at(DURATION).wrist, Vec3::ZERO);
        for time in [0.20, 0.36, 0.50] {
            assert!(
                slash_at(time - 0.0001)
                    .shoulder
                    .distance(slash_at(time + 0.0001).shoulder)
                    < 0.001
            );
        }
    }

    #[test]
    fn a_recovery_input_queues_one_attack_without_restarting_the_current_slash() {
        let mut attack = Attack::default();
        attack.advance(true, 0.0);
        attack.advance(false, 0.36);
        attack.advance(true, 0.02);
        assert!(attack.pose().chest.x > 0.0);
        attack.advance(false, 0.34);
        assert!(attack.elapsed.is_some_and(|elapsed| elapsed < 0.05));
        attack.advance(false, DURATION);
        assert!(attack.elapsed.is_none());
    }
}
