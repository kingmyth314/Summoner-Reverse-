//! Summoner's setup: finds the player's own copy of the game, checks it, and adds the 64-bit game (docs/installer.md). The game's exe is inside
//! this program (build.rs). It uses no network, asks for no administrator rights and changes nothing of the original.
#![windows_subsystem = "windows"]
mod check;
mod find;
mod ui;
mod win;
mod work;

use std::{env, path::{absolute, PathBuf}, process::ExitCode};
use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};

const HELP: &str = "Summoner setup. Without options: a window.
  -check [DIR]          looks for copies of Summoner (or at DIR) and says what it finds; changes nothing
  -install DIR          adds the 64-bit game to the copy in DIR
      -to DIR2          makes a separate copy in DIR2 and adds it there; DIR is only read
      -shortcut DIR3    puts the shortcut into DIR3 (without this option: no shortcut)
  -remove DIR           removes the 64-bit game from DIR; the original and the saves stay";

fn commands(args: &[String]) -> Result<String, String> {
    let dir = |name: &str| args.iter().position(|a| a == name).map(|i| args.get(i + 1).filter(|d| !d.starts_with('-')).and_then(|d| absolute(d).ok()).ok_or(format!("{name} needs a folder")));
    let opt = |name: &str| dir(name).transpose();
    for a in args.iter().filter(|a| a.starts_with('-')) {
        if !["-check", "-install", "-to", "-shortcut", "-remove"].contains(&a.as_str()) {
            return Err(HELP.into());
        }
    }
    if args[0] == "-check" {
        let list: Vec<PathBuf> = if args.len() > 1 { vec![dir("-check").unwrap()?] } else { find::copies() };
        let mut t = format!("version {}\n{} found\n", env!("SETUP_VERSION"), list.len());
        for d in &list {
            t += &match check::look(d) {
                Ok(f) => format!("ok {} | {} | new game: {:?} | {} | a separate copy takes {}\n", d.display(), if f.tested { "the tested version" } else { "another version or language" }, work::state(d),
                    if work::writable(d) { "can be written to" } else { "write-protected" }, work::size(work::needed(d).iter().map(|x| x.0).sum())),
                Err(e) => format!("no {}\n", e.trim_end().replace('\n', " ")),
            };
        }
        return if list.is_empty() || t.contains("\nno ") { Err(t) } else { Ok(t) };
    }
    if let Some(d) = opt("-remove")? {
        return work::remove(&d);
    }
    let Some(d) = opt("-install")? else { return Err(HELP.into()) };
    let (to, link) = (opt("-to")?, opt("-shortcut")?);
    let done = work::install(&check::look(&d)?, to.as_deref(), link.as_deref(), &work::Progress::default())?;
    Ok(format!("installed: {}{}", done.exe.display(), done.note.map_or(String::new(), |n| format!("\n{n}"))))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    if args.is_empty() {
        ui::run();
        return ExitCode::SUCCESS;
    }
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    use std::io::Write;
    match commands(&args) {
        Ok(t) => {
            let _ = writeln!(std::io::stdout(), "{}", t.trim_end());
            ExitCode::SUCCESS
        }
        Err(t) => {
            let _ = writeln!(std::io::stderr(), "{}", t.trim_end());
            ExitCode::FAILURE
        }
    }
}
