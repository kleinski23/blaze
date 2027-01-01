use bevy::{
    camera::visibility::RenderLayers,
    picking::hover::Hovered,
    prelude::*,
    render::{ExtractSchedule, MainWorld, RenderApp, render_resource::PipelineCache},
};

use crate::{
    aside::{self, Aside},
    custom_world, farm,
};

pub(crate) struct Opening;

/// Seconds the curtain waits for the yard. A cold start in a browser can take over 30.
const PATIENCE: f32 = 90.0;

#[cfg(target_arch = "wasm32")]
pub(crate) fn mark(name: &str) {
    if let Some(performance) = web_sys::window().and_then(|window| window.performance()) {
        let _ = performance.mark(name);
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn mark_latest(name: &str) {
    if let Some(performance) = web_sys::window().and_then(|window| window.performance()) {
        performance.clear_marks_with_mark_name(name);
        let _ = performance.mark(name);
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, States)]
pub(crate) enum Session {
    #[default]
    SignIn,
    Character,
    LoadingSave,
    Yard,
    /// Football. The farm, if it has been set out, waits out of sight.
    Pitch,
}

#[derive(SystemSet, Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct YardSystems;

#[derive(Resource, Clone, Copy)]
pub(crate) struct Curtain {
    camera: Entity,
    idle_frames: u8,
    yard_started: f32,
    recap: Option<u64>,
    pressed: bool,
}

#[derive(Component)]
struct Page;

/// A button.
#[derive(Component)]
struct Action;

/// The wood of a button.
#[derive(Component)]
struct Grain;

/// The painting behind the pages.
#[derive(Component)]
struct Vista;

/// What runs while the farm loads.
#[derive(Component)]
struct Wait;

impl Curtain {
    /// As if the page's button was clicked.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn press(&mut self) {
        self.pressed = true;
    }
}

impl Plugin for Opening {
    fn build(&self, app: &mut App) {
        app.init_state::<Session>()
            .configure_sets(Update, YardSystems.run_if(in_state(Session::Yard)))
            .configure_sets(PostUpdate, YardSystems.run_if(in_state(Session::Yard)))
            .add_systems(OnEnter(Session::SignIn), sign_in)
            .add_systems(OnEnter(Session::Character), character)
            .add_systems(OnEnter(Session::LoadingSave), begin_load)
            .add_systems(Update, finish_load.run_if(in_state(Session::LoadingSave)))
            .add_systems(
                OnEnter(Session::Yard),
                (
                    show_recap.run_if(aside::first_visit),
                    aside::take_up.run_if(resource_exists::<Aside>),
                ),
            )
            .add_systems(OnExit(Session::Yard), aside::put)
            .add_systems(OnEnter(Session::Pitch), warm_up)
            .add_systems(
                Update,
                (advance, highlight, cover_window).run_if(resource_exists::<Curtain>),
            )
            .add_systems(
                Last,
                reveal.run_if(
                    in_state(Session::Yard)
                        .or_else(in_state(Session::Pitch))
                        .and_then(resource_exists::<Curtain>),
                ),
            );
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.add_systems(ExtractSchedule, check_pipelines);
            #[cfg(target_arch = "wasm32")]
            if pipeline_probe::enabled() {
                pipeline_probe::install(render);
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod pipeline_probe {
    use super::mark;
    use bevy::{
        prelude::*,
        render::{
            Render, RenderSystems,
            render_resource::{CachedPipelineState, PipelineCache, PipelineDescriptor},
        },
    };

    pub(super) fn enabled() -> bool {
        web_sys::window().is_some_and(|window| {
            window.location().search().is_ok_and(|query| {
                query
                    .trim_start_matches('?')
                    .split('&')
                    .any(|key| key == "pipeline-stats")
            })
        })
    }

    #[derive(Resource, Default)]
    struct FrameStart(f64);

    pub(super) fn install(render: &mut SubApp) {
        render.init_resource::<FrameStart>().add_systems(
            Render,
            (
                begin.before(RenderSystems::Render),
                capture
                    .after(RenderSystems::Render)
                    .before(RenderSystems::Cleanup),
            ),
        );
    }

    fn begin(mut start: ResMut<FrameStart>) {
        if let Some(performance) = web_sys::window().and_then(|window| window.performance()) {
            start.0 = performance.now();
        }
    }

    fn capture(cache: Res<PipelineCache>, start: Res<FrameStart>, mut seen: Local<Vec<bool>>) {
        let mut labels = Vec::new();
        for (index, pipeline) in cache.pipelines().enumerate() {
            if index == seen.len() {
                seen.push(false);
            }
            if seen[index] || !matches!(pipeline.state, CachedPipelineState::Ok(_)) {
                continue;
            }
            seen[index] = true;
            let label = match &pipeline.descriptor {
                PipelineDescriptor::RenderPipelineDescriptor(descriptor) => &descriptor.label,
                PipelineDescriptor::ComputePipelineDescriptor(descriptor) => &descriptor.label,
                PipelineDescriptor::MeshPipelineDescriptor(descriptor) => &descriptor.label,
            };
            labels.push(format!(
                "{index}={}",
                label.as_deref().unwrap_or("(unlabeled)")
            ));
        }
        if !labels.is_empty() {
            mark(&format!(
                "orchard:pipelines-ready:{}:{}",
                start.0,
                labels.join("|")
            ));
        }
    }
}

pub(crate) fn playing(curtain: Option<Res<Curtain>>) -> bool {
    curtain.is_none()
}

pub(crate) fn can_autosave(curtain: Option<Res<Curtain>>) -> bool {
    curtain.is_none_or(|curtain| curtain.recap.is_none())
}

fn cover(commands: &mut Commands) -> Curtain {
    // The yard can render underneath while its shaders compile.
    let camera = commands
        .spawn((
            Camera2d,
            Camera {
                // Over the one that shows a smaller picture of the yard.
                order: 2,
                clear_color: ClearColorConfig::Custom(Color::srgb(0.12, 0.17, 0.14)),
                ..default()
            },
            RenderLayers::none(),
        ))
        .id();
    Curtain {
        camera,
        idle_frames: 0,
        yard_started: 0.0,
        recap: None,
        pressed: false,
    }
}

fn page(
    commands: &mut Commands,
    assets: &AssetServer,
    curtain: &Curtain,
    pages: &Query<Entity, With<Page>>,
    kind: &str,
    title: &str,
    body: &str,
    action: Option<&str>,
) {
    for entity in pages {
        commands.entity(entity).despawn();
    }
    // The browser's page draws these itself (assets/farm/ui/opening.js).
    if cfg!(target_arch = "wasm32") {
        turn_to(kind, title, body, action.unwrap_or_default());
        return;
    }

    // The farmer's own page is drawn with them (character/creator/page.rs).
    if kind == "character" {
        return;
    }
    let ink = Color::srgb(0.97, 0.93, 0.82);
    let pale = Color::srgb(1.0, 0.89, 0.69);
    let whole = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    };
    let root = commands
        .spawn((
            Page,
            UiTargetCamera(curtain.camera),
            Node {
                overflow: Overflow::clip(),
                ..whole.clone()
            },
        ))
        .id();
    let vista = ImageNode::new(assets.load("farm/ui/opening/vista.webp"));
    commands.spawn((ChildOf(root), Vista, whole.clone(), vista));
    // Dusk gathers on the side the words stand on.
    let recap = kind == "recap";
    let dusk =
        |share: f32, at: f32| ColorStop::new(Color::srgba(0.11, 0.078, 0.047, share), percent(at));
    let stops = if recap {
        vec![dusk(0.8, 0.0), dusk(0.62, 30.0), dusk(0.0, 56.0)]
    } else {
        vec![dusk(0.5, 0.0), dusk(0.26, 30.0), dusk(0.0, 52.0)]
    };
    let column = Node {
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::FlexStart,
        row_gap: vh(3.4),
        padding: UiRect::all(vw(5)),
        ..whole
    };
    let shade = BackgroundGradient(vec![Gradient::Linear(LinearGradient::to_right(stops))]);
    let column = commands.spawn((ChildOf(root), column, shade)).id();
    if !recap {
        let node = Node {
            width: vw(46),
            max_width: px(720),
            aspect_ratio: Some(1500.0 / 760.0),
            flex_shrink: 0.0,
            margin: UiRect::left(vw(-3.4)),
            ..default()
        };
        let mark = ImageNode::new(assets.load("farm/ui/opening/wordmark.webp"));
        commands.spawn((ChildOf(column), node, mark));
    }
    let words = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::FlexStart,
        row_gap: px(18),
        width: px(400),
        max_width: percent(100),
        ..default()
    };
    let words = commands.spawn((ChildOf(column), words)).id();
    let say = |commands: &mut Commands, on: Entity, text: &str, size: f32, color: Color| {
        let font = TextFont::from_font_size(size);
        commands.spawn((ChildOf(on), Text::new(text), font, TextColor(color)));
    };
    // The wordmark is the heading of the first page, and the recap goes by its day.
    let mut lines: Vec<_> = body.lines().filter(|line| !line.is_empty()).collect();
    if recap {
        let day = lines
            .first()
            .and_then(|line| line.strip_prefix("Farm day "))
            .map(|day| format!("Day {day}"));
        if day.is_some() {
            lines.remove(0);
        }
        say(commands, words, day.as_deref().unwrap_or(title), 52.0, pale);
    } else if kind == "loading" {
        say(commands, words, title, 17.0, ink);
        let track = Node {
            width: px(232),
            height: px(3),
            overflow: Overflow::clip(),
            border_radius: BorderRadius::MAX,
            ..default()
        };
        let back = BackgroundColor(ink.with_alpha(0.2));
        let track = commands.spawn((ChildOf(words), track, back)).id();
        let run = Node {
            width: percent(38),
            height: percent(100),
            border_radius: BorderRadius::MAX,
            ..default()
        };
        let gold = BackgroundColor(Color::srgb(0.94, 0.706, 0.361));
        commands.spawn((ChildOf(track), Wait, run, gold));
    }
    // "Eggs in the coop: 3" is a row of the recap; any other line is said below the rows.
    let (rows, said): (Vec<_>, Vec<_>) = lines.into_iter().partition(|line| tally(line).is_some());
    for (name, count) in rows.into_iter().filter_map(tally) {
        let row = Node {
            width: percent(100),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            padding: UiRect::vertical(px(11)),
            margin: UiRect::bottom(px(-18)),
            border: UiRect::top(px(1)),
            ..default()
        };
        let edge = BorderColor::all(ink.with_alpha(0.24));
        let row = commands.spawn((ChildOf(words), row, edge)).id();
        say(commands, row, name, 17.0, ink);
        say(commands, row, count, 21.0, Color::srgb(1.0, 0.84, 0.54));
    }
    if !said.is_empty() {
        let gap = Node {
            margin: UiRect::top(px(18)),
            ..default()
        };
        let gap = commands.spawn((ChildOf(words), gap)).id();
        say(commands, gap, &said.join("\n"), 17.0, ink);
    }
    if let Some(label) = action {
        let gap = Node {
            margin: UiRect::top(px(if recap { 18 } else { 0 })),
            ..default()
        };
        let gap = commands.spawn((ChildOf(words), gap)).id();
        let button = walnut(commands, assets, gap, label, 232.0);
        commands
            .entity(button)
            .observe(|click: On<PointerClick>, mut curtain: ResMut<Curtain>| {
                if click.button == PointerButton::Primary {
                    curtain.pressed = true;
                }
            });
    }
}

fn tally(line: &str) -> Option<(&str, &str)> {
    line.rsplit_once(": ")
        .filter(|(_, count)| !count.is_empty() && count.bytes().all(|digit| digit.is_ascii_digit()))
}

/// A walnut button: two ends, and a middle that repeats rather than stretches.
pub(crate) fn walnut(
    commands: &mut Commands,
    assets: &AssetServer,
    on: Entity,
    label: &str,
    wide: f32,
) -> Entity {
    const TALL: f32 = 60.0;
    let end = TALL * 44.0 / 90.0;
    let button = Node {
        width: px(wide),
        height: px(TALL),
        flex_shrink: 0.0,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    };
    let button = commands
        .spawn((ChildOf(on), Hovered::default(), Action, button))
        .id();
    for (side, left, width) in [
        ("left", 0.0, end),
        ("middle", end, wide - end * 2.0),
        ("right", wide - end, end),
    ] {
        let node = Node {
            position_type: PositionType::Absolute,
            left: px(left),
            width: px(width),
            height: px(TALL),
            ..default()
        };
        let mut image = ImageNode::new(assets.load(format!("farm/ui/walnut/normal-{side}.webp")));
        if side == "middle" {
            image.image_mode = NodeImageMode::Tiled {
                tile_x: true,
                tile_y: false,
                stretch_value: TALL / 90.0,
            };
        }
        commands.spawn((ChildOf(button), Grain, node, image));
    }
    commands.spawn((
        ChildOf(button),
        Text::new(label),
        TextFont::from_font_size(21.0),
        TextColor(Color::srgb(1.0, 0.914, 0.753)),
    ));
    button
}

/// Keeps the painting over the whole window without stretching it, and the wait running.
fn cover_window(
    time: Res<Time<Real>>,
    windows: Query<&Window>,
    mut vistas: Query<&mut Node, (With<Vista>, Without<Wait>)>,
    mut waits: Query<&mut Node, With<Wait>>,
) {
    for mut node in &mut waits {
        // There and back in three seconds.
        let way = (time.elapsed_secs() / 1.5 * std::f32::consts::PI).cos();
        node.left = percent(31.0 - 31.0 * way);
    }
    let Ok(window) = windows.single() else { return };
    let size = window.size();
    let wide = size.x.max(size.y * 16.0 / 9.0);
    let fits = Node {
        left: px((size.x - wide) / 2.0),
        top: px((size.y - wide * 9.0 / 16.0) / 2.0),
        width: px(wide),
        height: px(wide * 9.0 / 16.0),
        position_type: PositionType::Absolute,
        ..default()
    };
    for mut node in &mut vistas {
        node.set_if_neq(fits.clone());
    }
}

fn sign_in(
    mut commands: Commands,
    assets: Res<AssetServer>,
    curtain: Option<Res<Curtain>>,
    pages: Query<Entity, With<Page>>,
    mut time: ResMut<Time<Virtual>>,
    mut next: ResMut<NextState<Session>>,
    mut asked: Local<bool>,
) {
    time.pause();
    // A building moved in build mode loads the game again, straight back to the yard.
    if !*asked && resumed() {
        next.set(Session::LoadingSave);
    } else if curtain.is_none() && !*asked && wants_football() {
        // Only the first time, or there would be no leaving the pitch.
        next.set(Session::Pitch);
    }
    *asked = true;
    #[cfg(target_arch = "wasm32")]
    mark("orchard:sign-in");
    let new_curtain;
    let current = if let Some(curtain) = curtain.as_deref() {
        curtain
    } else {
        new_curtain = cover(&mut commands);
        &new_curtain
    };
    page(
        &mut commands,
        &assets,
        current,
        &pages,
        "title",
        "Blaze Valley",
        "",
        Some("Play"),
    );
    if curtain.is_none() {
        // The first state enters before Startup, so its camera is created here.
        commands.insert_resource(*current);
    }
}

#[cfg(target_arch = "wasm32")]
fn resumed() -> bool {
    let Some(Ok(Some(session))) = web_sys::window().map(|window| window.session_storage()) else {
        return false;
    };
    let resume = session.get_item("orchard-resume").ok().flatten().is_some();
    let _ = session.remove_item("orchard-resume");
    resume
}

#[cfg(not(target_arch = "wasm32"))]
fn resumed() -> bool {
    std::env::args().any(|arg| arg == RESUME)
}

/// Goes straight back into the yard, without signing in again.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const RESUME: &str = "--resume";

/// Whether the address, or the environment of a native run, asks for the pitch.
#[cfg(target_arch = "wasm32")]
fn wants_football() -> bool {
    web_sys::window()
        .and_then(|window| window.location().search().ok())
        .is_some_and(|query| {
            query
                .trim_start_matches('?')
                .split('&')
                .any(|pair| pair == "play=football")
        })
}

#[cfg(not(target_arch = "wasm32"))]
fn wants_football() -> bool {
    std::env::var("ORCHARD_PLAY").is_ok_and(|choice| choice == "football")
}

fn character(
    mut commands: Commands,
    assets: Res<AssetServer>,
    curtain: Res<Curtain>,
    pages: Query<Entity, With<Page>>,
) {
    #[cfg(target_arch = "wasm32")]
    mark("orchard:character-select");
    page(
        &mut commands,
        &assets,
        &curtain,
        &pages,
        "character",
        "Your farmer",
        "",
        Some("Start farming"),
    );
}

struct LoadedYard {
    farm: farm::Farm,
    save: farm::FarmSave,
    custom: Option<custom_world::Custom>,
}

impl LoadedYard {
    fn read() -> Self {
        let (farm, save) = farm::load();
        Self {
            farm,
            save,
            custom: custom_world::requested(),
        }
    }

    fn install(self, commands: &mut Commands, next: &mut NextState<Session>) {
        commands.insert_resource(self.farm);
        commands.insert_resource(self.save);
        if let Some(custom) = self.custom {
            commands.insert_resource(custom);
        }
        next.set(Session::Yard);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Resource)]
struct SaveLoad(bevy::tasks::Task<LoadedYard>);

fn begin_load(
    mut commands: Commands,
    assets: Res<AssetServer>,
    curtain: Res<Curtain>,
    pages: Query<Entity, With<Page>>,
) {
    #[cfg(target_arch = "wasm32")]
    mark("orchard:loading-save");
    page(
        &mut commands,
        &assets,
        &curtain,
        &pages,
        "loading",
        "Loading farm",
        "",
        None,
    );
    #[cfg(not(target_arch = "wasm32"))]
    commands.insert_resource(SaveLoad(
        bevy::tasks::IoTaskPool::get().spawn(async { LoadedYard::read() }),
    ));
}

#[cfg(not(target_arch = "wasm32"))]
fn finish_load(
    mut commands: Commands,
    mut task: ResMut<SaveLoad>,
    mut next: ResMut<NextState<Session>>,
) {
    if let Some(yard) = bevy::tasks::block_on(bevy::tasks::poll_once(&mut task.0)) {
        yard.install(&mut commands, &mut next);
        commands.remove_resource::<SaveLoad>();
    }
}

#[cfg(target_arch = "wasm32")]
fn finish_load(
    mut commands: Commands,
    mut next: ResMut<NextState<Session>>,
    mut painted: Local<bool>,
) {
    // Browser local storage runs on the main thread. Give the loading page a frame first.
    if !*painted {
        *painted = true;
        return;
    }
    LoadedYard::read().install(&mut commands, &mut next);
}

fn utc_day() -> u64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            / 86_400
    }
    #[cfg(target_arch = "wasm32")]
    {
        (web_sys::js_sys::Date::now() / 86_400_000.0) as u64
    }
}

/// Covers the pitch while it is set out.
fn warm_up(
    mut commands: Commands,
    assets: Res<AssetServer>,
    curtain: Option<Res<Curtain>>,
    pages: Query<Entity, With<Page>>,
    mut time: ResMut<Time<Virtual>>,
    real: Res<Time<Real>>,
) {
    time.unpause();
    // Coming from the farm there is none.
    let mut curtain = curtain.map_or_else(|| cover(&mut commands), |curtain| *curtain);
    curtain.idle_frames = 0;
    curtain.yard_started = real.elapsed_secs();
    page(
        &mut commands,
        &assets,
        &curtain,
        &pages,
        "loading",
        "Rolling the pitch",
        "",
        None,
    );
    commands.insert_resource(curtain);
}

fn show_recap(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut curtain: ResMut<Curtain>,
    pages: Query<Entity, With<Page>>,
    farm: Res<farm::Farm>,
    mut time: ResMut<Time<Virtual>>,
    real: Res<Time<Real>>,
) {
    time.unpause();
    curtain.idle_frames = 0;
    curtain.yard_started = real.elapsed_secs();
    let today = utc_day();
    if let Some(mut summary) = farm.daily_recap(today) {
        #[cfg(target_arch = "wasm32")]
        mark("orchard:daily-recap");
        curtain.recap = Some(today);
        if !farm.save_problem().is_empty() {
            summary.push_str("\n\n");
            summary.push_str(farm.save_problem());
        }
        page(
            &mut commands,
            &assets,
            &curtain,
            &pages,
            "recap",
            "Daily recap",
            &summary,
            Some("Enter farm"),
        );
    }
}

fn advance(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut curtain: ResMut<Curtain>,
    state: Res<State<Session>>,
    mut next: ResMut<NextState<Session>>,
    keys: Res<ButtonInput<KeyCode>>,
    pages: Query<Entity, With<Page>>,
    farm: Option<ResMut<farm::Farm>>,
) {
    let answer = answer();
    let pressed = std::mem::take(&mut curtain.pressed)
        || answer == Some(true)
        || keys.just_pressed(KeyCode::Enter)
        || keys.just_pressed(KeyCode::Space);
    let back = answer == Some(false) || keys.just_pressed(KeyCode::Escape);
    if state.get() == &Session::Character && back {
        next.set(Session::SignIn);
    } else if pressed {
        match state.get() {
            Session::SignIn => next.set(Session::Character),
            Session::Character => next.set(Session::LoadingSave),
            Session::Yard => {
                if let (Some(day), Some(mut farm)) = (curtain.recap.take(), farm) {
                    farm.acknowledge_recap(day);
                    page(
                        &mut commands,
                        &assets,
                        &curtain,
                        &pages,
                        "loading",
                        "Loading farm",
                        "",
                        None,
                    );
                }
            }
            Session::LoadingSave | Session::Pitch => {}
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn opening() -> Option<web_sys::Element> {
    web_sys::window()?.document()?.get_element_by_id("opening")
}

/// Puts one of the pages before the farm up in the browser. The page turns on `data-page`, so
/// that comes last.
#[cfg(target_arch = "wasm32")]
fn turn_to(kind: &str, title: &str, body: &str, action: &str) {
    let Some(page) = opening() else {
        return;
    };
    let _ = page.remove_attribute("data-answer");
    let _ = page.remove_attribute("data-gone");
    for (name, value) in [
        ("data-kind", kind),
        ("data-title", title),
        ("data-body", body),
        ("data-action", action),
        ("data-page", kind),
    ] {
        let _ = page.set_attribute(name, value);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn turn_to(_: &str, _: &str, _: &str, _: &str) {}

/// Something the browser's page wrote down for the game.
#[cfg(target_arch = "wasm32")]
pub(crate) fn page_says(name: &str) -> Option<String> {
    opening()?.get_attribute(name)
}

/// Marks the browser's page, or takes the mark off.
#[cfg(target_arch = "wasm32")]
pub(crate) fn tell_page(name: &str, on: bool) {
    if let Some(page) = opening()
        && page.has_attribute(name) != on
    {
        let _ = page.toggle_attribute_with_force(name, on);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn tell_page(_: &str, _: bool) {}

/// What the player answered on the browser's page: on, or back.
#[cfg(target_arch = "wasm32")]
fn answer() -> Option<bool> {
    let page = opening()?;
    let answer = page.get_attribute("data-answer")?;
    let _ = page.remove_attribute("data-answer");
    Some(answer == "go")
}

#[cfg(not(target_arch = "wasm32"))]
fn answer() -> Option<bool> {
    None
}

/// Shows or hides a part of the page over the game.
#[cfg(target_arch = "wasm32")]
pub(crate) fn show(id: &str, shown: bool) {
    if let Some(root) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|doc| doc.get_element_by_id(id))
    {
        let _ = root.toggle_attribute_with_force("hidden", !shown);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn show(_: &str, _: bool) {}

fn highlight(
    buttons: Query<(Ref<Hovered>, &Children), With<Action>>,
    mut grains: Query<&mut ImageNode, With<Grain>>,
) {
    for (hovered, parts) in &buttons {
        if !hovered.is_changed() {
            continue;
        }
        let mut parts = grains.iter_many_mut(parts);
        while let Some(Ok(mut grain)) = parts.fetch_next() {
            let light = if hovered.0 { 1.0 } else { 0.84 };
            grain.color = Color::srgb(light, light, light);
        }
    }
}

fn check_pipelines(mut world: ResMut<MainWorld>, cache: Res<PipelineCache>) {
    if let Some(mut curtain) = world.get_resource_mut::<Curtain>() {
        if cache.waiting_pipelines().next().is_none() {
            curtain.idle_frames = curtain.idle_frames.saturating_add(1);
        } else {
            curtain.idle_frames = 0;
        }
    }
}

fn reveal(
    mut commands: Commands,
    mut curtain: ResMut<Curtain>,
    pages: Query<Entity, With<Page>>,
    roots: Query<&WorldAssetRoot>,
    assets: Res<AssetServer>,
    time: Res<Time<Real>>,
    session: Res<State<Session>>,
) {
    if curtain.recap.is_some() {
        return;
    }
    // A failed file will never arrive, so it must not hold the farm back.
    let pending = roots.iter().any(|root| {
        !assets.is_loaded_with_dependencies(&root.0)
            && !assets.recursive_dependency_load_state(&root.0).is_failed()
    });
    if pending {
        curtain.idle_frames = 0;
    }
    if pending || curtain.idle_frames < 5 {
        if time.elapsed_secs() - curtain.yard_started < PATIENCE {
            return;
        }
        warn!("Opening the farm while some assets or shaders are still pending");
    }
    for entity in &pages {
        commands.entity(entity).despawn();
    }
    commands.entity(curtain.camera).despawn();
    commands.remove_resource::<Curtain>();
    let controls = if session.get() == &Session::Pitch {
        "football-ui"
    } else {
        "farm-ui"
    };
    show(controls, true);
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(page) = opening() {
            let _ = page.set_attribute("data-gone", "");
        }
        mark("orchard:curtain-revealed");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_waits_for_character_selection_and_recap_acknowledgment() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::state::app::StatesPlugin,
        ))
        .init_asset::<Image>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(Opening);
        app.update();
        let camera = app.world().resource::<Curtain>().camera;

        fn press_enter(app: &mut App) {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::Enter);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset(KeyCode::Enter);
            app.update();
        }

        assert_eq!(
            app.world().resource::<State<Session>>().get(),
            &Session::SignIn
        );
        assert!(!app.world().contains_resource::<farm::Farm>());
        press_enter(&mut app);
        assert_eq!(
            app.world().resource::<State<Session>>().get(),
            &Session::Character
        );
        assert!(!app.world().contains_resource::<farm::Farm>());

        app.world_mut().insert_resource(farm::Farm::with_eggs(3));
        app.world_mut()
            .resource_mut::<NextState<Session>>()
            .set(Session::Yard);
        app.update();
        app.world_mut().resource_mut::<Curtain>().idle_frames = 5;
        app.update();
        assert!(app.world().get::<Camera>(camera).is_some());

        press_enter(&mut app);
        assert!(
            app.world()
                .resource::<farm::Farm>()
                .daily_recap(utc_day())
                .is_none()
        );
        assert!(app.world().get_entity(camera).is_err());
    }
}
