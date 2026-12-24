//! Round 13 of the parallel Rust port (2026-12-21): the script editor, part 3 (lane editor_world,
//! src/rust/notes/round13-lanes.md): the frame, the input, picking and the ray tests, drawing the navpoints and markers,
//! placing (creatures, navpoints, camera navpoints), deleting, selecting, the buttons' state, the selection panel, the
//! status line, and the helpers only the editor uses (`gr_draw_sphere`, `gr_draw_arrow_3d`, `ix_ray_sphere`,
//! `ix_ray_box_oriented`, `ix_ray_boundingbox`, `ui_get_top_modal_window`, `ui_window::is_shown /
//! find_gadget_by_id`, `ui_button::is_latched / set_latched / toggle_latched`, `sound_emitter_get_sound /
//! get_repeat_delay`, `cutscene_script_rewind_actors`). Notes: src/rust/notes/editor_world.md.
//!
//! Design (the earlier lanes' device): C++ owns every object (the gadgets, characters, navpoint tables, the editor's
//! globals, which have no `static`, so the Rust reaches them by their plain names). The Rust reads and writes them
//! through raw pointers at the x64 offsets below; the glue (`modern/rust_editor_world.cpp`) asserts each against
//! `offsetof` at compile time. Every call out of a function goes to the public C++ name the 64-bit C++ body calls
//! (Observed in the clang objects of the --rust build, 2026-12-21), so a call between lanes or within this lane reaches
//! the owner's glue and a test's stand-ins alike. Two calls are virtual in the C++ and stay virtual here:
//! `ui_listbox_entry::set_text` (slot 0) and `ui_window::is_disabled` in `ui_window::is_shown` and
//! `ui_get_top_modal_window` (slot 4). `sinf` / `cosf` / `sqrtf` are the C runtime's, as clang calls them.
//!
//! Floats: the 64-bit build evaluates a float expression in double until it is stored or passed
//! (`-ffp-eval-method=double`). One operation computed in double and rounded equals the f32 operation, so only the
//! chained expressions are written in f64 here: the box radius of `pick_hover`, the navpoint drag's height and heading,
//! the plane's d, `ix_ray_boundingbox`'s parameters and hit components, `ix_ray_sphere`'s discriminant, and the dot
//! products of the inline `vector3::dot`. The inline vector3 operators round each component (their results are
//! constructor arguments).

#![cfg(not(test))]
#![allow(dead_code, non_upper_case_globals, non_snake_case, clippy::missing_safety_doc)]

use crate::editor_shared as es;
use core::ffi::{c_char, c_void};
use core::ptr::{addr_of, addr_of_mut, null_mut};

// ---- The counters: one per function (the lane table's order), then events --------------------------------------
pub const EW_CUTSCENE_SCRIPT_REWIND_ACTORS: usize = 0;
pub const EW_HANDLE_INPUT: usize = 1;
pub const EW_DRAW_NAVPOINTS: usize = 2;
pub const EW_ON_DELETE: usize = 3;
pub const EW_FRAME: usize = 4;
pub const EW_ADD_NAVPOINT: usize = 5;
pub const EW_PICK_HOVER: usize = 6;
pub const EW_DRAW_MARKER: usize = 7;
pub const EW_UPDATE_BUTTONS: usize = 8;
pub const EW_PLACE_CREATURE: usize = 9;
pub const EW_NAVPOINT_IN_USE: usize = 10;
pub const EW_REPLACE_NAVPOINT_REFERENCES: usize = 11;
pub const EW_SELECT_PREV: usize = 12;
pub const EW_RAY_HIT_OBJECT: usize = 13;
pub const EW_ON_NEW: usize = 14;
pub const EW_SHOW_SELECTION_PANEL: usize = 15;
pub const EW_SELECT_NEXT: usize = 16;
pub const EW_FOCUS_SELECTION: usize = 17;
pub const EW_NAVPOINT_SET_NAME: usize = 18;
pub const EW_CMD_RENDER_S3D_NAVPOINTS: usize = 19;
pub const EW_SELECT_FIRST: usize = 20;
pub const EW_ADD_CAMERA_NAVPOINT: usize = 21;
pub const EW_ON_POS_ORI: usize = 22;
pub const EW_CLEAR_SELECTION: usize = 23;
pub const EW_ON_PREV_NEXT: usize = 24;
pub const EW_NO_WINDOW_OPEN: usize = 25;
pub const EW_ON_TIME_BACK: usize = 26;
pub const EW_NAME_INPUTBOX_CB: usize = 27;
pub const EW_ON_PAUSE: usize = 28;
pub const EW_SET_STATUS: usize = 29;
pub const EW_GR_DRAW_SPHERE: usize = 30;
pub const EW_GR_DRAW_ARROW_3D: usize = 31;
pub const EW_IX_RAY_BOUNDINGBOX: usize = 32;
pub const EW_IX_RAY_SPHERE: usize = 33;
pub const EW_IX_RAY_BOX_ORIENTED: usize = 34;
pub const EW_SOUND_EMITTER_GET_SOUND: usize = 35;
pub const EW_SOUND_EMITTER_GET_REPEAT_DELAY: usize = 36;
pub const EW_SET_LATCHED: usize = 37;
pub const EW_IS_LATCHED: usize = 38;
pub const EW_TOGGLE_LATCHED: usize = 39;
pub const EW_GET_TOP_MODAL_WINDOW: usize = 40;
pub const EW_IS_SHOWN: usize = 41;
pub const EW_FIND_GADGET_BY_ID: usize = 42;
pub const EW_FUNCS: usize = 43;
pub const EW_COUNT: usize = 43;

rs_counters!(rs_editor_world_counters, EditorWorldCounters, EW_COUNT);

/// The planted-fault switch ([Debug] RustEditorWorldFault, set by the glue at the first frame; 0 in a game):
/// 1 the level navpoints' markers are drawn in (0, 0xa0, 0xa1) instead of (0, 0xa0, 0xa0) (GlTrace / PixTrace);
/// 2 a new camera navpoint's number starts at 2 ("$camera002" for the first one: the saved script);
/// 3 Del removes nothing from the navpoint tables (the saved script keeps the navpoint).
#[no_mangle]
pub static mut rs_editor_world_fault: i32 = 0;

// ---- The layouts (x64, Observed with clang's offsetof on 2026-12-21; the glue asserts them) ---------------------
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mat {
    pub r: V3,
    pub u: V3,
    pub f: V3,
}
/// script_editor_pick (0x48 bytes on x64; the implicit copy assignment copies all of it).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pick {
    pub kind: i32,
    pub size: V3,
    pub pos: V3,
    pub orient: Mat,
    pub object: *mut u8,
}
const _: () = assert!(core::mem::size_of::<Pick>() == 0x48);
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IxRay {
    pub origin: V3,
    pub dir: V3,
}
/// gr_vertex (0x30 bytes): only sx, sy and flags are read here. The Rust starts every vertex at zero; the C++ under
/// RUST_EDITOR_WORLD / SETTLE_UNINIT writes 0 to `_unk1a` (+0x1a), the one byte of a never-written local the trace reads
/// (gr_rotate_vertex does not write it; the OpenGL line ignores it; GrTrace logs it): draw_marker, gr_draw_sphere,
/// gr_draw_arrow_3d (2026-12-21, the lead's request).
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct GrVertex(pub [u8; 0x30]);
pub const GV_SX: usize = 0x0c;
pub const GV_SY: usize = 0x10;
pub const GV_FLAGS: usize = 0x19;
/// lobj_ray (0x4c bytes; the C++ sets the first 0x28 and leaves the rest).
#[repr(C, align(8))]
pub struct LobjRay {
    pub start: V3,
    pub dir: V3,
    pub unk18: f32,
    pub flags: i32,
    pub require_flags: u32,
    pub exclude_flags: u32,
    pub rest: [u8; 0x24],
}
const _: () = assert!(core::mem::size_of::<LobjRay>() == 0x50 && core::mem::offset_of!(LobjRay, rest) == 0x28);
/// lobj_hit (0x2c bytes): num_hits +0, t +4, face +0x24.
#[repr(C, align(8))]
pub struct LobjHit {
    pub num_hits: i32,
    pub t: f32,
    pub rest: [u8; 0x1c],
    pub face: i32,
    pub tail: [u8; 4],
}
const _: () = assert!(core::mem::offset_of!(LobjHit, face) == 0x24);
#[repr(C)]
pub struct Plane {
    pub n: V3,
    pub d: f32,
}

// Character
pub const CH_TYPE: usize = 0x18;
pub const CH_POS: usize = 0x1c;
pub const CH_START_NAV: usize = 0x40;
pub const CH_ORIENT: usize = 0x48;
pub const CH_LIVE_NEXT: usize = 0x330;
pub const CH_LIVE_PREV: usize = 0x338;
pub const CH_FLAGS: usize = 0x340;
pub const CH_AI: usize = 0x348;
pub const CH_LAYER: usize = 0x6f0;
pub const CH_CUTSCENE_OBJECT: usize = 0x744;
pub const CH_INFO: usize = 0x788;
// char_info
pub const CI_NAME: usize = 0;
pub const CI_SPECIES: usize = 0x20;
pub const CI_TEAM: usize = 0xe0;
pub const CI_SIZE: usize = 0xe4;
pub const CI_SIZEOF: usize = 0x488;
// navpoint
pub const NP_NAME: usize = 0;
pub const NP_HEADING: usize = 0x10;
pub const NP_POS: usize = 0x14;
pub const NP_LAYER: usize = 0x20;
pub const NP_GROUND: usize = 0x24;
pub const NP_TYPE: usize = 0x28;
pub const NP_LEVEL_ITEM: usize = 0x2c;
pub const NP_SIZEOF: usize = 0x30;
// s3d_navpoint
pub const SN_ORIENT: usize = 0x8;
pub const SN_POS: usize = 0x2c;
pub const SN_SIZEOF: usize = 0x38;
// level_s3d
pub const S3D_NUM_NAVPOINTS: usize = 0x58;
pub const S3D_NAVPOINTS: usize = 0x60;
// lobj
pub const LO_NAME: usize = 0;
pub const LO_MESH: usize = 0x8;
pub const LO_FLAGS: usize = 0x10;
pub const LO_POS: usize = 0x28;
pub const LO_ORIENT: usize = 0x34;
pub const LO_BBOX_MIN: usize = 0x64;
pub const LO_BBOX_MAX: usize = 0x70;
pub const MESH_RADIUS: usize = 0x4c; // s3d_geometry::_unk30 (+0x30 in the 32-bit layout)
// lc_entry, level_ambient, snd_sound, sound_emitter
pub const LC_SIZEOF: usize = 0x110;
pub const LA_EMITTER: usize = 0;
pub const LA_POS: usize = 4;
pub const LA_SIZEOF: usize = 0x10;
pub const SS_MIN_RANGE: usize = 0x2c;
pub const SS_MAX_RANGE: usize = 0x30;
pub const SS_SIZEOF: usize = 0x40;
pub const SE_SOUND: usize = 0x10;
pub const SE_REPEAT_DELAY: usize = 0x5c;
pub const SE_SIZEOF: usize = 0x80;
pub const SOUND_MAX_EMITTERS: i32 = 128;
// script_object, script_action, level_trigger, cutscene_saved_item
pub const SO_ACTIONS: usize = 0x8;
pub const SO_NUM_ACTIONS: usize = 0x6d4;
pub const SO_CUR_ACTION: usize = 0x6d8;
pub const SO_HANDLE: usize = 0x6dc;
pub const SO_SIZEOF: usize = 0x708;
pub const SA_TYPE: usize = 0;
pub const SA_NAV: usize = 0x8;
pub const SA_SIZEOF: usize = 0x20;
pub const LT_NAME: usize = 0;
pub const LT_TYPE: usize = 0x50;
pub const LT_NAV: usize = 0x60;
pub const LT_SIZEOF: usize = 0x70;
pub const CS_C: usize = 0;
pub const CS_ITEM: usize = 8;
pub const CS_SLOT: usize = 0x10;
pub const CS_SIZEOF: usize = 0x18;
// the UI
pub const UE_HIDDEN: usize = 0x20;
pub const UE_ID: usize = 0x124;
pub const UG_WINDOW_NEXT: usize = 0x290;
pub const UB_FLAGS: usize = 0x2b0;
pub const UI_MAX_LENGTH: usize = 0x5c0;
pub const ULE_DATA: usize = 0x48;
pub const UW_FLAGS: usize = 0x268;
pub const UW_GADGETS: usize = 0x270;
pub const UW_NEXT: usize = 0x558;
pub const UI_BUTTON_LATCHED: i32 = 0x20;
pub const UI_WINDOW_MODAL: i32 = 0x20;
pub const UI_EVENT_PRESSED: i32 = 12;
// the camera, level_info
pub const CAM_TARGET: usize = 0x158;
pub const CAM_VIEW_POS: usize = 0x288;
pub const CAM_VIEW_ORIENT: usize = 0x294;
pub const LI_SESSION_TIME: usize = 0x60;

pub const SE_MODE_CREATURE: i32 = 0;
pub const SE_MODE_NAVPOINT: i32 = 1;
pub const SE_MODE_CAMERA: i32 = 2;
pub const SE_MODE_AMBIENT: i32 = 3;
pub const SE_MODE_DOOR: i32 = 4;
pub const SE_MODE_CLICK_OBJECT: i32 = 5;
pub const PICK_NONE: i32 = 0;
pub const PICK_CHARACTER: i32 = 1;
pub const PICK_NAVPOINT: i32 = 2;
pub const PICK_DOOR: i32 = 3;
pub const PICK_OBJECT: i32 = 4;
pub const NAV_LEVEL: i32 = 0;
pub const NAV_CUTSCENE: i32 = 1;
pub const NAV_CAMERA: i32 = 2;
pub const NAV_AMBIENT: i32 = 3;
pub const MAX_NAVPOINTS: i32 = 750;
pub const KEY_ESC: i32 = 1;
pub const KEY_ENTER: i32 = 28;
pub const KEY_LSHIFT: i32 = 42;
pub const KEY_RSHIFT: i32 = 54;
pub const KEY_LCONTROL: i32 = 29;
pub const KEY_RCONTROL: i32 = 157;
pub const ARG_NONE: u32 = 1;
pub const ARG_TRUE: u32 = 64;
pub const ARG_FALSE: u32 = 128;

// ---- Raw access ----------------------------------------------------------------------------------------------------
#[inline(always)]
unsafe fn f<T>(p: *mut u8, off: usize) -> *mut T {
    p.wrapping_add(off) as *mut T
}
#[inline(always)]
unsafe fn rd<T: Copy>(p: *mut u8, off: usize) -> T {
    core::ptr::read(f::<T>(p, off))
}
#[inline(always)]
unsafe fn wr<T>(p: *mut u8, off: usize, v: T) {
    core::ptr::write(f::<T>(p, off), v)
}
#[inline(always)]
unsafe fn v3(p: *mut u8, off: usize) -> *mut V3 {
    f::<V3>(p, off)
}
#[inline(always)]
unsafe fn mat(p: *mut u8, off: usize) -> *mut Mat {
    f::<Mat>(p, off)
}
#[inline(always)]
fn add(a: V3, b: V3) -> V3 {
    V3 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
}
#[inline(always)]
fn sub(a: V3, b: V3) -> V3 {
    V3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z }
}
#[inline(always)]
fn mul(a: V3, s: f32) -> V3 {
    V3 { x: a.x * s, y: a.y * s, z: a.z * s }
}
#[inline(always)]
fn neg(a: V3) -> V3 {
    V3 { x: -a.x, y: -a.y, z: -a.z }
}
/// vector3::dot inline: the sum in double, rounded once.
#[inline(always)]
fn dot(a: V3, b: V3) -> f32 {
    (a.x as f64 * b.x as f64 + a.y as f64 * b.y as f64 + a.z as f64 * b.z as f64) as f32
}
/// x86's truncating float-to-int conversion (cvttss2si / cvttsd2si: 0x80000000 out of range or NaN).
#[inline(always)]
fn cvtt(x: f64) -> i32 {
    crate::glue::cvtt(x)
}

// ---- The C++ names ---------------------------------------------------------------------------------------------------
extern "C" {
    // The editor's globals (game/unnamed_script_editor_0x4de0b0.cpp; no `static`, plain names).
    static mut script_editor_hover: Pick;
    static mut script_editor_sel: Pick;
    static mut script_editor_mouse_ray: IxRay;
    static mut script_editor_saved_pos: V3;
    static mut script_editor_saved_orient: Mat;
    static mut script_editor_camera_held: bool;
    static mut script_editor_pick_distance: f32;
    static mut script_editor_pick_filter: i32;
    static mut script_editor_mode: i32;
    static mut script_editor_char_sizes: [[f32; 3]; 4];
    static mut script_editor_char_size_radii: [f32; 4];
    static mut script_editor_ui_created: bool;
    static mut script_editor_cur_script: *mut u8;
    static mut script_editor_cur_action: *mut u8;
    static mut script_editor_lists_dirty: bool;
    static mut script_editor_new_selection: i32;
    static mut script_editor_status_text: [c_char; 256];
    static mut script_editor_status_timer: u8;
    static mut Render_s3d_navpoints: bool;
    // The gadgets (objects; only their addresses and a few fields are used here).
    static mut script_editor_window: u8;
    static mut script_editor_pos_button: u8;
    static mut script_editor_ori_button: u8;
    static mut script_editor_y_button: u8;
    static mut script_editor_new_button: u8;
    static mut script_editor_delete_button: u8;
    static mut script_editor_pause_button: u8;
    static mut script_editor_time_back_button: u8;
    static mut script_editor_name_inputbox: u8;
    static mut script_editor_prev_button: u8;
    static mut script_editor_next_button: u8;
    static mut script_editor_cutscene_button: u8;
    static mut script_editor_selection_panel: u8;
    static mut script_editor_action_listbox: u8;
    static mut script_editor_append_action_button: u8;
    static mut script_editor_insert_action_button: u8;
    static mut script_editor_delete_action_button: u8;
    static mut script_editor_action_up_button: u8;
    static mut script_editor_action_down_button: u8;
    static mut script_editor_change_button: u8;
    static mut script_editor_edit_button: u8;
    static mut script_editor_new_window: u8;
    static mut script_editor_new_ok_button: u8;
    static mut script_editor_new_listbox: u8;
    static mut script_editor_action_window: u8;
    static mut script_editor_action_ok_button: u8;
    static mut script_editor_action_type_listbox: u8;
    static mut script_editor_save_window: u8;
    static mut script_editor_load_window: u8;
    static mut script_editor_ambient_window: u8;
    static mut script_editor_params_window: u8;
    static mut script_editor_door_window: u8;
    static mut script_editor_door_lock_window: u8;
    static mut script_editor_creature_window: u8;
    static mut script_editor_level_item_window: u8;

    // The game's data.
    static mut game_flags: i32;
    static mut exp_mouse_raw_x: i32;
    static mut exp_mouse_raw_y: i32;
    static mut game_mouse_z: i32;
    static mut lc_entry_count: i32;
    static mut lc_entries: u8;
    static mut gr_line_mode: u32;
    static mut gr_line_3d_mode: u32;
    static mut gr_string_mode: u32;
    static mut gr_rect_mode: u32;
    static mut gr_eye_matrix: Mat;
    static mut cur_character: *mut u8;
    static mut game_camera: u8;
    static mut level_info: u8;
    static mut level_s3d: u8;
    static mut cutscene_time: f32;
    static mut string_buffer: [c_char; 0x200];
    static mut living_list: u8;
    static mut living_list_inactive: u8;
    static mut navpoint_count: i32;
    static mut navpoints: u8;
    static mut cutscene_navpoint_count: i32;
    static mut cutscene_navpoints: u8;
    static mut level_ambients: u8;
    static mut sounds: u8;
    static mut sound_emitters: u8;
    static mut char_infos: u8;
    static mut script_object_count: i32;
    static mut script_objects: u8;
    static mut level_trigger_count: i32;
    static mut level_triggers: u8;
    static mut cutscene_saved_equipment_count: i32;
    static mut cutscene_saved_equipment: u8;
    static mut cutscene_script_objects: u8;
    static mut ui_window_sentinel: u8;
    static mut ui_key: i32;
    static mut calling_a_command_function: i32;
    static mut doing_help_for_comand: i32;
    static mut checking_status_for_command: i32;
    static mut arg_type: u32;

    // The C runtime.
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strncpy(d: *mut c_char, s: *const c_char, n: usize) -> *mut c_char;
    fn strcmp(a: *const c_char, b: *const c_char) -> i32;
    fn strlen(s: *const c_char) -> usize;
    fn sinf(x: f32) -> f32;
    fn cosf(x: f32) -> f32;
    fn sqrtf(x: f32) -> f32;
    fn sqrt(x: f64) -> f64;
}
use crate::glue::cfmt::sprintf;

// The C++ functions (by mangled name; sret first, then `this`, for the two that return a struct).
extern "C" {
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN9ui_window11is_disabledEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ui_window_is_disabled")] fn ui_window_is_disabled(w: *mut u8) -> bool;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN9ui_window9get_flagsEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ui_window_get_flags")] fn ui_window_get_flags(w: *mut u8) -> i32;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN10ui_element8is_shownEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ui_widgets_el_is_shown")] fn ui_element_is_shown(e: *mut u8) -> bool;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN10ui_element10set_hiddenEb")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ui_widgets_el_set_hidden")] fn ui_element_set_hidden(e: *mut u8, hide: bool);
    #[link_name = "_ZN10ui_element11set_visibleEb"]
    fn ui_element_set_visible(e: *mut u8, show: bool);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN10ui_element11set_enabledEb")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ui_widgets_el_set_enabled")] fn ui_element_set_enabled(e: *mut u8, enabled: bool);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN9ui_gadget11is_disabledEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ui_gadget_is_disabled")] fn ui_gadget_is_disabled(g: *mut u8) -> bool;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN9ui_gadget9set_focusEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ui_gadget_set_focus")] fn ui_gadget_set_focus(g: *mut u8);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN9ui_gadget11clear_focusEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ui_gadget_clear_focus")] fn ui_gadget_clear_focus(g: *mut u8);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN11ui_inputbox8set_textEPKc")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ui_widgets_ib_set_text")] fn ui_inputbox_set_text(b: *mut u8, s: *const c_char) -> i32;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN11ui_inputbox8get_textEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ui_widgets_ib_get_text")] fn ui_inputbox_get_text(b: *mut u8) -> *const c_char;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN13RealtimeTimer10SetTimeoutEi")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_mem_time_rt_SetTimeout")] fn realtime_timer_set_timeout(t: *mut u8, ms: i32);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN13RealtimeTimer7elapsedEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_mem_time_rt_elapsed")] fn realtime_timer_elapsed(t: *mut u8) -> bool;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z22gr_screen_to_world_rayP6ix_rayff")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_gr3d_screen_to_world_ray")] fn gr_screen_to_world_ray(r: *mut IxRay, sx: f32, sy: f32);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z12gr_set_coloriiii")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_gr2d_set_color")] fn gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z9gr_stringiiPKciN2gr4ModeE")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_gr2d_string")] fn gr_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z7gr_rectiiiiN2gr4ModeEf")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_gr2d_rect")] fn gr_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z18gr_get_string_sizePiS_PKcii")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_gr2d_get_string_size")] fn gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z16gr_rotate_vertexP9gr_vertexPK7vector3")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_gr3d_rotate_vertex")] fn gr_rotate_vertex(out: *mut GrVertex, p: *const V3) -> u8;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z17gr_project_vertexP9gr_vertex")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_gr3d_project_vertex")] fn gr_project_vertex(v: *mut GrVertex) -> u8;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z10gr_line_3dP9gr_vertexS0_N2gr4ModeE")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_vfx_lines_line_3d")] fn gr_line_3d(a: *mut GrVertex, b: *mut GrVertex, mode: u32) -> bool;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z16gr_line_3d_worldPK7vector3S1_N2gr4ModeE")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_vfx_lines_line_3d_world")] fn gr_line_3d_world(a: *const V3, b: *const V3, mode: u32);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z15gr_project_sizePK9gr_vertexPKf")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_gr3d_project_size")] fn gr_project_size(v: *const GrVertex, size: *const f32) -> f32;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z9clamp_intPiii")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_input_os_clamp_int")] fn clamp_int(v: *mut i32, lo: i32, hi: i32);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN6matrix21set_from_unit_forwardERK7vector3")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_matrix_set_from_unit_forward")] fn matrix_set_from_unit_forward(m: *mut Mat, fwd: *const V3);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN6matrix15set_from_anglesEfff")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_matrix_set_from_angles")] fn matrix_set_from_angles(m: *mut Mat, p: f32, b: f32, h: f32);
    #[link_name = "_ZNK6matrixmlERKS_"]
    fn matrix_mul(ret: *mut Mat, this: *const Mat, m: *const Mat) -> *mut Mat;
    #[link_name = "_ZNK7vector37rotatedERK6matrix"]
    fn vector3_rotated(ret: *mut V3, this: *const V3, m: *const Mat) -> *mut V3;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN7vector36rotateERK6matrix")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_vq_v3_rotate")] fn vector3_rotate(this: *mut V3, m: *const Mat);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN7vector38unrotateERK6matrix")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_vq_v3_unrotate")] fn vector3_unrotate(this: *mut V3, m: *const Mat);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZNK7vector37is_zeroEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_vq_v3_is_zero")] fn vector3_is_zero(this: *const V3) -> i32;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z8distancePK7vector3S1_")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_vq_distance")] fn distance(a: *const V3, b: *const V3) -> f32;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z12ix_ray_planeP6ix_rayP5planeP7vector3")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_engine_misc_ix_ray_plane")] fn ix_ray_plane(r: *mut IxRay, pl: *mut Plane, out: *mut V3) -> bool;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN6camera10set_targetEP9Character")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_camera_set_target")] fn camera_set_target(cam: *mut u8, c: *mut u8);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN6camera9pop_stateEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_camera_pop_state")] fn camera_pop_state(cam: *mut u8);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN6camera10push_stateEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_camera_push_state")] fn camera_push_state(cam: *mut u8);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN6camera16set_follow_flagsEbb")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_camera_set_follow_flags")] fn camera_set_follow_flags(cam: *mut u8, a: bool, b: bool);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z7ui_drawPFvvE")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ui_widgets_ui_draw")] fn ui_draw(cb: *const c_void);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z13mouse_is_downi")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_input_os_mouse_is_down")] fn mouse_is_down(b: i32) -> bool;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z17mouse_was_pressedi")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_input_os_mouse_was_pressed")] fn mouse_was_pressed(b: i32) -> bool;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z15mouse_get_deltaPiS_S_")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_input_os_mouse_get_delta")] fn mouse_get_delta(dx: *mut i32, dy: *mut i32, dz: *mut i32);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z11key_is_downi")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_input_os_key_is_down")] fn key_is_down(k: i32) -> bool;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z10game_pauseii")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_level_load_game_pause")] fn game_pause(a: i32, b: i32);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z12game_unpausev")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_level_load_game_unpause")] fn game_unpause();
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z14game_is_pausedv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_level_load_game_is_paused")] fn game_is_paused() -> bool;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z25character_is_serpent_partP9Character")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_character_is_serpent_part")] fn character_is_serpent_part(c: *mut u8) -> bool;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN9Character11size_radiusEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_char_motion_size_radius")] fn character_size_radius(c: *mut u8) -> f32;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN9Character11size_heightEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_char_motion_size_height")] fn character_size_height(c: *mut u8) -> f32;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN9Character8get_nameEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_char_records_get_name")] fn character_get_name(c: *mut u8) -> *mut c_char;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN9Character8set_nameEPKc")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_char_records_set_name")] fn character_set_name(c: *mut u8, name: *const c_char);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN9Character8set_teamEi")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_char_records_set_team")] fn character_set_team(c: *mut u8, t: i32);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN9Character6deinitEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_char_records_deinit")] fn character_deinit(c: *mut u8);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN9Character9resurrectEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_char_harm_resurrect")] fn character_resurrect(c: *mut u8);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN3obj9is_livingEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_obj_is_living")] fn obj_is_living(o: *mut u8) -> bool;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN8ai_state5resetEv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ai_reset")] fn ai_state_reset(ai: *mut u8);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z15world_pick_lobjP7vector3S0_S0_Pi")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_world_pick_lobj")] fn world_pick_lobj(origin: *mut V3, dir: *mut V3, hit: *mut V3, face: *mut i32) -> i32;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z15lobj_from_indexi")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_goals_doors_lobj_from_index")] fn lobj_from_index(i: i32) -> *mut u8;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z16lobj_raycast_allP8lobj_rayP8lobj_hit")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_game_misc_lobj_raycast_all")] fn lobj_raycast_all(ray: *mut LobjRay, hit: *mut LobjHit);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN4lobj11get_layer_nEi")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_goals_doors_get_layer_n")] fn lobj_get_layer_n(l: *mut u8, n: i32) -> i32;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_ZN4lobj10pick_layerEPK7vector3i")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_goals_doors_pick_layer")] fn lobj_pick_layer(l: *mut u8, pos: *const V3, r: i32) -> i32;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z15trim_whitespacePcPKci")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_parse_strings_trim_whitespace")] fn trim_whitespace(d: *mut c_char, s: *const c_char, max: i32);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z13navpoint_findPKc")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ls_common_navpoint_find")] fn navpoint_find(name: *const c_char) -> *mut u8;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z21level_ambient_find_atPK7vector3")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ls_common_level_ambient_find_at")] fn level_ambient_find_at(pos: *const V3) -> i32;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z20level_ambient_removei")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ls_common_level_ambient_remove")] fn level_ambient_remove(i: i32);
    #[link_name = "_Z29sound_emitter_update_positioniPK7vector3S1_f"]
    fn sound_emitter_update_position(e: i32, pos: *const V3, vel: *const V3, f: f32);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z15lc_entry_existsP4lobj")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ls_common_lc_entry_exists")] fn lc_entry_exists(l: *mut u8) -> bool;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z12lc_entry_addP4lobj")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ls_common_lc_entry_add")] fn lc_entry_add(l: *mut u8);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z15species_is_bossi")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_species_is_boss")] fn species_is_boss(s: i32) -> bool;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z20living_entity_createiiPK7vector3PK6matrixbiiib")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_living_entity_create")] fn living_entity_create(t: i32, ci: i32, pos: *const V3, orient: *const Mat, a: bool, layer: i32, level: i32, unused: i32, placed: bool) -> *mut u8;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z21pf_point_is_navigablePK7vector3ii")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_pf_point_is_navigable")] fn pf_point_is_navigable(pos: *const V3, size: i32, layer: i32) -> bool;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z18script_object_findPKc")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ls_common_script_object_find")] fn script_object_find(name: *const c_char) -> i32;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z18living_from_handlei")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_living_from_handle")] fn living_from_handle(h: i32) -> *mut u8;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z20level_script_restartv")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_ls_common_level_script_restart")] fn level_script_restart();
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z20character_equip_itemPP9item_infoS1_P9CharacteriS0_")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_character_equip_item")] fn character_equip_item(o1: *mut *mut u8, o2: *mut *mut u8, c: *mut u8, slot: i32, item: *mut u8);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z22character_unequip_slotP9Characterib")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_character_unequip_slot")] fn character_unequip_slot(c: *mut u8, slot: i32, update: bool) -> *mut u8;
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z9item_freeP9item_info")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_item_free")] fn item_free(i: *mut u8);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z15process_commandi")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_console_saves_process_command")] fn process_command(t: i32);
    #[cfg_attr(not(feature = "retired_editor_world"), link_name = "_Z16print_to_consolePKci")]
    #[cfg_attr(feature = "retired_editor_world", link_name = "rs_engine_misc_print_to_console")] fn print_to_console(text: *const c_char, flags: i32);
}

// ---- Small helpers -----------------------------------------------------------------------------------------------
#[inline(always)]
unsafe fn g(p: *mut u8) -> *mut u8 {
    p
}
macro_rules! obj {
    ($s:ident) => {
        addr_of_mut!($s) as *mut u8
    };
}
#[inline(always)]
unsafe fn is_latched(b: *mut u8) -> bool {
    es::ui_button_is_latched(b as *mut c_void)
}
#[inline(always)]
unsafe fn set_latched(b: *mut u8, v: bool) {
    es::ui_button_set_latched(b as *mut c_void, v)
}
#[inline(always)]
unsafe fn toggle_latched(b: *mut u8) {
    es::ui_button_toggle_latched(b as *mut c_void)
}
#[inline(always)]
unsafe fn set_status(s: *const c_char) {
    es::script_editor_set_status(s as *mut c_char)
}
#[inline(always)]
unsafe fn ray_hit(pos: *mut V3, orient: *mut Mat, size: *mut V3, r: f32) -> bool {
    es::script_editor_ray_hit_object(pos as *mut c_void, orient as *mut c_void, size as *mut c_void, r)
}
#[inline(always)]
unsafe fn draw_marker(pos: *mut V3, h: f32, o: *mut Mat, size: f32, mode: u32) {
    es::script_editor_draw_marker(pos as *mut c_void, h, o as *mut c_void, size, mode)
}
#[inline(always)]
unsafe fn arrow(pos: *mut V3, o: *mut Mat, size: *mut V3, mode: u32) {
    es::gr_draw_arrow_3d(pos as *mut c_void, o as *mut c_void, size as *mut c_void, mode);
}
#[inline(always)]
unsafe fn info(c: *mut u8) -> *mut u8 {
    rd::<*mut u8>(c, CH_INFO)
}
#[inline(always)]
unsafe fn species(c: *mut u8) -> i32 {
    rd::<i32>(info(c), CI_SPECIES)
}
#[inline(always)]
unsafe fn live_next(c: *mut u8) -> *mut u8 {
    rd::<*mut u8>(c, CH_LIVE_NEXT)
}
#[inline(always)]
unsafe fn live_prev(c: *mut u8) -> *mut u8 {
    rd::<*mut u8>(c, CH_LIVE_PREV)
}
/// `c->info->species == 0x59 && character_is_serpent_part(c)`
#[inline(always)]
unsafe fn serpent_skip(c: *mut u8) -> bool {
    species(c) == 0x59 && character_is_serpent_part(c)
}
#[inline(always)]
unsafe fn nav_at(base: *mut u8, i: i32) -> *mut u8 {
    base.wrapping_offset(i as isize * NP_SIZEOF as isize)
}
/// `np - base` of two navpoint pointers (the C++'s exact division by the record size).
#[inline(always)]
unsafe fn nav_index(np: *mut u8, base: *mut u8) -> i32 {
    ((np as isize).wrapping_sub(base as isize) / NP_SIZEOF as isize) as i32
}
#[inline(always)]
unsafe fn cam() -> *mut u8 {
    obj!(game_camera)
}
/// `vector3(x, y, z)` from three floats.
#[inline(always)]
fn vv(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}
/// The level navpoint's marker colour (fault 1 changes it).
#[inline(always)]
unsafe fn level_marker_blue() -> i32 {
    if rs_editor_world_fault == 1 {
        0xa1
    } else {
        0xa0
    }
}

// ---- cutscene_script_rewind_actors (game/unnamed_cutscene_script_0x4ed050.cpp, 0x4ed550) -------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_cutscene_script_rewind_actors() {
    count(EW_CUTSCENE_SCRIPT_REWIND_ACTORS);
    cutscene_time = 0.0;
    let eq = obj!(cutscene_saved_equipment);
    let mut i = 0;
    while i < cutscene_saved_equipment_count {
        let s = eq.wrapping_offset(i as isize * CS_SIZEOF as isize);
        let item = rd::<*mut u8>(s, CS_ITEM);
        if !item.is_null() {
            let mut old1: *mut u8 = null_mut();
            let mut old2: *mut u8 = null_mut();
            character_equip_item(&mut old1, &mut old2, rd::<*mut u8>(s, CS_C), rd::<i32>(s, CS_SLOT), item);
            if !old1.is_null() {
                item_free(old1);
            }
            if !old2.is_null() {
                item_free(old2);
            }
        } else {
            let old1 = character_unequip_slot(rd::<*mut u8>(s, CS_C), rd::<i32>(s, CS_SLOT), true);
            if !old1.is_null() {
                item_free(old1);
            }
        }
        i += 1;
    }
    cutscene_saved_equipment_count = 0;
    let head = obj!(living_list);
    let mut c = live_next(head);
    while c != head {
        let np = rd::<*mut u8>(c, CH_START_NAV);
        if !np.is_null() && rd::<i32>(np, NP_TYPE) == NAV_CUTSCENE {
            *v3(c, CH_POS) = *v3(np, NP_POS);
            matrix_set_from_angles(mat(c, CH_ORIENT), 0.0, 0.0, rd::<f32>(np, NP_HEADING));
            wr::<i32>(c, CH_LAYER, rd::<i32>(np, NP_LAYER));
            ai_state_reset(c.wrapping_add(CH_AI));
            wr::<u32>(c, CH_FLAGS, rd::<u32>(c, CH_FLAGS) & !0x1000);
        }
        let co = rd::<i32>(c, CH_CUTSCENE_OBJECT);
        if co >= 0 {
            wr::<i32>(obj!(cutscene_script_objects).wrapping_offset(co as isize * SO_SIZEOF as isize), SO_CUR_ACTION, -1);
        }
        c = live_next(c);
    }
}

// ---- script_editor_no_window_open (0x4e01a0) ---------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_no_window_open() -> bool {
    count(EW_NO_WINDOW_OPEN);
    ui_window_is_disabled(obj!(script_editor_action_window))
        && ui_window_is_disabled(obj!(script_editor_save_window))
        && ui_window_is_disabled(obj!(script_editor_load_window))
        && ui_window_is_disabled(obj!(script_editor_params_window))
        && ui_window_is_disabled(obj!(script_editor_new_window))
}

// ---- script_editor_frame (0x4e01f0) ---------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_frame() {
    count(EW_FRAME);
    let mut size: V3;
    let mut p: V3;
    if game_flags & 0x80 == 0 {
        es::script_editor_close();
        return;
    }
    if !script_editor_ui_created {
        es::script_editor_create_ui();
    }
    // fixed build: widescreen (the ray from the raw cursor).
    gr_screen_to_world_ray(addr_of_mut!(script_editor_mouse_ray), exp_mouse_raw_x as f32, exp_mouse_raw_y as f32);
    es::script_editor_pick_hover();
    es::script_editor_update_buttons();
    es::script_editor_handle_input();

    if script_editor_mode == SE_MODE_CLICK_OBJECT {
        let mut i = 0;
        while i < lc_entry_count {
            gr_set_color(0xff, 0, 0, 0xa0);
            let l = rd::<*mut u8>(obj!(lc_entries), i as usize * LC_SIZEOF);
            if !l.is_null() {
                size = sub(*v3(l, LO_BBOX_MAX), *v3(l, LO_BBOX_MIN));
                arrow(v3(l, LO_POS), mat(l, LO_ORIENT), &mut size, gr_line_mode);
            }
            i += 1;
        }
    }

    let h = addr_of_mut!(script_editor_hover);
    let s = addr_of_mut!(script_editor_sel);
    if (*h).kind != PICK_NONE {
        p = add((*h).pos, mul((*h).orient.u, (*h).size.y * 0.5));
        if (*s).kind == PICK_OBJECT {
            let l = (*h).object;
            gr_set_color(0xff, 0xff, 0xff, 0x80);
            size = sub(*v3(l, LO_BBOX_MAX), *v3(l, LO_BBOX_MIN));
            arrow(v3(l, LO_POS), mat(l, LO_ORIENT), &mut size, gr_line_mode);
            gr_set_color(0xff, 0xff, 0xff, 0x20);
            arrow(v3(l, LO_POS), mat(l, LO_ORIENT), &mut size, gr_line_3d_mode);
        } else {
            gr_set_color(0xff, 0xff, 0xff, 0x80);
            arrow(&mut p, addr_of_mut!((*h).orient), addr_of_mut!((*h).size), gr_line_3d_mode);
            gr_set_color(0xff, 0xff, 0xff, 0x20);
            arrow(&mut p, addr_of_mut!((*h).orient), addr_of_mut!((*h).size), gr_line_mode);
        }
    }

    if (*s).kind != PICK_NONE {
        p = add((*s).pos, mul((*s).orient.u, (*s).size.y * 0.5));
        if (*s).kind == PICK_OBJECT {
            let l = (*s).object;
            gr_set_color(0xff, 0xff, 0, 0xa0);
            size = sub(*v3(l, LO_BBOX_MAX), *v3(l, LO_BBOX_MIN));
            arrow(v3(l, LO_POS), mat(l, LO_ORIENT), &mut size, gr_line_mode);
            gr_set_color(0xff, 0xff, 0, 0x30);
            arrow(v3(l, LO_POS), mat(l, LO_ORIENT), &mut size, gr_line_3d_mode);
        } else {
            gr_set_color(0xff, 0xff, 0, 0xa0);
            arrow(&mut p, addr_of_mut!((*s).orient), addr_of_mut!((*s).size), gr_line_3d_mode);
            gr_set_color(0xff, 0xff, 0, 0x30);
            arrow(&mut p, addr_of_mut!((*s).orient), addr_of_mut!((*s).size), gr_line_mode);
        }
    }

    if (*s).kind == PICK_CHARACTER {
        camera_set_target(cam(), (*s).object);
    } else if (*s).kind == PICK_NONE {
        camera_set_target(cam(), cur_character);
    }

    es::script_editor_draw_navpoints();
    ui_draw(core::ptr::null());
    gr_set_color(0, 0xa0, 0x78, 0xff);
    let sb = addr_of_mut!(string_buffer) as *mut c_char;
    if is_latched(obj!(script_editor_cutscene_button)) {
        sprintf!(sb, c"Cutscene time: %.1f".as_ptr(), cutscene_time as f64);
        gr_string(2, 0x195, sb, -1, gr_string_mode);
    } else {
        sprintf!(sb, c"Level time: %.1f".as_ptr(), rd::<f32>(obj!(level_info), LI_SESSION_TIME) as f64);
        gr_string(2, 0x195, sb, -1, gr_string_mode);
    }
    if !realtime_timer_elapsed(obj!(script_editor_status_timer)) {
        gr_set_color(0xa0, 0xf0, 0xa0, 0xff);
        gr_string(2, 2, addr_of!(script_editor_status_text) as *const c_char, -1, gr_string_mode);
    }
}

// ---- script_editor_clear_selection (0x4e2910) -------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_clear_selection() {
    count(EW_CLEAR_SELECTION);
    es::navpoint_set_name();
    script_editor_sel.kind = PICK_NONE;
    script_editor_cur_script = null_mut();
    ui_inputbox_set_text(obj!(script_editor_name_inputbox), core::ptr::null());
    ui_element_set_hidden(obj!(script_editor_name_inputbox), true);
    es::ui_listbox_clear(obj!(script_editor_action_listbox) as *mut c_void);
    ui_element_set_hidden(obj!(script_editor_action_listbox), true);
    ui_element_set_hidden(obj!(script_editor_append_action_button), true);
    ui_element_set_hidden(obj!(script_editor_insert_action_button), true);
    ui_element_set_hidden(obj!(script_editor_delete_action_button), true);
    script_editor_cur_action = null_mut();
}

// ---- navpoint_set_name (0x4e2990) ------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_navpoint_set_name() {
    count(EW_NAVPOINT_SET_NAME);
    let mut name = [0 as c_char; 256];
    let s = addr_of_mut!(script_editor_sel);
    match (*s).kind {
        PICK_CHARACTER => {
            trim_whitespace(name.as_mut_ptr(), ui_inputbox_get_text(obj!(script_editor_name_inputbox)), -1);
            character_set_name((*s).object, name.as_ptr());
        }
        PICK_NAVPOINT => {
            trim_whitespace(name.as_mut_ptr(), ui_inputbox_get_text(obj!(script_editor_name_inputbox)), -1);
            let np = (*s).object;
            if strcmp(np as *const c_char, name.as_ptr()) != 0 {
                if !navpoint_find(name.as_ptr()).is_null() {
                    set_status(c"Unable to assign name to navpoint -- duplicate navpoint name found.".as_ptr());
                    return;
                }
                strcpy((*s).object as *mut c_char, name.as_ptr());
            }
        }
        _ => {}
    }
}

// ---- script_editor_set_status (0x4e2a90) -------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_set_status(text: *const c_char) {
    count(EW_SET_STATUS);
    strcpy(addr_of_mut!(script_editor_status_text) as *mut c_char, text);
    realtime_timer_set_timeout(obj!(script_editor_status_timer), 2000);
}

// ---- script_editor_pick_hover (0x4e2bb0) --------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_pick_hover() {
    count(EW_PICK_HOVER);
    let mut size = vv(0.0, 0.0, 0.0);
    let mut hit = vv(0.0, 0.0, 0.0);
    let mut orient = Mat { r: size, u: size, f: size };
    if mouse_is_down(0) {
        return;
    }
    script_editor_pick_distance = 9.9e10;
    let h = addr_of_mut!(script_editor_hover);
    (*h).kind = PICK_NONE;
    match script_editor_pick_filter {
        1 => {
            let head = obj!(living_list);
            let mut c = live_next(head);
            while c != head {
                if serpent_skip(c) {
                    c = live_next(c);
                    continue;
                }
                let radius: f32;
                if rd::<i32>(c, CH_TYPE) == 9 {
                    let d = character_size_radius(c) * 2.0;
                    size.z = d;
                    size.x = d;
                    size.y = character_size_height(c);
                    let (x, y, z) = (size.x as f64, size.y as f64, size.z as f64);
                    radius = sqrt(y * y + x * x + z * z) as f32;
                } else {
                    let k = rd::<i32>(info(c), CI_SIZE) as isize;
                    size = *(addr_of_mut!(script_editor_char_sizes) as *mut V3).wrapping_offset(k);
                    radius = *(addr_of_mut!(script_editor_char_size_radii) as *mut f32).wrapping_offset(k);
                }
                if ray_hit(v3(c, CH_POS), mat(c, CH_ORIENT), &mut size, radius) {
                    (*h).kind = PICK_CHARACTER;
                    (*h).object = c;
                }
                c = live_next(c);
            }
        }
        2 => {
            size = vv(0.8, 0.4, 0.8);
            let mut i = 0;
            while i < navpoint_count {
                let np = nav_at(obj!(navpoints), i);
                matrix_set_from_angles(&mut orient, 0.0, 0.0, rd::<f32>(np, NP_HEADING));
                if ray_hit(v3(np, NP_POS), &mut orient, &mut size, 0.693) {
                    (*h).object = np;
                    (*h).kind = PICK_NAVPOINT;
                    return;
                }
                i += 1;
            }
            if (*h).kind == PICK_NAVPOINT {
                return;
            }
            let mut i = 0;
            while i < cutscene_navpoint_count {
                let np = nav_at(obj!(cutscene_navpoints), i);
                matrix_set_from_angles(&mut orient, 0.0, 0.0, rd::<f32>(np, NP_HEADING));
                if ray_hit(v3(np, NP_POS), &mut orient, &mut size, 0.693) {
                    (*h).object = np;
                    (*h).kind = PICK_NAVPOINT;
                    return;
                }
                i += 1;
            }
        }
        3 | 4 => {
            let mut face: i32 = 0;
            let index = world_pick_lobj(
                v3(cam(), CAM_VIEW_POS),
                addr_of_mut!(script_editor_mouse_ray.dir),
                &mut hit,
                &mut face,
            );
            if index < 0 {
                return;
            }
            let l = lobj_from_index(index);
            if script_editor_pick_filter == 3 && rd::<u32>(l, LO_FLAGS) & 0x100 == 0 {
                return;
            }
            size = sub(*v3(l, LO_BBOX_MAX), *v3(l, LO_BBOX_MIN));
            let r = rd::<f32>(rd::<*mut u8>(l, LO_MESH), MESH_RADIUS);
            if ray_hit(v3(l, LO_POS), mat(l, LO_ORIENT), &mut size, r) {
                if script_editor_pick_filter == 3 {
                    (*h).object = l;
                    (*h).kind = PICK_DOOR;
                } else {
                    (*h).kind = PICK_OBJECT;
                    (*h).object = l;
                }
            }
        }
        _ => {}
    }
}

// ---- script_editor_ray_hit_object (0x4e2f30) ---------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_ray_hit_object(pos: *mut V3, orient: *mut Mat, size: *mut V3, radius: f32) -> bool {
    count(EW_RAY_HIT_OBJECT);
    let mut radius = radius;
    let mut hit = vv(0.0, 0.0, 0.0);
    let ray = addr_of_mut!(script_editor_mouse_ray);
    let r0 = radius;
    if !es::ix_ray_sphere(
        &mut hit as *mut V3 as *mut c_void,
        &mut radius as *mut f32 as *mut c_void,
        ray as *mut c_void,
        1000.0,
        pos as *mut c_void,
        r0,
    ) {
        return false;
    }
    let mut centre = add(*pos, mul((*orient).u, (*size).y * 0.5));
    if !es::ix_ray_box_oriented(
        ray as *mut c_void,
        &mut centre as *mut V3 as *mut c_void,
        orient as *mut c_void,
        size as *mut c_void,
        &mut hit as *mut V3 as *mut c_void,
    ) {
        return false;
    }
    radius = distance(pos, &hit);
    if radius < script_editor_pick_distance {
        script_editor_pick_distance = radius;
        let h = addr_of_mut!(script_editor_hover);
        (*h).pos = *pos;
        (*h).orient = *orient;
        (*h).size = *size;
        return true;
    }
    false
}

/// The navpoint name label of draw_navpoints (a dark box and the name at the projected point).
unsafe fn navpoint_label(np: *mut u8) {
    let mut v = GrVertex([0; 0x30]);
    let mut w: i32 = 0;
    let mut hh: i32 = 0;
    gr_rotate_vertex(&mut v, v3(np, NP_POS));
    gr_project_vertex(&mut v);
    if v.0[GV_FLAGS] & 1 != 0 {
        let sx = f32::from_ne_bytes([v.0[GV_SX], v.0[GV_SX + 1], v.0[GV_SX + 2], v.0[GV_SX + 3]]);
        let sy = f32::from_ne_bytes([v.0[GV_SY], v.0[GV_SY + 1], v.0[GV_SY + 2], v.0[GV_SY + 3]]);
        gr_get_string_size(&mut w, &mut hh, np as *const c_char, -1, -1);
        gr_set_color(0, 0, 0, 0x8c);
        gr_rect(cvtt(sx as f64), cvtt(sy as f64), w.wrapping_add(2), hh.wrapping_add(2), gr_rect_mode, 1.0);
        gr_set_color(0xa0, 0xa0, 0xff, 0xff);
        gr_string(cvtt(sx as f64 + 1.0), cvtt(sy as f64 + 1.0), np as *const c_char, -1, gr_string_mode);
    }
}

/// The two markers of a navpoint, in (r, g, b): the 3D line pass at 0xff, then the 2D pass at 0x80.
unsafe fn marker_pair(np: *mut u8, orient: *mut Mat, r: i32, gg: i32, b: i32) {
    gr_set_color(r, gg, b, 0xff);
    draw_marker(v3(np, NP_POS), rd::<f32>(np, NP_GROUND), orient, 0.3, gr_line_3d_mode);
    gr_set_color(r, gg, b, 0x80);
    draw_marker(v3(np, NP_POS), rd::<f32>(np, NP_GROUND), orient, 0.3, gr_line_mode);
}

/// draw_navpoints' label test: navpoint mode and Shift held, or Ctrl held over the selected navpoint.
unsafe fn label_wanted(np: *mut u8) -> bool {
    script_editor_mode == SE_MODE_NAVPOINT
        && (key_is_down(KEY_LSHIFT)
            || key_is_down(KEY_RSHIFT)
            || ((key_is_down(KEY_LCONTROL) || key_is_down(KEY_RCONTROL)) && script_editor_sel.object == np))
}

// ---- script_editor_draw_navpoints (0x4e30d0) -------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_draw_navpoints() {
    count(EW_DRAW_NAVPOINTS);
    let z = vv(0.0, 0.0, 0.0);
    let mut orient = Mat { r: z, u: z, f: z };
    let s = addr_of_mut!(script_editor_sel);
    let mut i = 0;
    while i < navpoint_count {
        let np = nav_at(obj!(navpoints), i);
        matrix_set_from_angles(&mut orient, 0.0, 0.0, rd::<f32>(np, NP_HEADING));
        match rd::<i32>(np, NP_TYPE) {
            NAV_AMBIENT => marker_pair(np, &mut orient, 0xff, 0xff, 0),
            NAV_CAMERA => marker_pair(np, &mut orient, 0xa0, 0xa0, 0xff),
            NAV_LEVEL => {
                if (*s).kind == PICK_CHARACTER && rd::<*mut u8>((*s).object, CH_START_NAV) == np {
                    marker_pair(np, &mut orient, 0xff, 0, 0x40);
                } else {
                    marker_pair(np, &mut orient, 0, 0xa0, level_marker_blue());
                }
            }
            _ => {
                i += 1;
                continue;
            }
        }
        if (*s).kind == PICK_NAVPOINT && (*s).object == np && rd::<i32>(np, NP_TYPE) == NAV_AMBIENT {
            let a = level_ambient_find_at(v3(np, NP_POS));
            if a >= 0 {
                let la = obj!(level_ambients).wrapping_offset(a as isize * LA_SIZEOF as isize);
                let snd = es::sound_emitter_get_sound(rd::<i32>(la, LA_EMITTER));
                let sp = obj!(sounds).wrapping_offset(snd as isize * SS_SIZEOF as isize);
                gr_set_color(0x80, 0x80, 0, 0xff);
                es::gr_draw_sphere(v3(np, NP_POS) as *mut c_void, rd::<f32>(sp, SS_MAX_RANGE), gr_line_mode);
                gr_set_color(0xff, 0xff, 0, 0xff);
                es::gr_draw_sphere(v3(np, NP_POS) as *mut c_void, rd::<f32>(sp, SS_MIN_RANGE), gr_line_mode);
            }
        }
        if label_wanted(np) {
            navpoint_label(np);
        }
        i += 1;
    }

    let mut i = 0;
    while i < cutscene_navpoint_count {
        let np = nav_at(obj!(cutscene_navpoints), i);
        matrix_set_from_angles(&mut orient, 0.0, 0.0, rd::<f32>(np, NP_HEADING));
        if (*s).kind == PICK_CHARACTER && rd::<*mut u8>((*s).object, CH_START_NAV) == np {
            marker_pair(np, &mut orient, 0xff, 0, 0x40);
        } else {
            marker_pair(np, &mut orient, 0x28, 0xa0, 0x28);
        }
        if label_wanted(np) {
            navpoint_label(np);
        }
        i += 1;
    }

    if Render_s3d_navpoints {
        let n = rd::<i32>(obj!(level_s3d), S3D_NUM_NAVPOINTS);
        let base = rd::<*mut u8>(obj!(level_s3d), S3D_NAVPOINTS);
        let mut i = 0;
        while i < n {
            let sn = base.wrapping_offset(i as isize * SN_SIZEOF as isize);
            gr_set_color(0x40, 0, 0, 0xff);
            draw_marker(v3(sn, SN_POS), 0.0, mat(sn, SN_ORIENT), 0.3, gr_line_3d_mode);
            gr_set_color(0x40, 0, 0, 0x80);
            draw_marker(v3(sn, SN_POS), 0.0, mat(sn, SN_ORIENT), 0.3, gr_line_mode);
            i += 1;
        }
    }
}

// ---- script_editor_draw_marker (0x4e3700) -----------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_draw_marker(pos: *mut V3, height: f32, orient: *mut Mat, size: f32, mode: u32) {
    count(EW_DRAW_MARKER);
    let o = *orient;
    let mut p = [
        o.f,
        neg(o.f),
        add(neg(o.f), o.r),
        sub(neg(o.f), o.r),
        add(neg(o.f), o.u),
    ];
    let mut v = [GrVertex([0; 0x30]); 5];
    for i in 0..5 {
        p[i] = add(*pos, mul(p[i], size));
        gr_rotate_vertex(&mut v[i], &p[i]);
    }
    let vp = v.as_mut_ptr();
    gr_line_3d(vp, vp.add(1), mode);
    gr_line_3d(vp, vp.add(2), mode);
    gr_line_3d(vp.add(2), vp.add(3), mode);
    gr_line_3d(vp.add(3), vp, mode);
    gr_line_3d(vp, vp.add(4), mode);
    gr_line_3d(vp.add(4), vp.add(1), mode);
    if height != 0.0 {
        p[0] = *pos;
        p[0].y -= height;
        gr_line_3d_world(pos, &p[0], mode);
    }
}

// ---- script_editor_handle_input (0x4e3a20) --------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_handle_input() {
    count(EW_HANDLE_INPUT);
    let mut index: i32 = 0;
    let mut name = [0 as c_char; 0x104];
    let mut args = [0 as c_char; 0x104];
    let h = addr_of_mut!(script_editor_hover);
    let s = addr_of_mut!(script_editor_sel);

    let cutscene = is_latched(obj!(script_editor_cutscene_button));
    if !es::ui_get_top_modal_window().is_null() {
        return;
    }
    if !mouse_is_down(0) && script_editor_camera_held {
        camera_pop_state(cam());
        script_editor_camera_held = false;
    }

    if mouse_was_pressed(0) {
        es::navpoint_set_name();
        if is_latched(obj!(script_editor_new_button)) {
            match script_editor_mode {
                SE_MODE_CREATURE => {
                    if (*h).kind == PICK_NAVPOINT {
                        es::script_editor_place_creature();
                        return;
                    }
                    if is_latched(obj!(script_editor_cutscene_button)) {
                        es::script_editor_add_navpoint(NAV_CUTSCENE);
                    } else {
                        es::script_editor_add_navpoint(NAV_LEVEL);
                    }
                    es::script_editor_place_creature();
                    return;
                }
                SE_MODE_NAVPOINT => {
                    if (*h).kind != PICK_NONE {
                        return;
                    }
                    es::script_editor_add_navpoint(if cutscene { NAV_CUTSCENE } else { NAV_LEVEL });
                    return;
                }
                SE_MODE_AMBIENT => {
                    if (*h).kind != PICK_NONE {
                        return;
                    }
                    es::script_editor_add_navpoint(NAV_AMBIENT);
                    return;
                }
                _ => return,
            }
        }
        if is_latched(obj!(script_editor_change_button)) {
            let cur_script = script_editor_cur_script;
            if (*h).kind == PICK_NAVPOINT {
                let np = (*h).object;
                index = rd::<i32>(script_editor_cur_action, ULE_DATA);
                if !cutscene && rd::<i32>(np, NP_TYPE) == NAV_CUTSCENE {
                    set_status(c"Cannot use a cutscene navpoint in a level script.".as_ptr());
                    return;
                }
                let a = action_at(script_editor_cur_script, index);
                match rd::<i32>(a, SA_TYPE) {
                    0x00 | 0x01 | 0x02 | 0x03 | 0x04 | 0x05 | 0x12 | 0x14 | 0x18 => {
                        let t = rd::<i32>(np, NP_TYPE);
                        if t != NAV_LEVEL && t != NAV_CUTSCENE {
                            set_status(c"Invalid navpoint for script action.".as_ptr());
                            return;
                        }
                    }
                    _ => {}
                }
                wr::<*mut u8>(a, SA_NAV, np);
            } else if (*h).kind == PICK_CHARACTER {
                index = rd::<i32>(script_editor_cur_action, ULE_DATA);
                let a = action_at(cur_script, index);
                let t = rd::<i32>(a, SA_TYPE);
                if t == 0x15 || t == 0x19 {
                    let a = action_at(script_editor_cur_script, index);
                    es::script_editor_store_string(a as *mut c_void, character_get_name((*h).object));
                }
            } else {
                set_latched(obj!(script_editor_change_button), false);
                return;
            }
            if index != -1 {
                es::script_action_format(
                    name.as_mut_ptr(),
                    args.as_mut_ptr(),
                    action_at(script_editor_cur_script, index) as *mut c_void,
                    (*s).object as *mut c_void,
                );
                let sb = addr_of_mut!(string_buffer) as *mut c_char;
                sprintf!(sb, c"%s %s".as_ptr(), name.as_ptr(), args.as_ptr());
                listbox_entry_set_text(script_editor_cur_action, sb);
            }
            set_latched(obj!(script_editor_change_button), false);
            return;
        }
        if !key_is_down(KEY_LSHIFT) && !key_is_down(KEY_RSHIFT) {
            *s = *h;
            if (*s).kind == PICK_NONE {
                es::script_editor_clear_selection();
            } else {
                es::script_editor_show_selection_panel();
            }
        }
        if !script_editor_camera_held {
            camera_push_state(cam());
            camera_set_follow_flags(cam(), false, false);
            script_editor_camera_held = true;
        }
        if (*s).kind != PICK_NONE {
            script_editor_saved_pos = (*s).pos;
            script_editor_saved_orient = (*s).orient;
        }
    }

    if mouse_was_pressed(1) {
        match (*h).kind {
            PICK_CHARACTER => {
                *s = *h;
                es::script_editor_show_selection_panel();
                game_pause(0, 0);
                es::script_editor_show_creature_info((*h).object as *mut c_void);
                ui_element_set_enabled(obj!(script_editor_creature_window), true);
            }
            PICK_NAVPOINT => {
                let np = (*h).object;
                let t = rd::<i32>(np, NP_TYPE);
                if t == NAV_LEVEL {
                    *s = *h;
                    es::script_editor_show_selection_panel();
                    game_pause(0, 0);
                    es::script_editor_show_level_item((*h).object as *mut c_void);
                    ui_element_set_enabled(obj!(script_editor_level_item_window), true);
                } else if t == NAV_AMBIENT {
                    *s = *h;
                    es::script_editor_show_selection_panel();
                    game_pause(0, 0);
                    es::script_editor_list_ambient_sounds((*h).object as *mut c_void);
                    ui_element_set_enabled(obj!(script_editor_ambient_window), true);
                }
            }
            PICK_DOOR => {
                *s = *h;
                es::script_editor_show_selection_panel();
                game_pause(0, 0);
                es::script_editor_list_door_sounds((*h).object as *mut c_void);
                ui_element_set_enabled(obj!(script_editor_door_window), true);
            }
            PICK_OBJECT => {
                *s = *h;
                if !lc_entry_exists((*h).object) {
                    lc_entry_add((*h).object);
                }
                es::script_editor_show_selection_panel();
                game_pause(0, 0);
                es::script_editor_show_door_lock((*h).object as *mut c_void);
                ui_element_set_enabled(obj!(script_editor_door_lock_window), true);
            }
            _ => {}
        }
    }

    if !script_editor_camera_held {
        return;
    }
    if mouse_was_pressed(1) {
        if (*s).kind != PICK_NONE {
            (*s).pos = script_editor_saved_pos;
            (*s).orient = script_editor_saved_orient;
        }
        camera_pop_state(cam());
        script_editor_camera_held = false;
        return;
    }
    if !script_editor_camera_held || (*s).kind == PICK_NONE {
        return;
    }
    if (*s).kind == PICK_NAVPOINT && rd::<i32>((*s).object, NP_TYPE) == NAV_CAMERA {
        return;
    }

    if is_latched(obj!(script_editor_pos_button)) {
        if is_latched(obj!(script_editor_y_button)) {
            let mut pos = (*s).pos;
            let mut height: *mut f32 = null_mut();
            if (*s).kind == PICK_NAVPOINT {
                height = f::<f32>((*s).object, NP_GROUND);
            }
            let fv = (*mat(cam(), CAM_VIEW_ORIENT)).f;
            let n = vv(fv.x, 0.0, fv.z);
            if vector3_is_zero(&n) != 0 {
                return;
            }
            if height.is_null() {
                return;
            }
            let p = (*s).pos;
            let mut pl = Plane {
                n,
                d: ((p.y as f64 * n.y as f64 + p.z as f64 * n.z as f64 + p.x as f64 * n.x as f64) * -1.0) as f32,
            };
            let mut hit = vv(0.0, 0.0, 0.0);
            ix_ray_plane(addr_of_mut!(script_editor_mouse_ray), &mut pl, &mut hit);
            // The test is on the double before it is rounded (Observed: ucomisd in the 64-bit C++).
            let hd = hit.y as f64 - (*s).pos.y as f64 + *height as f64;
            *height = hd as f32;
            if hd < 0.0 {
                pos.y = hit.y - *height;
                *height = 0.0;
            } else {
                pos.y = hit.y;
            }
            if rd::<i32>((*s).object, NP_TYPE) == NAV_AMBIENT {
                index = level_ambient_find_at(v3((*s).object, NP_POS));
                if index >= 0 {
                    let vel = vv(0.0, 0.0, 0.0);
                    let la = obj!(level_ambients).wrapping_offset(index as isize * LA_SIZEOF as isize);
                    *v3(la, LA_POS) = pos;
                    sound_emitter_update_position(rd::<i32>(la, LA_EMITTER), &pos, &vel, 1.75);
                }
            }
            (*s).pos = pos;
            return;
        }
        let mut ray: LobjRay = core::mem::zeroed();
        let mut lhit: LobjHit = core::mem::zeroed();
        let mr = addr_of_mut!(script_editor_mouse_ray);
        if (*s).kind == PICK_NAVPOINT {
            let np = (*s).object;
            ray.start = (*mr).origin;
            ray.dir = mul((*mr).dir, 1000.0);
            ray.unk18 = 0.0;
            ray.flags = 0;
            ray.require_flags = if rd::<i32>(np, NP_TYPE) != NAV_AMBIENT { 0x40 } else { 0 };
            ray.exclude_flags = 0;
            lobj_raycast_all(&mut ray, &mut lhit);
            if lhit.num_hits == 0 {
                return;
            }
            let mut pos = add(ray.start, mul(ray.dir, lhit.t));
            pos.y += rd::<f32>(np, NP_GROUND);
            let layer: i32;
            if rd::<i32>(np, NP_TYPE) == NAV_AMBIENT {
                index = level_ambient_find_at(v3(np, NP_POS));
                if index >= 0 {
                    let vel = vv(0.0, 0.0, 0.0);
                    let la = obj!(level_ambients).wrapping_offset(index as isize * LA_SIZEOF as isize);
                    *v3(la, LA_POS) = pos;
                    sound_emitter_update_position(rd::<i32>(la, LA_EMITTER), &pos, &vel, 1.75);
                }
                layer = -1;
            } else {
                layer = lobj_get_layer_n(lobj_from_index(lhit.face), 0);
                if !(0..20).contains(&layer) {
                    return;
                }
            }
            *v3(np, NP_POS) = pos;
            wr::<i32>(np, NP_LAYER, layer);
            return;
        }
        if (*s).kind == PICK_CHARACTER {
            ray.start = (*mr).origin;
            ray.dir = mul((*mr).dir, 1000.0);
            ray.unk18 = 0.0;
            ray.flags = 0;
            ray.require_flags = 0x40;
            ray.exclude_flags = 0;
            lobj_raycast_all(&mut ray, &mut lhit);
            if lhit.num_hits == 0 {
                return;
            }
            let pos = add(ray.start, mul(ray.dir, lhit.t));
            let layer = lobj_get_layer_n(lobj_from_index(lhit.face), 0);
            *v3((*s).object, CH_POS) = pos;
            wr::<i32>((*s).object, CH_LAYER, layer);
        }
        return;
    }

    if is_latched(obj!(script_editor_ori_button)) {
        let mut dx: i32 = 0;
        let mut dy: i32 = 0;
        let mut rot = Mat { r: vv(0.0, 0.0, 0.0), u: vv(0.0, 0.0, 0.0), f: vv(0.0, 0.0, 0.0) };
        mouse_get_delta(&mut dx, &mut dy, addr_of_mut!(game_mouse_z));
        if is_latched(obj!(script_editor_y_button)) {
            matrix_set_from_angles(&mut rot, (dy as f64 * 0.008f32 as f64) as f32, 0.0, 0.0);
        } else {
            let ndx = dx.wrapping_neg();
            matrix_set_from_angles(&mut rot, 0.0, 0.0, (ndx as f64 * 0.008f32 as f64) as f32);
        }
        match (*s).kind {
            PICK_CHARACTER => {
                if !is_latched(obj!(script_editor_y_button)) {
                    let c = (*s).object;
                    let mut out = rot;
                    matrix_mul(&mut out, mat(c, CH_ORIENT), &rot);
                    *mat(c, CH_ORIENT) = out;
                }
            }
            PICK_NAVPOINT => {
                let hp = f::<f32>((*s).object, NP_HEADING);
                *hp = (*hp as f64 + dx as f64 * 0.008f32 as f64) as f32;
                if *hp > 3.1415927 {
                    *hp -= 6.2831855;
                }
                if *hp < -3.1415927 {
                    *hp += 6.2831855;
                }
            }
            _ => {}
        }
    }
}

#[inline(always)]
unsafe fn action_at(script: *mut u8, index: i32) -> *mut u8 {
    script.wrapping_add(SO_ACTIONS).wrapping_offset(index as isize * SA_SIZEOF as isize)
}
/// ui_listbox_entry::set_text, virtual (slot 0), as the C++ calls it.
unsafe fn listbox_entry_set_text(e: *mut u8, s: *const c_char) {
    let vt = *(e as *const *const unsafe extern "C" fn(*mut u8, *const c_char));
    (*vt)(e, s);
}
/// ui_window::is_disabled, virtual (slot 4), as is_shown and ui_get_top_modal_window call it.
unsafe fn window_is_disabled_v(w: *mut u8) -> bool {
    let vt = *(w as *const *const unsafe extern "C" fn(*mut u8) -> bool);
    (*vt.add(4))(w)
}

// ---- script_editor_show_selection_panel (0x4e4be0) --------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_show_selection_panel() {
    count(EW_SHOW_SELECTION_PANEL);
    let s = addr_of_mut!(script_editor_sel);
    let ib = obj!(script_editor_name_inputbox);
    match (*s).kind {
        PICK_CHARACTER => {
            let v = is_latched(obj!(script_editor_cutscene_button)) || rd::<i32>((*s).object, CH_TYPE) != 7;
            ui_element_set_visible(obj!(script_editor_selection_panel), v);
            let v = is_latched(obj!(script_editor_cutscene_button)) || rd::<i32>((*s).object, CH_TYPE) != 7;
            ui_element_set_visible(ib, v);
            ui_element_set_visible(obj!(script_editor_action_listbox), true);
            es::script_editor_fill_action_list();
            wr::<i32>(ib, UI_MAX_LENGTH, 0x1f);
            ui_inputbox_set_text(ib, character_get_name((*s).object));
        }
        PICK_NAVPOINT => {
            wr::<i32>(ib, UI_MAX_LENGTH, 0xe);
            ui_inputbox_set_text(ib, (*s).object as *const c_char);
            ui_element_set_visible(ib, true);
        }
        PICK_DOOR | PICK_OBJECT => {
            wr::<i32>(ib, UI_MAX_LENGTH, 0x100);
            ui_inputbox_set_text(ib, rd::<*const c_char>((*s).object, LO_NAME));
            ui_element_set_hidden(ib, true);
        }
        _ => {}
    }
}

// ---- script_editor_place_creature (0x4e58a0) ---------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_place_creature() {
    count(EW_PLACE_CREATURE);
    let mut orient = Mat { r: vv(0.0, 0.0, 0.0), u: vv(0.0, 0.0, 0.0), f: vv(0.0, 0.0, 0.0) };
    let mut name = [0 as c_char; 0x100];
    let mut t: i32 = 5;
    let h = addr_of_mut!(script_editor_hover);
    if (*h).kind != PICK_NAVPOINT || (*h).object.is_null() {
        return;
    }
    let sb = addr_of_mut!(string_buffer) as *mut c_char;
    let head = obj!(living_list);
    let mut c = live_next(head);
    while c != head {
        if serpent_skip(c) {
            c = live_next(c);
            continue;
        }
        if rd::<*mut u8>(c, CH_START_NAV) == (*h).object {
            sprintf!(sb, c"That navpoint is already the start for creature \"%s\"".as_ptr(), character_get_name(c));
            set_status(sb);
            return;
        }
        let cp = *v3(c, CH_POS);
        let np = (*h).object;
        if cp.x == (*v3(np, NP_POS)).x
            && cp.y == (*v3((*h).object, NP_POS)).y
            && cp.z == (*v3((*h).object, NP_POS)).z
            && rd::<i32>(c, CH_LAYER) == rd::<i32>((*h).object, NP_LAYER)
        {
            sprintf!(sb, c"Creature \"%s\" already occupies that point in space".as_ptr(), character_get_name(c));
            set_status(sb);
            return;
        }
        c = live_next(c);
    }
    let ci = obj!(char_infos).wrapping_offset(script_editor_new_selection as isize * CI_SIZEOF as isize);
    match rd::<i32>(ci, CI_TEAM) {
        0 | 1 => t = 4,
        2 | 3 => t = 5,
        _ => {}
    }
    if species_is_boss(rd::<i32>(ci, CI_SPECIES)) {
        t = 9;
    }
    let np = (*h).object;
    matrix_set_from_angles(&mut orient, 0.0, 0.0, rd::<f32>(np, NP_HEADING));
    let nc = living_entity_create(
        t,
        script_editor_new_selection,
        v3((*h).object, NP_POS),
        &orient,
        true,
        rd::<i32>((*h).object, NP_LAYER),
        0,
        0,
        false,
    );
    wr::<*mut u8>(nc, CH_START_NAV, (*h).object);
    if t == 5 {
        character_set_team(nc, 2);
    }
    let start = rd::<*mut u8>(nc, CH_START_NAV) as *const c_char;
    sprintf!(name.as_mut_ptr(), c"%s#%s".as_ptr(), rd::<*const c_char>(info(nc), CI_NAME), start);
    if strlen(name.as_ptr()) as i32 > 0x1f {
        let n = 0x1e_i32.wrapping_sub(strlen(rd::<*mut u8>(nc, CH_START_NAV) as *const c_char) as i32);
        strncpy(name.as_mut_ptr(), rd::<*const c_char>(info(nc), CI_NAME), n as isize as usize);
        *name.as_mut_ptr().wrapping_offset(n as isize) = b'#' as c_char;
        strcpy(name.as_mut_ptr().wrapping_offset(n as isize + 1), rd::<*mut u8>(nc, CH_START_NAV) as *const c_char);
    }
    // (The C++'s empty walk to the end of the live list before set_name has no effect; left out.)
    character_set_name(nc, name.as_ptr());
    set_latched(obj!(script_editor_new_button), false);
}

// ---- script_editor_add_navpoint (0x4e5b10) ------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_add_navpoint(type_: i32) {
    count(EW_ADD_NAVPOINT);
    let mut name = [0 as c_char; 0x20];
    let mut size = vv(0.8, 0.4, 0.8);
    let mut orient = Mat { r: vv(0.0, 0.0, 0.0), u: vv(0.0, 0.0, 0.0), f: vv(0.0, 0.0, 0.0) };
    let mut ray: LobjRay = core::mem::zeroed();
    let mut hit: LobjHit = core::mem::zeroed();
    let mr = addr_of_mut!(script_editor_mouse_ray);
    let h = addr_of_mut!(script_editor_hover);
    match type_ {
        NAV_LEVEL | NAV_AMBIENT => {
            if navpoint_count == MAX_NAVPOINTS {
                set_status(c"Limit reached - can't add any more level navpoints".as_ptr());
                return;
            }
        }
        NAV_CUTSCENE => {
            if cutscene_navpoint_count == 0x200 {
                set_status(c"Limit reached - can't add any more cutscene navpoints".as_ptr());
                return;
            }
        }
        _ => {}
    }
    match type_ {
        NAV_LEVEL | NAV_CUTSCENE => {
            ray.start = (*mr).origin;
            ray.dir = mul((*mr).dir, 1000.0);
            ray.unk18 = 0.0;
            ray.flags = 0;
            ray.require_flags = 0x40;
            ray.exclude_flags = 0;
            lobj_raycast_all(&mut ray, &mut hit);
            if hit.num_hits == 0 {
                return;
            }
            let pos = add(ray.start, mul(ray.dir, hit.t));
            let layer = lobj_pick_layer(lobj_from_index(hit.face), &pos, 1);
            if !(0..20).contains(&layer) {
                return;
            }
            let np;
            if type_ == NAV_LEVEL {
                let o = lobj_from_index(hit.face);
                let l = lobj_pick_layer(o, &pos, 1);
                if l == -1 {
                    return;
                }
                if !pf_point_is_navigable(&pos, 1, l) {
                    return;
                }
                np = nav_at(obj!(navpoints), navpoint_count);
                navpoint_count += 1;
            } else {
                np = nav_at(obj!(cutscene_navpoints), cutscene_navpoint_count);
                cutscene_navpoint_count += 1;
            }
            *v3(np, NP_POS) = pos;
            wr::<f32>(np, NP_HEADING, 0.0);
            wr::<f32>(np, NP_GROUND, 0.0);
            wr::<i32>(np, NP_LAYER, layer);
            wr::<i32>(np, NP_TYPE, type_);
            let mut i: i32 = 1;
            loop {
                match type_ {
                    NAV_LEVEL => {
                        sprintf!(name.as_mut_ptr(), c"$npc%.3d".as_ptr(), i);
                    }
                    NAV_CUTSCENE => {
                        sprintf!(name.as_mut_ptr(), c"$cut%.3d".as_ptr(), i);
                    }
                    _ => {}
                }
                i += 1;
                if navpoint_find(name.as_ptr()).is_null() {
                    break;
                }
            }
            strcpy(np as *mut c_char, name.as_ptr());
            matrix_set_from_angles(&mut orient, 0.0, 0.0, rd::<f32>(np, NP_HEADING));
            if ray_hit(v3(np, NP_POS), &mut orient, &mut size, 0.693) {
                (*h).kind = PICK_NAVPOINT;
                (*h).object = np;
            }
            wr::<i32>(np, NP_LEVEL_ITEM, -1);
        }
        NAV_AMBIENT => {
            ray.start = (*mr).origin;
            ray.dir = mul((*mr).dir, 1000.0);
            ray.unk18 = 0.0;
            ray.flags = 0;
            ray.require_flags = 0;
            ray.exclude_flags = 0;
            lobj_raycast_all(&mut ray, &mut hit);
            if hit.num_hits == 0 {
                return;
            }
            let pos = add(mul(ray.dir, hit.t), ray.start);
            lobj_pick_layer(lobj_from_index(hit.face), &pos, 1);
            let np = nav_at(obj!(navpoints), navpoint_count);
            navpoint_count += 1;
            *v3(np, NP_POS) = pos;
            wr::<f32>(np, NP_HEADING, 0.0);
            wr::<f32>(np, NP_GROUND, 0.0);
            wr::<i32>(np, NP_LAYER, -1);
            wr::<i32>(np, NP_TYPE, type_);
            let mut i: i32 = 1;
            loop {
                sprintf!(name.as_mut_ptr(), c"$ambient%.3d".as_ptr(), i);
                i += 1;
                if navpoint_find(name.as_ptr()).is_null() {
                    break;
                }
            }
            strcpy(np as *mut c_char, name.as_ptr());
            matrix_set_from_angles(&mut orient, 0.0, 0.0, rd::<f32>(np, NP_HEADING));
            if ray_hit(v3(np, NP_POS), &mut orient, &mut size, 0.693) {
                (*h).kind = PICK_NAVPOINT;
                (*h).object = np;
            }
            wr::<i32>(np, NP_LEVEL_ITEM, -1);
        }
        _ => {}
    }
    set_latched(obj!(script_editor_new_button), false);
}

// ---- script_editor_update_buttons (0x4e6040) --------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_update_buttons() {
    count(EW_UPDATE_BUTTONS);
    set_latched(obj!(script_editor_pause_button), game_is_paused());
    let e = es::ui_listbox_get_selected(obj!(script_editor_action_listbox) as *mut c_void) as *mut u8;
    if !e.is_null() && script_editor_sel.kind != PICK_NONE {
        let mut show_change = false;
        let mut show_edit = false;
        if script_editor_cur_action != e {
            set_latched(obj!(script_editor_change_button), false);
        }
        script_editor_cur_action = e;
        set_latched(obj!(script_editor_new_button), false);
        ui_element_set_visible(obj!(script_editor_delete_action_button), true);
        if rd::<i32>(script_editor_cur_script, SO_NUM_ACTIONS) > 1 {
            ui_element_set_visible(obj!(script_editor_action_up_button), true);
            ui_element_set_visible(obj!(script_editor_action_down_button), true);
        } else {
            ui_element_set_hidden(obj!(script_editor_action_up_button), true);
            ui_element_set_hidden(obj!(script_editor_action_down_button), true);
        }
        match rd::<i32>(action_at(script_editor_cur_script, rd::<i32>(e, ULE_DATA)), SA_TYPE) {
            0x0b | 0x1b | 0x1c => {
                show_change = false;
                show_edit = false;
            }
            0x00 | 0x01 | 0x02 | 0x06 | 0x07 | 0x08 | 0x09 | 0x0d | 0x14 | 0x1d | 0x1f => {
                show_change = true;
                show_edit = false;
            }
            0x0a | 0x0c | 0x0e | 0x0f | 0x10 | 0x11 | 0x13 | 0x16 | 0x17 | 0x1a | 0x1e | 0x20 => {
                show_change = false;
                show_edit = true;
            }
            0x03 | 0x04 | 0x05 | 0x12 | 0x15 | 0x18 | 0x19 => {
                show_change = true;
                show_edit = true;
            }
            _ => {}
        }
        ui_element_set_visible(obj!(script_editor_change_button), show_change);
        ui_element_set_visible(obj!(script_editor_edit_button), show_edit);
    } else {
        ui_element_set_hidden(obj!(script_editor_delete_action_button), true);
        ui_element_set_hidden(obj!(script_editor_action_up_button), true);
        ui_element_set_hidden(obj!(script_editor_action_down_button), true);
        ui_element_set_hidden(obj!(script_editor_change_button), true);
        ui_element_set_hidden(obj!(script_editor_edit_button), true);
    }
    if script_editor_lists_dirty {
        script_editor_lists_dirty = false;
        es::script_editor_fill_action_lists();
    }
    if !is_latched(obj!(script_editor_new_button)) && !is_latched(obj!(script_editor_change_button)) {
        match script_editor_mode {
            SE_MODE_CREATURE => script_editor_pick_filter = 1,
            SE_MODE_NAVPOINT | SE_MODE_CAMERA | SE_MODE_AMBIENT => script_editor_pick_filter = 2,
            SE_MODE_DOOR => script_editor_pick_filter = 3,
            SE_MODE_CLICK_OBJECT => script_editor_pick_filter = 4,
            _ => {}
        }
    }
    if script_editor_sel.kind != script_editor_pick_filter && !is_latched(obj!(script_editor_change_button)) {
        es::script_editor_clear_selection();
    }
    if !ui_gadget_is_disabled(obj!(script_editor_new_ok_button)) {
        if !es::ui_listbox_get_selected(obj!(script_editor_new_listbox) as *mut c_void).is_null() {
            ui_element_set_visible(obj!(script_editor_new_ok_button), true);
        } else {
            ui_element_set_hidden(obj!(script_editor_new_ok_button), true);
        }
    }
    if !ui_gadget_is_disabled(obj!(script_editor_action_ok_button)) {
        if !es::ui_listbox_get_selected(obj!(script_editor_action_type_listbox) as *mut c_void).is_null() {
            ui_element_set_visible(obj!(script_editor_action_ok_button), true);
        } else {
            ui_element_set_hidden(obj!(script_editor_action_ok_button), true);
        }
    }
}

// ---- script_editor_on_pos_ori (0x4e6930) -------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_on_pos_ori(event: i32, value: i32) -> bool {
    count(EW_ON_POS_ORI);
    if event != UI_EVENT_PRESSED {
        return false;
    }
    let gp = es::ui_window_find_gadget_by_id(obj!(script_editor_window) as *mut c_void, value) as *mut u8;
    if gp == obj!(script_editor_pos_button) {
        toggle_latched(obj!(script_editor_pos_button));
        set_latched(obj!(script_editor_ori_button), false);
        return true;
    }
    if gp == obj!(script_editor_ori_button) {
        toggle_latched(obj!(script_editor_ori_button));
        set_latched(obj!(script_editor_pos_button), false);
        return true;
    }
    if gp == obj!(script_editor_y_button) {
        toggle_latched(obj!(script_editor_y_button));
        return true;
    }
    false
}

// ---- script_editor_on_new (0x4e69a0) ------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_on_new(event: i32, value: i32) -> bool {
    count(EW_ON_NEW);
    if value != rd::<i32>(obj!(script_editor_new_button), UE_ID) || event != UI_EVENT_PRESSED {
        return false;
    }
    match script_editor_mode {
        SE_MODE_CREATURE | SE_MODE_NAVPOINT | SE_MODE_AMBIENT => {
            if script_editor_mode == SE_MODE_CREATURE && !is_latched(obj!(script_editor_new_button)) {
                ui_element_set_enabled(obj!(script_editor_new_window), true);
                ui_gadget_set_focus(obj!(script_editor_new_listbox));
                es::ui_listbox_select_by_data(obj!(script_editor_new_listbox) as *mut c_void, script_editor_new_selection, true);
            }
            script_editor_pick_filter = 2;
            toggle_latched(obj!(script_editor_new_button));
            true
        }
        SE_MODE_CAMERA => {
            es::script_editor_add_camera_navpoint();
            true
        }
        _ => true,
    }
}

// ---- script_editor_add_camera_navpoint (0x4e6a30) -------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_add_camera_navpoint() {
    count(EW_ADD_CAMERA_NAVPOINT);
    let mut name = [0 as c_char; 0x20];
    let np = nav_at(obj!(navpoints), navpoint_count);
    navpoint_count += 1;
    *v3(np, NP_POS) = *v3(cam(), CAM_VIEW_POS);
    wr::<f32>(np, NP_HEADING, 0.0);
    wr::<i32>(np, NP_LAYER, -1);
    wr::<f32>(np, NP_GROUND, 0.0);
    wr::<i32>(np, NP_TYPE, NAV_CAMERA);
    let mut i: i32 = if rs_editor_world_fault == 2 { 2 } else { 1 };
    loop {
        sprintf!(name.as_mut_ptr(), c"$camera%.3d".as_ptr(), i);
        i += 1;
        if navpoint_find(name.as_ptr()).is_null() {
            break;
        }
    }
    strcpy(np as *mut c_char, name.as_ptr());
}

// ---- script_editor_on_delete (0x4e6ad0) -----------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_on_delete(event: i32, value: i32) -> bool {
    count(EW_ON_DELETE);
    if value == rd::<i32>(obj!(script_editor_delete_button), UE_ID) && event == UI_EVENT_PRESSED {
        let s = addr_of_mut!(script_editor_sel);
        let h = addr_of_mut!(script_editor_hover);
        if (*s).kind == PICK_NAVPOINT {
            if !es::script_editor_navpoint_in_use() {
                if (*h).kind == PICK_NAVPOINT && (*h).object == (*s).object {
                    (*h).kind = PICK_NONE;
                }
                let np = (*s).object;
                let keep = rs_editor_world_fault == 3;
                match rd::<i32>(np, NP_TYPE) {
                    NAV_CUTSCENE => {
                        if !keep {
                            let base = obj!(cutscene_navpoints);
                            let mut i = nav_index(np, base);
                            while i < cutscene_navpoint_count {
                                es::script_replace_navpoint_references(nav_at(base, i + 1) as *mut c_void, nav_at(base, i) as *mut c_void);
                                core::ptr::copy(nav_at(base, i + 1), nav_at(base, i), NP_SIZEOF);
                                i += 1;
                            }
                            cutscene_navpoint_count -= 1;
                        }
                    }
                    t @ (NAV_AMBIENT | NAV_LEVEL | NAV_CAMERA) => {
                        if t == NAV_AMBIENT {
                            let index = level_ambient_find_at(v3(np, NP_POS));
                            if index >= 0 {
                                level_ambient_remove(index);
                            }
                        }
                        if !keep {
                            let base = obj!(navpoints);
                            let mut i = nav_index((*s).object, base);
                            while i < navpoint_count {
                                es::script_replace_navpoint_references(nav_at(base, i + 1) as *mut c_void, nav_at(base, i) as *mut c_void);
                                core::ptr::copy(nav_at(base, i + 1), nav_at(base, i), NP_SIZEOF);
                                i += 1;
                            }
                            navpoint_count -= 1;
                        }
                    }
                    _ => {}
                }
                (*s).kind = PICK_NONE;
            }
        } else if (*s).kind == PICK_CHARACTER {
            let c = (*s).object;
            if (*h).kind == PICK_CHARACTER && (*h).object == c {
                (*h).kind = PICK_NONE;
            }
            match rd::<i32>(c, CH_TYPE) {
                7 => set_status(c"Can't delete players.".as_ptr()),
                4 | 5 | 9 => {
                    if rd::<*mut u8>(cam(), CAM_TARGET) == c {
                        camera_set_target(cam(), cur_character);
                    }
                    let index = script_object_find(character_get_name((*s).object));
                    if index != -1 {
                        wr::<i32>(obj!(script_objects).wrapping_offset(index as isize * SO_SIZEOF as isize), SO_NUM_ACTIONS, 0);
                    }
                    character_deinit((*s).object);
                    (*s).object = null_mut();
                    (*s).kind = PICK_NONE;
                }
                _ => {}
            }
        }
        return true;
    }
    false
}

// ---- script_editor_navpoint_in_use (0x4e6d90) -------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_navpoint_in_use() -> bool {
    count(EW_NAVPOINT_IN_USE);
    let sb = addr_of_mut!(string_buffer) as *mut c_char;
    let head = obj!(living_list);
    let mut c = live_next(head);
    while c != head {
        if serpent_skip(c) {
            c = live_next(c);
            continue;
        }
        if rd::<*mut u8>(c, CH_START_NAV) == script_editor_sel.object {
            sprintf!(sb, c"This navpoint is used as starting point for \"%s\"".as_ptr(), character_get_name(c));
            set_status(sb);
            return true;
        }
        c = live_next(c);
    }
    let np = script_editor_sel.object;
    let mut i = 0;
    while i < script_object_count {
        let so = obj!(script_objects).wrapping_offset(i as isize * SO_SIZEOF as isize);
        let mut j = 0;
        while j < rd::<i32>(so, SO_NUM_ACTIONS) {
            if rd::<*mut u8>(action_at(so, j), SA_NAV) == np {
                let c = living_from_handle(rd::<i32>(so, SO_HANDLE));
                if !c.is_null() {
                    sprintf!(sb, c"This navpoint is used in script for \"%s\"".as_ptr(), character_get_name(c));
                    set_status(sb);
                    return true;
                }
                set_status(c"This navpoint is used in script for unknown entity -- find Allender for help".as_ptr());
                return true;
            }
            j += 1;
        }
        i += 1;
    }
    let mut i = 0;
    while i < level_trigger_count {
        let t = obj!(level_triggers).wrapping_offset(i as isize * LT_SIZEOF as isize);
        if rd::<i32>(t, LT_TYPE) == 1 && rd::<*mut u8>(t, LT_NAV) == np {
            sprintf!(sb, c"Navpoint in use by trigger %s".as_ptr(), t as *const c_char);
            set_status(sb);
            return true;
        }
        i += 1;
    }
    false
}

// ---- script_replace_navpoint_references (0x4e6f10) ---------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_replace_navpoint_references(from: *mut u8, to: *mut u8) {
    count(EW_REPLACE_NAVPOINT_REFERENCES);
    let head = obj!(living_list);
    let mut c = live_next(head);
    while c != head {
        if rd::<*mut u8>(c, CH_START_NAV) == from {
            wr::<*mut u8>(c, CH_START_NAV, to);
            break;
        }
        c = live_next(c);
    }
    let mut i = 0;
    while i < script_object_count {
        let so = obj!(script_objects).wrapping_offset(i as isize * SO_SIZEOF as isize);
        let mut j = 0;
        while j < rd::<i32>(so, SO_NUM_ACTIONS) {
            let a = action_at(so, j);
            if rd::<*mut u8>(a, SA_NAV) == from {
                wr::<*mut u8>(a, SA_NAV, to);
            }
            j += 1;
        }
        i += 1;
    }
    let mut i = 0;
    while i < level_trigger_count {
        let t = obj!(level_triggers).wrapping_offset(i as isize * LT_SIZEOF as isize);
        if rd::<i32>(t, LT_TYPE) == 1 && rd::<*mut u8>(t, LT_NAV) == from {
            wr::<*mut u8>(t, LT_NAV, to);
        }
        i += 1;
    }
}

// ---- script_editor_on_pause (0x4e7340) ---------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_on_pause(event: i32, value: i32) -> bool {
    count(EW_ON_PAUSE);
    if value == rd::<i32>(obj!(script_editor_pause_button), UE_ID) && event == UI_EVENT_PRESSED {
        if game_is_paused() {
            game_unpause();
        } else {
            game_pause(0, 0);
        }
        return true;
    }
    false
}

// ---- script_editor_on_time_back (0x4e7380) ------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_on_time_back(event: i32, value: i32) -> bool {
    count(EW_ON_TIME_BACK);
    if value == rd::<i32>(obj!(script_editor_time_back_button), UE_ID) && event == UI_EVENT_PRESSED {
        let head = obj!(living_list_inactive);
        let mut c = live_next(head);
        let mut next = live_next(c);
        while c != head {
            character_resurrect(c);
            c = next;
            next = live_next(next);
        }
        level_script_restart();
        es::cutscene_script_rewind_actors();
        return true;
    }
    false
}

// ---- script_editor_name_inputbox_cb (0x4e73d0) ----------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_name_inputbox_cb(event: i32, value: i32) -> bool {
    count(EW_NAME_INPUTBOX_CB);
    if value == rd::<i32>(obj!(script_editor_name_inputbox), UE_ID) && event == 0x14 {
        if ui_key == KEY_ESC || ui_key == KEY_ENTER {
            ui_gadget_clear_focus(obj!(script_editor_name_inputbox));
            return true;
        }
        es::navpoint_set_name();
    }
    false
}

// ---- script_editor_on_prev_next (0x4e7410) --------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_on_prev_next(event: i32, value: i32) -> bool {
    count(EW_ON_PREV_NEXT);
    let prev;
    if value == rd::<i32>(obj!(script_editor_prev_button), UE_ID) {
        prev = true;
    } else if value == rd::<i32>(obj!(script_editor_next_button), UE_ID) {
        prev = false;
    } else {
        return false;
    }
    if event != UI_EVENT_PRESSED {
        return false;
    }
    es::navpoint_set_name();
    if prev {
        es::script_editor_select_prev();
        es::script_editor_show_selection_panel();
        return true;
    }
    es::script_editor_select_next();
    es::script_editor_show_selection_panel();
    true
}

// ---- script_editor_select_prev (0x4e7460) -------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_select_prev() {
    count(EW_SELECT_PREV);
    let s = addr_of_mut!(script_editor_sel);
    if (*s).kind == PICK_NONE {
        es::script_editor_select_first();
        return;
    }
    if (*s).kind == PICK_CHARACTER {
        (*s).object = live_prev((*s).object);
        while !(obj_is_living((*s).object) && (species((*s).object) != 0x59 || !character_is_serpent_part((*s).object))) {
            let p = live_prev((*s).object);
            if (*s).object == p {
                break;
            }
            (*s).object = p;
        }
        es::script_editor_focus_selection();
        return;
    }
    if (*s).kind == PICK_NAVPOINT {
        let nb = obj!(navpoints);
        let cb = obj!(cutscene_navpoints);
        match rd::<i32>((*s).object, NP_TYPE) {
            NAV_LEVEL | NAV_CAMERA | NAV_AMBIENT => {
                let i = nav_index((*s).object, nb) - 1;
                if i < 0 {
                    if cutscene_navpoint_count > 0 {
                        (*s).object = nav_at(cb, cutscene_navpoint_count - 1);
                    } else {
                        (*s).object = nav_at(nb, navpoint_count - 1);
                    }
                } else {
                    (*s).object = nav_at(nb, i);
                }
            }
            NAV_CUTSCENE => {
                let i = nav_index((*s).object, cb) - 1;
                if i < 0 {
                    if navpoint_count > 0 {
                        (*s).object = nav_at(nb, navpoint_count - 1);
                    } else {
                        (*s).object = nav_at(cb, cutscene_navpoint_count - 1);
                    }
                } else {
                    (*s).object = nav_at(cb, i);
                }
            }
            _ => {}
        }
        es::script_editor_focus_selection();
    }
}

// ---- script_editor_focus_selection (0x4e75c0) ----------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_focus_selection() {
    count(EW_FOCUS_SELECTION);
    let s = addr_of_mut!(script_editor_sel);
    if (*s).kind == PICK_CHARACTER {
        let c = (*s).object;
        (*s).pos = *v3(c, CH_POS);
        (*s).orient = *mat((*s).object, CH_ORIENT);
        if rd::<i32>((*s).object, CH_TYPE) == 9 {
            let d = character_size_radius((*s).object) * 2.0;
            (*s).size.z = d;
            (*s).size.x = d;
            (*s).size.y = character_size_height((*s).object);
        } else {
            let k = rd::<i32>(info((*s).object), CI_SIZE) as isize;
            (*s).size = *(addr_of_mut!(script_editor_char_sizes) as *mut V3).wrapping_offset(k);
        }
    } else if (*s).kind == PICK_NAVPOINT {
        let np = (*s).object;
        (*s).size = vv(0.8, 0.4, 0.8);
        (*s).pos = *v3(np, NP_POS);
        matrix_set_from_angles(addr_of_mut!((*s).orient), 0.0, 0.0, rd::<f32>(np, NP_HEADING));
    }
    set_latched(obj!(script_editor_new_button), false);
    set_latched(obj!(script_editor_change_button), false);
}

// ---- script_editor_select_first (0x4e7740) --------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_select_first() {
    count(EW_SELECT_FIRST);
    let s = addr_of_mut!(script_editor_sel);
    if script_editor_pick_filter == 2 {
        if is_latched(obj!(script_editor_cutscene_button)) {
            if cutscene_navpoint_count != 0 {
                (*s).object = obj!(cutscene_navpoints);
                (*s).kind = PICK_NAVPOINT;
                es::script_editor_focus_selection();
            }
        } else if navpoint_count != 0 {
            (*s).object = obj!(navpoints);
            (*s).kind = PICK_NAVPOINT;
            es::script_editor_focus_selection();
        }
    }
    let head = obj!(living_list);
    if script_editor_pick_filter == 1 && live_next(head) != head {
        (*s).object = live_next(head);
        while species((*s).object) == 0x59
            && character_is_serpent_part((*s).object)
            && (*s).object != live_next((*s).object)
        {
            (*s).object = live_next((*s).object);
        }
        (*s).kind = PICK_CHARACTER;
        es::script_editor_focus_selection();
    }
}

// ---- script_editor_select_next (0x4e7800) ---------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_select_next() {
    count(EW_SELECT_NEXT);
    let s = addr_of_mut!(script_editor_sel);
    if (*s).kind == PICK_NONE {
        es::script_editor_select_first();
        return;
    }
    if (*s).kind == PICK_CHARACTER {
        (*s).object = live_next((*s).object);
        while !obj_is_living((*s).object) {
            (*s).object = live_next((*s).object);
        }
        es::script_editor_focus_selection();
        return;
    }
    if (*s).kind == PICK_NAVPOINT {
        let nb = obj!(navpoints);
        let cb = obj!(cutscene_navpoints);
        match rd::<i32>((*s).object, NP_TYPE) {
            NAV_LEVEL | NAV_CAMERA | NAV_AMBIENT => {
                let i = nav_index((*s).object, nb) + 1;
                if i == navpoint_count {
                    if cutscene_navpoint_count > 0 {
                        (*s).object = cb;
                    } else {
                        (*s).object = nb;
                    }
                } else {
                    (*s).object = nav_at(nb, i);
                }
            }
            NAV_CUTSCENE => {
                let i = nav_index((*s).object, cb) + 1;
                if i == cutscene_navpoint_count {
                    if navpoint_count > 0 {
                        (*s).object = nb;
                    } else {
                        (*s).object = cb;
                    }
                } else {
                    (*s).object = nav_at(cb, i);
                }
            }
            _ => {}
        }
        es::script_editor_focus_selection();
    }
}

// ---- cmd_render_s3d_navpoints (0x4ecf90) ----------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_cmd_render_s3d_navpoints() {
    count(EW_CMD_RENDER_S3D_NAVPOINTS);
    let sb = addr_of_mut!(string_buffer) as *mut c_char;
    if calling_a_command_function != 0 {
        process_command((ARG_TRUE | ARG_FALSE | ARG_NONE) as i32); console_stop!();
        if arg_type & ARG_TRUE != 0 {
            Render_s3d_navpoints = true;
        } else if arg_type & ARG_FALSE != 0 {
            Render_s3d_navpoints = false;
        } else if arg_type & ARG_NONE != 0 {
            let p = addr_of_mut!(Render_s3d_navpoints) as *mut u8;
            *p ^= 1;
        }
    }
    if doing_help_for_comand != 0 {
        sprintf!(
            sb,
            c"Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n".as_ptr(),
            c"render_s3d_navpoints".as_ptr(),
            c"Render_s3d_navpoints".as_ptr(),
        );
        print_to_console(sb, 0);
    }
    if checking_status_for_command != 0 {
        let v = *(addr_of!(Render_s3d_navpoints) as *const u8) != 0;
        sprintf!(
            sb,
            c"%s is %s\n".as_ptr(),
            c"render_s3d_navpoints".as_ptr(),
            if v { c"TRUE".as_ptr() } else { c"FALSE".as_ptr() },
        );
        print_to_console(sb, 0);
    }
}

// ---- gr_draw_sphere (vsdk/unnamed_gr_line_0x53e520.cpp, 0x53f720) ----------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_gr_draw_sphere(pos: *const V3, radius: f32, mode: u32) -> bool {
    count(EW_GR_DRAW_SPHERE);
    let radius = radius;
    let mut first = GrVertex([0; 0x30]);
    let mut prev: GrVertex;
    let mut cur = GrVertex([0; 0x30]);
    let mut m = gr_eye_matrix;
    gr_rotate_vertex(&mut first, pos);
    let mut nsegs = cvtt(gr_project_size(&first, &radius) as f64);
    clamp_int(&mut nsegs, 5, 32);
    let sa = sinf(0.0);
    let ca = cosf(0.0);
    for axis in 0..3 {
        let fwd = match axis {
            0 => vv(1.0, 0.0, 0.0),
            1 => vv(0.0, 1.0, 0.0),
            _ => vv(0.0, 0.0, 1.0),
        };
        matrix_set_from_unit_forward(&mut m, &fwd);
        let mut angle: f32 = 0.0;
        let step = (6.2831855f32 as f64 / nsegs as f64) as f32;
        let mut rs = sa * radius;
        let mut rc = ca * radius;
        let mut p = add(add(*pos, mul(m.r, rs)), mul(m.u, rc));
        gr_rotate_vertex(&mut first, &p);
        prev = first;
        for _ in 0..nsegs {
            rs = sinf(angle) * radius;
            rc = cosf(angle) * radius;
            p = add(add(*pos, mul(m.r, rs)), mul(m.u, rc));
            gr_rotate_vertex(&mut cur, &p);
            gr_line_3d(&mut prev, &mut cur, mode);
            let tmp = prev;
            prev = cur;
            cur = tmp;
            angle += step;
        }
        gr_line_3d(&mut prev, &mut first, mode);
        p = add(*pos, mul(m.f, radius));
        gr_rotate_vertex(&mut first, &p);
        p = sub(*pos, mul(m.f, radius));
        gr_rotate_vertex(&mut prev, &p);
        gr_line_3d(&mut first, &mut prev, mode);
    }
    true
}

// ---- gr_draw_arrow_3d (0x53faf0): a wire box ---------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_gr_draw_arrow_3d(pos: *const V3, orient: *const Mat, size: *const V3, mode: u32) -> bool {
    count(EW_GR_DRAW_ARROW_3D);
    let h = mul(*size, 0.5);
    let o = *orient;
    let p = *pos;
    let rx = mul(o.r, h.x);
    let uy = mul(o.u, h.y);
    let fz = mul(o.f, h.z);
    let c = [
        sub(sub(sub(p, rx), uy), fz),
        sub(sub(add(p, rx), uy), fz),
        add(sub(add(p, rx), uy), fz),
        add(sub(sub(p, rx), uy), fz),
        sub(add(sub(p, rx), uy), fz),
        sub(add(add(p, rx), uy), fz),
        add(add(add(p, rx), uy), fz),
        add(add(sub(p, rx), uy), fz),
    ];
    let mut v = [GrVertex([0; 0x30]); 8];
    for i in 0..8 {
        gr_rotate_vertex(&mut v[i], &c[i]);
    }
    let vp = v.as_mut_ptr();
    for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0), (4, 5), (5, 6), (6, 7), (7, 4), (0, 4), (1, 5), (2, 6), (3, 7)] {
        gr_line_3d(vp.add(a), vp.add(b), mode);
    }
    true
}

// ---- ix_ray_box_oriented (vsdk/unnamed_ix_0x53ac20.cpp, 0x53d100) ------------------------------------------------------------------
/// The C++'s three function statics (lorigin, lo, hi) are locals here: nothing else reads them.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_ix_ray_box_oriented(ray: *mut IxRay, centre: *const V3, orient: *const Mat, size: *const V3, hit: *mut V3) -> bool {
    count(EW_IX_RAY_BOX_ORIENTED);
    let mut ldir = vv(0.0, 0.0, 0.0);
    vector3_rotated(&mut ldir, addr_of!((*ray).dir), orient);
    let mut lorigin = sub((*ray).origin, *centre);
    vector3_rotate(&mut lorigin, orient);
    let mut lo = mul(*size, -0.5);
    let mut hi = mul(*size, 0.5);
    let r = es::ix_ray_boundingbox(
        &mut lo as *mut V3 as *mut c_void,
        &mut hi as *mut V3 as *mut c_void,
        &mut lorigin as *mut V3 as *mut c_void,
        &mut ldir as *mut V3 as *mut c_void,
        hit as *mut c_void,
    );
    vector3_unrotate(hit, orient);
    *hit = add(*hit, *centre);
    r
}

// ---- ix_ray_boundingbox (0x53d2d0): Woo's test --------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_ix_ray_boundingbox(min: *const V3, max: *const V3, origin: *const V3, dir: *const V3, hit: *mut V3) -> bool {
    count(EW_IX_RAY_BOUNDINGBOX);
    let mut inside = true;
    let mut quadrant = [0i32; 3];
    let mut max_t = [0f32; 3];
    let mut candidate = [0f32; 3];
    let o = origin as *const f32;
    let d = dir as *const f32;
    let lo = min as *const f32;
    let hi = max as *const f32;
    let h = hit as *mut f32;
    for i in 0..3 {
        if *o.add(i) < *lo.add(i) {
            quadrant[i] = 0;
            candidate[i] = *lo.add(i);
            inside = false;
        } else if *o.add(i) > *hi.add(i) {
            quadrant[i] = 0;
            candidate[i] = *hi.add(i);
            inside = false;
        } else {
            quadrant[i] = 1;
        }
    }
    if inside {
        *hit = *origin;
        return true;
    }
    for i in 0..3 {
        if quadrant[i] == 0 && *d.add(i) != 0.0 {
            max_t[i] = ((candidate[i] as f64 - *o.add(i) as f64) / *d.add(i) as f64) as f32;
        } else {
            max_t[i] = -1.0;
        }
    }
    let mut which = 0;
    for i in 1..3 {
        if max_t[which] < max_t[i] {
            which = i;
        }
    }
    if max_t[which] < 0.0 {
        return false;
    }
    for i in 0..3 {
        if which != i {
            *h.add(i) = (*d.add(i) as f64 * max_t[which] as f64 + *o.add(i) as f64) as f32;
            if *h.add(i) < *lo.add(i) || *h.add(i) > *hi.add(i) {
                return false;
            }
        } else {
            *h.add(i) = candidate[i];
        }
    }
    true
}

// ---- ix_ray_sphere (0x53d7a0) ------------------------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_ix_ray_sphere(hit: *mut V3, t: *mut f32, ray: *mut IxRay, length: f32, centre: *const V3, radius: f32) -> bool {
    count(EW_IX_RAY_SPHERE);
    let _ = length;
    let l = sub(*centre, (*ray).origin);
    let r2 = radius * radius;
    let c = dot(l, l);
    if c <= r2 {
        *hit = (*ray).origin;
        return true;
    }
    // Both tests are on the double before it is rounded (Observed: ucomisd in the 64-bit C++).
    let d = (*ray).dir;
    let tca_d = d.x as f64 * l.x as f64 + d.y as f64 * l.y as f64 + d.z as f64 * l.z as f64;
    if tca_d < 0.0 {
        return false;
    }
    let mut tca = tca_d as f32;
    let thc2_d = r2 as f64 - (c as f64 - tca as f64 * tca as f64);
    if thc2_d < 0.0 {
        return false;
    }
    tca -= sqrtf(thc2_d as f32);
    *t = tca;
    *hit = add((*ray).origin, mul((*ray).dir, tca));
    true
}

// ---- sound_emitter_get_sound / get_repeat_delay (vsdk/unnamed_sound_emitter_0x546150.cpp, 0x546c20 / 0x546c50) ---------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_sound_emitter_get_sound(emitter: i32) -> i32 {
    count(EW_SOUND_EMITTER_GET_SOUND);
    if (0..SOUND_MAX_EMITTERS).contains(&emitter) {
        return rd::<i32>(obj!(sound_emitters), emitter as usize * SE_SIZEOF + SE_SOUND);
    }
    -1
}
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_sound_emitter_get_repeat_delay(emitter: i32) -> i32 {
    count(EW_SOUND_EMITTER_GET_REPEAT_DELAY);
    if (0..SOUND_MAX_EMITTERS).contains(&emitter) {
        return rd::<i32>(obj!(sound_emitters), emitter as usize * SE_SIZEOF + SE_REPEAT_DELAY);
    }
    0
}

// ---- ui_button::set_latched / toggle_latched / is_latched (vsdk/unnamed_ui_button_0x526940.cpp) ---------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_set_latched(b: *mut u8, latched: bool) {
    count(EW_SET_LATCHED);
    let fl = rd::<i32>(b, UB_FLAGS);
    wr::<i32>(b, UB_FLAGS, if latched { fl | UI_BUTTON_LATCHED } else { fl & !UI_BUTTON_LATCHED });
}
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_toggle_latched(b: *mut u8) {
    count(EW_TOGGLE_LATCHED);
    let fl = rd::<i32>(b, UB_FLAGS);
    wr::<i32>(b, UB_FLAGS, if fl & UI_BUTTON_LATCHED != 0 { fl & !UI_BUTTON_LATCHED } else { fl | UI_BUTTON_LATCHED });
}
/// The element's own hidden byte (not is_hidden()). The C++ (clang) computes `~hidden & latched_bit` on the byte; the
/// same here, so a hidden byte other than 0 / 1 gives the same answer.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_is_latched(b: *mut u8) -> bool {
    count(EW_IS_LATCHED);
    let hidden = rd::<u8>(b, UE_HIDDEN);
    let bit = ((rd::<i32>(b, UB_FLAGS) & UI_BUTTON_LATCHED) >> 5) as u8;
    (!hidden & bit) != 0
}

// ---- ui_get_top_modal_window (vsdk/unnamed_ui_manager_0x52f570.cpp, 0x530970) --------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_ui_get_top_modal_window() -> *mut u8 {
    count(EW_GET_TOP_MODAL_WINDOW);
    let head = obj!(ui_window_sentinel);
    let mut w = rd::<*mut u8>(head, UW_NEXT);
    while w != head {
        if ui_window_get_flags(w) & UI_WINDOW_MODAL != 0 && es::ui_window_is_shown(w as *mut c_void) && !window_is_disabled_v(w) {
            return w;
        }
        w = rd::<*mut u8>(w, UW_NEXT);
    }
    null_mut()
}

// ---- ui_window::is_shown / find_gadget_by_id (vsdk/window.cpp, 0x52bf30 / 0x52b850) -----------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_is_shown(this: *mut u8) -> bool {
    count(EW_IS_SHOWN);
    let head = obj!(ui_window_sentinel);
    let mut w = rd::<*mut u8>(this, UW_NEXT);
    while w != head {
        if !window_is_disabled_v(w) && rd::<i32>(w, UW_FLAGS) & UI_WINDOW_MODAL != 0 {
            return false;
        }
        w = rd::<*mut u8>(w, UW_NEXT);
    }
    ui_element_is_shown(this)
}
/// The last gadget with that id wins; negative ids are never found.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_world_find_gadget_by_id(this: *mut u8, id: i32) -> *mut u8 {
    count(EW_FIND_GADGET_BY_ID);
    let mut found: *mut u8 = null_mut();
    if id < 0 {
        return null_mut();
    }
    let sent = this.wrapping_add(UW_GADGETS);
    let mut gd = rd::<*mut u8>(sent, UG_WINDOW_NEXT);
    while gd != sent {
        if rd::<i32>(gd, UE_ID) == id {
            found = gd;
        }
        gd = rd::<*mut u8>(gd, UG_WINDOW_NEXT);
    }
    found
}
