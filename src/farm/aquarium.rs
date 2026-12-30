//! What lives in the farmhouse's tanks: fish, weed, bubbles and the water itself. `tank.wesl`
//! does the moving, so a full tank is two meshes and no work each frame.

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

use super::home::Furnishing;

#[derive(Asset, TypePath, AsBindGroup, Clone, Default)]
pub(crate) struct Tank {
    /// xyz: half the size of the water. w: 1 where motion is turned down.
    #[uniform(0)]
    size: Vec4,
    /// The water is seen through. What is in it is not.
    clear: bool,
}

impl Material for Tank {
    fn vertex_shader() -> ShaderRef {
        "shaders/tank.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/tank.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        if self.clear {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        }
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
        // The shader leaves out the walls that face away.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// A tank in the catalogue: where its water is in the model, and who swims there.
struct Waters {
    key: &'static str,
    middle: Vec3,
    half: Vec3,
    fish: &'static [Kind],
    weeds: usize,
}

// The sizes are those `tank()` in `model-retro.py` is given, inside the frame.
const TANKS: [Waters; 2] = [
    Waters {
        key: "fish-tank",
        middle: Vec3::new(0.0, 0.86, 0.0),
        half: Vec3::new(0.41, 0.18, 0.2),
        fish: &[Clown, Clown, Gold, Neon, Neon, Neon, Neon],
        weeds: 9,
    },
    Waters {
        key: "aquarium",
        middle: Vec3::new(0.0, 0.97, 0.0),
        half: Vec3::new(0.87, 0.29, 0.26),
        fish: &[
            Angel, Angel, Tang, Tang, Clown, Clown, Clown, Gold, Neon, Neon, Neon, Neon, Neon, Neon,
        ],
        weeds: 20,
    },
];

/// As `tank.wesl`.
const FISH: f32 = 0.0;
const WEED: f32 = 1.0;
const BUBBLE: f32 = 2.0;
const WALL: f32 = 3.0;
const SAND: f32 = 4.0;
const WATER: f32 = 5.0;
const SURFACE: f32 = 6.0;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Clown,
    Tang,
    Angel,
    Gold,
    Neon,
}
use Kind::{Angel, Clown, Gold, Neon, Tang};

impl Kind {
    /// Length, then height and width as shares of it, then how far its tail and back fin reach.
    fn shape(self) -> (f32, f32, f32, f32, f32) {
        match self {
            Clown => (0.105, 0.40, 0.24, 0.24, 0.12),
            Tang => (0.135, 0.52, 0.18, 0.26, 0.10),
            Angel => (0.120, 0.72, 0.14, 0.24, 0.46),
            Gold => (0.125, 0.44, 0.30, 0.42, 0.18),
            Neon => (0.062, 0.30, 0.18, 0.24, 0.10),
        }
    }

    /// The paint at `along`, from 0 at the nose to 1 at the tail, and `up` from -1 to 1.
    fn paint(self, along: f32, up: f32) -> Vec3 {
        let within = |a: f32, b: f32| (a..b).contains(&along);
        match self {
            Clown if within(0.22, 0.34) || within(0.55, 0.66) || within(0.86, 0.95) => {
                Vec3::new(1.0, 0.95, 0.86)
            }
            Clown => Vec3::new(1.0, 0.30, 0.04),
            Tang if within(0.8, 2.0) => Vec3::new(1.0, 0.72, 0.06),
            Tang if up > 0.1 && within(0.3, 0.75) => Vec3::new(0.02, 0.05, 0.22),
            Tang => Vec3::new(0.04, 0.24, 0.86),
            Angel if within(0.16, 0.24) || within(0.44, 0.54) || within(0.78, 0.86) => {
                Vec3::new(0.05, 0.05, 0.07)
            }
            Angel => Vec3::new(0.94, 0.86, 0.52).lerp(Vec3::splat(0.92), 0.5 - 0.5 * up),
            Gold => Vec3::new(1.0, 0.52, 0.08).lerp(Vec3::new(1.0, 0.80, 0.52), 0.4 - 0.4 * up),
            Neon if up > 0.0 => Vec3::new(0.06, 0.78, 0.92),
            Neon if along > 0.4 => Vec3::new(0.92, 0.08, 0.10),
            Neon => Vec3::new(0.80, 0.86, 0.84),
        }
    }
}

#[derive(Default)]
struct Shape {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    kinds: Vec<Vec2>,
    /// Fish and weed: how far along to the tip. Bubbles: where their column stands.
    ways: Vec<Vec2>,
    colors: Vec<Vec4>,
    indices: Vec<u32>,
}

impl Shape {
    fn point(&mut self, at: Vec3, normal: Vec3, kind: Vec2, way: Vec2, color: Vec3) -> u32 {
        self.positions.push(at);
        self.normals.push(normal);
        self.kinds.push(kind);
        self.ways.push(way);
        self.colors.push(color.extend(1.0));
        self.positions.len() as u32 - 1
    }

    fn quad(&mut self, [a, b, c, d]: [u32; 4]) {
        self.indices.extend([a, b, c, a, c, d]);
    }

    /// A flat side of the tank, `across` and `up` from its middle.
    fn pane(&mut self, kind: f32, at: Vec3, across: Vec3, up: Vec3, normal: Vec3) {
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(u, v)| {
            self.point(
                at + across * u + up * v,
                normal,
                Vec2::new(kind, 0.0),
                Vec2::ZERO,
                Vec3::ONE,
            )
        });
        self.quad(corners);
    }

    /// The water's surface, in enough squares to ripple.
    fn surface(&mut self, half: Vec3) {
        const ACROSS: u32 = 16;
        const DEEP: u32 = 5;
        let first = self.positions.len() as u32;
        for row in 0..=DEEP {
            for column in 0..=ACROSS {
                let share = Vec2::new(column as f32 / ACROSS as f32, row as f32 / DEEP as f32);
                let at = share * 2.0 - 1.0;
                self.point(
                    Vec3::new(at.x * half.x, half.y, at.y * half.z),
                    Vec3::Y,
                    Vec2::new(SURFACE, 0.0),
                    at,
                    Vec3::ONE,
                );
            }
        }
        for row in 0..DEEP {
            for column in 0..ACROSS {
                let a = first + row * (ACROSS + 1) + column;
                self.quad([a, a + 1, a + ACROSS + 2, a + ACROSS + 1]);
            }
        }
    }

    /// A fish about its own middle, its nose toward +X.
    fn fish(&mut self, kind: Kind, seed: f32) {
        const ROUND: usize = 8;
        let (long, tall, wide, tail, fin) = kind.shape();
        let tag = Vec2::new(FISH, seed);
        let x = |along: f32| (0.5 - along) * long;
        // How full the body is from nose to tail.
        let body = [
            (0.0, 0.10),
            (0.08, 0.48),
            (0.2, 0.84),
            (0.36, 1.0),
            (0.54, 0.88),
            (0.7, 0.58),
            (0.82, 0.28),
            (0.88, 0.24),
        ];
        let first = self.positions.len() as u32;
        for (along, full) in body {
            for step in 0..ROUND {
                let (sin, cos) = (step as f32 / ROUND as f32 * std::f32::consts::TAU).sin_cos();
                let out = Vec3::new(0.0, sin * tall * full, cos * wide * full) * long * 0.5;
                let lean = Vec3::new((0.36 - along) * 0.6, sin / tall, cos / wide).normalize();
                self.point(
                    Vec3::X * x(along) + out,
                    lean,
                    tag,
                    Vec2::X * along,
                    kind.paint(along, sin),
                );
            }
        }
        for ring in 0..body.len() as u32 - 1 {
            for step in 0..ROUND as u32 {
                let next = (step + 1) % ROUND as u32;
                let (low, high) = (
                    first + ring * ROUND as u32,
                    first + (ring + 1) * ROUND as u32,
                );
                self.quad([low + step, low + next, high + next, high + step]);
            }
        }
        // Flat fins: the tail in two lobes, the back, the belly, and one at each side.
        let mut flat = |points: &[(f32, f32, f32)]| {
            let first = self.positions.len() as u32;
            for &(along, y, z) in points {
                let normal = Vec3::new(0.0, 0.5, 0.8);
                let paint = kind.paint(along.min(0.99), if y > 0.0 { 0.6 } else { -0.6 });
                self.point(
                    Vec3::new(x(along), y * long, z * long),
                    normal,
                    tag,
                    Vec2::X * along,
                    paint * 0.86,
                );
            }
            for next in 1..points.len() as u32 - 1 {
                self.indices.extend([first, first + next, first + next + 1]);
            }
        };
        let half = tall * 0.5;
        for up in [1.0, -1.0] {
            flat(&[
                (0.86, 0.0, 0.0),
                (0.9 + tail * 0.6, up * half * 0.75, 0.0),
                (0.9 + tail, up * half * 0.95, 0.0),
                (0.9 + tail * 0.62, up * 0.02, 0.0),
            ]);
        }
        flat(&[
            (0.24, half * 0.82, 0.0),
            (0.42 + fin * 0.5, half + fin, 0.0),
            (0.66 + fin * 0.4, half * 0.7 + fin * 0.6, 0.0),
            (0.7, half * 0.5, 0.0),
        ]);
        flat(&[
            (0.42, -half * 0.9, 0.0),
            (0.62 + fin * 0.4, -half - fin * 0.8, 0.0),
            (0.7, -half * 0.5, 0.0),
        ]);
        for side in [1.0, -1.0] {
            let z = side * wide * 0.48;
            flat(&[
                (0.34, -half * 0.1, z),
                (0.54, half * 0.15, z + side * 0.10),
                (0.52, -half * 0.45, z + side * 0.08),
            ]);
        }
        for side in [1.0, -1.0] {
            // An eye.
            let at = Vec3::new(x(0.15), half * 0.2 * long, side * wide * 0.36 * long);
            let first = self.positions.len() as u32;
            for step in 0..6 {
                let (sin, cos) = (step as f32 / 6.0 * std::f32::consts::TAU).sin_cos();
                self.point(
                    at + Vec3::new(cos * 0.034, sin * 0.034, side * 0.012) * long,
                    Vec3::Y,
                    tag,
                    Vec2::X * 0.15,
                    Vec3::splat(0.01),
                );
            }
            for next in 1..5 {
                self.indices.extend([first, first + next, first + next + 1]);
            }
        }
    }

    /// A ribbon of weed standing at `foot`, widest in its middle.
    fn weed(&mut self, foot: Vec3, tall: f32, seed: f32) {
        const JOINTS: u32 = 7;
        let turn = Vec2::from_angle(seed * 19.0);
        let (dark, light) = if seed < 0.55 {
            (Vec3::new(0.03, 0.20, 0.07), Vec3::new(0.26, 0.62, 0.16))
        } else if seed < 0.85 {
            (Vec3::new(0.08, 0.24, 0.05), Vec3::new(0.60, 0.72, 0.18))
        } else {
            (Vec3::new(0.26, 0.05, 0.06), Vec3::new(0.80, 0.24, 0.20))
        };
        let first = self.positions.len() as u32;
        for joint in 0..=JOINTS {
            let up = joint as f32 / JOINTS as f32;
            let half = 0.014 * (up * 2.6 + 0.35).sin().max(0.08);
            for side in [-1.0, 1.0] {
                let out = Vec3::new(turn.x, 0.0, turn.y) * side * half;
                self.point(
                    foot + Vec3::Y * tall * up + out,
                    Vec3::new(-turn.y, 0.4, turn.x),
                    Vec2::new(WEED, seed),
                    Vec2::X * up,
                    dark.lerp(light, up),
                );
            }
        }
        for joint in 0..JOINTS {
            let a = first + joint * 2;
            self.quad([a, a + 1, a + 3, a + 2]);
        }
    }

    fn bubble(&mut self, column: Vec2, size: f32, seed: f32) {
        let first = self.positions.len() as u32;
        for out in [
            Vec3::X,
            Vec3::Z,
            Vec3::NEG_X,
            Vec3::NEG_Z,
            Vec3::Y,
            Vec3::NEG_Y,
        ] {
            self.point(
                out * size,
                out,
                Vec2::new(BUBBLE, seed),
                column,
                Vec3::new(0.75, 0.97, 1.0),
            );
        }
        for step in 0..4 {
            let next = (step + 1) % 4;
            self.indices.extend([first + step, first + next, first + 4]);
            self.indices.extend([first + next, first + step, first + 5]);
        }
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.kinds)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.ways)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// An even scatter from 0 to 1.
fn scatter(n: usize, step: f32) -> f32 {
    ((n as f32 + 0.5) * step).fract()
}

impl Waters {
    /// The four upright sides: middle, half across and the way out.
    fn sides(&self) -> [(Vec3, Vec3, Vec3); 4] {
        let Vec3 { x, z, .. } = self.half;
        [
            (Vec3::Z * z, Vec3::X * x, Vec3::Z),
            (Vec3::NEG_Z * z, Vec3::X * x, Vec3::NEG_Z),
            (Vec3::X * x, Vec3::Z * z, Vec3::X),
            (Vec3::NEG_X * x, Vec3::Z * z, Vec3::NEG_X),
        ]
    }

    fn inside(&self) -> Mesh {
        let mut shape = Shape::default();
        let half = self.half;
        for (at, across, out) in self.sides() {
            shape.pane(WALL, at, across, Vec3::Y * half.y, -out);
        }
        shape.pane(
            SAND,
            Vec3::NEG_Y * (half.y - 0.004),
            Vec3::X * half.x,
            Vec3::Z * half.z,
            Vec3::Y,
        );
        for (n, &kind) in self.fish.iter().enumerate() {
            shape.fish(kind, scatter(n, 0.618_034));
        }
        for n in 0..self.weeds {
            // In thickets at the ends, sparse in the middle, and never against the front.
            let across = scatter(n, 0.618_034) * 2.0 - 1.0;
            let across = across.signum() * across.abs().powf(0.6) * 0.9;
            let foot = Vec3::new(
                across * half.x,
                -half.y,
                (scatter(n, 0.754_878) - 0.75) * half.z,
            );
            let tall = half.y * (0.55 + 1.0 * scatter(n, 0.569_84) * across.abs());
            shape.weed(foot, tall, scatter(n, 0.324_7));
        }
        for n in 0..16 {
            let column = Vec2::new(if n % 3 == 0 { -0.72 } else { 0.7 } * half.x, -0.3 * half.z);
            shape.bubble(
                column,
                0.005 + 0.005 * scatter(n, 0.41),
                scatter(n, 0.618_034),
            );
        }
        shape.mesh()
    }

    fn water(&self) -> Mesh {
        let mut shape = Shape::default();
        for (at, across, out) in self.sides() {
            shape.pane(WATER, at, across, Vec3::Y * self.half.y, out);
        }
        shape.surface(self.half);
        shape.mesh()
    }
}

type Parts = [(Handle<Mesh>, Handle<Tank>); 2];

/// Fills each tank as it is set down.
pub(crate) fn stock(
    mut commands: Commands,
    fresh: Query<(Entity, &Furnishing), Added<Furnishing>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Tank>>,
    mut made: Local<[Option<Parts>; TANKS.len()]>,
) {
    for (entity, piece) in &fresh {
        let Some(index) = TANKS.iter().position(|tank| tank.key == piece.key()) else {
            continue;
        };
        let tank = &TANKS[index];
        let parts = made[index].get_or_insert_with(|| {
            let size = tank.half.extend(f32::from(super::calm()));
            [(tank.inside(), false), (tank.water(), true)]
                .map(|(mesh, clear)| (meshes.add(mesh), materials.add(Tank { size, clear })))
        });
        for (mesh, material) in parts.clone() {
            commands.spawn((
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform::from_translation(tank.middle),
                NotShadowCaster,
                ChildOf(entity),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::farm::home::Item;

    #[test]
    fn every_tank_is_in_the_catalogue_and_holds_water() {
        for tank in &TANKS {
            assert!(Item::named(tank.key).is_some(), "{}", tank.key);
            // The sand is level with the foot of the water, inside the model.
            assert!(tank.middle.y - tank.half.y > 0.6);
            for mesh in [tank.inside(), tank.water()] {
                let count = mesh.count_vertices();
                assert!(mesh.indices().unwrap().iter().all(|index| index < count));
            }
        }
    }

    #[test]
    fn no_fish_is_too_long_to_turn_in_its_tank() {
        for tank in &TANKS {
            for fish in tank.fish {
                assert!(fish.shape().0 < tank.half.z, "{}", tank.key);
            }
        }
    }
}
