//! What the launcher and the installer share.

pub mod serve;

use std::{
    ffi::c_void,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
};

pub const NAME: &str = "Blaze Valley";
pub const LOW_NAME: &str = "Blaze Valley (Low graphics)";
pub const LAUNCHER: &str = "Blaze Valley.exe";
/// Holds the page, the game and its assets, beside the launcher.
pub const GAME: &str = "game";
pub const UNINSTALL_KEY: &str =
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\BlazeValley";

const NO_WINDOW: u32 = 0x0800_0000;

#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(owner: *mut c_void, text: *const u16, title: *const u16, kind: u32) -> i32;
}

fn show(text: &str, kind: u32) -> i32 {
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<_>>();
    let (text, title) = (wide(text), wide(NAME));
    // Both strings end in a zero and outlive the call.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), kind) }
}

pub fn complain(text: &str) {
    show(text, 0x10);
}

pub fn tell(text: &str) {
    show(text, 0x40);
}

/// Asks a yes or no question.
pub fn ask(text: &str) -> bool {
    show(text, 0x24) == 6
}

/// A Windows tool, by its full path, run without a window of its own.
pub fn tool(path: &str) -> Command {
    let system = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let mut command = Command::new(PathBuf::from(system).join("System32").join(path));
    command
        .creation_flags(NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

/// Runs a PowerShell script. Values reach it as environment variables, never as script text.
pub fn powershell(script: &str, values: &[(&str, &str)]) -> Result<(), String> {
    let status = tool(r"WindowsPowerShell\v1.0\powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .envs(values.iter().copied())
        .status()
        .map_err(|error| error.to_string())?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("PowerShell ended with {status}"))
}

/// `%LOCALAPPDATA%`, where both the game and its saves live.
pub fn local() -> Result<PathBuf, String> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| "Windows did not say where this user's files belong.".into())
}
