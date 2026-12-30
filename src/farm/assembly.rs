//! Placing something: a teal copy shows where it will go, then the piece drops in part by
//! part over an amber patch of ground and settles in a puff of dust.

use bevy::{camera::primitives::Aabb, light::NotShadowCaster, prelude::*};

use super::effects::{self, Flecks};
use super::hex;
use crate::grain::Painted;

/// Between one piece of a run starting and the next, and the longest any piece waits.
const STEP: f32 = 0.07;
const LONGEST_WAIT: f32 = 0.8;
/// From how high a part falls, and how long it takes.
const DROP: f32 = 0.6;
const FALL: f32 = 0.2;
/// The squash on landing.
const SETTLE: f32 = 0.12;
/// How long to wait for a model to arrive before moving it whole.
const LOAD: f32 = 0.5;
/// How long the amber patch lasts.
const FLASH: f32 = 0.55;
/// More than this many arriving at once is a farm being loaded, not something being built.
pub(super) const CROWD: usize = 40;

/// A piece on its way down.
#[derive(Component)]
pub(crate) struct Assembling {
    wait: f32,
    loading: f32,
    age: f32,
    /// Where the ground under it shows amber.
    under: Vec<Vec3>,
    /// Square tiles indoors, hexes outside.
    square: bool,
    /// How it stands when done, once it has started.
    rest: Option<Transform>,
    /// Its meshes from the ground up, with the height each belongs at.
    parts: Vec<(Entity, f32)>,
    landed: bool,
    /// Moves as one, however many meshes it is made of.
    one: bool,
}

impl Assembling {
    /// The `order`th piece of those placed together.
    pub(super) fn new(order: usize, under: Vec<Vec3>, square: bool) -> Self {
        Self {
            wait: (order as f32 * STEP).min(LONGEST_WAIT),
            loading: 0.0,
            age: 0.0,
            under,
            square,
            rest: None,
            parts: Vec::new(),
            landed: false,
            one: false,
        }
    }

    /// A model that drops in as it is, with no patch of ground under it.
    pub(super) fn whole(order: usize) -> Self {
        Self {
            one: true,
            ..Self::new(order, Vec::new(), true)
        }
    }
}

/// An amber patch under a piece being put up.
#[derive(Component)]
pub(crate) struct Flash(f32);

/// Marks the copy of what is in hand, and whether it fits where it is.
#[derive(Component, PartialEq)]
pub(crate) struct Tint(pub(super) bool);

fn flat(color: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    }
}

/// Paints the copy in hand teal where it fits and red where it does not. Its meshes arrive
/// when its model does, so they are looked for every frame.
// A Bevy system spells out its query filters in its signature.
#[allow(clippy::type_complexity)]
pub(crate) fn tint(
    mut commands: Commands,
    ghosts: Query<(Entity, &Tint)>,
    children: Query<&Children>,
    meshes: Query<
        Option<&MeshMaterial3d<StandardMaterial>>,
        (With<Mesh3d>, Without<super::gather::Rim>),
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut paints: Local<Option<[Handle<StandardMaterial>; 2]>>,
) {
    if ghosts.is_empty() {
        return;
    }
    let paints = paints.get_or_insert_with(|| {
        [
            Color::srgba(0.93, 0.3, 0.24, 0.5),
            Color::srgba(0.36, 0.9, 0.86, 0.5),
        ]
        .map(|color| materials.add(flat(color)))
    });
    for (root, tint) in &ghosts {
        let paint = &paints[usize::from(tint.0)];
        for part in children.iter_descendants(root) {
            let Ok(worn) = meshes.get(part) else {
                continue;
            };
            if worn.is_some_and(|worn| worn.0 == *paint) {
                continue;
            }
            commands
                .entity(part)
                .remove::<MeshMaterial3d<Painted>>()
                .insert((MeshMaterial3d(paint.clone()), NotShadowCaster));
        }
    }
}

pub(crate) struct Ground {
    hex: Handle<Mesh>,
    square: Handle<Mesh>,
    amber: Handle<StandardMaterial>,
}

// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(crate) fn assemble(
    mut commands: Commands,
    time: Res<Time>,
    mut pieces: Query<(Entity, &mut Assembling, Has<crate::weld::Weld>)>,
    mut flashes: Query<(Entity, &mut Flash, &mut Transform), Without<Assembling>>,
    children: Query<&Children>,
    bounds: Query<Option<&Aabb>, With<Mesh3d>>,
    mut places: Query<(&mut Transform, &mut Visibility), Without<Flash>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    flecks: Option<Res<Flecks>>,
    mut ground: Local<Option<Ground>>,
) {
    let dt = time.delta_secs();
    for (entity, mut flash, mut transform) in &mut flashes {
        flash.0 += dt;
        let gone = flash.0 / FLASH;
        if gone >= 1.0 {
            commands.entity(entity).despawn();
        } else {
            let size = 1.0 - gone.powi(3);
            transform.scale = Vec3::new(size, 1.0, size);
        }
    }
    let still = super::undersea::waver() == 0.0;
    for (root, mut piece, welded) in &mut pieces {
        if piece.wait > 0.0 {
            piece.wait -= dt;
            continue;
        }
        if piece.rest.is_none() {
            let welded = welded || piece.one;
            // A welded model swaps its meshes as it arrives, so it moves whole.
            let mut parts: Vec<(Entity, f32, f32)> = children
                .iter_descendants(root)
                .filter(|_| !welded)
                .filter_map(|part| {
                    let low = bounds
                        .get(part)
                        .ok()?
                        .map_or(0.0, |aabb| aabb.center.y - aabb.half_extents.y);
                    let at = places.get(part).ok()?.0.translation.y;
                    Some((part, at, at + low))
                })
                .collect();
            if parts.is_empty() && !welded && piece.loading < LOAD {
                piece.loading += dt;
                continue;
            }
            parts.sort_by(|a, b| a.2.total_cmp(&b.2));
            piece.parts = parts.into_iter().map(|(part, at, _)| (part, at)).collect();
            let Ok((transform, mut visibility)) = places.get_mut(root) else {
                continue;
            };
            piece.rest = Some(*transform);
            *visibility = Visibility::Inherited;
            let ground = ground.get_or_insert_with(|| Ground {
                // Turned so a point faces north like the hexes of the ground.
                hex: meshes.add(
                    Cylinder::new(hex::WIDTH / 3f32.sqrt() * 0.94, 0.004)
                        .mesh()
                        .resolution(6)
                        .build()
                        .rotated_by(Quat::from_rotation_y(std::f32::consts::FRAC_PI_6)),
                ),
                square: meshes.add(Cuboid::new(
                    super::home::TILE * 0.94,
                    0.004,
                    super::home::TILE * 0.94,
                )),
                amber: materials.add(StandardMaterial {
                    // Drawn over the grass and earth it lies on.
                    depth_bias: 8.0,
                    ..flat(Color::srgba(1.0, 0.7, 0.16, 0.65))
                }),
            });
            let mesh = if piece.square {
                &ground.square
            } else {
                &ground.hex
            };
            for &at in &piece.under {
                commands.spawn((
                    Flash(0.0),
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(ground.amber.clone()),
                    Transform::from_translation(at),
                    NotShadowCaster,
                ));
            }
        }
        let Some(rest) = piece.rest else { continue };
        if still {
            commands.entity(root).remove::<Assembling>();
            continue;
        }
        piece.age += dt;
        let count = piece.parts.len();
        let gap = (0.28 / count.saturating_sub(1).max(1) as f32).min(STEP);
        let landing = gap * count.saturating_sub(1) as f32 + FALL;
        let settled = ((piece.age - landing) / SETTLE).clamp(0.0, 1.0);
        let done = settled >= 1.0;
        // Gathers speed on the way down.
        let above = |age: f32| DROP * (1.0 - (age / FALL).clamp(0.0, 1.0).powi(2));
        for (index, &(part, at)) in piece.parts.iter().enumerate() {
            let Ok((mut transform, mut visibility)) = places.get_mut(part) else {
                continue;
            };
            let age = piece.age - gap * index as f32;
            transform.translation.y = at + above(age);
            visibility.set_if_neq(if age < 0.0 {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
        }
        if let Ok((mut transform, _)) = places.get_mut(root) {
            let squash = if done {
                0.0
            } else {
                (settled * std::f32::consts::PI).sin() * 0.08
            };
            transform.scale =
                rest.scale * Vec3::new(1.0 + squash * 0.6, 1.0 - squash, 1.0 + squash * 0.6);
            if count == 0 {
                transform.translation.y = rest.translation.y + above(piece.age);
            }
        }
        if !piece.landed && piece.age >= landing {
            piece.landed = true;
            if let Some(flecks) = &flecks {
                effects::dust(&mut commands, flecks, rest.translation);
            }
        }
        if done {
            commands.entity(root).remove::<Assembling>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn step(app: &mut App, millis: u64) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(millis));
        app.update();
    }

    #[test]
    fn parts_fall_from_the_ground_up_and_end_where_they_started() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Update, assemble);
        let rest = Transform::from_xyz(2.0, 1.0, 3.0);
        let root = app
            .world_mut()
            .spawn((
                Assembling::new(0, vec![Vec3::ZERO], false),
                rest,
                Visibility::Hidden,
            ))
            .id();
        let part = |app: &mut App, y: f32| {
            app.world_mut()
                .spawn((
                    Mesh3d::default(),
                    Transform::from_xyz(0.0, y, 0.0),
                    Visibility::Inherited,
                    ChildOf(root),
                ))
                .id()
        };
        let roof = part(&mut app, 2.0);
        let floor = part(&mut app, 0.0);
        step(&mut app, 16);
        let world = app.world();
        assert!(world.get::<Transform>(floor).unwrap().translation.y > 0.0);
        assert_eq!(world.get::<Visibility>(roof), Some(&Visibility::Hidden));
        for _ in 0..60 {
            step(&mut app, 16);
        }
        let world = app.world();
        assert!(world.get::<Assembling>(root).is_none());
        assert_eq!(world.get::<Transform>(root), Some(&rest));
        assert_eq!(world.get::<Transform>(roof).unwrap().translation.y, 2.0);
        assert_eq!(world.get::<Transform>(floor).unwrap().translation.y, 0.0);
        assert_eq!(world.get::<Visibility>(roof), Some(&Visibility::Inherited));
    }
}
