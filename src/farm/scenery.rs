#[cfg(target_arch = "wasm32")]
use super::habitat::{Cover, FLOWER_PRICE, HEDGE_PRICE};
use super::high::Perk;
#[cfg(target_arch = "wasm32")]
use super::market::PLANTER_PRICE;
use super::nursery::{ADDONS, ROOFS, TRIMS};
use super::soil;
use super::species::SPECIES;
use super::*;
use crate::visual::{self, Piece, Shape::*, Visuals};

#[derive(Component)]
pub(crate) struct Selection;

pub(super) fn can_tend_nursery(farm: &Farm) -> bool {
    farm.nursery.ready
        || farm.nursery.sown_count() < farm.nursery.trays()
            && farm.market.seeds[farm.seed as usize] > 0
}

/// Where fruit hangs on the apple and pear trees, from the foot of the trunk.
pub(super) const FRUIT: [[(f32, f32, f32); 5]; 2] = [
    [
        (0.09, 1.80, 0.86),
        (-0.57, 1.85, 0.77),
        (0.69, 1.93, 0.74),
        (0.29, 2.39, 0.80),
        (-0.31, 2.35, 0.71),
    ],
    [
        (0.05, 1.79, 0.65),
        (-0.50, 1.83, 0.51),
        (0.57, 1.89, 0.51),
        (-0.22, 2.29, 0.69),
        (0.26, 2.43, 0.68),
    ],
];

/// The picked bed's corners breathe, so it reads as something to act on.
pub(crate) fn beckon(time: Res<Time>, mut outline: Query<&mut Transform, With<Selection>>) {
    let swell = 1.0 + 0.045 * (time.elapsed_secs() * 4.0).sin();
    for mut transform in &mut outline {
        transform.scale = Vec3::new(swell, 1.0, swell);
    }
}

pub(crate) fn select_bed(
    farm: Res<Farm>,
    mut outline: Query<(&mut Transform, &mut Visibility), With<Selection>>,
) {
    if !farm.is_changed() {
        return;
    }
    if let Ok((mut t, mut v)) = outline.single_mut() {
        let i = farm.target;
        let at = plot_center(i);
        t.translation = Vec3::new(at.x, bed_top(i) + if raised(i) { 0.09 } else { 0.01 }, at.y);
        v.set_if_neq(
            if farm.sailing || farm.designing() || farm.arranging_yard() {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
        );
    }
}

#[derive(Component)]
pub(crate) enum Layer {
    Grid,
    SignPost(usize),
    Stock(Package),
    Planter(usize),
    Debris(usize, Obstacle),
    Fruit(usize),
    Water,
    Reef,
    Find(usize),
    Ladder,
    Hen(u8),
    Curing(bool),
}

#[derive(Component)]
#[require(super::Unpainted)]
pub(crate) struct Boat;

#[derive(Component)]
pub(crate) struct Hull(usize);

fn hull(commands: &mut Commands, assets: &AssetServer, boat: Entity, index: usize) -> Entity {
    let entity = visual::scene(
        commands,
        assets,
        format!("farm/upgrades/boat-a{}.glb#Scene0", index + 1),
        Transform::IDENTITY,
        Some(boat),
    );
    commands.entity(entity).insert(Hull(index));
    entity
}

pub(crate) fn select_boat(
    mut commands: Commands,
    farm: Res<Farm>,
    assets: Res<AssetServer>,
    boats: Query<Entity, With<Boat>>,
    mut hulls: Query<(Entity, &Hull, &WorldAssetRoot, &mut Visibility)>,
) {
    let Some((_, _, root, _)) = hulls
        .iter()
        .find(|(_, hull, _, _)| hull.0 == farm.fleet.selected)
    else {
        if let Ok(boat) = boats.single() {
            let next = hull(&mut commands, &assets, boat, farm.fleet.selected);
            commands.entity(next).insert(Visibility::Hidden);
        }
        return;
    };
    if hulls.iter().count() > 1 && assets.is_loaded_with_dependencies(&root.0) {
        for (entity, hull, _, mut visibility) in &mut hulls {
            if hull.0 == farm.fleet.selected {
                *visibility = Visibility::Inherited;
            } else {
                commands.entity(entity).despawn();
            }
        }
    }
}

#[derive(Resource)]
pub(crate) struct Soils {
    patches: [(Handle<Mesh>, Handle<Mesh>); PLANTERS as usize],
    colors: [Handle<StandardMaterial>; 3],
    strips: Handle<Mesh>,
    weed: Handle<StandardMaterial>,
}

#[derive(Default)]
pub(crate) struct Surface {
    active: Option<(Entity, usize, bool)>,
}

// Untouched meadow uses the terrain. Only materialise a patch when its surface changes.
pub(crate) fn sync_soil(
    mut commands: Commands,
    farm: Res<Farm>,
    soils: Res<Soils>,
    mut state: Local<Vec<Surface>>,
) {
    if !farm.is_changed() {
        return;
    }
    state.resize_with(super::bed_count(), Surface::default);
    for (i, (plot, surface)) in farm.plots.iter().zip(state.iter_mut()).enumerate() {
        let visible = (raised(i) || i >= BEDS || plot.mulched) && plots::soiled(&farm, i);
        let color = usize::from(plot.tilled) + usize::from(plot.watered());
        if let Some((entity, old, mulch)) = surface.active {
            if visible && old == color && mulch == plot.mulched {
                continue;
            }
            commands.entity(entity).despawn();
            surface.active = None;
        }
        if !visible {
            continue;
        }
        let at = plots::spot(i);
        let fit = if raised(i) { 0.82 } else { 1. };
        let mut root = commands.spawn((
            Transform::from_xyz(at.x, bed_top(i) - 0.052, at.y).with_scale(Vec3::new(fit, 1., fit)),
            Visibility::default(),
        ));
        if raised(i) || i >= BEDS {
            let slot = if raised(i) { i - FIELD_BEDS } else { 0 };
            let (rough, turned) = &soils.patches[slot];
            root.insert((
                Mesh3d(if plot.tilled { turned } else { rough }.clone()),
                MeshMaterial3d(soils.colors[color].clone()),
            ));
        }
        let entity = root.id();
        if plot.mulched {
            commands.spawn((
                ChildOf(entity),
                Mesh3d(soils.strips.clone()),
                MeshMaterial3d(soils.weed.clone()),
                Transform::from_xyz(0., if raised(i) { 0.102 } else { 0.064 }, 0.),
            ));
        }
        surface.active = Some((entity, color, plot.mulched));
    }
}

pub(crate) fn spawn(
    mut commands: Commands,
    assets: Res<AssetServer>,
    farm: Res<Farm>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut waters: ResMut<Assets<shore::Water>>,
) {
    let farmland = build::slabs((0..plots::COUNT).map(plots::middle), plots::HALF, 0.09);
    let lanes = build::lanes();
    let lanes = lanes
        .into_iter()
        .map(|cell| PLOT_ORIGIN + grid::center(cell));
    for (mesh, color) in [
        (farmland, Color::srgba(0.86, 0.56, 0.22, 0.26)),
        (
            build::slabs(lanes, grid::SIZE * 0.47, 0.06),
            Color::srgba(0.30, 0.62, 0.86, 0.38),
        ),
    ] {
        commands.spawn((
            Layer::Grid,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: color,
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                // Over the grass tufts.
                depth_bias: 4000.0,
                ..default()
            })),
            bevy::light::NotShadowCaster,
            Visibility::Hidden,
        ));
    }
    let water = shore::water(&mut commands, &mut meshes, &mut waters);
    commands.entity(water).insert(Layer::Water);
    let mut art = Visuals::new(&mut meshes, &mut materials);
    shore::landmarks(&mut commands, &assets);
    pond::dress(&mut art, &mut commands, &assets);
    port::dress(&mut art, &mut commands, &assets);
    marina::dress(&mut art, &mut commands, &assets);
    stand(&mut art, &mut commands);
    coop_scene::spawn(&mut commands, &assets, &mut art);
    bunches(&mut art, &mut commands);
    tideflat::dress(&mut commands, &assets, &mut meshes, &mut materials);
    let wood = Color::srgb(0.36, 0.23, 0.15);
    let trim = Color::srgb(0.64, 0.43, 0.25);
    let leaf = Color::srgb(0.31, 0.50, 0.23);
    // Dry ground, turned soil and watered soil.
    let [dry, dug, wet] = [
        (Color::srgb(0.53, 0.37, 0.22), 0.95),
        (Color::srgb(0.38, 0.23, 0.13), 0.9),
        (Color::srgb(0.22, 0.13, 0.08), 0.55),
    ]
    .map(|(base_color, perceptual_roughness)| {
        materials.add(StandardMaterial {
            base_color,
            perceptual_roughness,
            alpha_mode: AlphaMode::Blend,
            reflectance: 0.1,
            ..default()
        })
    });
    let patches: [_; PLANTERS as usize] = std::array::from_fn(|i| {
        let seed = i as u32 * 7 + 3;
        (
            meshes.add(soil::patch(seed, false)),
            meshes.add(soil::patch(seed, true)),
        )
    });
    // Strips of kelp laid across a mulched bed.
    let strip = Mesh::from(Cuboid::new(0.36, 0.022, 0.085));
    let [mut strips, rest @ ..] = [
        (-0.14, -0.16, 0.4),
        (0.16, -0.08, -0.7),
        (-0.06, 0.05, 1.3),
        (-0.18, 0.18, -0.3),
        (0.13, 0.18, 0.9),
    ]
    .map(|(x, z, turn)| {
        strip.clone().transformed_by(
            Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(turn)),
        )
    });
    for more in &rest {
        strips.merge(more).expect("strips share their attributes");
    }
    let strips = meshes.add(strips);
    let weed = materials.add(StandardMaterial {
        base_color: Color::srgb(0.40, 0.55, 0.22),
        perceptual_roughness: 0.7,
        ..default()
    });
    commands.insert_resource(Soils {
        patches,
        colors: [dry, dug, wet],
        strips,
        weed,
    });
    let mut art = Visuals::new(&mut meshes, &mut materials);
    for index in FIELD_BEDS..BASE_BEDS {
        let center = plot_center(index);
        let boards = commands
            .spawn((
                Layer::Planter(index),
                Transform::IDENTITY,
                Visibility::Hidden,
            ))
            .id();
        // `turn` swings a piece, and where it sits, about the middle of the bed.
        let mut board = |turn: f32, at: (f32, f32, f32), size, color| {
            let offset = Quat::from_rotation_y(turn) * Vec3::new(at.0, at.1, at.2);
            let at = (center.x + offset.x, offset.y, center.y + offset.z);
            art.spawn(
                &mut commands,
                Some(boards),
                Piece::new(Bevel, at, size, color).turned(turn),
            );
        };
        board(0.0, (0., 0.28, 0.), (0.82, 0.055, 0.78), wood);
        let face = std::f32::consts::FRAC_PI_2;
        for side in 0..4 {
            let turn = side as f32 * face;
            for (course, color) in [(0.34, wood), (0.417, trim), (0.494, wood)] {
                board(turn, (0.40, course, 0.0), (0.05, 0.072, 0.82), color);
            }
            // A post in the corner between this side and the next.
            let corner = turn + face * 0.5;
            board(corner, (0.566, 0.27, 0.0), (0.085, 0.54, 0.085), wood);
            board(corner, (0.566, 0.554, 0.0), (0.10, 0.028, 0.10), trim);
        }
    }
    clearing::scatter(&farm, &assets, &mut commands);
    for n in 0..usize::from(MAX_IRRIGATORS) {
        let model = visual::scene(
            &mut commands,
            &assets,
            "farm/upgrades/water-1.glb#Scene0",
            Transform::IDENTITY,
            None,
        );
        commands
            .entity(model)
            .insert((Sprinkler(n), Visibility::Hidden));
    }
    {
        let outline = commands
            .spawn((Selection, Transform::IDENTITY, Visibility::Hidden))
            .id();
        let gold = Color::srgb(0.95, 0.75, 0.34);
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            for (dx, dz, size) in [
                (0.07, 0.0, (0.17, 0.035, 0.035)),
                (0.0, 0.07, (0.035, 0.035, 0.17)),
            ] {
                art.spawn(
                    &mut commands,
                    Some(outline),
                    Piece::new(Bevel, (x * (0.45 - dx), 0.0, z * (0.45 - dz)), size, gold),
                );
            }
        }
    }
    // Fruit for the two trees that bear it, set on them wherever they are planted.
    for index in 0..2 {
        let group = commands
            .spawn((
                Layer::Fruit(index),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id();
        let color = if index == 0 {
            Color::srgb(0.80, 0.20, 0.14)
        } else {
            Color::srgb(0.90, 0.74, 0.24)
        };
        // Proud of the canopy, on the sides the camera sees.
        for (dx, y, dz) in FRUIT[index] {
            let pos = (dx, y, dz);
            art.spawn(
                &mut commands,
                Some(group),
                Piece::new(
                    Round,
                    pos,
                    (0.17, if index == 0 { 0.155 } else { 0.21 }, 0.17),
                    color,
                ),
            );
            art.spawn(
                &mut commands,
                Some(group),
                Piece::new(
                    Round,
                    (pos.0 + 0.04, pos.1 + 0.10, pos.2),
                    (0.085, 0.035, 0.04),
                    leaf,
                )
                .rolled(0.42),
            );
        }
    }
    let pier = visual::scene(
        &mut commands,
        &assets,
        "farm/pier.glb#Scene0",
        Transform::from_xyz(dock_at().x, 0.0, dock_at().y),
        None,
    );
    commands.entity(pier).insert(crate::weld::Weld);
    // The bench by the harbour master's door is part of the pier model.
    commands.spawn((
        visual::Seat {
            height: 0.31,
            half: 0.25,
            bed: None,
        },
        Transform::from_xyz(dock_at().x - 4.0, 0.0, dock_at().y - 3.15),
    ));
    let boat = commands
        .spawn((
            Boat,
            // Below the surface only its shadow shows.
            Layer::Water,
            Transform::from_translation(moored()),
            Visibility::Inherited,
        ))
        .id();
    hull(&mut commands, &assets, boat, farm.fleet.selected);
}

/// What hangs in the drying shed: green while it cures, gold once ready.
fn bunches(art: &mut Visuals, commands: &mut Commands) {
    let green = [(0.43, 0.55, 0.24), (0.54, 0.58, 0.27)];
    let gold = [(0.72, 0.56, 0.24), (0.63, 0.47, 0.22)];
    let twine = Color::srgb(0.23, 0.25, 0.25);
    for (ready, shades) in [(false, green), (true, gold)] {
        let root = commands
            .spawn((
                Layer::Curing(ready),
                Movable(Site::Shed),
                Transform::from_scale(Vec3::splat(BUILDING_SCALE)),
                Visibility::Hidden,
            ))
            .id();
        for (rail, z) in [(1.82, 0.5), (1.3, -0.42)] {
            for i in 0..8 {
                let x = -1.05 + i as f32 * 0.3;
                let (r, g, b) = shades[i % 2];
                art.spawn(
                    commands,
                    Some(root),
                    Piece::new(Cylinder, (x, rail - 0.07, z), (0.02, 0.14, 0.02), twine),
                );
                for (step, wide) in [0.13, 0.21, 0.19, 0.11].into_iter().enumerate() {
                    art.spawn(
                        commands,
                        Some(root),
                        Piece::new(
                            Round,
                            (x, rail - 0.18 - step as f32 * 0.1, z),
                            (wide, 0.17, wide),
                            Color::srgb(r, g, b),
                        ),
                    );
                }
            }
        }
    }
}

fn stand(art: &mut Visuals, commands: &mut Commands) {
    let dye = Color::srgb(0.51, 0.25, 0.22);
    let timber = Color::srgb(0.41, 0.25, 0.16);
    let cedar = Color::srgb(0.57, 0.38, 0.25);
    let linen = Color::srgb(0.86, 0.77, 0.58);
    let x = stand_at().x;
    let z = stand_at().y - 0.46;
    for (slot, offset, height) in [(3, -1.09, 1.28), (4, 0.93, 1.52)] {
        let (offset, height) = (offset * shop::SCALE, height * shop::SCALE);
        let post = commands
            .spawn((
                Layer::SignPost(slot),
                Transform::IDENTITY,
                Visibility::Hidden,
            ))
            .id();
        let mut decorate = |piece| art.spawn(commands, Some(post), piece);
        decorate(Piece::new(
            Bevel,
            (x + offset, height / 2.0, z - 0.12),
            (0.14, height, 0.14),
            timber,
        ));
        decorate(Piece::new(
            Bevel,
            (x + offset, height, z - 0.12),
            (0.19, 0.1, 0.19),
            cedar,
        ));
    }
    // Keep the entry to the left of the merchandise clear.
    let x = x + 0.17;
    let mut decorate = |piece| art.spawn(commands, None, piece);
    decorate(Piece::new(
        Bevel,
        (x, 0.52, z + 0.20),
        (1.16, 0.095, 0.41),
        cedar,
    ));
    for board in 0..7 {
        decorate(Piece::new(
            Bevel,
            (x - 0.49 + board as f32 * 0.164, 0.27, z + 0.34),
            (0.156, 0.47, 0.066),
            if board % 2 == 0 { timber } else { cedar },
        ));
    }
    let sage = Color::srgb(0.28, 0.44, 0.34);
    let brass = Color::srgb(0.81, 0.56, 0.25);
    for y in [0.09, 0.44] {
        decorate(Piece::new(
            Bevel,
            (x, y, z + 0.385),
            (1.18, 0.075, 0.055),
            sage,
        ));
    }
    for side in [-1., 1.] {
        let end = x + side * 0.55;
        decorate(Piece::new(
            Bevel,
            (end, 0.27, z + 0.21),
            (0.085, 0.54, 0.42),
            timber,
        ));
        decorate(Piece::new(
            Round,
            (end, 0.44, z + 0.419),
            (0.036, 0.036, 0.02),
            brass,
        ));
    }
    for i in -3..=3 {
        decorate(Piece::new(
            Bevel,
            (x + i as f32 * 0.092, 0.36, z + 0.422),
            (0.093, 0.22, 0.026),
            if i % 2 == 0 { sage } else { linen },
        ));
    }
    // Finished goods sit in low trays, leaving the doorway and sign unobstructed.
    for dx in [-0.30, 0.03, 0.34] {
        decorate(Piece::new(
            Bevel,
            (x + dx, 0.595, z + 0.18),
            (0.272, 0.079, 0.22),
            timber,
        ));
        for offset in [-0.07, 0.07] {
            decorate(Piece::new(
                Bevel,
                (x + dx + offset, 0.72, z + 0.18),
                (0.10, 0.18, 0.06),
                sage,
            ));
            decorate(Piece::new(
                Bevel,
                (x + dx + offset, 0.72, z + 0.215),
                (0.065, 0.065, 0.008),
                linen,
            ));
            decorate(Piece::new(
                Bevel,
                (x + dx + offset, 0.815, z + 0.18),
                (0.105, 0.018, 0.065),
                brass,
            ));
        }
    }
    for (package, offset) in [(Package::Bag, -0.15), (Package::Jar, 0.18)] {
        let display = commands
            .spawn((
                Layer::Stock(package),
                Transform::from_xyz(x + offset, 0.568, z + 0.35),
                Visibility::Hidden,
            ))
            .id();
        let parts = match package {
            Package::Bag => [
                Piece::new(Bevel, (0., 0.095, 0.), (0.145, 0.19, 0.06), linen),
                Piece::new(Bevel, (0., 0.17, 0.), (0.15, 0.015, 0.065), dye),
                Piece::new(Bevel, (0., 0.085, 0.03), (0.09, 0.065, 0.005), sage),
            ],
            Package::Jar => [
                Piece::new(Cylinder, (0., 0.075, 0.), (0.115, 0.15, 0.115), sage),
                Piece::new(Cylinder, (0., 0.16, 0.), (0.12, 0.027, 0.12), brass),
                Piece::new(Cylinder, (0., 0.075, 0.), (0.117, 0.055, 0.117), linen),
            ],
        };
        for part in parts {
            art.spawn(commands, Some(display), part);
        }
    }
}

// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
pub(crate) fn present(
    farm: Res<Farm>,
    mut commands: Commands,
    mut layers: Query<(Entity, &Layer, &mut Visibility)>,
    player: Query<(&Transform, &Player)>,
    mut boats: Query<&mut Transform, (With<Boat>, Without<Player>)>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut last_status: Local<String>,
    sea: Query<&MeshMaterial3d<shore::Water>>,
    mut waters: ResMut<Assets<shore::Water>>,
    #[cfg(target_arch = "wasm32")] mut last_marker: Local<Option<IVec2>>,
    time: Res<Time>,
    mut float: Local<Option<(f32, f32, Quat)>>,
) {
    if farm.is_changed() {
        for (entity, layer, mut visibility) in &mut layers {
            if let Layer::Debris(i, kind) = *layer {
                let current = farm.plots[i].obstacle;
                if current != Some(kind) && current.and_then(Obstacle::leaves) != Some(kind) {
                    commands
                        .entity(entity)
                        .remove::<Layer>()
                        .insert(super::Felled::new(kind));
                    continue;
                }
            }
            let active = match *layer {
                Layer::Grid => farm.building.is_some(),
                Layer::Planter(i) => farm.has_bed(i),
                Layer::Debris(i, kind) => farm.has_bed(i) && farm.plots[i].obstacle == Some(kind),
                Layer::Fruit(i) => farm.yard.fruit_tree(i).is_some_and(|at| {
                    // Grown with the tree, about its foot.
                    let foot = crate::world::relief::lift(at.x, at.y);
                    commands.entity(entity).insert(
                        Transform::from_xyz(at.x, foot, at.y).with_scale(Vec3::splat(TREE_SCALE)),
                    );
                    !farm.picked[i]
                }),
                Layer::Water => !farm.is_diving(),
                Layer::Reef | Layer::Ladder => farm.is_diving(),
                Layer::Find(i) => farm.is_diving() && !farm.finds.collected[i],
                Layer::Hen(i) => i < farm.coop.hens,
                Layer::Curing(ready) => !farm.shed.is_empty() && farm.shed.ready == ready,
                Layer::SignPost(slot) => farm.displays()[slot] != 0,
                Layer::Stock(Package::Bag) => farm.packed.iter().any(|p| p.bags > 0),
                Layer::Stock(Package::Jar) => farm.packed.iter().any(|p| p.jars > 0),
            };
            visibility.set_if_neq(if active {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
    let Ok((player, farmer)) = player.single() else {
        return;
    };
    if let Ok(mut boat) = boats.single_mut() {
        if let Some(dive) = farm.dive
            && farm.sailing
        {
            *boat = dive.anchor;
        } else if farm.sailing {
            boat.translation = player.translation;
            boat.rotation = player.rotation;
        } else {
            boat.translation = moored();
            boat.rotation = Quat::IDENTITY;
        }
        // Ride the same swell the water draws.
        let at = horizontal(boat.translation);
        let (target, slope) = shore::hull_ride(at, boat.rotation, time.elapsed_secs_wrapped());
        // The hull has weight: it lags the water, overshoots and settles.
        let (lift, velocity, lean) = float.get_or_insert((target, 0.0, slope));
        let dt = time.delta_secs().min(0.05);
        *velocity += ((target - *lift) * 30.0 - *velocity * 5.0) * dt;
        *lift += *velocity * dt;
        *lean = lean.slerp(slope, 1.0 - (-3.0 * dt).exp());
        // She pitches and rolls a little beyond the slope of the water.
        let calm = super::sailing::calm();
        let tilt = if calm { 0.4 } else { 1.35 };
        let (lift, lean) = (*lift, Quat::IDENTITY.slerp(*lean, tilt));
        let swing = if farm.sailing && farm.dive.is_none() && farmer.helm.anchored() && !calm {
            0.05 * (time.elapsed_secs() * 0.45).sin()
        } else {
            0.0
        };
        let wake = if farm.sailing && farm.dive.is_none() && farmer.speed() > 0.0 {
            let motion = farmer.helm.wake(boat.rotation);
            Vec4::new(at.x, at.y, motion.x, motion.y)
        } else {
            Vec4::ZERO
        };
        if let Ok(handle) = sea.single()
            && waters
                .get(&handle.0)
                .is_some_and(|water| water.wake != wake)
            && let Some(mut water) = waters.get_mut(&handle.0)
        {
            water.wake = wake;
        }
        boat.translation.y = moored().y + lift;
        let heel = if farm.sailing && farm.dive.is_none() {
            farmer.helm.heel(boat.rotation)
        } else {
            0.0
        };
        boat.rotation =
            lean * boat.rotation * Quat::from_rotation_y(swing) * Quat::from_rotation_z(heel);
    }
    let day = format!("Day {}", farm.day);
    let counts = inventory(&farm);
    let stock = format!(
        "Coins {} | Wood {} · Stone {} · Fiber {}",
        farm.market.coins, farm.materials.wood, farm.materials.stone, farm.materials.fiber
    );
    // The browser shows seeds on its buttons; the window title names the one in hand.
    let seeds = format!(
        "{} seeds {}",
        farm.seed.name(),
        farm.market.seeds[farm.seed as usize]
    );
    let position = horizontal(player.translation);
    #[cfg(target_arch = "wasm32")]
    {
        let outside = horizontal(farm.outside(player.translation));
        let point = (Vec2::new(200., 160.) + outside * 6.5).round().as_ivec2();
        if !farm.is_diving()
            && *last_marker != Some(point)
            && let Some(marker) = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|doc| doc.get_element_by_id("trail-player"))
        {
            let _ =
                marker.set_attribute("transform", &format!("translate({} {})", point.x, point.y));
            *last_marker = Some(point);
        }
    }
    let at_coop = visiting_coop(&farm, position);
    let bed = spot(&farm, position);
    let voyage = voyage(&farm, farmer.helm, player);
    let status = if farm.day_ending {
        let report = farm.day_report().replace(['\n', '|'], " ");
        format!("{day} ends | {report} | Enter to sleep · Esc to stay up")
    } else if let Some(build) = farm.building {
        format!(
            "{} | {stock} | [ ] change · R turn · right-click remove · P done | {}",
            build.choice.label(),
            farm.message
        )
    } else if farm.is_indoors() {
        let hint = match farm.holding() {
            _ if !farm.decorating() => farm
                .table_prompt(position)
                .unwrap_or_else(|| "F door · L decorate".to_owned()),
            Some(item) => format!(
                "{} in hand · [ ] change · R turn · X put away · Esc cancel",
                item.entry().name
            ),
            None => "Click a piece to move it · [ ] new · G floor · H walls · L done".to_owned(),
        };
        let place = if farm.layout().glass {
            "Greenhouse"
        } else {
            "Home"
        };
        format!("{place} | {hint} | {}", farm.message)
    } else if let Some((spot, route)) = &voyage {
        format!(
            "{spot} | {} | {}",
            route
                .lines()
                .take(if farm.is_diving() { 1 } else { 3 })
                .collect::<Vec<_>>()
                .join(" · "),
            farm.message
        )
    } else if farm.designing() {
        format!("{stock} | {} | {}", farm.design_status(), farm.message)
    } else if farm.shopping {
        let i = farm.packing;
        format!(
            "{day} | {stock} | {} | Q {} · {} loose · Z Bag (1) {} · J Jar (2) {} | X {} {} · M Close | {}",
            farm.design_status(),
            Crop::ALL[i].name(),
            farm.harvest[i],
            farm.packed[i].bags,
            farm.packed[i].jars,
            if farm.buying_supplies {
                "Sell basket · 1–8 Buy seeds · P Planter · O Irrigator · F Flowers · H Hedge"
            } else {
                "Sell products"
            },
            if farm.buying_supplies {
                farm.basket_value()
            } else {
                farm.product_value()
            },
            farm.message
        )
    } else if farm.bench {
        let [first, second] = farm
            .lab
            .parents()
            .map(|crop| crop.map_or("empty", |crop| crop.name()));
        let chance = farm.lab.chance().unwrap_or(0);
        format!(
            "{day} | {stock} | U {first} · G {second} · 1–5 Mix in · F {} ({chance}%) · Esc Leave | {}",
            farm.lab_label(),
            farm.message
        )
    } else if near_nursery(&farm.sites, position) && !farm.sailing {
        format!(
            "{day} | {bed} | {stock} | U {} · C Roof · G Frame · H Add-on | {}",
            farm.bigger_offer().0,
            farm.message
        )
    } else if seed_stop(&farm.sites, position) == Some(0) && !farm.sailing {
        format!(
            "{day} | {bed} | {stock} | U {} | {}",
            farm.step_offer().0,
            farm.message
        )
    } else if at_coop {
        format!(
            "{day} | Coop {}/{} · Fed {} · Nest {} | C Buy · G Feed · H Collect | {}",
            farm.coop.hens,
            coop::CAPACITY,
            farm.coop.fed,
            farm.coop.nest,
            farm.message
        )
    } else {
        format!("{day} | {bed} | {stock} | {seeds} | {}", farm.message)
    };
    let key = format!(
        "{status}\n{counts}\n{}\n{}\n{}",
        format_args!(
            "{} {} {} {:?} {} {}",
            farm.can,
            farm.irrigators,
            farm.tool,
            farm.seed,
            position.distance(dock_at()) < 1.25,
            position.distance(stand_at()) < 1.5 || near_greenhouse(&farm.sites, position)
        ),
        farm.sailing,
        farm.save_problem
    );
    let offers = offers(&farm, position);
    let key = format!(
        "{key}\n{offers:?}\n{:?}\n{:?}\n{}\n{}\n{}",
        voyage,
        farm.finds,
        farm.close_view,
        farm.work_label(),
        farm.thirsty_beds()
    );
    let key = format!("{key}\n{} {}", farm.flowers, farm.hedges);
    let key = format!("{key}\n{:?} {:?} {}", farm.nursery, farm.terrace, farm.xp);
    let key = format!("{key}\n{:?} {} {}", farm.gear, farm.landed_fish(), farm.dev);
    let key = format!(
        "{key}\n{} {} {:?}",
        farm.objective(),
        farm.market.coins,
        farm.harvest
    );
    let key = format!(
        "{key}\n{}\n{}\n{:?}",
        farm.order_lines(),
        farm.trust_lines(),
        farm.order_label()
    );
    // Indoors the page also follows the door and what is chosen in the catalogue.
    let key = format!("{key}\n{} {:?}", farm.decor_key(position), farm.bikes);
    let key = if farm.bench {
        format!("{key}\n{}", bench_state(&farm))
    } else {
        key
    };
    if *last_status != key {
        *last_status = key;
        update_web(&day, &bed, &counts, &farm, voyage.as_ref(), position);
        if let Ok(mut window) = windows.single_mut() {
            window.title = if farm.save_problem.is_empty() {
                format!("Blaze Valley — {status}")
            } else {
                format!("Blaze Valley — {status} | {}", farm.save_problem)
            };
        }
    }
}

/// What is on the breeding table, for the page to lay out over its picture.
fn bench_state(farm: &Farm) -> String {
    use super::lab::{Extra, rarity};
    let lab = farm.lab;
    let grade = |crop| rarity(crop).map_or(0, |rarity| rarity as u8);
    let phase = if lab.ready(farm.day) {
        "ready"
    } else if lab.brewing() {
        "waiting"
    } else if lab.shown.is_some() {
        "shown"
    } else {
        "open"
    };
    let light = lab.outcome().filter(|outcome| outcome.rare);
    serde_json::json!({
        "phase": phase,
        "strains": Crop::ALL.map(|crop| (
            crop.strain().id.trim_start_matches("base:"),
            crop.name(),
            grade(crop),
            packet(crop as usize),
            farm.market.seeds[crop as usize],
            lab.has_bred(crop),
        )),
        "extras": Extra::ALL.map(|extra| (extra.name(), extra.does(), farm.extra_stock(extra))),
        "pots": lab.parents().map(|crop| crop.map(|crop| crop as usize)),
        "dishes": lab.dishes.map(|extra| extra.map(|extra| extra as usize)),
        "chance": lab.chance(),
        "hint": lab.hint().map_or(0, |rarity| rarity as u8),
        "light": light.map_or(0, |outcome| grade(outcome.crop)),
        "shown": lab.shown.map(|outcome| serde_json::json!({
            "crop": outcome.crop as usize,
            "parents": outcome.parents.map(|crop| crop as usize),
            "seeds": outcome.seeds,
            "rare": outcome.rare,
            "first": outcome.first,
            "stronger": outcome.stronger,
            "line": outcome.line.describe(),
        })),
        "said": farm.message,
    })
    .to_string()
}

/// Where a strain's seed packet is on its sheet, across and down from nothing.
pub(super) fn packet(strain: usize) -> (usize, usize) {
    const BRED: [(usize, usize); Crop::COUNT - Crop::SOLD] = [
        (4, 3),
        (5, 0),
        (4, 2),
        (4, 0),
        (6, 2),
        (6, 0),
        (6, 3),
        (6, 1),
        (7, 1),
        (7, 3),
        (7, 0),
    ];
    match strain.checked_sub(Crop::SOLD) {
        Some(bred) => BRED[bred],
        None => (strain % 4, strain / 4),
    }
}

/// Where its buds are, by row and column from one: three strains to a row from the fifth, and
/// four rows under the packet for the bred ones.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(super) fn buds(strain: usize) -> (usize, usize) {
    if strain < Crop::SOLD {
        return (strain / 3 + 5, strain % 3 + 1);
    }
    let (across, down) = packet(strain);
    (down + 5, across + 1)
}

/// The place or bed beside the farmer, and what can be done there.
fn spot(farm: &Farm, position: Vec2) -> String {
    let plot = farm.plots[farm.target];
    let bed = if let Some(kit) = plot.fixture {
        if kit == Kit::Led && !farm.powered(farm.target) {
            "LED needs an adjacent battery".into()
        } else {
            kit.name().into()
        }
    } else if let Some(kind) = plot.obstacle {
        format!("{kind:?}")
    } else if plot.irrigator {
        "Irrigator".into()
    } else if let Some(cover) = plot.cover {
        cover.name().into()
    } else if let Some(crop) = plot.crop {
        let state = if plot.premium {
            "Premium".to_owned()
        } else if plot.ready() {
            "Ripe".to_owned()
        } else if plot.watered() {
            format!("Watered {}%", plot.moisture)
        } else {
            format!("Needs water {}%", plot.moisture)
        };
        format!("{} · {state}", crop.name())
    } else if plot.tilled {
        format!("Tilled soil {}%", plot.moisture)
    } else {
        "Untilled soil".into()
    };
    let bed = if plot.alive() {
        format!("{bed} · Patch of {}", farm.patch_at(farm.target))
    } else {
        bed
    };
    let bed = if plot.mulched {
        format!("{bed} · Mulched")
    } else {
        bed
    };
    if !farm.sailing && position.distance(dock_at()) < 1.25 {
        #[cfg(target_arch = "wasm32")]
        let label = format!("Boat A{}", farm.fleet.selected + 1);
        #[cfg(not(target_arch = "wasm32"))]
        let label = format!("Boat A{} · U change · L edit", farm.fleet.selected + 1);
        label
    } else if let Some(stop) = seed_stop(&farm.sites, position) {
        if stop == 0 {
            let steps = format!("{}/{}", farm.terrace.sown_count(), farm.terrace.steps());
            let action = match farm.terrace_label() {
                "Harvest buds" => "F to harvest buds".into(),
                "Collect seed" => "F to collect seed".into(),
                "Sow step" => format!("F to sow a {} step", farm.seed.name()),
                label => label.to_string(),
            };
            format!("Stone Terrace {steps} · {action}")
        } else if farm.collected_seeds[stop] {
            "Lantern Cape · Collected today".into()
        } else {
            "Lantern Cape · F to collect seed".into()
        }
    } else if near_shed(&farm.sites, position) {
        match farm.shed_label() {
            label @ ("Hang harvest" | "Collect cured") => {
                format!("Drying shed · F to {}", label.to_lowercase())
            }
            label => format!("Drying shed · {label}"),
        }
    } else if farm.near_lab(position) {
        format!("Breeding table · F · {}", farm.lab_label())
    } else if near_nursery(&farm.sites, position) {
        let trays = format!("{}/{}", farm.nursery.sown_count(), farm.nursery.trays());
        match farm.nursery_label() {
            "Sow seed" => format!("Nursery {trays} · F to sow a {} seed", farm.seed.name()),
            "Collect seeds" => format!("Nursery {trays} · F to collect seeds"),
            label => format!("Nursery {trays} · {label}"),
        }
    } else if near_pond(position) {
        let action = if farm.can < CAN {
            "refill the can"
        } else {
            "fish"
        };
        if pond::in_cove(position) {
            format!("Hidden jetty · F to {action}")
        } else {
            format!("Lily pond · F to {action}")
        }
    } else if near_tower(position) {
        "Water tower · F to refill the can".to_owned()
    } else if near_greenhouse(&farm.sites, position) {
        "Greenhouse · M for supplies".to_owned()
    } else if position.distance(stand_at()) < 1.5 {
        "M to trade or decorate".to_owned()
    } else {
        bed
    }
}

/// What the backpack holds: a sheet, the column and row on it, how many and the name.
pub(super) fn contents(
    farm: &Farm,
) -> impl Iterator<Item = (&'static str, usize, usize, u32, String)> + '_ {
    // Strain art is a 3×3 sheet in `Crop::ALL` order; everything else is on the 10×10 icon sheet.
    let strains = Crop::ALL.into_iter().enumerate().flat_map(|(i, crop)| {
        let name = crop.name();
        [
            ("buds", farm.harvest[i], name.to_string()),
            ("buds", farm.shed.cured[i], format!("Cured {name}")),
            ("pouches", farm.packed[i].bags, format!("{name} Zip-lock")),
            ("jars", farm.packed[i].jars, format!("{name} Jar")),
            ("joints", farm.joints[i], format!("{name} Joint")),
        ]
        .map(|(sheet, count, name)| (sheet, i % 3, i / 3, count, name))
    });
    let goods = [
        (0, 3, farm.fruit[0], "Apple"),
        (1, 3, farm.fruit[1], "Pear"),
        (1, 4, farm.coop.eggs, "Eggs"),
        (5, 6, farm.finds.shells, "Fan shell"),
        (6, 6, farm.finds.glass, "Sea glass"),
        (1, 2, farm.finds.kelp, "Kelp"),
        (1, 9, farm.materials.wood, "Wood"),
        (2, 9, farm.materials.stone, "Stone"),
        (3, 9, farm.materials.fiber, "Fiber"),
    ]
    .map(|(column, row, count, name)| ("icons", column, row, count, name.to_string()));
    // Fish art is a 8×6 sheet in species order. The first three also count the unweighed ones.
    let unweighed = [farm.fish, farm.waters.mackerel, farm.waters.snapper];
    let fish = SPECIES.iter().enumerate().map(move |(i, species)| {
        let count = farm.waters.basket[i] + unweighed.get(i).copied().unwrap_or(0);
        ("fish", i % 8, i / 8, count, species.name.to_string())
    });
    let seeds = Crop::ALL.into_iter().enumerate().map(|(i, crop)| {
        (
            "seeds",
            packet(i).0,
            packet(i).1,
            farm.market.seeds[i],
            format!("{} seeds", crop.name()),
        )
    });
    // Meal icons are one per way of cooking; the column names the fish.
    let dishes = farm.dishes.iter().enumerate().filter_map(|(i, dish)| {
        // One cell per kind of dish, counted.
        let same = |other: &&super::dining::Dish| other.code() == dish.code();
        (!farm.dishes[..i].iter().any(|other| same(&other))).then(|| {
            (
                "meals",
                dish.species,
                dish.code() % 2,
                farm.dishes.iter().filter(same).count() as u32,
                super::dining::dish_name(dish.method, dish.species),
            )
        })
    });
    seeds
        .chain(strains)
        .chain(fish)
        .chain(goods)
        .chain(dishes)
        .filter(|item| item.3 > 0)
}

/// The same, one `sheet|column|row|count|name|perk` line per kind for the page to draw.
fn inventory(farm: &Farm) -> String {
    contents(farm)
        .map(|(sheet, column, row, count, name)| {
            // Weed and joints also say which perk they lend.
            let perk = match sheet {
                "buds" | "joints" => Perk::of(Crop::ALL[row * 3 + column]).key(),
                _ => "",
            };
            // The bred strains have pouches of their own, and share the jars of the rest.
            let strain = row * 3 + column;
            let (column, row) = match sheet {
                "pouches" if strain >= Crop::SOLD => packet(strain),
                "jars" => (strain % Crop::SOLD % 3, strain % Crop::SOLD / 3),
                _ => (column, row),
            };
            format!("{sheet}|{column}|{row}|{count}|{name}|{perk}")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// One of the irrigator models, stood in whichever bed holds the nth irrigator.
#[derive(Component)]
pub(crate) struct Sprinkler(usize);

pub(crate) fn sprinklers(
    farm: Res<Farm>,
    mut models: Query<(&Sprinkler, &mut Transform, &mut Visibility)>,
) {
    let beds: Vec<_> = (0..farm.plots.len())
        .filter(|bed| farm.plots[*bed].irrigator)
        .collect();
    for (sprinkler, mut transform, mut visibility) in &mut models {
        let Some(&bed) = beds.get(sprinkler.0) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let at = plot_center(bed);
        transform.set_if_neq(Transform::from_xyz(at.x, 0.0, at.y).with_scale(Vec3::splat(0.45)));
        visibility.set_if_neq(Visibility::Inherited);
    }
}

/// What F would do where the farmer stands.
fn forage_label(farm: &Farm, position: Vec2) -> &'static str {
    if farm.table_near(position).is_some() {
        farm.table_label(position)
    } else if farm.by_captain(position) {
        "Play football"
    } else if farm.wild_near(position).is_some() {
        "Harvest wild plant"
    } else if let Some(stop) = seed_stop(&farm.sites, position) {
        if stop == 0 {
            farm.terrace_label()
        } else {
            "Collect seed"
        }
    } else if farm.near_lab(position) {
        farm.lab_label()
    } else if near_shed(&farm.sites, position) {
        farm.shed_label()
    } else if near_nursery(&farm.sites, position) {
        farm.nursery_label()
    } else if near_tower(position) || near_pond(position) && farm.can < CAN {
        "Refill can"
    } else if water_at(position, false).is_some() {
        "Fish"
    } else {
        "Pick fruit"
    }
}

/// Where the boat or the diver is, and how it goes, while there is a boat or a dive.
pub(super) fn voyage(
    farm: &Farm,
    helm: super::Helm,
    at: &Transform,
) -> Option<(&'static str, String)> {
    let position = horizontal(at.translation);
    if farm.is_diving() {
        let way = fishing::bearing("Ladder", position, diving::ENTRY);
        return Some(("Lantern Reef", way));
    }
    farm.sailing.then(|| {
        (
            fishing::water_at(position, true).map_or("", fishing::Water::name),
            format!(
                "{} · {}",
                helm.readout(at.rotation),
                fishing::route(position)
            ),
        )
    })
}

/// The day's three finds on the reef: which way each lies, and whether it has been taken.
pub(super) fn reef(farm: &Farm, position: Vec2) -> [(String, bool); 3] {
    let spots = diving::find_spots(farm.day);
    std::array::from_fn(|i| {
        let name = ["Shell", "Sea glass", "Kelp"][i];
        let found = farm.finds.collected[i];
        let label = if found {
            format!("{name} ✓")
        } else {
            fishing::bearing(name, position, spots[i])
        };
        (label, found)
    })
}

/// The native prompt for where the farmer stands: its name, then each thing to press, what it
/// sends and whether it can be done.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn prompts(farm: &Farm, position: Vec2) -> (String, Vec<(String, Command, bool)>) {
    use super::nursery::Action;
    let offers = offers(farm, position);
    let coins = farm.market.coins;
    let mut acts = Vec::new();
    let mut add = |text: String, command, open| acts.push((text, command, open));
    let ashore = !farm.sailing && !farm.is_diving() && !farm.is_indoors();
    if farm.at_door(position) {
        let way = if farm.is_indoors() {
            "outside"
        } else {
            "inside"
        };
        add(format!("F  Go {way}"), Command::Forage, true);
    }
    if farm.at_home_door(position) {
        add("N  End day".into(), Command::Sleep, true);
    }
    if farm.is_indoors() {
        if farm.table_near(position).is_some() {
            let label = farm.table_label(position);
            add(format!("F  {label}"), Command::Forage, true);
        }
        add("L  Decorate".into(), Command::Decorate, true);
        // The button says the rest.
        let title = farm.table_prompt(position).unwrap_or_default();
        let name = title.split(" · ").next().unwrap_or_default().to_string();
        return (name, acts);
    }
    if farm.is_diving() {
        add("V  Climb out".into(), Command::Dive, true);
    } else if farm.sailing {
        add("B  Moor boat".into(), Command::Sail, true);
    } else if position.distance(dock_at()) < 1.25 {
        add("B  Board".into(), Command::Sail, true);
        add("U  Next boat".into(), Command::NextBoat, true);
        add("L  Edit boat".into(), Command::EditBoat, true);
    } else if marina::slip_near(position, marina::boarding).is_some() {
        add("B  Board".into(), Command::Sail, true);
    }
    if ashore
        && offers.forage
        && !offers.name
        && !farm.at_door(position)
        && !near_nursery(&farm.sites, position)
    {
        let label = farm
            .order_label()
            .unwrap_or_else(|| forage_label(farm, position).to_string());
        add(format!("F  {label}"), Command::Forage, true);
    }
    if visiting_coop(farm, position) {
        let coop = farm.coop;
        let (price, feed) = (coop::CHICKEN_PRICE, coop.feed_cost());
        add(
            format!("C  Chicken / {price} coins"),
            Command::Coop(coop::CoopAction::Buy),
            coop.hens < coop::CAPACITY && coins >= price,
        );
        add(
            format!("G  Feed / {feed} coins"),
            Command::Coop(coop::CoopAction::Feed),
            feed > 0 && coins >= feed,
        );
        add(
            "H  Collect eggs".into(),
            Command::Coop(coop::CoopAction::Collect),
            coop.nest > 0,
        );
        let title = format!(
            "Coop {}/{} · Fed {} · Nest {}",
            coop.hens,
            coop::CAPACITY,
            coop.fed,
            coop.nest
        );
        return (title, acts);
    }
    if ashore && near_nursery(&farm.sites, position) {
        let nursery = farm.nursery;
        let tending = if nursery.ready {
            "F  Collect seeds".to_owned()
        } else if nursery.sown_count() == nursery.trays() {
            "Sprouting overnight".to_owned()
        } else {
            format!("F  Sow {}", farm.seed.name())
        };
        add(tending, Command::Forage, can_tend_nursery(farm));
        let (bigger, can) = farm.bigger_offer();
        add(bigger, Command::Nursery(Action::Upgrade), can);
        let roof = ROOFS[usize::from(nursery.roof)].0;
        add(
            format!("Roof: {roof}"),
            Command::Nursery(Action::Roof),
            true,
        );
        let trim = TRIMS[usize::from(nursery.trim)].0;
        add(
            format!("Frame: {trim}"),
            Command::Nursery(Action::Trim),
            true,
        );
        for (i, (name, price, _)) in ADDONS.iter().enumerate() {
            if !nursery.has(i) {
                add(
                    format!("{name} / {price} coins"),
                    Command::Nursery(Action::Addon(i)),
                    coins >= *price,
                );
            }
        }
    } else if ashore && seed_stop(&farm.sites, position) == Some(0) {
        let (label, can) = farm.step_offer();
        add(label, Command::AddStep, can);
    }
    let title = if farm.is_diving() {
        "Lantern Reef".into()
    } else if farm.sailing {
        fishing::water_at(position, true)
            .map_or("", fishing::Water::name)
            .into()
    } else if position.distance(dock_at()) < 1.25 {
        format!("Boat A{}", farm.fleet.selected + 1)
    } else if offers.name {
        spot(farm, position)
    } else {
        String::new()
    };
    (title, acts)
}

/// Which of the prompts that depend on where the farmer stands have something to offer.
#[derive(Debug)]
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
struct Offers {
    work: bool,
    forage: bool,
    /// Whether the place or bed beside the farmer is worth naming.
    name: bool,
}

fn offers(farm: &Farm, position: Vec2) -> Offers {
    let ashore = !farm.sailing && !farm.is_diving();
    let beside =
        ashore && farm.has_bed(farm.target) && position.distance(plot_center(farm.target)) < 1.0;
    let work = beside && (farm.job.is_some() || farm.use_of(farm.target).is_ok());
    let gather = seed_stop(&farm.sites, position).is_some()
        || near_shed(&farm.sites, position)
        || near_nursery(&farm.sites, position)
        || farm.near_lab(position)
        || near_tower(position)
        || near_pond(position) && farm.can < CAN;
    let tree = (0..2).any(|kind| {
        farm.yard
            .fruit_tree(kind)
            .is_some_and(|tree| position.distance(tree) < 1.24)
    });
    Offers {
        work,
        forage: farm.is_diving()
            || farm.table_near(position).is_some()
            || ashore && farm.wild_near(position).is_some()
            || farm.by_captain(position)
            || farm.order_ready()
            || farm.player_here().is_some()
            // Fishing has no button: F casts.
            || ashore && (gather || tree && water_at(position, false).is_none()),
        // The stand, greenhouse and tower prompts already say where the farmer is.
        name: beside
            || ashore
                && (seed_stop(&farm.sites, position).is_some()
                    || near_shed(&farm.sites, position)
                    || near_nursery(&farm.sites, position)
                    || farm.near_lab(position)
                    || position.distance(dock_at()) < 1.25),
    }
}

fn visiting_coop(farm: &Farm, position: Vec2) -> bool {
    !farm.sailing && !farm.shopping && coop::Coop::in_reach(position)
}

#[cfg(target_arch = "wasm32")]
fn update_web(
    day: &str,
    bed: &str,
    counts: &str,
    farm: &Farm,
    voyage: Option<&(&str, String)>,
    position: Vec2,
) {
    let at_coop = visiting_coop(farm, position);
    let at_nursery = !farm.arranging_yard()
        && !farm.sailing
        && !farm.shopping
        && near_nursery(&farm.sites, position);
    let at_terrace = !farm.arranging_yard()
        && !farm.sailing
        && !farm.shopping
        && seed_stop(&farm.sites, position) == Some(0);
    let Some(doc) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    farm.bikes.display(&doc, farm.market.coins);
    let give = farm.order_label();
    for (id, value) in [
        ("farm-day", day),
        (
            "farm-camera",
            if farm.close_view {
                "Wide view"
            } else {
                "Close view"
            },
        ),
        ("farm-bed", bed),
        (
            "farm-enter-label",
            if farm.is_indoors() {
                "Go outside"
            } else {
                "Go inside"
            },
        ),
        (
            "farm-decorate-label",
            if farm.decorating() {
                "Done"
            } else if farm.carrying_yard().is_some() {
                "Put away"
            } else if farm.arranging_yard() {
                "Done"
            } else if farm.is_indoors() {
                "Build mode"
            } else {
                "Arrange"
            },
        ),
        ("farm-work-label", farm.work_label()),
        ("seed-name", farm.seed.name()),
        ("hud-orders", &farm.order_lines()),
        ("trust-news", &farm.trust_lines()),
        (
            "farm-forage",
            &give.unwrap_or_else(|| forage_label(farm, position).to_string()),
        ),
        ("farm-stock", &farm.market.coins.to_string()),
        ("hud-coins", &farm.market.coins.to_string()),
        (
            "hud-buds",
            &farm
                .harvest
                .iter()
                .copied()
                .map(u64::from)
                .sum::<u64>()
                .to_string(),
        ),
        ("hud-water", &farm.can.to_string()),
        ("hud-quest", farm.objective()),
        ("active-quest", farm.objective()),
        ("stat-day", &farm.day.to_string()),
        ("stat-coins", &farm.market.coins.to_string()),
        ("stat-thirsty", &farm.thirsty_beds().to_string()),
        ("stat-patch", &farm.largest_patch().to_string()),
        (
            "farm-skill",
            &format!("Level {} · {}", farm.level(), farm.level_progress()),
        ),
        ("farm-message", farm.message),
        (
            "farm-boat",
            if farm.sailing {
                "Moor boat"
            } else {
                "Board boat"
            },
        ),
        (
            "farm-dive",
            if farm.is_diving() && farm.sailing {
                "Climb aboard"
            } else if farm.is_diving() {
                "Climb out"
            } else {
                "Dive"
            },
        ),
    ] {
        if let Some(element) = doc.get_element_by_id(id) {
            element.set_text_content(Some(value));
        }
    }
    let caught = farm.waters.caught.iter().filter(|n| **n > 0).count();
    let total = farm.waters.caught.len();
    if let Some(stat) = doc.get_element_by_id("fish-skill") {
        stat.set_text_content(Some(&format!(
            "Level {} · {caught}/{total} species",
            farm.fishing_level()
        )));
    }
    for (id, value, max) in [
        (
            "farm-progress",
            farm.xp,
            farm.next_level_xp().unwrap_or(farm.xp),
        ),
        (
            "fish-progress",
            // The last level fills the bar.
            farm.next_fishing_level_at()
                .map_or(1, |_| farm.landed_fish()),
            farm.next_fishing_level_at().unwrap_or(1),
        ),
    ] {
        if let Some(meter) = doc.get_element_by_id(id) {
            let _ = meter.set_attribute("max", &max.to_string());
            let _ = meter.set_attribute("value", &value.to_string());
        }
    }
    update_gear_web(&doc, farm);
    if let Some(stats) = doc.get_element_by_id("farmer-stats") {
        let growing: u32 = farm
            .plots
            .iter()
            .filter(|plot| plot.crop.is_some())
            .map(|plot| u32::from(plot.count()))
            .sum();
        stats.set_text_content(Some(&growing.to_string()));
    }
    if let Some(report) = doc.get_element_by_id("daily-report") {
        if farm.day_ending {
            let _ = report.set_attribute("data-report", &farm.day_report());
        } else {
            let _ = report.remove_attribute("data-report");
        }
    }
    if let Some(list) = doc.get_element_by_id("farm-inventory") {
        let _ = list.set_attribute("data-items", counts);
    }
    if let Some(panel) = doc.get_element_by_id("farm-water") {
        if farm.is_diving() {
            for (i, (label, found)) in reef(farm, position).into_iter().enumerate() {
                if let Some(tile) = doc.get_element_by_id(&format!("reef-{i}")) {
                    let _ = tile.set_attribute("data-found", &found.to_string());
                    tile.set_text_content(Some(&label));
                }
            }
        }
        if let Some((spot, route)) = voyage {
            let _ = panel.remove_attribute("hidden");
            if let Some(label) = doc.get_element_by_id("fish-location") {
                label.set_text_content(Some(spot));
            }
            if let Some(label) = doc.get_element_by_id("fish-route") {
                label.set_text_content(Some(route));
            }
        } else {
            let _ = panel.set_attribute("hidden", "");
        }
    }
    if let Some(root) = doc.get_element_by_id("farm-ui") {
        let _ = root.set_attribute(
            "data-diving",
            if farm.is_diving() { "true" } else { "false" },
        );
        let _ = root.set_attribute("data-tool", &farm.tool.to_string());
        let _ = root.set_attribute("data-indoors", &farm.is_indoors().to_string());
    }
    if let Some(notice) = doc.get_element_by_id("farm-save") {
        notice.set_text_content(Some(farm.save_problem));
        if farm.save_problem.is_empty() {
            let _ = notice.set_attribute("hidden", "");
        } else {
            let _ = notice.remove_attribute("hidden");
        }
    }
    let offers = offers(farm, position);
    for (id, hidden) in [
        ("work", !offers.work || farm.building.is_some()),
        ("forage", !offers.forage || at_nursery),
        ("farm-bed", !offers.name),
        (
            "visit-shop",
            position.distance(stand_at()) >= 1.5 && !near_greenhouse(&farm.sites, position),
        ),
        (
            "farm-boat",
            !farm.sailing
                && position.distance(dock_at()) >= 1.25
                && marina::slip_near(position, marina::boarding).is_none(),
        ),
        (
            "farm-next-boat",
            farm.sailing || position.distance(dock_at()) >= 1.25,
        ),
        (
            "farm-edit-boat",
            farm.sailing || position.distance(dock_at()) >= 1.25,
        ),
        // Only the way back out: V dives.
        ("farm-dive", !farm.is_diving()),
        ("farm-shop", !farm.shopping && farm.boat_preview.is_none()),
        ("farm-tools", farm.shopping || farm.boat_preview.is_some()),
        ("farm-coop", !at_coop),
        ("farm-nursery", !at_nursery),
        ("farm-bench", !farm.bench),
        ("farm-terrace", !at_terrace),
        ("farm-enter", !farm.at_door(position)),
        ("farm-sleep", !farm.at_home_door(position)),
        (
            "farm-decorate",
            (!farm.is_indoors() && !farm.arranging_yard())
                || farm.sailing
                || farm.is_diving()
                || farm.shopping,
        ),
        ("farm-decor", !farm.decorating()),
        ("farm-arrange", !farm.arranging_yard() || farm.is_indoors()),
        (
            "farm-build-tools",
            farm.is_indoors()
                || farm.sailing
                || farm.is_diving()
                || farm.shopping
                || farm.boat_preview.is_some()
                || farm.arranging_yard(),
        ),
    ] {
        // Three of the prompts are known by the action they send.
        let element = doc.get_element_by_id(id).or_else(|| {
            doc.query_selector(&format!("#farm-ui .prompts [data-action={id}]"))
                .ok()
                .flatten()
        });
        if let Some(element) = element {
            if hidden {
                let _ = element.set_attribute("hidden", "");
            } else {
                let _ = element.remove_attribute("hidden");
            }
        }
    }
    if at_coop {
        update_coop_web(&doc, farm);
    }
    if at_nursery {
        update_nursery_web(&doc, farm);
    }
    if farm.bench
        && let Some(bench) = doc.get_element_by_id("farm-bench")
    {
        let _ = bench.set_attribute("data-state", &bench_state(farm));
    }
    if at_terrace {
        if let Some(label) = doc.get_element_by_id("terrace-heading") {
            label.set_text_content(Some(&format!(
                "Terrace steps {}/{} sown · Farm level {}",
                farm.terrace.sown_count(),
                farm.terrace.steps(),
                farm.level()
            )));
        }
        if let Some(button) = doc.get_element_by_id("terrace-upgrade") {
            let (label, can) = farm.step_offer();
            button.set_text_content(Some(&label));
            set_disabled(&button, !can);
        }
    }
    farm.decor_web(&doc);
    farm.yard_web(&doc);
    farm.build_web(&doc);
    if farm.shopping || farm.boat_preview.is_some() {
        farm.shop_web(&doc);
    }
    if farm.shopping {
        if let Some(shop) = doc.get_element_by_id("farm-shop") {
            let _ = shop.set_attribute("data-strain", &farm.packing.to_string());
            let _ = shop.set_attribute(
                "data-supplies",
                if farm.buying_supplies {
                    "true"
                } else {
                    "false"
                },
            );
        }
        let i = farm.packing;
        for (id, count) in [
            ("stock-joints", farm.joints[i]),
            ("stock-bags", farm.packed[i].bags),
            ("stock-jars", farm.packed[i].jars),
        ] {
            if let Some(label) = doc.get_element_by_id(id) {
                label.set_text_content(Some(&count.to_string()));
            }
        }
        if let Some(button) = doc.get_element_by_id("roll-product") {
            set_disabled(
                &button,
                (farm.harvest[i] == 0 && farm.shed.cured[i] == 0) || farm.joints[i] == u32::MAX,
            );
        }
        if let Some(button) = doc.get_element_by_id("sell-products") {
            let value = farm.product_value();
            button.set_text_content(Some(&format!("Sell products · {value} coins")));
            set_disabled(
                &button,
                value == 0 || u64::from(farm.market.coins) + value > u64::from(u32::MAX),
            );
        }

        if let Some(button) = doc.get_element_by_id("next-strain") {
            button.set_text_content(Some(&format!(
                "{} · {} loose →",
                Crop::ALL[i].name(),
                farm.harvest[i]
            )));
        }
        for (id, label, package) in [
            ("pack-bag", "Pack", Package::Bag),
            ("pack-jar", "Jar", Package::Jar),
        ] {
            if let Some(button) = doc.get_element_by_id(id) {
                let n = package.plants();
                let price = package.price(farm.plant_price(i));
                button.set_text_content(Some(&format!("{label} · {price} coins")));
                set_disabled(&button, farm.harvest[i] < n);
            }
        }
        for (index, price) in super::strain::all()
            .iter()
            .map(|strain| strain.seed_price)
            .enumerate()
        {
            if let Some(label) = doc.get_element_by_id(&format!("seed-price-{index}")) {
                label.set_text_content(Some(&format!("{price} coins")));
            }
            if let Some(button) = doc.get_element_by_id(&format!("buy-seed-{index}")) {
                set_disabled(
                    &button,
                    farm.market.coins < price || farm.market.seeds[index] == u32::MAX,
                );
            }
        }
        if let Some(button) = doc.get_element_by_id("buy-planter") {
            let gone = farm.planters_gone != 0;
            let built = farm.planters >= PLANTERS && !gone;
            let label = if built {
                "All planter beds built".into()
            } else if gone {
                "Put planter bed back".into()
            } else {
                format!("Planter bed · {PLANTER_PRICE} coins")
            };
            button.set_text_content(Some(&label));
            set_disabled(&button, built || !gone && farm.market.coins < PLANTER_PRICE);
        }
        for (id, cover, price) in [
            ("buy-flowers", Cover::Flowers, FLOWER_PRICE),
            ("buy-hedge", Cover::Hedge, HEDGE_PRICE),
        ] {
            if let Some(button) = doc.get_element_by_id(id) {
                button.set_text_content(Some(&format!("{} · {price} coins", cover.name())));
                set_disabled(&button, farm.market.coins < price);
            }
        }
        if let Some(button) = doc.get_element_by_id("buy-irrigator") {
            button.set_text_content(Some(&format!("Irrigator · {IRRIGATOR_PRICE} coins")));
            set_disabled(&button, farm.market.coins < IRRIGATOR_PRICE);
        }
        if let Some(button) = doc.get_element_by_id("sell-basket") {
            let value = farm.basket_value();
            button.set_text_content(Some(&format!("Sell basket · {value} coins")));
            set_disabled(
                &button,
                value == 0 || u64::from(farm.market.coins) + value > u64::from(u32::MAX),
            );
        }
    }
    for (index, seeds) in farm.market.seeds.into_iter().enumerate() {
        if let Some(label) = doc.get_element_by_id(&format!("seed-count-{index}")) {
            label.set_text_content(Some(&seeds.to_string()));
        }
    }
    for i in 0..Tool::ALL.len() {
        if let Some(button) = doc.get_element_by_id(&format!("tool-{i}")) {
            let held = if i == farm.tool { "true" } else { "false" };
            let _ = button.set_attribute("aria-pressed", held);
        }
    }
    if let Some(label) = doc.get_element_by_id("irrigator-count") {
        label.set_text_content(Some(&farm.irrigators.to_string()));
    }
    if let Some(label) = doc.get_element_by_id("flower-count") {
        label.set_text_content(Some(&farm.flowers.to_string()));
    }
    if let Some(label) = doc.get_element_by_id("hedge-count") {
        label.set_text_content(Some(&farm.hedges.to_string()));
    }
    if let Some(label) = doc.get_element_by_id("kelp-count") {
        label.set_text_content(Some(&farm.mulch_stock().to_string()));
    }
    let bred = Crop::ALL
        .into_iter()
        .skip(Crop::SOLD)
        .map(|crop| (Tool::Seed(crop), farm.market.seeds[crop as usize]));
    for (tool, stock) in [
        (Tool::Irrigator, u32::from(farm.irrigators)),
        (Tool::Mulch, farm.mulch_stock()),
        (Tool::Flowers, u32::from(farm.flowers)),
        (Tool::Hedge, u32::from(farm.hedges)),
    ]
    .into_iter()
    .chain(bred)
    {
        if let Some(slot) = doc.get_element_by_id(&format!("tool-{}", Tool::index(tool))) {
            let _ = if stock == 0 {
                slot.set_attribute("hidden", "")
            } else {
                slot.remove_attribute("hidden")
            };
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn update_web(_: &str, _: &str, _: &str, _: &Farm, _: Option<&(&str, String)>, _: Vec2) {}

#[cfg(target_arch = "wasm32")]
fn update_nursery_web(doc: &web_sys::Document, farm: &Farm) {
    let nursery = farm.nursery;
    if let Some(label) = doc.get_element_by_id("nursery-heading") {
        label.set_text_content(Some("Nursery"));
    }
    if let Some(label) = doc.get_element_by_id("nursery-capacity") {
        label.set_text_content(Some(&format!(
            "{}/{} trays planted",
            nursery.sown_count(),
            nursery.trays()
        )));
    }
    for (i, crop) in std::iter::once(nursery.sown)
        .chain(nursery.extra)
        .enumerate()
    {
        let Some(tray) = doc.get_element_by_id(&format!("nursery-tray-{i}")) else {
            continue;
        };
        let _ = if i < nursery.trays() {
            tray.remove_attribute("hidden")
        } else {
            tray.set_attribute("hidden", "")
        };
        let image = crop.map_or_else(
            || "assets/farm/ui/paper/tile.webp".to_owned(),
            |crop| {
                let (col, row) = packet(crop as usize);
                format!(
                    "assets/farm/items/kush-rarity/r{:02}-c{:02}.png",
                    row + 1,
                    col + 1
                )
            },
        );
        if let Ok(Some(img)) = tray.query_selector("img") {
            let _ = img.set_attribute("src", &image);
        }
        if let Ok(Some(name)) = tray.query_selector("strong") {
            name.set_text_content(Some(crop.map_or("Empty", Crop::name)));
        }
        if let Ok(Some(state)) = tray.query_selector("span") {
            state.set_text_content(Some(if crop.is_none() {
                ""
            } else if nursery.ready {
                "Ready · 3 seeds"
            } else {
                "Tomorrow"
            }));
        }
    }
    if let Some(button) = doc.get_element_by_id("nursery-tend") {
        let label = if nursery.ready {
            "Collect seeds".to_owned()
        } else if nursery.sown_count() == nursery.trays() {
            "Sprouting overnight".to_owned()
        } else {
            format!("Sow {}", farm.seed.name())
        };
        button.set_text_content(Some(&label));
        set_disabled(&button, !can_tend_nursery(farm));
    }
    let (bigger, can) = farm.bigger_offer();
    let paint = [
        (
            "nursery-roof",
            format!("Roof: {}", ROOFS[usize::from(nursery.roof)].0),
            false,
        ),
        (
            "nursery-trim",
            format!("Frame: {}", TRIMS[usize::from(nursery.trim)].0),
            false,
        ),
        ("nursery-upgrade", bigger, !can),
    ];
    let addons = ADDONS.iter().enumerate().map(|(i, (name, price, _))| {
        let owned = nursery.has(i);
        let label = if owned {
            format!("{name} added")
        } else {
            format!("{name} · {price} coins")
        };
        let id = ["nursery-addon-0", "nursery-addon-1", "nursery-addon-2"][i];
        (id, label, owned || farm.market.coins < *price)
    });
    for (id, label, disabled) in paint.into_iter().chain(addons) {
        if let Some(button) = doc.get_element_by_id(id) {
            button.set_text_content(Some(&label));
            set_disabled(&button, disabled);
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn update_coop_web(doc: &web_sys::Document, farm: &Farm) {
    let coop = farm.coop;
    if let Some(label) = doc.get_element_by_id("coop-heading") {
        label.set_text_content(Some(&format!(
            "Coop {}/{} · Fed {} · Nest {}",
            coop.hens,
            coop::CAPACITY,
            coop.fed,
            coop.nest
        )));
    }
    let feed = coop.feed_cost();
    for (id, label, disabled) in [
        (
            "buy-chicken",
            format!("Buy chicken · {} coins", coop::CHICKEN_PRICE),
            coop.hens == coop::CAPACITY || farm.market.coins < coop::CHICKEN_PRICE,
        ),
        (
            "feed-chickens",
            if feed == 0 {
                "Feed chickens".into()
            } else {
                format!(
                    "Feed chickens · {feed} coin{}",
                    if feed == 1 { "" } else { "s" }
                )
            },
            feed == 0 || farm.market.coins < feed,
        ),
        (
            "collect-eggs",
            "Collect eggs".into(),
            coop.nest == 0 || coop.eggs.checked_add(coop.nest).is_none(),
        ),
    ] {
        if let Some(button) = doc.get_element_by_id(id) {
            button.set_text_content(Some(&label));
            set_disabled(&button, disabled);
        }
    }
}

/// The tool cards on the Skills tab.
#[cfg(target_arch = "wasm32")]
fn update_gear_web(doc: &web_sys::Document, farm: &Farm) {
    use super::skills::{Kind, TIERS};

    for kind in Kind::ALL {
        let key = kind.key();
        let tier = farm.gear.tier(kind);
        let offer = farm.offer(kind);
        let name = format!("{} {key}", TIERS[tier]);
        if let Some(art) = doc.get_element_by_id(&format!("gear-{key}-art")) {
            // The atlas runs wood, copper, steel, iron along each tool's row.
            let (row, first) = match kind {
                Kind::Hoe => (3, 1),
                Kind::Can => (3, 5),
                Kind::Basket => (4, 5),
                Kind::Rod => (6, 5),
            };
            let _ = art.set_attribute(
                "src",
                &format!("assets/farm/items/tools/r{row:02}-c{:02}.png", first + tier),
            );
            let _ = art.set_attribute("data-tier", &tier.to_string());
            let _ = art.set_attribute("alt", &name);
        }
        if let Some(change) = doc.get_element_by_id(&format!("gear-{key}-change")) {
            change.set_text_content(Some(&offer.change));
        }
        if let Some(button) = doc.get_element_by_id(&format!("gear-{key}-buy")) {
            button.set_text_content(Some(&offer.price));
            let coins = offer.price.parse::<u32>().is_ok();
            let _ = button.set_attribute("data-coins", &coins.to_string());
            let label = if coins {
                format!("Upgrade {name} for {} coins: {}", offer.price, offer.change)
            } else if tier == 3 {
                format!("{name} is fully upgraded")
            } else {
                format!("Upgrading {name} needs {}", offer.price)
            };
            let _ = button.set_attribute("aria-label", &label);
            set_disabled(&button, !offer.open);
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn set_disabled(button: &web_sys::Element, disabled: bool) {
    if disabled {
        let _ = button.set_attribute("disabled", "");
    } else {
        let _ = button.remove_attribute("disabled");
    }
}

#[derive(Component)]
pub(crate) struct Rider;

type RiderOnly = (With<Rider>, Without<Player>, Without<Boat>);

/// The rungs did not shrink with the farmer, so on the ladder they are drawn this much higher:
/// their feet then pass each rung as far above it as below.
const RUNG_LIFT: f32 = 0.33 * (1.0 - crate::character::SIZE);

/// Keep navigation flat while the visible rig sits in the hull's local frame.
pub(crate) fn ride_deck(
    farm: Res<Farm>,
    boats: Query<&Transform, (With<Boat>, Without<Player>)>,
    players: Query<(&Transform, &Player)>,
    mut riders: Query<&mut Transform, RiderOnly>,
) {
    let Ok(mut rider) = riders.single_mut() else {
        return;
    };
    let pose = if farm.sailing
        && farm.dive.is_none()
        && let (Ok(boat), Ok((player, _))) = (boats.single(), players.single())
    {
        let inverse = player.rotation.inverse();
        Transform::from_translation(
            inverse * (boat.transform_point(Vec3::new(-0.12, 0.39, -0.12)) - player.translation),
        )
        .with_rotation(
            // The angler turns to face the throw; the hull keeps its heading.
            farm.cast_toward().map_or(inverse * boat.rotation, |way| {
                inverse * Quat::from_rotation_y(way.x.atan2(way.y))
            }),
        )
    } else if let Ok((at, player)) = players.single()
        && player.climbing().is_some()
    {
        Transform::from_xyz(0.0, RUNG_LIFT * super::ladder_grip(at.translation.y), 0.0)
    } else {
        Transform::IDENTITY
    };
    rider.set_if_neq(pose.with_scale(Vec3::splat(crate::character::SIZE)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tending_requires_seed_stock_or_ready_trays() {
        let mut farm = Farm::default();
        farm.market.seeds.fill(0);
        assert!(!can_tend_nursery(&farm));
        farm.market.seeds[farm.seed as usize] = 1;
        assert!(can_tend_nursery(&farm));
        farm.nursery.sown = Some(farm.seed);
        assert!(!can_tend_nursery(&farm));
        farm.nursery.ready = true;
        farm.market.seeds.fill(0);
        assert!(can_tend_nursery(&farm));
        farm.tend_nursery();
        assert_eq!(farm.market.seeds[farm.seed as usize], 3);
        assert_eq!(farm.nursery.sown_count(), 0);
    }

    #[test]
    fn seat_inherits_the_hull_pose_and_releases_on_landing() {
        let mut app = App::new();
        app.insert_resource(Farm {
            sailing: true,
            ..default()
        })
        .add_systems(Update, ride_deck);
        let player = Transform::from_xyz(8., 0., 1.).with_rotation(Quat::from_rotation_y(1.2));
        let boat = Transform::from_xyz(8., 0.08, 1.).with_rotation(
            Quat::from_rotation_x(-0.09) * player.rotation * Quat::from_rotation_z(0.16),
        );
        app.world_mut().spawn((Boat, boat));
        app.world_mut().spawn((Player::default(), player));
        let rider = app.world_mut().spawn((Rider, Transform::IDENTITY)).id();
        app.update();
        let world = player * *app.world().get::<Transform>(rider).unwrap();
        assert!(
            world
                .translation
                .abs_diff_eq(boat.transform_point(Vec3::new(-0.12, 0.39, -0.12)), 0.0001)
        );
        assert!(world.rotation.abs_diff_eq(boat.rotation, 0.0001));
        app.world_mut().resource_mut::<Farm>().sailing = false;
        app.update();
        assert_eq!(
            *app.world().get::<Transform>(rider).unwrap(),
            Transform::from_scale(Vec3::splat(crate::character::SIZE))
        );
    }

    #[test]
    fn farmer_is_lifted_to_the_rungs_only_while_climbing() {
        let mut app = App::new();
        app.init_resource::<Farm>().add_systems(Update, ride_deck);
        let mut player = Player::default();
        player.climb(true);
        let farmer = app.world_mut().spawn((player, Transform::IDENTITY)).id();
        let rider = app.world_mut().spawn((Rider, Transform::IDENTITY)).id();
        let mut lift = |height: f32| {
            app.world_mut()
                .get_mut::<Transform>(farmer)
                .unwrap()
                .translation
                .y = height;
            app.update();
            app.world().get::<Transform>(rider).unwrap().translation
        };
        // No jump on stepping on, then the whole lift all the way up.
        assert_eq!(lift(0.0), Vec3::ZERO);
        assert_eq!(lift(1.0), Vec3::Y * RUNG_LIFT);
        assert_eq!(lift(2.5), Vec3::Y * RUNG_LIFT);
        app.world_mut().entity_mut(farmer).insert(Player::default());
        app.update();
        assert_eq!(
            *app.world().get::<Transform>(rider).unwrap(),
            Transform::from_scale(Vec3::splat(crate::character::SIZE))
        );
    }

    #[test]
    fn backpack_lists_only_what_is_held_with_its_art() {
        let mut farm = Farm::default();
        farm.market.seeds.fill(0);
        assert_eq!(inventory(&farm), "");
        farm.market.seeds[7] = 2;
        assert_eq!(
            inventory(&farm),
            format!("seeds|3|1|2|{} seeds|", Crop::ALL[7].name())
        );
        farm.market.seeds[7] = 0;
        farm.harvest[4] = 3;
        farm.packed[4].jars = 1;
        farm.coop.eggs = 2;
        farm.finds.glass = 1;
        let name = Crop::ALL[4].name();
        assert_eq!(
            inventory(&farm),
            format!(
                "buds|1|1|3|{name}|speed\njars|1|1|1|{name} Jar|\nicons|1|4|2|Eggs|\nicons|6|6|1|Sea glass|"
            )
        );
    }

    #[test]
    fn the_page_has_a_picture_for_everything_on_the_breeding_table() {
        let mut farm = Farm::default();
        farm.open_bench();
        let state: serde_json::Value = serde_json::from_str(&bench_state(&farm)).unwrap();
        assert_eq!(state["phase"], "open");
        for strain in state["strains"].as_array().unwrap() {
            let [across, down] = [0, 1].map(|i| strain[3][i].as_u64().unwrap() + 1);
            for path in [
                format!("breeding/{}.webp", strain[0].as_str().unwrap()),
                format!("items/kush-rarity/r{down:02}-c{across:02}.png"),
            ] {
                assert!(
                    std::path::Path::new("assets/farm").join(&path).exists(),
                    "{path}"
                );
            }
        }
    }
}
