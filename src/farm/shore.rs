use bevy::{
    asset::RenderAssetUsages,
    camera::primitives::Aabb,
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

/// Where the meadow gives way to the beach, as an x coordinate along the coast.
pub(crate) fn turf_line(z: f32) -> f32 {
    let wander = 0.24 * (z * 0.83 + 0.4).sin() + 0.11 * (z * 2.17 + 1.3).sin();
    // Straighten beside the dock so the planks keep their footing.
    bank(z) + wander * (((z - dock_at().y).abs() - 0.6) / 1.4).clamp(0.0, 1.0)
}

/// How wide the beach is at `z`. The harbour has none: its quay stands in deep water.
pub(crate) fn sands(z: f32) -> f32 {
    let along = z - dock_at().y;
    let clear = (along - 8.7).max(-7.9 - along);
    let wide = 3.7 + 0.45 * (z * 0.21 + 0.6).sin() + 0.18 * (z * 0.57 + 2.0).sin();
    smooth(clear / 6.0) * wide
}

/// Where the sea begins at rest, as an x coordinate along the coast.
pub(crate) fn coast(z: f32) -> f32 {
    turf_line(z) + sands(z)
}

/// From 0 to 1, whether the coast at `z` is open sand rather than the harbour's stone bank.
pub(crate) fn sandy(z: f32) -> f32 {
    smooth(sands(z) / 2.0)
}

/// Whether a hull would touch bottom on the beach at `at`.
pub(super) fn aground(at: Vec2) -> bool {
    at.x < coast(at.y) + 1.3 * sandy(at.y)
}

/// The pier's lamps, the marina's and those on the harbour's jetties. Matches `water.wesl`.
const LAMPS: usize = 9;

/// Where each lantern over the sea hangs.
fn sea_lamps() -> [Vec4; LAMPS] {
    let mut heads = super::port::lamp_heads().chain(super::marina::lamp_heads());
    std::array::from_fn(|_| heads.next().map_or(Vec4::ZERO, |(at, _)| at.extend(1.0)))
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

/// The sea in strips along the coast, so those out of view are not drawn. All hang on the
/// first and share its material.
pub(super) fn water(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<Water>,
) -> Entity {
    let material = materials.add(Water {
        posts: super::port::surf(),
        lamps: sea_lamps(),
        ..default()
    });
    let mut first = None;
    for (mesh, bounds) in strips().chain([pond()]) {
        let mut strip = commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            bounds,
        ));
        match first {
            Some(parent) => {
                strip.insert(ChildOf(parent));
            }
            None => first = Some(strip.id()),
        }
    }
    first.expect("the sea has strips")
}

const ROWS: u32 = 435;
const COLS: u32 = 184;
/// Columns that lie on the sand, where the waves run up and back.
const WASH: u32 = 12;
/// How far up the beach the waves ever run.
const WASH_REACH: f32 = 2.6;

/// A patch of water, and a box with room for the swell about it.
fn sheet(positions: Vec<[f32; 3]>, shore: Vec<[f32; 2]>, indices: Vec<u32>) -> (Mesh, Aabb) {
    let (low, high) = positions
        .iter()
        .fold((Vec3::MAX, Vec3::MIN), |(low, high), &at| {
            (low.min(at.into()), high.max(at.into()))
        });
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, shore);
    mesh.insert_indices(Indices::U32(indices));
    (mesh, Aabb::from_min_max(low - Vec3::Y, high + Vec3::Y))
}

/// Grids from the top of the wash to the horizon, fine wherever the boat can go.
fn strips() -> impl Iterator<Item = (Mesh, Aabb)> {
    const DEEP: u32 = 62;
    (0..ROWS - 1).step_by(DEEP as usize).map(|from| {
        let to = (from + DEEP).min(ROWS - 1);
        let (mut positions, mut shore, mut indices) = (Vec::new(), Vec::new(), Vec::new());
        for row in from..=to {
            // Only widen the spacing past the sailing area.
            let depth = row as f32 - 217.0;
            let z = depth * 0.3 + depth.signum() * (depth.abs() - 200.0).max(0.0) * 0.9;
            let (edge, sandy) = (coast(z), sandy(z));
            for col in 0..COLS {
                // Finest at the beach, even across the sea, coarse toward the horizon.
                let out = if col < WASH {
                    -WASH_REACH * (1.0 - col as f32 / WASH as f32)
                } else {
                    let col = col - WASH;
                    34.0 * (col.min(99) as f32 / 99.0).powf(1.7)
                        + (col.clamp(99, 159) - 99) as f32 * 0.6
                        + (col.max(159) - 159) as f32 * 1.8
                };
                let x = edge + out;
                // Up the beach the sheet lies just over the sand.
                let y = if out < 0.0 && sandy > 0.0 {
                    WATER_LEVEL.max(crate::world::height(x, z) + 0.03)
                } else {
                    WATER_LEVEL
                };
                positions.push([x, y, z]);
                shore.push([out, sandy]);
                if row < to && col + 1 < COLS {
                    let index = (row - from) * COLS + col;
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
        sheet(positions, shore, indices)
    })
}

/// The pond shares the sea's material, weather and rain rings.
fn pond() -> (Mesh, Aabb) {
    const CELLS: u32 = 60;
    let span = CELLS as f32 * 0.25;
    let (mut positions, mut shore, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    for row in 0..=CELLS {
        for col in 0..=CELLS {
            let delta = Vec2::new(col as f32, row as f32) * 0.5 - Vec2::splat(span);
            let at = super::POND + delta;
            let i = positions.len() as u32;
            positions.push([at.x, WATER_LEVEL, at.y]);
            shore.push([super::pond::within(at) * 0.58, 0.]);
            // Only about the pond itself: the sheet would otherwise show in the ravine.
            let middle = at + Vec2::splat(0.25);
            if row < CELLS && col < CELLS && super::pond::within(middle) > -1.0 {
                let below = i + CELLS + 1;
                indices.extend([i, below, i + 1, i + 1, below, below + 1]);
            }
        }
    }
    sheet(positions, shore, indices)
}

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

    // Marram and what the sea leaves behind. Steady numbers vary each piece.
    for i in 0..110 {
        let k = i as f32;
        let random = |salt: f32| ((k * 12.9898 + salt).sin() * 43_758.547).fract().abs();
        let z = -58.0 + k * 1.08 + random(1.0) * 0.9;
        let landing = |root: Vec2| (z - root.y).abs() < 1.9;
        if sands(z) < 2.4 || landing(super::port::ROOT) || landing(super::marina::ROOT) {
            continue;
        }
        let mut lay = |path, x: f32, size: f32| {
            let at = Vec3::new(x, crate::world::height(x, z) - 0.01, z);
            model(
                commands,
                path,
                at,
                size,
                random(2.0) * std::f32::consts::TAU,
            );
        };
        if random(3.0) < 0.55 {
            let x = turf_line(z) + 0.1 + 1.1 * random(4.0);
            lay(
                "farm/flora/seed-grass.glb#Scene0",
                x,
                0.9 + 0.6 * random(5.0),
            );
        }
        // The wrack line, where the highest waves turn back.
        let wrack = coast(z) - 1.5 - 0.5 * random(6.0);
        match (random(7.0) * 16.0) as u32 {
            0 | 1 => lay("farm/reef/find-shell.glb#Scene0", wrack, 0.9),
            2 | 3 => lay("farm/reef/starfish.glb#Scene0", wrack + 0.3, 0.8),
            4 => lay("farm/reef/conch.glb#Scene0", wrack, 0.9),
            5 => lay("farm/reef/crab.glb#Scene0", wrack - 0.3, 0.8),
            6 => lay("farm/world/driftwood.glb#Scene0", wrack - 0.6, 0.9),
            7 | 8 => lay("farm/reef/ulva.glb#Scene0", wrack + 0.5, 0.6),
            9 => lay("farm/flora/pebbles.glb#Scene0", wrack, 0.9),
            _ => {}
        }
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
    fn a_hull_keeps_off_the_beach_and_floats_in_every_berth() {
        assert!(aground(Vec2::new(coast(6.0) + 0.5, 6.0)));
        assert!(!aground(Vec2::new(coast(6.0) + 2.0, 6.0)));
        for slip in 0..super::super::marina::SLIP_COUNT {
            assert!(!aground(super::super::marina::berth(slip)), "{slip}");
        }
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
