//! The joint in the farmer's hand: one of four rolls, burning down as it is smoked.

use bevy::{gltf::GltfMaterialName, prelude::*};

use super::{
    Farm, Leisure,
    effects::{Prop, Tip},
    leisure::LAPS,
};
use crate::visual;

/// Where the lips end sits on the rig's `Tool_Joint`, and which way the roll points from it.
const LIPS: Vec3 = Vec3::new(-0.107, 0.4103, 0.0162);
const AXIS: Vec3 = Vec3::new(-0.9911, 0.1134, -0.0682);
/// The lengths `scripts/model-joint.py` builds to: crutch, unburnt paper and lit end.
const CRUTCH: f32 = 0.028;
const PAPER: f32 = 0.094;
const COAL: f32 = 0.0185;
/// How much of the paper is left by the end, clear of the fingers.
const LEFT: f32 = 0.36;
const ROLLS: usize = 4;
/// When each draw starts and ends in the joint clip, as posed by `scripts/leisure.py`.
const DRAWS: [(f32, f32); 2] = [(1.3, 2.4), (5.9, 7.0)];

/// The share of the paper still unburnt `elapsed` seconds into the smoke: it goes quickly
/// while drawn on and barely at all in between.
fn paper_left(elapsed: f32) -> f32 {
    let lap = (elapsed / 10.0).floor().min(LAPS - 1.0);
    let at = elapsed - lap * 10.0;
    let drawn: f32 = DRAWS
        .iter()
        .map(|&(from, to)| ((at - from) / (to - from)).clamp(0.0, 1.0))
        .sum();
    let burnt = (at / 10.0).clamp(0.0, 1.0) * 0.08 + drawn * 0.46;
    1.0 - (1.0 - LEFT) * (lap + burnt) / LAPS
}

#[derive(Component, Clone, Copy)]
pub(crate) enum Part {
    Roll(usize),
    Paper,
    Burn,
}

/// Swaps the rig's plain joint for the modelled rolls.
pub(crate) fn fit(
    mut commands: Commands,
    assets: Res<AssetServer>,
    held: Query<(Entity, &Prop, &Children), Added<Prop>>,
    meshes: Query<(), With<Mesh3d>>,
    named: Query<(Entity, &Name), Added<Name>>,
) {
    for (hand, &prop, children) in &held {
        if prop != Prop::Joint {
            continue;
        }
        for &child in children {
            if meshes.contains(child) {
                commands.entity(child).despawn();
            }
        }
        let place = Transform::from_translation(LIPS)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, AXIS.normalize()));
        visual::scene(
            &mut commands,
            &assets,
            "farm/joints.glb#Scene0",
            place,
            Some(hand),
        );
    }
    for (node, name) in &named {
        let Some((kind, roll)) = name.as_str().split_once('_') else {
            continue;
        };
        let Ok(roll) = roll.parse() else {
            continue;
        };
        let part = match kind {
            "Roll" => Part::Roll(roll),
            "Paper" => Part::Paper,
            "Burn" => Part::Burn,
            _ => continue,
        };
        commands.entity(node).insert(part);
    }
}

/// Shortens the roll in hand, keeps the smoke at its lit end and makes the coal flare on
/// each draw. A fresh roll is picked for every smoke.
pub(crate) fn burn(
    farm: Res<Farm>,
    mut smoked: Local<(bool, usize)>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility)>,
    mut tips: Query<(&Tip, &mut Transform), Without<Part>>,
    coals: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // A freshly rolled one is shown too, unlit and whole.
    let spell = farm
        .spell()
        .filter(|spell| matches!(spell.what, Leisure::Joint | Leisure::Roll));
    let (smoking, roll) = *smoked;
    if spell.is_none() {
        if smoking {
            *smoked = (false, (roll + 1) % ROLLS);
        }
        return;
    }
    smoked.0 = true;
    let lit = spell.filter(|spell| spell.what == Leisure::Joint);
    let at = lit.map_or(0.0, |spell| spell.clip_time());
    let paper = paper_left(lit.map_or(0.0, |spell| spell.elapsed));
    for (&part, mut transform, mut visibility) in &mut parts {
        match part {
            Part::Roll(n) => {
                visibility.set_if_neq(if n == roll {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
            Part::Paper => transform.scale.y = paper,
            Part::Burn => transform.translation.y = CRUTCH + PAPER * paper,
        }
    }
    let end = LIPS + AXIS.normalize() * (CRUTCH + PAPER * paper + COAL + 0.004);
    for (tip, mut transform) in &mut tips {
        if *tip == Tip::Joint {
            transform.translation = end;
        }
    }
    let drawing = DRAWS.iter().any(|&(from, to)| (from..to).contains(&at));
    let glow = if drawing { 2.6 } else { 1.0 } * (1.0 + 0.15 * (at * 17.0).sin());
    for (name, material) in &coals {
        if name.0 == "Ember"
            && let Some(mut coal) = materials.get_mut(&material.0)
        {
            coal.emissive = LinearRgba::rgb(4.0, 0.65, 0.02) * glow;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_joint_only_gets_shorter_and_stays_clear_of_the_fingers() {
        let lengths: Vec<f32> = (0..=200)
            .map(|tick| paper_left(tick as f32 * 0.1))
            .collect();
        assert_eq!(lengths[0], 1.0);
        assert!(lengths.windows(2).all(|pair| pair[1] <= pair[0]));
        assert!((lengths[200] - LEFT).abs() < 0.001);
        // The fingers hold it 0.055 from the lips.
        assert!(CRUTCH + PAPER * LEFT > 0.06);
    }
}
