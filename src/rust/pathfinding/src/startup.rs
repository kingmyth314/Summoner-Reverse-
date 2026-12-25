//! Round 13 (2026-12-21): the start-up device: what a unit's C++ initialisers did before WinMain, in Rust (src/rust/notes/startup.md).
//! Not original code.
//!
//! One file per unit, one exported function `rs_startup_<unit>`, called from the unit's own C++ initialiser slot (STARTUP_SLOT,
//! engine/rust/startup_rust.h) under RUST_INIT_<UNIT>. It fills the unit's start-up objects **in the order the unit defines them**.
//! The objects are declared by their C++ names, so the function is the same whether C++ or Rust owns the bytes.
//!
//! Before WinMain nothing of the game is set up: no log, no ini, no memory pool. A constructor that only stores constants needs no
//! code here once Rust owns the object: its start value says it.
//!
//! The constructors of classes are C++ (`startup_c_<class>`, modern/rust_startup.cpp, placement new), so the virtual tables stay
//! the C++'s. The lanes call them directly (`extern "C"` below) or through the wrappers; the sizes below are asserted there.
use core::ffi::{c_char, c_int, c_void};

extern "C" {
    #[link_name = "rs_console_saves_console_command_ctor"] pub fn startup_c_console_command(p: *mut c_void, name: *const c_char, help: *const c_char, func: unsafe extern "C" fn());
    #[link_name = "rs_console_saves_cmdlineparam_ctor"] pub fn startup_c_cmdline_param(p: *mut c_void, name: *const c_char, help: *const c_char, has_argument: bool);
    #[link_name = "rs_ctor_ui_window"] pub fn startup_c_ui_window(p: *mut c_void);
    // stage 2 (2026-12-21)
    #[link_name = "rs_ctor_ui_button"] pub fn startup_c_ui_button(p: *mut c_void);
    #[link_name = "rs_ctor_ui_inputbox"] pub fn startup_c_ui_inputbox(p: *mut c_void);
    #[link_name = "rs_ctor_ui_container"] pub fn startup_c_ui_container(p: *mut c_void);
    #[link_name = "rs_ctor_ui_listbox"] pub fn startup_c_ui_listbox(p: *mut c_void);
    #[link_name = "rs_ctor_ui_static"] pub fn startup_c_ui_static(p: *mut c_void);
    #[link_name = "rs_ctor_ui_checkbox"] pub fn startup_c_ui_checkbox(p: *mut c_void);
    pub fn startup_c_ui_radio_button(p: *mut c_void);
    #[link_name = "rs_file_objects_StringPool_ctor_size"] pub fn startup_c_string_pool_size(p: *mut c_void, max_length: c_int);
    #[link_name = "rs_ctor_dialogue_box"] pub fn startup_c_dialogue_box(p: *mut c_void);
    #[link_name = "rs_ctor_dialogue_topic_list"] pub fn startup_c_dialogue_topic_list(p: *mut c_void);
    #[link_name = "rs_ctor_conversation"] pub fn startup_c_conversation(p: *mut c_void);
    #[link_name = "rs_ctor_conversation_controller"] pub fn startup_c_conversation_controller(p: *mut c_void);
    // for data_b and data_c
    #[link_name = "rs_ctor_container"] pub fn startup_c_container(p: *mut c_void);
    #[link_name = "rs_ctor_Character"] pub fn startup_c_character(p: *mut c_void);
    #[link_name = "rs_ctor_item_obj"] pub fn startup_c_item_obj(p: *mut c_void);
    #[link_name = "rs_ctor_obj_int"] pub fn startup_c_obj(p: *mut c_void, type_: c_int);
    #[link_name = "rs_ctor_cutscene"] pub fn startup_c_cutscene(p: *mut c_void);
    #[link_name = "rs_ctor_effect_object"] pub fn startup_c_effect_object(p: *mut c_void);
}
#[inline(always)]
pub unsafe fn startup_c_norlsallocpool(p: *mut c_void) { crate::allocators::rs_allocators_NoRlsAllocPool_ctor(p.cast()) }

/// The objects as bytes: only their addresses and sizes are used here (x64 sizes; modern/rust_startup.cpp asserts them).
#[repr(C, align(8))]
pub struct ConsoleCommand([u8; 24]);
#[repr(C, align(8))]
pub struct CmdLineParam([u8; 48]);
#[repr(C, align(8))]
pub struct UiWindow([u8; 0x568]);
#[repr(C, align(8))]
pub struct UiButton([u8; 0x498]);
#[repr(C, align(8))]
pub struct UiInputbox([u8; 0x5f8]);
#[repr(C, align(8))]
pub struct UiContainer([u8; 0x3d0]);
#[repr(C, align(8))]
pub struct UiListbox([u8; 0x390]);
#[repr(C, align(8))]
pub struct UiStatic([u8; 0x420]);
/// ui_checkbox and ui_radio_button (one size).
#[repr(C, align(8))]
pub struct UiCheckbox([u8; 0x3e8]);
#[repr(C, align(8))]
pub struct NoRlsAllocPool([u8; 0x30]);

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
/// The gadgets: `ui_button name;` and so on (no list either: a gadget is linked into its window by its `create`).
unsafe fn ui_button(p: *mut c_void) {
    startup_c_ui_button(p);
}
unsafe fn ui_inputbox(p: *mut c_void) {
    startup_c_ui_inputbox(p);
}
unsafe fn ui_container(p: *mut c_void) {
    startup_c_ui_container(p);
}
unsafe fn ui_listbox(p: *mut c_void) {
    startup_c_ui_listbox(p);
}
unsafe fn ui_static(p: *mut c_void) {
    startup_c_ui_static(p);
}
unsafe fn ui_checkbox(p: *mut c_void) {
    startup_c_ui_checkbox(p);
}
unsafe fn ui_radio_button(p: *mut c_void) {
    startup_c_ui_radio_button(p);
}
unsafe fn norlsallocpool(p: *mut c_void) {
    startup_c_norlsallocpool(p);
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
pub mod script_editor;
pub mod serpent;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod bmpman;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod camera;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod character_instance;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod characterinfo;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod cmdline;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod cutscene;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod effect_mem;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod frame;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod fx;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod gameplay;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod gr_3d;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod gr_line;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod levelrender;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod living_entity;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod movement;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod objects;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod os;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod party_inventory;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod player;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod render_scene;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod s3d;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod shadows;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod snd;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod snow;
pub mod summoner;
pub mod tentacle_beast;
pub mod tiger;
pub mod titus;
pub mod ui_manager;
// data_a (round 13 stage 2): the groups first, screens and ui.
pub mod ai;
pub mod automap;
pub mod console;
pub mod conversation;
pub mod conversationctl;
pub mod dialogue_box;
pub mod game_input;
pub mod gr;
pub mod interface;
pub mod loadgame_states;
pub mod spells;
pub mod mp_stub;
pub mod gr_stub;
pub mod tutorial;
pub mod worldmap_automap;
// data_c: the unit's objects are Rust's only with the group's HAND half
pub mod vfx_mesh;
// Round 15 stage 2 (2026-12-23): the retired build has no C++ initialiser and no C++ constructor wrapper (notes/startup.md, "The retired build").
pub mod order;
