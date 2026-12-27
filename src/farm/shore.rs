use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

use super::{bank_at, dock_at};
use crate::visual;
use crate::world::relief::{ISLANDS, off_shore};

/// The sea sits below the yard, leaving a bank down to it.
pub(crate) const WATER_LEVEL: f32 = -0.5;

/// Open-water swell: direction, wavelength, speed and height. `water.wesl` repeats these.
const WAVES: [(f32, f32, f32, f32, f32); 5] = [
    (-0.99, -0.12, 9.5, 1.70, 0.045),
    (-0.97, 0.24, 5.3, 1.30, 0.055),
    (-0.60, -0.80, 3.4, 1.10, 0.034),
    (-0.85, 0.53, 2.2, 0.95, 0.022),
    (0.20, 0.98, 1.6, 0.85, 0.014),
];

/// The long roller of open water, as `WAVES`.
const ROLLER: (f32, f32, f32, f32, f32) = (-0.95, -0.31, 15.0, 2.6, 0.07);

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far the sea stands above or below its rest level; it calms toward the beach, the
/// harbour and the islands, rolls higher offshore and rises with the weather.
pub(crate) fn swell(at: Vec2, time: f32) -> f32 {
    let open = ((at.x - coast(at.y) - 0.15) / 3.05).clamp(0.0, 1.0);
    // Sets roll through: patches of tall water between patches of slack.
    let group = 0.7
        + 0.45
            * (0.21 * at.x + 0.13 * at.y - 0.23 * time).sin()
            * (-0.09 * at.x + 0.27 * at.y + 0.17 * time).sin();
    let mut sum = 0.0;
    let offshore = smooth((at.distance(bank_at()) - 6.0) / 24.0);
    let waves = WAVES
        .into_iter()
        .map(|wave| (wave, 1.0 + 0.5 * offshore))
        .chain([(ROLLER, offshore)]);
    for (index, ((x, z, length, speed, height), strength)) in waves.enumerate() {
        let k = std::f32::consts::TAU / length;
        // Crest lines bend instead of marching in parallel.
        let bend = 1.1 * (k * 0.31 * (x * at.y - z * at.x) + index as f32 * 1.7).sin();
        let phase = k * (x * at.x + z * at.y - speed * time) + bend;
        // Peaked crests over broad troughs.
        sum += strength * height * 2.0 * ((0.5 + 0.5 * phase.sin()).powf(1.7) - 0.4);
    }
    let shelter = (0..ISLANDS.len())
        .map(|index| off_shore(index, at))
        .fold(f32::MAX, f32::min);
    smooth(open) * smooth(shelter / 4.0) * group * crate::weather::at(time).swell * sum
}

/// Heave and lean of a hull floating at `at`.
pub(super) fn ride(at: Vec2, time: f32) -> (f32, Quat) {
    const SPAN: f32 = 0.7;
    let east = Vec2::X * SPAN;
    let south = Vec2::Y * SPAN;
    let [e, w, s, n] = [at + east, at - east, at + south, at - south].map(|p| swell(p, time));
    let normal = Vec3::new((w - e) / (2.0 * SPAN), 1.0, (n - s) / (2.0 * SPAN)).normalize();
    (
        (e + w + s + n) / 4.0,
        Quat::from_rotation_arc(Vec3::Y, normal),
    )
}

/// Sample along the keel and across the beam so turning into waves changes the motion.
pub(super) fn hull_ride(at: Vec2, heading: Quat, time: f32) -> (f32, Quat) {
    let forward = super::horizontal(heading * Vec3::Z);
    let side = forward.perp();
    let bow = forward * 1.18;
    let rail = side * 0.57;
    let [front, back, left, right] =
        [at + bow, at - bow, at + rail, at - rail].map(|p| swell(p, time));
    let slope = forward * ((back - front) / 2.36) + side * ((right - left) / 1.14);
    let normal = Vec3::new(slope.x, 1.0, slope.y).normalize();
    (
        (front + back + left + right) * 0.25,
        Quat::from_rotation_arc(Vec3::Y, normal),
    )
}

/// A buoy or foam patch that rides the swell from its resting height.
#[derive(Component)]
pub(crate) struct Floating;

pub(crate) fn float(time: Res<Time>, mut floating: Query<&mut Transform, With<Floating>>) {
    let now = time.elapsed_secs_wrapped();
    for mut transform in &mut floating {
        let at = transform.translation;
        let (lift, lean) = ride(Vec2::new(at.x, at.z), now);
        transform.translation.y = lift;
        transform.rotation = lean;
    }
}

/// How far the whole waterfront has been carried out to sea, for more ground behind it.
pub(super) const GAIN: f32 = 8.0;

/// The run of the coast before its small wander: nearly straight, with long easy swells.
pub(crate) fn bank(z: f32) -> f32 {
    let swell: f32 = [(-8.0, 14.0, 0.8), (16.0, 10.0, 0.5), (37.0, 12.0, 0.8)]
        .into_iter()
        .map(|(middle, half, out): (f32, f32, f32)| {
            let t = ((z - middle).abs() / half).min(1.0);
            out * (0.5 + 0.5 * (t * std::f32::consts::PI).cos())
        })
        .sum();
    5.12 + GAIN + swell
}

/// Where the land ends, as an x coordinate along the coast.
pub(crate) fn coast(z: f32) -> f32 {
    let wander = 0.24 * (z * 0.83 + 0.4).sin() + 0.11 * (z * 2.17 + 1.3).sin();
    // Straighten beside the dock so the planks keep their footing.
    bank(z) + wander * (((z - dock_at().y).abs() - 0.6) / 1.4).clamp(0.0, 1.0)
}

/// The pier's lamps and the marina's. Matches `water.wesl`.
const LAMPS: usize = 6;

/// Where each lantern over the sea hangs.
fn sea_lamps() -> [Vec4; LAMPS] {
    let mut heads = super::port::lamp_heads().chain(super::marina::lamp_heads());
    std::array::from_fn(|_| {
        heads
            .next()
            .map_or(Vec4::ZERO, |(at, _)| at.extend(1.0))
    })
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Default)]
pub(crate) struct Water {
    #[uniform(0)]
    pub(super) wake: Vec4,
    /// x: swell height. y: rain. z: cloud.
    #[uniform(1)]
    pub(crate) weather: Vec4,
    #[texture(2)]
    #[sampler(3)]
    pub(super) ripples: Handle<Image>,
    /// The ripple map's corner and width in the world.
    #[uniform(4)]
    pub(super) window: Vec4,
    /// Piles and rocks to foam against: x, z and radius.
    #[uniform(5)]
    pub(super) posts: [Vec4; super::port::SURF],
    /// The lanterns over the sea, to be mirrored in it.
    #[uniform(5)]
    pub(super) lamps: [Vec4; LAMPS],
}

impl Material for Water {
    fn vertex_shader() -> ShaderRef {
        "shaders/water.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/water.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn enable_shadows() -> bool {
        false
    }

    fn enable_prepass() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        crate::quality::lighten(descriptor);
        crate::quality::mirroring(descriptor);
        Ok(())
    }
}

pub(super) fn water(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<Water>,
) -> Entity {
    commands
        .spawn((
            Mesh3d(meshes.add(surface())),
            MeshMaterial3d(materials.add(Water {
                posts: super::port::surf(),
                lamps: sea_lamps(),
                ..default()
            })),
        ))
        .id()
}

/// A grid from just inside the shoreline to the horizon, fine wherever the boat can go.
fn surface() -> Mesh {
    const ROWS: u32 = 435;
    const COLS: u32 = 173;
    let mut positions = Vec::with_capacity((ROWS * COLS) as usize);
    let mut shore = Vec::with_capacity(positions.capacity());
    let mut indices = Vec::with_capacity(((ROWS - 1) * (COLS - 1) * 6) as usize);
    for row in 0..ROWS {
        // Only widen the spacing past the sailing area.
        let depth = row as f32 - 217.0;
        let z = depth * 0.3 + depth.signum() * (depth.abs() - 200.0).max(0.0) * 0.9;
        for col in 0..COLS {
            // Finest at the beach, even across the sea, coarse toward the horizon.
            let out = -0.5
                + 34.5 * (col.min(100) as f32 / 100.0).powf(1.7)
                + (col.clamp(100, 160) - 100) as f32 * 0.6
                + (col.max(160) - 160) as f32 * 1.8;
            positions.push([coast(z) + out, WATER_LEVEL, z]);
            shore.push([out, 0.0]);
            if row + 1 < ROWS && col + 1 < COLS {
                let index = row * COLS + col;
                indices.extend([
                    index,
                    index + COLS,
                    index + 1,
                    index + 1,
                    index + COLS,
                    index + COLS + 1,
                ]);
            }
        }
    }
    // The pond shares the sea material, weather and rain rings in the same draw.
    const POND_CELLS: u32 = 60;
    let span = POND_CELLS as f32 * 0.25;
    for row in 0..=POND_CELLS {
        for col in 0..=POND_CELLS {
            let delta = Vec2::new(col as f32, row as f32) * 0.5 - Vec2::splat(span);
            let at = super::POND + delta;
            let i = positions.len() as u32;
            positions.push([at.x, WATER_LEVEL, at.y]);
            shore.push([super::pond::within(at) * 0.58, 0.]);
            // Only about the pond itself: the sheet would otherwise show in the ravine.
            let middle = at + Vec2::splat(0.25);
            if row < POND_CELLS && col < POND_CELLS && super::pond::within(middle) > -1.0 {
                let below = i + POND_CELLS + 1;
                indices.extend([i, below, i + 1, i + 1, below, below + 1]);
            }
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, shore);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// The harbour's own boats: hull number, then where each floats from `dock_at()`.
pub(super) const BERTHS: [(u8, f32, f32); 3] = [(3, 2.2, -4.85), (9, 2.3, 3.85), (4, 2.3, 7.2)];

pub(super) fn boulders() -> impl Iterator<Item = (Vec2, f32)> {
    [
        (-14.7, 1.65),
        (-5.35, 2.0),
        (6.95, 1.8),
        (18.3, 2.1),
        (31.2, 1.55),
        (41.1, 1.9),
    ]
    .into_iter()
    .map(|(z, size)| (Vec2::new(coast(z) + 0.08, z), size))
}

pub(super) fn landmarks(commands: &mut Commands, assets: &AssetServer) {
    let model = |commands: &mut Commands, path: &'static str, at: Vec3, size: f32, turn: f32| {
        let place = Transform::from_translation(at)
            .with_rotation(Quat::from_rotation_y(turn))
            .with_scale(Vec3::splat(size));
        visual::scene(commands, assets, path, place, None)
    };

    for (at, size) in boulders() {
        model(
            commands,
            "farm/flora/boulder.glb#Scene0",
            Vec3::new(at.x, WATER_LEVEL - 0.06, at.y),
            size,
            at.y,
        );
    }

    // Leave open stretches between beds, especially around the fishing jetty.
    for (index, center) in [
        -15.6, -6.1, -4.5, -0.8, 7.9, 9.3, 17.5, 24.6, 32.0, 40.2, 46.0,
    ]
    .into_iter()
    .enumerate()
    {
        let turn = index as f32 * 2.4;
        for (offset, out, size) in [(-0.52, 0.22, 0.78), (0.0, 0.34, 1.35), (0.42, 0.56, 0.92)] {
            let z = center + offset;
            let at = Vec3::new(coast(z) + out, WATER_LEVEL - 0.03, z);
            model(
                commands,
                "farm/world/reeds.glb#Scene0",
                at,
                size,
                turn + offset * 4.0,
            );
        }
    }

    // Lily pads by the bank, riding the swell; the open sea stays clear.
    for (index, (x, z)) in [
        (coast(-6.2) + 1.5, -6.2),
        (coast(-4.4) + 1.2, -4.4),
        (9.6 + GAIN, -8.0),
        (coast(8.6) + 1.3, 8.6),
    ]
    .into_iter()
    .enumerate()
    {
        let float = commands
            .spawn((
                Floating,
                Transform::from_xyz(x, 0.0, z),
                Visibility::Inherited,
            ))
            .id();
        let place = Transform::from_xyz(0.0, WATER_LEVEL + 0.012, 0.0)
            .with_rotation(Quat::from_rotation_y(index as f32 * 2.1));
        visual::scene(
            commands,
            assets,
            "farm/world/lilies.glb#Scene0",
            place,
            Some(float),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hull_follows_the_keel_and_stays_level_on_land() {
        let at = Vec2::new(12.0 + GAIN, 2.0);
        let (lift, lean) = hull_ride(at, Quat::IDENTITY, 1.0);
        let (across, _) = hull_ride(at, Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), 1.0);
        assert!((lift - across).abs() > 0.0001);
        assert!(lean.is_normalized() && lean.angle_between(Quat::IDENTITY) < 0.3);
        assert_eq!(
            hull_ride(Vec2::ZERO, Quat::IDENTITY, 1.0),
            (0.0, Quat::IDENTITY)
        );
    }

    #[test]
    fn the_sea_is_calm_at_the_beach_and_rolls_offshore() {
        let mut highest: f32 = 0.0;
        for step in 0..200 {
            let time = step as f32 * 0.1;
            assert_eq!(swell(Vec2::new(coast(2.0), 2.0), time), 0.0);
            highest = highest.max(swell(Vec2::new(14.0 + GAIN, 2.0), time).abs());
        }
        assert!((0.05..0.3).contains(&highest), "{highest}");
    }
}
