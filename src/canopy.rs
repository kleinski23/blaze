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
    /// Full only: Low keeps the modelled one.
    Pine,
}

/// How many different crowns each kind has in Full.
const CUTS: usize = 3;
/// A pine is a deeper, cooler green than the broadleaves.
const FIR: Vec3 = Vec3::new(0.60, 0.76, 1.25);

impl Tree {
    pub(crate) fn model(path: &Path) -> Option<Self> {
        match path.file_name()?.to_str()? {
            "oak-tree.glb" => Some(Self::Oak),
            "apple-tree.glb" => Some(Self::Apple),
            "pear-tree.glb" => Some(Self::Pear),
            "pine-tree.glb" if !crate::quality::low() => Some(Self::Pine),
            _ => None,
        }
    }

    /// `cut` is one of the `CUTS` ways a crown has grown; Low has only the first.
    fn build(self, cut: usize) -> [Geometry; 3] {
        let (width, height, depth) = match self {
            Self::Oak => (2.0, 3.55, 1.86),
            Self::Apple => (1.21, 2.93, 0.91),
            Self::Pear => (0.97, 3.30, 0.79),
            Self::Pine => return Self::pine(cut),
        };
        // Broad and low, or drawn up tall and narrow. Fruit trees keep nearer their shape.
        let [spread, rise] = match (self, cut) {
            (_, 0) => [1.0, 1.0],
            (Self::Oak, 1) => [1.20, 0.86],
            (Self::Oak, _) => [0.78, 1.16],
            (_, 1) => [1.12, 0.93],
            (_, _) => [0.90, 1.09],
        };
        let scale = Vec3::new(width * spread, height * rise, depth * spread);
        let mut wood = Geometry::default();
        let mut lower = Geometry::default();
        let mut upper = Geometry::default();
        let fork = scale * Vec3::new(0.045, 0.36, -0.04);
        let radius = width * 0.095;
        // The foot of the trunk flares.
        let knee = fork * 0.36;
        wood.branch(Vec3::NEG_Y * 0.045, knee, radius * 2.3, radius * 1.15);
        wood.branch(knee, fork, radius * 1.15, radius * 0.85);
        wood.branch(
            fork,
            scale * Vec3::new(-0.08, 0.83, 0.04),
            radius * 0.83,
            radius * 0.25,
        );

        // A few big puffs that stand apart and overhang one another, so that each is a shape of its
        // own and throws its shade on the one below. The front is kept clear of fruit.
        let puffs: &[[f32; 4]] = match self {
            Self::Oak => &[
                [-0.02, 0.84, -0.04, 0.40],
                [-0.44, 0.72, 0.12, 0.42],
                [0.46, 0.70, -0.12, 0.44],
                [0.08, 0.65, 0.50, 0.42],
                [0.00, 0.67, -0.52, 0.42],
                [-0.58, 0.53, -0.20, 0.36],
                [0.58, 0.50, 0.26, 0.33],
                [-0.30, 0.50, 0.50, 0.30],
            ],
            _ => &[
                [-0.04, 0.84, -0.04, 0.48],
                [-0.46, 0.70, 0.02, 0.52],
                [0.48, 0.65, -0.10, 0.54],
                [0.02, 0.68, 0.42, 0.48],
                [-0.06, 0.60, -0.46, 0.50],
                [-0.12, 0.52, 0.40, 0.42],
            ],
        };
        // Wider than they are tall.
        let flat = if self == Self::Oak { 0.40 } else { 0.31 };
        for (i, &[x, y, z, size]) in puffs.iter().enumerate() {
            let taper = if self == Self::Pear {
                1.4 - y * 0.8
            } else {
                1.0
            };
            // The other cuts push some puffs out and draw others in, and turn the lot about.
            let grown = cut as f32 * (i as f32 * 2.7 + cut as f32 * 1.9).sin();
            let turn = if self == Self::Oak {
                cut as f32 * 2.1
            } else {
                0.0
            };
            let out = Vec2::from_angle(turn).rotate(Vec2::new(x, z)) * (1.0 + 0.09 * grown);
            let center = scale * Vec3::new(out.x * taper, y, out.y);
            let extent = scale * Vec3::new(taper, flat, 1.0) * size * (1.0 - 0.08 * grown.abs());
            // A low bough leaves the trunk under the fork and bends up into its puff, so that it
            // never lies flat across the trunk.
            let root = if y < 0.66 {
                knee.lerp(fork, 0.62 + (y - 0.5) * 2.0)
            } else {
                fork.lerp(scale * Vec3::new(-0.08, 0.83, 0.04), (y - 0.5) * 1.3)
            };
            let bend = root + (center - root) * Vec3::new(0.52, 0.36, 0.52);
            wood.branch(root, bend, radius * 0.60, radius * 0.40);
            wood.branch(bend, center, radius * 0.40, radius * 0.16);
            let phase = i as f32 * 2.4 + width;
            // Each a little yellower or bluer than the next.
            let tint = Vec3::new(1.0 + 0.12 * phase.sin(), 1.0, 1.0 - 0.10 * phase.sin());
            // Only the wood throws a shadow, so there is a smaller puff within to do it.
            wood.crown(center, extent * 0.92, tint * 0.8, phase);
            let leaves = if y < 0.66 { &mut lower } else { &mut upper };
            leaves.crown(center, extent, tint, phase);
            let count = if crate::quality::low() { 260 } else { 560 };
            leaves.puff(center, extent, scale.y, tint, phase, count);
        }
        [wood, lower, upper]
    }

    /// Tiers of plump boughs about a straight trunk, each a puff like a broadleaf's that droops
    /// outward and overhangs the tier below.
    fn pine(cut: usize) -> [Geometry; 3] {
        let [spread, top] = [[1.0, 3.5], [1.14, 3.2], [0.88, 3.8]][cut];
        let mut wood = Geometry::default();
        let mut lower = Geometry::default();
        let mut upper = Geometry::default();
        wood.branch(Vec3::NEG_Y * 0.045, Vec3::Y * top * 0.12, 0.34, 0.19);
        wood.branch(Vec3::Y * top * 0.12, Vec3::Y * top * 0.9, 0.19, 0.03);
        // How high, how far out and how many boughs.
        for (tier, (y, reach, boughs)) in [
            (0.295, 1.22, 7),
            (0.445, 1.02, 6),
            (0.585, 0.81, 6),
            (0.715, 0.60, 5),
            (0.830, 0.40, 4),
        ]
        .into_iter()
        .enumerate()
        {
            let reach = reach * spread;
            let middle = Vec3::Y * top * y;
            let heart = Vec3::new(reach * 0.62, top * 0.105, reach * 0.62);
            // Only the wood throws a shadow, so there is a smaller tier within to do it.
            wood.crown(middle, heart, FIR * 0.55, tier as f32);
            for bough in 0..boughs {
                let key = tier as f32 * 5.3 + bough as f32 * 2.9 + cut as f32 * 1.7;
                let turn = TAU * (bough as f32 + 0.5 * (tier % 2) as f32) / boughs as f32
                    + cut as f32
                    + 0.13 * key.sin();
                let long = reach * (1.0 + 0.09 * (key * 1.9).sin());
                let extent = Vec3::new(
                    long * 0.52,
                    top * (0.066 + 0.030 * reach),
                    reach * TAU * 0.40 / boughs as f32,
                );
                let center = middle + Vec3::X * long * 0.58;
                let tint = FIR * (1.0 + 0.10 * (key * 3.1).sin());
                let leaves = if tier < 2 { &mut lower } else { &mut upper };
                let start = leaves.positions.len();
                leaves.crown(center, extent, tint, key);
                leaves.needles(center, extent, top, tint, key, 160);
                leaves.taper(start, center, extent);
                let droop = Quat::from_rotation_y(turn) * Quat::from_rotation_z(-0.46);
                leaves.turn(start, middle, droop);
            }
        }
        let tip = Vec3::Y * top * 0.895;
        let extent = Vec3::new(0.24 * spread, top * 0.112, 0.24 * spread);
        wood.crown(
            tip - Vec3::Y * extent.y * 0.4,
            extent * Vec3::new(0.6, 0.5, 0.6),
            FIR * 0.55,
            0.0,
        );
        let start = upper.positions.len();
        upper.crown(tip, extent, FIR * 1.06, 0.0);
        upper.needles(tip, extent, top, FIR * 1.06, 0.0, 150);
        for p in &mut upper.positions[start..] {
            // Drawn up to a point.
            let slim = 1.0 - 0.72 * ((p[1] - tip.y) / extent.y * 0.5 + 0.5).clamp(0.0, 1.0);
            p[0] *= slim;
            p[2] *= slim;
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

    /// Fresh and yellow where it faces the sky, deep green beneath, and even in between.
    fn green(n: Vec3) -> Vec3 {
        let up = smooth(0.27 + 0.70 * n.y);
        Vec3::new(0.016, 0.074, 0.018).lerp(Vec3::new(0.082, 0.290, 0.030), up)
    }

    fn crown(&mut self, center: Vec3, extent: Vec3, tint: Vec3, phase: f32) {
        for row in 0..=7 {
            let (y, r) = ((row as f32 / 7.0 - 0.5) * TAU * 0.5).sin_cos();
            for j in 0..12 {
                let (s, c) = (phase + TAU * j as f32 / 12.0).sin_cos();
                let n = Vec3::new(c * r, y, s * r);
                let p = center + extent * n * (0.91 + 0.045 * (s * 5.0 + y * 4.0).sin());
                self.vertex(p, n, Self::green(n) * tint * 0.94);
            }
            if row > 0 {
                self.ring(12);
            }
        }
    }

    /// Draws a puff from vertex `start` on toward a soft point at its outer end, tip hanging.
    fn taper(&mut self, start: usize, center: Vec3, extent: Vec3) {
        for p in &mut self.positions[start..] {
            let t = ((p[0] - center.x) / extent.x * 0.5 + 0.5).clamp(0.0, 1.0);
            let slim = 1.12 - 0.62 * t * t;
            p[1] = center.y + (p[1] - center.y) * slim - extent.y * 0.30 * t * t;
            p[2] = center.z + (p[2] - center.z) * slim;
        }
    }

    /// Turns everything from vertex `start` on about `pivot`.
    fn turn(&mut self, start: usize, pivot: Vec3, by: Quat) {
        for p in &mut self.positions[start..] {
            *p = (pivot + by * (Vec3::from(*p) - pivot)).to_array();
        }
        for n in &mut self.normals[start..] {
            *n = (by * Vec3::from(*n)).normalize().to_array();
        }
    }

    /// The leaves of one puff. They take its light and colour, so that its face is smooth and they
    /// show one by one only along its edge.
    fn puff(&mut self, center: Vec3, extent: Vec3, top: f32, tint: Vec3, phase: f32, count: usize) {
        self.leaves(center, extent, top, tint, [phase, 0.0], count);
    }

    /// A puff whose leaves are longer, hang down and catch the light one by one.
    fn needles(
        &mut self,
        center: Vec3,
        extent: Vec3,
        top: f32,
        tint: Vec3,
        phase: f32,
        count: usize,
    ) {
        self.leaves(center, extent, top, tint, [phase, 1.0], count);
    }

    fn leaves(
        &mut self,
        center: Vec3,
        extent: Vec3,
        top: f32,
        tint: Vec3,
        [phase, hang]: [f32; 2],
        count: usize,
    ) {
        for j in 0..count {
            let t = j as f32 * 2.399963 + phase;
            let (s, c) = t.sin_cos();
            let y = 1.0 - (j as f32 + 0.5) / count as f32 * 2.0;
            let r = (1.0 - y * y).sqrt();
            let n = Vec3::new(c * r, y, s * r);
            let [spin, lift, hue] =
                [12.9898, 78.233, 37.719].map(|k: f32| ((t * k).sin() * 43.7).fract().abs());
            let side = Vec3::new(-s, 0.0, c);
            let up = side.cross(n);
            let (sin, cos) = (spin * TAU).sin_cos();
            // Half lie on the puff and half stand up from it, to be seen from the side.
            let along = (side * cos * (1.0 - 0.5 * hang)
                + up * sin * (1.0 - 0.5 * hang)
                + n * (0.15 + 0.95 * lift)
                + (Vec3::X * 0.5 + Vec3::NEG_Y * 0.9) * hang)
                .normalize();
            let across = along.cross(n).normalize_or(side);
            let long = (0.19 + 0.07 * hue) * (1.0 + 0.75 * hang);
            let wide = long * (0.36 - 0.10 * hang);
            let root = n * (0.87 + 0.05 * hue);
            // Where light turns to shade it does so leaf by leaf.
            let color = Self::green(n + Vec3::Y * (0.42 + 0.7 * hang) * (spin - 0.5))
                * tint
                * (0.90 + 0.22 * hue);
            let a = self.positions.len() as u32;
            // Round at the tip and narrow at the stalk.
            for (far, out) in [
                (0.0, 0.0),
                (0.45, -0.85),
                (0.82, -0.80),
                (1.0, 0.0),
                (0.82, 0.80),
                (0.45, 0.85),
            ] {
                let offset = root + along * long * far + across * wide * out;
                let mut p = center + extent * offset;
                p.y = p.y.min(top + 0.05);
                self.vertex(p, n, color);
            }
            for k in 1..5 {
                self.indices.extend([a, a + k, a + k + 1]);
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

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[derive(Component)]
pub(crate) struct Tips(pub(crate) f32);

#[derive(Default)]
pub(crate) struct Grove {
    shapes: HashMap<(Tree, usize), [Handle<Mesh>; 3]>,
    paint: Option<Handle<StandardMaterial>>,
    foliage: Option<Handle<StandardMaterial>>,
}

pub(crate) fn grow(
    added: On<Add<Tree>>,
    trees: Query<&Tree>,
    places: Query<(&Transform, Option<&ChildOf>)>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut grove: Local<Grove>,
) {
    let Ok(&tree) = trees.get(added.entity) else {
        return;
    };
    // By where it stands, so that a tree is the same one each time the game is opened.
    let mut at = Vec3::ZERO;
    let mut above = Some(added.entity);
    while let Some((place, parent)) = above.and_then(|entity| places.get(entity).ok()) {
        at += place.translation;
        above = parent.map(ChildOf::parent);
    }
    let cut = if crate::quality::low() || at == Vec3::ZERO {
        0
    } else {
        ((at.x * 12.9898 + at.z * 78.233).sin() * 43_758.547).to_bits() as usize / 7 % CUTS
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
        .entry((tree, cut))
        .or_insert_with(|| tree.build(cut).map(|g| meshes.add(g.mesh())));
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
        for (tree, height) in [
            (Tree::Oak, 3.55),
            (Tree::Apple, 2.93),
            (Tree::Pear, 3.3),
            (Tree::Pine, 3.5),
        ] {
            for cut in 1..CUTS {
                let [_, _, upper] = tree.build(cut);
                let top = upper.positions.iter().map(|p| p[1]).fold(0.0, f32::max);
                assert!((0.8..1.25).contains(&(top / height)), "{top} of {height}");
            }
            let [core, lower, upper] = tree.build(0);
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
        assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 12);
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
            16
        );
    }
}
