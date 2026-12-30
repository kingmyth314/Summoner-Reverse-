//! The report itself, and the messages about a renderer that does not start.
use super::{child, clean, different, fatal, files, speed, speed_run, system, tail, FILE};
use crate::settings::ini::Ini;
use crate::settings::win::message;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::ptr::null_mut;
use windows_sys::Win32::UI::WindowsAndMessaging::{IDOK, IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONWARNING, MB_OK, MB_OKCANCEL, MB_SETFOREGROUND, MB_TOPMOST, MB_YESNO};

const TITLE: &str = "Summoner report";
/// The last lines of the game's log that go into the report.
const LOG_LINES: usize = 60;

fn say(text: &str, flags: u32) -> i32 {
    message(null_mut(), text, TITLE, flags | MB_SETFOREGROUND)
}

/// The whole of `-report` and `-speedtest`.
pub unsafe fn run(speed: bool) -> i32 {
    let folder = crate::settings::folder();
    let ini = Ini::new();
    ini.set_path(&[&folder[..], b"summonerfix.ini"].concat());
    if speed {
        if crate::settings::game_runs(&ini) {
            say("The game is running. Close it, then start the speed test again.", MB_OK | MB_ICONWARNING);
            return 1;
        }
        if let Some((text, _)) = files::message(&files::before_start(&folder)) {
            say(&format!("No speed test without the game's files.\n\n{}", text.replace("\n\nStart the game anyway?", "")), MB_OK | MB_ICONWARNING);
            return 1;
        }
        let ask = "The speed test lets the computer play the same short battle with OpenGL and with Vulkan, without sound, and measures how fast it runs. It takes about a \
                   minute and ends by itself.\n\nPlease do nothing else with the computer meanwhile. Your saves and settings are not touched.";
        if say(ask, MB_OKCANCEL | MB_ICONINFORMATION) != IDOK {
            return 1;
        }
    }
    let lines = collect(&folder, &ini, speed);
    let text = clean::Cleaner::of_this_computer(&folder).text(&lines);
    if let Err(e) = child::write(&[&folder[..], FILE.as_bytes()].concat(), &text) {
        let why = String::from_utf8_lossy(&crate::editor_backup::reason(e)).into_owned();
        say(&format!("{FILE} could not be written into the game's folder: {why}."), MB_OK | MB_ICONERROR);
        return 1;
    }
    let done = format!("The report is in the file {FILE} in the game's folder.\n\nIt says what computer this is and how the game starts on it. Your name, the computer's name \
                        and your folders are left out. Nothing was sent anywhere: read the file, and pass it on yourself if you want help.\n\nShow it now?");
    if say(&done, MB_YESNO | MB_ICONINFORMATION) == IDYES {
        child::notepad(&[&folder[..], FILE.as_bytes()].concat());
    }
    0
}

/// A heading and its lines.
fn section(out: &mut Vec<Vec<u8>>, head: &str, lines: Vec<String>) {
    out.push(Vec::new());
    out.push(head.as_bytes().to_vec());
    out.extend(lines.into_iter().map(|l| format!("  {l}").into_bytes()));
}

unsafe fn collect(folder: &[u8], ini: &Ini, speed: bool) -> Vec<Vec<u8>> {
    // the player's last game first: what follows does not write this file, but another start of the game would
    let log = child::read(&[folder, b"summonerfix.log"].concat(), 1 << 20);
    let mut out = vec![b"Summoner report".to_vec(), format!("Made on {}. Nothing in it was sent anywhere.", system::now()).into_bytes()];
    section(&mut out, "The game", files::exe());
    section(&mut out, "Computer", system::computer());
    section(&mut out, "Graphics cards", system::cards());
    section(&mut out, "Screens", system::screens());
    section(&mut out, "OpenGL", child::try_renderer(folder, "opengl"));
    section(&mut out, "Vulkan", child::try_renderer(folder, "vulkan"));
    if speed {
        section(&mut out, "Speed test", child::speed_test(folder, ini));
    }
    section(&mut out, "Game files", files::list(folder));
    section(&mut out, "Settings that differ from the defaults", different::list(folder, ini));
    out.push(Vec::new());
    out.push(b"The end of the game's log (summonerfix.log, the last start of the game)".to_vec());
    match log {
        Some(l) => out.extend(tail(&l, LOG_LINES).into_iter().map(|l| [b"  ", l].concat())),
        None => out.push(b"  There is none: the game was not started here yet.".to_vec()),
    }
    out
}

/// OpenGL cannot draw the game: says so and what helps, then ends the game (the original ended without a word or crashed).
pub unsafe fn no_opengl(why: &str) -> ! {
    fatal(format!("OpenGL cannot be used: {why}").as_bytes());
    let text = format!("The game cannot draw with OpenGL on this computer: {why}.\n\nInstall the driver of your graphics card from its maker's site (NVIDIA, AMD or Intel); the one that \
                        comes with Windows is often not enough. Or choose Vulkan: start this program with -settings.\n\nStarted with -report it writes a file about this computer that \
                        helps to find the cause.");
    message(null_mut(), &text, "Summoner", MB_OK | MB_ICONERROR | MB_SETFOREGROUND | MB_TOPMOST);
    windows_sys::Win32::System::Threading::ExitProcess(1)
}

/// Vulkan was asked for and does not start. In the speed test that is its result.
pub unsafe fn no_vulkan() {
    if speed_run() {
        speed::failed("Vulkan does not start on this computer.");
    }
    let text = "Vulkan does not start on this computer, so the game uses OpenGL now.\n\nVulkan 1.3 is needed: a newer driver from the maker of your graphics card may bring it. To choose \
                OpenGL for good, press F10 in the game, or start this program with -settings.\n\nThe file summonerfix.log says what was missing.";
    message(null_mut(), text, "Summoner", MB_OK | MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST);
}
