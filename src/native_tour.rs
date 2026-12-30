//! Plays a list of steps on the dev save and takes pictures, to check the native game by eye
//! without touching the mouse: `--dev --tour=steps.txt`, one step a line.
//!
//! `wait 2`, `go 3 -4` or `go coop`, `key KeyP`, `press Done` (any native menu button by its name) and
//! `shot out.png`. It closes when the steps run out.
use std::collections::VecDeque;

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    winit::WinitSettings,
};

use crate::{
    character::Player,
    farm::hud::{Hud, landmark},
    startup::Curtain,
};

#[derive(Resource)]
struct Tour {
    steps: VecDeque<String>,
    wait: f32,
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
        })
        .add_systems(PreUpdate, play.after(bevy::input::InputSystems));
}

fn play(
    time: Res<Time<Real>>,
    curtain: Option<Res<Curtain>>,
    mut tour: ResMut<Tour>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut hud: Option<ResMut<Hud>>,
    mut player: Query<&mut Transform, With<Player>>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    keys.reset_all();
    mouse.reset_all();
    if curtain.is_some() {
        keys.press(KeyCode::Enter);
        return;
    }
    tour.wait -= time.delta_secs().min(0.1);
    if tour.wait > 0.0 {
        return;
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
        "key" => match rest {
            "KeyP" => Some(KeyCode::KeyP),
            "KeyF" => Some(KeyCode::KeyF),
            "KeyL" => Some(KeyCode::KeyL),
            "KeyM" => Some(KeyCode::KeyM),
            "KeyB" => Some(KeyCode::KeyB),
            "KeyI" => Some(KeyCode::KeyI),
            "KeyR" => Some(KeyCode::KeyR),
            "Escape" => Some(KeyCode::Escape),
            "Tab" => Some(KeyCode::Tab),
            "F10" => Some(KeyCode::F10),
            "F3" => Some(KeyCode::F3),
            _ => None,
        }
        .map(|key| keys.press(key))
        .is_some(),
        "press" => hud.as_mut().is_some_and(|hud| hud.poke(rest)),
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
