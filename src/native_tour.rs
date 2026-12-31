//! Plays a list of steps on the dev save and takes pictures, to check the native game by eye
//! without touching the mouse: `--dev --tour=steps.txt`, one step a line.
//!
//! `wait 2`, `go 3 -4` or `go coop`, `key KeyP`, `hold KeyW` until `let go`, `press Done` (any native menu button by its name),
//! `bite` to hook the next fish, `land` to reel it in `size 1080 720` and
//! `shot out.png`. It closes when the steps run out.
use std::collections::VecDeque;

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    winit::WinitSettings,
};

use crate::{
    character::Player,
    farm::{
        Farm,
        hud::{Hud, landmark},
    },
    startup::Curtain,
};

#[derive(Resource)]
struct Tour {
    steps: VecDeque<String>,
    wait: f32,
    held: Option<KeyCode>,
}

pub(super) fn install(app: &mut App) {
    let mut args = std::env::args();
    if !args.any(|arg| arg == "--dev") {
        return;
    }
    let Some(path) = std::env::args().find_map(|arg| arg.strip_prefix("--tour=").map(String::from))
    else {
        return;
    };
    let steps = std::fs::read_to_string(&path).expect("the tour file can be read");
    let world = app.world_mut();
    let mut window = world.query::<&mut Window>().single_mut(world).unwrap();
    window.resolution.set_physical_resolution(1600, 900);
    window.focused = false;
    window.window_level = bevy::window::WindowLevel::AlwaysOnBottom;
    app.insert_resource(WinitSettings::continuous())
        .insert_resource(Tour {
            steps: steps.lines().map(String::from).collect(),
            wait: 8.0,
            held: None,
        })
        .add_systems(PreUpdate, play.after(bevy::input::InputSystems));
}

#[allow(clippy::too_many_arguments)]
fn play(
    time: Res<Time<Real>>,
    clock: Res<Time<Virtual>>,
    farm: Option<Res<Farm>>,
    curtain: Option<Res<Curtain>>,
    mut tour: ResMut<Tour>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut hud: Option<ResMut<Hud>>,
    mut player: Query<&mut Transform, With<Player>>,
    mut window: Query<&mut Window>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    keys.reset_all();
    mouse.reset_all();
    if curtain.is_some() {
        keys.press(KeyCode::Enter);
        return;
    }
    if let Some(key) = tour.held {
        keys.press(key);
        keys.clear_just_pressed(key);
    }
    tour.wait -= time.delta_secs().min(0.1);
    if tour.wait > 0.0 {
        return;
    }
    let line = farm.and_then(|farm| farm.line(clock.elapsed_secs()));
    match (tour.steps.front().map(String::as_str), line) {
        (Some("bite"), Some(("wait", _))) => return,
        (Some("land"), Some(("reel", hold))) => {
            if hold {
                keys.press(KeyCode::KeyF);
                keys.clear_just_pressed(KeyCode::KeyF);
            }
            return;
        }
        _ => (),
    }
    let Some(step) = tour.steps.pop_front() else {
        exit.write(AppExit::Success);
        return;
    };
    tour.wait = 0.4;
    let (verb, rest) = step.split_once(' ').unwrap_or((&step, ""));
    let done = match verb {
        "" => true,
        "wait" => rest.parse().map(|wait| tour.wait = wait).is_ok(),
        "go" => landmark(rest)
            .or_else(|| {
                let (x, z) = rest.split_once(' ')?;
                Some(Vec2::new(x.parse().ok()?, z.parse().ok()?))
            })
            .zip(player.single_mut().ok())
            .map(|(to, mut at)| (at.translation.x, at.translation.z) = (to.x, to.y))
            .is_some(),
        "key" => key(rest).map(|key| keys.press(key)).is_some(),
        "hold" => {
            tour.held = key(rest);
            tour.held.map(|key| keys.press(key)).is_some()
        }
        "bite" => {
            keys.press(KeyCode::KeyF);
            line.is_some_and(|(kind, _)| kind == "bite")
        }
        "land" => true,
        "let" => tour.held.take().is_some(),
        "press" => hud.as_mut().is_some_and(|hud| hud.poke(rest)),
        "size" => rest
            .split_once(' ')
            .and_then(|(wide, high)| Some((wide.parse().ok()?, high.parse().ok()?)))
            .zip(window.single_mut().ok())
            .map(|((wide, high), mut window)| {
                window.resolution.set_physical_resolution(wide, high);
            })
            .is_some(),
        "shot" => {
            tour.wait = 1.0;
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(rest.to_owned()));
            true
        }
        _ => false,
    };
    info!("TOUR {step}{}", if done { "" } else { " (failed)" });
}

fn key(name: &str) -> Option<KeyCode> {
    use KeyCode::*;
    [
        KeyA, KeyB, KeyD, KeyE, KeyF, KeyI, KeyL, KeyM, KeyP, KeyR, KeyS, KeyU, KeyV, KeyW, Space,
        Enter, Escape, Tab, F3, F10, ArrowRight,
    ]
    .into_iter()
    .find(|key| format!("{key:?}") == name)
}
