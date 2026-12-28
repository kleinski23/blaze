//! What everything on the pitch but the ground is painted with. The farm's own paints also mind
//! rain, snow, lamps and the farmer. Out here that took half of every frame, and over half a
//! minute the first time a browser had to get them ready.

use std::collections::HashMap;

use bevy::{
    light::NotShadowCaster,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

use crate::character::{Player, join::Joined, villagers::Villager};

/// How light falls on something.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Finish {
    /// In flat steps and with a painter's washes, as on all of the farm's scenery.
    Daubed,
    /// Evenly, as on people and whatever else moves.
    Smooth,
    /// Not at all: it shows its own colour.
    Flat,
}

/// A finish, and which side of the surface is left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Kind(Finish, Option<Face>);

#[derive(Asset, TypePath, AsBindGroup, Clone)]
#[bind_group_data(Kind)]
pub(crate) struct Paint {
    #[uniform(0)]
    color: Vec4,
    /// Light of its own, as in a lit window. w: 1 where nothing shows through.
    #[uniform(0)]
    glow: Vec4,
    /// x: how rough it is. y: how much it mirrors. z: 1 where its back is lit as a back, which
    /// anything drawn from one side is not.
    #[uniform(0)]
    gloss: Vec4,
    #[texture(1)]
    #[sampler(2)]
    weave: Option<Handle<Image>>,
    kind: Kind,
    through: AlphaMode,
}

impl From<&Paint> for Kind {
    fn from(paint: &Paint) -> Self {
        paint.kind
    }
}

impl Material for Paint {
    fn fragment_shader() -> ShaderRef {
        "shaders/pitch.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        self.through
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let Kind(finish, hidden) = key.bind_group_data;
        descriptor.primitive.cull_mode = hidden;
        crate::quality::lighten(descriptor);
        if let Some(fragment) = &mut descriptor.fragment {
            match finish {
                Finish::Daubed => fragment.shader_defs.push("DAUBED".into()),
                Finish::Flat => fragment.shader_defs.push("FLAT".into()),
                Finish::Smooth => {}
            }
        }
        Ok(())
    }
}

impl Paint {
    /// As near to `plain` as this paint comes.
    pub(crate) fn like(plain: &StandardMaterial, finish: Finish) -> Self {
        // Metal has little colour but what it mirrors, and there is nothing here to mirror.
        let dull = 1.0 - 0.6 * plain.metallic;
        let color = plain.base_color.to_linear();
        let solid = matches!(plain.alpha_mode, AlphaMode::Opaque);
        Self {
            color: (color.to_vec3() * dull).extend(color.alpha),
            glow: plain.emissive.to_vec3().extend(f32::from(solid)),
            gloss: Vec4::new(
                plain.perceptual_roughness,
                plain.reflectance,
                f32::from(plain.double_sided),
                0.0,
            ),
            weave: plain.base_color_texture.clone(),
            kind: Kind(finish, plain.cull_mode),
            through: plain.alpha_mode,
        }
    }

    /// Something laid over the game: this colour from either side, in any light.
    pub(crate) fn flat(color: Color) -> Self {
        let plain = StandardMaterial {
            base_color: color,
            alpha_mode: if color.alpha() < 1.0 {
                AlphaMode::Blend
            } else {
                AlphaMode::Opaque
            },
            cull_mode: None,
            ..default()
        };
        Self::like(&plain, Finish::Flat)
    }
}

/// Paints whoever comes on to play, before they would get the farm's paint.
// A Bevy system spells out its filters.
#[allow(clippy::type_complexity)]
pub(crate) fn repaint(
    mut commands: Commands,
    fresh: Query<
        (Entity, &MeshMaterial3d<StandardMaterial>),
        (Added<MeshMaterial3d<StandardMaterial>>, With<Joined>),
    >,
    parents: Query<&ChildOf>,
    bystanders: Query<(), Or<(With<Player>, With<Villager>)>>,
    plain: Res<Assets<StandardMaterial>>,
    mut paints: ResMut<Assets<Paint>>,
    mut mixed: Local<HashMap<AssetId<StandardMaterial>, Handle<Paint>>>,
) {
    for (piece, material) in &fresh {
        // The farm's own people wait out of sight, and keep the paint they have.
        let waiting = parents
            .iter_ancestors(piece)
            .any(|above| bystanders.contains(above));
        if waiting {
            continue;
        }
        let Some(look) = plain.get(&material.0) else {
            continue;
        };
        let paint = mixed
            .entry(material.id())
            .or_insert_with(|| paints.add(Paint::like(look, Finish::Smooth)));
        let mut piece = commands.entity(piece);
        piece
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(paint.clone()));
        if look.alpha_mode == AlphaMode::Blend {
            // Rouge on a cheek throws no shadow.
            piece.insert(NotShadowCaster);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lit_window_glows_and_rouge_lets_the_cheek_through() {
        let window = StandardMaterial {
            emissive: LinearRgba::rgb(0.55, 0.31, 0.07),
            cull_mode: None,
            ..default()
        };
        let paint = Paint::like(&window, Finish::Daubed);
        assert_eq!(paint.glow, Vec4::new(0.55, 0.31, 0.07, 1.0));
        assert_eq!(Kind::from(&paint), Kind(Finish::Daubed, None));
        assert_eq!(paint.gloss.z, 0.0);
        let cloth = StandardMaterial {
            double_sided: true,
            ..default()
        };
        assert_eq!(Paint::like(&cloth, Finish::Smooth).gloss.z, 1.0);
        let rouge = StandardMaterial {
            base_color: Color::srgba(0.9, 0.5, 0.4, 0.6),
            alpha_mode: AlphaMode::Blend,
            ..default()
        };
        let paint = Paint::like(&rouge, Finish::Smooth);
        assert_eq!((paint.color.w, paint.glow.w), (0.6, 0.0));
        assert_eq!(paint.alpha_mode(), AlphaMode::Blend);
    }

    #[test]
    fn only_who_plays_is_repainted() {
        let mut app = App::new();
        app.init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Paint>>()
            .add_systems(Update, repaint);
        let plain = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let world = app.world_mut();
        let player = world.spawn((Joined, MeshMaterial3d(plain.clone()))).id();
        let elsewhere = world.spawn(MeshMaterial3d(plain)).id();
        app.update();
        let world = app.world();
        assert!(world.get::<MeshMaterial3d<Paint>>(player).is_some());
        assert!(
            world
                .get::<MeshMaterial3d<StandardMaterial>>(player)
                .is_none()
        );
        assert!(
            world
                .get::<MeshMaterial3d<StandardMaterial>>(elsewhere)
                .is_some()
        );
    }
}
