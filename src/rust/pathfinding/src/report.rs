//! `Summoner-x64.exe -report` and `-speedtest` (round 22, 2026-12-30, src/rust/notes/r22-report.md): a text file about the computer and the game for
//! the player to read and pass on, and the look at the game's files before the game starts. Nothing is sent anywhere, and no name and no path of
//! the player's is written (`clean`).
//!
//! What can hang or crash (starting OpenGL, Vulkan, the game itself) runs in processes of its own, this exe again: `-report-try opengl|vulkan` and
//! `-speedtest-run opengl|vulkan`. They write a log of their own, which the first process reads and deletes; summonerfix.log is not touched.
//! `-speedtest-run` plays with a copy of summonerfix.ini, so the player's settings and saves are never written.
#[path = "report/clean.rs"]
pub mod clean;
#[path = "report/files.rs"]
pub mod files;
#[path = "report/system.rs"]
pub mod system;
#[path = "report/different.rs"]
pub mod different;
#[path = "report/child.rs"]
pub mod child;
#[path = "report/times.rs"]
pub mod times;
#[cfg(not(test))]
#[path = "report/probe.rs"]
pub mod probe;
#[cfg(not(test))]
#[path = "report/speed.rs"]
pub mod speed;
#[cfg(not(test))]
#[path = "report/program.rs"]
mod program;
#[cfg(not(test))]
pub use program::{no_opengl, no_vulkan};

use crate::settings::ini::z;
use crate::settings::win::message;
use alloc::vec::Vec;
use core::ffi::CStr;
use core::ptr::null_mut;
use core::sync::atomic::{AtomicU8, Ordering};
use windows_sys::Win32::UI::WindowsAndMessaging::{IDYES, MB_DEFBUTTON2, MB_ICONERROR, MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MB_YESNO};

pub const FILE: &str = "summoner-report.txt";

#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u8)]
pub enum Mode {
    /// The game, or the settings window.
    None,
    Report,
    SpeedTest,
    /// A child: one renderer is started and closed.
    Try,
    /// A child: the game plays the speed test's battle.
    Run,
}

static MODE: AtomicU8 = AtomicU8::new(Mode::None as u8);

/// What the command line asks for, and the word after it. No memory is taken here: the allocator reads the ini that `ini_name` names.
fn asked(line: &[u8]) -> (Mode, &[u8]) {
    let mut words = line.split(|c| c.is_ascii_whitespace()).filter(|w| !w.is_empty());
    while let Some(w) = words.next() {
        for (name, mode) in [(&b"-report"[..], Mode::Report), (b"-speedtest", Mode::SpeedTest), (b"-report-try", Mode::Try), (b"-speedtest-run", Mode::Run)] {
            if w.eq_ignore_ascii_case(name) {
                return (mode, words.next().unwrap_or(b""));
            }
        }
    }
    (Mode::None, b"")
}

/// Is this the process that plays the speed test?
#[inline(always)]
pub fn speed_run() -> bool {
    MODE.load(Ordering::Relaxed) == Mode::Run as u8
}
/// The settings file of this process, beside the exe.
pub fn ini_name() -> &'static CStr {
    if speed_run() { child::INI } else { c"summonerfix.ini" }
}
/// The log of this process, beside the exe.
pub fn log_name() -> &'static [u8] {
    match MODE.load(Ordering::Relaxed) {
        m if m == Mode::Try as u8 || m == Mode::Run as u8 => child::LOG,
        _ => b"summonerfix.log",
    }
}

/// The entry of the exe asks first. Some: the program's exit code, the game does not start.
#[cfg(not(test))]
pub unsafe fn main(line: *const u8) -> Option<i32> {
    let (mode, word) = asked(CStr::from_ptr(line.cast()).to_bytes());
    MODE.store(mode as u8, Ordering::Relaxed);
    match mode {
        Mode::None => None,
        Mode::Report => Some(program::run(false)),
        Mode::SpeedTest => Some(program::run(true)),
        Mode::Try => Some(probe::run(word)),
        Mode::Run => {
            speed::begin();
            None
        }
    }
}

/// The game's files before a normal start: false when the game shall not start.
pub unsafe fn files_there() -> bool {
    let bad = files::before_start(&crate::settings::folder());
    let Some((text, can_go_on)) = files::message(&bad) else { return true };
    if can_go_on {
        message(null_mut(), &text, "Summoner", MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING | MB_SETFOREGROUND) == IDYES
    } else {
        message(null_mut(), &text, "Summoner", MB_OK | MB_ICONERROR | MB_SETFOREGROUND);
        false
    }
}

/// The last `n` lines, without their line ends.
fn tail(text: &[u8], n: usize) -> Vec<&[u8]> {
    let all: Vec<&[u8]> = text.split(|&c| c == b'\n').map(|l| l.strip_suffix(b"\r").unwrap_or(l)).filter(|l| !l.is_empty()).collect();
    all[all.len().saturating_sub(n)..].to_vec()
}

/// The game's main loop, after every turn.
#[inline(always)]
pub unsafe fn tick() {
    #[cfg(not(test))]
    if speed_run() {
        speed::tick();
    }
}

/// An error of the game that ends it: into the log too, so that a report has it. In the speed test's game no window may wait for a player.
pub unsafe fn fatal(text: &[u8]) {
    let line: Vec<u8> = text.iter().take_while(|&&c| c != 0).map(|&c| if c < b' ' { b' ' } else { c }).collect();
    #[cfg(not(test))]
    {
        crate::host_display::host::log_msg(&line[..line.len().min(1000)]);
        if speed_run() {
            speed::failed(&alloc::string::String::from_utf8_lossy(&line));
        }
    }
    let _ = line;
}

/// A path with its closing NUL.
fn path_in(folder: &[u8], name: &[u8]) -> Vec<u8> {
    z(&[folder, name].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_line() {
        let a = |s: &'static str| asked(s.as_bytes());
        assert_eq!(a(""), (Mode::None, &b""[..]));
        assert_eq!(a("-reports -settings report"), (Mode::None, &b""[..]));
        assert_eq!(a(" -eax  -Report "), (Mode::Report, &b""[..]));
        assert_eq!(a("-speedtest"), (Mode::SpeedTest, &b""[..]));
        assert_eq!(a("-report-try vulkan"), (Mode::Try, &b"vulkan"[..]));
        assert_eq!(a("-speedtest-run opengl -x"), (Mode::Run, &b"opengl"[..]));
        // a normal start: the player's own files
        assert_eq!((ini_name(), log_name(), speed_run()), (c"summonerfix.ini", &b"summonerfix.log"[..], false));
    }

    #[test]
    fn the_end_of_a_log() {
        assert_eq!(tail(b"a\r\nb\n\r\nc", 2), [&b"b"[..], b"c"]);
        assert_eq!(tail(b"a\r\n", 5), [&b"a"[..]]);
        assert!(tail(b"", 5).is_empty());
    }
}
