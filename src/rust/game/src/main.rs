//! Summoner's entry point (since 2026-12-24 the whole exe is Rust; before, round 5's inversion spike, src/rust/notes/spike.md). The C runtime's
//! start-up code calls `main`, which calls the game's `WinMain` (main_loop) as the original's runtime did.
//! With `-settings` it shows the settings window instead (pathfinding::settings) and the game does not start.
//! `no_std` and `no_main`: the pathfinding crate has its own panic handler and allocators.

#![no_std]
#![no_main]
#![allow(non_upper_case_globals)] // the two names the graphics drivers look for
#![windows_subsystem = "windows"]

// The game.
extern crate pathfinding;

use core::ffi::c_void;
use windows_sys::Win32::System::Environment::GetCommandLineA;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleA;
use windows_sys::Win32::System::Threading::{GetStartupInfoA, STARTF_USESHOWWINDOW, STARTUPINFOA};

const SW_SHOWDEFAULT: i32 = 10;

// Read by the graphics drivers in the exe's export table before the game runs: on a computer with two graphics chips, NVIDIA's and AMD's drivers
// then take the strong one, for OpenGL too (Vulkan asks by itself: vk_pick_gpu). build.rs exports them; tools/rust-game.mjs checks the exe.
#[used]
#[no_mangle]
pub static NvOptimusEnablement: u32 = 1;
#[used]
#[no_mangle]
pub static AmdPowerXpressRequestHighPerformance: u32 = 1;

extern "system" {
    // The game's (main_loop; Sum.exe 0x43e5e0): int WINAPI WinMain(HINSTANCE, HINSTANCE, LPSTR, int).
    fn WinMain(instance: *mut c_void, prev: *mut c_void, cmd_line: *const u8, show: i32) -> i32;
}

/// The command line after the program name, as the MinGW runtime's own `main` (crtexewin.c) passes it to `WinMain`:
/// the first token (quoted or not) and the blanks after it skipped.
unsafe fn command_tail(mut p: *const u8) -> *const u8 {
    let mut quoted = false;
    while *p > b' ' || (*p != 0 && quoted) {
        if *p == b'"' {
            quoted = !quoted;
        }
        p = p.add(1);
    }
    while *p != 0 && *p <= b' ' {
        p = p.add(1);
    }
    p
}

/// The C entry point (called by the C runtime's mainCRTStartup / WinMainCRTStartup).
#[no_mangle]
pub extern "C" fn main(_argc: i32, _argv: *const *const u8) -> i32 {
    unsafe {
        let mut si: STARTUPINFOA = core::mem::zeroed();
        si.cb = core::mem::size_of::<STARTUPINFOA>() as u32;
        GetStartupInfoA(&mut si);
        let show = if si.dwFlags & STARTF_USESHOWWINDOW != 0 { si.wShowWindow as i32 } else { SW_SHOWDEFAULT };
        let line = command_tail(GetCommandLineA());
        // Before anything of the game: no log, no single-instance check, no window of the game.
        if pathfinding::settings::wanted(line) {
            return pathfinding::settings::run(line, show);
        }
        // -report, -speedtest (pathfinding::report): programs of their own, too.
        if let Some(code) = pathfinding::report::main(line) {
            return code;
        }
        // A question about display settings that waits since the last start (settings/pending.rs), before anything reads them.
        pathfinding::settings::wait_for_the_old_one(line);
        if !pathfinding::report::speed_run() {
            if !pathfinding::report::files_there() {
                return 1;
            }
            pathfinding::settings::game_page::at_start();
        }
        WinMain(GetModuleHandleA(core::ptr::null()) as *mut c_void, core::ptr::null_mut(), line, show)
    }
}
