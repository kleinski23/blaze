//! Opens the game in a window of its own. `--low` starts it in low graphics, `--uninstall`
//! takes the game off this computer.
#![windows_subsystem = "windows"]

use std::{
    env,
    net::TcpListener,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    thread,
};

use blaze_valley_windows::{
    GAME, LAUNCHER, LOW_NAME, NAME, UNINSTALL_KEY, ask, complain, local, powershell,
    serve::{ours, serve},
    tell, tool,
};

/// Saves belong to the page's address, so this must never change.
const PORT: u16 = 47831;

fn main() {
    let asked = |flag: &str| env::args().any(|given| given == flag);
    let done = if asked("--uninstall") {
        uninstall()
    } else {
        play(asked("--low"))
    };
    if let Err(problem) = done {
        complain(&problem);
    }
}

fn home() -> Result<PathBuf, String> {
    env::current_exe()
        .ok()
        .and_then(|file| file.parent().map(Path::to_path_buf))
        .ok_or_else(|| "The game could not find its own folder.".into())
}

fn play(low: bool) -> Result<(), String> {
    let game = home()?.join(GAME);
    if !game.join("index.html").is_file() {
        return Err("The game's files are missing. Please install it again.".into());
    }
    let browser = browser().ok_or(
        "Blaze Valley needs Microsoft Edge or Google Chrome. Install one of them, then try again.",
    )?;
    // A second start finds the first one serving, and only opens the window.
    match TcpListener::bind(("127.0.0.1", PORT)) {
        Ok(listener) => {
            thread::spawn(move || serve(listener, game));
        }
        Err(_) if ours(PORT) => {}
        Err(problem) => {
            return Err(format!(
                "Another program is using port {PORT}, which the game needs.\n\n{problem}"
            ));
        }
    }
    let page = format!(
        "http://127.0.0.1:{PORT}/{}",
        if low { "?graphics=low" } else { "" }
    );
    let profile = local()?.join(NAME).join("profile");
    Command::new(browser)
        .arg(format!("--app={page}"))
        .arg(format!("--user-data-dir={}", profile.display()))
        .args([
            "--no-first-run",
            "--no-default-browser-check",
            "--disable-background-mode",
            "--start-maximized",
            // A laptop with two graphics chips should play on the stronger one.
            "--force_high_performance_gpu",
        ])
        .spawn()
        .and_then(|mut window| window.wait())
        .map_err(|problem| format!("The game window could not open.\n\n{problem}"))?;
    Ok(())
}

fn browser() -> Option<PathBuf> {
    let folders = ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"];
    [
        r"Microsoft\Edge\Application\msedge.exe",
        r"Google\Chrome\Application\chrome.exe",
    ]
    .iter()
    .flat_map(|browser| {
        folders
            .iter()
            .filter_map(move |folder| Some(PathBuf::from(env::var_os(folder)?).join(browser)))
    })
    .find(|path| path.is_file())
}

fn uninstall() -> Result<(), String> {
    let home = home()?;
    if !home.join(GAME).join("index.html").is_file() {
        return Err("This is not an installed copy of the game.".into());
    }
    if !ask("Remove Blaze Valley from this computer?\n\nYour saved farm is kept.") {
        return Ok(());
    }
    if ours(PORT) {
        return Err("Blaze Valley is still open. Close it, then try again.".into());
    }
    std::fs::remove_dir_all(home.join(GAME)).map_err(|problem| {
        format!("Some of the game's files could not be removed.\n\n{problem}")
    })?;
    // Only shortcuts that point at this copy.
    let _ = powershell(
        "$shell = New-Object -ComObject WScript.Shell
         foreach ($place in 'Desktop', 'Programs') { foreach ($name in $env:BV_NAME, $env:BV_LOW) {
           $file = Join-Path ([Environment]::GetFolderPath($place)) ($name + '.lnk')
           if ((Test-Path -LiteralPath $file) -and $shell.CreateShortcut($file).TargetPath -eq $env:BV_EXE) {
             Remove-Item -LiteralPath $file } } }",
        &[
            ("BV_NAME", NAME),
            ("BV_LOW", LOW_NAME),
            ("BV_EXE", &home.join(LAUNCHER).display().to_string()),
        ],
    );
    let _ = tool("reg.exe")
        .args(["delete", UNINSTALL_KEY, "/f"])
        .status();
    tell("Blaze Valley has been removed. Your saved farm was kept.");
    // A running program cannot delete itself, so this waits until it has closed.
    let _ = tool("cmd.exe")
        .raw_arg(r#"/c ping -n 3 127.0.0.1 >nul & del "%BV_EXE%" & rmdir "%BV_HOME%""#)
        .env("BV_EXE", home.join(LAUNCHER))
        .env("BV_HOME", &home)
        .current_dir(env::temp_dir())
        .spawn();
    Ok(())
}
