//! The stones along the foot of the bank. Full only.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::flora::Greenery;
use crate::{farm, visual};

/// What lies along the foot of the bank, and how large.
const BANK: [(&str, f32); 5] = [
    ("boulder", 1.7),
    ("flat-rock", 1.9),
    ("boulder", 1.05),
    ("boulder", 2.3),
    ("flat-rock", 1.3),
];

/// Loose stones at the waterline, gathered in heaps with bare bank between them.
fn bank() -> impl Iterator<Item = (&'static str, Vec3, f32, f32)> {
    (0..150).filter_map(|i| {
        let t = i as f32;
        let random = move |salt: f32| ((t * 12.9898 + salt).sin() * 43_758.547).fract().abs();
        let z = -44.0 + t * 0.68 + random(1.0) * 0.5;
        // The port, the pier and the moorings keep a clear front.
        let open = [(farm::dock_at().y, 4.2), (2.5, 2.6), (36.0, 8.0)]
            .iter()
            .all(|(middle, half)| (z - middle).abs() > *half);
        let heaped = (z * 0.61).sin() + (z * 0.23 + 1.0).sin() > -0.15 + 0.9 * farm::sandy(z);
        (open && heaped).then(|| {
            let (model, size) = BANK[(random(2.0) * BANK.len() as f32) as usize % BANK.len()];
            let size = size * (0.75 + 0.5 * random(3.0));
            let out = 0.12 + 0.5 * random(4.0);
            // Half sunk in the sand of a beach, at the foot of the harbour bank.
            let low = -0.62 - 0.35 * out * (1.0 - farm::sandy(z));
            let at = Vec3::new(farm::coast(z) + out, low, z);
            (model, at, size, random(5.0) * TAU)
        })
    })
}

pub(super) fn spawn(commands: &mut Commands, assets: &AssetServer) {
    if crate::quality::low() {
        return;
    }
    for (model, at, size, turn) in bank() {
        let stone = visual::scene(
            commands,
            assets,
            format!("farm/flora/{model}.glb#Scene0"),
            Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_y(turn))
                .with_scale(Vec3::splat(size)),
            None,
        );
        commands.entity(stone).insert(Greenery {
            at: at.xz(),
            blooms: false,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stones_lie_at_the_foot_of_the_bank_and_leave_the_docks_clear() {
        assert!(bank().count() > 20);
        for (_, at, ..) in bank() {
            assert!(at.x > farm::coast(at.z), "{at}");
            assert!((at.z - farm::dock_at().y).abs() > 4.0, "{at}");
        }
    }
}
