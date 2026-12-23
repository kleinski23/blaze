//! The installer. The packed game follows this program in the same file; the last sixteen
//! bytes give its length and a mark. `--quiet` asks nothing, `--dir <folder>` installs there
//! instead and leaves shortcuts and the list of installed apps alone.

use std::{
    env,
    fs::{self, File},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::Stdio,
};

use blaze_valley_windows::{
    GAME, LAUNCHER, LOW_NAME, NAME, UNINSTALL_KEY, ask, complain, local, powershell, tell, tool,
};

const MARK: &[u8; 8] = b"BLAZEPAK";

fn main() {
    let given: Vec<String> = env::args().skip(1).collect();
    let quiet = given.iter().any(|flag| flag == "--quiet");
    let folder = given
        .iter()
        .position(|flag| flag == "--dir")
        .and_then(|at| given.get(at + 1))
        .map(PathBuf::from);
    if let Err(problem) = install(folder, quiet) {
        if quiet {
            eprintln!("{problem}");
        } else {
            complain(&format!("Blaze Valley was not installed.\n\n{problem}"));
        }
        std::process::exit(1);
    }
}

fn install(folder: Option<PathBuf>, quiet: bool) -> Result<(), String> {
    let (mut packed, length) = payload()?;
    let own_folder = folder.is_some();
    let home = match folder {
        Some(folder) => folder,
        None => local()?.join("Programs").join(NAME),
    };
    if !quiet
        && !ask(&format!(
            "Install Blaze Valley?\n\nIt goes in {}",
            home.display()
        ))
    {
        return Ok(());
    }
    println!("Installing Blaze Valley. This takes a minute or two.");
    clear_old(&home, own_folder)?;
    fs::create_dir_all(&home).map_err(|error| error.to_string())?;
    unpack(&mut packed, length, &home)?;
    if !home.join(LAUNCHER).is_file() || !home.join(GAME).join("index.html").is_file() {
        return Err("Some files are missing after unpacking. Please download it again.".into());
    }
    if !own_folder {
        shortcuts(&home)?;
        register(&home, length)?;
    }
    println!("Done.");
    if !quiet {
        tell(
            "Blaze Valley is installed.\n\nThe desktop has two shortcuts: the full game, and one in low graphics for slow computers. Both open the same farm.",
        );
    }
    Ok(())
}

fn payload() -> Result<(File, u64), String> {
    let read = || -> std::io::Result<(File, u64, [u8; 8])> {
        let mut file = File::open(env::current_exe()?)?;
        let end = file.seek(SeekFrom::End(-16))?;
        let (mut length, mut mark) = ([0; 8], [0; 8]);
        file.read_exact(&mut length)?;
        file.read_exact(&mut mark)?;
        let length = u64::from_le_bytes(length);
        file.seek(SeekFrom::Start(end.saturating_sub(length)))?;
        Ok((file, length, mark))
    };
    match read() {
        Ok((file, length, mark)) if &mark == MARK => Ok((file, length)),
        _ => Err("The installer is incomplete. Please download it again.".into()),
    }
}

/// Clears the game out of an earlier install. Never touches a folder that is not one. In the
/// game's usual place, what an interrupted install left behind counts as one.
fn clear_old(home: &Path, own_folder: bool) -> Result<(), String> {
    let game = home.join(GAME);
    let whole = home.join(LAUNCHER).is_file() && game.join("index.html").is_file();
    let partial = || {
        home.read_dir().is_ok_and(|files| {
            files
                .flatten()
                .all(|file| file.file_name() == GAME || file.file_name() == LAUNCHER)
        })
    };
    if whole || (!own_folder && game.is_dir() && partial()) {
        // Fails while the game runs, before anything is removed.
        if home.join(LAUNCHER).is_file() {
            File::options()
                .write(true)
                .open(home.join(LAUNCHER))
                .map_err(|_| "Blaze Valley is open. Close it, then try again.")?;
        }
        fs::remove_dir_all(&game).map_err(|error| error.to_string())?;
    } else if home
        .read_dir()
        .is_ok_and(|mut files| files.next().is_some())
    {
        return Err(format!("{} already holds something else.", home.display()));
    }
    Ok(())
}

fn unpack(packed: &mut File, length: u64, home: &Path) -> Result<(), String> {
    let mut tar = tool("tar.exe")
        .args(["-xzf", "-", "-C"])
        .arg(home)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|error| error.to_string())?;
    let mut pipe = tar
        .stdin
        .take()
        .ok_or("Windows could not unpack the game.")?;
    let (mut left, mut shown) = (length, 0);
    let mut buffer = vec![0; 1 << 20];
    while left > 0 {
        let wanted = buffer.len().min(left as usize);
        packed
            .read_exact(&mut buffer[..wanted])
            .map_err(|error| error.to_string())?;
        pipe.write_all(&buffer[..wanted])
            .map_err(|error| format!("Unpacking stopped. Is the disk full?\n\n{error}"))?;
        left -= wanted as u64;
        let percent = (length - left) * 100 / length;
        if percent >= shown + 5 {
            shown = percent;
            print!("\r{percent}%  ");
            let _ = std::io::stdout().flush();
        }
    }
    drop(pipe);
    println!();
    let status = tar.wait().map_err(|error| error.to_string())?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| "Unpacking failed. The download may be damaged, or the disk full.".into())
}

fn shortcuts(home: &Path) -> Result<(), String> {
    powershell(
        "$ErrorActionPreference = 'Stop'
         $shell = New-Object -ComObject WScript.Shell
         foreach ($place in 'Desktop', 'Programs') { foreach ($low in $false, $true) {
           $name = if ($low) { $env:BV_LOW } else { $env:BV_NAME }
           $link = $shell.CreateShortcut((Join-Path ([Environment]::GetFolderPath($place)) ($name + '.lnk')))
           $link.TargetPath = Join-Path $env:BV_HOME $env:BV_EXE
           $link.WorkingDirectory = $env:BV_HOME
           $link.IconLocation = Join-Path $env:BV_HOME 'game\\assets\\orchard-farm.ico'
           if ($low) { $link.Arguments = '--low' }
           $link.Save() } }",
        &[
            ("BV_NAME", NAME),
            ("BV_LOW", LOW_NAME),
            ("BV_EXE", LAUNCHER),
            ("BV_HOME", &home.display().to_string()),
        ],
    )
    .map_err(|problem| format!("The shortcuts could not be made. {problem}"))
}

/// Lists the game under Settings, Apps, so it can be removed there.
fn register(home: &Path, length: u64) -> Result<(), String> {
    let launcher = home.join(LAUNCHER).display().to_string();
    let icon = home.join(GAME).join(r"assets\orchard-farm.ico");
    let kilobytes = (length / 1024).min(u64::from(u32::MAX)).to_string();
    for (name, kind, value) in [
        ("DisplayName", "REG_SZ", NAME),
        ("DisplayVersion", "REG_SZ", env!("CARGO_PKG_VERSION")),
        ("DisplayIcon", "REG_SZ", &icon.display().to_string()),
        ("InstallLocation", "REG_SZ", &home.display().to_string()),
        (
            "UninstallString",
            "REG_SZ",
            &format!("\"{launcher}\" --uninstall"),
        ),
        ("EstimatedSize", "REG_DWORD", &kilobytes),
        ("NoModify", "REG_DWORD", "1"),
        ("NoRepair", "REG_DWORD", "1"),
    ] {
        let done = tool("reg.exe")
            .args([
                "add",
                UNINSTALL_KEY,
                "/v",
                name,
                "/t",
                kind,
                "/d",
                value,
                "/f",
            ])
            .status();
        if !done.is_ok_and(|status| status.success()) {
            return Err("Windows would not list the game among its apps.".into());
        }
    }
    Ok(())
}
