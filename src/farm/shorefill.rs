//! What the player's shaping brings with it: stacked boulders to walk out and fish from, and
//! reeds, stones and weed wherever shaped water meets land.

use std::collections::BTreeSet;

use bevy::prelude::*;

use super::{Farm, PLOT_ORIGIN, coast, grid, rockshelf, shore::WATER_LEVEL};
use crate::{
    visual,
    world::sculpt::{self, Sculpt},
};

/// Everything planted for the shaping, redone whenever it changes.
#[derive(Component)]
pub(crate) struct Fill;

fn water(sculpt: &Sculpt, cell: IVec2) -> bool {
    let at = PLOT_ORIGIN + grid::center(cell);
    match sculpt.level(cell) {
        Some(level) => level == sculpt::WATER,
        None => at.x > coast(at.y) - 0.2,
    }
}

/// The middle of every edge where a shaped hex or boulder has land one side and water the
/// other: where to plant, the way out into the water, and a steady number to vary it by.
fn edges(sculpt: &Sculpt) -> Vec<(Vec2, Vec2, u32)> {
    let mut seen = BTreeSet::new();
    let mut edges = Vec::new();
    let dry = |cell| super::SHOAL && sculpt.rock(cell) || !water(sculpt, cell);
    let shaped = sculpt
        .cells()
        .map(|(cell, _)| cell)
        .chain(sculpt.rocks().filter(|_| super::SHOAL));
    for cell in shaped {
        let middle = PLOT_ORIGIN + grid::center(cell);
        for side in grid::SIDES {
            let near = grid::cell_at(middle + side * grid::SIZE - PLOT_ORIGIN);
            if dry(cell) == dry(near) {
                continue;
            }
            let pair = if (cell.x, cell.y) < (near.x, near.y) {
                (cell.x, cell.y, near.x, near.y)
            } else {
                (near.x, near.y, cell.x, cell.y)
            };
            if seen.insert(pair) {
                let out = if dry(cell) { side } else { -side };
                let n = (pair.0.wrapping_mul(73) ^ pair.1.wrapping_mul(151) ^ pair.2 * 31 ^ pair.3)
                    .unsigned_abs();
                edges.push((middle + side * grid::SIZE * 0.5, out, n));
            }
        }
    }
    edges
}

pub(crate) fn shorefill(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    farm: Res<Farm>,
    mut shown: Local<Sculpt>,
    fills: Query<Entity, With<Fill>>,
) {
    if !farm.is_changed() || *shown == *farm.sculpt() {
        return;
    }
    shown.clone_from(farm.sculpt());
    for entity in &fills {
        commands.entity(entity).despawn();
    }
    let root = commands
        .spawn((Fill, Transform::default(), Visibility::Inherited))
        .id();
    // Stacked boulders grow one shelf between them.
    let footings: Vec<_> = shown
        .rocks()
        .filter(|_| super::SHOAL)
        .map(|cell| (PLOT_ORIGIN + grid::center(cell), grid::WIDTH * 0.66))
        .collect();
    rockshelf::spawn(
        &mut commands,
        &assets,
        &mut meshes,
        &mut materials,
        root,
        &footings,
    );
    let mut model = |path: &str, at: Vec3, size: Vec3, turn: f32| {
        visual::scene(
            &mut commands,
            &assets,
            format!("farm/{path}.glb#Scene0"),
            Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_y(turn))
                .with_scale(size),
            Some(root),
        );
    };
    for (at, out, n) in edges(&shown) {
        let turn = n as f32;
        let spot = |reach: f32, y: f32| {
            let at = at + out * reach;
            Vec3::new(at.x, y, at.y)
        };
        let (path, reach, y, size) = match n % 6 {
            0 => ("world/reeds", 0.12, WATER_LEVEL - 0.03, 0.8),
            1 => ("flora/pebbles", 0.0, WATER_LEVEL - 0.03, 1.2),
            2 => ("reef/seagrass", 0.2, WATER_LEVEL - 0.1, 0.8),
            3 => ("flora/flat-rock", 0.15, WATER_LEVEL - 0.03, 1.0),
            4 => ("reef/ulva", 0.18, WATER_LEVEL, 0.8),
            _ => continue,
        };
        model(path, spot(reach, y), Vec3::splat(size), turn);
        // Lily pads keep to still water inland.
        if n % 11 == 0 && at.x < coast(at.y) - 1.0 {
            model(
                "world/lilies",
                spot(0.45, WATER_LEVEL),
                Vec3::splat(0.8),
                turn * 1.7,
            );
        }
    }
}
