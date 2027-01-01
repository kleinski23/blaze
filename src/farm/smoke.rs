//! Soft smoke: ribbons off whatever is lit, clouds breathed out, and the haze that fills the glass.

use std::{collections::BTreeMap, sync::LazyLock};

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::{Farm, Leisure, Unpainted, effects::Prop, effects::Tip};
use crate::{character::Player, world::YardCamera};

/// Cloud shapes, and the steps each fades through.
const SHAPES: usize = 4;
const STEPS: usize = 12;
/// The thickest a single puff gets.
const DENSEST: f32 = 0.55;
const TEXELS: u32 = 64;

#[derive(Resource)]
pub(crate) struct SmokeKit {
    quad: Handle<Mesh>,
    /// `STEPS` opacities of each shape, shared so puffs cost no new materials.
    sheets: Vec<Handle<StandardMaterial>>,
}

#[derive(Component)]
#[require(Unpainted, NotShadowCaster)]
pub(crate) struct Puff {
    velocity: Vec3,
    age: f32,
    life: f32,
    /// Width at birth and at the end.
    size: Vec2,
    /// How hard the air slows it, and how fast it rises.
    drag: f32,
    lift: f32,
    /// Side to side curl, and where in the curl it starts.
    sway: f32,
    phase: f32,
    spin: f32,
    strength: f32,
    shape: usize,
}

fn hash(x: i32, y: i32, salt: i32) -> f32 {
    let mut h = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ salt) as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}

fn noise(at: Vec2, salt: i32) -> f32 {
    let cell = at.floor().as_ivec2();
    let f = at - at.floor();
    let f = f * f * (Vec2::splat(3.0) - 2.0 * f);
    let corner = |x, y| hash(cell.x + x, cell.y + y, salt);
    let low = corner(0, 0).lerp(corner(1, 0), f.x);
    low.lerp(corner(0, 1).lerp(corner(1, 1), f.x), f.y)
}

/// A ragged, soft-edged cloud: white, with its shape in the alpha.
fn cloud(shape: usize) -> Image {
    let salt = 97 * shape as i32 + 11;
    let mut data = Vec::with_capacity((TEXELS * TEXELS * 4) as usize);
    for y in 0..TEXELS {
        for x in 0..TEXELS {
            let at = Vec2::new(x as f32, y as f32) / (TEXELS - 1) as f32 * 2.0 - Vec2::ONE;
            let grain = 0.65 * noise(at * 2.6, salt) + 0.35 * noise(at * 6.0, salt + 1);
            // The noise eats into the rim, so no two puffs share an outline.
            let reach = (1.0 - at.length() - (0.5 - grain) * 0.55).clamp(0.0, 1.0);
            let alpha = (reach * 1.7).min(1.0).powf(1.4) * (0.55 + 0.45 * grain);
            data.extend([255, 255, 255, (alpha * 255.0) as u8]);
        }
    }
    Image::new(
        Extent3d {
            width: TEXELS,
            height: TEXELS,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

pub(crate) fn prepare_smoke(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut sheets = Vec::with_capacity(SHAPES * STEPS);
    for shape in 0..SHAPES {
        let image = images.add(cloud(shape));
        for step in 1..=STEPS {
            sheets.push(materials.add(StandardMaterial {
                base_color: Color::srgba(0.95, 0.93, 0.9, DENSEST * step as f32 / STEPS as f32),
                base_color_texture: Some(image.clone()),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                cull_mode: None,
                ..default()
            }));
        }
    }
    commands.insert_resource(SmokeKit {
        quad: meshes.add(Rectangle::new(1.0, 1.0)),
        sheets,
    });
}

impl SmokeKit {
    fn spawn(&self, commands: &mut Commands, from: Vec3, puff: Puff) {
        commands.spawn((
            Mesh3d(self.quad.clone()),
            MeshMaterial3d(self.sheets[puff.shape * STEPS].clone()),
            Transform::from_translation(from).with_scale(Vec3::splat(puff.size.x)),
            puff,
        ));
    }
}

#[derive(Component)]
pub(crate) struct Chimney {
    remaining: f32,
    seed: u32,
}

// Local outlets match stack() and hearth() in model-town.py. Parenting them
// to the exterior also applies the farmhouse's distinct model scale.
/// Where the storefronts' chimneys, stove pipes and fire pits are, written by model-shops.py.
static SHOPS: LazyLock<BTreeMap<String, Vec<(f32, f32, f32)>>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("chimneys.json")).expect("invalid chimney layout")
});

pub(crate) fn attach_chimneys(commands: &mut Commands, root: Entity, model: &str) {
    let outlets: &[(f32, f32, f32)] = match model {
        "farmhouse" => &[(0.93, 3.63, -0.42), (1.2, 3.63, -0.42)],
        "cabin" => &[(-1.12, 3.57, -0.54)],
        "cottage" => &[(1.27, 3.73, -0.54)],
        "mayor" => &[(-1.49, 5.14, -0.54)],
        "inn" => &[(1.39, 5.58, -0.54), (-1.41, 5.57, -0.54)],
        "general-store" => &[(-1.39, 4.07, -0.54)],
        "tool-house" => &[(1.36, 4.25, 0.89)],
        "bakery" => &[(-1.43, 4.04, -0.54), (1.49, 2.98, 0.89)],
        "florist" => &[(-1.49, 4.07, -0.54)],
        "pub" => &[(-0.18, 4.59, -0.54)],
        "goods" => &[(1.38, 4.32, -0.54)],
        "club-foundry" => &[(1.42, 5.12, -1.0)],
        _ => SHOPS.get(model).map_or(&[], Vec::as_slice),
    };
    for &(x, y, z) in outlets {
        let mut seed = root.index().index() ^ x.to_bits().rotate_left(13);
        commands.spawn((
            ChildOf(root),
            Transform::from_xyz(x, y, z),
            Chimney {
                remaining: 0.15 * (1.0 + roll(&mut seed)),
                seed,
            },
        ));
    }
}

impl Chimney {
    fn puff(&mut self, breeze: f32) -> Puff {
        let seed = &mut self.seed;
        self.remaining = 0.23 + 0.05 * roll(seed);
        Puff {
            velocity: Vec3::new(breeze + 0.07 * roll(seed), 0.64, 0.05 * roll(seed)),
            age: 0.0,
            life: 3.0 + 0.45 * roll(seed),
            size: Vec2::new(0.18, 0.96 + 0.18 * roll(seed)),
            drag: 0.22,
            lift: 0.16,
            sway: 0.11,
            phase: roll(seed) * std::f32::consts::PI,
            spin: 0.36 * roll(seed),
            strength: 0.57,
            shape: *seed as usize % SHAPES,
        }
    }
}

pub(crate) fn chimney_smoke(
    mut commands: Commands,
    time: Res<Time>,
    kit: Res<SmokeKit>,
    cameras: Query<(&Camera, &GlobalTransform), With<YardCamera>>,
    mut outlets: Query<(&GlobalTransform, &mut Chimney)>,
) {
    let Ok((camera, view)) = cameras.single() else {
        return;
    };
    let Some(viewport) = camera.logical_viewport_rect() else {
        return;
    };
    let breeze = 0.26 + 0.12 * (time.elapsed_secs_wrapped() * 0.65).sin();
    for (at, mut chimney) in &mut outlets {
        chimney.remaining -= time.delta_secs();
        if chimney.remaining > 0.0 {
            continue;
        }
        let from = at.translation();
        if camera
            .world_to_viewport(view, from)
            .is_ok_and(|p| viewport.inflate(80.0).contains(p))
        {
            kit.spawn(&mut commands, from, chimney.puff(breeze));
        } else {
            chimney.remaining = 0.25;
        }
    }
}

/// A new number in -1..1 for each call.
fn roll(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_add(1);
    hash(*seed as i32, 7, 3) * 2.0 - 1.0
}

#[derive(Default)]
pub(crate) struct Clock {
    ribbon: f32,
    breath: f32,
    seed: u32,
}

/// Feeds the ribbon off anything lit, and the cloud the farmer breathes out.
#[allow(clippy::too_many_arguments)]
pub(crate) fn exhale(
    mut commands: Commands,
    time: Res<Time>,
    farm: Res<Farm>,
    kit: Res<SmokeKit>,
    nodes: Query<(Entity, &Name, &GlobalTransform)>,
    parents: Query<&ChildOf>,
    tips: Query<(&Tip, &GlobalTransform)>,
    farmer: Query<(Entity, &Transform), With<Player>>,
    mut clock: Local<Clock>,
) {
    let dt = time.delta_secs();
    clock.ribbon -= dt;
    clock.breath -= dt;
    let Some(spell) = farm.in_hand().filter(|spell| spell.weight() > 0.5) else {
        return;
    };
    let at = spell.clip_time();
    let now = time.elapsed_secs_wrapped();
    let lit = match spell.what {
        Leisure::Joint => Some(Tip::Joint),
        Leisure::Bong if (1.0..3.8).contains(&at) => Some(Tip::Bowl),
        Leisure::Gravity if (1.0..4.8).contains(&at) => Some(Tip::Cap),
        _ => None,
    };
    let from = lit.and_then(|lit| {
        let (_, from) = tips.iter().find(|(tip, _)| **tip == lit)?;
        Some(from.translation())
    });
    if let Some(from) = from
        && clock.ribbon <= 0.0
    {
        clock.ribbon = 0.035;
        let seed = &mut clock.seed;
        let puff = Puff {
            velocity: Vec3::new(roll(seed) * 0.012, 0.2, roll(seed) * 0.012),
            age: 0.0,
            life: 1.7,
            size: Vec2::new(0.022, 0.11),
            drag: 0.25,
            lift: 0.03,
            // Neighbours share a phase that drifts, so the thread curls instead of scattering.
            sway: 0.22,
            phase: now * 2.4,
            spin: roll(seed) * 1.5,
            strength: 0.8,
            shape: *seed as usize % SHAPES,
        };
        kit.spawn(&mut commands, from, puff);
    }

    if !spell.what.breathes_out(at) || clock.breath > 0.0 {
        return;
    }
    let Ok((body, farmer)) = farmer.single() else {
        return;
    };
    // Villagers share the rig, so only the farmer's own head counts.
    let head = nodes.iter().find(|(entity, name, _)| {
        name.as_str() == "mixamorig:Head" && parents.iter_ancestors(*entity).any(|up| up == body)
    });
    let Some((_, _, head)) = head else {
        return;
    };
    clock.breath = 0.07;
    let ahead = farmer.rotation * Vec3::Z;
    let lips = head.translation() + ahead * 0.16 * crate::character::SIZE;
    for _ in 0..2 {
        let seed = &mut clock.seed;
        let jitter = Vec3::new(roll(seed), roll(seed), roll(seed));
        let puff = Puff {
            velocity: (ahead * 0.95 + Vec3::Y * 0.04) * (1.0 + roll(seed) * 0.3) + jitter * 0.13,
            age: 0.0,
            life: 2.3 + roll(seed) * 0.4,
            size: Vec2::new(0.03, 0.2 + roll(seed) * 0.04),
            drag: 1.7,
            lift: 0.08,
            sway: 0.09,
            phase: roll(seed) * 6.0,
            spin: roll(seed) * 0.8,
            strength: 0.24,
            shape: *seed as usize % SHAPES,
        };
        kit.spawn(&mut commands, lips + jitter * 0.015, puff);
    }
}

/// Drifts every puff: it swells, curls, thins out and goes, always facing the camera.
pub(crate) fn waft(
    mut commands: Commands,
    time: Res<Time>,
    kit: Res<SmokeKit>,
    camera: Query<&Transform, (With<YardCamera>, Without<Puff>)>,
    mut puffs: Query<(
        Entity,
        &mut Puff,
        &mut Transform,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let Ok(camera) = camera.single() else { return };
    let dt = time.delta_secs();
    for (entity, mut puff, mut transform, mut material) in &mut puffs {
        puff.age += dt;
        let spent = puff.age / puff.life;
        if spent >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let slowed = (-puff.drag * dt).exp();
        let lift = puff.lift;
        puff.velocity *= slowed;
        puff.velocity.y += lift * dt;
        // The curl widens as the smoke climbs.
        let curl = (puff.phase + puff.age * 3.4).sin() * puff.sway * puff.age.min(1.0);
        transform.translation += (puff.velocity + camera.rotation * Vec3::X * curl) * dt;
        transform.scale = Vec3::splat(puff.size.x.lerp(puff.size.y, spent.sqrt()));
        transform.rotation =
            camera.rotation * Quat::from_rotation_z(puff.phase + puff.spin * puff.age);
        let thick = puff.strength * (puff.age / 0.12).min(1.0) * (1.0 - spent).powf(1.3);
        let step = ((thick * STEPS as f32).ceil() as usize).clamp(1, STEPS) - 1;
        let sheet = &kit.sheets[puff.shape * STEPS + step];
        if material.0 != *sheet {
            material.0 = sheet.clone();
        }
    }
}

/// Thickens and clears the haze inside the bong and the bottle.
pub(crate) fn fill_chambers(
    farm: Res<Farm>,
    props: Query<(Entity, &Prop)>,
    children: Query<&Children>,
    surfaces: Query<&MeshMaterial3d<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(spell) = farm.spell() else { return };
    let alpha = spell.what.chamber(spell.clip_time()) * 0.85;
    for (node, prop) in &props {
        if !matches!(prop, Prop::BongSmoke | Prop::BottleSmoke) {
            continue;
        }
        for part in children.iter_descendants(node) {
            let Ok(surface) = surfaces.get(part) else {
                continue;
            };
            // Read first: taking it mutably uploads the material again.
            if materials
                .get(&surface.0)
                .is_some_and(|material| material.base_color.alpha() != alpha)
                && let Some(mut material) = materials.get_mut(&surface.0)
            {
                material.base_color.set_alpha(alpha);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chimney_puff_rises_expands_and_expires() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .insert_resource(SmokeKit {
                quad: default(),
                sheets: vec![default(); SHAPES * STEPS],
            })
            .add_systems(Update, waft);
        app.world_mut().spawn((YardCamera, Transform::default()));
        let mut chimney = Chimney {
            remaining: 0.0,
            seed: 5,
        };
        let puff = chimney.puff(0.3);
        let width = puff.size.x;
        let id = app
            .world_mut()
            .spawn((
                puff,
                Transform::default(),
                MeshMaterial3d::<StandardMaterial>::default(),
            ))
            .id();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(100));
        app.update();
        let at = app.world().get::<Transform>(id).unwrap();
        assert!(at.translation.y > 0.0 && at.translation.x > 0.0);
        assert!(at.scale.x > width);
        for _ in 0..36 {
            app.update();
        }
        assert!(app.world().get_entity(id).is_err());
    }

    #[test]
    fn chimney_outlets_follow_the_roof_design() {
        let mut world = World::new();
        for (model, count) in [
            ("museum", 0),
            ("cottage", 1),
            ("inn", 2),
            ("farmhouse", 2),
            ("shop-ember", 2),
        ] {
            let root = world.spawn_empty().id();
            attach_chimneys(&mut world.commands(), root, model);
            world.flush();
            assert_eq!(world.query::<&Chimney>().iter(&world).count(), count);
            world.despawn(root);
        }
    }

    #[test]
    fn a_cloud_is_solid_in_the_middle_and_clear_at_its_corners() {
        for shape in 0..SHAPES {
            let data = cloud(shape).data.expect("pixels");
            let alpha = |x: u32, y: u32| data[((y * TEXELS + x) * 4 + 3) as usize];
            assert_eq!(alpha(0, 0), 0);
            assert!(alpha(TEXELS / 2, TEXELS / 2) > 100);
        }
    }
}
