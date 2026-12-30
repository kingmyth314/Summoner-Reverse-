//! The child of `-speedtest-run`: the game itself, with the settings of child.rs `prepare`. From the main menu it starts the battle "Host against
//! host" (84 fighters; no save is read or written), measures the frames of the fight and ends the process at once, without the game's own closing,
//! which would write summoner.cfg.
use super::child::RUN_LIMIT;
use super::probe::answer;
use super::times;
use crate::skirmish::{battle, setup};
use alloc::format;
use alloc::vec::Vec;
use core::ptr::{addr_of_mut, null, null_mut};
use windows_sys::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows_sys::Win32::System::Threading::{CreateThread, ExitProcess, GetCurrentProcess, Sleep, TerminateProcess};

const BATTLE: &str = "host-against-host";
/// Frames of the fight before the first one that counts: textures and sounds are loaded meanwhile.
const FIRST: u32 = 60;
/// 20 seconds of the battle's own clock, or this much of the player's time.
const FRAMES: usize = 1200;
const SECONDS: f64 = 15.0;

struct State {
    asked: bool,
    seen: u32,
    last: i64,
    ms: Vec<f32>,
    total: f64,
}
static mut S: State = State { asked: false, seen: 0, last: 0, ms: Vec::new(), total: 0.0 };

/// Whatever hangs, this process does not outlive its time, also when nobody waits for it any more.
unsafe extern "system" fn give_up(_: *mut core::ffi::c_void) -> u32 {
    Sleep((RUN_LIMIT - 5) * 1000);
    answer("The battle was not over in time.");
    TerminateProcess(GetCurrentProcess(), 3);
    0
}

pub unsafe fn begin() {
    CreateThread(null(), 0, Some(give_up), null(), 0, null_mut());
}

/// An error that ends the game: no window that nobody expects, the text goes into the report.
pub unsafe fn failed(why: &str) -> ! {
    answer(&format!("FAILED: {why}"));
    ExitProcess(1)
}

/// After every turn of the main loop.
pub unsafe fn tick() {
    let s = &mut *addr_of_mut!(S);
    let mut now = 0i64;
    QueryPerformanceCounter(&mut now);
    if !s.asked {
        extern "C" {
            fn rs_game_misc_gameseq_get_state() -> i32;
        }
        if rs_game_misc_gameseq_get_state() == 1 {
            s.asked = true;
            let Some((_, b)) = setup::built_in().into_iter().find(|b| b.0 == BATTLE) else { failed("the battle is not there") };
            if let Err(e) = battle::start(&b) {
                failed(&e);
            }
        }
        return;
    }
    if !battle::battle().is_some_and(|b| b.phase == battle::Phase::Fighting) {
        if s.seen > 0 {
            done(s); // over before its time
        }
        return;
    }
    s.seen += 1;
    if s.seen > FIRST {
        let mut f = 0i64;
        QueryPerformanceFrequency(&mut f);
        let ms = (now - s.last) as f64 * 1000.0 / f as f64;
        s.ms.push(ms as f32);
        s.total += ms;
        if s.ms.len() >= FRAMES || s.total >= SECONDS * 1000.0 {
            done(s);
        }
    }
    s.last = now;
}

unsafe fn done(s: &State) -> ! {
    let drew = if crate::host_display::display::live_vulkan() { "Vulkan" } else { "OpenGL" };
    let (w, h) = crate::host_display::display::live_client();
    match times::summary(&s.ms) {
        Some(t) => answer(&format!("{t}, drawn by {drew} at {w} x {h}")),
        None => failed("too few frames to measure"),
    }
    ExitProcess(0)
}
