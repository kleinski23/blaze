//! Plays a list of steps on the dev save and takes pictures, to check the native game by eye
//! without touching the mouse: `--dev --tour=steps.txt`, one step a line.
//!
//! `wait 2`, `go 3 -4` or `go coop`, `key KeyP`, `hold KeyW` until `let go`, `press Done` (any native menu button by its name),
//! `goal` for one on the pitch (`ORCHARD_PLAY=football` starts there), where `press` knows its buttons too,
//! `bite` to hook the next fish, `land` to reel it in `size 1080 720` and
//! `shot out.png`. `point 640 360` puts a pointer there for `click` and `scroll -3`, without moving
//! the real one. `title` and `make Hair` or `make hair locs` are for the pages before the farm.
//!  It closes when the steps run out.
use std::collections::VecDeque;

use bevy::{
    input::{
        ButtonState,
        mouse::{AccumulatedMouseScroll, MouseButtonInput},
    },
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    window::{CursorMoved, PrimaryWindow, WindowEvent},
    winit::WinitSettings,
};

use crate::{
    character::{Player, creator::page::Making},
    farm::{
        Farm,
        hud::{Hud, landmark},
    },
    football::{Kickabout, hud::Board, told},
    startup::{Curtain, Session},
};

#[derive(Resource)]
struct Tour {
    steps: VecDeque<String>,
    wait: f32,
    held: Option<KeyCode>,
    /// The right mouse button, for the time-off wheel.
    right: bool,
    entered: bool,
    /// Where the pointer is said to be.
    at: Option<Vec2>,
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
            right: false,
            entered: false,
            at: None,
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
    mut pitch: (Option<ResMut<Kickabout>>, Option<ResMut<Board>>),
    mut player: Query<&mut Transform, With<Player>>,
    mut window: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    (mut scroll, mut events): (ResMut<AccumulatedMouseScroll>, MessageWriter<WindowEvent>),
    (session, mut making): (Res<State<Session>>, Option<ResMut<Making>>),
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    keys.reset_all();
    mouse.reset_all();
    if let (Some(at), Ok((_, mut window))) = (tour.at, window.single_mut()) {
        // Told only to the game: a change that was noticed would move the real pointer.
        let ratio = window.scale_factor();
        let at = Some((at * ratio).as_dvec2());
        window
            .bypass_change_detection()
            .set_physical_cursor_position(at);
    }
    // The pages before the farm go by, unless a step has something to do there.
    let here = match session.get() {
        Session::SignIn => "title",
        Session::Character => "make",
        _ => "-",
    };
    if curtain.is_some() && !tour.steps.iter().any(|step| step.starts_with(here)) {
        // Not on two frames running, or the second falls on the next page.
        tour.entered = !tour.entered;
        if tour.entered {
            keys.press(KeyCode::Enter);
        }
        return;
    }
    if let Some(key) = tour.held {
        keys.press(key);
        keys.clear_just_pressed(key);
    }
    if tour.right {
        mouse.press(MouseButton::Right);
        mouse.clear_just_pressed(MouseButton::Right);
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
        "point" => rest
            .split_once(' ')
            .and_then(|(x, y)| Some(Vec2::new(x.parse().ok()?, y.parse().ok()?)))
            .zip(window.single().ok())
            .map(|(position, (window, _))| {
                tour.at = Some(position);
                events.write(WindowEvent::CursorMoved(CursorMoved {
                    window,
                    position,
                    delta: None,
                }));
            })
            .is_some(),
        "click" => {
            mouse.press(MouseButton::Left);
            if let Ok((window, _)) = window.single() {
                for state in [ButtonState::Pressed, ButtonState::Released] {
                    events.write(WindowEvent::MouseButtonInput(MouseButtonInput {
                        button: MouseButton::Left,
                        state,
                        window,
                    }));
                }
            }
            tour.at.is_some()
        }
        "scroll" => rest.parse().map(|by| scroll.delta.y = by).is_ok(),
        "title" => true,
        "make" => making.as_mut().is_some_and(|making| making.told(rest)),
        "bite" => {
            keys.press(KeyCode::KeyF);
            line.is_some_and(|(kind, _)| kind == "bite")
        }
        "land" => true,
        "right" => {
            tour.right = true;
            mouse.press(MouseButton::Right);
            true
        }
        "let" => std::mem::take(&mut tour.right) || tour.held.take().is_some(),
        "goal" | "press" if pitch.0.is_some() => {
            let what = if verb == "goal" { verb } else { rest };
            match &mut pitch {
                (Some(_), _) if hud.as_ref().is_some_and(|hud| hud.adjusts()) => {
                    hud.as_mut().is_some_and(|hud| hud.poke(rest))
                }
                (Some(game), Some(board)) => told(what, game, board),
                _ => false,
            }
        }
        "press" => hud.as_mut().is_some_and(|hud| hud.poke(rest)),
        "size" => rest
            .split_once(' ')
            .and_then(|(wide, high)| Some((wide.parse().ok()?, high.parse().ok()?)))
            .zip(window.single_mut().ok())
            .map(|((wide, high), (_, mut window))| {
                window.resolution.set_physical_resolution(wide, high);
            })
            .is_some(),
        "shot" => {
            // Time to write the last one, and a few a second of what moves.
            let more = tour
                .steps
                .front()
                .is_some_and(|step| step.starts_with("shot"));
            tour.wait = if more { 0.3 } else { 1.5 };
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
