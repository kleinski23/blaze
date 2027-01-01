//! Desktop preferences are separate from the farm save. The two renderers share them.
use bevy::{
    prelude::*,
    window::{MonitorSelection, PresentMode, PrimaryWindow, WindowMode},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    env, fs, io,
    path::PathBuf,
    sync::{
        OnceLock,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

pub const SIZES: [(u32, u32); 5] = [
    (1080, 720),
    (1280, 720),
    (1536, 864),
    (1600, 900),
    (1920, 1080),
];
/// The ways into a replay of a goal.
pub const REPLAYS: [&str; 3] = ["Take turns", "Camcorder", "Television"];
/// How much of the window the picture is drawn at; none of it is fixed for the last.
pub const RESOLUTIONS: [Option<u8>; 5] = [Some(100), Some(85), Some(75), Some(50), None];
pub const SCALES: [u8; 4] = [90, 100, 110, 125];

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub fullscreen: bool,
    pub size: usize,
    pub vsync: bool,
    pub stats: bool,
    pub low: bool,
    pub sharpen: bool,
    pub scale: usize,
    pub master: u8,
    pub music: u8,
    pub season: usize,
    pub time: usize,
    pub grade: usize,
    pub transparent: bool,
    pub calm: bool,
    pub replay: usize,
    pub resolution: usize,
    pub soft: bool,
    #[serde(skip)]
    pub error: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            fullscreen: false,
            size: 0,
            vsync: true,
            stats: false,
            low: false,
            sharpen: false,
            scale: 1,
            master: 80,
            music: 30,
            season: 0,
            time: 0,
            grade: 0,
            transparent: true,
            calm: false,
            replay: 0,
            resolution: 0,
            soft: true,
            error: false,
        }
    }
}

impl Settings {
    fn validate(mut self) -> Self {
        if self.size >= SIZES.len() {
            self.size = 0
        }
        if self.scale >= SCALES.len() {
            self.scale = 1
        }
        if self.replay >= REPLAYS.len() {
            self.replay = 0
        }
        if self.resolution >= RESOLUTIONS.len() {
            self.resolution = 0
        }
        if self.time > 8 {
            self.time = 0
        }
        if self.season > 2 {
            self.season = 0
        }
        if self.grade > crate::grade::PALETTES.len() {
            self.grade = 0
        }
        self.master = self.master.min(100);
        self.music = self.music.min(100);
        self
    }
}

fn path() -> io::Result<PathBuf> {
    file("settings")
}
fn file(name: &str) -> io::Result<PathBuf> {
    let root = env::var_os("LOCALAPPDATA")
        .or_else(|| env::var_os("XDG_CONFIG_HOME"))
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
        .ok_or_else(|| io::Error::other("No desktop preferences directory"))?;
    let dev = if env::args().any(|arg| arg == "--dev") {
        "-dev"
    } else {
        ""
    };
    Ok(root.join("BevyHorde").join(format!("{name}{dev}.json")))
}
fn read() -> io::Result<Settings> {
    match fs::read(path()?) {
        Ok(data) => Ok(serde_json::from_slice::<Settings>(&data)?.validate()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(default()),
        Err(e) => Err(e),
    }
}
fn save(prefs: &Settings) -> io::Result<()> {
    write(path()?, prefs)
}
fn write(file: PathBuf, value: &impl Serialize) -> io::Result<()> {
    fs::create_dir_all(file.parent().unwrap())?;
    let temp = file.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temp, serde_json::to_vec_pretty(value)?)?;
    fs::rename(temp, file)
}

type Kept = BTreeMap<String, String>;
fn all_kept() -> Kept {
    // A test starts from nothing and leaves the player's own alone.
    if cfg!(test) {
        return default();
    }
    file("kept")
        .and_then(fs::read)
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default()
}
/// What the page would have in the browser's own storage.
pub fn kept(name: &str) -> Option<String> {
    all_kept().remove(name)
}
pub fn keep(name: &str, value: &str) {
    if cfg!(test) {
        return;
    }
    let mut all = all_kept();
    all.insert(name.into(), value.into());
    if let Err(e) = file("kept").and_then(|file| write(file, &all)) {
        warn!("Cannot keep {name}: {e}");
    }
}
pub fn initial() -> Settings {
    static INITIAL: OnceLock<Settings> = OnceLock::new();
    *INITIAL.get_or_init(|| {
        let mut s = read().unwrap_or_else(|e| {
            warn!("Cannot load desktop settings: {e}");
            Settings {
                error: true,
                ..default()
            }
        });
        if let Ok(v) = env::var("ORCHARD_GRAPHICS") {
            s.low = v == "low";
        }
        if let Ok(v) = env::var("ORCHARD_SHARPEN") {
            s.sharpen = v == "1";
        }
        if let Ok(v) = env::var("ORCHARD_GRADE") {
            s.grade = v.parse().unwrap_or(0);
        }
        if let Ok(v) = env::var("ORCHARD_TIME") {
            s.time = v.parse().unwrap_or(0);
        }
        if env::var_os("ORCHARD_WINTER").is_some() {
            s.season = 2;
        } else if env::var_os("ORCHARD_AUTUMN").is_some() {
            s.season = 1;
        }
        s.validate()
    })
}

// The clock and motion helpers are also called outside scheduled systems.
static TIME: AtomicUsize = AtomicUsize::new(0);
static CALM: AtomicBool = AtomicBool::new(false);
pub fn time() -> usize {
    TIME.load(Ordering::Relaxed)
}
pub fn calm() -> bool {
    CALM.load(Ordering::Relaxed)
}

pub fn install(app: &mut App) {
    let s = initial();
    TIME.store(s.time, Ordering::Relaxed);
    CALM.store(s.calm, Ordering::Relaxed);
    app.insert_resource(s)
        .add_systems(PreUpdate, apply.after(bevy::input::InputSystems));
}

fn apply(
    mut settings: ResMut<Settings>,
    keys: Res<ButtonInput<KeyCode>>,
    mut window: Query<&mut Window, With<PrimaryWindow>>,
    audio: Option<ResMut<crate::audio::AudioSettings>>,
    mut previous: Local<Option<Settings>>,
    monitor: Option<Res<crate::perf::Shown>>,
    mut last_monitor: Local<Option<bool>>,
) {
    if let Some(monitor) = monitor {
        if last_monitor.is_some_and(|last| last != monitor.0) {
            settings.stats = monitor.0;
        }
        *last_monitor = Some(monitor.0);
    }
    if keys.just_pressed(KeyCode::F11) {
        settings.fullscreen = !settings.fullscreen;
    }
    if previous.as_ref() == Some(&*settings) {
        return;
    }
    let Ok(mut window) = window.single_mut() else {
        return;
    };
    let old = previous.unwrap_or_default();
    if old.fullscreen != settings.fullscreen {
        window.mode = if settings.fullscreen {
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        } else {
            WindowMode::Windowed
        };
    }
    if !settings.fullscreen && (old.fullscreen || old.size != settings.size) {
        let (w, h) = SIZES[settings.size];
        window.resolution.set(w as f32, h as f32);
    }
    if old.vsync != settings.vsync {
        window.present_mode = if settings.vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        };
    }
    if let Some(mut mix) = audio {
        mix.master = f32::from(settings.master) / 100.;
        mix.music = f32::from(settings.music) / 100.;
    }
    TIME.store(settings.time, Ordering::Relaxed);
    CALM.store(settings.calm, Ordering::Relaxed);
    if previous.is_some() {
        settings.error = match save(&settings) {
            Ok(()) => false,
            Err(e) => {
                warn!("Cannot save desktop settings: {e}");
                true
            }
        };
    }
    *previous = Some(*settings);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_preferences_keep_defaults_and_invalid_choices_are_safe() {
        let s = serde_json::from_str::<Settings>(
            r#"{"size":99,"scale":45,"grade":900,"master":120,"music":0,"time":9,"season":4,"replay":7,"resolution":9}"#,
        )
        .unwrap()
        .validate();
        assert_eq!(
            s,
            Settings {
                master: 100,
                music: 0,
                ..default()
            }
        );
        let encoded = serde_json::to_vec(&s).unwrap();
        assert_eq!(serde_json::from_slice::<Settings>(&encoded).unwrap(), s);
    }
}
