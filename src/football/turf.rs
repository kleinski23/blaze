//! What the ground is drawn with, and the grass that grows on it. They are most of the picture, so
//! they have a shader of their own that does a good deal less than the one for everything else.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey, MeshPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

/// How much of the sun is gone in the shade of a tree.
const SHADE: f32 = 0.96;

/// One of the pictures behind the pitch. It has its light in it.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(crate) struct Backdrop {
    #[texture(0)]
    #[sampler(1)]
    pub(super) picture: Handle<Image>,
    /// How early it is drawn, for one that is clear where nothing stands.
    pub(super) clear: Option<f32>,
}

impl Material for Backdrop {
    fn alpha_mode(&self) -> AlphaMode {
        if self.clear.is_some() {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        }
    }

    fn depth_bias(&self) -> f32 {
        self.clear.unwrap_or(0.0)
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/backdrop.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        crate::quality::lighten(descriptor);
        if key.mesh_key.contains(MeshPipelineKey::BLEND_ALPHA)
            && let Some(fragment) = &mut descriptor.fragment
        {
            fragment.shader_defs.push("CLEAR".into());
        }
        // It is looked at from within.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(crate) struct Turf {
    /// x: how far the blades stand out. y: how much sky light reaches the ground. z: how much of
    /// the painter's washes lies on it. w: how deep the shade of the trees about it is.
    #[uniform(0)]
    look: Vec4,
}

impl Default for Turf {
    fn default() -> Self {
        Self {
            look: Vec4::new(0.72, 0.82, 1.35, SHADE),
        }
    }
}

impl Material for Turf {
    fn fragment_shader() -> ShaderRef {
        "shaders/turf.wesl".into()
    }

    // Nothing lies under level ground to be hidden or shaded by it.
    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// Long grass, lit like level ground and stirred as on the farm.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(crate) struct Blades {
    #[uniform(0)]
    look: Vec4,
    /// As `meadow.wesl` has it. x and y: where the farmer stands, who is nowhere near. z: how
    /// hard the wind blows.
    #[uniform(100)]
    stir: Vec4,
    #[uniform(101)]
    snow: Vec4,
}

impl Default for Blades {
    fn default() -> Self {
        Self {
            look: Vec4::new(0.0, 0.62, 0.0, SHADE),
            stir: Vec4::new(1e6, 1e6, 1.0, 0.0),
            snow: Vec4::ZERO,
        }
    }
}

impl Material for Blades {
    fn vertex_shader() -> ShaderRef {
        "shaders/meadow.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/turf.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // A leaf is seen from either side.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}
