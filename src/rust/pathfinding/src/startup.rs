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

#[cfg(feature = "data_gr_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod bmpman;
#[cfg(feature = "data_party_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod camera;
#[cfg(feature = "data_anim_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod character_instance;
#[cfg(feature = "data_party_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod characterinfo;
#[cfg(feature = "data_engine_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod cmdline;
pub mod combat;
#[cfg(feature = "data_scene_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod cutscene;
#[cfg(feature = "data_anim_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod effect_mem;
#[cfg(feature = "data_scene_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod frame;
#[cfg(feature = "data_scene_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod fx;
#[cfg(feature = "data_party_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod gameplay;
#[cfg(feature = "data_gr_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod gr_3d;
#[cfg(feature = "data_gr_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod gr_line;
#[cfg(feature = "data_scene_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod levelrender;
#[cfg(feature = "data_party_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod living_entity;
#[cfg(feature = "data_anim_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod movement;
#[cfg(feature = "data_party_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod objects;
#[cfg(feature = "data_engine_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod os;
#[cfg(feature = "data_party_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod party_inventory;
#[cfg(feature = "data_party_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod player;
#[cfg(feature = "data_scene_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod render_scene;
#[cfg(feature = "data_scene_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod s3d;
#[cfg(feature = "data_scene_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod shadows;
#[cfg(feature = "data_engine_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod snd;
#[cfg(feature = "data_scene_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod snow;
pub mod summoner;
pub mod ui_manager;
#[cfg(feature = "data_anim_hand")] // data_c: the unit's objects are Rust's only with the group's HAND half
pub mod vfx_mesh;
