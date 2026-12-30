//! Editing the town from the native game. The page's Town editor opens in a window over the
//! game, on a town file of the game's own, and the game starts again on whatever it leaves.
use std::{
    io,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

use bevy::prelude::*;

use super::{Farm, builder, hud::Hud, save};
use crate::{startup, world::town};

const MISSING: &str = "The Town editor is not installed. Open Bevy Workspace once, then try again.";
const FAILED: &str = "The Town editor could not open.";
const OPEN: &str = "The Town editor is open in its own window.";
const UNSAVED: &str = "The town could not be saved.";
const RESTART: &str = "The town is saved. Close the game and start it again to see it.";

/// The editor's window, and the town as it was when that opened.
#[derive(Resource, Default)]
struct Desk(Option<(Child, Option<Vec<u8>>)>);

pub(crate) fn install(app: &mut App) {
    app.init_resource::<Desk>().add_systems(
        Update,
        // After the save, so nothing done since is lost when the game starts again.
        run.after(save::autosave)
            .in_set(startup::YardSystems)
            .run_if(startup::playing.and_then(resource_exists::<Hud>)),
    );
}

fn run(
    mut farm: ResMut<Farm>,
    mut hud: ResMut<Hud>,
    mut desk: ResMut<Desk>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(file) = town::kept() else { return };
    if let Some((child, before)) = &mut desk.0 {
        let open = matches!(child.try_wait(), Ok(None));
        if open {
            if farm.moving.is_some() || farm.town_pick.is_some() || hud.town {
                (farm.moving, farm.town_pick, hud.town) = (None, None, false);
                farm.message = OPEN;
            }
            return;
        }
        let edited = std::fs::read(&file).ok() != *before;
        desk.0 = None;
        if edited {
            restart(&mut farm, &mut exit);
        } else if farm.message == OPEN {
            farm.message = "";
        }
        return;
    }
    // Looked at first, so a farm nobody touched is not marked as changed.
    if farm.moving.is_none() && farm.town_pick.is_none() && !hud.town {
        return;
    }
    hud.town = false;
    let (moving, pick) = (farm.moving.take(), farm.town_pick.take());
    if let Some((index, at)) = moving {
        match builder::place(index).and_then(|place| place.key) {
            Some(key) if town::relocate(&file, key, at).is_ok() => restart(&mut farm, &mut exit),
            _ => farm.message = UNSAVED,
        }
        return;
    }
    let Some(root) = root() else {
        farm.message = MISSING;
        return;
    };
    let pick = pick.and_then(|(index, _)| builder::place(index));
    match open(&root, &file, pick.map(|place| place.at)) {
        Ok(child) => {
            desk.0 = Some((child, std::fs::read(&file).ok()));
            farm.message = OPEN;
        }
        Err(error) => {
            warn!("Could not open the Town editor: {error}");
            farm.message = FAILED;
        }
    }
}

const ELECTRON: &str = "desktop/node_modules/electron/dist/electron.exe";

/// The project folder that has the editor: where the game's assets are, or a local build's own.
fn root() -> Option<PathBuf> {
    std::env::var_os("BEVY_ASSET_ROOT")
        .map(PathBuf::from)
        .into_iter()
        .chain([PathBuf::from(env!("CARGO_MANIFEST_DIR"))])
        .find(|root| root.join(ELECTRON).is_file())
}

fn open(root: &Path, file: &Path, pick: Option<Vec2>) -> io::Result<Child> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut town = std::ffi::OsString::from("--town=");
    town.push(file);
    let mut command = Command::new(root.join(ELECTRON));
    command
        .current_dir(root.join("desktop"))
        .arg("town-window.cjs")
        .arg(town)
        .stdin(Stdio::null())
        // Set by some shells, and Electron would run as plain Node.
        .env_remove("ELECTRON_RUN_AS_NODE");
    if let Some(at) = pick {
        command.arg(format!("--pick={},{}", at.x, at.y));
    }
    command.spawn()
}

/// Starts the game again, straight back into the yard, which builds the town anew.
fn restart(farm: &mut Farm, exit: &mut MessageWriter<AppExit>) {
    let started = std::env::current_exe().and_then(|game| {
        Command::new(game)
            .args(std::env::args_os().skip(1).filter(|arg| !once(arg)))
            .arg(startup::RESUME)
            .spawn()
    });
    match started {
        Ok(_) => {
            exit.write(AppExit::Success);
        }
        Err(error) => {
            warn!("Could not start the game again: {error}");
            farm.message = RESTART;
        }
    }
}

/// What a start is told that the next one must not be.
fn once(arg: &std::ffi::OsStr) -> bool {
    let arg = arg.to_string_lossy();
    arg == startup::RESUME || arg.starts_with("--tour=")
}
