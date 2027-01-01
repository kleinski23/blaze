//! Flowers, shrubs, grasses and rocks about the yard.

use bevy::prelude::*;

use super::{
    ecotope::{self, Shade},
    ground::Ground,
    relief,
};
use crate::{farm, visual};

/// Planted by hand where the camera lingers: model, x, z, size.
const BORDERS: [(&str, f32, f32, f32); 86] = [
    // Around the farmhouse.
    ("sunflower", -6.90, -10.80, 1.15),
    ("sunflower", -7.00, -11.60, 1.0),
    ("bloom-bush", -6.80, -9.90, 0.9),
    ("lavender", -3.40, -9.40, 0.9),
    ("foxglove", -2.80, -10.00, 1.0),
    ("daisy", -2.60, -11.00, 1.0),
    ("poppy", -2.70, -12.00, 1.0),
    ("fern", -5.60, -13.00, 1.2),
    ("berry-bush", -3.60, -13.10, 1.0),
    // Framing the shop.
    ("foxglove", 4.10, -5.60, 1.0),
    ("lavender", 4.20, -6.60, 1.0),
    ("bloom-bush", 0.30, -8.30, 0.9),
    ("poppy", 0.50, -7.60, 0.9),
    ("berry-bush", 4.00, -9.40, 1.0),
    ("fern", 1.00, -9.90, 1.1),
    ("boulder", 4.30, -4.40, 0.8),
    // The edge of the green.
    ("lavender", -4.40, -5.00, 0.9),
    ("bluebell", -4.60, -6.00, 1.0),
    ("daisy", -4.30, -7.00, 0.9),
    ("buttercup", -1.60, -3.60, 0.8),
    ("poppy", -2.40, -3.30, 0.9),
    ("bloom-bush", -3.40, -3.60, 0.85),
    ("toadstools", -4.80, -4.00, 0.8),
    ("tuft", -1.00, -8.60, 1.0),
    // Along the works lane.
    ("bloom-bush", -12.40, -1.00, 1.2),
    ("lavender", -12.30, -3.60, 1.1),
    ("sunflower", -9.60, -4.40, 1.1),
    ("fern", -12.60, -9.40, 1.2),
    ("seed-grass", -12.40, -10.80, 1.3),
    ("boulder", -15.60, -8.00, 1.3),
    ("bluebell", -15.30, -5.40, 1.0),
    ("berry-bush", -8.40, -10.80, 1.1),
    ("flat-rock", -7.00, -6.60, 1.0),
    ("buttercup", -6.20, -4.80, 1.0),
    ("foxglove", -7.20, -4.40, 1.0),
    // West side, under the apple tree.
    ("fern", -4.15, 0.95, 1.1),
    ("toadstools", -3.45, -0.05, 1.0),
    ("toadstools", -4.45, 0.20, 0.75),
    ("boulder", -4.30, -0.85, 1.1),
    ("bluebell", -3.75, -1.35, 1.0),
    ("daisy", -3.35, -1.05, 0.9),
    ("lavender", -3.62, 1.72, 1.0),
    ("flat-rock", -3.90, 2.45, 1.0),
    ("buttercup", -3.38, 2.62, 1.0),
    ("berry-bush", -4.45, 2.85, 1.0),
    ("seed-grass", -3.10, 3.20, 1.1),
    // In front of the garden.
    ("daisy", -2.45, 3.30, 1.0),
    ("poppy", -1.75, 3.48, 0.9),
    ("flat-rock", -1.10, 3.40, 0.7),
    ("buttercup", -0.45, 3.36, 0.9),
    ("bluebell", 0.35, 3.45, 0.9),
    ("pebbles", 0.95, 3.15, 1.0),
    ("tuft", 1.25, 3.40, 1.1),
    ("fern", 1.55, 3.62, 1.0),
    // Down to the shore.
    ("poppy", 3.55, 2.75, 0.9),
    ("daisy", 3.90, 3.25, 1.0),
    ("boulder", 4.35, 3.45, 0.8),
    ("seed-grass", 3.95, 1.55, 1.1),
    ("pebbles", 4.55, 1.45, 1.2),
    ("flat-rock", 4.20, 0.05, 0.8),
    ("tuft", 3.85, -0.35, 1.2),
    ("buttercup", 3.55, 0.25, 0.9),
    ("lavender", 3.95, -0.95, 0.9),
    ("boulder", 4.40, -1.80, 0.7),
    // Edging the yard.
    ("pebbles", -2.95, -0.35, 1.0),
    ("pebbles", 2.45, -0.35, 0.8),
    ("pebbles", -1.55, -1.75, 0.7),
    ("pebbles", 2.20, 0.95, 0.9),
    ("tuft", -3.20, -0.55, 1.0),
    ("tuft", 3.05, 0.70, 1.0),
    ("daisy", 2.85, -0.05, 0.7),
    ("buttercup", -2.95, -1.75, 0.7),
    // The far field.
    ("sunflower", -12.40, 4.40, 1.1),
    ("bloom-bush", -13.00, 6.80, 1.2),
    ("foxglove", -12.20, 8.60, 1.1),
    ("boulder", -13.40, 10.20, 1.0),
    // Round the foot of Lantern Cape's light.
    ("boulder", 3.90, -17.20, 1.5),
    ("flat-rock", 3.80, -19.20, 1.2),
    ("lavender", 3.60, -15.60, 1.2),
    ("tuft", 2.60, -14.90, 1.3),
    ("boulder", -2.60, -19.60, 1.1),
    ("daisy", -3.60, -17.00, 1.1),
    ("seed-grass", 1.00, -21.60, 1.3),
    ("bloom-bush", -4.20, -15.00, 1.2),
    ("poppy", -3.40, -14.00, 1.0),
    ("pebbles", 0.40, -14.60, 1.2),
];

/// Berry patches, a kind to a place: model, middle and how many bushes.
const BERRIES: [(&str, f32, f32, usize); 10] = [
    ("blueberry-bush", -6.6, -14.0, 5),
    ("raspberry-bush", -17.6, -7.2, 5),
    ("blackberry-bush", -15.4, -12.2, 6),
    ("strawberry-patch", -16.6, 1.2, 6),
    ("strawberry-patch", 1.8, 4.2, 3),
    ("blueberry-bush", -24.8, 3.6, 5),
    ("raspberry-bush", -24.4, 30.0, 5),
    ("blackberry-bush", -25.6, 44.0, 6),
    ("blueberry-bush", 3.0, -13.0, 3),
    ("raspberry-bush", -12.4, 43.6, 4),
];

const MUSHROOMS: [&str; 5] = [
    "chanterelles",
    "porcini",
    "morels",
    "parasols",
    "toadstools",
];

/// Where the berry patches' bushes stand, with room to walk between them.
fn berries(ground: &Ground) -> impl Iterator<Item = (usize, &'static str, Vec2, f32)> {
    BERRIES
        .into_iter()
        .flat_map(|(name, x, z, count)| {
            (0..count).map(move |i| {
                let t = i as f32;
                let at = Vec2::new(x, z) + Vec2::from_angle(t * 2.4 + x) * (0.52 * t.sqrt());
                (name, at, 1.15 + 0.25 * (t * 1.9 + z).sin())
            })
        })
        .enumerate()
        .map(|(i, (name, at, size))| (i, name, at, size))
        .filter(|(_, _, at, _)| !farm::in_field(*at) && !built(ground, *at) && !relief::steep(*at))
}

/// Wild mushrooms in the shade at the foot of the trees.
fn mushrooms(ground: &Ground) -> impl Iterator<Item = (usize, &'static str, Vec2, f32)> {
    super::town::trees()
        .iter()
        .map(|&(x, z, ..)| Vec2::new(x, z))
        .chain(shelterbelt(ground).map(|(_, at, _)| at))
        .enumerate()
        .filter(|(i, _)| i % 3 != 2)
        .map(|(i, tree)| {
            let t = i as f32;
            let at = tree + Vec2::from_angle(t * 2.4) * (0.62 + 0.2 * (t * 1.3).sin().abs());
            let name = MUSHROOMS[(i * 3 + i / 4) % MUSHROOMS.len()];
            (i, name, at, 1.1 + 0.4 * (t * 0.7).sin().abs())
        })
        .filter(|(_, _, at, _)| !farm::in_field(*at) && !built(ground, *at) && !relief::steep(*at))
}

/// A plant or stone on the ground, hidden while a building stands on it.
#[derive(Component)]
pub(crate) struct Greenery {
    pub(super) at: Vec2,
    /// Gone in winter.
    pub(super) blooms: bool,
}

impl Greenery {
    pub(super) fn shown(&self, farm: &farm::Farm, winter: bool) -> Visibility {
        if winter && self.blooms || super::covered(farm, self.at) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        }
    }
}

/// Flowers and ferns go when the snow comes, and are back with the green.
pub(crate) fn seasons(
    farm: Res<farm::Farm>,
    mut was: Local<bool>,
    mut plants: Query<(&Greenery, &mut Visibility)>,
) {
    let winter = crate::weather::winter();
    if std::mem::replace(&mut *was, winter) == winter {
        return;
    }
    for (plant, mut visibility) in &mut plants {
        visibility.set_if_neq(plant.shown(&farm, winter));
    }
}

fn plant(
    commands: &mut Commands,
    assets: &AssetServer,
    name: &str,
    at: Vec2,
    size: f32,
    turn: f32,
) {
    let path = format!("farm/flora/{name}.glb#Scene0");
    let place = Transform::from_xyz(at.x, relief::lift(at.x, at.y), at.y)
        .with_rotation(Quat::from_rotation_y(turn))
        .with_scale(Vec3::splat(size));
    if crate::quality::low() {
        commands.spawn((crate::still::Still::model(path).growing(at), place));
        return;
    }
    let model = visual::scene(commands, assets, path, place, None);
    let stone = matches!(name, "boulder" | "flat-rock" | "pebbles");
    let hardy = name.ends_with("-bush") || matches!(name, "tuft" | "seed-grass");
    commands.entity(model).insert(Greenery {
        at,
        blooms: !stone && !hardy,
    });
    // Stones stay put; everything that grows gives way.
    if !stone {
        commands.entity(model).insert(super::Sway::plant(
            Vec3::new(at.x, relief::lift(at.x, at.y), at.y),
            turn,
        ));
    }
}

/// Paths, buildings and the fire, where nothing is planted.
fn built(ground: &Ground, at: Vec2) -> bool {
    farm::pond::within(at) > -0.25
        || super::town::footprint(at)
        || super::town::blockers().any(|(spot, reach)| at.distance(spot) < reach * 1.5 + 0.3)
        || ground.on_path(at)
        || {
            let home = farm::Sites::default();
            [
                (home.at(farm::Site::Greenhouse), 2.8),
                (home.at(farm::Site::Nursery), 1.9),
                (home.at(farm::Site::Terrace) - Vec2::Y * 1.2, 3.0),
                (home.at(farm::Site::Shed), 2.1),
            ]
            .iter()
            .any(|(site, clear)| at.distance(*site) < *clear)
        }
        || super::paths::distance(at) < 0.6
        || super::camp_covers(at, 0.05)
        || [
            (farm::farmhouse_at(), 2.65),
            (farm::tower_at(), 1.4),
            farm::coop::clearing(),
            (farm::lighthouse_at(), 3.2),
            (farm::stand_at() - Vec2::Y * 2.3, 2.1),
            (farm::lounge_at(), farm::LOUNGE_REACH),
        ]
        .iter()
        .any(|(site, clear)| at.distance(*site) < *clear)
}

/// Ground kept clear of the loose scatter: the sandy yard, the path, buildings and beds.
fn taken(ground: &Ground, at: Vec2) -> bool {
    let yard = ((at.x + 0.3) / 2.7).powi(2) + ((at.y + 0.9) / 1.5).powi(2);
    let beds = (-3.3..1.0).contains(&at.x) && (0.0..3.2).contains(&at.y);
    farm::in_field(at)
        || yard < 1.2
        || built(ground, at)
        || beds
        || at.x > farm::turf_line(at.y) - 0.8
}

/// The borders that have room to be planted: index, model, place and size.
fn borders(ground: &Ground) -> impl Iterator<Item = (usize, &'static str, Vec2, f32)> {
    BORDERS
        .into_iter()
        .enumerate()
        .map(|(index, (name, x, z, size))| (index, name, Vec2::new(x, z), size))
        .filter(|(_, _, at, _)| !farm::in_field(*at) && !built(ground, *at) && !relief::steep(*at))
}

/// Broken shelterbelts beyond the building strip, with gaps for the pond walk.
pub(super) fn shelterbelt(ground: &Ground) -> impl Iterator<Item = (usize, Vec2, f32)> {
    (0..52).filter_map(|i| {
        let t = i as f32;
        let at = if i < 24 {
            Vec2::new(-28.0 + (t * 1.7).sin() * 2.7, 2.0 + t * 1.27)
        } else {
            Vec2::new(-25.0 + (t - 24.0) * 1.03, 28.5 + (t * 2.2).cos() * 1.7)
        };
        let open = super::town::tree_clear(at)
            && !super::town::planted(at)
            && !taken(ground, at)
            && !relief::steep(at)
            && farm::pond::within(at) <= -1.25;
        open.then(|| (i, at, 1.12 + 0.29 * t.cos()))
    })
}

/// Trunks, rocks and shrubs that stop a walker, as circles.
pub(super) fn solids(ground: &Ground) -> Vec<(Vec2, f32)> {
    borders(ground)
        .filter_map(|(_, name, at, size)| match name {
            "boulder" => Some((at, 0.3 * size)),
            "bloom-bush" | "berry-bush" => Some((at, 0.24 * size)),
            _ => None,
        })
        .chain(shelterbelt(ground).map(|(_, at, size)| (at, 0.2 * size)))
        .chain(
            berries(ground)
                .filter(|(_, name, ..)| *name != "strawberry-patch")
                .map(|(_, _, at, size)| (at, 0.2 * size)),
        )
        .collect()
}

/// A soft dark patch under every trunk, rock and shrub, merged into one mesh so that all of them
/// cost a single draw. It stands in for ambient occlusion, which the browser build cannot compute.
pub(super) fn contact(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: Handle<StandardMaterial>,
    ground: &Ground,
) {
    use bevy::{
        asset::RenderAssetUsages,
        mesh::{Indices, PrimitiveTopology},
    };
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    for (at, radius) in solids(ground) {
        let reach = (radius * 2.6).max(0.3);
        let y = relief::lift(at.x, at.y) + 0.03;
        let first = positions.len() as u32;
        for (dx, dz, u, v) in [
            (-1.0, -1.0, 0.0, 0.0),
            (1.0, -1.0, 1.0, 0.0),
            (1.0, 1.0, 1.0, 1.0),
            (-1.0, 1.0, 0.0, 1.0),
        ] {
            positions.push([at.x + dx * reach, y, at.y + dz * reach]);
            uvs.push([u, v]);
        }
        indices.extend([first, first + 2, first + 1, first, first + 3, first + 2]);
    }
    let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices));
    commands.spawn((
        farm::Unpainted,
        bevy::light::NotShadowCaster,
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(material),
        Transform::default(),
    ));
}

/// Low keeps the two orchard trees; Full mixes oaks and pines in among them.
pub(crate) fn belt_tree(i: usize) -> &'static str {
    const MIXED: [&str; 7] = [
        farm::ORCHARD_MODELS[0],
        "farm/pine-tree.glb#Scene0",
        "farm/oak-tree.glb#Scene0",
        farm::ORCHARD_MODELS[1],
        "farm/pine-tree.glb#Scene0",
        farm::ORCHARD_MODELS[0],
        "farm/oak-tree.glb#Scene0",
    ];
    if crate::quality::low() {
        farm::ORCHARD_MODELS[i % 2]
    } else {
        MIXED[(i * 5 + i / 7) % MIXED.len()]
    }
}

pub(super) fn scatter(commands: &mut Commands, assets: &AssetServer, ground: &Ground) {
    for (index, name, at, size) in borders(ground) {
        plant(commands, assets, name, at, size, index as f32 * 2.4);
    }
    for (i, at, size) in shelterbelt(ground) {
        let t = i as f32;
        let tree = crate::visual::scene(
            commands,
            assets,
            belt_tree(i),
            Transform::from_xyz(at.x, relief::lift(at.x, at.y), at.y)
                .with_rotation(Quat::from_rotation_y(t * 2.4))
                .with_scale(Vec3::splat(size)),
            None,
        );
        commands.entity(tree).insert(super::Sway::tree(
            Vec3::new(at.x, relief::lift(at.x, at.y), at.y),
            t,
        ));
    }
    for (i, name, at, size) in berries(ground).chain(mushrooms(ground)) {
        plant(commands, assets, name, at, size, i as f32 * 2.4);
    }
    let shade = Shade::new(ground);
    for (name, at, size, turn) in loose(ground, &shade) {
        plant(commands, assets, name, at, size, turn);
    }
    if !crate::quality::low() {
        for (i, name, at, size) in clumps(
            ground,
            &shade,
            90,
            Vec2::new(-16.0, -34.0),
            Vec2::new(24.0, 62.0),
            0.95,
        ) {
            plant(commands, assets, name, at, size, i as f32 * 2.4);
        }
    }
    for (i, name, at, size) in drifts(ground, &shade) {
        plant(commands, assets, name, at, size, i as f32 * 2.4);
    }
}

/// Loose grass and wildflowers across the meadow: model, place, size and turn.
fn loose(ground: &Ground, shade: &Shade) -> impl Iterator<Item = (&'static str, Vec2, f32, f32)> {
    (0..88)
        .flat_map(|row| (0..46).map(move |column| (row, column)))
        .filter_map(|(row, column)| {
            let key = (row * 43 + column) as f32;
            let random = |salt: f32| ((key * 12.9898 + salt).sin() * 43_758.547).fract().abs();
            let at = Vec2::new(
                column as f32 * 0.82 - 30.0 + random(1.0) * 0.6,
                row as f32 * 0.82 - 20.4 + random(2.0) * 0.6,
            );
            if taken(ground, at)
                || relief::steep(at)
                || random(3.0) > if at.x < -18. || at.y > 4. { 0.26 } else { 0.55 }
            {
                return None;
            }
            let name = ecotope::plant(shade.spot(at), random(4.0));
            Some((name, at, 0.42 + random(5.0) * 0.48, random(6.0) * 6.0))
        })
}

/// Loose, mixed clumps across the western meadow.
fn drifts(
    ground: &Ground,
    shade: &Shade,
) -> impl Iterator<Item = (usize, &'static str, Vec2, f32)> {
    clumps(
        ground,
        shade,
        85,
        Vec2::new(-58.0, -12.0),
        Vec2::new(50.0, 40.0),
        0.65,
    )
    // The country to the west, past where the farm's own meadow ends.
    .chain(clumps(
        ground,
        shade,
        if crate::quality::low() { 40 } else { 130 },
        Vec2::new(-138.0, -44.0),
        Vec2::new(78.0, 100.0),
        0.65,
    ))
}

/// `count` clumps over the ground from `low`, `span` across, their plants no smaller than `least`.
fn clumps(
    ground: &Ground,
    shade: &Shade,
    count: usize,
    low: Vec2,
    span: Vec2,
    least: f32,
) -> impl Iterator<Item = (usize, &'static str, Vec2, f32)> {
    let clumps = (0..count).flat_map(move |patch| {
        let p = patch as f32;
        let random = move |salt: f32| ((p * 12.9898 + salt).sin() * 43_758.547).fract().abs();
        let middle = low + Vec2::new(random(1.0), random(2.0)) * span;
        let mix = ecotope::mix(shade.spot(middle), random(3.0));
        (0..5).map(move |i| {
            let t = i as f32;
            let name = mix[if i == 0 { 0 } else { 1 + i % 2 }];
            let at = middle + Vec2::from_angle(t * 2.4 + p) * (0.42 * t.sqrt());
            (name, at, least + 0.5 * random(4.0 + t))
        })
    });
    clumps
        .enumerate()
        .map(|(i, (name, at, size))| (i, name, at, size))
        .filter(|(_, _, at, _)| !taken(ground, *at) && !relief::steep(*at))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wild_scatter_follows_the_ground() {
        let ground = Ground::new(&farm::Sites::default());
        let shade = Shade::new(&ground);
        let plants: Vec<_> = loose(&ground, &shade)
            .map(|(name, at, ..)| (name, at))
            .chain(drifts(&ground, &shade).map(|(_, name, at, _)| (name, at)))
            .collect();
        let mut counts = std::collections::BTreeMap::new();
        for (name, _) in &plants {
            *counts.entry(*name).or_insert(0) += 1;
        }
        println!("{counts:?}");
        for name in ["tuft", "seed-grass", "daisy", "poppy", "buttercup", "fern"] {
            assert!(
                counts.get(name).is_some_and(|n| *n > 20),
                "{name}: {counts:?}"
            );
        }
        for (name, at, ..) in loose(&ground, &shade) {
            let spot = shade.spot(at);
            if MUSHROOMS.contains(&name) {
                assert!(spot.shade > 0.0, "{name} in the sun at {at}");
            }
            if matches!(name, "poppy" | "lavender") {
                assert!(spot.damp < 0.6 && spot.shade < 0.5, "{name} at {at}");
            }
        }
    }
}
