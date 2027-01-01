//! The way into the goal once more on the desktop, as `football-replay.js` has it in the browser: a
//! camcorder whose folded-out screen the view turns to, or an old television it comes back to. The
//! match and what the tape writes over it are bent onto the screen in each picture.

use std::collections::BTreeMap;

use bevy::{
    asset::{AssetLoader, LoadContext, RenderAssetUsages, io::Reader},
    camera::{ImageRenderTarget, RenderTarget},
    core_pipeline::{Core3d, Core3dSystems, FullscreenShader},
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    render::{
        RenderApp, RenderStartup,
        extract_component::{
            ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin,
            UniformComponentPlugin,
        },
        render_asset::RenderAssets,
        render_resource::{
            BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
            CachedRenderPipelineId, ColorTargetState, ColorWrites, FilterMode, FragmentState,
            Operations, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor,
            RenderPipelineDescriptor, Sampler, SamplerBindingType, SamplerDescriptor, ShaderStages,
            ShaderType, TextureFormat, TextureSampleType,
            binding_types::{sampler, texture_2d, uniform_buffer},
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::GpuImage,
        view::ViewTarget,
    },
    tasks::{AsyncComputeTaskPool, Task, block_on, futures_lite::future},
    ui_render::ui_pass,
    window::PrimaryWindow,
};
use serde::Deserialize;

use super::Kickabout;
use crate::{desktop_settings::Settings, resolution::sheet, startup::Session, world::YardCamera};

/// How many pictures are kept ready ahead of the one that shows.
const AHEAD: usize = 8;
/// What the pictures of each way in are called, in the order of `desktop_settings::REPLAYS`.
const WAYS: [&str; 2] = ["turn", "tv"];

/// The pictures for one shape of window, as the two `render-football-*.py` pack them.
#[derive(Asset, TypePath)]
pub(crate) struct Pack {
    about: About,
    pictures: Vec<Vec<u8>>,
}

#[derive(Deserialize)]
struct About {
    size: [f32; 2],
    /// Where the corners of the screen are in each, from its top left and round.
    corners: Vec<[f32; 8]>,
    lengths: Vec<usize>,
    /// Whether the last picture stays while the goal plays.
    #[serde(default)]
    stays: bool,
    /// How far in the corners of the screen begin to turn.
    #[serde(default)]
    round: [f32; 2],
}

fn unpack(bytes: &[u8]) -> Option<Pack> {
    let (long, rest) = bytes.split_first_chunk::<4>()?;
    let (about, mut rest) = rest.split_at_checked(u32::from_le_bytes(*long) as usize)?;
    let about: About = serde_json::from_slice(about).ok()?;
    let mut pictures = Vec::with_capacity(about.lengths.len());
    for &length in &about.lengths {
        let (picture, after) = rest.split_at_checked(length)?;
        pictures.push(picture.to_vec());
        rest = after;
    }
    (pictures.len() > 1 && pictures.len() == about.corners.len())
        .then_some(Pack { about, pictures })
}

#[derive(Default, TypePath)]
struct Unpack;

impl AssetLoader for Unpack {
    type Asset = Pack;
    type Settings = ();
    type Error = std::io::Error;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        _: &mut LoadContext<'_>,
    ) -> Result<Pack, std::io::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        unpack(&bytes).ok_or_else(|| std::io::Error::other("not the pictures of a replay"))
    }

    fn extensions(&self) -> &[&str] {
        &["bin"]
    }
}

/// Takes the corners of a unit square, from its top left and round, to four points.
fn onto([x0, y0, x1, y1, x2, y2, x3, y3]: [f32; 8]) -> Mat3 {
    let [dx1, dx2, dx3] = [x1 - x2, x3 - x2, x0 - x1 + x2 - x3];
    let [dy1, dy2, dy3] = [y1 - y2, y3 - y2, y0 - y1 + y2 - y3];
    let under = dx1 * dy2 - dx2 * dy1;
    let g = (dx3 * dy2 - dx2 * dy3) / under;
    let h = (dx1 * dy3 - dx3 * dy1) / under;
    Mat3::from_cols(
        Vec3::new(x1 - x0 + g * x1, y1 - y0 + g * y1, g),
        Vec3::new(x3 - x0 + h * x3, y3 - y0 + h * y3, h),
        Vec3::new(x0, y0, 1.0),
    )
}

fn smooth(share: f32) -> f32 {
    let at = share.clamp(0.0, 1.0);
    at * at * (3.0 - 2.0 * at)
}

/// What the camera shows is on the glass of something.
#[derive(Component, ExtractComponent, ShaderType, Clone, Copy, Default, Debug, PartialEq)]
#[extract_app(RenderApp)]
pub(crate) struct Glass {
    /// From the window to the screen, both from none to one.
    way: Mat3,
    /// What part of the screen the match covers, and what part the lettering: left, top, width and
    /// height.
    field: Vec4,
    tube: Vec4,
    /// What part of the picture behind it the window shows.
    bench: Vec4,
    /// How far in the corners begin to turn. z: 1 with a picture behind. w: how much snow there is.
    round: Vec4,
    /// x, y: the size of the window. z: the time. w: 1 while the tape runs back.
    look: Vec4,
}

/// The picture behind it, and the lettering.
#[derive(Component, ExtractComponent, Clone)]
#[extract_app(RenderApp)]
pub(crate) struct Behind {
    bench: Handle<Image>,
    tube: Handle<Image>,
}

const WHOLE: Vec4 = Vec4::new(0.0, 0.0, 1.0, 1.0);

/// Where everything goes in a window of `size` with picture `index` behind.
fn laid(about: &About, index: usize, size: Vec2) -> Glass {
    let last = about.corners.len() - 1;
    let [across, down] = about.size;
    let scale = (size.x / across).max(size.y / down);
    let over = Vec2::new(across, down) * scale / size;
    let place = |spots: [f32; 8]| {
        let mut at = spots;
        for (axis, value) in at.iter_mut().enumerate() {
            *value = (*value - 0.5) * over[axis % 2] + 0.5;
        }
        at
    };
    // Where the screen is the whole window, the match is just what that shows of it. Elsewhere it
    // covers the screen.
    let [x0, y0, _, _, x1, y1, ..] = place(about.corners[if about.stays { 0 } else { last }]);
    let (wide, high) = (x1 - x0, y1 - y0);
    let whole = Vec4::new(-x0 / wide, -y0 / high, 1.0 / wide, 1.0 / high);
    let wider = high / wide;
    let (wide, high) = (wider.max(1.0), (1.0 / wider).max(1.0));
    let cover = Vec4::new((1.0 - wide) / 2.0, (1.0 - high) / 2.0, wide, high);
    let along = index as f32 / last as f32;
    let share = if about.stays {
        1.0 - smooth(along / 0.35)
    } else {
        smooth((along - 0.4) / 0.6)
    };
    let way = onto(place(about.corners[index])).inverse();
    // Between the two, it grows or moves by what it would leave bare of the screen in the window.
    let mut field = cover.lerp(whole, share);
    let ends = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(|end| {
        let on = way * end.extend(1.0);
        (on.xy() / on.z).clamp(Vec2::ZERO, Vec2::ONE)
    });
    let from = ends.into_iter().reduce(Vec2::min).unwrap_or(Vec2::ZERO);
    let to = ends.into_iter().reduce(Vec2::max).unwrap_or(Vec2::ONE);
    let wide = field.zw() * ((to - from) / field.zw()).max_element().max(1.0);
    let at = field.xy().max(to - wide).min(from);
    field = Vec4::new(at.x, at.y, wide.x, wide.y);
    let start = (Vec2::ONE - 1.0 / over) / 2.0;
    let shown = 1.0 / over;
    Glass {
        way,
        field,
        tube: WHOLE.lerp(whole, share),
        bench: Vec4::new(start.x, start.y, shown.x, shown.y),
        round: Vec4::new(about.round[0], about.round[1], 1.0, 0.0),
        look: Vec4::ZERO,
    }
}

/// The two ways in, and how far the one that is next or showing has got.
#[derive(Resource)]
pub(crate) struct Screens {
    /// For a wide window and a tall one each.
    packs: [[Handle<Pack>; 2]; 2],
    /// Which comes next, where they take turns.
    next: usize,
    /// Whose pictures are being made ready.
    of: Option<[usize; 2]>,
    making: BTreeMap<usize, Task<Option<Image>>>,
    made: BTreeMap<usize, Handle<Image>>,
    showing: bool,
    shown: Option<usize>,
    lettering: Handle<Image>,
}

/// Draws what the tape writes, apart from everything else there is to read.
#[derive(Component)]
pub(super) struct Writer;

pub(super) fn load(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    let lettering = images.add(sheet(UVec2::ONE));
    commands.spawn((
        Writer,
        DespawnOnExit(Session::Pitch),
        Camera2d,
        Camera {
            order: -1,
            is_active: false,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
        Msaa::Off,
        RenderTarget::Image(lettering.clone().into()),
    ));
    commands.insert_resource(Screens {
        packs: WAYS.map(|way| {
            ["wide", "tall"].map(|shape| assets.load(format!("farm/football/{way}-{shape}.bin")))
        }),
        next: 0,
        of: None,
        making: default(),
        made: default(),
        showing: false,
        shown: None,
        lettering,
    });
}

/// Keeps the pictures coming, and the match on the screen in the one that shows.
#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    mut commands: Commands,
    time: Res<Time<Real>>,
    game: Res<Kickabout>,
    settings: Res<Settings>,
    packs: Res<Assets<Pack>>,
    mut images: ResMut<Assets<Image>>,
    mut screens: ResMut<Screens>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<Entity, With<YardCamera>>,
    mut writers: Query<(&mut Camera, &mut RenderTarget), With<Writer>>,
) {
    let (Ok(eye), Ok(window), Ok((mut writer, mut target))) =
        (cameras.single(), windows.single(), writers.single_mut())
    else {
        return;
    };
    let size = window.physical_size();
    if size.min_element() == 0 {
        return;
    }
    let screens = &mut *screens;
    let replay = game.replay.as_ref();
    if screens.showing && replay.is_none() {
        // The other one from here on, where they take turns.
        screens.next += 1;
        screens.showing = false;
        screens.of = None;
        writer.is_active = false;
        commands.entity(eye).remove::<(Glass, Behind)>();
    }
    let way = match settings.replay {
        0 => screens.next % WAYS.len(),
        chosen => chosen - 1,
    };
    let way = [way, usize::from(size.x <= size.y)];
    // Not to another one in the middle of it.
    if screens.of.is_none() || (!screens.showing && screens.of != Some(way)) {
        screens.of = Some(way);
        screens.shown = None;
        screens.making.clear();
        screens.made.clear();
    }
    let pack = screens
        .of
        .filter(|_| !game.steady)
        .and_then(|[way, shape]| packs.get(&screens.packs[way][shape]));
    let last = pack.map_or(0, |pack| pack.pictures.len() - 1);
    let wanted = replay.map_or(0, |replay| {
        (replay.turned() * (last + 1) as f32).floor() as usize
    });
    let over = wanted > last;
    let wanted = wanted.min(last);
    if let Some(pack) = pack {
        make(screens, pack, wanted);
    }
    let Screens {
        making,
        made,
        shown,
        ..
    } = screens;
    making.retain(|&index, task| {
        let Some(picture) = block_on(future::poll_once(task)) else {
            return true;
        };
        if let Some(picture) = picture {
            made.insert(index, images.add(picture));
        }
        false
    });
    let Some(replay) = replay else { return };
    if !screens.showing {
        screens.showing = true;
        writer.is_active = true;
    }
    let sheet_size = images.get(&screens.lettering).map(|sheet| sheet.size());
    if sheet_size != Some(size) {
        screens.lettering = images.add(sheet(size));
        *target = RenderTarget::Image(ImageRenderTarget {
            handle: screens.lettering.clone(),
            scale_factor: window.scale_factor(),
        });
    }
    // The latest picture that is ready, so that the match never slides off the screen in it.
    if let Some((&ready, _)) = made.range(..=wanted).next_back() {
        *shown = Some(shown.map_or(ready, |was| was.max(ready)));
        made.retain(|&index, _| Some(index) >= *shown);
    }
    let behind = pack
        .filter(|pack| !over || pack.about.stays)
        .zip(*shown)
        .and_then(|(pack, index)| Some((pack, index, made.get(&index)?.clone())));
    let (mut glass, bench) = match behind {
        Some((pack, index, picture)) => (laid(&pack.about, index, size.as_vec2()), picture),
        None => (
            Glass {
                way: Mat3::IDENTITY,
                field: WHOLE,
                tube: WHOLE,
                bench: WHOLE,
                ..default()
            },
            screens.lettering.clone(),
        ),
    };
    // Snow, as it comes on.
    let since = (replay.since() - 0.12) / 0.5;
    if !game.steady && (0.0..1.0).contains(&since) {
        glass.round.w = 0.95 * (since / 0.25).min((1.0 - since) / 0.4).min(1.0);
    }
    glass.look = Vec4::new(
        size.x as f32,
        size.y as f32,
        time.elapsed_secs_wrapped(),
        f32::from(replay.rewinds() && !game.steady),
    );
    let tube = screens.lettering.clone();
    commands.entity(eye).insert((glass, Behind { bench, tube }));
}

/// Starts on the next few pictures that are not ready yet.
fn make(screens: &mut Screens, pack: &Pack, wanted: usize) {
    let from = screens.shown.map_or(0, |shown| shown.max(wanted));
    for index in from..pack.pictures.len().min(from + AHEAD + 1) {
        if screens.making.contains_key(&index) || screens.made.contains_key(&index) {
            continue;
        }
        let bytes = pack.pictures[index].clone();
        let task = AsyncComputeTaskPool::get().spawn(async move { picture(&bytes) });
        screens.making.insert(index, task);
    }
}

fn picture(bytes: &[u8]) -> Option<Image> {
    let mut picture = Image::from_buffer(
        bytes,
        ImageType::Extension("webp"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        RenderAssetUsages::RENDER_WORLD,
    )
    .inspect_err(|error| warn!("A picture of the replay: {error}"))
    .ok()?;
    // Here, or the game would stop to make them every time another one shows.
    crate::mipmaps::add_levels(&mut picture);
    Some(picture)
}

pub(super) fn put_away(mut commands: Commands, cameras: Query<Entity, With<YardCamera>>) {
    for eye in &cameras {
        commands.entity(eye).remove::<(Glass, Behind)>();
    }
    commands.remove_resource::<Screens>();
}

#[derive(Resource)]
struct Bench {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    /// One for each kind of picture a camera may draw into.
    pipelines: [(TextureFormat, CachedRenderPipelineId); 3],
}

fn set_up(
    mut commands: Commands,
    device: Res<RenderDevice>,
    assets: Res<AssetServer>,
    fullscreen: Res<FullscreenShader>,
    cache: Res<PipelineCache>,
) {
    let picture = || texture_2d(TextureSampleType::Float { filterable: true });
    let layout = BindGroupLayoutDescriptor::new(
        "replay_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                uniform_buffer::<Glass>(true),
                picture(),
                picture(),
                picture(),
                sampler(SamplerBindingType::Filtering),
            ),
        ),
    );
    let pipelines = [
        TextureFormat::Rgba16Float,
        TextureFormat::Rgba8UnormSrgb,
        TextureFormat::Bgra8UnormSrgb,
    ]
    .map(|format| {
        let id = cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some("replay".into()),
            layout: vec![layout.clone()],
            vertex: fullscreen.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: assets.load("shaders/replay.wesl"),
                targets: vec![Some(ColorTargetState {
                    format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                ..default()
            }),
            ..default()
        });
        (format, id)
    });
    commands.insert_resource(Bench {
        layout,
        sampler: device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..default()
        }),
        pipelines,
    });
}

fn bend(
    view: ViewQuery<(&DynamicUniformIndex<Glass>, &Behind, &ViewTarget)>,
    bench: Option<Res<Bench>>,
    cache: Res<PipelineCache>,
    settings: Res<ComponentUniforms<Glass>>,
    images: Res<RenderAssets<GpuImage>>,
    mut ctx: RenderContext,
) {
    let (index, behind, target) = view.into_inner();
    let Some(bench) = bench else { return };
    let pipeline = bench
        .pipelines
        .iter()
        .find(|(format, _)| *format == target.main_texture_format())
        .and_then(|(_, id)| cache.get_render_pipeline(*id));
    let (Some(pipeline), Some(settings), Some(picture), Some(tube)) = (
        pipeline,
        settings.uniforms().binding(),
        images.get(&behind.bench),
        images.get(&behind.tube),
    ) else {
        return;
    };
    let post = target.post_process_write();
    let group = ctx.render_device().create_bind_group(
        "replay",
        &cache.get_bind_group_layout(&bench.layout),
        &BindGroupEntries::sequential((
            settings,
            post.source,
            &picture.texture_view,
            &tube.texture_view,
            &bench.sampler,
        )),
    );
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("replay"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: post.destination,
            depth_slice: None,
            resolve_target: None,
            ops: Operations::default(),
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, &group, &[index.index()]);
    pass.draw(0..3, 0..1);
}

pub(super) struct ScreenPlugin;

impl Plugin for ScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<Pack>()
            .init_asset_loader::<Unpack>()
            .add_plugins((
                ExtractComponentPlugin::<Glass>::default(),
                ExtractComponentPlugin::<Behind>::default(),
                UniformComponentPlugin::<Glass>::default(),
            ));
        let Some(render) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render.add_systems(RenderStartup, set_up).add_systems(
            Core3d,
            bend.after(Core3dSystems::PostProcess).before(ui_pass),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(name: &str) -> Pack {
        let path = format!(
            "{}/assets/farm/football/{name}.bin",
            env!("CARGO_MANIFEST_DIR")
        );
        unpack(&std::fs::read(path).unwrap()).unwrap()
    }

    #[test]
    fn every_way_in_unpacks_into_pictures() {
        for name in ["turn-wide", "turn-tall", "tv-wide", "tv-tall"] {
            let pack = pack(name);
            let [wide, high] = pack.about.size;
            for index in [0, pack.pictures.len() - 1] {
                let size = picture(&pack.pictures[index]).unwrap().size();
                assert_eq!(size.as_vec2(), Vec2::new(wide, high), "{name}");
            }
        }
        assert!(unpack(&[9, 0, 0, 0, 1]).is_none());
    }

    /// Where a point lands, as the shader works it out.
    fn through(way: Mat3, at: Vec2) -> Vec2 {
        let on = way * at.extend(1.0);
        on.xy() / on.z
    }

    #[test]
    fn the_corners_of_the_screen_are_found_again() {
        let spots = [0.1, 0.2, 0.7, 0.25, 0.65, 0.8, 0.15, 0.9];
        let back = onto(spots).inverse();
        for (at, wish) in spots
            .chunks(2)
            .zip([Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y])
        {
            let found = through(back, Vec2::new(at[0], at[1]));
            assert!(found.distance(wish) < 1e-4, "{found} {wish}");
        }
    }

    #[test]
    fn the_match_fills_the_window_where_the_camcorder_ends_and_the_television_starts() {
        for (name, size) in [
            ("turn-wide", Vec2::new(1600.0, 900.0)),
            ("tv-wide", Vec2::new(1080.0, 720.0)),
            ("turn-tall", Vec2::new(500.0, 900.0)),
        ] {
            let pack = pack(name);
            let index = if pack.about.stays {
                0
            } else {
                pack.pictures.len() - 1
            };
            let glass = laid(&pack.about, index, size);
            for at in [Vec2::ZERO, Vec2::splat(0.5), Vec2::ONE] {
                let on = through(glass.way, at);
                let found = (on - glass.field.xy()) / glass.field.zw();
                assert!(found.distance(at) < 2e-3, "{name}: {at} {found}");
            }
        }
    }

    #[test]
    fn the_match_covers_the_screen_all_the_way() {
        for name in ["turn-wide", "turn-tall", "tv-wide", "tv-tall"] {
            let pack = pack(name);
            for index in 0..pack.pictures.len() {
                let glass = laid(&pack.about, index, Vec2::new(1280.0, 720.0));
                let (from, to) = (glass.field.xy(), glass.field.xy() + glass.field.zw());
                for spot in 0..121 {
                    let at = Vec2::new((spot % 11) as f32, (spot / 11) as f32) / 10.0;
                    let on = through(glass.way, at);
                    let seen = on.cmpge(Vec2::ZERO).all() && on.cmple(Vec2::ONE).all();
                    let bare = on.cmplt(from - 1e-3).any() || on.cmpgt(to + 1e-3).any();
                    assert!(!(bare && seen), "{name} {index}: {at} {on}");
                }
            }
        }
    }
}
