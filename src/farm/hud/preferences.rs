//! The native settings spread uses the same journal, keys and focus colour as the backpack.
use super::*;
use crate::desktop_settings::{REPLAYS, RESOLUTIONS, SCALES, SIZES, Settings};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Setting {
    Display,
    Size,
    Vsync,
    Graphics,
    Resolution,
    Sharpen,
    Scale,
    Stats,
    Master,
    Music,
    Season,
    Clock,
    Grade,
    SeeThrough,
    Soft,
    Motion,
    Replay,
}
use Setting::*;
const ROWS: [Setting; 17] = [
    Display, Size, Vsync, Graphics, Resolution, Sharpen, Scale, Stats, Master, Music, Season,
    Clock, Grade, SeeThrough, Soft, Motion, Replay,
];
/// How many of them are on the left page.
const LEFT: usize = 8;
const TALL: f32 = 30.;

impl Setting {
    fn name(self) -> &'static str {
        match self {
            Display => "Display",
            Size => "Window size",
            Vsync => "VSync",
            Graphics => "Graphics",
            Resolution => "Render resolution",
            Sharpen => "Sharpen",
            Scale => "HUD size",
            Stats => "FPS monitor",
            Master => "Master volume",
            Music => "Music volume",
            Season => "Season",
            Clock => "Time of day",
            Grade => "Colours",
            SeeThrough => "See-through scenery",
            Soft => "Soft surroundings",
            Motion => "Reduce motion",
            Replay => "Goal replay",
        }
    }
    fn value(self, s: Settings, stats: bool) -> String {
        let on = |enabled| if enabled { "On" } else { "Off" };
        match self {
            Display => {
                if s.fullscreen {
                    "Fullscreen"
                } else {
                    "Windowed"
                }
            }
            Size => {
                if s.fullscreen {
                    return "Desktop".into();
                }
                let (w, h) = SIZES[s.size];
                return format!("{w} x {h}");
            }
            Vsync => on(s.vsync),
            Graphics => {
                if s.low {
                    "Low"
                } else {
                    "Full"
                }
            }
            Sharpen => on(s.sharpen),
            Scale => return format!("{}%", SCALES[s.scale]),
            Stats => on(stats),
            Master => return format!("{}%", s.master),
            Music => return format!("{}%", s.music),
            Season => ["Default", "Autumn", "Winter"][s.season],
            Clock => crate::world::time_name(s.time),
            Grade => {
                if s.grade == 0 {
                    "Original"
                } else {
                    crate::grade::PALETTES[s.grade - 1].name
                }
            }
            SeeThrough => on(s.transparent),
            Soft => on(s.soft),
            Motion => on(s.calm),
            Replay => REPLAYS[s.replay],
            Resolution => {
                return RESOLUTIONS[s.resolution]
                    .map_or("Automatic".into(), |part| format!("{part}%"));
            }
        }
        .into()
    }
    fn adjust(self, s: &mut Settings, step: i8) {
        let cycle =
            |i: usize, n: usize| (i as isize + isize::from(step)).rem_euclid(n as isize) as usize;
        let volume = |v: u8| v.saturating_add_signed(step * 10).min(100);
        match self {
            Display => s.fullscreen = !s.fullscreen,
            Size if !s.fullscreen => s.size = cycle(s.size, SIZES.len()),
            Size | Stats => {}
            Vsync => s.vsync = !s.vsync,
            Graphics => s.low = !s.low,
            Sharpen => s.sharpen = !s.sharpen,
            Scale => s.scale = cycle(s.scale, SCALES.len()),
            Master => s.master = volume(s.master),
            Music => s.music = volume(s.music),
            Season => s.season = cycle(s.season, 3),
            Clock => s.time = cycle(s.time, 9),
            Grade => s.grade = cycle(s.grade, crate::grade::PALETTES.len() + 1),
            SeeThrough => s.transparent = !s.transparent,
            Soft => s.soft = !s.soft,
            Motion => s.calm = !s.calm,
            Replay => s.replay = cycle(s.replay, REPLAYS.len()),
            Resolution => s.resolution = cycle(s.resolution, RESOLUTIONS.len()),
        }
    }
}

pub(super) fn named(name: &str) -> Option<Hit> {
    match name {
        "Settings" => Some(Hit::Settings),
        "Keys" => Some(Hit::Guide),
        "Close" => Some(Hit::Close),
        _ => ROWS
            .iter()
            .position(|v| v.name() == name)
            .map(|i| Hit::Adjust(i, 1)),
    }
}

pub(super) fn input(
    hud: &mut Hud,
    s: &mut Settings,
    stats: Option<&mut crate::perf::Shown>,
    keys: &ButtonInput<KeyCode>,
    click: Option<Hit>,
) {
    let mut action = click;
    if keys.any_just_pressed([KeyCode::Escape, KeyCode::F10]) {
        action = Some(Hit::Close);
    } else if keys.just_pressed(KeyCode::KeyK) {
        action = Some(Hit::Guide);
    } else if hud.view == View::Settings {
        if keys.just_pressed(KeyCode::ArrowUp) {
            hud.focus = (hud.focus + ROWS.len() - 1) % ROWS.len();
        }
        if keys.any_just_pressed([KeyCode::ArrowDown, KeyCode::Tab]) {
            hud.focus = (hud.focus + 1) % ROWS.len();
        }
        if keys.just_pressed(KeyCode::ArrowLeft) {
            action = Some(Hit::Adjust(hud.focus, -1));
        }
        if keys.any_just_pressed([KeyCode::ArrowRight, KeyCode::Enter]) {
            action = Some(Hit::Adjust(hud.focus, 1));
        }
    }
    match action {
        Some(Hit::Close) => {
            hud.view = if hud.view == View::Guide {
                View::Settings
            } else {
                View::Yard
            }
        }
        Some(Hit::Guide) => {
            hud.view = if hud.view == View::Guide {
                View::Settings
            } else {
                View::Guide
            }
        }
        Some(Hit::Kit) => hud.view = View::Kit,
        Some(Hit::Adjust(i, step)) if hud.view == View::Settings => {
            hud.focus = i;
            if ROWS[i] == Stats {
                if let Some(stats) = stats {
                    stats.0 = !stats.0;
                }
            } else {
                ROWS[i].adjust(s, step);
            }
        }
        _ => {}
    }
    hud.captured = true;
}

fn words(cmd: &mut Commands, page: Entity, x: f32, y: f32, content: &str) {
    let id = label(cmd, page, rect(x, y, 228., 26.), content, 16., INK);
    cmd.entity(id).insert(TextLayout::justify(Justify::Left));
}

pub(super) fn draw(
    cmd: &mut Commands,
    page: Entity,
    hud: &Hud,
    art: &Art,
    s: Settings,
    stats: bool,
    pitch: bool,
) {
    let guide = hud.view == View::Guide;
    let heads = if guide {
        ["Farm keys", "Menus & travel"]
    } else {
        ["Display", "Sound & world"]
    };
    for (col, title) in heads.into_iter().enumerate() {
        label(
            cmd,
            page,
            rect(72. + col as f32 * 515., 38., 450., 36.),
            title,
            24.,
            RED,
        );
    }
    if guide {
        for (i, (key, action)) in [
            ("WASD", "Walk"),
            ("Shift", "Run"),
            ("1 / 2 / 3", "Hoe, can, basket"),
            ("4 to 0, -", "Seeds"),
            ("E", "Work"),
            ("F", "Forage, fish, lab"),
            ("N", "End day at home"),
            ("I", "Backpack"),
            ("Tab", "Valley map"),
            ("M", "Shop or greenhouse"),
            ("B", "Board or moor"),
            ("F3", "FPS monitor"),
            ("F10", "Settings"),
            ("F11", "Fullscreen"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 94. + (i / 7) as f32 * 512.;
            let y = 87. + (i % 7) as f32 * 38.;
            words(cmd, page, x, y, key);
            words(cmd, page, x + 166., y, action);
        }
    } else {
        for (i, setting) in ROWS.iter().copied().enumerate() {
            let (x, row) = if i < LEFT { (75., i) } else { (587., i - LEFT) };
            let y = 70. + row as f32 * TALL;
            // Clear of the plant drawn down the right page.
            let inset = if i < LEFT { 0. } else { 26. };
            if hud.focus == i {
                cmd.spawn((
                    ChildOf(page),
                    rect(x, y, 411., TALL),
                    BackgroundColor(Color::srgba(0.52, 0.29, 0.08, 0.13)),
                ));
            }
            words(cmd, page, x + 9., y + 5., setting.name());
            let value = setting.value(s, stats);
            label(
                cmd,
                page,
                rect(x + 238. - inset, y + 5., 128., 26.),
                value,
                16.,
                INK,
            );
            if setting == Size && s.fullscreen {
                continue;
            }
            for (offset, step, key) in [(194., -1, 6), (366., 1, 7)] {
                let id = button(
                    cmd,
                    page,
                    rect(x + offset - inset, y, 44., TALL),
                    Hit::Adjust(i, step),
                );
                cmd.spawn((
                    ChildOf(id),
                    rect(8., 1., 28., 28.),
                    sprite(&art.keys, key, 312., 4),
                ));
            }
        }
        let note = if s.error {
            "Settings could not be saved"
        } else if s.low != crate::quality::low() {
            "Restart to apply graphics"
        } else {
            ""
        };
        if !note.is_empty() {
            label(cmd, page, rect(62., 334., 442., 24.), note, 15., RED);
        }
    }
    for (x, hit, title) in [
        // On the left page, whose foot is bare: the right one has a drawing there.
        (84., Hit::Kit, "Tools / Bike / Rest"),
        (321., Hit::Guide, if guide { "Settings" } else { "Keys" }),
    ] {
        // The farm is not at hand from the pitch.
        if pitch && hit == Hit::Kit {
            continue;
        }
        let mut node = rect(x, 358., if x < 200. { 225. } else { 132. }, 44.);
        node.border_radius = BorderRadius::all(px(6.));
        let id = button(cmd, page, node, hit);
        cmd.entity(id).insert(BackgroundColor(GREEN));
        label(
            cmd,
            id,
            rect(0., 12., if x < 200. { 225. } else { 132. }, 24.),
            title,
            16.,
            PAPER,
        );
    }
}

/// Asks for the settings from the pitch.
#[derive(Resource)]
pub(crate) struct Adjusting;

impl Hud {
    /// Whether the settings are open.
    pub(crate) fn adjusts(&self) -> bool {
        matches!(self.view, View::Settings | View::Guide)
    }
}

/// The settings over a match, which has none of the rest of the farm's words on the screen.
#[allow(clippy::too_many_arguments)]
pub(super) fn on_the_pitch(
    mut cmd: Commands,
    asked: Option<Res<Adjusting>>,
    assets: Res<AssetServer>,
    mut hud: ResMut<Hud>,
    mut prefs: ResMut<Settings>,
    mut stats: Option<ResMut<crate::perf::Shown>>,
    (keys, mouse): (Res<ButtonInput<KeyCode>>, Res<ButtonInput<MouseButton>>),
    hits: Query<(&Hit, &RelativeCursorPosition)>,
    camera: Query<Entity, With<YardCamera>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    roots: Query<Entity, With<Overlay>>,
    mut last: Local<Option<(Settings, bool, View, usize, Vec2)>>,
) {
    if asked.is_some() {
        cmd.remove_resource::<Adjusting>();
        hud.view = View::Settings;
    } else if hud.adjusts() {
        let hit = hits
            .iter()
            .filter(|(_, at)| at.cursor_over)
            .map(|(hit, _)| *hit)
            .min_by_key(|hit| *hit == Hit::Panel)
            .filter(|_| mouse.just_pressed(MouseButton::Left))
            .or(hud.poke.take());
        input(&mut hud, &mut prefs, stats.as_deref_mut(), &keys, hit);
    }
    let (Ok(camera), Ok(window)) = (camera.single(), windows.single()) else {
        return;
    };
    let size = window.resolution.size();
    let shown = stats.is_some_and(|stats| stats.0);
    let now = (hud.adjusts() && size.min_element() > 0.)
        .then_some((*prefs, shown, hud.view, hud.focus, size));
    if *last == now && (now.is_none() || !roots.is_empty()) {
        return;
    }
    *last = now;
    for root in &roots {
        cmd.entity(root).despawn();
    }
    if now.is_none() {
        return;
    }
    let art = Art::new(&assets);
    let (scale, room) = canvas(size, &prefs);
    let root = spread(&mut cmd, camera, size, scale, room);
    cmd.entity(root)
        .insert((Overlay, GlobalZIndex(50), DespawnOnExit(Session::Pitch)));
    book(&mut cmd, root, room, &hud, &art, (*prefs, shown), true);
}

pub(super) fn book(
    cmd: &mut Commands,
    root: Entity,
    room: Vec2,
    hud: &Hud,
    art: &Art,
    (prefs, stats): (Settings, bool),
    pitch: bool,
) {
    let node = rect(room.x / 2. - 555., room.y / 2. - 227., 1110., 454.);
    let page = button(cmd, root, node, Hit::Panel);
    cmd.entity(page).insert(ImageNode::new(art.book.clone()));
    draw(cmd, page, hud, art, prefs, stats, pitch);
    let close = button(cmd, page, rect(1045., 5., 48., 48.), Hit::Close);
    cmd.entity(close).insert(sprite(&art.keys, 0, 312., 4));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn controls_wrap_choices_but_clamp_volume() {
        let mut s = Settings::default();
        for _ in 0..12 {
            Music.adjust(&mut s, -1);
            Master.adjust(&mut s, 1);
        }
        assert_eq!((s.music, s.master), (0, 100));
        Season.adjust(&mut s, -1);
        assert_eq!(s.season, 2);
        Grade.adjust(&mut s, -1);
        assert_eq!(s.grade, crate::grade::PALETTES.len());
        Display.adjust(&mut s, 1);
        Size.adjust(&mut s, 1);
        assert_eq!(s.size, 0);
        for option in ROWS {
            assert!(!option.value(s, false).is_empty());
        }
    }
}
