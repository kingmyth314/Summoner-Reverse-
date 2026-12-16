//! The inversion spike (round 5 of the Rust port, 2026-12-15; src/rust/notes/spike.md): the Summoner exe built by
//! cargo. The Rust side owns the C entry point `main`, which the MinGW C runtime's start-up code calls (after it ran
//! the C++ static constructors); it calls the C++ game's `WinMain` (game/summoner.cpp), linked in as a static library
//! that tools/spike-build.mjs makes from tools/link-build.mjs's objects. The ported modules come from the pathfinding
//! crate, an rlib here.
//!
//! `no_std` and `no_main` because the pathfinding crate defines the `#[panic_handler]` and `rust_eh_personality` a
//! `no_std` static library needs; a `std` exe brings its own and the two clash. A `std` entry needs those two items
//! behind a feature of the pathfinding crate (the notes).

#![cfg_attr(not(feature = "std"), no_std)]
#![no_main]
#![windows_subsystem = "windows"]

// Linked for its #[no_mangle] functions, which only the C++ calls.
extern crate pathfinding;

use core::ffi::c_void;
use windows_sys::Win32::System::Environment::GetCommandLineA;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleA;
use windows_sys::Win32::System::Threading::{GetStartupInfoA, STARTF_USESHOWWINDOW, STARTUPINFOA};

const SW_SHOWDEFAULT: i32 = 10;

extern "system" {
    // game/summoner.cpp, 0x43e5e0: int WINAPI WinMain(HINSTANCE, HINSTANCE, LPSTR, int).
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
        WinMain(GetModuleHandleA(core::ptr::null()) as *mut c_void, core::ptr::null_mut(), command_tail(GetCommandLineA()), show)
    }
}
