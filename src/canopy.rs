//! Shared broadleaf geometry in model metres. Only the solid crown casts shadows.
use std::{collections::HashMap, f32::consts::TAU, path::Path};

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

#[derive(Component, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Tree {
    Oak,
    Apple,
    Pear,
}

impl Tree {
    pub(crate) fn model(path: &Path) -> Option<Self> {
        match path.file_name()?.to_str()? {
            "oak-tree.glb" => Some(Self::Oak),
            "apple-tree.glb" => Some(Self::Apple),
            "pear-tree.glb" => Some(Self::Pear),
            _ => None,
        }
    }

    fn build(self) -> [Geometry; 3] {
        let (width, height, depth) = match self {
            Self::Oak => (2.0, 3.55, 1.86),
            Self::Apple => (1.21, 2.93, 0.91),
            Self::Pear => (0.97, 3.30, 0.79),
        };
        let scale = Vec3::new(width, height, depth);
        let mut wood = Geometry::default();
        let mut lower = Geometry::default();
        let mut upper = Geometry::default();
        let fork = scale * Vec3::new(0.045, 0.36, -0.04);
        let radius = width * 0.095;
        wood.branch(Vec3::NEG_Y * 0.045, fork, radius * 1.35, radius * 0.85);
        wood.branch(
            fork,
            scale * Vec3::new(-0.08, 0.83, 0.04),
            radius * 0.83,
            radius * 0.25,
        );

        // Stagger the shoulders around the central leader. Keep the front clear of fruit.
        for (i, (x, y, z, size)) in [
            (0.02, 0.57, 0.54, 0.35),
            (-0.53, 0.54, -0.22, 0.40),
            (0.56, 0.56, -0.18, 0.41),
            (0.10, 0.62, -0.54, 0.44),
            (-0.39, 0.63, 0.39, 0.47),
            (0.36, 0.66, 0.32, 0.48),
            (-0.49, 0.73, -0.05, 0.44),
            (0.35, 0.78, -0.17, 0.47),
            (-0.03, 0.78, 0.43, 0.39),
            (-0.11, 0.86, -0.04, 0.45),
        ]
        .into_iter()
        .enumerate()
        {
            if i == 0 && self == Self::Oak {
                continue;
            }
            let taper = if self == Self::Pear {
                1.4 - y * 0.8
            } else {
                1.0
            };
            let center = scale * Vec3::new(x * taper, y, z);
            let extent = scale * Vec3::new(taper, 0.32, 1.0) * size;
            wood.branch(
                fork.lerp(scale * Vec3::new(-0.08, 0.83, 0.04), (y - 0.5) * 1.3),
                center,
                radius * 0.55,
                radius * 0.16,
            );
            let phase = i as f32 * 2.4 + width;
            let tint = Vec3::new(0.85 + phase.sin() * 0.16, 1.0, 1.0) * (y * 1.3);
            wood.crown(center, extent, tint, phase);
            let leaves = if y < 0.7 { &mut lower } else { &mut upper };
            leaves.sprays(center, extent, tint, phase);
        }
        [wood, lower, upper]
    }
}

#[derive(Default)]
struct Geometry {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Geometry {
    fn vertex(&mut self, p: Vec3, n: Vec3, color: Vec3) {
        self.positions.push(p.to_array());
        self.normals.push(n.to_array());
        self.colors.push(color.extend(1.0).to_array());
    }

    fn ring(&mut self, count: u32) {
        let start = self.positions.len() as u32 - count * 2;
        for i in 0..count {
            let a = start + i;
            let b = start + (i + 1) % count;
            self.indices
                .extend([a, a + count, b, b, a + count, b + count]);
        }
    }

    fn branch(&mut self, a: Vec3, b: Vec3, base: f32, tip: f32) {
        let axis = (b - a).normalize();
        let side = axis.cross(Vec3::Z).normalize();
        for (p, r) in [(a, base), (b, tip)] {
            for i in 0..7 {
                let (s, c) = (TAU * i as f32 / 7.0).sin_cos();
                let n = side * c + side.cross(axis) * s;
                self.vertex(
                    p + r * n,
                    n,
                    Vec3::new(0.17, 0.084, 0.041) * (1.0 + s * 0.24),
                );
            }
        }
        self.ring(7);
    }

    fn green(n: Vec3) -> Vec3 {
        Vec3::new(0.019, 0.085, 0.033)
            .lerp(Vec3::new(0.21, 0.51, 0.06), (0.46 + 0.54 * n.y).powi(2))
    }

    fn crown(&mut self, center: Vec3, extent: Vec3, tint: Vec3, phase: f32) {
        for row in 0..=7 {
            let (y, r) = ((row as f32 / 7.0 - 0.5) * TAU * 0.5).sin_cos();
            for j in 0..12 {
                let (s, c) = (phase + TAU * j as f32 / 12.0).sin_cos();
                let n = Vec3::new(c * r, y, s * r);
                let p = center + extent * n * (0.91 + 0.045 * (s * 5.0 + y * 4.0).sin());
                self.vertex(p, n, Self::green(n) * tint * 0.72);
            }
            if row > 0 {
                self.ring(12);
            }
        }
    }

    fn sprays(&mut self, center: Vec3, extent: Vec3, tint: Vec3, phase: f32) {
        // Equal-area spiral. Each pair shares a root and the crown's rounded lighting.
        for j in 0..260 {
            let t = j as f32 * 2.399963 + phase;
            let (s, c) = t.sin_cos();
            let y = (j as f32 + 0.5) / 130.0 - 1.0;
            let r = (1.0 - y * y).sqrt();
            let n = Vec3::new(c * r, y, s * r);
            let side = Vec3::new(-s, 0.0, c);
            let up = side.cross(n);
            let (spin, turn) = (t * 3.71).sin_cos();
            let across = side * spin + up * turn;
            let along = across.cross(n);
            let variation = (t * 1.37).sin();
            let root = n * (0.885 + variation * 0.065);
            let width = 0.072 + 0.019 * turn;
            for sign in [-1.0, 1.0] {
                let mid = root
                    + n * (0.077 + 0.025 * spin)
                    + along * (0.078 + 0.028 * variation)
                    + across * sign * width;
                let color = Self::green(n) * tint * (1.03 + spin * 0.24 + sign * 0.09);
                let a = self.positions.len() as u32;
                for offset in [
                    root,
                    mid - across * width,
                    mid * 2.0 - root - Vec3::Y * 0.045,
                    mid + across * width,
                ] {
                    self.vertex(center + extent * offset, n, color);
                }
                self.indices.extend([a, a + 1, a + 2, a, a + 2, a + 3]);
            }
        }
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

#[derive(Component)]
pub(crate) struct Tips(pub(crate) f32);

#[derive(Default)]
pub(crate) struct Grove {
    shapes: HashMap<Tree, [Handle<Mesh>; 3]>,
    paint: Option<Handle<StandardMaterial>>,
    foliage: Option<Handle<StandardMaterial>>,
}

pub(crate) fn grow(
    added: On<Add<Tree>>,
    trees: Query<&Tree>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut grove: Local<Grove>,
) {
    let Ok(&tree) = trees.get(added.entity) else {
        return;
    };
    let paint = grove
        .paint
        .get_or_insert_with(|| {
            materials.add(StandardMaterial {
                cull_mode: None,
                perceptual_roughness: 0.94,
                ..default()
            })
        })
        .clone();
    let foliage = grove
        .foliage
        .get_or_insert_with(|| {
            materials.add(StandardMaterial {
                cull_mode: None,
                perceptual_roughness: 0.94,
                ..default()
            })
        })
        .clone();
    let [core, lower, upper] = grove
        .shapes
        .entry(tree)
        .or_insert_with(|| tree.build().map(|g| meshes.add(g.mesh())));
    commands.entity(added.entity).with_children(|parent| {
        parent.spawn((Mesh3d(core.clone()), MeshMaterial3d(paint.clone())));
        for (mesh, delay) in [(lower, 0.14), (upper, 0.0)] {
            parent.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(foliage.clone()),
                Tips(delay),
                NotShadowCaster,
            ));
        }
    });
}

/// What the season does to the colour of leaves.
pub(crate) fn tint() -> Color {
    if crate::weather::autumn() {
        Color::srgb(1.0, 0.48, 0.12)
    } else {
        Color::WHITE
    }
}

/// Tint only foliage, retaining the layered geometry and its wind response.
#[allow(clippy::type_complexity)]
pub(crate) fn season(
    leaves: Query<
        (
            Option<&MeshMaterial3d<StandardMaterial>>,
            Option<&MeshMaterial3d<crate::grain::Painted>>,
        ),
        With<Tips>,
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut painted: ResMut<Assets<crate::grain::Painted>>,
) {
    let tint = tint();
    // Painting replaces the standard handle. Keep both stages in sync so a
    // season change also reaches trees that have already been painted.
    for (plain, grain) in &leaves {
        if let Some(handle) = plain
            && materials
                .get(&handle.0)
                .is_some_and(|material| material.base_color != tint)
            && let Some(mut material) = materials.get_mut(&handle.0)
        {
            material.base_color = tint;
        }
        if let Some(handle) = grain
            && painted
                .get(&handle.0)
                .is_some_and(|material| material.base.base_color != tint)
            && let Some(mut material) = painted.get_mut(&handle.0)
        {
            material.base.base_color = tint;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broadleaves_keep_their_scale_and_share_geometry() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_observer(grow);
        for (tree, height) in [(Tree::Oak, 3.55), (Tree::Apple, 2.93), (Tree::Pear, 3.3)] {
            let [core, lower, upper] = tree.build();
            assert!(core.positions.len() + lower.positions.len() + upper.positions.len() < 31872);
            let top = upper.positions.iter().map(|p| p[1]).fold(0.0, f32::max);
            assert!((top - height).abs() < 0.10);
            for shape in [core, lower, upper] {
                assert!(!shape.positions.is_empty());
                assert!(shape.normals.iter().all(|n| Vec3::from(*n).is_normalized()));
                assert!(
                    shape
                        .indices
                        .iter()
                        .all(|&i| (i as usize) < shape.positions.len())
                );
            }
            for _ in 0..2 {
                app.world_mut().spawn(tree);
            }
        }
        assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 9);
        assert_eq!(app.world().resource::<Assets<StandardMaterial>>().len(), 2);
        let mut bark = std::collections::HashSet::new();
        let mut foliage = std::collections::HashSet::new();
        let mut paints = app
            .world_mut()
            .query::<(&MeshMaterial3d<StandardMaterial>, Option<&Tips>)>();
        for (paint, tips) in paints.iter(app.world()) {
            if tips.is_some() {
                foliage.insert(paint.0.id());
            } else {
                bark.insert(paint.0.id());
            }
        }
        assert_eq!(bark.len(), 1);
        assert_eq!(foliage.len(), 1);
        assert!(bark.is_disjoint(&foliage));
        assert_eq!(
            app.world_mut()
                .query::<(&Tips, &NotShadowCaster)>()
                .iter(app.world())
                .count(),
            12
        );
    }
}
