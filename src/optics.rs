//! What the picture goes through between the scene and the screen. Everything here works from the
//! depth of the finished scene, so every object gets it, whatever shader drew it: shade where
//! things meet, thin shadows at their feet, reflections in standing water, the air in the
//! distance, and how each pixel has moved. That movement feeds temporal anti-aliasing and motion
//! blur. Low graphics has none of this.

use bevy::{
    camera::CameraUpdateSystems,
    core_pipeline::{
        Core3d, Core3dSystems, FullscreenShader,
        prepass::{MOTION_VECTOR_PREPASS_FORMAT, MotionVectorPrepass, ViewPrepassTextures},
        tonemapping::Tonemapping,
    },
    diagnostic::FrameCount,
    image::ToExtents,
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        camera::{ExtractedCamera, MipBias, TemporalJitter},
        extract_component::{
            ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin,
            UniformComponentPlugin,
        },
        render_resource::{
            BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
            CachedRenderPipelineId, ColorTargetState, ColorWrites, FilterMode, FragmentState,
            LoadOp, Operations, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor,
            RenderPipelineDescriptor, Sampler, SamplerBindingType, SamplerDescriptor, ShaderStages,
            ShaderType, StoreOp, TextureDescriptor, TextureDimension, TextureFormat,
            TextureSampleType, TextureUsages, TextureView,
            binding_types::{sampler, texture_2d, uniform_buffer},
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::{CachedTexture, TextureCache},
        view::{
            ColorGrading, ExtractedView, ViewDepthStencilTexture, ViewTarget, ViewUniform,
            ViewUniformOffset, ViewUniforms,
        },
    },
};

use crate::{farm::Farm, startup::Session, world::YardCamera};

/// How much of each frame the shutter stands open. Enough to smooth a run, not to smear it.
const SHUTTER: f32 = 0.12;
/// A camera that goes further than this in one frame has cut to another place.
const CUT: f32 = 2.5;

#[derive(Component, ExtractComponent, ShaderType, Clone, Copy, Default)]
#[extract_app(RenderApp)]
pub(crate) struct Optics {
    /// Where the camera's view fell in the frame before.
    before: Mat4,
    now: Mat4,
    /// Toward the sun, and how strongly it casts shadows.
    sun: Vec4,
    /// The colour of the air, and how thick it is.
    air: Vec4,
    /// The colour of the air toward the sun. w: how far off it starts.
    glow: Vec4,
    /// x: how high the open water stands. y: the time. z: how
    /// thick the ground mist is. w: which frame this is, for the noise.
    look: Vec4,
    /// x: 1 when the camera has just cut to another place. y: how long the shutter stands open.
    cut: Vec4,
}

/// Everything a full-graphics camera wears for its lens.
pub(crate) fn lens() -> impl Bundle {
    (
        Camera3d {
            depth_texture_usages: (TextureUsages::RENDER_ATTACHMENT
                | TextureUsages::TEXTURE_BINDING)
                .into(),
            ..default()
        },
        Optics::default(),
        Msaa::Off,
        // Each frame looks a hair to one side, and `settle` lays them over each other.
        TemporalJitter::default(),
        MipBias(-0.7),
        MotionVectorPrepass,
        Tonemapping::AcesFitted,
    )
}

/// Follows the camera, the sun and the weather.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn focus(
    time: Res<Time>,
    farm: Option<Res<Farm>>,
    session: Res<State<Session>>,
    air: Res<ClearColor>,
    ambient: Res<GlobalAmbientLight>,
    suns: Query<(&DirectionalLight, &GlobalTransform)>,
    mut cameras: Query<
        (
            Entity,
            &Camera,
            &GlobalTransform,
            &mut Optics,
            &mut ColorGrading,
        ),
        With<YardCamera>,
    >,
    mut stood: Local<Option<(Entity, Vec3, Vec3)>>,
    mut frame: Local<u32>,
) {
    *frame = (*frame + 1) % 64;
    let sun = suns
        .iter()
        .max_by(|a, b| a.0.illuminance.total_cmp(&b.0.illuminance));
    let (indoors, diving) = farm
        .as_ref()
        .map_or((false, false), |farm| (farm.is_indoors(), farm.is_diving()));
    // The match has a fine afternoon of its own, whatever the farm's weather.
    let pitch = *session.get() == Session::Pitch;
    let mist = if pitch {
        0.0
    } else {
        crate::weather::at(time.elapsed_secs_wrapped()).mist
    };
    let calm = crate::farm::calm();
    for (entity, camera, place, mut optics, mut grading) in &mut cameras {
        if !camera.is_active {
            continue;
        }
        let now = camera.clip_from_view() * place.to_matrix().inverse();
        let (at, ahead) = (place.translation(), place.forward().as_vec3());
        let cut = stood.is_none_or(|(who, was, faced)| {
            who != entity || was.distance(at) > CUT || faced.dot(ahead) < 0.97
        });
        *stood = Some((entity, at, ahead));
        let light = sun.map_or(Vec3::ONE, |(sun, _)| sun.color.to_linear().to_vec3());
        let strength = sun.map_or(0.0, |(sun, _)| (sun.illuminance / 8_000.0).min(1.2));
        let sky = air.0.to_linear().to_vec3();
        // The air begins past what the camera looks at, so the farmer always stands clear.
        let reach = (at.y / (-ahead.y).max(0.2)).clamp(6.0, 60.0);
        let thick = if indoors || diving {
            0.0
        } else {
            0.010 + 0.045 * mist
        };
        // The hills behind the pitch are painted, air and all.
        let thick = if pitch { 0.002 } else { thick };
        *optics = Optics {
            before: if cut { now } else { optics.now },
            now,
            sun: sun
                .map_or(Vec3::Y, |(_, place)| place.back().as_vec3())
                .extend(strength),
            air: (sky * 0.92).extend(thick),
            glow: (sky * 0.6 + light * 0.42 * strength).extend(reach),
            look: Vec4::new(
                if indoors || diving {
                    -1.0e4
                } else {
                    crate::farm::SEA_LEVEL
                },
                time.elapsed_secs_wrapped(),
                if indoors || diving {
                    0.0
                } else {
                    0.05 + 0.5 * mist
                },
                *frame as f32,
            ),
            // Page setting and system setting alike: nothing smears for those who asked for calm.
            cut: Vec4::new(f32::from(cut), if calm { 0.0 } else { SHUTTER }, 0.0, 0.0),
        };
        // The eye opens as the light goes, and sees less colour by it.
        let lux = sun.map_or(0.0, |(sun, _)| sun.illuminance);
        let late = ((1.0 - ambient.brightness / 1_900.0 - lux / 20_800.0) / 0.775).clamp(0.0, 1.0);
        (grading.global.exposure, grading.global.post_saturation) = if pitch {
            (-0.10, 1.08)
        } else if indoors {
            (0.08, 0.96)
        } else if diving {
            (0.55, 1.12)
        } else {
            (0.22 + 0.90 * late, 1.04 - 0.18 * late)
        };
    }
}

#[derive(Resource)]
struct Bench {
    layout: BindGroupLayoutDescriptor,
    moved_layout: BindGroupLayoutDescriptor,
    settle_layout: BindGroupLayoutDescriptor,
    noted_layout: BindGroupLayoutDescriptor,
    smear_layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    air: CachedRenderPipelineId,
    moved: CachedRenderPipelineId,
    settle: CachedRenderPipelineId,
    noted: CachedRenderPipelineId,
    smear: CachedRenderPipelineId,
}

fn set_up(
    mut commands: Commands,
    device: Res<RenderDevice>,
    assets: Res<AssetServer>,
    fullscreen: Res<FullscreenShader>,
    cache: Res<PipelineCache>,
) {
    // Depth is read as plain numbers: WebGL 2 cannot sample it as depth.
    let depth = || texture_2d(TextureSampleType::Float { filterable: false });
    let layout = BindGroupLayoutDescriptor::new(
        "optics_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                uniform_buffer::<ViewUniform>(true),
                uniform_buffer::<Optics>(true),
                depth(),
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
            ),
        ),
    );
    let moved_layout = BindGroupLayoutDescriptor::new(
        "optics_moved_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                uniform_buffer::<ViewUniform>(true),
                uniform_buffer::<Optics>(true),
                depth(),
                depth(),
            ),
        ),
    );
    let settle_layout = BindGroupLayoutDescriptor::new(
        "optics_settle_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                uniform_buffer::<Optics>(true),
                texture_2d(TextureSampleType::Float { filterable: true }),
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                depth(),
                depth(),
            ),
        ),
    );
    let noted_layout = BindGroupLayoutDescriptor::new(
        "optics_noted_layout",
        &BindGroupLayoutEntries::single(ShaderStages::FRAGMENT, depth()),
    );
    let smear_layout = BindGroupLayoutDescriptor::new(
        "optics_smear_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                uniform_buffer::<Optics>(true),
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                depth(),
                depth(),
            ),
        ),
    );
    let pipeline =
        |label: &'static str, layout: &BindGroupLayoutDescriptor, path, format, count| {
            cache.queue_render_pipeline(RenderPipelineDescriptor {
                label: Some(label.into()),
                layout: vec![layout.clone()],
                vertex: fullscreen.to_vertex_state(),
                fragment: Some(FragmentState {
                    shader: assets.load(path),
                    targets: vec![
                        Some(ColorTargetState {
                            format,
                            blend: None,
                            write_mask: ColorWrites::ALL,
                        });
                        count
                    ],
                    ..default()
                }),
                ..default()
            })
        };
    let bench = Bench {
        air: pipeline(
            "optics_air",
            &layout,
            "shaders/air.wesl",
            TextureFormat::Rgba16Float,
            1,
        ),
        noted: pipeline(
            "optics_noted",
            &noted_layout,
            "shaders/noted.wesl",
            TextureFormat::R16Float,
            1,
        ),
        smear: pipeline(
            "optics_smear",
            &smear_layout,
            "shaders/smear.wesl",
            TextureFormat::Rgba16Float,
            1,
        ),
        settle: pipeline(
            "optics_settle",
            &settle_layout,
            "shaders/settle.wesl",
            TextureFormat::Rgba16Float,
            2,
        ),
        moved: pipeline(
            "optics_moved",
            &moved_layout,
            "shaders/moved.wesl",
            MOTION_VECTOR_PREPASS_FORMAT,
            1,
        ),
        sampler: device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..default()
        }),
        layout,
        moved_layout,
        settle_layout,
        noted_layout,
        smear_layout,
    };
    commands.insert_resource(bench);
}

/// The farm's scenery stands still, so it is left out of the pass that notes how things move, and
/// this fills in how the camera alone has carried it across the picture.
fn moved(
    view: ViewQuery<(
        &ViewUniformOffset,
        &DynamicUniformIndex<Optics>,
        &ViewDepthStencilTexture,
        &ViewPrepassTextures,
        &Kept,
    )>,
    bench: Option<Res<Bench>>,
    cache: Res<PipelineCache>,
    views: Res<ViewUniforms>,
    settings: Res<ComponentUniforms<Optics>>,
    mut ctx: RenderContext,
) {
    let (offset, index, depth, prepass, kept) = view.into_inner();
    let Some(bench) = bench else { return };
    let (Some(pipeline), Some(view), Some(settings), Some(depth), Some(target)) = (
        cache.get_render_pipeline(bench.moved),
        views.uniforms.binding(),
        settings.uniforms().binding(),
        depth.attachment.depth_stencil_views().depth_only_view(),
        prepass.motion_vectors_view(),
    ) else {
        return;
    };
    let group = ctx.render_device().create_bind_group(
        "optics_moved",
        &cache.get_bind_group_layout(&bench.moved_layout),
        &BindGroupEntries::sequential((view, settings, depth, &kept.noted.default_view)),
    );
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("optics_moved"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Load,
                store: StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, &group, &[offset.offset, index.index()]);
    pass.draw(0..3, 0..1);
}

/// Draws over the whole of `view`.
fn onto(view: &TextureView) -> Option<RenderPassColorAttachment<'_>> {
    Some(RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: Operations::default(),
    })
}

fn breathe(
    view: ViewQuery<(
        &ViewUniformOffset,
        &DynamicUniformIndex<Optics>,
        &ViewDepthStencilTexture,
        &ViewTarget,
    )>,
    bench: Option<Res<Bench>>,
    cache: Res<PipelineCache>,
    views: Res<ViewUniforms>,
    settings: Res<ComponentUniforms<Optics>>,
    mut ctx: RenderContext,
) {
    let (offset, index, depth, target) = view.into_inner();
    let Some(bench) = bench else { return };
    let (Some(pipeline), Some(view), Some(settings), Some(depth)) = (
        cache.get_render_pipeline(bench.air),
        views.uniforms.binding(),
        settings.uniforms().binding(),
        depth.attachment.depth_stencil_views().depth_only_view(),
    ) else {
        return;
    };
    let post = target.post_process_write();
    let group = ctx.render_device().create_bind_group(
        "optics_air",
        &cache.get_bind_group_layout(&bench.layout),
        &BindGroupEntries::sequential((view, settings, depth, post.source, &bench.sampler)),
    );
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("optics_air"),
        color_attachments: &[onto(post.destination)],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, &group, &[offset.offset, index.index()]);
    pass.draw(0..3, 0..1);
}

/// The last settled picture and the one being made, and how deep the things that move lie.
#[derive(Component)]
struct Kept {
    read: CachedTexture,
    write: CachedTexture,
    noted: CachedTexture,
}

fn jitter(frame: Res<FrameCount>, mut eyes: Query<&mut TemporalJitter, With<Optics>>) {
    // Halton (2, 3), which fills the pixel evenly in eight frames.
    const STEPS: [Vec2; 8] = [
        Vec2::new(0.0, 0.0),
        Vec2::new(0.0, -0.166_667),
        Vec2::new(-0.25, 0.166_667),
        Vec2::new(0.25, -0.388_889),
        Vec2::new(-0.375, -0.055_556),
        Vec2::new(0.125, 0.277_778),
        Vec2::new(-0.125, -0.277_778),
        Vec2::new(0.375, 0.055_556),
    ];
    for mut eye in &mut eyes {
        eye.offset = STEPS[frame.0 as usize % STEPS.len()];
    }
}

fn keep(
    mut commands: Commands,
    mut textures: ResMut<TextureCache>,
    device: Res<RenderDevice>,
    frame: Res<FrameCount>,
    eyes: Query<(Entity, &ExtractedView, &ExtractedCamera), With<Optics>>,
) {
    for (eye, view, camera) in &eyes {
        let Some(size) = camera.physical_target_size else {
            continue;
        };
        let mut picture = |label, format| {
            textures.get(
                &device,
                TextureDescriptor {
                    label: Some(label),
                    size: size.to_extents(),
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format,
                    usage: TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                },
            )
        };
        let (a, b) = (
            picture("optics_kept_a", view.target_format),
            picture("optics_kept_b", view.target_format),
        );
        let noted = picture("optics_noted", TextureFormat::R16Float);
        let (read, write) = if frame.0.is_multiple_of(2) {
            (a, b)
        } else {
            (b, a)
        };
        commands.entity(eye).insert(Kept { read, write, noted });
    }
}

fn settle(
    view: ViewQuery<(
        &DynamicUniformIndex<Optics>,
        &ViewDepthStencilTexture,
        &ViewPrepassTextures,
        &ViewTarget,
        &Kept,
    )>,
    bench: Option<Res<Bench>>,
    cache: Res<PipelineCache>,
    settings: Res<ComponentUniforms<Optics>>,
    mut ctx: RenderContext,
) {
    let (index, depth, prepass, target, kept) = view.into_inner();
    let Some(bench) = bench else { return };
    let (Some(pipeline), Some(settings), Some(depth), Some(moved)) = (
        cache.get_render_pipeline(bench.settle),
        settings.uniforms().binding(),
        depth.attachment.depth_stencil_views().depth_only_view(),
        prepass.motion_vectors_view(),
    ) else {
        return;
    };
    let post = target.post_process_write();
    let group = ctx.render_device().create_bind_group(
        "optics_settle",
        &cache.get_bind_group_layout(&bench.settle_layout),
        &BindGroupEntries::sequential((
            settings,
            post.source,
            &kept.read.default_view,
            &bench.sampler,
            moved,
            depth,
        )),
    );
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("optics_settle"),
        color_attachments: &[onto(post.destination), onto(&kept.write.default_view)],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, &group, &[index.index()]);
    pass.draw(0..3, 0..1);
}

/// Between the movers and the scenery: see `noted.wesl`.
fn note(
    view: ViewQuery<(&ViewDepthStencilTexture, &Kept)>,
    bench: Option<Res<Bench>>,
    cache: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    let (depth, kept) = view.into_inner();
    let Some(bench) = bench else { return };
    let (Some(pipeline), Some(depth)) = (
        cache.get_render_pipeline(bench.noted),
        depth.attachment.depth_stencil_views().depth_only_view(),
    ) else {
        return;
    };
    let group = ctx.render_device().create_bind_group(
        "optics_noted",
        &cache.get_bind_group_layout(&bench.noted_layout),
        &BindGroupEntries::single(depth),
    );
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("optics_noted"),
        color_attachments: &[onto(&kept.noted.default_view)],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, &group, &[]);
    pass.draw(0..3, 0..1);
}

fn smear(
    view: ViewQuery<(
        &DynamicUniformIndex<Optics>,
        &ViewDepthStencilTexture,
        &ViewPrepassTextures,
        &ViewTarget,
    )>,
    bench: Option<Res<Bench>>,
    cache: Res<PipelineCache>,
    settings: Res<ComponentUniforms<Optics>>,
    mut ctx: RenderContext,
) {
    let (index, depth, prepass, target) = view.into_inner();
    let Some(bench) = bench else { return };
    let (Some(pipeline), Some(settings), Some(depth), Some(moved)) = (
        cache.get_render_pipeline(bench.smear),
        settings.uniforms().binding(),
        depth.attachment.depth_stencil_views().depth_only_view(),
        prepass.motion_vectors_view(),
    ) else {
        return;
    };
    let post = target.post_process_write();
    let group = ctx.render_device().create_bind_group(
        "optics_smear",
        &cache.get_bind_group_layout(&bench.smear_layout),
        &BindGroupEntries::sequential((settings, post.source, &bench.sampler, moved, depth)),
    );
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("optics_smear"),
        color_attachments: &[onto(post.destination)],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, &group, &[index.index()]);
    pass.draw(0..3, 0..1);
}

pub(crate) struct OpticsPlugin;

impl Plugin for OpticsPlugin {
    fn build(&self, app: &mut App) {
        if crate::quality::low() {
            return;
        }
        app.add_plugins((
            ExtractComponentPlugin::<Optics>::default(),
            UniformComponentPlugin::<Optics>::default(),
        ))
        .add_systems(
            PostUpdate,
            (focus, crate::heavens::heavens)
                .after(TransformSystems::Propagate)
                .after(CameraUpdateSystems),
        );
        let Some(render) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render
            .add_systems(RenderStartup, set_up)
            .add_systems(
                Render,
                (
                    jitter.in_set(RenderSystems::PrepareViews),
                    keep.in_set(RenderSystems::PrepareResources),
                ),
            )
            .add_systems(
                Core3d,
                note.after(Core3dSystems::Prepass)
                    .before(Core3dSystems::MainPass),
            )
            .add_systems(
                Core3d,
                (moved, breathe, settle, smear)
                    .chain()
                    .in_set(Core3dSystems::EarlyPostProcess),
            );
    }
}
