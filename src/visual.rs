use bevy::{
    asset::{AssetPath, RenderAssetUsages},
    mesh::{PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};

use crate::still::{Place, Still};

#[derive(Clone, Copy)]
pub(crate) enum Shape {
    Round,
    Bevel,
    Cylinder,
    Shade,
    Shield,
    Ring,
}

/// Something to sit on, facing its own +Z. A bench model is one as soon as it is spawned;
/// a bench built from loose parts spawns this itself.
#[derive(Component, Clone, Copy)]
#[require(Transform, Visibility)]
pub(crate) struct Seat {
    /// The top of the seat.
    pub(crate) height: f32,
    /// How far along it, either side of the middle, someone can sit.
    pub(crate) half: f32,
    /// For a bed, which is lain on: how far it reaches to the head and to the foot.
    pub(crate) bed: Option<f32>,
}

/// The models to sit on: how the file ends, then the seat's height and half width.
const BENCH_MODELS: [(&str, f32, f32); 39] = [
    ("camp/bench.glb", 0.36, 0.5),
    ("yard/park-bench.glb", 0.48, 0.42),
    ("upgrades/decor-accents-05.glb", 0.52, 0.45),
    ("yard/swing-bench.glb", 0.63, 0.5),
    ("yard/holiday-bench.glb", 0.49, 0.42),
    ("yard/sled-bench.glb", 0.39, 0.3),
    ("yard/cosy-chair.glb", 0.49, 0.05),
    ("yard/holiday-swing.glb", 0.63, 0.45),
    ("home/bench.glb", 0.56, 0.5),
    ("home/sofa.glb", 0.52, 0.35),
    ("home/chair.glb", 0.45, 0.03),
    ("home/stool.glb", 0.48, 0.03),
    ("home/armchair.glb", 0.53, 0.03),
    ("home/rose-seat.glb", 0.55, 0.35),
    ("home/bean-bag.glb", 0.5, 0.03),
    ("home/papasan.glb", 0.52, 0.03),
    ("home/daybed.glb", 0.54, 0.5),
    ("home/leather-couch.glb", 0.53, 0.4),
    ("home/leather-armchair.glb", 0.53, 0.03),
    ("home/ottoman.glb", 0.41, 0.03),
    ("home/corduroy-sofa.glb", 0.52, 0.85),
    ("home/velvet-loveseat.glb", 0.52, 0.35),
    ("home/rocking-chair.glb", 0.52, 0.03),
    ("home/peacock-chair.glb", 0.49, 0.03),
    ("home/egg-chair.glb", 0.69, 0.03),
    ("home/floor-cushions.glb", 0.32, 0.1),
    ("home/leather-pouf.glb", 0.37, 0.03),
    ("home/wool-sofa.glb", 0.39, 0.35),
    ("home/fleece-chair.glb", 0.37, 0.03),
    ("home/wishbone-chair.glb", 0.45, 0.03),
    ("home/dinette-chair.glb", 0.54, 0.03),
    ("home/diner-stool.glb", 0.78, 0.03),
    ("home/oak-chair.glb", 0.46, 0.03),
    ("home/maple-chair.glb", 0.46, 0.03),
    ("home/walnut-chair.glb", 0.5, 0.03),
    ("home/cherry-chair.glb", 0.5, 0.03),
    ("home/mahogany-chair.glb", 0.52, 0.03),
    ("home/pine-bench.glb", 0.46, 0.5),
    ("home/locker-bench.glb", 0.47, 0.5),
];

/// The beds, in the same way.
const BED_MODELS: [(&str, f32, f32); 9] = [
    ("home/bed.glb", 0.5, 0.4),
    ("home/lodge-bed.glb", 0.52, 0.4),
    ("home/single-bed.glb", 0.55, 0.0),
    ("home/arched-bed.glb", 0.57, 0.0),
    ("home/canopy-bed.glb", 0.55, 0.0),
    ("home/platform-bed.glb", 0.45, 0.0),
    ("home/brass-bed.glb", 0.55, 0.0),
    ("home/rattan-bed.glb", 0.54, 0.0),
    ("home/birch-bed.glb", 0.53, 0.0),
];

/// How far a bed reaches from its middle to the head and to the foot.
const BED_REACH: f32 = 0.85;

/// How near a bench, anywhere along it, sitting down means on it.
const REACH: f32 = 1.3;

impl Seat {
    pub(crate) fn of_model(path: &str) -> Option<Self> {
        let of = |models: &[(&str, f32, f32)], bed| {
            models
                .iter()
                .find(|(end, ..)| path.ends_with(end))
                .map(|&(_, height, half)| Self { height, half, bed })
        };
        of(&BENCH_MODELS, None).or_else(|| of(&BED_MODELS, Some(BED_REACH)))
    }
}

/// A place on a seat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rest {
    pub(crate) at: Vec2,
    /// Which way to face; the way the feet point on a bed.
    pub(crate) yaw: f32,
    pub(crate) height: f32,
    /// Whether it is lain on.
    pub(crate) bed: bool,
}

/// The nearest seat within reach of `from`.
pub(crate) fn seat_near<'a>(
    seats: impl Iterator<Item = (Transform, &'a Seat)>,
    from: Vec2,
) -> Option<Rest> {
    seats
        .filter_map(|(place, seat)| {
            let flat = |v: Vec3| Vec2::new(v.x, v.z);
            let (centre, front) = (flat(place.translation), flat(place.rotation * Vec3::Z));
            let side = flat(place.rotation * Vec3::X);
            let half = seat.half * place.scale.x;
            let at = centre + side * (from - centre).dot(side).clamp(-half, half);
            let long = seat.bed.unwrap_or(0.0) * place.scale.z;
            let far = from.distance(at + front * (from - centre).dot(front).clamp(-long, long));
            (far < REACH).then(|| {
                let rest = Rest {
                    at: at + front * if seat.bed.is_some() { 0.0 } else { 0.06 },
                    yaw: front.x.atan2(front.y),
                    height: seat.height * place.scale.y,
                    bed: seat.bed.is_some(),
                };
                (far, rest)
            })
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, rest)| rest)
}

/// How much taller than modelled the ready-made houses stand, to suit the farmer beside them.
pub(crate) const TALL: f32 = 1.25;

/// A house stretched upward, along with the signs and chimneys it carries.
#[derive(Component)]
pub(crate) struct Tall;

/// Whether the model at `path` is a house or shop. The vans and the fountain are neither.
pub(crate) fn is_house(path: &str) -> bool {
    let name = path.trim_end_matches("#Scene0").trim_end_matches(".glb");
    match name.strip_prefix("farm/").unwrap_or(name) {
        "farmhouse" | "world/greenhouse" => true,
        "town/fountain" | "upgrades/shop-bus" | "upgrades/shop-camper" | "upgrades/shop-diner" => {
            false
        }
        name => name.starts_with("town/") || name.starts_with("upgrades/shop-"),
    }
}

/// Stretches each house whenever it is set down or moved, which puts its scale back even.
pub(crate) fn heighten(mut houses: Query<&mut Transform, (With<Tall>, Changed<Transform>)>) {
    for mut transform in &mut houses {
        if transform.scale.y == transform.scale.x {
            transform.scale.y *= TALL;
        }
    }
}

pub(crate) fn scene(
    commands: &mut Commands,
    assets: &AssetServer,
    path: impl Into<AssetPath<'static>>,
    transform: Transform,
    parent: Option<Entity>,
) -> Entity {
    let path = path.into();
    let seat = path.path().to_str().and_then(Seat::of_model);
    let house = path.path().to_str().is_some_and(is_house);
    let mut model = if let Some(tree) = crate::canopy::Tree::model(path.path()) {
        commands.spawn((tree, transform, Visibility::default()))
    } else {
        commands.spawn((WorldAssetRoot(assets.load(path)), transform))
    };
    if house {
        model.insert(Tall);
    }
    if let Some(seat) = seat {
        model.insert(seat);
    }
    if let Some(parent) = parent {
        model.insert(ChildOf(parent));
    }
    model.id()
}

/// A model that stays where it is put and is never looked for again. In low graphics it is joined
/// with its neighbours.
pub(crate) fn fixture(
    commands: &mut Commands,
    assets: &AssetServer,
    path: String,
    transform: Transform,
) {
    // Trees are grown, not loaded, and shed leaves and fruit.
    if crate::quality::low() && !path.ends_with("-tree.glb#Scene0") {
        commands.spawn((Still::model(path), transform));
    } else {
        scene(commands, assets, path, transform, None);
    }
}

fn rounded_box() -> Mesh {
    let mut mesh = Sphere::new(0.5).mesh().uv(16, 12);
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        unreachable!("Bevy sphere positions use float triples");
    };
    let mut rounded = Vec::with_capacity(positions.len());
    let mut normals = Vec::with_capacity(positions.len());
    for &position in positions {
        let unit = Vec3::from(position) * 2.0;
        let power = |exponent: f32| unit.map(|value| value.signum() * value.abs().powf(exponent));
        rounded.push((power(0.44) * 0.5).to_array());
        normals.push(power(1.56).normalize().to_array());
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, rounded);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh
}

fn prism(outline: &[(f32, f32)]) -> Mesh {
    let ring = |index: usize, z: f32| {
        let (x, y) = outline[index];
        [x, y, z]
    };
    let mut vertices = Vec::new();
    for index in 1..outline.len() - 1 {
        vertices.extend([ring(0, 0.5), ring(index, 0.5), ring(index + 1, 0.5)]);
        vertices.extend([ring(0, -0.5), ring(index + 1, -0.5), ring(index, -0.5)]);
    }
    for index in 0..outline.len() {
        let next = (index + 1) % outline.len();
        let a = ring(index, 0.5);
        let b = ring(next, 0.5);
        let c = ring(index, -0.5);
        let d = ring(next, -0.5);
        vertices.extend([a, c, b, b, c, d]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vertices);
    mesh.compute_flat_normals();
    mesh
}

type Triple = (f32, f32, f32);

#[derive(Clone, Copy)]
pub(crate) struct Piece {
    shape: Shape,
    center: Triple,
    size: Triple,
    color: Color,
    roll: f32,
    yaw: f32,
}

impl Piece {
    pub(crate) const fn new(shape: Shape, center: Triple, size: Triple, color: Color) -> Self {
        Self {
            shape,
            center,
            size,
            color,
            roll: 0.0,
            yaw: 0.0,
        }
    }

    pub(crate) const fn turned(mut self, yaw: f32) -> Self {
        self.yaw = yaw;
        self
    }

    pub(crate) const fn rolled(mut self, roll: f32) -> Self {
        self.roll = roll;
        self
    }
}

pub(crate) struct Visuals<'a> {
    meshes: &'a mut Assets<Mesh>,
    materials: &'a mut Assets<StandardMaterial>,
    assets: VisualAssets,
}

/// Reuse immutable prop geometry and colours across separate placement batches.
#[derive(Default)]
pub(crate) struct VisualAssets {
    shapes: [Option<Handle<Mesh>>; Shape::Ring as usize + 1],
    palette: Vec<(Color, Handle<StandardMaterial>)>,
}

impl<'a> Visuals<'a> {
    pub(crate) fn new(
        meshes: &'a mut Assets<Mesh>,
        materials: &'a mut Assets<StandardMaterial>,
    ) -> Self {
        Self {
            meshes,
            materials,
            assets: VisualAssets::default(),
        }
    }

    /// A material of the caller's own, outside the shared palette.
    pub(crate) fn material(&mut self, material: StandardMaterial) -> Handle<StandardMaterial> {
        self.materials.add(material)
    }

    /// Adds a piece that never moves apart from `parent`, nor is looked for by itself.
    pub(crate) fn fix(&mut self, commands: &mut Commands, parent: Entity, piece: Piece) {
        self.assets
            .fix(commands, self.meshes, self.materials, parent, piece);
    }

    pub(crate) fn spawn(
        &mut self,
        commands: &mut Commands,
        parent: Option<Entity>,
        piece: Piece,
    ) -> Entity {
        self.assets
            .spawn(commands, self.meshes, self.materials, parent, piece)
    }
}

impl VisualAssets {
    /// Adds a piece that never moves apart from `parent`, nor is looked for by itself.
    pub(crate) fn fix(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        parent: Entity,
        piece: Piece,
    ) {
        if crate::quality::low() {
            let (mesh, material, at) = self.make(meshes, materials, piece);
            commands.spawn((Still::piece(mesh, material).on(Place::On(parent)), at));
        } else {
            self.spawn(commands, meshes, materials, Some(parent), piece);
        }
    }

    pub(crate) fn spawn(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        parent: Option<Entity>,
        piece: Piece,
    ) -> Entity {
        let (mesh, material, at) = self.make(meshes, materials, piece);
        // A piece of its own is never moved. In low graphics it is joined with its neighbours.
        if parent.is_none() && crate::quality::low() {
            return commands.spawn((Still::piece(mesh, material), at)).id();
        }
        let mut entity = commands.spawn((Mesh3d(mesh), MeshMaterial3d(material), at));
        if let Some(parent) = parent {
            entity.insert(ChildOf(parent));
        }
        entity.id()
    }

    fn make(
        &mut self,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        piece: Piece,
    ) -> (Handle<Mesh>, Handle<StandardMaterial>, Transform) {
        let mesh = self.shapes[piece.shape as usize]
            .get_or_insert_with(|| {
                let mesh = match piece.shape {
                    Shape::Round => Sphere::new(0.5).mesh().uv(14, 10),
                    Shape::Bevel => rounded_box(),
                    Shape::Cylinder => Cylinder::new(0.5, 1.0).mesh().resolution(16).build(),
                    Shape::Shade => ConicalFrustum {
                        radius_top: 0.14,
                        radius_bottom: 0.5,
                        height: 1.0,
                    }
                    .mesh()
                    .resolution(8)
                    .build(),
                    Shape::Shield => prism(&[
                        (0., -0.5),
                        (0.36, -0.27),
                        (0.5, 0.04),
                        (0.5, 0.37),
                        (0.31, 0.5),
                        (-0.31, 0.5),
                        (-0.5, 0.37),
                        (-0.5, 0.04),
                        (-0.36, -0.27),
                    ]),
                    Shape::Ring => Torus::new(0.40, 0.5)
                        .mesh()
                        .build()
                        .rotated_by(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                };
                meshes.add(mesh)
            })
            .clone();
        let material = if let Some((_, material)) =
            self.palette.iter().find(|(color, _)| *color == piece.color)
        {
            material.clone()
        } else {
            let material = materials.add(StandardMaterial {
                base_color: piece.color,
                perceptual_roughness: 0.72,
                ..default()
            });
            self.palette.push((piece.color, material.clone()));
            material
        };
        let at = Transform::from_translation(piece.center.into())
            .with_rotation(Quat::from_rotation_y(piece.yaw) * Quat::from_rotation_z(piece.roll))
            .with_scale(piece.size.into());
        (mesh, material, at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bench_model_is_a_seat_however_it_is_turned() {
        for (end, ..) in BENCH_MODELS {
            let seat = Seat::of_model(&format!("farm/{end}")).unwrap();
            let place = Transform::from_xyz(5.0, 0.0, 5.0)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
            let from = Vec2::new(5.8, 5.0);
            let rest = seat_near([(place, &seat)].into_iter(), from).unwrap();
            assert!(
                (rest.at - Vec2::new(5.06, 5.0)).length() < 0.001,
                "{rest:?}"
            );
            assert!((rest.yaw - std::f32::consts::FRAC_PI_2).abs() < 0.001 && rest.height > 0.3);
            assert!(!rest.bed);
            assert!(seat_near([(place, &seat)].into_iter(), Vec2::new(8.0, 5.0)).is_none());
        }
        assert!(Seat::of_model("farm/yard/lamp-post.glb").is_none());
    }

    #[test]
    fn a_bed_is_lain_on_from_its_foot_or_its_side() {
        for (end, _, half) in BED_MODELS {
            let bed = Seat::of_model(&format!("farm/{end}")).unwrap();
            for from in [Vec2::new(0.0, 1.5), Vec2::new(half + 1.1, 0.5)] {
                let rest = seat_near([(Transform::IDENTITY, &bed)].into_iter(), from).unwrap();
                assert!(rest.bed && rest.at.y.abs() < 0.001, "{end}: {rest:?}");
            }
        }
    }
}
