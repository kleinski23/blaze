//! The plants standing in the beds, rebuilt whenever a bed's crop, growth or bunch changes.

use bevy::prelude::*;

use super::{Crop, Farm, bed_top, effects::Popping, plot_center};
use crate::visual;

/// Big enough to read from the camera, short enough to leave the farmer in view.
const CROP_SCALE: f32 = 1.05;

#[derive(Component, Clone, Copy, PartialEq)]
pub(crate) struct Planting {
    pub(super) bed: usize,
    pub(super) crop: Crop,
    pub(super) stage: u8,
    pub(super) plants: u8,
}

impl Planting {
    pub(super) fn ripe(self) -> bool {
        self.stage >= self.crop.days()
    }

    fn growth(self) -> &'static str {
        match self.stage {
            0 => "seedling",
            _ if self.ripe() => "flowering",
            _ => "young",
        }
    }

    /// The model's size before the bunch shrinks it to fit.
    fn size(self) -> f32 {
        let last_young = self.crop.days() - 1;
        match self.growth() {
            "seedling" => 2.3,
            "young" if self.stage < last_young => CROP_SCALE * 0.75,
            _ => CROP_SCALE,
        }
    }
}

/// Where each plant of a bunch stands, and how much smaller it grows to share the bed.
fn arrangement(plants: u8) -> (&'static [(f32, f32)], f32) {
    match plants {
        0 | 1 => (&[(0.0, 0.0)], 1.15),
        2 => (&[(-0.17, -0.10), (0.16, 0.13)], 0.92),
        3 => (&[(-0.20, -0.15), (0.20, -0.07), (-0.03, 0.20)], 0.78),
        _ => (
            &[(-0.19, -0.20), (0.20, -0.15), (-0.17, 0.19), (0.19, 0.17)],
            0.68,
        ),
    }
}

pub(crate) fn grow(
    mut commands: Commands,
    farm: Res<Farm>,
    assets: Res<AssetServer>,
    standing: Query<(Entity, &Planting)>,
) {
    if !farm.is_changed() {
        return;
    }
    let mut by_bed = [None; super::BEDS];
    for (entity, planting) in &standing {
        by_bed[planting.bed] = Some((entity, planting));
    }
    for (bed, plot) in farm.plots.iter().enumerate() {
        let wanted = plot.crop.map(|crop| Planting {
            bed,
            crop,
            stage: plot.growth,
            plants: plot.count(),
        });
        let current = by_bed[bed];
        if current.map(|(_, planting)| *planting) == wanted {
            continue;
        }
        if let Some((entity, _)) = current {
            commands.entity(entity).despawn();
        }
        let Some(planting) = wanted else { continue };
        let center = plot_center(bed);
        let group = commands
            .spawn((
                planting,
                Popping::default(),
                Transform::from_xyz(center.x, bed_top(bed), center.y),
                Visibility::default(),
            ))
            .id();
        let (spots, shrink) = arrangement(planting.plants);
        for (index, &(x, z)) in spots.iter().enumerate() {
            // A turn and a slight size difference keep neighbours from looking stamped out.
            let turn = (bed * 3 + index) as f32 * 2.4;
            let uneven = 1.0 + 0.12 * (turn * 1.7).sin();
            visual::scene(
                &mut commands,
                &assets,
                format!(
                    "farm/crops/{}-{}.glb#Scene0",
                    planting.crop.strain().model,
                    planting.growth()
                ),
                Transform::from_xyz(x, 0.0, z)
                    .with_rotation(Quat::from_rotation_y(turn))
                    .with_scale(Vec3::splat(planting.size() * shrink * uneven)),
                Some(group),
            );
        }
    }
}
