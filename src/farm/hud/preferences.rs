//! The native settings spread uses the same journal, keys and focus colour as the backpack.
use super::*;
use crate::desktop_settings::{SCALES, SIZES, Settings};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Setting {
    Display,
    Size,
    Vsync,
    Graphics,
    Sharpen,
    Scale,
    Stats,
    Master,
    Music,
    Season,
    Clock,
    Grade,
    SeeThrough,
    Motion,
}
use Setting::*;
const ROWS: [Setting; 14] = [
    Display, Size, Vsync, Graphics, Sharpen, Scale, Stats, Master, Music, Season, Clock, Grade,
    SeeThrough, Motion,
];

impl Setting {
    fn name(self) -> &'static str {
        match self {
            Display => "Display",
            Size => "Window size",
            Vsync => "VSync",
            Graphics => "Graphics",
            Sharpen => "Sharpen",
            Scale => "HUD size",
            Stats => "FPS monitor",
            Master => "Master volume",
            Music => "Music volume",
            Season => "Season",
            Clock => "Time of day",
            Grade => "Colours",
            SeeThrough => "See-through scenery",
            Motion => "Reduce motion",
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
            Motion => on(s.calm),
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
            Motion => s.calm = !s.calm,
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
            let x = 75. + (i / 7) as f32 * 512.;
            let y = 70. + (i % 7) as f32 * 38.;
            // Clear of the plant drawn down the right page.
            let inset = if i < 7 { 0. } else { 26. };
            if hud.focus == i {
                cmd.spawn((
                    ChildOf(page),
                    rect(x, y, 411., 38.),
                    BackgroundColor(Color::srgba(0.52, 0.29, 0.08, 0.13)),
                ));
            }
            words(cmd, page, x + 9., y + 9., setting.name());
            let value = setting.value(s, stats);
            label(
                cmd,
                page,
                rect(x + 238. - inset, y + 9., 128., 26.),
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
                    rect(x + offset - inset, y, 44., 38.),
                    Hit::Adjust(i, step),
                );
                cmd.spawn((
                    ChildOf(id),
                    rect(6., 3., 32., 32.),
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
