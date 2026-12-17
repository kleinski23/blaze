//! The reef under Lantern Shoal, set well away from the farm so nothing of it shows.
//! Its models come from `scripts/model-reef.py`.

use std::f32::consts::{PI, TAU};

use bevy::{gltf::GltfAssetLabel, light::NotShadowCaster, prelude::*};

use super::{
    Farm, Unpainted,
    diving::{AWAY, FLOOR, SURFACE, find_spots},
    reef_life::{
        Anemone, CLAM, ClamLid, Crab, Fish, Flipper, Frond, Froth, Glide, Idle, Jelly, Sparkle,
        Splash, Surge, Tail, Turtle,
    },
    scenery::Layer,
    undersea::{self, Overhead, Sea, Skin},
};

const CENTER: Vec2 = Vec2::new(AWAY + 16.0, 0.7);

/// How a model catches the light: shine, glow, and which surface to texture it with.
const STONE: Vec3 = Vec3::new(0.0, 0.0, 1.0);
const CORAL: Vec3 = Vec3::new(0.04, 0.0, 2.0);
const LEAF: Vec3 = Vec3::new(0.08, 0.02, 3.0);
const WET: Vec3 = Vec3::new(0.30, 0.02, 0.0);

fn scatter(seed: usize, salt: f32) -> f32 {
    ((seed as f32 * 12.9898 + salt).sin() * 43_758.547)
        .fract()
        .abs()
}

fn horizontal(at: Vec3) -> Vec2 {
    Vec2::new(at.x, at.z)
}

/// Stands `model` on the sand at `at`, turned and sized.
fn stood(at: Vec2, turn: f32, size: f32) -> Transform {
    Transform::from_xyz(at.x, FLOOR - 0.02, at.y)
        .with_rotation(Quat::from_rotation_y(turn))
        .with_scale(Vec3::splat(size))
}

/// Loads each model and skin once, however often it is placed.
struct Kit<'a> {
    assets: &'a AssetServer,
    reef: Entity,
    skins: &'a mut Assets<Skin>,
    made: Vec<(Vec4, Vec3, Handle<Skin>)>,
}

impl Kit<'_> {
    fn skin(&mut self, tint: Vec4, look: Vec3) -> Handle<Skin> {
        if let Some((.., skin)) = self.made.iter().find(|m| m.0 == tint && m.1 == look) {
            return skin.clone();
        }
        let skin = self.skins.add(Skin {
            tint,
            look: look.extend(FLOOR),
        });
        self.made.push((tint, look, skin.clone()));
        skin
    }

    fn place(
        &mut self,
        commands: &mut Commands,
        parent: Entity,
        model: &str,
        look: Vec3,
        place: Transform,
    ) -> Entity {
        self.tinted(commands, parent, model, Vec4::ONE, look, place)
    }

    fn tinted(
        &mut self,
        commands: &mut Commands,
        parent: Entity,
        model: &str,
        tint: Vec4,
        look: Vec3,
        place: Transform,
    ) -> Entity {
        let mesh: Handle<Mesh> = self.assets.load(
            GltfAssetLabel::Primitive {
                mesh: 0,
                primitive: 0,
            }
            .from_asset(format!("farm/reef/{model}.glb")),
        );
        let mut placed = commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(self.skin(tint, look)),
            place,
            NotShadowCaster,
            ChildOf(parent),
        ));
        // Whatever bends, standing on the reef itself, leans with the swell.
        let give = match model {
            "coral-fan" => 0.07,
            "sea-whip" => 0.12,
            _ if look == LEAF => 0.16,
            _ => 0.0,
        };
        if parent == self.reef && give > 0.0 {
            placed.insert(Surge {
                rest: place.rotation,
                at: horizontal(place.translation),
                give,
            });
        }
        placed.id()
    }
}

/// A group under `parent`.
fn group(commands: &mut Commands, parent: Entity, place: Transform) -> Entity {
    commands
        .spawn((place, Visibility::Inherited, ChildOf(parent)))
        .id()
}

// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
pub(super) fn reef(
    farm: Res<Farm>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut skins: ResMut<Assets<Skin>>,
    mut seas: ResMut<Assets<Sea>>,
) {
    let root = |commands: &mut Commands, layer: Layer| {
        commands
            .spawn((layer, Transform::IDENTITY, Visibility::Inherited, Unpainted))
            .id()
    };
    let reef = root(&mut commands, Layer::Reef);
    let overhead = root(&mut commands, Layer::Ladder);
    commands.entity(overhead).insert(Overhead);
    undersea::water(
        &mut commands,
        &mut meshes,
        &mut seas,
        reef,
        overhead,
        CENTER,
    );

    commands.insert_resource(Froth {
        mesh: meshes.add(Sphere::new(0.5).mesh().uv(12, 9)),
        glass: materials.add(StandardMaterial {
            base_color: Color::srgba(0.80, 0.97, 1.0, 0.35),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
    });
    commands.insert_resource(Splash::default());

    let kit = &mut Kit {
        assets: &assets,
        reef,
        skins: &mut skins,
        made: Vec::new(),
    };
    seabed(&mut commands, kit, reef);
    outcrops(&mut commands, kit, reef);
    landmarks(&mut commands, kit, reef);
    fish(&mut commands, kit, reef);
    creatures(&mut commands, kit, reef);
    neighbours(&mut commands, kit, reef);
    clam(&mut commands, kit, reef);
    finds(&mut commands, kit, reef, farm.day, farm.finds.collected);
    jellies(&mut commands, kit, reef);
    line(&mut commands, kit, &mut meshes, &mut materials, overhead);
}

/// A strand of kelp `lengths` segments tall.
fn kelp(commands: &mut Commands, kit: &mut Kit, reef: Entity, at: Vec2, seed: usize) {
    let size = 0.85 + scatter(seed, 1.0) * 0.45;
    let mut parent = group(commands, reef, stood(at, 0.0, size));
    let model = if seed.is_multiple_of(3) {
        "kelp-b"
    } else {
        "kelp-a"
    };
    for n in 0..3 + seed % 4 {
        let lift = if n == 0 { 0.0 } else { 0.31 };
        let joint = group(commands, parent, Transform::from_xyz(0.0, lift, 0.0));
        commands.entity(joint).insert(Frond {
            foot: at,
            phase: n as f32 * 0.35,
        });
        let turn = Quat::from_rotation_y(scatter(seed * 11 + n, 2.0) * TAU);
        kit.place(commands, joint, model, LEAF, Transform::from_rotation(turn));
        parent = joint;
    }
}

fn anemone(commands: &mut Commands, kit: &mut Kit, reef: Entity, at: Vec2, size: f32) {
    let root = group(commands, reef, stood(at, at.x * 3.0, size));
    let crown = group(commands, root, Transform::IDENTITY);
    commands.entity(crown).insert(Anemone(at));
    let tint = [
        Vec4::ONE,
        Vec4::new(0.75, 1.1, 1.3, 1.0),
        Vec4::new(1.1, 0.8, 1.5, 1.0),
    ][(at.y.abs() * 5.0) as usize % 3];
    kit.tinted(commands, crown, "anemone", tint, LEAF, Transform::IDENTITY);
}

/// Small growth scattered over the whole bed; the tall things keep to the far side.
fn seabed(commands: &mut Commands, kit: &mut Kit, reef: Entity) {
    const STEP: f32 = 1.35;
    for row in 0..20 {
        for col in 0..20 {
            let seed = row * 20 + col;
            let jitter = Vec2::new(scatter(seed, 3.0), scatter(seed, 4.0)) - 0.5;
            let from = (Vec2::new(col as f32, row as f32) - 9.5 + jitter * 0.8) * STEP;
            let at = CENTER + from;
            let open = from.x.abs() < 3.2 && from.y > -3.2 && from.y < 3.8;
            // The camera looks toward -x and -z.
            let behind = from.x * -0.47 + from.y * -0.88;
            let turn = scatter(seed, 5.0) * TAU;
            let size = 0.75 + scatter(seed, 6.0) * 0.5;
            let pick = scatter(seed, 7.0);
            // Which model, and how big beside the usual.
            let (model, look, scale) = if open {
                // The swimming ground stays low and sparse.
                match (pick * 100.0) as u32 {
                    0..6 => ("seagrass", LEAF, 0.7),
                    6..9 => ("starfish", WET, 0.8),
                    9..11 => ("urchin", WET, 0.7),
                    11..16 => ("rock-b", STONE, 0.22),
                    16..18 => ("conch", WET, 0.8),
                    18..20 => ("cucumber", WET, 0.8),
                    20..22 => ("algae-red", LEAF, 0.6),
                    _ => continue,
                }
            } else {
                match (pick * 100.0) as u32 {
                    0..14 => ("seagrass", LEAF, 1.0),
                    14..20 => ("ulva", LEAF, 1.0),
                    20..25 => ("algae-red", LEAF, 1.1),
                    25..30 => ("rock-a", STONE, 0.8),
                    30..34 => ("rock-c", STONE, 0.6),
                    34..36 => ("starfish", WET, 1.0),
                    36..38 => ("urchin", WET, 1.0),
                    38..40 => ("cucumber", WET, 1.0),
                    40..42 => ("conch", WET, 1.0),
                    42..60 if behind > 3.0 => {
                        kelp(commands, kit, reef, at, seed);
                        continue;
                    }
                    60..64 if behind > 0.0 => ("sea-whip", CORAL, 1.0),
                    64..66 => ("coral-brain", CORAL, 0.8),
                    66..70 => ("coral-staghorn", CORAL, 1.0),
                    70..73 => ("coral-pillar", CORAL, 1.0),
                    73..75 => ("sponge-barrel", CORAL, 0.75),
                    75..78 => ("coral-lettuce", CORAL, 1.0),
                    78..80 => ("coral-red", CORAL, 0.8),
                    80..82 => ("coral-gold", CORAL, 0.8),
                    _ => continue,
                }
            };
            kit.place(commands, reef, model, look, stood(at, turn, size * scale));
        }
    }
}

/// Rocks crowded with coral, each a little garden.
fn outcrops(commands: &mut Commands, kit: &mut Kit, reef: Entity) {
    // Offsets from the middle of the reef, and the size of each.
    let spots: [(f32, f32, f32); 15] = [
        (-4.0, -1.8, 1.3),
        (-2.6, -3.9, 1.1),
        (0.4, -4.3, 1.4),
        (3.4, -3.5, 1.1),
        (4.5, -0.8, 1.0),
        (-4.3, 1.6, 1.0),
        (-3.6, 4.3, 0.8),
        (3.9, 2.5, 0.8),
        (1.5, 4.9, 0.75),
        (-6.3, -4.6, 1.5),
        (2.4, -6.6, 1.6),
        (-7.0, 0.4, 1.3),
        (6.6, -3.6, 1.2),
        (-2.2, -0.9, 0.55),
        (1.9, 1.4, 0.5),
    ];
    for (i, (x, z, size)) in spots.into_iter().enumerate() {
        let at = CENTER + Vec2::new(x, z);
        let rock = ["rock-a", "rock-c", "rock-b"][i % 3];
        kit.place(
            commands,
            reef,
            rock,
            STONE,
            stood(at, i as f32 * 2.1, size * 0.85),
        );
        // Around the rock, mostly on the side that faces the camera.
        for n in 0..5 {
            let seed = i * 7 + n;
            let angle = -0.9 + n as f32 * 0.95 + scatter(seed, 8.0) * 0.5;
            let reach = size * (0.42 + scatter(seed, 9.0) * 0.28);
            let near = at + Vec2::new(angle.cos(), angle.sin()) * reach;
            let turn = scatter(seed, 10.0) * 0.8 - 0.4;
            let grown = size * (0.6 + scatter(seed, 11.0) * 0.35);
            let (model, scale) = match (i * 3 + n) % 11 {
                0 => ("coral-red", 1.0),
                1 => {
                    anemone(commands, kit, reef, near, grown * 0.85);
                    continue;
                }
                2 => ("coral-table", 1.0),
                3 => ("sponge", 1.0),
                4 => ("coral-gold", 1.0),
                5 => ("coral-brain", 0.8),
                6 => ("coral-staghorn", 1.1),
                7 => ("coral-pillar", 1.0),
                8 => ("coral-lettuce", 1.0),
                9 => ("sponge-barrel", 0.8),
                _ => {
                    // Fans face the viewer, rooted on the rock.
                    let mut fan = stood(at, 0.45 + turn, grown);
                    fan.translation.y += size * 0.45;
                    kit.place(commands, reef, "coral-fan", CORAL, fan);
                    continue;
                }
            };
            kit.place(
                commands,
                reef,
                model,
                CORAL,
                stood(near, turn, grown * scale),
            );
        }
    }
}

/// The old wreck and the jars it spilled.
fn landmarks(commands: &mut Commands, kit: &mut Kit, reef: Entity) {
    let wreck = CENTER + Vec2::new(-6.0, -3.6);
    kit.place(commands, reef, "wreck", STONE, stood(wreck, 0.75, 1.5));
    for (x, z, turn, tip) in [
        (-3.5, -2.0, 0.3, 1.45),
        (-3.9, -1.3, 2.0, 0.15),
        (4.2, 0.9, 4.0, 1.35),
    ] {
        let mut jar = stood(CENTER + Vec2::new(x, z), turn, 0.85);
        jar.rotation *= Quat::from_rotation_z(tip);
        jar.translation.y += tip * 0.08;
        kit.place(commands, reef, "amphora", STONE, jar);
    }
}

/// Schools and loners.
fn fish(commands: &mut Commands, kit: &mut Kit, reef: Entity) {
    // Middle of the circle, its radii, speed, size, how many, and which fish.
    let schools = [
        ((14.0, 1.2, -1.0), (1.7, 1.2), 0.55, 0.62, 9, "fish-damsel"),
        ((17.8, 1.8, 0.3), (1.9, 1.5), -0.42, 0.55, 8, "fish-damsel"),
        ((15.6, 0.6, 1.9), (2.4, 0.9), 0.30, 0.85, 4, "fish-clown"),
        ((16.3, 1.3, -1.4), (2.8, 1.4), 0.24, 0.90, 4, "fish-tang"),
        ((16.5, 2.0, -0.4), (4.0, 1.8), -0.17, 1.15, 2, "fish-angel"),
        (
            (13.6, 0.8, 1.6),
            (1.4, 1.1),
            -0.34,
            0.75,
            4,
            "fish-butterfly",
        ),
        ((18.4, 1.0, -2.2), (2.2, 1.3), 0.20, 1.00, 5, "fish-snapper"),
    ];
    for (school, ((x, height, z), (rx, rz), speed, size, count, model)) in
        schools.into_iter().enumerate()
    {
        for n in 0..count {
            let seed = school * 31 + n;
            let spread = Vec3::new(
                scatter(seed, 11.0) - 0.5,
                scatter(seed, 12.0) - 0.5,
                scatter(seed, 13.0) - 0.5,
            );
            let center = Vec3::new(AWAY + x, FLOOR + height, z) + spread * 1.3;
            let phase = school as f32 * 2.0 + scatter(seed, 14.0) * 1.4;
            let size = size * (0.85 + scatter(seed, 15.0) * 0.3);
            let root = group(
                commands,
                reef,
                Transform::from_translation(center).with_scale(Vec3::splat(size)),
            );
            commands.entity(root).insert(Fish {
                center,
                radius: Vec2::new(rx, rz),
                speed,
                phase,
                fright: Vec3::ZERO,
            });
            kit.place(commands, root, model, WET, Transform::IDENTITY);
            let tail = group(commands, root, Transform::from_xyz(0.0, 0.0, -0.21));
            commands.entity(tail).insert(Tail(phase * 5.0));
            kit.place(
                commands,
                tail,
                &format!("{model}-tail"),
                WET,
                Transform::IDENTITY,
            );
        }
    }
}

fn creatures(commands: &mut Commands, kit: &mut Kit, reef: Entity) {
    let turtle = group(commands, reef, Transform::IDENTITY);
    commands.entity(turtle).insert(Turtle);
    kit.place(commands, turtle, "turtle", WET, Transform::IDENTITY);
    for (side, z, model) in [
        (-1.0, 0.24, "turtle-flipper"),
        (1.0, 0.24, "turtle-flipper"),
        (-1.0, -0.36, "turtle-paddle"),
        (1.0, -0.36, "turtle-paddle"),
    ] {
        let joint = group(commands, turtle, Transform::from_xyz(0.30 * side, 0.05, z));
        commands.entity(joint).insert(Flipper(side));
        let mirrored = Transform::from_scale(Vec3::new(side, 1.0, 1.0));
        kit.place(commands, joint, model, WET, mirrored);
    }

    for (i, (x, z)) in [(13.9, 2.7), (17.6, -0.1), (15.2, -1.2)]
        .into_iter()
        .enumerate()
    {
        let home = Vec2::new(AWAY + x, z);
        let crab = group(commands, reef, Transform::from_xyz(home.x, FLOOR, home.y));
        commands.entity(crab).insert(Crab {
            home,
            phase: i as f32 * 2.3,
            fled: Vec2::ZERO,
        });
        kit.place(
            commands,
            crab,
            "crab",
            WET,
            Transform::from_scale(Vec3::splat(0.75)),
        );
    }
}

/// The slower neighbours: a ray over the sand, eels and octopus in the rocks, seahorses in the weed.
fn neighbours(commands: &mut Commands, kit: &mut Kit, reef: Entity) {
    for (x, z, radius, speed, size) in [
        (0.6, 1.0, Vec2::new(3.6, 2.6), 0.14, 1.0),
        (-5.0, 3.0, Vec2::new(2.4, 3.4), -0.10, 0.75),
    ] {
        let at = CENTER + Vec2::new(x, z);
        let home = Vec3::new(at.x, FLOOR + 0.32, at.y);
        let ray = group(commands, reef, Transform::from_translation(home));
        commands.entity(ray).insert(Glide {
            home,
            radius,
            speed,
        });
        let body = group(
            commands,
            ray,
            Transform::from_scale(Vec3::splat(size * 1.15)),
        );
        kit.place(commands, body, "ray", WET, Transform::IDENTITY);
        for side in [-1.0, 1.0] {
            let joint = group(commands, body, Transform::from_xyz(0.10 * side, 0.0, 0.02));
            commands.entity(joint).insert(Flipper(side));
            let mirrored = Transform::from_scale(Vec3::new(side, 1.0, 1.0));
            kit.place(commands, joint, "ray-wing", WET, mirrored);
        }
    }

    // Where each lives, how it moves, and how it is turned.
    let mut settle =
        |commands: &mut Commands, model: &str, at: Vec2, height: f32, turn: f32, size: f32| {
            let home = Vec3::new(at.x, FLOOR + height, at.y);
            let (reach, swell, rate) = match model {
                // Out of its hole and back.
                "moray" => (
                    Quat::from_rotation_y(turn) * Vec3::Z * 0.14 * size,
                    0.0,
                    0.7,
                ),
                "seahorse" => (Vec3::Y * 0.09, 0.0, 1.3),
                _ => (Vec3::ZERO, 0.05, 1.1),
            };
            let spot = group(commands, reef, Transform::from_translation(home));
            commands.entity(spot).insert(Idle {
                home,
                reach,
                swell,
                rate,
            });
            let posed =
                Transform::from_rotation(Quat::from_rotation_y(turn)).with_scale(Vec3::splat(size));
            kit.place(commands, spot, model, WET, posed);
        };
    for (x, z, turn) in [(-3.55, -1.35, 0.5), (4.1, -0.15, -0.9), (-3.9, 2.05, 1.2)] {
        settle(commands, "moray", CENTER + Vec2::new(x, z), 0.05, turn, 1.1);
    }
    for (x, z, turn) in [(-2.0, 2.4, 0.4), (3.0, -2.1, -0.5)] {
        settle(
            commands,
            "octopus",
            CENTER + Vec2::new(x, z),
            0.0,
            turn,
            0.9,
        );
    }
    for (x, z, height, turn) in [
        (-2.9, -2.6, 0.55, 1.1),
        (-2.6, -2.3, 0.35, 0.8),
        (2.9, 0.6, 0.45, -1.2),
        (-1.0, -3.4, 0.70, 1.4),
        (-4.6, 0.2, 0.50, 0.9),
    ] {
        settle(
            commands,
            "seahorse",
            CENTER + Vec2::new(x, z),
            height,
            turn,
            0.85,
        );
    }
}

fn clam(commands: &mut Commands, kit: &mut Kit, reef: Entity) {
    let shell = group(
        commands,
        reef,
        stood(horizontal(CLAM), 0.3, 1.0).with_scale(Vec3::splat(0.8)),
    );
    kit.place(commands, shell, "clam", WET, Transform::IDENTITY);
    let lid = group(commands, shell, Transform::from_xyz(0.0, 0.17, -0.30));
    commands.entity(lid).insert(ClamLid);
    kit.place(commands, lid, "clam-lid", WET, Transform::IDENTITY);
}

fn finds(commands: &mut Commands, kit: &mut Kit, reef: Entity, day: u32, collected: [bool; 3]) {
    let shine = Vec3::new(0.7, 0.35, 0.0);
    for (index, at) in find_spots(day).into_iter().enumerate() {
        let spot = commands
            .spawn((
                Layer::Find(index),
                Transform::from_xyz(at.x, FLOOR, at.y),
                if collected[index] {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                },
                ChildOf(reef),
            ))
            .id();
        let model = ["find-shell", "find-glass", "kelp-b"][index];
        let lay = Transform::from_rotation(Quat::from_rotation_y(0.5))
            .with_scale(Vec3::splat([1.3, 1.2, 0.3][index]));
        kit.place(commands, spot, model, shine, lay);
        // A glint overhead, so a find can be spotted from across the reef.
        let glint = group(commands, spot, Transform::from_xyz(0.0, 0.55, 0.0));
        commands.entity(glint).insert(Sparkle);
        for roll in [0.0, PI / 2.0] {
            // A sea-glass pebble drawn out into a bright ray.
            let ray = Transform::from_rotation(Quat::from_rotation_z(roll))
                .with_scale(Vec3::new(0.11, 1.3, 0.11));
            let gold = Vec4::new(3.0, 2.4, 1.2, 1.0);
            kit.tinted(commands, glint, "find-glass", gold, shine, ray);
        }
    }
}

/// Lays each morning's finds where they washed in.
pub(crate) fn move_finds(farm: Res<Farm>, mut finds: Query<(&Layer, &mut Transform)>) {
    if !farm.is_changed() {
        return;
    }
    let spots = find_spots(farm.day);
    for (layer, mut transform) in &mut finds {
        if let Layer::Find(index) = *layer {
            transform.translation = Vec3::new(spots[index].x, FLOOR, spots[index].y);
        }
    }
}

fn jellies(commands: &mut Commands, kit: &mut Kit, reef: Entity) {
    for (i, (x, height, z)) in [
        (13.0, 1.7, -1.6),
        (19.2, 1.4, -0.9),
        (17.0, 2.4, -2.4),
        (12.6, 2.1, 2.0),
        (20.5, 2.2, -3.0),
    ]
    .into_iter()
    .enumerate()
    {
        let home = Vec3::new(AWAY + x, FLOOR + height, z);
        let jelly = group(commands, reef, Transform::from_translation(home));
        commands.entity(jelly).insert(Jelly {
            home,
            phase: i as f32 * 1.9,
        });
        let model = ["jelly-pink", "jelly-blue"][i % 2];
        kit.tinted(
            commands,
            jelly,
            model,
            Vec4::new(1.0, 1.0, 1.0, 0.72),
            Vec3::new(0.3, 0.45, 0.0),
            Transform::from_scale(Vec3::splat(0.9 + scatter(i, 16.0) * 0.3)),
        );
    }
}

/// The boat's ladder and anchor line, hanging from the surface.
fn line(
    commands: &mut Commands,
    kit: &mut Kit,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    overhead: Entity,
) {
    // The ladder model stands 4.48 tall: from the surface down to just off the sand.
    kit.place(
        commands,
        overhead,
        "ladder",
        Vec3::new(0.2, 0.3, 0.3),
        Transform::from_xyz(-0.55, SURFACE - 4.48, 0.0)
            .with_rotation(Quat::from_rotation_y(PI / 2.0)),
    );
    let drop = SURFACE - FLOOR;
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.012, drop))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.55, 0.48, 0.32),
            ..default()
        })),
        Transform::from_xyz(0.0, FLOOR + drop * 0.5 + 0.55, 0.9),
        NotShadowCaster,
        ChildOf(overhead),
    ));
    kit.place(
        commands,
        overhead,
        "anchor",
        STONE,
        Transform::from_xyz(0.0, FLOOR, 0.9).with_rotation(Quat::from_rotation_z(0.25)),
    );
}
