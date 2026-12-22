//! Round 13 (2026-12-21): the start-up device: what a unit's C++ initialisers did before WinMain, in Rust (src/rust/notes/startup.md).
//! Not original code.
//!
//! One file per unit, one exported function `rs_startup_<unit>`, called from the unit's own C++ initialiser slot (STARTUP_SLOT,
//! engine/rust/startup_rust.h) under RUST_INIT_<UNIT>. It fills the unit's start-up objects **in the order the unit defines them**.
//! The objects are declared by their C++ names, so the function is the same whether C++ or Rust owns the bytes.
//!
//! Before WinMain nothing of the game is set up: no log, no ini, no memory pool. A constructor that only stores constants needs no
//! code here once Rust owns the object: its start value says it.
use core::ffi::{c_char, c_void};

extern "C" {
    fn startup_c_console_command(p: *mut c_void, name: *const c_char, help: *const c_char, func: unsafe extern "C" fn());
    fn startup_c_cmdline_param(p: *mut c_void, name: *const c_char, help: *const c_char, has_argument: bool);
    fn startup_c_ui_window(p: *mut c_void);
}

/// The objects as bytes: only their addresses and sizes are used here.
#[repr(C, align(8))]
pub struct ConsoleCommand([u8; 24]);
#[repr(C, align(8))]
pub struct CmdLineParam([u8; 48]);

/// `console_command name(...)`: registers the command, sorted by name; a second one of the same name is dropped.
unsafe fn console_command(p: *mut ConsoleCommand, name: &'static core::ffi::CStr, help: &'static core::ffi::CStr, func: unsafe extern "C" fn()) {
    startup_c_console_command(p as *mut c_void, name.as_ptr(), help.as_ptr(), func);
}
/// `CmdLineParam name(...)`: appends the parameter to the list.
unsafe fn cmdline_param(p: *mut CmdLineParam, name: &'static core::ffi::CStr, help: &'static core::ffi::CStr, has_argument: bool) {
    startup_c_cmdline_param(p as *mut c_void, name.as_ptr(), help.as_ptr(), has_argument);
}
/// `ui_window name;`: the C++ virtual table and the empty gadget list; the window is in no list until `ui_window::init`.
unsafe fn ui_window(p: *mut c_void) {
    startup_c_ui_window(p);
}

pub mod ai_groups;
pub mod ai_move;
pub mod avoidance;
pub mod combat;
pub mod containers;
pub mod evil_joseph;
pub mod evil_urath;
pub mod ghost_rider;
pub mod giant_salamanka;
pub mod level_scripts;
pub mod level_scripts_common;
pub mod ls_worldmap;
pub mod luminar;
pub mod machival;
pub mod pathfinding;
pub mod phoenix;
pub mod pyrul;
pub mod serpent;
pub mod summoner;
pub mod tentacle_beast;
pub mod tiger;
pub mod titus;
pub mod ui_manager;
pub mod worldmap_automap;
