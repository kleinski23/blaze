//! Ripples on the sea: the wave equation on a small grid that follows whoever is near the water.
//! Hulls and the fishing float push on it; the sea shader reads it for slopes and foam.

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::{Farm, horizontal, moored, shore::Water};
use crate::character::Player;

const SIDE: usize = 128;
const CELL: f32 = 0.125;
const STEP: f32 = 1.0 / 30.0;
/// (wave speed × step / cell)², stable below a half.
const STIFFNESS: f32 = 0.24;
const FADE: f32 = 0.975;
/// The height either side of rest that the texture can hold. `water.wesl` repeats it.
const RANGE: f32 = 0.12;

#[derive(Resource)]
pub(crate) struct Ripples {
    now: Vec<f32>,
    before: Vec<f32>,
    /// The grid's first cell, counted in cells from the world's origin.
    corner: IVec2,
    due: f32,
    time: f32,
}

impl Default for Ripples {
    fn default() -> Self {
        Self {
            now: vec![0.0; SIDE * SIDE],
            before: vec![0.0; SIDE * SIDE],
            corner: IVec2::ZERO,
            due: 0.0,
            time: 0.0,
        }
    }
}

impl Ripples {
    /// Keeps `centre` near the middle, carrying the water already moving along.
    fn follow(&mut self, centre: Vec2) {
        let corner = (centre / CELL).round().as_ivec2() - IVec2::splat(SIDE as i32 / 2);
        let by = corner - self.corner;
        if by.abs().max_element() < 8 {
            return;
        }
        for buffer in [&mut self.now, &mut self.before] {
            let old = std::mem::replace(buffer, vec![0.0; SIDE * SIDE]);
            for (index, height) in buffer.iter_mut().enumerate() {
                let from = IVec2::new((index % SIDE) as i32, (index / SIDE) as i32) + by;
                if from.cmpge(IVec2::ZERO).all() && from.cmplt(IVec2::splat(SIDE as i32)).all() {
                    *height = old[from.y as usize * SIDE + from.x as usize];
                }
            }
        }
        self.corner = corner;
    }

    /// Pushes the surface down (or, negative, lifts it) around a point in the world.
    pub(crate) fn poke(&mut self, at: Vec2, depth: f32) {
        let cell = (at / CELL).round().as_ivec2() - self.corner;
        for y in -1..=1 {
            for x in -1..=1 {
                let near = cell + IVec2::new(x, y);
                if near.cmpgt(IVec2::ZERO).all() && near.cmplt(IVec2::splat(SIDE as i32 - 1)).all()
                {
                    let share = 1.0 / (1 + x.abs() + y.abs()) as f32;
                    let height = &mut self.now[near.y as usize * SIDE + near.x as usize];
                    *height = (*height - depth * share).clamp(-RANGE, RANGE);
                }
            }
        }
    }

    fn step(&mut self) {
        for y in 1..SIDE - 1 {
            for x in 1..SIDE - 1 {
                let i = y * SIDE + x;
                let around =
                    self.now[i - 1] + self.now[i + 1] + self.now[i - SIDE] + self.now[i + SIDE];
                let here = self.now[i];
                // Written over the older heights, which become the current ones after the swap.
                self.before[i] =
                    (2.0 * here - self.before[i] + STIFFNESS * (around - 4.0 * here)) * FADE;
            }
        }
        std::mem::swap(&mut self.now, &mut self.before);
    }

    fn texels(&self) -> Vec<u8> {
        self.now
            .iter()
            .map(|height| ((height / RANGE * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8)
            .collect()
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ripple(
    farm: Res<Farm>,
    time: Res<Time>,
    players: Query<(&Transform, &Player)>,
    mut ripples: ResMut<Ripples>,
    seas: Query<&MeshMaterial3d<Water>>,
    mut waters: ResMut<Assets<Water>>,
    mut images: ResMut<Assets<Image>>,
    mut map: Local<Option<Handle<Image>>>,
) {
    let (Ok((at, player)), Some(sea)) = (players.single(), seas.iter().next()) else {
        return;
    };
    if farm.is_diving() {
        return;
    }
    let here = horizontal(at.translation);
    ripples.follow(here);
    ripples.due = (ripples.due + time.delta_secs()).min(4.0 * STEP);
    if ripples.due < STEP {
        return;
    }
    let forward = horizontal(at.rotation * Vec3::Z);
    while ripples.due >= STEP {
        ripples.due -= STEP;
        ripples.time += STEP;
        let beat = ripples.time;
        let speed = if farm.sailing {
            player.speed().min(4.0)
        } else {
            0.0
        };
        let hull = if farm.sailing {
            here
        } else {
            horizontal(moored())
        };
        if speed > 0.05 {
            // The bow shoves water aside and the stern leaves a hollow behind it.
            ripples.poke(hull + forward * 1.25, 0.034 * speed);
            ripples.poke(hull - forward * 1.25, -0.022 * speed);
            // Water rolling off both quarters opens the wake into a V.
            for side in [-0.55, 0.55] {
                ripples.poke(hull - forward * 0.7 + forward.perp() * side, 0.012 * speed);
            }
        } else {
            // A resting hull rocks and sends slow rings out from alternate sides.
            let axis = if farm.sailing { forward } else { Vec2::Y };
            let side = axis.perp() * 0.6 * (beat * 2.4).sin().signum();
            ripples.poke(hull + side, 0.004 * (beat * 4.8).sin());
        }
        ripples.step();
    }
    let texels = ripples.texels();
    let handle = map.get_or_insert_with(|| {
        images.add(Image::new(
            Extent3d {
                width: SIDE as u32,
                height: SIDE as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            vec![128; SIDE * SIDE],
            TextureFormat::R8Unorm,
            RenderAssetUsages::default(),
        ))
    });
    if let Some(mut image) = images.get_mut(&*handle) {
        image.data = Some(texels);
    }
    // Touching the material rebinds the new pixels.
    if let Some(mut water) = waters.get_mut(&sea.0) {
        water.ripples = handle.clone();
        let corner = ripples.corner.as_vec2() * CELL;
        water.window = Vec4::new(corner.x, corner.y, SIDE as f32 * CELL, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disturbance_spreads_outward_and_dies_away() {
        let mut ripples = Ripples::default();
        ripples.follow(Vec2::new(8.0, 0.0));
        let at = Vec2::new(8.0, 0.0);
        ripples.poke(at, 0.1);
        let away = |ripples: &Ripples| {
            let cell = (at / CELL).round().as_ivec2() - ripples.corner + IVec2::new(16, 0);
            ripples.now[cell.y as usize * SIDE + cell.x as usize].abs()
        };
        assert_eq!(away(&ripples), 0.0);
        let mut reached = 0.0f32;
        for _ in 0..60 {
            ripples.step();
            reached = reached.max(away(&ripples));
        }
        assert!(reached > 0.0005);
        for _ in 0..600 {
            ripples.step();
        }
        assert!(ripples.now.iter().all(|height| height.abs() < 0.001));
    }

    #[test]
    fn moving_water_stays_put_when_the_grid_follows() {
        let mut ripples = Ripples::default();
        ripples.follow(Vec2::new(8.0, 0.0));
        ripples.poke(Vec2::new(8.0, 0.0), 0.05);
        let height = |ripples: &Ripples| {
            let cell = (Vec2::new(8.0, 0.0) / CELL).round().as_ivec2() - ripples.corner;
            ripples.now[cell.y as usize * SIDE + cell.x as usize]
        };
        let before = height(&ripples);
        ripples.follow(Vec2::new(10.0, 1.0));
        assert_eq!(height(&ripples), before);
    }
}
