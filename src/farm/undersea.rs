//! The water itself while diving: its surfaces, and the lens over the whole view.

use bevy::{
    core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin},
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::{
        RenderApp,
        extract_component::ExtractComponent,
        render_resource::{
            AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
        },
    },
    shader::ShaderRef,
};

use super::{
    Farm,
    diving::{ENTRY, FLOOR, SURFACE},
    reef_life,
};
use crate::{character::Player, world::YardCamera};

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(crate) struct Sea {
    /// x: 0 seabed, 1 the boat overhead. yz: the diver. w: the seabed's height.
    #[uniform(0)]
    look: Vec4,
}

impl Material for Sea {
    fn fragment_shader() -> ShaderRef {
        "shaders/sea.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        if self.look.x == 1.0 {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        }
    }

    fn enable_shadows() -> bool {
        false
    }

    fn enable_prepass() -> bool {
        false
    }
}

/// What the reef's creatures and growths are made of; their own colours come with the models.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(crate) struct Skin {
    #[uniform(0)]
    pub(super) tint: Vec4,
    /// x: shine. y: glow. z: grain and contact shade. w: the seabed's height.
    #[uniform(0)]
    pub(super) look: Vec4,
}

impl Material for Skin {
    fn fragment_shader() -> ShaderRef {
        "shaders/reef.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        if self.tint.w < 1.0 {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        }
    }

    fn enable_shadows() -> bool {
        false
    }

    fn enable_prepass() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Leaves and fins are single sheets, seen from both sides.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// The ladder, anchor line and hull shadow, over where the diver came down.
#[derive(Component)]
pub(super) struct Overhead;

#[derive(Component, ExtractComponent, ShaderType, Clone, Copy, Default)]
#[extract_app(RenderApp)]
struct Lens {
    params: Vec4,
}

impl FullscreenMaterial for Lens {
    fn fragment_shader() -> ShaderRef {
        "shaders/underwater.wesl".into()
    }
}

/// How much the view may waver: not at all for someone who has asked for less motion.
pub(super) fn waver() -> f32 {
    #[cfg(target_arch = "wasm32")]
    if web_sys::window()
        .and_then(|window| {
            window
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()?
        })
        .is_some_and(|query| query.matches())
    {
        return 0.0;
    }
    1.0
}

fn lens(
    farm: Res<Farm>,
    time: Res<Time>,
    mut commands: Commands,
    mut cameras: Query<(Entity, Option<&mut Lens>), With<YardCamera>>,
    mut strength: Local<Option<f32>>,
) {
    for (camera, lens) in &mut cameras {
        let strength = *strength.get_or_insert_with(waver);
        let params = Vec4::new(time.elapsed_secs_wrapped(), strength, 0.0, 0.0);
        match (farm.is_diving(), lens) {
            (true, Some(mut lens)) => lens.params = params,
            (true, None) => {
                commands.entity(camera).insert(Lens { params });
            }
            (false, Some(_)) => {
                commands.entity(camera).remove::<Lens>();
            }
            (false, None) => (),
        }
    }
}

#[derive(Resource)]
pub(super) struct Seabed(Handle<Sea>);

/// Keeps the diver's shadow under them, and the boat's line over its anchorage.
fn moorings(
    farm: Res<Farm>,
    player: Query<&Transform, With<Player>>,
    mut overhead: Query<&mut Transform, (With<Overhead>, Without<Player>)>,
    seabed: Res<Seabed>,
    mut seas: ResMut<Assets<Sea>>,
) {
    let Some(dive) = farm.dive else {
        return;
    };
    for mut line in &mut overhead {
        line.translation = Vec3::new(ENTRY.x, 0.0, ENTRY.y);
        line.rotation = dive.anchor.rotation;
    }
    if let (Ok(at), Some(mut sea)) = (player.single(), seas.get_mut(&seabed.0)) {
        sea.look.y = at.translation.x;
        sea.look.z = at.translation.z;
    }
}

/// The sand, and the boat's shape on the surface overhead.
pub(super) fn water(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    seas: &mut Assets<Sea>,
    reef: Entity,
    overhead: Entity,
    center: Vec2,
) {
    let mut sea = |kind: f32, size: Vec2, place: Transform, parent: Entity| {
        let material = seas.add(Sea {
            look: Vec4::new(kind, center.x, center.y, FLOOR),
        });
        commands.spawn((
            Mesh3d(meshes.add(Plane3d::default().mesh().size(size.x, size.y))),
            MeshMaterial3d(material.clone()),
            place,
            ChildOf(parent),
        ));
        material
    };
    let floor = sea(
        0.0,
        Vec2::splat(60.0),
        Transform::from_xyz(center.x, FLOOR, center.y),
        reef,
    );
    sea(
        1.0,
        Vec2::new(2.2, 3.6),
        Transform::from_xyz(0.0, SURFACE, 0.0),
        overhead,
    );
    commands.insert_resource(Seabed(floor));
}

fn first_dive(farm: Option<Res<Farm>>, seabed: Option<Res<Seabed>>) -> bool {
    seabed.is_none() && farm.is_some_and(|farm| farm.is_diving())
}

pub(crate) struct Undersea;

impl Plugin for Undersea {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<Sea>::default(),
            MaterialPlugin::<Skin>::default(),
            FullscreenMaterialPlugin::<Lens>::default(),
        ))
        .add_systems(
            Update,
            (
                // The reef and its models wait for the first dive.
                super::dive_scene::reef.run_if(first_dive),
                lens,
                super::dive_scene::move_finds,
                (moorings, reef_life::systems()).run_if(resource_exists::<Seabed>),
            )
                .chain()
                .after(super::interact)
                .in_set(crate::startup::YardSystems),
        );
    }
}
