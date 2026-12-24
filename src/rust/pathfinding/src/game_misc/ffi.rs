//! The C++ side of module game_misc: the units' own globals and the plain C++ globals (by their names), the 64-bit
//! layouts the Rust mirrors (asserted with offsetof in modern/rust_game_misc.cpp, and here with offset_of against the
//! same numbers), and the shims `game_misc_cb_*` (modern/rust_game_misc.cpp) for every call and member access.

use core::ffi::c_void;
use core::mem::{offset_of, size_of};

pub use super::lobjmath::vector3;

// ---- Layouts ----------------------------------------------------------------------------------------------------------

/// matrix (vsdk/math/matrix.h): rows right / up / forward, no pointer.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct matrix {
    pub rvec: vector3,
    pub uvec: vector3,
    pub fvec: vector3,
}

/// s3d_face (engine/s3d/s3d.h): 0x14 bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct s3d_face {
    pub flags: u16,
    pub v: [u16; 3],
    pub normal: vector3,
}

/// s3d_geom_block (engine/s3d/s3d.h), 64-bit: two pointers then three words.
#[repr(C)]
pub struct s3d_geom_block {
    pub _unk00: *mut u16,
    pub _unk04: *mut c_void,
    pub _unk08: u32,
    pub _unk0c: u32,
    pub _unk10: u32,
}

/// s3d_geometry (engine/s3d/s3d.h), 64-bit, up to the node block (the rest is never read here).
#[repr(C)]
pub struct s3d_geometry {
    pub name: *mut u8,
    pub _unk04: i32,
    pub num_vertices: i32,
    pub vertices: *mut vector3,
    pub normals: *mut vector3,
    pub uvs: *mut c_void,
    pub vertex_dup: *mut i16,
    pub num_faces: i32,
    pub faces: *mut s3d_face,
    pub _unk24: vector3,
    pub _unk30: f32,
    pub _unk34: i32,
    pub block: s3d_geom_block,
}

/// lobj (engine/rendering/levelrender.h), 64-bit: 0x90 bytes.
#[repr(C)]
pub struct lobj {
    pub name: *mut u8,
    pub mesh: *mut s3d_geometry,
    pub flags: u32,
    pub faces: *mut c_void,
    pub lightmap_boxes: *mut c_void,
    pub pos: vector3,
    pub orient: matrix,
    pub centre: vector3,
    pub bbox_min: vector3,
    pub bbox_max: vector3,
    pub vertex_rgb: *mut u8,
    pub layers: [i8; 4],
}

/// lobj_ray (engine/rendering/levelrender.h): 0x4c bytes in both builds (the face pointer is a __ptr32).
#[repr(C)]
pub struct lobj_ray {
    pub start: vector3,
    pub dir: vector3,
    pub _unk18: f32,
    pub flags: i32,
    pub require_flags: u32,
    pub exclude_flags: u32,
    pub stop_t: f32,
    pub face: u32,
    pub min_radius: f32,
    pub local_start: vector3,
    pub local_dir: vector3,
}

/// lobj_hit (engine/rendering/levelrender.h): 0x2c bytes (face_ptr a __ptr32).
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct lobj_hit {
    pub num_hits: i32,
    pub t: f32,
    pub pos: vector3,
    pub normal: vector3,
    pub _unk20: i32,
    pub face: i32,
    pub face_ptr: u32,
}

/// One node of a geometry's tree (game/unnamed_lobj_raycast_0x4ae890.cpp's lobj_bsp_node): 12 bytes.
#[repr(C)]
pub struct lobj_bsp_node {
    pub plane: u32,
    pub d: f32,
    pub link: u32,
}

/// ix_hit (vsdk/math/ix.h).
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ix_hit {
    pub pos: vector3,
    pub t: f32,
}

/// handle_slot (game/unnamed_handleslots_0x4a3640.cpp): 0x38 bytes, no pointer.
#[repr(C)]
pub struct handle_slot {
    pub _unk00: i32,
    pub _unk04: i32,
    pub _unk08: i32,
    pub _unk0c: vector3,
    pub _unk18: i32,
    pub _unk1c: i32,
    pub _unk20: i32,
    pub _unk24: i32,
    pub _unk28: i32,
    pub active: i32,
    pub handle: i32,
    pub timer: i32,
}

/// effect_stream_entry (engine/effects/effect_stream.h), 64-bit: 0x40 bytes.
#[repr(C)]
pub struct effect_stream_entry {
    pub name: [u8; 0x2c],
    pub target: *mut c_void,
    pub pool: *mut c_void,
}

/// script_action (levelscripts/level_scripts.h), 64-bit: 0x20 bytes (the text a __ptr32).
#[repr(C)]
pub struct script_action {
    pub kind: i32,
    pub name: *const u8,
    pub text: u32,
    pub arg0c: i32,
    pub arg10: i32,
    pub flag14: u8,
    pub _pad15: [u8; 3],
}

/// script_object (levelscripts/level_scripts.h), 64-bit: 0x708 bytes.
#[repr(C)]
pub struct script_object {
    pub end_mode: i32,
    pub actions: [script_action; 54],
    pub path: *mut c_void,
    pub timer: i32,
    pub num_actions: i32,
    pub cur_action: i32,
    pub handle: i32,
    pub suspended: u8,
    pub hidden: u8,
    pub _pad: [u8; 2],
    pub trigger_level: i32,
    pub trigger: [u8; 0x20],
}

/// cutscene_saved_item (levelscripts/script_internal.h), 64-bit: 0x18 bytes.
#[repr(C)]
pub struct cutscene_saved_item {
    pub c: *mut Character,
    pub item: *mut c_void,
    pub slot: i32,
}

/// navpoint (levelscripts/level_scripts.h): 0x30 bytes, no pointer.
#[repr(C)]
pub struct navpoint {
    pub name: [u8; 0x10],
    pub heading: f32,
    pub pos: vector3,
    pub layer: i32,
    pub ground_height: f32,
    pub kind: i32,
    pub level_item: i32,
}

/// GameStateHandlers (summoner/summoner.h): three `void (*)()`.
pub type StateFn = Option<unsafe extern "C" fn()>;
#[repr(C)]
pub struct GameStateHandlers {
    pub enter: StateFn,
    pub frame: StateFn,
    pub leave: StateFn,
}

const _: () = {
    assert!(size_of::<matrix>() == 0x24);
    assert!(size_of::<s3d_face>() == 0x14 && offset_of!(s3d_face, normal) == 8);
    assert!(size_of::<s3d_geom_block>() == 0x20 && offset_of!(s3d_geom_block, _unk04) == 8);
    assert!(offset_of!(s3d_geom_block, _unk08) == 0x10);
    assert!(offset_of!(s3d_geometry, vertices) == 0x10 && offset_of!(s3d_geometry, faces) == 0x38);
    assert!(offset_of!(s3d_geometry, block) == 0x58);
    assert!(size_of::<lobj>() == 0x90 && offset_of!(lobj, mesh) == 8 && offset_of!(lobj, flags) == 0x10);
    assert!(offset_of!(lobj, pos) == 0x28 && offset_of!(lobj, orient) == 0x34);
    assert!(size_of::<lobj_ray>() == 0x4c && offset_of!(lobj_ray, _unk18) == 0x18 && offset_of!(lobj_ray, stop_t) == 0x28);
    assert!(offset_of!(lobj_ray, face) == 0x2c && offset_of!(lobj_ray, local_start) == 0x34);
    assert!(offset_of!(lobj_ray, local_dir) == 0x40);
    assert!(size_of::<lobj_hit>() == 0x2c && offset_of!(lobj_hit, normal) == 0x14 && offset_of!(lobj_hit, face_ptr) == 0x28);
    assert!(size_of::<lobj_bsp_node>() == 12);
    assert!(size_of::<ix_hit>() == 0x10);
    assert!(size_of::<handle_slot>() == 0x38 && offset_of!(handle_slot, active) == 0x2c);
    assert!(size_of::<effect_stream_entry>() == 0x40 && offset_of!(effect_stream_entry, target) == 0x30);
    assert!(size_of::<script_action>() == 0x20);
    assert!(size_of::<script_object>() == 0x708 && offset_of!(script_object, timer) == 0x6d0);
    assert!(offset_of!(script_object, num_actions) == 0x6d4 && offset_of!(script_object, cur_action) == 0x6d8);
    assert!(offset_of!(script_object, handle) == 0x6dc && offset_of!(script_object, suspended) == 0x6e0);
    assert!(size_of::<cutscene_saved_item>() == 0x18 && offset_of!(cutscene_saved_item, slot) == 0x10);
    assert!(size_of::<navpoint>() == 0x30 && offset_of!(navpoint, kind) == 0x28);
    assert!(size_of::<GameStateHandlers>() == 0x18);
};

/// container (engine/objects/objects.h), 64-bit: the stride and the offsets the module writes (GM_CONTAINER_* in
/// include/engine/rust/game_misc_rust.h, asserted in the glue).
pub const CONTAINER_SIZE: usize = 0x138;
pub const CONTAINER_TYPE: usize = 0x18;
pub const CONTAINER_POS: usize = 0x1c;
pub const CONTAINER_ORIENT: usize = 0x48;
pub const CONTAINER_OBJ_FLAGS: usize = 0x94;
pub const CONTAINER_BOUND_RADIUS: usize = 0x98;
pub const CONTAINER_NUM_ITEMS: usize = 0x128;
pub const CONTAINER_USER: usize = 0x12c;
pub const CONTAINER_MESH_ITEM_TYPE: usize = 0x130;
pub const CONTAINER_LOCK: usize = 0x134;
pub const OBJ_OBJ_FLAGS: usize = 0x94;
pub const MAX_CONTAINERS: usize = 40;
pub const OBJ_TYPE_NONE: i32 = 0;
pub const OBJ_TYPE_CONTAINER: i32 = 11;

/// Opaque C++ objects (only passed back to the shims).
pub type Character = c_void;
pub type Mempool = c_void;
pub type dialogue_action = c_void;
pub type move_info = c_void;

// Constants (asserted in the glue).
pub const GF_MULTIPLAYER: i32 = 0x2;
pub const GF_CUTSCENE: i32 = 0x20;
pub const NAVPOINT_TYPE_CUTSCENE: i32 = 1;
pub const SCRIPT_ACTION_SYNCH: i32 = 0x17;
pub const SCRIPT_ACTION_SYNCH_TELEPORT: i32 = 0x18;
pub const MP_NUM_PACKET_TYPES: i32 = 66;
pub const MP_NUM_LEVELS: i32 = 26;
pub const MP_DIFFICULTY_BIT: i32 = 26;
pub const MP_L_CMPLT: i32 = 0x3c;
pub const MP_D_CMPLT: i32 = 0x3d;
pub const MP_COM_SEQ: i32 = 0x22;
pub const MP_HEADER_SIZE: usize = 3;
pub const MP_MAX_PACKET: usize = 0x200;
pub const SKILL_BACKSTAB: u8 = 0x12;
pub const SKILL_HEAL: i32 = 0x1c;
pub const SKILL_ICE: i32 = 0x21;
pub const SKILL_FIRE: i32 = 0x20;
pub const SPECIES_JOSEPH: i32 = 0;
pub const AI_STATE_COMBAT: i32 = 3;
pub const PATH_ANY: i32 = 9999999;
pub const EFFECT_STREAM_QUEUE_SIZE: i32 = 100;
pub const EFFECT_STREAM_NAME_LEN: usize = 40;
pub const EFFECT_STREAM_BUFFER_SIZE: i32 = 0x40000;
pub const EFFECT_STREAM_IDLE: i32 = 0;
pub const EFFECT_STREAM_READING: i32 = 1;
pub const EFFECT_STREAM_ERROR: i32 = 2;
pub const EFFECT_STREAM_DONE: i32 = 3;
pub const MAX_CUTSCENE_SCRIPT_OBJECTS: usize = 32;
pub const NUM_HANDLE_SLOTS: usize = 8;

/// A NUL-terminated literal as a C string.
macro_rules! c {
    ($s:expr) => {
        concat!($s, "\0").as_ptr()
    };
}
pub(crate) use c;

extern "C" {
    // game/unnamed_gameseq_0x401000.cpp
    pub static mut gameseq_state_table: [GameStateHandlers; 15];
    pub static mut gameseq_state_cur: i32;
    pub static mut gameseq_state_prev: i32;
    pub static mut gameseq_state_next: i32;
    pub static mut gameseq_state_pending: u8;
    // game/unnamed_handleslots_0x4a3640.cpp
    pub static mut handle_slots: [handle_slot; NUM_HANDLE_SLOTS];
    pub static mut handle_slot_name_a: [u8; 0x40];
    pub static mut handle_slot_name_b: [u8; 0x40];
    pub static mut handle_slot_table: [i32; 0x40];
    pub static mut handle_slot_cd28: i32;
    pub static mut handle_slot_cd2c: i32;
    pub static mut handle_slot_name_c: [u8; 0x44];
    pub static mut handle_slot_cd74: i32;
    pub static mut handle_slot_cd78: i32;
    pub static mut handle_slot_current: i32;
    // game/unnamed_containers_0x489730.cpp (raw bytes: the objects have a vtable)
    pub static mut containers: [u8; CONTAINER_SIZE * MAX_CONTAINERS];
    // game/unnamed_cutscene_script_0x4ed050.cpp
    pub static mut cutscene_script_objects: [script_object; MAX_CUTSCENE_SCRIPT_OBJECTS];
    pub static mut cutscene_script_object_count: i32;
    pub static mut cutscene_navpoint_count: i32;
    pub static mut cutscene_time: f32;
    pub static mut cutscene_script_name: [u8; 0x24];
    // game/unnamed_effectstream_0x440400.cpp
    pub static mut effect_stream_base: i32;
    pub static mut effect_stream_buffer: [u8; 0x40000];
    pub static mut effect_stream_saved_mempool: *mut Mempool;
    pub static mut effect_stream_queue: [effect_stream_entry; 100];
    pub static mut effect_stream_state: i32;
    pub static mut effect_stream_queue_count: i32;
    pub static mut effect_stream_cur: i32;
    // game/unnamed_lobj_raycast_0x4ae890.cpp
    pub static mut lobj_last_hit_face: *mut s3d_face;
    pub static mut lobj_last_hit_index: i32;
    // other units' plain globals
    pub static mut game_flags: i32;
    pub static mut game_frozen: u8;
    pub static mut reported_frametime: f32;
    pub static mut cutscene_saved_equipment: [cutscene_saved_item; 16];
    pub static mut cutscene_saved_equipment_count: i32;
    pub static mut cur_level_index: i32;
    pub static mut level_music: i32;
    pub static mut US_open_demo: u8;

    // ---- The shims (modern/rust_game_misc.cpp) ----
    // GameTick
    pub fn game_misc_cb_repro_tick();
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_ui_core_clear_frame_flag_5bd77c")] pub fn game_misc_cb_clear_frame_flag_77c();
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_ui_core_clear_frame_flag_5bd504")] pub fn game_misc_cb_clear_frame_flag_504();
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_mem_time_FrameDone")] pub fn game_misc_cb_frame_done();
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_input_os_mouse_update")] pub fn game_misc_cb_mouse_update();
    pub fn game_misc_cb_mouse_get_pos();
    #[cfg_attr(feature = "retired_game_misc", link_name = "_Z15exp_frame_beginv")] pub fn game_misc_cb_frame_begin();
    pub fn game_misc_cb_packet_sent(t: i32) -> i32;
    pub fn game_misc_cb_packet_sent_set(t: i32, v: i32);
    pub fn game_misc_cb_multi_do_frame();
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_game_misc_effect_stream_update")] pub fn game_misc_cb_effect_stream_update() -> i32;
    pub fn game_misc_cb_packet_print(t: i32, sent: i32);
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_editor_files_editor_dialogs_free_closed")] pub fn game_misc_cb_editor_dialogs_free_closed();
    #[cfg_attr(feature = "retired_game_misc", link_name = "_Z13exp_frame_endv")] pub fn game_misc_cb_exp_frame_end();
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_level_load_FrameEnd")] pub fn game_misc_cb_frame_end();
    // GameTimer (vsdk/os/timestamp.cpp)
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_mem_time_gt_invalidate")] pub fn game_misc_cb_timer_invalidate(t: *mut i32);
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_mem_time_gt_valid")] pub fn game_misc_cb_timer_valid(t: *mut i32) -> bool;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_mem_time_gt_elapsed")] pub fn game_misc_cb_timer_elapsed(t: *mut i32) -> bool;
    // handle slots
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_game_misc_effect_stream_flush")] pub fn game_misc_cb_effect_stream_flush();
    // containers
    pub fn game_misc_cb_container_deinit(c: *mut u8);
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_engine_misc_frand_range")] pub fn game_misc_cb_frand_range(lo: f32, hi: f32) -> f32;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_item_type_find")] pub fn game_misc_cb_item_type_find(name: *const u8) -> i32;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_obj_link_new")] pub fn game_misc_cb_obj_link_new(c: *mut u8, kind: i32);
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_matrix_set_from_axis_angle")] pub fn game_misc_cb_set_from_axis_angle(m: *mut matrix, axis: *const vector3, angle: f32);
    // cutscene scripts and characters
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_character_equip_item")] pub fn game_misc_cb_character_equip_item(old1: *mut *mut c_void, old2: *mut *mut c_void, c: *mut Character, slot: i32,
                                             item: *mut c_void);
    pub fn game_misc_cb_character_unequip_slot(c: *mut Character, slot: i32) -> *mut c_void;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_item_free")] pub fn game_misc_cb_item_free(item: *mut c_void);
    pub fn game_misc_cb_living_sentinel() -> *mut Character;
    pub fn game_misc_cb_char_live_next(c: *mut Character) -> *mut Character;
    pub fn game_misc_cb_char_start_navpoint(c: *mut Character) -> *mut navpoint;
    pub fn game_misc_cb_char_type(c: *mut Character) -> i32;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_char_records_deinit")] pub fn game_misc_cb_char_deinit(c: *mut Character);
    pub fn game_misc_cb_char_cutscene_object(c: *mut Character) -> i32;
    pub fn game_misc_cb_char_set_cutscene_object(c: *mut Character, v: i32);
    pub fn game_misc_cb_char_flags(c: *mut Character) -> u32;
    pub fn game_misc_cb_char_set_flags(c: *mut Character, v: u32);
    pub fn game_misc_cb_char_ai_reset(c: *mut Character);
    pub fn game_misc_cb_char_clear_action_anims(c: *mut Character);
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_ls_common_script_entry_advance")] pub fn game_misc_cb_script_entry_advance(so: *mut script_object, c: *mut Character);
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_ls_common_script_entry_check_done")] pub fn game_misc_cb_script_entry_check_done(so: *mut script_object, c: *mut Character) -> bool;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_ls_common_script_entry_jump_to_sequence")] pub fn game_misc_cb_script_entry_jump_to_sequence(so: *mut script_object, c: *mut Character);
    pub fn game_misc_cb_cutscene_stringpool_reset();
    pub fn game_misc_cb_camera_target_cur_character();
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_living_from_handle")] pub fn game_misc_cb_living_from_handle(h: i32) -> *mut Character;
    pub fn game_misc_cb_cutscene_sequence_started() -> bool;
    // effect streamer
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_effect_mem_effects_get_num_bases")] pub fn game_misc_cb_effects_get_num_bases() -> i32;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_path_assets_effect_base_read")] pub fn game_misc_cb_effect_base_read(i: u32, a: *mut i32, b: *mut i32, c: *mut i32, d: *mut i32);
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_vfile_file_get_ext")] pub fn game_misc_cb_file_get_ext(name: *const u8) -> *const u8;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_effect_mem_effects_base_is_resident")] pub fn game_misc_cb_effects_base_is_resident(name: *const u8) -> bool;
    pub fn game_misc_cb_file_open(name: *const u8, mode: i32, path: i32) -> i32;
    pub fn game_misc_cb_file_size() -> i32;
    pub fn game_misc_cb_file_seek(pos: i32, origin: i32) -> i32;
    pub fn game_misc_cb_file_read(buf: *mut u8, len: i32, min_ver: i32, unused: i32) -> i32;
    pub fn game_misc_cb_file_is_open() -> bool;
    pub fn game_misc_cb_file_close() -> i32;
    pub fn game_misc_cb_file_async_status() -> i32;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_effect_mem_effects_find_base")] pub fn game_misc_cb_effects_find_base(name: *const u8) -> i32;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_effect_mem_effect_base_alloc_stream_buffer")] pub fn game_misc_cb_effect_base_alloc_stream_buffer(i: i32) -> *mut u8;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_effect_mem_effect_base_finish_stream")] pub fn game_misc_cb_effect_base_finish_stream(i: i32);
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_allocators_get_current_mempool")] pub fn game_misc_cb_get_current_mempool() -> *mut Mempool;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_allocators_set_current_mempool")] pub fn game_misc_cb_set_current_mempool(p: *mut Mempool);
    pub fn game_misc_cb_skeleton_read(target: *mut c_void, size: i32);
    pub fn game_misc_cb_vim_load(size: i32) -> *mut c_void;
    // level objects and the ray tests (vsdk/math/ix.cpp, the vector unit)
    pub fn game_misc_cb_lobjs() -> *mut lobj;
    pub fn game_misc_cb_num_lobjs() -> i32;
    pub fn game_misc_cb_rotated(v: *const vector3, m: *const matrix, out: *mut vector3);
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_engine_misc_ix_ray_polygon")] pub fn game_misc_cb_ix_ray_polygon(out: *mut ix_hit, p: *const vector3, d: *const vector3, q: *const vector3,
                                       n: *const vector3) -> bool;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_engine_misc_ix_point_in_polygon")] pub fn game_misc_cb_ix_point_in_polygon(p: *const vector3, n: i32, verts: *mut *mut vector3, pl: *mut vector3) -> bool;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_engine_misc_ix_sphere_polygon_plane")] pub fn game_misc_cb_ix_sphere_polygon_plane(out: *mut vector3, p0: *const vector3, d: *const vector3, r: f32,
                                                n: *const vector3, pp: *const vector3, t: *mut f32, span: *mut f32) -> bool;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_engine_misc_ix_sphere_polygon")] pub fn game_misc_cb_ix_sphere_polygon(hit: *mut vector3, p0: *const vector3, d: *const vector3, r: f32, n: i32,
                                          verts: *mut *mut vector3, t: *mut f32) -> bool;
    // level scripts
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_game_sound_music_find_by_name")] pub fn game_misc_cb_music_find_by_name(name: *const u8) -> i32;
    pub fn game_misc_cb_level_script_name() -> *const u8;
    pub fn game_misc_cb_get_flag(level: i32, name: *const u8) -> i32;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_ls_common_script_npc_set_disabled")] pub fn game_misc_cb_npc_set_disabled(name: *const u8, disabled: bool);
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_ls_common_script_npc_goto_label")] pub fn game_misc_cb_npc_goto_label(name: *const u8, label: i32);
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_ls_core_game_stage_set")] pub fn game_misc_cb_game_stage_set(stage: i32);
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_ls_common_party_set_level")] pub fn game_misc_cb_party_set_level(level: i32);
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_gameplay_party_member_join")] pub fn game_misc_cb_party_member_join(name: *const u8, level: i32, leader: bool, place: bool, idx: i32) -> *mut Character;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_item_create_by_name")] pub fn game_misc_cb_item_create_by_name(name: *const u8) -> *mut c_void;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_party_inventory_add_item")] pub fn game_misc_cb_party_inventory_add_item(item: *mut c_void, a: i32, b: i32);
    pub fn game_misc_cb_char_set_skill(c: *mut Character, skill: i32, v: i32);
    pub fn game_misc_cb_cur_character() -> *mut Character;
    pub fn game_misc_cb_char_species(c: *mut Character) -> i32;
    pub fn game_misc_cb_action_name(a: *mut dialogue_action) -> *const u8;
    // multiplayer
    pub fn game_misc_cb_mp_is_host() -> bool;
    pub fn game_misc_cb_mp_is_client() -> bool;
    pub fn game_misc_cb_mp_broadcast_packet(data: *mut u8, size: u16, skip: bool);
    pub fn game_misc_cb_mp_broadcast_packet_buffered(data: *mut u8, size: u16, skip: bool);
    pub fn game_misc_cb_multi_send_packet_buffered(data: *mut u8, size: u16, flush: bool);
    pub fn game_misc_cb_mp_player_sentinel() -> *mut c_void;
    pub fn game_misc_cb_mp_player_next(p: *mut c_void) -> *mut c_void;
    pub fn game_misc_cb_mp_player_profile_flags(p: *mut c_void) -> u32;
    pub fn game_misc_cb_mp_player_set_profile_flags(p: *mut c_void, v: u32);
    pub fn game_misc_cb_move_info_category(m: *mut move_info) -> i32;
    #[cfg_attr(feature = "retired_game_misc", link_name = "rs_goals_doors_mp_obj_from_net_handle")] pub fn game_misc_cb_mp_obj_from_net_handle(h: i32) -> *mut Character;
    pub fn game_misc_cb_ai_net_attack_target(a: *mut Character, t: *mut Character);
    pub fn game_misc_cb_ai_attack_target_sub10(a: *mut Character, t: *mut Character);
    pub fn game_misc_cb_ai_attack_target(a: *mut Character, t: *mut Character);
    pub fn game_misc_cb_ai_is_mode(c: *mut Character, mode: i32, sub: i32) -> bool;
    pub fn game_misc_cb_ai_target(c: *mut Character) -> i32;
    pub fn game_misc_cb_char_handle(c: *mut Character) -> i32;
    pub fn game_misc_cb_print_resetting(t: *mut Character, a: *mut Character);
    pub fn game_misc_cb_ai_go_idle(c: *mut Character);
    pub fn game_misc_cb_apply_net_exchange(a: *mut Character, hit: i32, variant: i32, defence: i32, skill: i32, special: bool);
    pub fn game_misc_cb_mp_forward_cur_packet_buffered(from: *mut c_void);
}
