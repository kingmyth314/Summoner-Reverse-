//! Round 12 of the parallel Rust port (2026-12-20): the table parsers of the levels (src/rust/notes/tables_levels.md).
//! Nine functions of five units:
//! - game/gameplay.cpp: `level_script_read_town_characters` (0x437a40);
//! - game/level_scripts.cpp: `events_parse_table` (0x4d39c0), `level_parse_automap_table` (0x4d4020),
//!   `script_filenames_parse_table` (0x4d6100);
//! - game/level_scripts_common.cpp: `level_items_parse_table` (0x4cb430), `level_parse_table` (0x4cb7b0),
//!   `level_script_parse_table` (0x4cd5f0);
//! - game/unnamed_cutscene_0x434900.cpp: `cutscene_parse_table` (0x4355e0);
//! - game/unnamed_worldmap_automap_0x42f1e0.cpp: `automap_labels_parse_table` (0x42fd40).
//!
//! Each `rs_tables_levels_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double`, FIXED_BUILD and EXPERIMENTAL_BUILD):
//! - The parser owns its `TextFile` (and `level_parse_table` its `File`) without a C++ frame, through helper_a's frame
//!   object device (`file_objects_TextFile_ctor` / `_dtor` / `_Open` / `_Checksum`, `file_objects_File_ctor` /
//!   `_dtor`): each function is an inner body taking the object, and a thin outer wrapper constructs it, calls the body
//!   and destroys it, so every return path destroys in the original's order (TextFile, then File). The parse members
//!   (Accept, Expect, ParseString ...) are parse_strings' C++ members, reached through this module's shims.
//! - The `File` the C++ of `level_script_parse_table` constructs and never uses is constructed and destroyed too.
//!   The two `sprintf`s of `level_items_parse_table` whose text is never shown and the pool-usage `sprintf` of
//!   `level_script_parse_table` are not made (that one's `GetLength()` call is made).
//! - Every table write is a raw-pointer write off the C++ symbol with the C++ address arithmetic, so a table the
//!   original does not bound (level_effects, level_items, lc_entries, a quest's steps, the cutscene lists,
//!   events_int_pool, the town seen[] table) is overrun the same way; each such case is counted (C_EV_*).
//! - Floats: `ParseFloat` returns a float; `(ubyte)(x * 255.0f)` is a double product truncated by cvttsd2si
//!   (`cvtt`), then the low byte; `(ubyte)f` is cvtt of the float, then the low byte (Rust's `as u8` would saturate).
//! - The C runtime (sprintf, sscanf, atoi, _stricmp, _strnicmp, tolower, strlen, strcpy, strcat) is called, not
//!   rewritten.
//!
//! All data stays C++'s; the records are reached through the 64-bit offsets below, which
//! engine/rust/tables_levels_rust.h asserts with `static_assert`.

#![allow(non_upper_case_globals, non_snake_case, dead_code, clippy::missing_safety_doc)]

// ---- The counters: the 9 functions in address order (the glue's fn_names follow it), then events ----------------
pub const C_AUTOMAP_LABELS_PARSE_TABLE: usize = 0;
pub const C_CUTSCENE_PARSE_TABLE: usize = 1;
pub const C_LEVEL_SCRIPT_READ_TOWN_CHARACTERS: usize = 2;
pub const C_LEVEL_ITEMS_PARSE_TABLE: usize = 3;
pub const C_LEVEL_PARSE_TABLE: usize = 4;
pub const C_LEVEL_SCRIPT_PARSE_TABLE: usize = 5;
pub const C_EVENTS_PARSE_TABLE: usize = 6;
pub const C_LEVEL_PARSE_AUTOMAP_TABLE: usize = 7;
pub const C_SCRIPT_FILENAMES_PARSE_TABLE: usize = 8;
pub const C_FN_COUNT: usize = 9;
/// A table written past its size: level_effects (10), level_items (32), lc_entries (50), the town characters' seen[]
/// (256), a cutscene's effects (2), shot effects (10), minitracks (4), fogs (16), fades (16), cutscene_entries (85),
/// events_int_pool (0x1000 ints), level_layer_maps / level_layer_automap_index outside 0..9 / 0..39.
pub const C_EV_TABLE_OVER: usize = 9;
/// events_parse_table with quest_table full (200): the C++ writes through q == NULL (a crash); the Rust does the same.
pub const C_EV_QUEST_FULL: usize = 10;
/// A quest step stored at index 12 or more (into the next record).
pub const C_EV_STEPS_OVER: usize = 11;
/// level_items_parse_table: an unknown $Item: (li->type keeps its old value) or a +Key: not in item_types
/// (level_script_parse_table stores &item_types[-1]).
pub const C_EV_ITEM_UNKNOWN: usize = 12;
/// level_script_parse_table: a $Door: name no lobj has (the last lobj is used, NULL when there are none).
pub const C_EV_DOOR_NO_LOBJ: usize = 13;
/// cutscene_parse_table: ReadLine wrote nothing (end of file or a line of 0x100 characters); the settled ln.
pub const C_EV_READLINE_FAIL: usize = 14;
pub const C_COUNT: usize = 15;

/// The fog colour clamp of level_parse_table's "+Color:" (0..255).
#[inline]
pub fn clamp_255(v: i32) -> i32 {
    if v < 0 {
        0
    } else if v > 255 {
        255
    } else {
        v
    }
}

/// `(ubyte)f`: cvttsd2si of the float, the low byte (0 for out of range, as x86's integer indefinite).
#[inline]
pub fn ubyte_of(f: f64) -> u8 {
    crate::glue::cvtt(f) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clamp() {
        assert_eq!(clamp_255(-5), 0);
        assert_eq!(clamp_255(300), 255);
        assert_eq!(clamp_255(17), 17);
    }
    #[test]
    fn ubyte() {
        assert_eq!(ubyte_of(0.5f32 as f64 * 255.0), 127);
        assert_eq!(ubyte_of(300.0), 44);          // 300 & 0xff, where `as u8` would give 255
        assert_eq!(ubyte_of(-1.0), 255);
        assert_eq!(ubyte_of(1e20), 0);            // integer indefinite 0x80000000
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::*;
    use core::ffi::{c_char, c_int, c_void};
    use core::mem::MaybeUninit;
    use core::ptr::{addr_of_mut, null_mut};

    rs_counters!(rs_tables_levels_counters, TablesLevelsCounters, C_COUNT);

    type P = *mut u8;

    // ---- Sizes and offsets of the 64-bit build (engine/rust/tables_levels_rust.h asserts the same numbers) ------
    pub const TEXTFILE_SIZE: usize = 0x58;
    pub const FILE_SIZE: usize = 0x118;
    pub const NUM_LEVEL_SCRIPTS: i32 = 51;
    pub const SAVEGAME_NUM_SLOTS: i32 = 7;
    pub const MAX_QUESTS: i32 = 200;
    pub const MAX_QUEST_STEPS: u8 = 12;
    pub const MAX_LEVEL_EFFECTS: i32 = 10;
    pub const MAX_LEVEL_ITEMS: i32 = 32;
    pub const MAX_LC_ENTRIES: i32 = 50;
    pub const MAX_CUTSCENES: i32 = 85;
    pub const CUTSCENE_POOL_SIZE: c_int = 0x9800;
    pub const EVENTS_INT_POOL_BYTES: i32 = 0x4000;
    pub const PATH_ANY: c_int = 0x98967f;
    pub const CUTSCENE_FLAG_NOABORT: u16 = 1;
    pub const CUTSCENE_FLAG_HIDEUNSCRIPTED: u16 = 2;

    // level_info_block (level_info): the names, the automap layers
    pub const LI_FILENAME: usize = 0x0;
    pub const LI_SCRIPT_NAME: usize = 0x20;
    pub const LI_NUM_LAYERS: usize = 0x8c;
    pub const LI_LAYER_MAPS: usize = 0x90;
    pub const LI_LAYER_AUTOMAP_INDEX: usize = 0xb8;
    pub const LAYER_MAPS_COUNT: usize = 10;
    pub const LAYER_AUTOMAP_COUNT: usize = 40;
    // level_script_info
    pub const LS_SIZE: usize = 0x78;
    pub const LS_NAME: usize = 0x0;
    pub const LS_NUM_FLAGS: usize = 0x48;
    pub const LS_FLAG_HASHES: usize = 0x50;
    pub const LS_AUTOMAP_LAYERS: usize = 0x58;
    pub const LS_NUM_INTS: usize = 0x5c;
    pub const LS_INT_HASHES: usize = 0x60;
    pub const LS_NUM_FLOATS: usize = 0x68;
    pub const LS_FLOAT_HASHES: usize = 0x70;
    // quest_info
    pub const Q_SIZE: usize = 0xd8;
    pub const Q_NAME: usize = 0x0;
    pub const Q_SIDE_QUEST: usize = 0x8;
    pub const Q_STEPS: usize = 0x10;
    pub const Q_STEP_SIZE: usize = 0x10;
    pub const Q_STEP_TEXT: usize = 0x0;
    pub const Q_STEP_FLAG_HASH: usize = 0x8;
    pub const Q_NUM_STEPS: usize = 0xd0;
    pub const Q_INVALIDATE_STEP: usize = 0xd1;
    // conversation_save_info through CONVERSATION_SAVE_INFO: &conversation_save_table[(level * 7 + slot) * 4] of a
    // void * table (32 bytes apart)
    pub const CSI_STRIDE: usize = 0x20;
    pub const CSI_NAME: usize = 0x0;
    pub const CSI_NUM_SPEAKERS: usize = 0x8;
    pub const CSI_NUM_TOPICS: usize = 0xc;
    pub const CSI_LEVEL_CAP: usize = 0x10;
    // level_item_rec
    pub const LI_REC_SIZE: usize = 0x80;
    pub const LIR_NAME: usize = 0x0;
    pub const LIR_SCRIPT: usize = 0x20;
    pub const LIR_TYPE: usize = 0x40;
    pub const LIR_COUNT: usize = 0x48;
    pub const LIR_NAVPOINT: usize = 0x50;
    pub const LIR_FLAG_LEVEL: usize = 0x58;
    pub const LIR_FLAG: usize = 0x5c;
    // navpoint
    pub const NP_NAME: usize = 0x0;
    pub const NP_LAYER: usize = 0x20;
    pub const NP_LEVEL_ITEM: usize = 0x2c;
    // ItemType, char_info, obj
    pub const IT_SIZE: usize = 0x148;
    pub const IT_NAME: usize = 0x0;
    pub const CI_SIZE: usize = 0x488;
    pub const CI_ALT_PARENT: usize = 0x320;
    pub const OBJ_OBJ_FLAGS: usize = 0x94;
    // level_effect
    pub const LE_SIZE: usize = 0x28;
    pub const LE_NAME: usize = 0x0;
    pub const LE_HANDLE: usize = 0x20;
    pub const LE_FLAG: usize = 0x24;
    // lobj, door_info, sound_ref
    pub const LOBJ_SIZE: usize = 0x90;
    pub const LOBJ_NAME: usize = 0x0;
    pub const LOBJ_POS: usize = 0x28;
    pub const LOBJ_ORIENT: usize = 0x34;
    pub const DOOR_SIZE: usize = 0x98;
    pub const DOOR_CLOSED_POS: usize = 0xc;
    pub const DOOR_CLOSED_ORIENT: usize = 0x18;
    pub const DOOR_OPEN_POS: usize = 0x28;
    pub const DOOR_OPEN_ORIENT: usize = 0x34;
    pub const DOOR_STATE: usize = 0x54;
    pub const DOOR_LOCK: usize = 0x58;
    /// `ItemType *PTR32 key`: four bytes (the pointer's low half, zero-extended when read).
    pub const DOOR_KEY: usize = 0x5c;
    pub const DOOR_OPEN_SOUND: usize = 0x60;
    pub const DOOR_CLOSE_SOUND: usize = 0x70;
    pub const SR_NAME: usize = 0x0;
    pub const SR_HANDLE: usize = 0x8;
    pub const SR_PARAMS: usize = 0xc;
    // lc_entry
    pub const LC_SIZE: usize = 0x110;
    pub const LC_OBJECT: usize = 0x0;
    pub const LC_NAME: usize = 0x8;
    pub const LC_FLAGS: usize = 0x108;
    pub const LC_GOLD: usize = 0x10c;
    // cutscene_entry and its records
    pub const CE_SIZE: usize = 0x280;
    pub const CE_NAME: usize = 0x0;
    pub const CE_FLAGS: usize = 0x8;
    pub const CE_LEVEL: usize = 0x10;
    pub const CE_SCRIPT: usize = 0x18;
    pub const CE_NUM_CAMERAS: usize = 0x20;
    pub const CE_CAMERAS: usize = 0x28;
    pub const CE_NUM_EFFECTS: usize = 0x48;
    pub const CE_EFFECTS: usize = 0x50;
    pub const CE_NUM_SHOT_EFFECTS: usize = 0x60;
    pub const CE_SHOT_EFFECTS: usize = 0x68;
    pub const CE_SOUNDTRACK: usize = 0xb8;
    pub const CE_NUM_MINITRACKS: usize = 0xc0;
    pub const CE_MINITRACKS: usize = 0xc8;
    pub const CE_NUM_FOGS: usize = 0xe8;
    pub const CE_FOGS: usize = 0xf0;
    pub const CE_NUM_VISSETS: usize = 0x170;
    pub const CE_NUM_FADES: usize = 0x1f8;
    pub const CE_FADES: usize = 0x200;
    pub const CE_MAX_CAMERAS: i16 = 4;
    pub const CE_MAX_EFFECTS: i16 = 2;
    pub const CE_MAX_SHOT_EFFECTS: i16 = 10;
    pub const CE_MAX_MINITRACKS: i16 = 4;
    pub const CE_MAX_FOGS: i16 = 16;
    pub const CE_MAX_FADES: i16 = 16;
    pub const CEF_SIZE: usize = 0x10; // cutscene_effect {name, character}
    pub const CEF_NAME: usize = 0x0;
    pub const CEF_CHARACTER: usize = 0x8;
    pub const CSE_SIZE: usize = 0x20; // cutscene_shot_effect
    pub const CSE_NAME: usize = 0x0;
    pub const CSE_SHOT: usize = 0x8;
    pub const CSE_CHARACTER: usize = 0x10;
    pub const CSE_LENGTH: usize = 0x18;
    pub const CMT_SIZE: usize = 0x10; // cutscene_minitrack
    pub const CMT_NAME: usize = 0x0;
    pub const CMT_SHOT: usize = 0x8;
    pub const CFOG_SIZE: usize = 0xc; // cutscene_fog
    pub const CFOG_NEAR: usize = 0x0;
    pub const CFOG_FAR: usize = 0x4;
    pub const CFOG_SHOT: usize = 0x8;
    pub const CFADE_SIZE: usize = 0x10; // cutscene_fade
    pub const CFADE_FADE_OUT: usize = 0x0;
    pub const CFADE_TIME: usize = 0x4;
    pub const CFADE_LENGTH: usize = 0x8;
    pub const CFADE_SHOT: usize = 0xc;
    // automap_label
    pub const AL_SIZE: usize = 0x30;
    pub const AL_TYPE: usize = 0x0;
    pub const AL_X: usize = 0x4;
    pub const AL_Z: usize = 0x8;
    pub const AL_LAYER: usize = 0xc;
    pub const AL_TEXT: usize = 0x10;
    pub const AUTOMAP_MAX_LABELS: i32 = 32;

    /// The storage of a C++ TextFile (helper_a's device: never moved once constructed).
    #[repr(C, align(8))]
    pub struct TextFileStore(pub [u8; TEXTFILE_SIZE]);
    /// The storage of a C++ File.
    #[repr(C, align(8))]
    pub struct FileStore(pub [u8; FILE_SIZE]);
    /// TextFilePosition {int line; char *cursor;}
    #[repr(C)]
    pub struct TfPos {
        pub line: c_int,
        pub cursor: *mut c_char,
    }
    const _: () = assert!(core::mem::size_of::<TfPos>() == 0x10);

    extern "C" {
        // helper_a's frame objects (device 1); the cutscene pool through NoRlsAllocPool's members (this glue)
        fn file_objects_TextFile_ctor(p: *mut TextFileStore);
        fn file_objects_TextFile_dtor(p: *mut TextFileStore);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_file_objects_TextFile_Open")] fn file_objects_TextFile_Open(p: *mut TextFileStore, name: *const c_char, path_id: c_int) -> c_int;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_file_objects_TextFile_Checksum")] fn file_objects_TextFile_Checksum(p: *mut TextFileStore) -> u32;
        fn file_objects_File_ctor(p: *mut FileStore);
        fn file_objects_File_dtor(p: *mut FileStore);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_allocators_NoRlsAllocPool_Init")] fn tables_levels_cb_pool_init(p: P, buf: *mut c_void, size: c_int);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_allocators_NoRlsAllocPool_Alloc")] fn tables_levels_cb_pool_alloc(p: P, size: c_int) -> *mut c_void;

        // TextFile's parse members (parse_strings' C++), File::find (vfile's C++): this module's glue
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_parse_strings_Accept")] fn tables_levels_cb_tf_accept(tf: *mut TextFileStore, s: *const c_char) -> bool;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_parse_strings_Peek")] fn tables_levels_cb_tf_peek(tf: *mut TextFileStore, s: *const c_char) -> bool;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_parse_strings_Expect")] fn tables_levels_cb_tf_expect(tf: *mut TextFileStore, s: *const c_char);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_parse_strings_ParseString")] fn tables_levels_cb_tf_parse_string(tf: *mut TextFileStore, dest: *mut c_char, size: c_int, open: c_char, close: c_char) -> c_int;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_parse_strings_ParseInt")] fn tables_levels_cb_tf_parse_int(tf: *mut TextFileStore) -> c_int;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_parse_strings_ParseFloat")] fn tables_levels_cb_tf_parse_float(tf: *mut TextFileStore) -> f32;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_parse_strings_ParseTypeString")] fn tables_levels_cb_tf_parse_type_string(tf: *mut TextFileStore, types: *const *const c_char, count: c_int) -> c_int;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_parse_strings_SkipTo")] fn tables_levels_cb_tf_skip_to(tf: *mut TextFileStore, s: *const c_char, stop: *const c_char) -> bool;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_parse_strings_SkipPast")] fn tables_levels_cb_tf_skip_past(tf: *mut TextFileStore, s: *const c_char, stop: *const c_char) -> bool;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_parse_strings_Rewind")] fn tables_levels_cb_tf_rewind(tf: *mut TextFileStore);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_parse_strings_Close")] fn tables_levels_cb_tf_close(tf: *mut TextFileStore);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_parse_strings_GetPosition")] fn tables_levels_cb_tf_get_position(tf: *mut TextFileStore, pos: *mut TfPos);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_parse_strings_SetPosition")] fn tables_levels_cb_tf_set_position(tf: *mut TextFileStore, pos: *mut TfPos);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_parse_strings_ReadLine")] fn tables_levels_cb_tf_read_line(tf: *mut TextFileStore, dest: *mut c_char, size: c_int) -> bool;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_vfile_File_find")] fn tables_levels_cb_file_find(f: *mut FileStore, name: *const c_char, path_id: c_int) -> bool;

        // the rest of the game (C++ names through the glue)
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_mem_time_DebugError")] fn tables_levels_cb_debug_error(file: *const c_char, line: c_int, msg: *const c_char);
        fn tables_levels_cb_fixed_build() -> bool;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_characterinfo_charinfo_find_by_name")] fn tables_levels_cb_charinfo_find_by_name(name: *const c_char) -> c_int;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_localize_get_language_name")] fn tables_levels_cb_localize_get_language_name() -> *const c_char;
        fn tables_levels_cb_localize_remap_charset(text: *mut c_char, to_font: c_int);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_ls_core_level_script_find")] fn tables_levels_cb_level_script_find(name: *const c_char) -> c_int;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_ls_core_name_hash_nocase")] fn tables_levels_cb_name_hash_nocase(name: *const c_char) -> c_int;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_ls_core_level_script_flag_hash_known")] fn tables_levels_cb_flag_hash_known(hash: u32) -> c_int;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_ls_core_level_script_int_hash_known")] fn tables_levels_cb_int_hash_known(hash: u32) -> c_int;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_files_sp_reset")] fn tables_levels_cb_stringpool_reset(pool: P);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_files_sp_add_unique")] fn tables_levels_cb_stringpool_add_unique(pool: P, s: *const c_char) -> *const c_char;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_files_sp_get_length")] fn tables_levels_cb_stringpool_get_length(pool: P) -> c_int;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_item_type_find")] fn tables_levels_cb_item_type_find(name: *const c_char) -> c_int;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_ls_common_navpoint_find")] fn tables_levels_cb_navpoint_find(name: *const c_char) -> P;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_ls_common_navpoint_get_position")] fn tables_levels_cb_navpoint_get_position(name: *const c_char, pos: *mut f32, orient: *mut f32) -> bool;
        fn tables_levels_cb_sg_level_item_has(name: *const c_char) -> c_int;
        fn tables_levels_cb_sg_get_flag(level: c_int, name: *const c_char) -> c_int;
        fn tables_levels_cb_sg_level_item_add(name: *const c_char) -> c_int;
        fn tables_levels_cb_sg_two_stage_get(open: *mut bool, locked: *mut bool, lobj: P);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_item_create_by_name")] fn tables_levels_cb_item_create_by_name(name: *const c_char) -> P;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_level_item_spawn")] fn tables_levels_cb_level_item_spawn(item: P, pos: *const f32, orient: *const f32, count: c_int, index: c_int, layer: c_int) -> P;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_ls_common_level_parse_ambient")] fn tables_levels_cb_level_parse_ambient(tf: *mut TextFileStore);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_ls_common_level_parse_trigger")] fn tables_levels_cb_level_parse_trigger(tf: *mut TextFileStore);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_ls_common_level_parse_shopkeeper")] fn tables_levels_cb_level_parse_shopkeeper(tf: *mut TextFileStore);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_bitmaps_load")] fn tables_levels_cb_bm_load(name: *const c_char, a: c_int, b: c_int) -> c_int;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_render_scene_fog_set_color")] fn tables_levels_cb_fog_set_color(r: c_int, g: c_int, b: c_int);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_render_scene_fog_set_layer")] fn tables_levels_cb_fog_set_layer(layer: c_int, a: f32, b: f32, r: c_int, g: c_int, bl: c_int);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_render_scene_fog_layer_set_snow")] fn tables_levels_cb_fog_layer_set_snow(layer: c_int, snow: bool);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_render_scene_fog_set_level_default")] fn tables_levels_cb_fog_set_level_default(a: f32, b: f32);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_render_scene_fog_restore_level_default")] fn tables_levels_cb_fog_restore_level_default();
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_render_scene_char_fog_set")] fn tables_levels_cb_char_fog_set(near_dist: f32, far_dist: f32);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_render_scene_char_fog_disable")] fn tables_levels_cb_char_fog_disable();
        #[cfg_attr(feature = "retired_tables_levels", link_name = "_Z23snd_set_eax_environmentPKc")] fn tables_levels_cb_snd_set_eax_environment(name: *const c_char);
        fn tables_levels_cb_file_make_path(path_id: c_int, name: *const c_char, out: *mut c_char);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "_Z14eax_load_propsPKc")] fn tables_levels_cb_eax_load_props(path: *const c_char) -> c_int;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "_Z16exp_level_reverbPKc")] fn tables_levels_cb_exp_level_reverb(name: *const c_char);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_console_saves_level_create_world_effects")] fn tables_levels_cb_level_create_world_effects();
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_ls_common_script_parse_navpoints")] fn tables_levels_cb_script_parse_navpoints(tf: *mut TextFileStore);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_ls_common_script_parse_objects")] fn tables_levels_cb_script_parse_objects(tf: *mut TextFileStore, level: bool);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_ls_common_str_copy_append_32")] fn tables_levels_cb_str_copy_append_32(out: *mut c_char, base: *const c_char, suffix: *const c_char);
        fn tables_levels_cb_num_lobjs() -> c_int;
        fn tables_levels_cb_lobjs() -> P;
        fn tables_levels_cb_num_doors() -> c_int;
        fn tables_levels_cb_doors() -> P;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_goals_doors_door_from_lobj")] fn tables_levels_cb_door_from_lobj(l: P) -> P;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_vq_q_to_matrix_b")] fn tables_levels_cb_quat_to_matrix_b(q: *const f32, out: *mut f32);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_goals_doors_lobj_find_by_name")] fn tables_levels_cb_lobj_find_by_name(name: *const c_char) -> c_int;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_goals_doors_lobj_from_index")] fn tables_levels_cb_lobj_from_index(index: c_int) -> P;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_game_sound_sound_ref_load")] fn tables_levels_cb_sound_ref_load(r: P, load: bool);
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_automap_labels_clear")] fn tables_levels_cb_automap_labels_clear();
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_automap_label_alloc")] fn tables_levels_cb_automap_label_alloc() -> c_int;
        #[cfg_attr(feature = "retired_tables_levels", link_name = "rs_cutscene_parse_visset")] fn tables_levels_cb_cutscene_parse_visset(e: P, tf: *mut TextFileStore) -> c_int;

        // the C runtime
        fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
        fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
        fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
        fn tolower(c: c_int) -> c_int;
        fn strlen(s: *const c_char) -> usize;
        fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
        fn strcat(d: *mut c_char, s: *const c_char) -> *mut c_char;
        fn strncpy(d: *mut c_char, s: *const c_char, n: usize) -> *mut c_char;
        fn memset(d: *mut c_void, c: c_int, n: usize) -> *mut c_void;

        // C++ data (plain names: the Itanium ABI does not mangle namespace-scope variables)
        static mut game_flags: c_int;
        static path_tables: c_int;
        static path_tables_levels: c_int;
        static path_scripts: c_int;
        static path_internal_copy: c_int;
        static mut level_info: u8;
        static mut cur_level_index: c_int;
        static mut level_is_town: bool;
        static mut script_object_count: c_int;
        static mut lc_entries: u8;
        static mut lc_entry_count: c_int;
        static mut level_items: u8;
        static mut level_item_count: c_int;
        static mut level_script_restarting: bool;
        static mut Dont_load_fx: bool;
        static mut level_effects: u8;
        static mut level_effect_count: c_int;
        static mut level_fog_near: f32;
        static mut level_fog_far: f32;
        static mut level_script_table: u8;
        static mut events_int_pool: u8;
        static mut events_int_pool_offset: c_int;
        static mut events_tbl_checksum: u32;
        static mut Script_filenames_tbl_checksum: u32;
        static mut quest_table: u8;
        static mut quest_count: c_int;
        static mut events_string_pool: u8;
        static mut script_filenames_string_pool: u8;
        static mut level_script_stringpool: u8;
        static mut conversation_save_table: u8;
        static mut item_types: u8;
        static mut char_infos: u8;
        static mut cutscene_entries: u8;
        static mut cutscene_num_entries: c_int;
        static mut cutscene_alloc_pool: u8;
        static mut cutscene_pool_buffer: u8;
        static mut automap_labels: u8;
        static mut automap_corners_found: c_int;
        static automap_label_type_names: [*const c_char; 2];
    }
    use crate::glue::cfmt::{atoi, sprintf, sscanf};

    // ---- helpers --------------------------------------------------------------------------------------------------
    #[inline(always)]
    fn cs(b: &'static [u8]) -> *const c_char {
        b.as_ptr() as *const c_char
    }
    const Q: c_char = b'"' as c_char;
    #[inline(always)]
    unsafe fn wr<T>(p: P, off: usize, v: T) {
        (p.wrapping_add(off) as *mut T).write_unaligned(v)
    }
    #[inline(always)]
    unsafe fn rd<T: Copy>(p: P, off: usize) -> T {
        (p.wrapping_add(off) as *const T).read_unaligned()
    }
    #[inline(always)]
    unsafe fn elem(base: P, i: i64, size: usize) -> P {
        base.wrapping_offset(i as isize * size as isize)
    }
    #[inline(always)]
    unsafe fn li() -> P {
        addr_of_mut!(level_info)
    }
    #[inline(always)]
    unsafe fn level_script_name() -> *const c_char {
        li().add(LI_SCRIPT_NAME) as *const c_char
    }
    #[inline(always)]
    unsafe fn level_filename() -> *const c_char {
        li().add(LI_FILENAME) as *const c_char
    }
    #[inline(always)]
    unsafe fn ls_entry(i: i32) -> P {
        elem(addr_of_mut!(level_script_table), i as i64, LS_SIZE)
    }
    #[inline(always)]
    unsafe fn csi(level: i32, slot: i32) -> P {
        elem(addr_of_mut!(conversation_save_table), (level * 7 + slot) as i64, CSI_STRIDE)
    }
    #[inline(always)]
    unsafe fn over(cond: bool) {
        if cond {
            count(C_EV_TABLE_OVER);
        }
    }
    /// Copies the C string `src` with its NUL into `dst` (strcpy: no bound, as the C++).
    #[inline(always)]
    unsafe fn copy_str(dst: P, src: *const c_char) {
        strcpy(dst as *mut c_char, src);
    }
    /// `(char *)pool.Alloc(strlen(s) + 1)`, then strcpy into it (the cutscene parser's strings).
    unsafe fn pool_strdup(s: *const c_char) -> *mut c_char {
        let p = tables_levels_cb_pool_alloc(addr_of_mut!(cutscene_alloc_pool), (strlen(s) + 1) as c_int) as *mut c_char;
        strcpy(p, s);
        p
    }
    unsafe fn pool_alloc(size: usize) -> P {
        tables_levels_cb_pool_alloc(addr_of_mut!(cutscene_alloc_pool), size as c_int) as P
    }

    const LEVEL_SCRIPTS_COMMON_FILE: &[u8] = b"D:\\projects\\Summoner\\pccode\\levelscripts\\Scripts\\level_scripts_common.cpp\0";
    /// VSDK_ERROR: `for (;;) DebugError(file, line, msg)`.
    unsafe fn vsdk_error(line: c_int, msg: &'static [u8]) -> ! {
        loop {
            tables_levels_cb_debug_error(cs(LEVEL_SCRIPTS_COMMON_FILE), line, cs(msg));
        }
    }

    // A TextFile owned by the Rust: constructed by the wrapper, destroyed by it after the body returns.
    macro_rules! with_textfile {
        (|$tf:ident| $body:expr) => {{
            let mut store = MaybeUninit::<TextFileStore>::uninit();
            let $tf = store.as_mut_ptr();
            file_objects_TextFile_ctor($tf);
            let r = $body;
            file_objects_TextFile_dtor($tf);
            r
        }};
    }

    // ---- 0x42fd40 automap_labels_parse_table ----------------------------------------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_tables_levels_automap_labels_parse_table() {
        count(C_AUTOMAP_LABELS_PARSE_TABLE);
        with_textfile!(|tf| automap_labels_body(tf))
    }
    unsafe fn automap_labels_body(tf: *mut TextFileStore) {
        let mut buf = [0 as c_char; 0x100];
        if cur_level_index == -1 {
            return;
        }
        if automap_corners_found == 0 {
            return;
        }
        tables_levels_cb_automap_labels_clear();
        if file_objects_TextFile_Open(tf, cs(b"automap_labels.tbl\0"), PATH_ANY) != 0 {
            return;
        }
        sprintf!(buf.as_mut_ptr(), cs(b"#Script: \"%s\"\0"), level_script_name());
        if tables_levels_cb_tf_skip_past(tf, buf.as_ptr(), cs(b"#End\0")) {
            while tables_levels_cb_tf_accept(tf, cs(b"$Label:\0")) {
                let index = tables_levels_cb_automap_label_alloc();
                if index < 0 {
                    break;
                }
                over(index >= AUTOMAP_MAX_LABELS);
                let lab = elem(addr_of_mut!(automap_labels), index as i64, AL_SIZE);
                tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x100, Q, Q);
                if (strlen(buf.as_ptr()) as c_int) <= 0x1f {
                    copy_str(lab.add(AL_TEXT), buf.as_ptr());
                } else {
                    strncpy(lab.add(AL_TEXT) as *mut c_char, buf.as_ptr(), 0x1f);
                    wr::<u8>(lab, AL_TEXT + 0x1f, 0);
                }
                tables_levels_cb_tf_expect(tf, cs(b"$Type:\0"));
                let t = tables_levels_cb_tf_parse_type_string(tf, automap_label_type_names.as_ptr(), 2);
                wr::<c_int>(lab, AL_TYPE, t);
                tables_levels_cb_tf_expect(tf, cs(b"$Pos:\0"));
                let x = tables_levels_cb_tf_parse_float(tf);
                wr::<f32>(lab, AL_X, x);
                tables_levels_cb_tf_expect(tf, cs(b",\0"));
                let z = tables_levels_cb_tf_parse_float(tf);
                wr::<f32>(lab, AL_Z, z);
                tables_levels_cb_tf_expect(tf, cs(b"$Layer:\0"));
                let l = tables_levels_cb_tf_parse_int(tf);
                wr::<c_int>(lab, AL_LAYER, l);
            }
        }
        tables_levels_cb_tf_close(tf);
    }

    // ---- 0x4355e0 cutscene_parse_table ----------------------------------------------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_tables_levels_cutscene_parse_table() {
        count(C_CUTSCENE_PARSE_TABLE);
        with_textfile!(|tf| cutscene_body(tf))
    }
    unsafe fn cutscene_body(tbl: *mut TextFileStore) {
        let mut buf2 = [0 as c_char; 0x100];
        // settled: the C++ under RUST_TABLES_LEVELS / SETTLE_UNINIT starts with ln[0] = '\0' (C_EV_READLINE_FAIL)
        let mut ln = [0 as c_char; 0x100];
        let mut shot_num: c_int = 0;
        let mut length: i16 = 0;
        tables_levels_cb_pool_init(addr_of_mut!(cutscene_alloc_pool), addr_of_mut!(cutscene_pool_buffer) as *mut c_void, CUTSCENE_POOL_SIZE);
        cutscene_num_entries = 0;
        file_objects_TextFile_Open(tbl, cs(b"cutscene.tbl\0"), path_tables);
        tables_levels_cb_tf_expect(tbl, cs(b"#Cutscene Table\0"));
        while tables_levels_cb_tf_accept(tbl, cs(b"$Cutscene:\0")) {
            over(cutscene_num_entries >= MAX_CUTSCENES);
            let ent = elem(addr_of_mut!(cutscene_entries), cutscene_num_entries as i64, CE_SIZE);
            tables_levels_cb_tf_parse_string(tbl, buf2.as_mut_ptr(), 0x100, Q, Q);
            wr(ent, CE_NAME, pool_strdup(buf2.as_ptr()));
            wr::<u16>(ent, CE_FLAGS, 0);
            loop {
                if tables_levels_cb_tf_accept(tbl, cs(b"+NoAbort\0")) {
                    wr::<u16>(ent, CE_FLAGS, rd::<u16>(ent, CE_FLAGS) | CUTSCENE_FLAG_NOABORT);
                } else if tables_levels_cb_tf_accept(tbl, cs(b"+HideUnscripted\0")) {
                    wr::<u16>(ent, CE_FLAGS, rd::<u16>(ent, CE_FLAGS) | CUTSCENE_FLAG_HIDEUNSCRIPTED);
                } else {
                    break;
                }
            }
            tables_levels_cb_tf_expect(tbl, cs(b"$Level:\0"));
            tables_levels_cb_tf_parse_string(tbl, buf2.as_mut_ptr(), 0x100, Q, Q);
            wr(ent, CE_LEVEL, pool_strdup(buf2.as_ptr()));
            if tables_levels_cb_tf_accept(tbl, cs(b"$Script:\0")) {
                tables_levels_cb_tf_parse_string(tbl, buf2.as_mut_ptr(), 0x100, Q, Q);
                wr(ent, CE_SCRIPT, pool_strdup(buf2.as_ptr()));
            } else {
                wr(ent, CE_SCRIPT, rd::<*mut c_char>(ent, CE_LEVEL));
            }
            wr::<i16>(ent, CE_NUM_CAMERAS, 0);
            while tables_levels_cb_tf_accept(tbl, cs(b"$Camera:\0")) {
                tables_levels_cb_tf_parse_string(tbl, buf2.as_mut_ptr(), 0x100, Q, Q);
                let n = rd::<i16>(ent, CE_NUM_CAMERAS);
                over(n >= CE_MAX_CAMERAS || n < 0);
                wr(ent, CE_CAMERAS.wrapping_add((8 * n as isize) as usize), pool_strdup(buf2.as_ptr()));
                wr::<i16>(ent, CE_NUM_CAMERAS, n.wrapping_add(1));
            }
            loop {
                let char_name: *mut c_char;
                if tables_levels_cb_tf_accept(tbl, cs(b"$Animation:\0")) {
                    char_name = null_mut();
                } else if tables_levels_cb_tf_accept(tbl, cs(b"$Character Animation:\0")) {
                    tables_levels_cb_tf_parse_string(tbl, buf2.as_mut_ptr(), 0x100, Q, Q);
                    char_name = pool_strdup(buf2.as_ptr());
                } else {
                    break;
                }
                tables_levels_cb_tf_parse_string(tbl, buf2.as_mut_ptr(), 0x100, Q, Q);
                let effect = pool_strdup(buf2.as_ptr());
                if !tables_levels_cb_tf_read_line(tbl, ln.as_mut_ptr(), 0x100) {
                    count(C_EV_READLINE_FAIL);
                }
                // "%hd": the short's low 16 bits of the number read (MODERN_BUILD's form of the original's "%d")
                let n = sscanf!(ln.as_ptr(), cs(b"%d %hd\0"), &mut shot_num as *mut c_int, &mut length as *mut i16);
                if n > 0 {
                    let k = rd::<i16>(ent, CE_NUM_SHOT_EFFECTS);
                    over(k >= CE_MAX_SHOT_EFFECTS || k < 0);
                    let se = pool_alloc(CSE_SIZE);
                    let slot = CE_SHOT_EFFECTS.wrapping_add((8 * k as isize) as usize);
                    wr(ent, slot, se);
                    wr(se, CSE_NAME, effect);
                    wr::<i16>(se, CSE_SHOT, shot_num as i16);
                    wr(se, CSE_CHARACTER, char_name);
                    let len: i16 = if n > 1 { if length > 1 { length } else { 1 } } else { 0 };
                    wr::<i16>(se, CSE_LENGTH, len);
                    wr::<i16>(ent, CE_NUM_SHOT_EFFECTS, k.wrapping_add(1));
                } else {
                    let k = rd::<i16>(ent, CE_NUM_EFFECTS);
                    over(k >= CE_MAX_EFFECTS || k < 0);
                    let ef = pool_alloc(CEF_SIZE);
                    let slot = CE_EFFECTS.wrapping_add((8 * k as isize) as usize);
                    wr(ent, slot, ef);
                    wr(ef, CEF_NAME, effect);
                    wr(ef, CEF_CHARACTER, char_name);
                    wr::<i16>(ent, CE_NUM_EFFECTS, k.wrapping_add(1));
                }
            }
            if tables_levels_cb_tf_accept(tbl, cs(b"$Soundtrack:\0")) {
                tables_levels_cb_tf_parse_string(tbl, buf2.as_mut_ptr(), 0x100, Q, Q);
                wr(ent, CE_SOUNDTRACK, pool_strdup(buf2.as_ptr()));
            }
            while tables_levels_cb_tf_accept(tbl, cs(b"+Minitrack:\0")) {
                tables_levels_cb_tf_parse_string(tbl, buf2.as_mut_ptr(), 0x100, Q, Q);
                let track = pool_strdup(buf2.as_ptr());
                let tshot = tables_levels_cb_tf_parse_int(tbl);
                let k = rd::<i16>(ent, CE_NUM_MINITRACKS);
                over(k >= CE_MAX_MINITRACKS || k < 0);
                let mt = pool_alloc(CMT_SIZE);
                wr(ent, CE_MINITRACKS.wrapping_add((8 * k as isize) as usize), mt);
                wr(mt, CMT_NAME, track);
                wr::<i16>(mt, CMT_SHOT, tshot as i16);
                wr::<i16>(ent, CE_NUM_MINITRACKS, k.wrapping_add(1));
            }
            wr::<i16>(ent, CE_NUM_FOGS, 0);
            while tables_levels_cb_tf_accept(tbl, cs(b"$Fog:\0")) {
                let fog = pool_alloc(CFOG_SIZE);
                let k = rd::<i16>(ent, CE_NUM_FOGS);
                over(k >= CE_MAX_FOGS || k < 0);
                wr(ent, CE_FOGS.wrapping_add((8 * k as isize) as usize), fog);
                let nd = tables_levels_cb_tf_parse_float(tbl);
                wr::<f32>(fog, CFOG_NEAR, nd);
                let fd = tables_levels_cb_tf_parse_float(tbl);
                wr::<f32>(fog, CFOG_FAR, fd);
                let sh = tables_levels_cb_tf_parse_int(tbl);
                wr::<i16>(fog, CFOG_SHOT, sh as i16);
                wr::<i16>(ent, CE_NUM_FOGS, rd::<i16>(ent, CE_NUM_FOGS).wrapping_add(1));
            }
            wr::<i16>(ent, CE_NUM_VISSETS, 0);
            loop {
                if tables_levels_cb_cutscene_parse_visset(ent, tbl) != 0 {
                    break;
                }
            }
            wr::<i16>(ent, CE_NUM_FADES, 0);
            loop {
                let fade_out: c_int;
                if tables_levels_cb_tf_accept(tbl, cs(b"$Fade Out:\0")) {
                    fade_out = 1;
                } else if tables_levels_cb_tf_accept(tbl, cs(b"$Fade In:\0")) {
                    fade_out = 0;
                } else {
                    break;
                }
                let start_time = tables_levels_cb_tf_parse_float(tbl);
                let fade_len = tables_levels_cb_tf_parse_float(tbl);
                let shot_at = tables_levels_cb_tf_parse_int(tbl);
                let fd = pool_alloc(CFADE_SIZE);
                let k = rd::<i16>(ent, CE_NUM_FADES);
                over(k >= CE_MAX_FADES || k < 0);
                wr(ent, CE_FADES.wrapping_add((8 * k as isize) as usize), fd);
                wr::<c_int>(fd, CFADE_FADE_OUT, fade_out);
                wr::<f32>(fd, CFADE_TIME, start_time);
                wr::<f32>(fd, CFADE_LENGTH, fade_len);
                wr::<i16>(fd, CFADE_SHOT, shot_at as i16);
                wr::<i16>(ent, CE_NUM_FADES, k.wrapping_add(1));
            }
            cutscene_num_entries += 1;
        }
        tables_levels_cb_tf_expect(tbl, cs(b"#End\0"));
        tables_levels_cb_tf_close(tbl);
    }

    // ---- 0x437a40 level_script_read_town_characters ---------------------------------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_tables_levels_level_script_read_town_characters(
        script_name: *const c_char,
        is_town: *mut bool,
        num_characters: *mut c_int,
        num_models: *mut c_int,
    ) {
        count(C_LEVEL_SCRIPT_READ_TOWN_CHARACTERS);
        with_textfile!(|tf| town_body(tf, script_name, is_town, num_characters, num_models))
    }
    unsafe fn town_body(tf: *mut TextFileStore, script_name: *const c_char, is_town: *mut bool, num_characters: *mut c_int, num_models: *mut c_int) {
        let mut filename = [0 as c_char; 256];
        let mut name = [0 as c_char; 128];
        let mut seen = [0u8; 256];
        sprintf!(filename.as_mut_ptr(), cs(b"%s_script.tbl\0"), script_name);
        if file_objects_TextFile_Open(tf, filename.as_ptr(), path_scripts) != 0 {
            *is_town = false;
            *num_characters = 0;
            return;
        }
        *is_town = tables_levels_cb_tf_accept(tf, cs(b"#Town\0"));
        if game_flags & 2 != 0 {
            *is_town = false;
        }
        memset(seen.as_mut_ptr() as *mut c_void, 0, 256);
        *num_characters = 0;
        *num_models = 0;
        if tables_levels_cb_tf_skip_to(tf, cs(b"#Objects\0"), core::ptr::null()) {
            while tables_levels_cb_tf_skip_to(tf, cs(b"$Character:\0"), core::ptr::null()) {
                tables_levels_cb_tf_expect(tf, cs(b"$Character:\0"));
                tables_levels_cb_tf_parse_string(tf, name.as_mut_ptr(), 0x7f, Q, Q);
                let index = tables_levels_cb_charinfo_find_by_name(name.as_ptr());
                if index >= 0 {
                    // seen[] has 256 bytes; char_infos has 256 records: an index past them is out of both (counted)
                    over(index >= 256);
                    let sp = seen.as_mut_ptr().wrapping_add(index as usize);
                    if *sp == 0 {
                        *num_characters += 1;
                        *sp = 1;
                        let ci = elem(addr_of_mut!(char_infos), index as i64, CI_SIZE);
                        if rd::<P>(ci, CI_ALT_PARENT).is_null() {
                            *num_models += 1;
                        }
                    }
                }
            }
        }
        tables_levels_cb_tf_rewind(tf);
        tables_levels_cb_tf_close(tf);
    }

    // ---- 0x4cb430 level_items_parse_table -------------------------------------------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_tables_levels_level_items_parse_table() {
        count(C_LEVEL_ITEMS_PARSE_TABLE);
        with_textfile!(|tf| level_items_body(tf))
    }
    unsafe fn level_items_body(tf: *mut TextFileStore) {
        let mut pos = [0f32; 3];
        let mut orient = [0f32; 9];
        let mut buf = [0 as c_char; 256];
        if cur_level_index == -1 {
            return;
        }
        if file_objects_TextFile_Open(tf, cs(b"level_items.tbl\0"), path_tables) != 0 {
            // the C++ formats "\"level_items.tbl\" not found.\n" into buf and never shows it
            return;
        }
        tables_levels_cb_tf_expect(tf, cs(b"#Level Items\0"));
        let lname = rd::<*const c_char>(ls_entry(cur_level_index), LS_NAME);
        sprintf!(buf.as_mut_ptr(), cs(b"#Level: \"%s\"\0"), lname);
        if tables_levels_cb_tf_skip_past(tf, buf.as_ptr(), cs(b"#End\0")) {
            level_item_count = 0;
            while tables_levels_cb_tf_accept(tf, cs(b"$Name:\0")) {
                over(level_item_count >= MAX_LEVEL_ITEMS || level_item_count < 0);
                let rec = elem(addr_of_mut!(level_items), level_item_count as i64, LI_REC_SIZE);
                tables_levels_cb_tf_parse_string(tf, rec.add(LIR_NAME) as *mut c_char, 0x20, Q, Q);
                tables_levels_cb_tf_expect(tf, cs(b"$Script:\0"));
                tables_levels_cb_tf_parse_string(tf, rec.add(LIR_SCRIPT) as *mut c_char, 0x20, Q, Q);
                tables_levels_cb_tf_expect(tf, cs(b"$Item:\0"));
                tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x100, Q, Q);
                let ty = tables_levels_cb_item_type_find(buf.as_ptr());
                if ty >= 0 {
                    wr(rec, LIR_TYPE, elem(addr_of_mut!(item_types), ty as i64, IT_SIZE));
                } else {
                    count(C_EV_ITEM_UNKNOWN);
                }
                tables_levels_cb_tf_expect(tf, cs(b"$Navpoint:\0"));
                tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x100, Q, Q);
                if _stricmp(rec.add(LIR_SCRIPT) as *const c_char, level_script_name()) == 0 {
                    wr(rec, LIR_NAVPOINT, tables_levels_cb_navpoint_find(buf.as_ptr()));
                }
                if tables_levels_cb_tf_accept(tf, cs(b"+Count:\0")) {
                    let n = tables_levels_cb_tf_parse_int(tf);
                    wr::<c_int>(rec, LIR_COUNT, n);
                } else {
                    wr::<c_int>(rec, LIR_COUNT, 1);
                }
                if tables_levels_cb_tf_accept(tf, cs(b"+Event:\0")) {
                    tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x100, Q, Q);
                    wr::<c_int>(rec, LIR_FLAG_LEVEL, tables_levels_cb_level_script_find(buf.as_ptr()));
                    tables_levels_cb_tf_parse_string(tf, rec.add(LIR_FLAG) as *mut c_char, 0x20, Q, Q);
                } else {
                    wr::<c_int>(rec, LIR_FLAG_LEVEL, -1);
                    wr::<u8>(rec, LIR_FLAG, 0);
                }
                if _stricmp(rec.add(LIR_SCRIPT) as *const c_char, level_script_name()) == 0
                    && tables_levels_cb_sg_level_item_has(rec.add(LIR_NAME) as *const c_char) != 0
                {
                    let np = rd::<P>(rec, LIR_NAVPOINT);
                    wr::<c_int>(np, NP_LEVEL_ITEM, level_item_count);
                    if tables_levels_cb_navpoint_get_position(np.add(NP_NAME) as *const c_char, pos.as_mut_ptr(), orient.as_mut_ptr()) {
                        let ty = rd::<P>(rec, LIR_TYPE);
                        let item = tables_levels_cb_item_create_by_name(rd::<*const c_char>(ty, IT_NAME));
                        let it = tables_levels_cb_level_item_spawn(
                            item,
                            pos.as_ptr(),
                            orient.as_ptr(),
                            rd::<c_int>(rec, LIR_COUNT),
                            level_item_count,
                            rd::<c_int>(np, NP_LAYER),
                        );
                        let fl = rd::<c_int>(rec, LIR_FLAG_LEVEL);
                        if fl != -1 && tables_levels_cb_sg_get_flag(fl, rec.add(LIR_FLAG) as *const c_char) == 0 {
                            wr::<u32>(it, OBJ_OBJ_FLAGS, rd::<u32>(it, OBJ_OBJ_FLAGS) & !1);
                        }
                        tables_levels_cb_sg_level_item_add(rec.add(LIR_NAME) as *const c_char);
                    }
                }
                level_item_count += 1;
            }
        }
        // else: the C++ formats "No level item entry for %s in \"%s\"\n" into buf and never shows it
    }

    // ---- 0x4cb7b0 level_parse_table -------------------------------------------------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_tables_levels_level_parse_table() {
        count(C_LEVEL_PARSE_TABLE);
        // File f; TextFile tf; (destroyed in reverse order)
        let mut fstore = MaybeUninit::<FileStore>::uninit();
        let f = fstore.as_mut_ptr();
        file_objects_File_ctor(f);
        with_textfile!(|tf| level_parse_body(f, tf));
        file_objects_File_dtor(f);
    }
    unsafe fn level_parse_body(f: *mut FileStore, tf: *mut TextFileStore) {
        let mut fxname = [0 as c_char; 0x20];
        let lip = li();
        wr::<c_int>(lip, LI_NUM_LAYERS, 0);
        memset(lip.add(LI_LAYER_MAPS) as *mut c_void, -1, LAYER_MAPS_COUNT * 4);
        memset(lip.add(LI_LAYER_AUTOMAP_INDEX) as *mut c_void, -1, LAYER_AUTOMAP_COUNT * 4);
        if !level_script_restarting {
            let mut filename = [0 as c_char; 256];
            strcpy(filename.as_mut_ptr(), level_filename());
            strcat(filename.as_mut_ptr(), cs(b".tbl\0"));
            if tables_levels_cb_file_find(f, filename.as_ptr(), PATH_ANY) {
                file_objects_TextFile_Open(tf, filename.as_ptr(), path_tables_levels);
                tables_levels_cb_tf_expect(tf, cs(b"#Effects\0"));
                while tables_levels_cb_tf_accept(tf, cs(b"$Level_fx:\0")) {
                    let mut script = [0 as c_char; 0x80];
                    let use_: bool;
                    tables_levels_cb_tf_parse_string(tf, fxname.as_mut_ptr(), 0x20, Q, Q);
                    over(level_effect_count >= MAX_LEVEL_EFFECTS || level_effect_count < 0);
                    let le = elem(addr_of_mut!(level_effects), level_effect_count as i64, LE_SIZE);
                    copy_str(le.add(LE_NAME), fxname.as_ptr());
                    wr::<c_int>(le, LE_HANDLE, -1);
                    let once = tables_levels_cb_tf_accept(tf, cs(b"once\0"));
                    // level_effect_count re-read (the store goes to the same record: nothing between changes it)
                    wr::<bool>(elem(addr_of_mut!(level_effects), level_effect_count as i64, LE_SIZE), LE_FLAG, once);
                    if tables_levels_cb_tf_peek(tf, cs(b"+OnlyScript:\0")) {
                        let mut u = false;
                        while tables_levels_cb_tf_accept(tf, cs(b"+OnlyScript:\0")) {
                            tables_levels_cb_tf_parse_string(tf, script.as_mut_ptr(), 0x80, Q, Q);
                            if _stricmp(script.as_ptr(), level_script_name()) == 0 {
                                u = true;
                            }
                        }
                        use_ = u;
                    } else {
                        use_ = true;
                    }
                    if !Dont_load_fx && use_ {
                        level_effect_count += 1;
                    }
                }
                if tables_levels_cb_tf_accept(tf, cs(b"$Vif_count:\0")) {
                    tables_levels_cb_tf_parse_int(tf);
                }
                tables_levels_cb_tf_expect(tf, cs(b"#Ambient Sounds\0"));
                tables_levels_cb_level_parse_ambient(tf);
                tables_levels_cb_tf_expect(tf, cs(b"#Triggers\0"));
                tables_levels_cb_level_parse_trigger(tf);
                tables_levels_cb_tf_expect(tf, cs(b"#Shopkeepers\0"));
                tables_levels_cb_level_parse_shopkeeper(tf);
                tables_levels_cb_tf_expect(tf, cs(b"#Automap\0"));
                while !tables_levels_cb_tf_peek(tf, cs(b"#Fog\0")) {
                    if tables_levels_cb_tf_accept(tf, cs(b"$AutomapPSX:\0")) {
                        let mut psx_layer = [0 as c_char; 0x80];
                        let mut psx_bitmap = [0 as c_char; 0x80];
                        tables_levels_cb_tf_parse_string(tf, psx_layer.as_mut_ptr(), 0x7f, Q, Q);
                        if _strnicmp(psx_layer.as_ptr(), cs(b"$layer\0"), 6) != 0 {
                            vsdk_error(882, b"Layer name is invalid.\0");
                        }
                        let layer = atoi(psx_layer.as_ptr().add(6));
                        if layer == 0 {
                            vsdk_error(886, b"Layer name is invalid.\0");
                        }
                        tables_levels_cb_tf_parse_int(tf);
                        tables_levels_cb_tf_parse_string(tf, psx_bitmap.as_mut_ptr(), 0x7f, Q, Q);
                    } else if tables_levels_cb_tf_accept(tf, cs(b"$AutomapPC:\0")) {
                        let mut pc_layer = [0 as c_char; 0x80];
                        let mut pc_bitmap = [0 as c_char; 0x80];
                        tables_levels_cb_tf_parse_string(tf, pc_layer.as_mut_ptr(), 0x7f, Q, Q);
                        if _strnicmp(pc_layer.as_ptr(), cs(b"$layer\0"), 6) != 0 {
                            vsdk_error(917, b"Layer name is invalid.\0");
                        }
                        let mut layer = atoi(pc_layer.as_ptr().add(6));
                        if layer == 0 {
                            vsdk_error(921, b"Layer name is invalid.\0");
                        }
                        layer -= 1;
                        let map = tables_levels_cb_tf_parse_int(tf);
                        tables_levels_cb_tf_parse_string(tf, pc_bitmap.as_mut_ptr(), 0x7f, Q, Q);
                        let bm = tables_levels_cb_bm_load(pc_bitmap.as_ptr(), -1, -1);
                        over(map < 1 || map as usize > LAYER_MAPS_COUNT || layer < 0 || layer as usize >= LAYER_AUTOMAP_COUNT);
                        wr::<c_int>(lip, LI_LAYER_MAPS.wrapping_add((4 * (map as isize - 1)) as usize), bm);
                        wr::<c_int>(lip, LI_LAYER_AUTOMAP_INDEX.wrapping_add((4 * layer as isize) as usize), map - 1);
                        if map > rd::<c_int>(lip, LI_NUM_LAYERS) {
                            wr::<c_int>(lip, LI_NUM_LAYERS, map);
                        }
                    } else {
                        break;
                    }
                }
                let n = rd::<c_int>(lip, LI_NUM_LAYERS);
                let mut i = 0;
                while i < n {
                    if rd::<c_int>(lip, LI_LAYER_MAPS.wrapping_add((4 * i as isize) as usize)) < 0 {
                        vsdk_error(972, b"Specified automap bitmap not found!\0");
                    }
                    i += 1;
                }
                let (mut r, mut g, mut b);
                tables_levels_cb_tf_expect(tf, cs(b"#Fog\0"));
                if tables_levels_cb_tf_accept(tf, cs(b"+Color:\0")) {
                    r = tables_levels_cb_tf_parse_int(tf);
                    g = tables_levels_cb_tf_parse_int(tf);
                    b = tables_levels_cb_tf_parse_int(tf);
                    r = clamp_255(r);
                    g = clamp_255(g);
                    b = clamp_255(b);
                } else {
                    b = 0;
                    g = 0;
                    r = 0;
                }
                tables_levels_cb_fog_set_color(r, g, b);
                if tables_levels_cb_tf_accept(tf, cs(b"+Distance:\0")) {
                    loop {
                        let mut fog_layer = [0 as c_char; 0x100];
                        tables_levels_cb_tf_parse_string(tf, fog_layer.as_mut_ptr(), 0x100, Q, Q);
                        let far_dist = tables_levels_cb_tf_parse_float(tf);
                        let near_dist = tables_levels_cb_tf_parse_float(tf);
                        if _strnicmp(fog_layer.as_ptr(), cs(b"$layer\0"), 6) != 0 {
                            vsdk_error(1013, b"Layer name is invalid.\0");
                        }
                        let mut layer = atoi(fog_layer.as_ptr().add(6));
                        if layer == 0 {
                            vsdk_error(1019, b"Layer name is invalid.\0");
                        }
                        layer -= 1;
                        let (lr, lg, lb);
                        if tables_levels_cb_tf_accept(tf, cs(b"+Color:\0")) {
                            lr = tables_levels_cb_tf_parse_int(tf);
                            lg = tables_levels_cb_tf_parse_int(tf);
                            lb = tables_levels_cb_tf_parse_int(tf);
                        } else {
                            lr = r;
                            lg = g;
                            lb = b;
                        }
                        tables_levels_cb_fog_set_layer(layer, far_dist, near_dist, lr, lg, lb);
                        if tables_levels_cb_tf_accept(tf, cs(b"NoSnow\0")) {
                            tables_levels_cb_fog_layer_set_snow(layer, false);
                        }
                        if !tables_levels_cb_tf_accept(tf, cs(b"+Distance:\0")) {
                            break;
                        }
                    }
                } else {
                    level_fog_near = 0.0;
                    level_fog_far = 0.0;
                    let mut set = false;
                    if tables_levels_cb_tf_accept(tf, cs(b"+Fog Near:\0")) {
                        level_fog_near = tables_levels_cb_tf_parse_float(tf);
                        set = true;
                    }
                    if tables_levels_cb_tf_accept(tf, cs(b"+Fog Far:\0")) {
                        level_fog_far = tables_levels_cb_tf_parse_float(tf);
                        set = true;
                    }
                    if set {
                        tables_levels_cb_fog_set_level_default(level_fog_far, level_fog_near);
                        tables_levels_cb_fog_restore_level_default();
                    }
                }
                if tables_levels_cb_tf_accept(tf, cs(b"+CharFog:\0")) {
                    let near_dist = tables_levels_cb_tf_parse_float(tf);
                    let far_dist = tables_levels_cb_tf_parse_float(tf);
                    tables_levels_cb_char_fog_set(near_dist, far_dist);
                } else {
                    tables_levels_cb_char_fog_disable();
                }
                tables_levels_cb_tf_expect(tf, cs(b"#End\0"));
                tables_levels_cb_tf_close(tf);
            }
        }
        {
            let mut eax_name = [0 as c_char; 0x40];
            let mut eax_path = [0 as c_char; 0x180];
            tables_levels_cb_snd_set_eax_environment(cs(b"generic\0"));
            sprintf!(eax_name.as_mut_ptr(), cs(b"%s.eax\0"), level_filename());
            tables_levels_cb_file_make_path(path_internal_copy, eax_name.as_ptr(), eax_path.as_mut_ptr());
            // FIXED_BUILD: K261 LevelReverb: without a loose file, the level's own .eax from the packfiles.
            if tables_levels_cb_eax_load_props(eax_path.as_ptr()) == 0 && tables_levels_cb_fixed_build() {
                tables_levels_cb_exp_level_reverb(eax_name.as_ptr());
            }
        }
        tables_levels_cb_level_create_world_effects();
    }

    // ---- 0x4cd5f0 level_script_parse_table ------------------------------------------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_tables_levels_level_script_parse_table() -> c_int {
        count(C_LEVEL_SCRIPT_PARSE_TABLE);
        // File f (never used, as in the C++); TextFile tf; destroyed in reverse order
        let mut fstore = MaybeUninit::<FileStore>::uninit();
        let f = fstore.as_mut_ptr();
        file_objects_File_ctor(f);
        let r = with_textfile!(|tf| level_script_body(tf));
        file_objects_File_dtor(f);
        r
    }
    unsafe fn level_script_body(tf: *mut TextFileStore) -> c_int {
        let mut buf = [0 as c_char; 256];
        let mut name = [0 as c_char; 256];
        tables_levels_cb_stringpool_reset(addr_of_mut!(level_script_stringpool));
        tables_levels_cb_str_copy_append_32(buf.as_mut_ptr(), level_script_name(), cs(b"_script.tbl\0"));
        let rc = file_objects_TextFile_Open(tf, buf.as_ptr(), path_scripts);
        if rc != 0 {
            return rc;
        }
        level_is_town = tables_levels_cb_tf_accept(tf, cs(b"#Town\0"));
        if game_flags & 2 != 0 {
            level_is_town = false;
        }
        tables_levels_cb_tf_expect(tf, cs(b"#Navpoints\0"));
        if tables_levels_cb_tf_accept(tf, cs(b"$Num navpoints:\0")) {
            tables_levels_cb_tf_parse_int(tf);
        }
        while !tables_levels_cb_tf_accept(tf, cs(b"#Objects\0")) {
            tables_levels_cb_script_parse_navpoints(tf);
        }
        script_object_count = 0;
        while tables_levels_cb_tf_peek(tf, cs(b"$Name:\0")) {
            tables_levels_cb_script_parse_objects(tf, true);
        }
        if tables_levels_cb_tf_accept(tf, cs(b"#Doors\0")) {
            while tables_levels_cb_tf_accept(tf, cs(b"$Door:\0")) {
                let mut l: P = null_mut();
                let mut open = false;
                let mut saved_locked = false;
                tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x100, Q, Q);
                let mut open_sound = [0 as c_char; 64];
                let (mut open_a, mut open_b, mut open_c) = (0.0f32, 0.0f32, 0.1f32);
                if tables_levels_cb_tf_accept(tf, cs(b"+Open sound:\0")) {
                    tables_levels_cb_tf_parse_string(tf, open_sound.as_mut_ptr(), 0x40, Q, Q);
                    open_a = tables_levels_cb_tf_parse_float(tf);
                    open_b = tables_levels_cb_tf_parse_float(tf);
                    open_c = tables_levels_cb_tf_parse_float(tf);
                    if open_c == 0.1f32 {
                        open_c = 1.0;
                    }
                }
                let mut close_sound = [0 as c_char; 64];
                let (mut close_a, mut close_b, mut close_c) = (0.0f32, 0.0f32, 0.1f32);
                if tables_levels_cb_tf_accept(tf, cs(b"+Close sound:\0")) {
                    tables_levels_cb_tf_parse_string(tf, close_sound.as_mut_ptr(), 0x40, Q, Q);
                    close_a = tables_levels_cb_tf_parse_float(tf);
                    close_b = tables_levels_cb_tf_parse_float(tf);
                    close_c = tables_levels_cb_tf_parse_float(tf);
                    if close_c == 0.1f32 {
                        close_c = 1.0;
                    }
                }
                let locked = tables_levels_cb_tf_accept(tf, cs(b"+Locked:\0"));
                name[0] = 0;
                let mut lock = 0.0f32;
                if locked {
                    lock = tables_levels_cb_tf_parse_float(tf);
                    if tables_levels_cb_tf_accept(tf, cs(b"+Key:\0")) {
                        tables_levels_cb_tf_parse_string(tf, name.as_mut_ptr(), 0x100, Q, Q);
                    }
                }
                let nl = tables_levels_cb_num_lobjs();
                let lobjs = tables_levels_cb_lobjs();
                let mut i = 0;
                let mut found = false;
                while i < nl {
                    l = elem(lobjs, i as i64, LOBJ_SIZE);
                    if strcmp(buf.as_ptr(), rd::<*const c_char>(l, LOBJ_NAME)) == 0 {
                        found = true;
                        break;
                    }
                    i += 1;
                }
                if !found {
                    count(C_EV_DOOR_NO_LOBJ);
                }
                let d = tables_levels_cb_door_from_lobj(l);
                // D24401: d->state = (d->state & ~8) | ((locked & 1) << 3)
                wr::<u32>(d, DOOR_STATE, (rd::<u32>(d, DOOR_STATE) & !8) | (((locked as u32) & 1) << 3));
                if locked && strlen(name.as_ptr()) != 0 {
                    let k = tables_levels_cb_item_type_find(name.as_ptr());
                    if k < 0 {
                        count(C_EV_ITEM_UNKNOWN);
                    }
                    let kp = elem(addr_of_mut!(item_types), k as i64, IT_SIZE);
                    wr::<u32>(d, DOOR_KEY, kp as usize as u32);
                }
                tables_levels_cb_sg_two_stage_get(&mut open, &mut saved_locked, l);
                if open {
                    copy_vec3(l, LOBJ_POS, d, DOOR_OPEN_POS);
                    tables_levels_cb_quat_to_matrix_b(d.add(DOOR_OPEN_ORIENT) as *const f32, l.add(LOBJ_ORIENT) as *mut f32);
                } else {
                    copy_vec3(l, LOBJ_POS, d, DOOR_CLOSED_POS);
                    tables_levels_cb_quat_to_matrix_b(d.add(DOOR_CLOSED_ORIENT) as *const f32, l.add(LOBJ_ORIENT) as *mut f32);
                }
                wr::<f32>(d, DOOR_LOCK, lock);
                set_door_sound(d, DOOR_OPEN_SOUND, &open_sound, open_a, open_b, open_c);
                set_door_sound(d, DOOR_CLOSE_SOUND, &close_sound, close_a, close_b, close_c);
            }
        }
        lc_entry_count = 0;
        if tables_levels_cb_tf_accept(tf, cs(b"#Clicks\0")) {
            while tables_levels_cb_tf_accept(tf, cs(b"$Name:\0")) {
                tables_levels_cb_tf_parse_string(tf, name.as_mut_ptr(), 0x100, Q, Q);
                let index = tables_levels_cb_lobj_find_by_name(name.as_ptr());
                over(lc_entry_count >= MAX_LC_ENTRIES || lc_entry_count < 0);
                let obj = tables_levels_cb_lobj_from_index(if index < 0 { 0 } else { index });
                let e = elem(addr_of_mut!(lc_entries), lc_entry_count as i64, LC_SIZE);
                wr(e, LC_OBJECT, obj);
                wr::<u8>(e, LC_FLAGS, 0);
                if tables_levels_cb_tf_accept(tf, cs(b"+Give:\0")) {
                    let g = tables_levels_cb_tf_parse_int(tf);
                    wr::<c_int>(elem(addr_of_mut!(lc_entries), lc_entry_count as i64, LC_SIZE), LC_GOLD, g);
                } else {
                    wr::<c_int>(e, LC_GOLD, 0);
                }
                if tables_levels_cb_tf_accept(tf, cs(b"+Messagebox:\0")) {
                    let e = elem(addr_of_mut!(lc_entries), lc_entry_count as i64, LC_SIZE);
                    tables_levels_cb_tf_parse_string(tf, e.add(LC_NAME) as *mut c_char, 0xff, Q, Q);
                    let e = elem(addr_of_mut!(lc_entries), lc_entry_count as i64, LC_SIZE);
                    tables_levels_cb_localize_remap_charset(e.add(LC_NAME) as *mut c_char, 1);
                } else {
                    let e = elem(addr_of_mut!(lc_entries), lc_entry_count as i64, LC_SIZE);
                    wr::<u8>(e, LC_NAME, 0);
                }
                lc_entry_count += 1;
            }
        }
        tables_levels_cb_tf_expect(tf, cs(b"#End\0"));
        tables_levels_cb_tf_close(tf);
        let nd = tables_levels_cb_num_doors();
        let mut i = 0;
        while i < nd {
            let d = elem(tables_levels_cb_doors(), i as i64, DOOR_SIZE);
            if !rd::<P>(d, DOOR_OPEN_SOUND + SR_NAME).is_null() {
                tables_levels_cb_sound_ref_load(d.add(DOOR_OPEN_SOUND), true);
            }
            if !rd::<P>(d, DOOR_CLOSE_SOUND + SR_NAME).is_null() {
                tables_levels_cb_sound_ref_load(d.add(DOOR_CLOSE_SOUND), true);
            }
            i += 1;
        }
        // the C++ formats "Level script string pool usage: %d bytes\n" into buf and never shows it; the length is
        // still asked for (a getter), so the calls are the same
        tables_levels_cb_stringpool_get_length(addr_of_mut!(level_script_stringpool));
        0
    }
    #[inline(always)]
    unsafe fn copy_vec3(dst: P, doff: usize, src: P, soff: usize) {
        wr::<f32>(dst, doff, rd::<f32>(src, soff));
        wr::<f32>(dst, doff + 4, rd::<f32>(src, soff + 4));
        wr::<f32>(dst, doff + 8, rd::<f32>(src, soff + 8));
    }
    unsafe fn set_door_sound(d: P, off: usize, name: &[c_char; 64], a: f32, b: f32, c: f32) {
        if strlen(name.as_ptr()) != 0 {
            let s = tables_levels_cb_stringpool_add_unique(addr_of_mut!(level_script_stringpool), name.as_ptr());
            wr(d, off + SR_NAME, s);
            wr::<u8>(d, off + SR_PARAMS + 1, ubyte_of(a as f64));
            wr::<u8>(d, off + SR_PARAMS, ubyte_of(b as f64 * 255.0));
            wr::<u8>(d, off + SR_PARAMS + 2, ubyte_of(c as f64));
        } else {
            wr::<P>(d, off + SR_NAME, null_mut());
            wr::<c_int>(d, off + SR_HANDLE, -1);
        }
    }

    // ---- 0x4d39c0 events_parse_table ------------------------------------------------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_tables_levels_events_parse_table() {
        count(C_EVENTS_PARSE_TABLE);
        with_textfile!(|tf| events_body(tf))
    }
    unsafe fn events_body(tf: *mut TextFileStore) {
        let mut pos = TfPos { line: 0, cursor: null_mut() };
        let mut lang = [0 as c_char; 0x40];
        let mut buf = [0 as c_char; 0x800];
        let mut i = 0;
        while i < NUM_LEVEL_SCRIPTS {
            let ls = ls_entry(i);
            wr::<c_int>(ls, LS_NUM_FLAGS, 0);
            wr::<P>(ls, LS_FLAG_HASHES, null_mut());
            wr::<c_int>(ls, LS_NUM_INTS, 0);
            wr::<P>(ls, LS_INT_HASHES, null_mut());
            wr::<c_int>(ls, LS_NUM_FLOATS, 0);
            wr::<P>(ls, LS_FLOAT_HASHES, null_mut());
            i += 1;
        }
        file_objects_TextFile_Open(tf, cs(b"events.tbl\0"), PATH_ANY);
        events_tbl_checksum = file_objects_TextFile_Checksum(tf);
        strcpy(lang.as_mut_ptr(), cs(b"#\0"));
        strcat(lang.as_mut_ptr(), tables_levels_cb_localize_get_language_name());
        let mut k = 0usize;
        while lang[k] != 0 {
            lang[k] = tolower(lang[k] as c_int) as c_char;
            k += 1;
        }
        tables_levels_cb_tf_rewind(tf);
        tables_levels_cb_tf_skip_to(tf, lang.as_ptr(), core::ptr::null());
        tables_levels_cb_tf_expect(tf, lang.as_ptr());
        events_int_pool_offset = 0;
        let pool = addr_of_mut!(events_int_pool);
        while !tables_levels_cb_tf_accept(tf, cs(b"#End\0")) {
            tables_levels_cb_tf_expect(tf, cs(b"$Level:\0"));
            tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0xff, Q, Q);
            let li = tables_levels_cb_level_script_find(buf.as_ptr());
            if li == -1 {
                tables_levels_cb_tf_close(tf);
                return;
            }
            let ls = ls_entry(li);
            tables_levels_cb_tf_get_position(tf, &mut pos);
            let (mut nf, mut ni, mut nfl) = (0i32, 0i32, 0i32);
            while !tables_levels_cb_tf_peek(tf, cs(b"$Level:\0")) && !tables_levels_cb_tf_peek(tf, cs(b"#End\0")) {
                if tables_levels_cb_tf_accept(tf, cs(b"+Flag:\0")) {
                    tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0xff, Q, Q);
                    nf += 1;
                } else if tables_levels_cb_tf_accept(tf, cs(b"+Int:\0")) {
                    tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0xff, Q, Q);
                    ni += 1;
                } else if tables_levels_cb_tf_accept(tf, cs(b"+Float:\0")) {
                    tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0xff, Q, Q);
                    nfl += 1;
                }
            }
            wr::<P>(ls, LS_FLAG_HASHES, pool.wrapping_offset(events_int_pool_offset as isize));
            events_int_pool_offset = events_int_pool_offset.wrapping_add(nf.wrapping_mul(4));
            wr::<P>(ls, LS_INT_HASHES, pool.wrapping_offset(events_int_pool_offset as isize));
            events_int_pool_offset = events_int_pool_offset.wrapping_add(ni.wrapping_mul(4));
            wr::<P>(ls, LS_FLOAT_HASHES, pool.wrapping_offset(events_int_pool_offset as isize));
            events_int_pool_offset = events_int_pool_offset.wrapping_add(nfl.wrapping_mul(4));
            over(events_int_pool_offset > EVENTS_INT_POOL_BYTES);
            tables_levels_cb_tf_set_position(tf, &mut pos);
            while !tables_levels_cb_tf_peek(tf, cs(b"$Level:\0")) && !tables_levels_cb_tf_peek(tf, cs(b"#End\0")) {
                if tables_levels_cb_tf_accept(tf, cs(b"+Flag:\0")) {
                    tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0xff, Q, Q);
                    let hash = tables_levels_cb_name_hash_nocase(buf.as_ptr()) as u32;
                    if tables_levels_cb_flag_hash_known(hash) == 0 {
                        push_hash(ls, LS_FLAG_HASHES, LS_NUM_FLAGS, hash);
                    }
                } else if tables_levels_cb_tf_accept(tf, cs(b"+Int:\0")) {
                    tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0xff, Q, Q);
                    let hash = tables_levels_cb_name_hash_nocase(buf.as_ptr()) as u32;
                    if tables_levels_cb_int_hash_known(hash) == 0 {
                        push_hash(ls, LS_INT_HASHES, LS_NUM_INTS, hash);
                    }
                } else if tables_levels_cb_tf_accept(tf, cs(b"+Float:\0")) {
                    tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0xff, Q, Q);
                    let hash = tables_levels_cb_name_hash_nocase(buf.as_ptr()) as u32;
                    if tables_levels_cb_int_hash_known(hash) == 0 {
                        push_hash(ls, LS_FLOAT_HASHES, LS_NUM_FLOATS, hash);
                    }
                }
            }
        }
        while !tables_levels_cb_tf_accept(tf, cs(b"#End\0")) {
            tables_levels_cb_tf_expect(tf, cs(b"$Quest:\0"));
            let q: P = if quest_count >= MAX_QUESTS {
                count(C_EV_QUEST_FULL);
                null_mut()
            } else {
                let p = elem(addr_of_mut!(quest_table), quest_count as i64, Q_SIZE);
                quest_count += 1;
                p
            };
            tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x7ff, Q, Q);
            if !q.is_null() {
                wr(q, Q_NAME, tables_levels_cb_stringpool_add_unique(addr_of_mut!(events_string_pool), buf.as_ptr()));
            }
            let side = !tables_levels_cb_tf_accept(tf, cs(b"+Main quest\0"));
            // q == NULL: the C++ stores through the null pointer here (a crash); the same store, volatile
            qwr::<u8>(q, Q_SIDE_QUEST, side as u8);
            qwr::<u8>(q, Q_NUM_STEPS, 0);
            qwr::<i8>(q, Q_INVALIDATE_STEP, -1);
            while !tables_levels_cb_tf_peek(tf, cs(b"$Quest:\0")) && !tables_levels_cb_tf_peek(tf, cs(b"#End\0")) {
                if tables_levels_cb_tf_accept(tf, cs(b"+Invalidate:\0")) {
                    tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x7ff, Q, Q);
                    let ns = rd::<u8>(q, Q_NUM_STEPS);
                    qwr::<i8>(q, Q_INVALIDATE_STEP, ns as i8);
                    let h = tables_levels_cb_name_hash_nocase(buf.as_ptr()) as u32;
                    if rd::<u8>(q, Q_NUM_STEPS) >= MAX_QUEST_STEPS {
                        count(C_EV_STEPS_OVER);
                    }
                    qwr::<u32>(q, step_off(rd::<u8>(q, Q_NUM_STEPS)) + Q_STEP_FLAG_HASH, h);
                    qwr::<u8>(q, Q_NUM_STEPS, rd::<u8>(q, Q_NUM_STEPS).wrapping_add(1));
                    break;
                }
                tables_levels_cb_tf_expect(tf, cs(b"+Stage:\0"));
                tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x7ff, Q, Q);
                tables_levels_cb_localize_remap_charset(buf.as_mut_ptr(), 1);
                if rd::<u8>(q, Q_NUM_STEPS) >= MAX_QUEST_STEPS {
                    count(C_EV_STEPS_OVER);
                }
                if !q.is_null() {
                    let t = tables_levels_cb_stringpool_add_unique(addr_of_mut!(events_string_pool), buf.as_ptr());
                    wr(q, step_off(rd::<u8>(q, Q_NUM_STEPS)) + Q_STEP_TEXT, t);
                }
                qwr::<u32>(q, step_off(rd::<u8>(q, Q_NUM_STEPS)) + Q_STEP_FLAG_HASH, 0);
                if tables_levels_cb_tf_accept(tf, cs(b"+Flag:\0")) {
                    tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x7ff, Q, Q);
                    let h = tables_levels_cb_name_hash_nocase(buf.as_ptr()) as u32;
                    qwr::<u32>(q, step_off(rd::<u8>(q, Q_NUM_STEPS)) + Q_STEP_FLAG_HASH, h);
                }
                qwr::<u8>(q, Q_NUM_STEPS, rd::<u8>(q, Q_NUM_STEPS).wrapping_add(1));
            }
        }
    }
    #[inline(always)]
    fn step_off(n: u8) -> usize {
        Q_STEPS + Q_STEP_SIZE * n as usize
    }
    /// A store into a quest record that may be the C++'s NULL (volatile, so it is made as the C++ makes it).
    #[inline(always)]
    unsafe fn qwr<T>(q: P, off: usize, v: T) {
        core::ptr::write_volatile(q.wrapping_add(off) as *mut T, v)
    }
    #[inline(always)]
    unsafe fn push_hash(ls: P, list: usize, num: usize, hash: u32) {
        let n = rd::<c_int>(ls, num);
        wr::<c_int>(ls, num, n.wrapping_add(1));
        let base = rd::<P>(ls, list);
        wr::<u32>(base, (4 * n as isize) as usize, hash);
    }

    // ---- 0x4d4020 level_parse_automap_table -----------------------------------------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_tables_levels_level_parse_automap_table() {
        count(C_LEVEL_PARSE_AUTOMAP_TABLE);
        with_textfile!(|tf| automap_table_body(tf))
    }
    unsafe fn automap_table_body(tf: *mut TextFileStore) {
        let mut buf = [0 as c_char; 0x100];
        let mut i = 0;
        while i < NUM_LEVEL_SCRIPTS {
            let mut layers = 0;
            sprintf!(buf.as_mut_ptr(), cs(b"%s.tbl\0"), rd::<*const c_char>(ls_entry(i), LS_NAME));
            if file_objects_TextFile_Open(tf, buf.as_ptr(), path_tables_levels) == 0 {
                tables_levels_cb_tf_skip_past(tf, cs(b"#Automap\0"), core::ptr::null());
                loop {
                    let psx;
                    if tables_levels_cb_tf_accept(tf, cs(b"$AutomapPC:\0")) {
                        psx = false;
                    } else if tables_levels_cb_tf_accept(tf, cs(b"$AutomapPSX:\0")) {
                        psx = true;
                    } else {
                        break;
                    }
                    tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x100, Q, Q);
                    let n = tables_levels_cb_tf_parse_int(tf);
                    if !psx && layers <= n {
                        layers = n;
                    }
                    tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x100, Q, Q);
                }
                tables_levels_cb_tf_close(tf);
            }
            wr::<c_int>(ls_entry(i), LS_AUTOMAP_LAYERS, layers);
            i += 1;
        }
    }

    // ---- 0x4d6100 script_filenames_parse_table --------------------------------------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_tables_levels_script_filenames_parse_table() {
        count(C_SCRIPT_FILENAMES_PARSE_TABLE);
        with_textfile!(|tf| script_filenames_body(tf))
    }
    unsafe fn script_filenames_body(tf: *mut TextFileStore) {
        let mut buf = [0 as c_char; 0x100];
        tables_levels_cb_stringpool_reset(addr_of_mut!(script_filenames_string_pool));
        let mut level = 0;
        while level < NUM_LEVEL_SCRIPTS {
            let mut slot = 0;
            while slot < SAVEGAME_NUM_SLOTS {
                let c = csi(level, slot);
                wr::<P>(c, CSI_NAME, null_mut());
                wr::<c_int>(c, CSI_NUM_SPEAKERS, 0);
                wr::<c_int>(c, CSI_NUM_TOPICS, 0);
                slot += 1;
            }
            level += 1;
        }
        if file_objects_TextFile_Open(tf, cs(b"script_filenames.tbl\0"), path_tables) == 0 {
            Script_filenames_tbl_checksum = file_objects_TextFile_Checksum(tf);
            while !tables_levels_cb_tf_accept(tf, cs(b"#End\0")) {
                tables_levels_cb_tf_expect(tf, cs(b"$Level:\0"));
                tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x100, Q, Q);
                let level = tables_levels_cb_level_script_find(buf.as_ptr());
                if level == -1 {
                    break;
                }
                let mut slot = 0;
                while tables_levels_cb_tf_accept(tf, cs(b"+Script:\0")) {
                    if slot >= SAVEGAME_NUM_SLOTS {
                        break;
                    }
                    tables_levels_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x100, Q, Q);
                    let s = tables_levels_cb_stringpool_add_unique(addr_of_mut!(script_filenames_string_pool), buf.as_ptr());
                    wr(csi(level, slot), CSI_NAME, s);
                    if tables_levels_cb_tf_accept(tf, cs(b"+Dialogue:\0")) {
                        let sp = tables_levels_cb_tf_parse_int(tf);
                        wr::<c_int>(csi(level, slot), CSI_NUM_SPEAKERS, sp);
                        let tp = tables_levels_cb_tf_parse_int(tf);
                        wr::<c_int>(csi(level, slot), CSI_NUM_TOPICS, tp);
                    }
                    if tables_levels_cb_tf_accept(tf, cs(b"+Levelcap:\0")) {
                        let lc = tables_levels_cb_tf_parse_int(tf);
                        wr::<c_int>(csi(level, slot), CSI_LEVEL_CAP, lc);
                    } else {
                        wr::<c_int>(csi(level, slot), CSI_LEVEL_CAP, 100);
                    }
                    slot += 1;
                }
            }
            tables_levels_cb_tf_close(tf);
        }
    }
}
