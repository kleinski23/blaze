//! The look of anything burning, and how unevenly it burns. `fire.wesl` does the moving.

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

#[derive(Asset, TypePath, AsBindGroup, Clone, Default)]
pub(crate) struct Fire {
    /// x: dusk. y: 1 where motion is turned down. z: how high the fire burns just now.
    #[uniform(0)]
    pub(super) look: Vec4,
}

impl Material for Fire {
    fn vertex_shader() -> ShaderRef {
        "shaders/fire.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/fire.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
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
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// As `fire.wesl`.
const FLAME: f32 = 0.0;
const COALS: f32 = 1.0;
const SPARK: f32 = 2.0;
const SMOKE: f32 = 3.0;
const HALO: f32 = 4.0;
const STEAM: f32 = 5.0;
const SMOKING: f32 = 6.0;
const FIREFLY: f32 = 7.0;

#[derive(Default)]
struct Quads {
    positions: Vec<[f32; 3]>,
    shapes: Vec<[f32; 3]>,
    corners: Vec<[f32; 2]>,
    seeds: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl Quads {
    fn add(&mut self, at: Vec3, width: f32, height: f32, kind: f32, seed: f32) {
        let first = self.positions.len() as u32;
        for corner in [[-1.0, 0.0], [1.0, 0.0], [1.0, 1.0], [-1.0, 1.0]] {
            self.positions.push(at.to_array());
            self.shapes.push([width, height, kind]);
            self.corners.push(corner);
            self.seeds.push([seed, 0.0]);
        }
        self.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
    }

    fn mesh(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.shapes);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.corners);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, self.seeds);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }
}

/// A repeatable number in [0, 1).
fn roll(n: u32) -> f32 {
    (n as f32 * 0.618_034 + 0.137).fract()
}

/// The open fire's flames about `hearth`, `size` against the camp's.
fn tongues(quads: &mut Quads, hearth: Vec3, size: f32) {
    // Toward the eye is +x and +z, so the nearer tongues come last.
    for (x, z, foot, width, height, seed) in [
        (-0.10, -0.12, 0.10, 0.62, 1.05, 0.11),
        (0.0, 0.0, 0.08, 0.88, 1.18, 0.47),
        (-0.22, 0.12, 0.09, 0.46, 0.66, 0.73),
        (0.24, -0.04, 0.09, 0.44, 0.74, 0.29),
        (0.10, 0.17, 0.08, 0.56, 0.62, 0.89),
    ] {
        let at = hearth + Vec3::new(x * size, foot, z * size);
        let size = size * 1.05;
        quads.add(at, width * size, height * size, FLAME, seed);
    }
}

/// The same fire, small, for a fire pit stood in the yard.
pub(super) fn pit() -> Mesh {
    let mut quads = Quads::default();
    quads.add(Vec3::Y * 0.095, 0.55, 0.0, COALS, 0.55);
    tongues(&mut quads, Vec3::ZERO, 0.55);
    for n in 0..10 {
        let at = Vec3::new((roll(n) - 0.5) * 0.2, 0.0, (roll(n + 57) - 0.5) * 0.2);
        quads.add(at, 0.018, 0.0, SPARK, roll(n + 3));
    }
    quads.mesh()
}

/// The same flames over the logs of a fireplace, `size` against the camp's. No sparks: they would
/// fly up through the mantel.
pub(super) fn grate(size: f32) -> Mesh {
    let mut quads = Quads::default();
    quads.add(Vec3::Y * 0.05, 1.1 * size, 0.0, COALS, 0.42);
    tongues(&mut quads, Vec3::ZERO, size);
    quads.mesh()
}

/// The camp's fire about the middle of its pit, drawn back to front: the open fire at
/// `hearth` and the coals at `grill`.
pub(super) fn campfire(hearth: Vec2, grill: Vec2) -> Mesh {
    let mut quads = Quads::default();
    let [hearth, grill] = [hearth, grill].map(|at| Vec3::new(at.x, 0.0, at.y));
    quads.add(hearth + Vec3::Y * 0.095, 1.1, 0.0, COALS, 0.3);
    quads.add(grill + Vec3::Y * 0.095, 1.05, 0.0, COALS, 0.8);
    tongues(&mut quads, hearth, 1.0);
    for n in 0..9 {
        quads.add(hearth + Vec3::Y * 1.0, 0.75, 2.4, SMOKE, n as f32 / 9.0);
        // Rising only while there is something on.
        quads.add(hearth + Vec3::Y * 1.3, 0.55, 1.2, STEAM, n as f32 / 9.0);
        quads.add(grill + Vec3::Y * 0.45, 0.55, 1.4, SMOKING, n as f32 / 9.0);
    }
    for n in 0..34 {
        let at = Vec3::new((roll(n) - 0.5) * 0.3, 0.0, (roll(n + 57) - 0.5) * 0.3);
        quads.add(hearth + at, 0.022, 0.0, SPARK, roll(n + 3));
    }
    for n in 0..12 {
        let turn = roll(n + 9) * std::f32::consts::TAU;
        let out = 1.9 + roll(n + 31) * 1.7;
        let at = Vec3::new(turn.cos() * out, 0.5 + roll(n + 5) * 1.3, turn.sin() * out);
        quads.add(at, 0.02, 0.0, FIREFLY, roll(n + 17));
    }
    quads.mesh()
}

/// A halo at each place, as wide as given.
pub(super) fn haloes(lamps: impl Iterator<Item = (Vec3, f32)>) -> Mesh {
    let mut quads = Quads::default();
    for (n, (at, width)) in lamps.enumerate() {
        quads.add(at, width, 0.0, HALO, roll(n as u32));
    }
    quads.mesh()
}

/// Smooth noise along a line, from -1 to 1.
fn wander(t: f32) -> f32 {
    let speck = |n: f32| ((n * 127.1).sin() * 43_758.547).fract();
    let (n, f) = (t.floor(), t - t.floor());
    speck(n).lerp(speck(n + 1.0), f * f * (3.0 - 2.0 * f))
}

/// How high a fire burns at `time`, about 1: a slow, gentle breathing that never snaps.
pub(crate) fn flicker(time: f32, seed: f32) -> f32 {
    let t = time + seed * 19.0;
    1.0 + 0.035 * wander(t * 0.7) + 0.020 * wander(t * 1.9 + 13.0)
}

/// Where the heart of the fire has leant to: barely enough for its shadows to stir.
pub(super) fn lean(time: f32) -> Vec3 {
    Vec3::new(
        0.012 * wander(time * 0.8 + 3.0),
        0.008 * wander(time * 1.1 + 29.0),
        0.012 * wander(time * 0.9 + 47.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fire_breathes_slowly_and_gently() {
        let mut last = flicker(0.0, 0.0);
        for step in 1..3000 {
            let now = flicker(step as f32 / 60.0, 0.0);
            assert!((0.94..1.06).contains(&now), "{now}");
            assert!((now - last).abs() < 0.006, "{last} {now}");
            last = now;
        }
    }

    #[test]
    fn every_quad_is_two_triangles() {
        let mesh = campfire(Vec2::NEG_X, Vec2::X);
        assert_eq!(mesh.count_vertices() / 4 * 6, mesh.indices().unwrap().len());
    }
}
