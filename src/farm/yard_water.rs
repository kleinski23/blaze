//! Brings the yard's decorations to life: their water is traded for `yard_water.wesl`, and the
//! parts their models name "Motion ..." turn, swing, circle and bob.

use bevy::{
    gltf::GltfMaterialName,
    light::NotShadowCaster,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

#[derive(Asset, TypePath, AsBindGroup, Clone, Default)]
pub(crate) struct YardWater {
    /// x: which kind of water. y: 1 where motion is turned down.
    #[uniform(0)]
    look: Vec4,
}

impl Material for YardWater {
    fn vertex_shader() -> ShaderRef {
        "shaders/yard_water.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/yard_water.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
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
        descriptor.primitive.cull_mode = None;
        crate::quality::lighten(descriptor);
        Ok(())
    }
}

/// The material names the model scripts give water, in the order `yard_water.wesl` numbers them.
const KINDS: [&str; 4] = ["Water pool", "Water deep", "Water splash", "Water stream"];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// A wheel facing the front.
    Spin,
    /// Hung from a line running left to right.
    Sway,
    /// Round the middle, one way or the other.
    Orbit(f32),
    Bob,
}

impl Way {
    fn of(name: &str) -> Option<Self> {
        let way = name.strip_prefix("Motion ")?;
        // Blender numbers repeated names, as in "Motion bob.001".
        match way.split('.').next()? {
            "spin" => Some(Self::Spin),
            "sway" => Some(Self::Sway),
            "orbit" => Some(Self::Orbit(0.45)),
            "orbit back" => Some(Self::Orbit(-0.3)),
            "bob" => Some(Self::Bob),
            _ => None,
        }
    }

    /// Where a part at `rest` is after `t` seconds; `phase` keeps neighbours out of step.
    fn at(self, rest: Transform, t: f32, phase: f32) -> Transform {
        let mut to = rest;
        match self {
            // Gusts: the wheel runs on, a little faster and slower.
            Self::Spin => to.rotate_local_z(-(t * 1.6 + 0.9 * (t * 0.31 + phase).sin())),
            Self::Sway => to.rotate_local_x(0.05 * (t * 1.7 + phase).sin()),
            Self::Orbit(speed) => to.rotate_local_y(t * speed + 0.12 * (t * 1.3).sin()),
            Self::Bob => to.translation.y += 0.012 * (t * 2.1 + phase).sin(),
        }
        to
    }
}

#[derive(Component)]
pub(crate) struct Moving {
    way: Way,
    rest: Transform,
}

/// Trades the flat paint of a model's water for the moving kind.
pub(crate) fn pour(
    mut commands: Commands,
    parts: Query<(Entity, &GltfMaterialName), Added<GltfMaterialName>>,
    mut materials: ResMut<Assets<YardWater>>,
    mut kinds: Local<Option<[Handle<YardWater>; 4]>>,
) {
    let kinds = kinds.get_or_insert_with(|| {
        std::array::from_fn(|kind| {
            materials.add(YardWater {
                look: Vec4::new(kind as f32, f32::from(super::calm()), 0.0, 0.0),
            })
        })
    });
    for (entity, name) in &parts {
        if let Some(kind) = KINDS.iter().position(|kind| name.0 == *kind) {
            commands
                .entity(entity)
                .remove::<MeshMaterial3d<StandardMaterial>>()
                .insert((MeshMaterial3d(kinds[kind].clone()), NotShadowCaster));
        }
    }
}

// A Bevy system spells out its query filters in its signature.
#[allow(clippy::type_complexity)]
pub(crate) fn animate(
    mut commands: Commands,
    time: Res<Time>,
    fresh: Query<(Entity, &Name, &Transform), (Added<Name>, Without<Moving>)>,
    mut parts: Query<(Entity, &Moving, &mut Transform)>,
) {
    for (entity, name, &rest) in &fresh {
        if let Some(way) = Way::of(name) {
            commands.entity(entity).insert(Moving { way, rest });
        }
    }
    if super::calm() {
        return;
    }
    let t = time.elapsed_secs_wrapped();
    for (entity, part, mut transform) in &mut parts {
        let phase = entity.index_u32() as f32 * 2.4;
        *transform = part.way.at(part.rest, t, phase);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bevy only finds two queries clashing when the system is first set up.
    #[test]
    fn the_motion_system_sets_up_and_turns_the_wheel() {
        let mut app = App::new();
        app.init_resource::<Time>().add_systems(Update, animate);
        let wheel = app
            .world_mut()
            .spawn((Name::new("Motion spin"), Transform::default()))
            .id();
        app.update();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(1));
        app.update();
        let turned = app.world().get::<Transform>(wheel).unwrap().rotation;
        assert!(turned.angle_between(Quat::IDENTITY) > 0.5);
    }

    #[test]
    fn numbered_parts_still_move_and_other_names_do_not() {
        assert_eq!(Way::of("Motion spin"), Some(Way::Spin));
        assert_eq!(Way::of("Motion bob.003"), Some(Way::Bob));
        assert!(matches!(Way::of("Motion orbit back.001"), Some(Way::Orbit(speed)) if speed < 0.0));
        assert_eq!(Way::of("windmill"), None);
    }

    /// Every moving part and every water surface the game expects is in the built models.
    #[test]
    fn the_water_decorations_carry_their_water_and_motion() {
        for (model, names) in [
            (
                "stone-fountain",
                &["Water pool", "Water splash", "Water stream"][..],
            ),
            ("birdbath", &["Water pool", "Water stream", "Motion bob"]),
            (
                "windmill",
                &["Water pool", "Water stream", "Motion spin", "Motion bob"],
            ),
            ("garden-well", &["Water pool", "Motion sway"]),
            ("rain-barrel", &["Water pool", "Water stream"]),
            (
                "water-trough",
                &["Water pool", "Water stream", "Water splash"],
            ),
            ("water-basin", &["Water pool", "Water stream"]),
            (
                "koi-pond",
                &[
                    "Water deep",
                    "Motion orbit",
                    "Motion orbit back",
                    "Motion bob",
                ],
            ),
            ("hammock", &["Motion sway"]),
            ("swing-bench", &["Motion sway"]),
        ] {
            let path = format!(
                "{}/assets/farm/yard/{model}.glb",
                env!("CARGO_MANIFEST_DIR")
            );
            let bytes = std::fs::read(&path).unwrap();
            // A .glb opens with its JSON, so the names can be read straight from it.
            let json = String::from_utf8_lossy(&bytes);
            for name in names {
                assert!(json.contains(&format!("\"{name}")), "{model} lacks {name}");
            }
        }
    }
}
