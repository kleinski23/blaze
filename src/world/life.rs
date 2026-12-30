//! Small answers from the scenery: a breeze, plants brushed aside and butterflies.

use bevy::{
    camera::primitives::{Frustum, Sphere},
    prelude::*,
};

use crate::{
    character::Player,
    farm::{Farm, Unpainted, Wildlife},
    visual::{Piece, Shape::Round, Visuals},
};

/// Something rooted that stirs in the breeze and shakes when the farmer brushes past.
#[derive(Component)]
pub(crate) struct Sway {
    foot: Vec3,
    shadow_reach: f32,
    /// The pose it was planted in, read on the first frame.
    rest: Option<Quat>,
    phase: f32,
    reach: f32,
    breeze: f32,
    /// How far it leans out of the way.
    give: f32,
    shake: f32,
    bend: Vec3,
}

impl Sway {
    fn new(foot: Vec3, phase: f32, reach: f32, breeze: f32, give: f32, shadow_reach: f32) -> Self {
        Self {
            foot,
            shadow_reach,
            rest: None,
            phase,
            reach,
            breeze,
            give,
            shake: 0.0,
            bend: Vec3::ZERO,
        }
    }

    pub(crate) fn tree(foot: Vec3, phase: f32) -> Self {
        Self::new(foot, phase, 1.12, 0.012, 0.025, 18.0)
    }

    pub(crate) fn plant(foot: Vec3, phase: f32) -> Self {
        Self::new(foot, phase, 0.5, 0.045, 0.42, 4.0)
    }

    pub(crate) fn shake(&mut self) {
        self.shake = 1.0;
    }
}

pub(crate) fn rustle(
    time: Res<Time>,
    cameras: Query<&Frustum, With<super::YardCamera>>,
    farmer: Query<(&Transform, &Player), Without<Sway>>,
    mut plants: Query<(&mut Transform, &mut Sway)>,
) {
    let now = time.elapsed_secs();
    let settle = (-3.0 * time.delta_secs()).exp();
    let walker = farmer
        .single()
        .ok()
        .filter(|(_, player)| player.speed() > 0.2)
        .map(|(transform, _)| transform.translation);
    let view = cameras.single().ok();
    for (mut transform, mut sway) in &mut plants {
        // Moving a root propagates to its entire model. Allow for shadows beyond the
        // frame and finish contact reactions. Wind resumes at the current phase.
        if sway.shake == 0.0
            && sway.bend.length_squared() < 1e-6
            && view.is_some_and(|view| {
                !view.intersects_sphere(
                    &Sphere {
                        center: sway.foot.into(),
                        radius: sway.shadow_reach,
                    },
                    false,
                )
            })
        {
            continue;
        }
        let rest = *sway.rest.get_or_insert(transform.rotation);
        let mut away = Vec3::ZERO;
        if let Some(walker) = walker {
            let from = (sway.foot - walker).with_y(0.0);
            let distance = from.length();
            if distance < sway.reach {
                let contact = (1.0 - distance / sway.reach).sqrt();
                away = from.normalize_or_zero() * contact;
                sway.shake = sway.shake.max(contact);
            }
        }
        sway.shake *= settle;
        if sway.shake < 0.01 {
            sway.shake = 0.0;
        }
        let breeze = sway.breeze * (now * 1.3 + sway.phase).sin();
        let tremble = sway.shake * sway.give * 0.5 * (now * 13.0 + sway.phase).sin();
        // Tip the top away from whoever is pushing through.
        sway.bend = sway
            .bend
            .lerp(away, 1.0 - (-10.0 * time.delta_secs()).exp());
        transform.rotation = Quat::from_scaled_axis(Vec3::Y.cross(sway.bend) * sway.give)
            * Quat::from_rotation_z(breeze + tremble)
            * rest;
    }
}

pub(crate) fn flutter_tips(
    time: Res<Time>,
    plants: Query<&Sway, Changed<Sway>>,
    mut tips: Query<(&ChildOf, &crate::canopy::Tips, &mut Transform)>,
) {
    for (parent, tips, mut transform) in &mut tips {
        let now = time.elapsed_secs() - tips.0;
        let Ok(sway) = plants.get(parent.parent()) else {
            continue;
        };
        let gust = now * 2.1 + sway.foot.x * 0.47 + sway.foot.z * 0.31;
        let flutter = (now * 5.3 + sway.phase).sin();
        let shake = sway.shake * (now * 13.0 + sway.phase - 0.8).sin();
        transform.rotation =
            Quat::from_rotation_z(0.005 * gust.sin() + 0.002 * flutter + 0.012 * shake)
                * Quat::from_rotation_y(0.009 * gust.cos() + 0.018 * shake);
    }
}

#[derive(Component)]
pub(crate) struct Butterfly {
    home: Vec3,
    phase: f32,
    /// Seconds left of its visit; once it has flown off, how far below zero it has been away.
    stay: f32,
    visit: f32,
    leaving: bool,
    /// How far through flying off it is, from 0 to 1.
    gone: f32,
    /// Its own, so that it can fade alone.
    wings: Handle<StandardMaterial>,
}

/// Seconds it takes to fly off and fade from sight.
const LEAVING: f32 = 2.0;
/// Seconds it stays out of sight before drifting back.
const AWAY: f32 = 60.0;

#[derive(Component)]
pub(crate) struct Wing(f32);

/// Where they potter about: beside the flower borders.
const HAUNTS: [(f32, f32); 6] = [
    (-3.4, 1.9),
    (-1.8, 3.4),
    (0.4, 3.4),
    (3.7, 3.1),
    (-3.2, -2.4),
    (3.2, -0.6),
];

pub(super) fn butterflies(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mut art = Visuals::new(meshes, materials);
    for (index, (x, z)) in HAUNTS.into_iter().enumerate() {
        butterfly(commands, &mut art, index, Vec2::new(x, z));
    }
}

fn butterfly(commands: &mut Commands, art: &mut Visuals, index: usize, at: Vec2) -> Entity {
    let colors = [
        Color::srgb(0.98, 0.93, 0.76),
        Color::srgb(0.94, 0.55, 0.18),
        Color::srgb(0.47, 0.66, 0.88),
    ];
    let home = Vec3::new(at.x, 0.55, at.y);
    let color = colors[index % colors.len()];
    let visit = 25.0 + index as f32 * 7.0;
    let wings = art.material(StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.72,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let body = commands
        .spawn((
            Butterfly {
                home,
                phase: index as f32 * 1.9,
                stay: visit,
                visit,
                leaving: false,
                gone: 0.0,
                wings: wings.clone(),
            },
            Unpainted,
            Transform::from_translation(home),
            Visibility::Inherited,
        ))
        .id();
    for side in [-1.0, 1.0] {
        let wing = commands
            .spawn((
                Wing(side),
                Transform::IDENTITY,
                Visibility::Inherited,
                ChildOf(body),
            ))
            .id();
        let blade = art.spawn(
            commands,
            Some(wing),
            Piece::new(
                Round,
                (side * 0.032, 0.0, 0.0),
                (0.064, 0.008, 0.052),
                color,
            ),
        );
        commands.entity(blade).insert(MeshMaterial3d(wings.clone()));
    }
    body
}

/// Wildlife that came back with the living patch.
#[derive(Component)]
pub(crate) struct Returned;

/// A hare, hopping about where it lives.
#[derive(Component)]
pub(crate) struct Hopper {
    home: Vec3,
    phase: f32,
    /// How high it jumps, and how far it wanders.
    hop: f32,
    roam: f32,
}

/// One rounded part of a creature: where, how big, what colour.
type Part = ((f32, f32, f32), (f32, f32, f32), Color);

fn critter(
    commands: &mut Commands,
    art: &mut Visuals,
    home: Vec2,
    hopper: (f32, f32, f32),
    parts: &[Part],
) {
    let home = Vec3::new(home.x, 0.0, home.y);
    let (phase, hop, roam) = hopper;
    let body = commands
        .spawn((
            Returned,
            Hopper {
                home,
                phase,
                hop,
                roam,
            },
            Unpainted,
            Transform::from_translation(home),
            Visibility::Inherited,
        ))
        .id();
    for &(at, size, color) in parts {
        art.spawn(commands, Some(body), Piece::new(Round, at, size, color));
    }
}

/// Brings in, or sends away, whatever the land can now hold.
pub(crate) fn wildlife(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    farm: Res<Farm>,
    returned: Query<Entity, With<Returned>>,
    mut shown: Local<Wildlife>,
) {
    if !farm.is_changed() {
        return;
    }
    let now = farm.wildlife();
    if *shown == now {
        return;
    }
    for entity in &returned {
        commands.entity(entity).despawn();
    }
    let mut art = Visuals::new(&mut meshes, &mut materials);
    for (index, &at) in now.butterflies.iter().enumerate() {
        let entity = butterfly(&mut commands, &mut art, index + 1, at);
        commands.entity(entity).insert(Returned);
    }
    let fur = Color::srgb(0.66, 0.50, 0.34);
    let pale = Color::srgb(0.93, 0.87, 0.74);
    for (index, &at) in now.hares.iter().enumerate() {
        critter(
            &mut commands,
            &mut art,
            at,
            (index as f32 * 3.7, 0.14, 0.5),
            &[
                ((0.0, 0.13, -0.02), (0.20, 0.19, 0.30), fur),
                ((0.0, 0.25, 0.13), (0.14, 0.13, 0.15), fur),
                ((-0.04, 0.39, 0.10), (0.04, 0.17, 0.05), fur),
                ((0.04, 0.39, 0.10), (0.04, 0.17, 0.05), fur),
                ((0.0, 0.17, -0.18), (0.09, 0.09, 0.09), pale),
                ((0.0, 0.22, 0.19), (0.07, 0.05, 0.05), pale),
            ],
        );
    }
    *shown = now;
}

pub(crate) fn hop(time: Res<Time>, mut hoppers: Query<(&mut Transform, &Hopper)>) {
    for (mut transform, hopper) in &mut hoppers {
        let t = time.elapsed_secs() + hopper.phase;
        // A few quick jumps, then a rest.
        let moving = (t * 0.7).sin() > 0.3;
        let lift = if moving {
            (t * 9.0).sin().abs() * hopper.hop
        } else {
            0.0
        };
        let turn = t * 0.25;
        let at = hopper.home
            + Vec3::new(
                turn.sin() * hopper.roam,
                lift,
                turn.cos() * hopper.roam * 0.7,
            );
        transform.translation = at;
        transform.rotation = Quat::from_rotation_y((turn.cos()).atan2(-turn.sin() * 0.7));
    }
}

type Flyers = (Without<Player>, Without<Wing>);

pub(crate) fn flutter(
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    farmer: Query<&Transform, With<Player>>,
    mut flyers: Query<(&mut Transform, &mut Visibility, &mut Butterfly), Flyers>,
    mut wings: Query<(&mut Transform, &Wing), Without<Player>>,
) {
    let (now, step) = (time.elapsed_secs(), time.delta_secs());
    let walker = farmer.single().map(|transform| transform.translation).ok();
    for (mut transform, mut visibility, mut butterfly) in &mut flyers {
        let within = |at: Vec3, reach: f32| {
            walker.is_some_and(|walker| (at - walker).with_y(0.0).length() < reach)
        };
        butterfly.stay -= step;
        if !butterfly.leaving {
            butterfly.leaving = butterfly.stay <= 0.0 || within(transform.translation, 1.4);
            if butterfly.leaving {
                butterfly.stay = 0.0;
            }
        } else if butterfly.gone >= 1.0 && butterfly.stay <= -AWAY && !within(butterfly.home, 3.0) {
            butterfly.leaving = false;
            butterfly.stay = butterfly.visit;
        }
        let way = if butterfly.leaving { step } else { -step };
        let gone = (butterfly.gone + way / LEAVING).clamp(0.0, 1.0);
        if gone != butterfly.gone {
            butterfly.gone = gone;
            visibility.set_if_neq(if gone < 1.0 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            if let Some(mut wings) = materials.get_mut(&butterfly.wings) {
                wings.base_color.set_alpha(1.0 - gone);
            }
        }
        let t = now * 0.55 + butterfly.phase;
        let at = butterfly.home
            + Vec3::new(
                (t * 1.3).sin() * 0.55,
                (t * 3.1).sin() * 0.12 + butterfly.gone * butterfly.gone * 1.8,
                (t * 0.9).cos() * 0.45,
            );
        let heading = at - transform.translation;
        if heading.with_y(0.0).length_squared() > 1e-8 {
            transform.rotation = Quat::from_rotation_y(heading.x.atan2(heading.z));
        }
        transform.translation = at;
    }
    let beat = (now * 17.0).sin() * 0.9;
    for (mut transform, wing) in &mut wings {
        transform.rotation = Quat::from_rotation_z(wing.0 * beat);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use std::time::Duration;

    #[test]
    fn distant_foliage_rejoins_the_breeze_when_the_camera_turns() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_systems(Update, (rustle, flutter_tips).chain());
        let view = |angle| {
            Projection::default().compute_frustum(&GlobalTransform::from(Transform::from_rotation(
                Quat::from_rotation_y(angle),
            )))
        };
        let world = app.world_mut();
        let camera = world.spawn((super::super::YardCamera, view(0.0))).id();
        let foot = Vec3::Z * 40.0;
        let tree = world
            .spawn((Sway::tree(foot, 1.0), Transform::from_translation(foot)))
            .id();
        let tips = world
            .spawn((
                crate::canopy::Tips(0.0),
                ChildOf(tree),
                Transform::default(),
            ))
            .id();
        let edge = world
            .spawn((Sway::plant(Vec3::Z, 1.0), Transform::default()))
            .id();
        let rotations = |app: &App| {
            [tree, tips, edge].map(|id| app.world().get::<Transform>(id).unwrap().rotation)
        };
        app.update();
        let before = rotations(&app);
        assert_eq!(before[0], Quat::IDENTITY);
        assert_ne!(before[2], Quat::IDENTITY);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(1));
        app.update();
        assert_eq!(rotations(&app)[..2], before[..2]);
        app.world_mut()
            .entity_mut(camera)
            .insert(view(std::f32::consts::PI));
        app.update();
        let after = rotations(&app);
        assert_ne!(after[0], before[0]);
        assert_ne!(after[1], before[1]);
    }

    #[test]
    fn picking_fruit_moves_the_tips_then_returns_them_to_the_breeze() {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(50));
        world.insert_resource(time);
        let tree = world
            .spawn((Sway::tree(Vec3::ZERO, 0.5), Transform::default()))
            .id();
        let tips = [0.0, 0.14].map(|delay| {
            world
                .spawn((
                    crate::canopy::Tips(delay),
                    ChildOf(tree),
                    Transform::default(),
                ))
                .id()
        });
        let rotations =
            |world: &World| tips.map(|entity| world.get::<Transform>(entity).unwrap().rotation);
        world.run_system_once(flutter_tips).unwrap();
        let breeze = rotations(&world);
        assert_ne!(breeze[0], breeze[1]);
        world.get_mut::<Sway>(tree).unwrap().shake();
        world.run_system_once(flutter_tips).unwrap();
        for (shaken, rest) in rotations(&world).into_iter().zip(breeze) {
            assert_ne!(shaken, rest);
        }
        for _ in 0..40 {
            world.run_system_once(rustle).unwrap();
        }
        world.run_system_once(flutter_tips).unwrap();
        assert_eq!(rotations(&world), breeze);
    }

    #[test]
    fn a_butterfly_flies_off_and_drifts_back_later() {
        let mut world = World::new();
        world.insert_resource(Assets::<StandardMaterial>::default());
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(500));
        world.insert_resource(time);
        let wings = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let id = wings.id();
        let butterfly = world
            .spawn((
                Butterfly {
                    home: Vec3::ZERO,
                    phase: 0.0,
                    stay: 0.0,
                    visit: 30.0,
                    leaving: false,
                    gone: 0.0,
                    wings,
                },
                Transform::default(),
                Visibility::Inherited,
            ))
            .id();
        let fly = |world: &mut World, frames: u32| {
            for _ in 0..frames {
                world.run_system_once(flutter).unwrap();
            }
        };
        let alpha = |world: &World| {
            let materials = world.resource::<Assets<StandardMaterial>>();
            materials.get(id).unwrap().base_color.alpha()
        };
        fly(&mut world, 1);
        assert!(alpha(&world) < 1.0);
        fly(&mut world, 4);
        assert_eq!(
            world.get::<Visibility>(butterfly),
            Some(&Visibility::Hidden)
        );
        fly(&mut world, (AWAY * 2.0) as u32 + 4);
        assert_eq!(
            world.get::<Visibility>(butterfly),
            Some(&Visibility::Inherited)
        );
        assert_eq!(alpha(&world), 1.0);
    }
}
