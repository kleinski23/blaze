//! Feedback for farm work: tools in hand, soil, water and petals, and ripe beds stirring.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};

use super::{
    Crop, Farm, Leisure, Obstacle, Tool, bed_top, planting::Planting, plot_center, shore, stand_at,
};
use crate::character::Player;

#[derive(Resource)]
pub(crate) struct Flecks {
    /// A picked fruit flying home, still round because fruit is.
    fruit: Handle<Mesh>,
    /// A drop of water thrown through the air, pointed along its flight.
    drop: Handle<Mesh>,
    /// A leaf or petal: flat and pointed, tumbling as it flies.
    petal: Handle<Mesh>,
    /// Soil, chips, pebbles and gold flakes: an irregular lump, never a ball.
    chip: Handle<Mesh>,
    /// A four-pointed wink over a ripe bed.
    spark: Handle<Mesh>,
    firefly: Handle<StandardMaterial>,
    mote: Handle<StandardMaterial>,
    autumn_leaf: [Handle<StandardMaterial>; 3],
    soil: Handle<StandardMaterial>,
    pub(super) water: Handle<StandardMaterial>,
    leaf: Handle<StandardMaterial>,
    pub(super) gold: Handle<StandardMaterial>,
    pub(super) wood: Handle<StandardMaterial>,
    pub(super) stone: Handle<StandardMaterial>,
    apple: Handle<StandardMaterial>,
    /// Flower colours, in the order of `Crop`.
    buds: [Handle<StandardMaterial>; Crop::COUNT],
}

#[derive(Component)]
#[require(super::Unpainted)]
pub(crate) struct Fleck {
    velocity: Vec3,
    age: f32,
    life: f32,
    size: f32,
    weight: f32,
    /// Drops point the way they are going and draw out with speed.
    aligned: bool,
    /// How a leaf, chip or spark turns as it flies.
    spin: Vec3,
}

/// A picked flower head arcing from the bed to the farmer.
#[derive(Component)]
#[require(super::Unpainted)]
pub(crate) struct Loot {
    from: Vec3,
    age: f32,
}

/// What just happened, waiting to be shown.
#[derive(Resource, Default)]
pub(crate) struct Burst {
    pub(crate) job: Option<(Tool, usize)>,
    /// Coins taken in at the farm stand.
    pub(crate) sale: Option<u32>,
    /// What the landed swing took away.
    pub(crate) cleared: Option<Obstacle>,
    /// A swing that landed on something still standing.
    pub(crate) struck: Option<(usize, Obstacle)>,
    /// The orchard tree just picked.
    pub(crate) picked: Option<usize>,
}

/// Cleared ground cover on its way out: trees keel over, the rest shrinks away.
#[derive(Component)]
pub(crate) struct Felled {
    tree: bool,
    rock: bool,
    age: f32,
    rest: Option<(Quat, Vec3)>,
}

impl Felled {
    pub(super) fn new(kind: Obstacle) -> Self {
        Self {
            tree: kind == Obstacle::Tree,
            rock: kind == Obstacle::Rock,
            age: 0.0,
            rest: None,
        }
    }
}

/// How hard the view is shaking, in metres: a tree landing or a rock cracking gives it a jolt
/// that dies away within a fraction of a second.
#[derive(Resource, Default)]
pub(crate) struct Shake(pub(crate) f32);

pub(crate) fn topple(
    mut commands: Commands,
    time: Res<Time>,
    mut shake: ResMut<Shake>,
    mut felled: Query<(Entity, &mut Transform, &mut Felled)>,
) {
    for (entity, mut transform, mut felled) in &mut felled {
        let (turn, scale) = *felled
            .rest
            .get_or_insert((transform.rotation, transform.scale));
        let before = felled.age;
        felled.age += time.delta_secs();
        if felled.tree && before < 0.9 && felled.age >= 0.9 {
            shake.0 = shake.0.max(0.06);
        } else if felled.rock && before == 0.0 {
            shake.0 = shake.0.max(0.03);
        }
        let (fall, fade) = if felled.tree {
            ((felled.age / 0.9).min(1.0), (felled.age - 1.0) / 0.3)
        } else if felled.rock {
            (0.0, felled.age / 0.4)
        } else {
            (0.0, felled.age / 0.25)
        };
        if fade >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        if felled.rock {
            // Cracks apart: a hard jolt, then it slumps and sinks into the ground.
            let jolt = (felled.age * 60.0).sin() * 0.05 * (1.0 - fade);
            transform.rotation = Quat::from_rotation_z(jolt) * turn;
            transform.scale = scale * Vec3::new(1.0 + 0.25 * fade, 1.0 - fade, 1.0 + 0.25 * fade);
            continue;
        }
        // Slow to give way, then fast.
        transform.rotation = Quat::from_rotation_z(-1.45 * fall * fall) * turn;
        transform.scale = scale * (1.0 - fade.max(0.0));
    }
}

/// Water thrown off the bow once the boat is making way.
pub(crate) fn bow_spray(
    mut commands: Commands,
    time: Res<Time>,
    farm: Res<Farm>,
    flecks: Res<Flecks>,
    farmer: Query<(&Transform, &Player)>,
    mut wait: Local<f32>,
) {
    *wait -= time.delta_secs();
    let Ok((farmer, player)) = farmer.single() else {
        return;
    };
    let speed = player.speed();
    if *wait > 0.0 || !farm.is_sailing() || farm.is_diving() || speed < 1.5 {
        return;
    }
    *wait = 0.1;
    let now = time.elapsed_secs_wrapped();
    let mut bow = farmer.translation + farmer.rotation * Vec3::Z * 1.4;
    bow.y = shore::WATER_LEVEL + shore::swell(bow.xz(), now) + 0.12;
    // Jitter the start, since the scatter itself repeats.
    bow += farmer.rotation * Vec3::X * 0.2 * (now * 37.0).sin();
    let count = ((speed - 1.0) * 2.0) as u32;
    spray(
        &mut commands,
        &flecks,
        &flecks.water,
        bow,
        count,
        1.3,
        0.9,
        0.055,
    );
}

/// Something the farmer handles during a job or time off.
#[derive(Component, Clone, Copy, PartialEq)]
pub(crate) enum Prop {
    Hoe,
    Axe,
    Rod,
    Trowel,
    Can,
    Basket,
    Produce(Crop),
    Joint,
    Headphones,
    Bong,
    Lighter,
    Bucket,
    Bottle,
    BottleSmoke,
    BongSmoke,
    Paper,
    Cap,
}

/// A bed's group is scaled up from nothing as it appears.
#[derive(Component, Default)]
pub(crate) struct Popping(f32);

/// Where soil flies from, and where water pours from.
#[derive(Component, PartialEq)]
pub(crate) enum Tip {
    Trowel,
    Can,
    Rod,
    Joint,
    Bowl,
    Cap,
}

pub(crate) fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let firefly = materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 1.0, 0.3),
        emissive: LinearRgba::new(1.7, 2.0, 0.35, 1.0),
        unlit: true,
        double_sided: true,
        ..default()
    });
    let mote = materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.8, 0.58),
        double_sided: true,
        ..default()
    });
    let mut color = |r, g, b| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            perceptual_roughness: 0.8,
            // Petals and leaves are thin folded shells, seen from both sides.
            double_sided: true,
            ..default()
        })
    };
    commands.insert_resource(Flecks {
        firefly,
        mote,
        fruit: meshes.add(Sphere::new(0.5).mesh().uv(10, 8)),
        drop: meshes.add(drop_mesh()),
        petal: meshes.add(petal_mesh()),
        chip: meshes.add(chip_mesh()),
        spark: meshes.add(spark_mesh()),
        autumn_leaf: [
            color(0.88, 0.35, 0.08),
            color(0.95, 0.65, 0.12),
            color(0.62, 0.18, 0.06),
        ],
        soil: color(0.33, 0.21, 0.12),
        water: color(0.55, 0.78, 0.90),
        leaf: color(0.45, 0.66, 0.25),
        gold: color(1.0, 0.78, 0.22),
        wood: color(0.74, 0.52, 0.29),
        stone: color(0.62, 0.60, 0.55),
        apple: color(0.80, 0.20, 0.14),
        buds: [
            color(0.78, 0.86, 0.66),
            color(0.93, 0.58, 0.12),
            color(0.56, 0.32, 0.72),
            color(0.86, 0.90, 0.22),
            color(0.48, 0.10, 0.44),
            color(0.32, 0.68, 0.62),
            color(0.78, 0.86, 0.76),
            color(0.97, 0.47, 0.12),
            color(0.80, 0.88, 0.74),
            color(0.24, 0.72, 0.68),
            color(0.90, 0.66, 0.16),
            color(0.90, 0.86, 0.22),
            color(0.92, 0.50, 0.12),
            color(0.72, 0.30, 0.66),
            color(0.92, 0.30, 0.12),
            color(0.46, 0.68, 0.88),
            color(0.42, 0.22, 0.86),
            color(0.26, 0.18, 0.74),
            color(0.76, 0.12, 0.42),
        ],
    });
}

/// A water drop: round at the foot and pinched to a point at the top, so it reads as a
/// splash thrown into the air rather than a bead.
fn drop_mesh() -> Mesh {
    let mut mesh = Sphere::new(0.5).mesh().uv(10, 8);
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        unreachable!("sphere positions use float triples");
    };
    let drop: Vec<[f32; 3]> = positions
        .iter()
        .map(|&[x, y, z]| {
            // 0 at the round foot, 1 at the tip.
            let rise = (y * 2.0 + 1.0) * 0.5;
            let pinch = (1.0 - rise).max(0.0).powf(0.45);
            [x * pinch, y, z * pinch]
        })
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, drop);
    mesh.compute_normals();
    mesh
}

/// A leaf or petal: pointed at both ends, with a raised rib and cupped edges.
fn petal_mesh() -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [-0.5, 0.0, 0.0],
            [-0.14, 0.11, 0.0],
            [0.16, 0.08, 0.0],
            [0.5, -0.02, 0.0],
            [-0.08, 0.0, 0.26],
            [-0.08, 0.0, -0.26],
        ],
    );
    mesh.insert_indices(Indices::U32(vec![
        0, 4, 1, 4, 2, 1, 4, 3, 2, 0, 1, 5, 1, 2, 5, 2, 3, 5,
    ]));
    mesh.duplicate_vertices();
    mesh.compute_flat_normals();
    mesh
}

/// A clod, chip or pebble: a faceted lump with no two sides alike.
fn chip_mesh() -> Mesh {
    let mut mesh = Sphere::new(0.5)
        .mesh()
        .ico(1)
        .expect("an icosphere of one step");
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        unreachable!("sphere positions use float triples");
    };
    let lumps: Vec<[f32; 3]> = positions
        .iter()
        .map(|&[x, y, z]| {
            let grain = (x * 12.9 + y * 27.1 + z * 43.7).sin() * 0.5
                + (x * 31.3 - y * 17.9 + z * 9.3).sin() * 0.5;
            let bulk = 0.86 + 0.26 * grain;
            [x * bulk, y * bulk * 0.82, z * bulk]
        })
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, lumps);
    mesh.duplicate_vertices();
    mesh.compute_flat_normals();
    mesh
}

/// A four-pointed wink: a slim octahedron that catches the light on every face.
fn spark_mesh() -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [0.0, 0.5, 0.0],
            [0.3, 0.0, 0.0],
            [0.0, 0.0, 0.3],
            [-0.3, 0.0, 0.0],
            [0.0, 0.0, -0.3],
            [0.0, -0.5, 0.0],
        ],
    );
    let mut indices = Vec::new();
    for side in 0..4u32 {
        let a = 1 + side;
        let b = 1 + (side + 1) % 4;
        indices.extend([0, a, b, 5, b, a]);
    }
    mesh.insert_indices(Indices::U32(indices));
    mesh.duplicate_vertices();
    mesh.compute_flat_normals();
    mesh
}

/// Clip times at which the trowel bites.
const STROKES: [f32; 2] = [1.5, 2.8];
/// The stretch of the watering clip where the can is tipped.
const POUR: std::ops::Range<f32> = 1.2..4.2;
/// When the picked crop leaves the hand for the basket.
const DROPPED: f32 = 2.35;

/// The tools come with the rig; keep each one hidden until its job.
pub(crate) fn equip_tools(mut commands: Commands, nodes: Query<(Entity, &Name), Added<Name>>) {
    for (node, name) in &nodes {
        let prop = match name.as_str() {
            "Tool_Hoe" => Prop::Hoe,
            "Tool_Axe" => Prop::Axe,
            "Tool_Rod" => Prop::Rod,
            "Tool_Trowel" => Prop::Trowel,
            "Tool_Can" => Prop::Can,
            "Tool_Basket" => Prop::Basket,
            "Tool_Radish" => Prop::Produce(Crop::Radish),
            "Tool_Bean" => Prop::Produce(Crop::Bean),
            "Tool_Tomato" => Prop::Produce(Crop::Tomato),
            "Tool_Citrus" => Prop::Produce(Crop::TideCitrus),
            "Tool_Berry" => Prop::Produce(Crop::BerryHollow),
            "Tool_Pine" => Prop::Produce(Crop::PineRidge),
            "Tool_Joint" => Prop::Joint,
            "Tool_Paper" => Prop::Paper,
            "Tool_Headphones" => Prop::Headphones,
            "Tool_Bong" => Prop::Bong,
            "Tool_Lighter" => Prop::Lighter,
            "Tool_Bucket" => Prop::Bucket,
            "Tool_Bottle" => Prop::Bottle,
            "Tool_BottleSmoke" => Prop::BottleSmoke,
            "Tool_BongSmoke" => Prop::BongSmoke,
            "Tool_Cap" => Prop::Cap,
            "Tip_Trowel" => {
                commands.entity(node).insert(Tip::Trowel);
                continue;
            }
            "Tip_Can" => {
                commands.entity(node).insert(Tip::Can);
                continue;
            }
            "Tip_Joint" => {
                commands.entity(node).insert(Tip::Joint);
                continue;
            }
            "Tip_Bowl" => {
                commands.entity(node).insert(Tip::Bowl);
                continue;
            }
            "Tip_Cap" => {
                commands.entity(node).insert(Tip::Cap);
                continue;
            }
            "Tip_Rod" => {
                commands.entity(node).insert(Tip::Rod);
                continue;
            }
            _ => continue,
        };
        commands.entity(node).insert((prop, Visibility::Hidden));
    }
}

/// Shows what the job needs.
pub(crate) fn show_tools(farm: Res<Farm>, mut props: Query<(&Prop, &mut Visibility)>) {
    let acting = farm.acting();
    let spell = farm.in_hand().filter(|spell| spell.weight() > 0.5);
    for (&prop, mut visibility) in &mut props {
        let leisure = spell.is_some_and(|spell| {
            let at = spell.clip_time();
            let hazy = spell.what.chamber(at) > 0.0;
            match (spell.what, prop) {
                (Leisure::Music, Prop::Headphones)
                | (Leisure::Joint, Prop::Joint)
                | (Leisure::Bong, Prop::Bong)
                | (Leisure::Gravity, Prop::Bucket | Prop::Bottle | Prop::Cap) => true,
                (Leisure::Roll, Prop::Paper) => (0.6..4.0).contains(&at),
                (Leisure::Roll, Prop::Joint) => at >= 4.0,
                (Leisure::Bong, Prop::Lighter) => (0.8..3.6).contains(&at),
                (Leisure::Bong, Prop::BongSmoke) | (Leisure::Gravity, Prop::BottleSmoke) => hazy,
                _ => false,
            }
        });
        // The authored rod stays hidden: `tackle` draws one that bends from the same fist.
        let shown = leisure
            || acting.is_some_and(|acting| match (acting.tool, prop) {
                (Tool::Hoe, Prop::Hoe) => !acting.weeding && !acting.chopping,
                (Tool::Hoe, Prop::Axe) => acting.chopping,
                (
                    Tool::Seed(_) | Tool::Irrigator | Tool::Mulch | Tool::Flowers | Tool::Hedge,
                    Prop::Trowel,
                )
                | (Tool::Water, Prop::Can)
                | (Tool::Harvest, Prop::Basket) => true,
                // In hand from the moment it leaves the bed until it is in the basket.
                (Tool::Harvest, Prop::Produce(crop)) => {
                    let time = acting.clip_time();
                    // The rig has six hand props. The other strains borrow the closest colour.
                    let prop = match farm.picked_crop {
                        Crop::Filipino | Crop::PaleLaurel => Crop::Radish,
                        Crop::HangKrarok
                        | Crop::HoneyCrown
                        | Crop::EmberMarigold
                        | Crop::Firecracker => Crop::Bean,
                        Crop::OrchidDusk | Crop::RoyalViolet | Crop::MidnightIndigo => Crop::Tomato,
                        Crop::LemonGrove => Crop::TideCitrus,
                        Crop::RubyThistle => Crop::BerryHollow,
                        Crop::TealLantern | Crop::Glacier => Crop::PineRidge,
                        other => other,
                    };
                    crop == prop && time >= acting.motion().impact && time < DROPPED
                }
                _ => false,
            });
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Drops burst on the ground around the farmer while it drizzles.
pub(crate) fn splash(
    mut commands: Commands,
    farm: Res<Farm>,
    flecks: Res<Flecks>,
    time: Res<Time>,
    farmer: Query<&Transform, With<Player>>,
    mut due: Local<f32>,
    mut drop: Local<u32>,
) {
    let rain = crate::weather::at(time.elapsed_secs_wrapped()).rain;
    let Ok(farmer) = farmer.single() else {
        return;
    };
    if farm.is_diving() || farm.is_indoors() {
        return;
    }
    *due = (*due + rain * 14.0 * time.delta_secs()).min(8.0);
    while *due >= 1.0 {
        *due -= 1.0;
        *drop = drop.wrapping_add(1);
        let at =
            farmer.translation + Vec3::new(scatter(*drop, 1.0), 0.0, scatter(*drop, 2.0)) * 7.0;
        // Drops on the sea make their rings in its shader.
        if at.x < shore::coast(at.z) - 0.1 {
            spray(
                &mut commands,
                &flecks,
                &flecks.water,
                Vec3::new(at.x, crate::world::relief::footing(at.xz()) + 0.03, at.z),
                1,
                0.3,
                0.35,
                0.022,
            );
        }
    }
}

/// Soil flicks off each trowel stroke and water runs from the tipped can.
pub(crate) fn stream(
    mut commands: Commands,
    farm: Res<Farm>,
    flecks: Res<Flecks>,
    tips: Query<(&Tip, &GlobalTransform)>,
    farmer: Query<&Transform, With<Player>>,
    mut last: Local<f32>,
    mut drop: Local<u32>,
) {
    let acting = farm.acting();
    let before = *last;
    *last = acting.map_or(0.0, |acting| acting.clip_time());
    let (Some(acting), Ok(farmer)) = (acting, farmer.single()) else {
        return;
    };
    let forward = farmer.rotation * Vec3::Z * 0.45;
    for (tip, at) in &tips {
        match (acting.tool, tip) {
            (Tool::Seed(_), Tip::Trowel)
                if STROKES.iter().any(|&at| before < at && *last >= at) =>
            {
                let soil = &flecks.soil;
                spray(
                    &mut commands,
                    &flecks,
                    soil,
                    at.translation(),
                    7,
                    1.1,
                    0.5,
                    0.05,
                );
            }
            (Tool::Water, Tip::Can) if POUR.contains(&*last) => {
                // The rose faces ahead, so the drops fan out as they fall.
                for _ in 0..2 {
                    *drop = drop.wrapping_add(1);
                    let spread = Vec3::new(scatter(*drop, 6.0), 0.0, scatter(*drop, 7.0)) * 0.22;
                    commands.spawn((
                        Mesh3d(flecks.drop.clone()),
                        MeshMaterial3d(flecks.water.clone()),
                        Transform::from_translation(at.translation())
                            .with_scale(Vec3::splat(0.035)),
                        Fleck {
                            velocity: forward + spread + Vec3::NEG_Y * 0.4,
                            age: 0.0,
                            life: 0.46,
                            size: 0.035,
                            weight: 1.0,
                            aligned: true,
                            spin: Vec3::ZERO,
                        },
                    ));
                }
            }
            _ => {}
        }
    }
}

/// A repeatable spread, so the effects need no random number crate.
fn scatter(index: u32, salt: f32) -> f32 {
    ((index as f32 * 12.9898 + salt * 78.233).sin() * 43_758.547).fract()
}

/// A small puff of earth where something has just been put down.
pub(super) fn dust(commands: &mut Commands, flecks: &Flecks, at: Vec3) {
    let from = at + Vec3::Y * 0.05;
    spray(commands, flecks, &flecks.soil, from, 8, 0.7, 1.4, 0.05);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spray(
    commands: &mut Commands,
    flecks: &Flecks,
    material: &Handle<StandardMaterial>,
    from: Vec3,
    count: u32,
    lift: f32,
    spread: f32,
    size: f32,
) {
    // Water is thrown as droplets, leaves and petals as blades, everything else as lumps.
    let (mesh, aligned) = if material.id() == flecks.water.id() {
        (&flecks.drop, true)
    } else if material.id() == flecks.leaf.id()
        || flecks.buds.iter().any(|bud| bud.id() == material.id())
    {
        (&flecks.petal, false)
    } else {
        (&flecks.chip, false)
    };
    for index in 0..count {
        let offset = Vec3::new(
            scatter(index, 1.0),
            scatter(index, 2.0),
            scatter(index, 3.0),
        );
        let turn = Vec3::new(
            scatter(index, 4.0),
            scatter(index, 5.0),
            scatter(index, 6.0),
        ) * 3.0;
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(
                from + Vec3::new(offset.x * 0.12, offset.y.abs() * 0.08, offset.z * 0.12),
            )
            .with_rotation(Quat::from_euler(EulerRot::XYZ, turn.x, turn.y, turn.z))
            .with_scale(Vec3::splat(size)),
            Fleck {
                velocity: Vec3::new(
                    offset.x * spread,
                    lift * (0.5 + offset.y.abs()),
                    offset.z * spread,
                ),
                age: 0.0,
                life: 0.45 + offset.y.abs() * 0.35,
                size,
                weight: 1.0,
                aligned,
                spin: if aligned {
                    Vec3::ZERO
                } else {
                    Vec3::new(
                        scatter(index, 7.0),
                        scatter(index, 8.0),
                        scatter(index, 9.0),
                    ) * 7.0
                },
            },
        ));
    }
}

pub(crate) fn burst(
    mut commands: Commands,
    farm: Res<Farm>,
    flecks: Res<Flecks>,
    mut burst: ResMut<Burst>,
    mut trees: Query<(&Transform, &mut crate::world::Sway)>,
) {
    if burst.sale.take().is_some() {
        let stall = Vec3::new(stand_at().x, 0.9, stand_at().y);
        let gold = &flecks.gold;
        spray(&mut commands, &flecks, gold, stall, 26, 2.3, 1.1, 0.085);
    }
    if let Some((tree, at)) = burst
        .picked
        .take()
        .and_then(|tree| Some((tree, farm.yard.fruit_tree(tree)?)))
    {
        let foot = Vec3::new(at.x, crate::world::relief::lift(at.x, at.y), at.y);
        for (transform, mut sway) in &mut trees {
            if transform.translation.distance(foot) < 0.1 {
                sway.shake();
            }
        }
        let crown = foot + Vec3::new(0.2, 1.9, 0.7) * super::TREE_SCALE;
        spray(
            &mut commands,
            &flecks,
            &flecks.leaf,
            crown,
            14,
            0.6,
            1.0,
            0.075,
        );
        let fruit = if tree == 0 {
            &flecks.apple
        } else {
            &flecks.gold
        };
        commands.spawn((
            Mesh3d(flecks.fruit.clone()),
            MeshMaterial3d(fruit.clone()),
            Transform::from_translation(crown).with_scale(Vec3::ZERO),
            Loot {
                from: crown,
                age: 0.0,
            },
        ));
    }
    let cleared = burst.cleared.take();
    let Some((tool, bed)) = burst.job.take() else {
        return;
    };
    let center = plot_center(bed);
    let ground = Vec3::new(center.x, bed_top(bed) + 0.04, center.y);
    let soil = &flecks.soil;
    if let Some(kind) = cleared {
        let chips = match kind {
            Obstacle::Tree | Obstacle::Trunk | Obstacle::Stump | Obstacle::Log => &flecks.wood,
            Obstacle::Rock => &flecks.stone,
            Obstacle::Weeds | Obstacle::TallGrass | Obstacle::Thicket => &flecks.leaf,
        };
        let from = ground + Vec3::Y * 0.2;
        let count = if kind == Obstacle::Rock { 44 } else { 24 };
        spray(&mut commands, &flecks, chips, from, count, 2.8, 1.9, 0.11);
    }
    match tool {
        Tool::Hoe => spray(&mut commands, &flecks, soil, ground, 18, 1.5, 0.8, 0.075),
        Tool::Mulch => spray(
            &mut commands,
            &flecks,
            &flecks.leaf,
            ground,
            10,
            0.9,
            0.4,
            0.07,
        ),
        Tool::Seed(_) | Tool::Irrigator | Tool::Flowers | Tool::Hedge => {
            spray(&mut commands, &flecks, soil, ground, 9, 0.9, 0.4, 0.055)
        }
        Tool::Harvest => {
            let from = ground + Vec3::Y * 0.35;
            let count = u32::from(farm.picked_plants);
            let petals = &flecks.buds[farm.picked_crop as usize];
            spray(
                &mut commands,
                &flecks,
                &flecks.leaf,
                from,
                12,
                1.9,
                0.7,
                0.06,
            );
            spray(
                &mut commands,
                &flecks,
                petals,
                from,
                8 * count,
                2.2,
                0.9,
                0.07,
            );
            if count >= 3 {
                spray(
                    &mut commands,
                    &flecks,
                    &flecks.gold,
                    from,
                    22,
                    3.0,
                    1.3,
                    0.055,
                );
            }
            // One flower head per plant picked, each leaving a beat after the last.
            for index in 0..count {
                let side = scatter(index, 4.0) * 0.3;
                commands.spawn((
                    Mesh3d(flecks.petal.clone()),
                    MeshMaterial3d(petals.clone()),
                    Transform::from_translation(from).with_scale(Vec3::ZERO),
                    Loot {
                        from: from + Vec3::new(side, 0.0, scatter(index, 5.0) * 0.3),
                        age: -0.14 * index as f32,
                    },
                ));
            }
        }
        // The water itself has already been seen pouring in.
        Tool::Water => {}
    }
}

/// How long a flower head takes to reach the farmer.
const FLIGHT: f32 = 0.85;

pub(crate) fn collect(
    mut commands: Commands,
    time: Res<Time>,
    farmer: Query<&Transform, (With<Player>, Without<Loot>)>,
    mut loot: Query<(Entity, &mut Transform, &mut Loot)>,
) {
    let Ok(farmer) = farmer.single() else {
        return;
    };
    let chest = farmer.translation + Vec3::Y * 0.9 * crate::character::SIZE;
    for (entity, mut transform, mut loot) in &mut loot {
        loot.age += time.delta_secs();
        let t = loot.age / FLIGHT;
        if t >= 1.0 {
            commands.entity(entity).despawn();
        } else if t > 0.0 {
            // Rise high, hang, then drop in to the farmer.
            let over = loot.from.lerp(chest, 0.3) + Vec3::Y * 1.3;
            let eased = t * t * (3.0 - 2.0 * t);
            transform.translation = loot
                .from
                .lerp(over, eased)
                .lerp(over.lerp(chest, eased), eased);
            transform.scale = Vec3::new(0.11, 0.15, 0.11) * (t * 6.0).min(1.0);
            transform.rotation = Quat::from_rotation_y(loot.age * 9.0);
        }
    }
}

/// Ripe beds stir in the breeze and give off a slow glint, so they read as ready.
pub(crate) fn ripen(
    mut commands: Commands,
    time: Res<Time>,
    flecks: Res<Flecks>,
    mut beds: Query<(&Planting, &mut Transform)>,
    mut beat: Local<u32>,
) {
    let now = time.elapsed_secs();
    let next = (now / 0.35) as u32;
    let glint = next != *beat;
    *beat = next;
    for (planting, mut transform) in &mut beds {
        if !planting.ripe() {
            continue;
        }
        let phase = planting.bed as f32 * 1.7;
        transform.rotation = Quat::from_rotation_z(0.035 * (now * 1.6 + phase).sin())
            * Quat::from_rotation_x(0.022 * (now * 1.1 + phase).cos());
        // One bed in four glints on each beat, so they take turns.
        if glint && (next as usize + planting.bed).is_multiple_of(4) {
            let offset = Vec3::new(scatter(next, 8.0), 0.0, scatter(next, 9.0)) * 0.3;
            commands.spawn((
                Mesh3d(flecks.spark.clone()),
                MeshMaterial3d(flecks.gold.clone()),
                Transform::from_translation(transform.translation + offset + Vec3::Y * 0.45)
                    .with_rotation(Quat::from_rotation_y(next as f32 * 1.7))
                    .with_scale(Vec3::splat(0.05)),
                Fleck {
                    velocity: Vec3::Y * 0.3,
                    age: 0.0,
                    life: 1.0,
                    size: 0.05,
                    weight: 0.0,
                    aligned: false,
                    spin: Vec3::Y * 5.0,
                },
            ));
        }
    }
}

pub(crate) fn drift(
    mut commands: Commands,
    time: Res<Time>,
    mut flecks: Query<(Entity, &mut Transform, &mut Fleck)>,
) {
    let dt = time.delta_secs();
    for (entity, mut transform, mut fleck) in &mut flecks {
        fleck.age += dt;
        if fleck.age >= fleck.life {
            commands.entity(entity).despawn();
            continue;
        }
        fleck.velocity.y -= 6.0 * fleck.weight * dt;
        transform.translation += fleck.velocity * dt;
        // Spray falls to the sea, which lies below the land.
        let at = transform.translation;
        let floor = if at.x > shore::coast(at.z) {
            shore::WATER_LEVEL
        } else {
            0.05
        };
        transform.translation.y = at.y.max(floor);
        let fade = (1.0 - fleck.age / fleck.life).min(0.35) / 0.35;
        let mut scale = Vec3::splat(fleck.size * fade);
        if fleck.aligned {
            // A drop points the way it is going and draws out with speed.
            let speed = fleck.velocity.length();
            scale.y *= 1.0 + 0.5 * (speed / 3.0).min(1.0);
            transform.rotation =
                Quat::from_rotation_arc(Vec3::Y, fleck.velocity.normalize_or(Vec3::Y));
        } else {
            transform.rotate(Quat::from_scaled_axis(fleck.spin * dt));
        }
        transform.scale = scale;
    }
}

/// The soft dark patch under the farmer's feet: a stand-in for ambient occlusion, which the
/// browser build cannot compute. It is one flat quad, so it costs a single draw.
#[derive(Component)]
pub(crate) struct Contact;

/// The material of every contact shadow: black, soft at the edge, lit by nothing.
pub(crate) fn contact_material(
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color_texture: Some(images.add(contact_texture())),
        base_color: Color::srgba(0.0, 0.0, 0.0, 0.30),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        fog_enabled: false,
        ..default()
    })
}

fn contact_texture() -> Image {
    const SIZE: u32 = 32;
    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let from_centre = Vec2::new(x as f32 + 0.5, y as f32 + 0.5)
                .distance(Vec2::splat(SIZE as f32 / 2.0))
                / (SIZE as f32 / 2.0);
            let soft = (1.0 - from_centre).clamp(0.0, 1.0);
            pixels.extend_from_slice(&[0, 0, 0, (soft * soft * 255.0) as u8]);
        }
    }
    Image::new(
        bevy::render::render_resource::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        pixels,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Keeps the contact shadow under the farmer, and hides it where it would hang in the air.
pub(crate) fn contact_shadow(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    farm: Res<Farm>,
    player: Query<&Transform, (With<Player>, Without<Contact>)>,
    mut patch: Query<(&mut Transform, &mut Visibility), With<Contact>>,
) {
    let Ok(feet) = player.single() else {
        return;
    };
    let Ok((mut at, mut shown)) = patch.single_mut() else {
        commands.spawn((
            Contact,
            super::Unpainted,
            bevy::light::NotShadowCaster,
            Mesh3d(meshes.add(Rectangle::new(0.9, 0.9))),
            MeshMaterial3d(contact_material(&mut materials, &mut images)),
            Transform::from_translation(feet.translation)
                .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
            Visibility::Hidden,
        ));
        return;
    };
    at.translation = feet.translation + Vec3::Y * 0.03;
    shown.set_if_neq(if farm.is_diving() || farm.sailing || farm.is_indoors() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
}

/// Plants spring up whenever a bed is planted or grows a stage.
pub(crate) fn pop(
    mut commands: Commands,
    time: Res<Time>,
    mut popping: Query<(Entity, &mut Transform, &mut Popping)>,
) {
    for (entity, mut transform, mut popping) in &mut popping {
        popping.0 = (popping.0 + time.delta_secs() / 0.4).min(1.0);
        // Ease out past full size and settle back.
        let t = popping.0 - 1.0;
        let grown = 1.0 + 2.7 * t * t * t + 1.7 * t * t;
        let size = 0.2 + 0.8 * grown;
        // Squash and stretch: it stretches tall, then squashes wide, and settles. The volume
        // stays the same. Reduced motion keeps the plain pop.
        let wobble = if crate::farm::calm() {
            0.0
        } else {
            (1.0 - popping.0) * (popping.0 * 3.0 * std::f32::consts::TAU).sin() * 0.18
        };
        transform.scale = Vec3::new(
            size / (1.0 + wobble).sqrt(),
            size * (1.0 + wobble),
            size / (1.0 + wobble).sqrt(),
        );
        if popping.0 >= 1.0 {
            commands.entity(entity).remove::<Popping>();
        }
    }
}

/// Ambient flecks share geometry, materials and lifetime handling with tool feedback.
/// The hard cap keeps scenery from growing with session length or frame rate.
#[derive(Component)]
pub(crate) struct AmbientFleck;

#[derive(Default)]
pub(crate) struct AmbientClock {
    morning: Option<(u32, f32)>,
    until_spawn: f32,
    seed: u32,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ambient(
    mut commands: Commands,
    time: Res<Time>,
    farm: Res<Farm>,
    flecks: Res<Flecks>,
    farmer: Query<&Transform, With<Player>>,
    trees: Query<&GlobalTransform, With<crate::canopy::Tree>>,
    particles: Query<Entity, With<AmbientFleck>>,
    mut clock: Local<AmbientClock>,
) {
    let now = time.elapsed_secs();
    let start = match clock.morning {
        Some((day, start)) if day == farm.day() => start,
        _ => {
            clock.morning = Some((farm.day(), now));
            now
        }
    };
    if super::calm()
        || crate::weather::winter()
        || farm.is_indoors()
        || farm.is_sailing()
        || farm.is_diving()
    {
        for entity in &particles {
            commands.entity(entity).despawn();
        }
        return;
    }
    clock.until_spawn -= time.delta_secs();
    if clock.until_spawn > 0.0 || particles.iter().count() >= 32 {
        return;
    }
    clock.until_spawn = 0.3;
    let Ok(player) = farmer.single() else { return };
    let minute = crate::world::minutes(now - start);
    let night = minute >= 1080;
    let autumn = crate::weather::autumn();
    let weather = crate::weather::at(time.elapsed_secs_wrapped());
    if weather.rain > 0.1 || (!night && !autumn && weather.cloud > 0.3) {
        return;
    }
    clock.seed = clock.seed.wrapping_add(1);
    let seed = clock.seed;
    let mut at = player.translation
        + Vec3::new(
            scatter(seed, 2.0) * 7.0,
            0.5 + scatter(seed, 3.0).abs() * 2.0,
            scatter(seed, 4.0) * 7.0,
        );
    if autumn {
        // Shed from nearby crowns instead of filling open ground or the sea.
        let nearby = || {
            trees
                .iter()
                .filter(|tree| tree.translation().distance_squared(player.translation) < 100.0)
        };
        let count = nearby().count();
        if count == 0 {
            return;
        }
        let Some(tree) = nearby().nth(seed as usize % count) else {
            return;
        };
        at = tree.translation()
            + Vec3::new(
                scatter(seed, 2.0) * 0.7,
                1.8 + scatter(seed, 3.0).abs(),
                scatter(seed, 4.0) * 0.7,
            );
    }
    let size = if autumn {
        0.09
    } else if night {
        0.035
    } else {
        0.018
    };
    commands.spawn((
        AmbientFleck,
        Mesh3d(if autumn {
            flecks.petal.clone()
        } else {
            flecks.spark.clone()
        }),
        MeshMaterial3d(if autumn {
            flecks.autumn_leaf[seed as usize % 3].clone()
        } else if night {
            flecks.firefly.clone()
        } else {
            flecks.mote.clone()
        }),
        Transform::from_translation(at).with_scale(Vec3::splat(size)),
        Fleck {
            velocity: Vec3::new(
                0.12 * weather.wind,
                if autumn { -0.18 } else { 0.035 },
                scatter(seed, 5.0) * 0.12,
            ),
            age: 0.0,
            life: 7.0,
            size,
            weight: 0.0,
            aligned: false,
            spin: if autumn {
                Vec3::new(0.8, 0.4, 0.6)
            } else {
                Vec3::Y * 0.4
            },
        },
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(mesh: &Mesh, axis: usize) -> f32 {
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("every fleck mesh is made of positions");
        };
        let (low, high) = positions
            .iter()
            .fold((f32::MAX, f32::MIN), |(low, high), point| {
                (low.min(point[axis]), high.max(point[axis]))
            });
        high - low
    }

    #[test]
    fn a_petal_is_a_blade_and_a_drop_is_drawn_to_a_point() {
        // Wide and thin, not another ball.
        let petal = petal_mesh();
        assert!(span(&petal, 0) > span(&petal, 1) * 2.0);
        assert!(span(&petal, 2) > span(&petal, 1) * 2.0);
        // No vertex at the very top of a drop survives the pinch.
        let drop = drop_mesh();
        let Some(VertexAttributeValues::Float32x3(positions)) =
            drop.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            unreachable!("drop positions are float triples");
        };
        for point in positions.iter().filter(|point| point[1] > 0.49) {
            assert!(
                point[0].abs() < 0.001 && point[2].abs() < 0.001,
                "{point:?}"
            );
        }
        // Chips and winks are solid little bodies with some thickness.
        for mesh in [chip_mesh(), spark_mesh()] {
            assert!(span(&mesh, 0) > 0.0 && span(&mesh, 1) > 0.0 && span(&mesh, 2) > 0.0);
        }
    }
}
