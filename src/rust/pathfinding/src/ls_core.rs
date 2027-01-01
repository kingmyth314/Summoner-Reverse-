//! Round 6 of the parallel Rust port (2026-12-16): game/level_scripts.cpp, the first half of the level-script
//! machinery (src/rust/notes/ls_core.md). The savegame object (its layout, the flag / bit / int / float accessors,
//! the conversation, quest, level item, two-stage, automap label and hot button sections, the chunk writers and
//! readers), the game stage console command, the level-script selection and helpers, the quests and the door
//! commands, for the 64-bit player build only (`tools/link-build.mjs --rust` / `--rust-check`).
//!
//! The data stays C++'s: the savegame object, the level script table, the conversation save table and the quest table
//! (this unit's globals) are read through `#[repr(C)]` mirrors whose x64 offsets the C++ header
//! engine/rust/ls_core_rust.h asserts; everything else (characters, objects, containers, doors, the camera, the
//! console, printf / sprintf) goes through the `extern "C"` shims `rs_ls_core_cb_*` of modern/rust_ls_core.cpp. Calls
//! between this unit's functions stay in Rust. The glue forwards each public C++ name to the export
//! `rs_ls_core_<name>`; the C++ bodies are renamed `cpp_<name>` (the rename windows in the unit).
//!
//! Float semantics: the unit has almost no arithmetic. The values it moves (level_time, positions, the lock) are
//! copied as bits; `c->lock * 100.0f` is evaluated in f64 and truncated (`-ffp-eval-method=double`, as the 64-bit
//! C++); the navpoint drop rounds each product to f32 (the inline vector3 operators store their results).

// Everything here refers to the C++ globals and shims, so the host tests (cargo test) leave the module out; its tests
// are tools/rust-ls_core-difftest.mjs and the check mode.
#![cfg(not(test))]
#![allow(non_upper_case_globals, non_snake_case, dead_code, unused_parens, clippy::all)]

use crate::glue::cvtt;
use core::mem::offset_of;
use core::ptr::{null, null_mut};

// ---- The counters: one per ported function in address order (the glue's fn_names), then events -----------------
pub const F_CMD_PREPARSE_SCRIPTS: usize = 0;
pub const F_REPORT_SIZES: usize = 1;
pub const F_REPORT_READ_SIZES: usize = 2;
pub const F_WRITE_PARTY_STATE: usize = 3;
pub const F_READ_PARTY_STATE: usize = 4;
pub const F_WRITE_CHARACTER: usize = 5;
pub const F_READ_CHARACTER: usize = 6;
pub const F_WRITE_GROUPS: usize = 7;
pub const F_READ_GROUPS: usize = 8;
pub const F_INIT_BUFFER: usize = 9;
pub const F_DATA_OFFSET: usize = 10;
pub const F_GET_VISIT_COUNT: usize = 11;
pub const F_SET_VISIT_COUNT: usize = 12;
pub const F_INC_VISIT_COUNT: usize = 13;
pub const F_GET_FLAG: usize = 14;
pub const F_SET_FLAG: usize = 15;
pub const F_REFRESH_OBJECT_FLAGS: usize = 16;
pub const F_REFRESH_CHARACTER_FLAGS: usize = 17;
pub const F_GET_BIT: usize = 18;
pub const F_SET_BIT: usize = 19;
pub const F_GET_INT: usize = 20;
pub const F_SET_INT: usize = 21;
pub const F_GET_FLOAT: usize = 22;
pub const F_SET_FLOAT: usize = 23;
pub const F_FIND_FLAG_LEVEL: usize = 24;
pub const F_INIT_CONVERSATION_SLOT: usize = 25;
pub const F_HAS_CONVERSATION_DATA: usize = 26;
pub const F_GET_SPEAKER_BIT: usize = 27;
pub const F_SET_SPEAKER_BIT: usize = 28;
pub const F_GET_TOPIC_BIT: usize = 29;
pub const F_SET_TOPIC_BIT: usize = 30;
pub const F_GET_QUEST_BIT: usize = 31;
pub const F_SET_QUEST_BIT: usize = 32;
pub const F_QUEST_EVALUATE: usize = 33;
pub const F_LEVEL_ITEM_ADD: usize = 34;
pub const F_LEVEL_ITEM_REMOVE: usize = 35;
pub const F_LEVEL_ITEM_HAS: usize = 36;
pub const F_TWO_STAGE_SET: usize = 37;
pub const F_TWO_STAGE_GET: usize = 38;
pub const F_AUTOMAP_LABEL_ADD: usize = 39;
pub const F_AUTOMAP_LABEL_REMOVE: usize = 40;
pub const F_AUTOMAP_LABELS_RESET_LEVEL: usize = 41;
pub const F_AUTOMAP_LABEL_COUNT: usize = 42;
pub const F_HOT_BUTTONS_CLEAR_MEMBER: usize = 43;
pub const F_HOT_BUTTON_CLEAR: usize = 44;
pub const F_HOT_BUTTON_SET: usize = 45;
pub const F_HOT_BUTTON_GET: usize = 46;
pub const F_CLEAR_BUFFER: usize = 47;
pub const F_LAYOUT_HEADER: usize = 48;
pub const F_LAYOUT_THUMBNAIL: usize = 49;
pub const F_LAYOUT_LEVEL_DATA: usize = 50;
pub const F_LAYOUT_CONVERSATION: usize = 51;
pub const F_LAYOUT_ITEMS: usize = 52;
pub const F_LAYOUT_INVENTORY: usize = 53;
pub const F_LAYOUT_LIVING: usize = 54;
pub const F_LAYOUT_CAMERA: usize = 55;
pub const F_LAYOUT_ITEM_OBJECTS: usize = 56;
pub const F_LAYOUT_QUEST_FLAGS: usize = 57;
pub const F_LAYOUT_LEVEL_ITEMS: usize = 58;
pub const F_LAYOUT_TWO_STAGE: usize = 59;
pub const F_LAYOUT_AUTOMAP_LABELS: usize = 60;
pub const F_LAYOUT_HOT_BUTTONS: usize = 61;
pub const F_WRITE_HEADER: usize = 62;
pub const F_WRITE_THUMBNAIL: usize = 63;
pub const F_WRITE_ITEMS: usize = 64;
pub const F_WRITE_INVENTORY: usize = 65;
pub const F_WRITE_LIVING: usize = 66;
pub const F_WRITE_CAMERA: usize = 67;
pub const F_WRITE_ITEM_OBJECTS: usize = 68;
pub const F_CHUNK_STUB: usize = 69;
pub const F_READ_HEADER: usize = 70;
pub const F_READ_ITEMS: usize = 71;
pub const F_READ_INVENTORY: usize = 72;
pub const F_READ_LIVING: usize = 73;
pub const F_READ_CAMERA: usize = 74;
pub const F_READ_ITEM_OBJECTS: usize = 75;
pub const F_READ_LEVEL_ITEMS: usize = 76;
pub const F_READ_TWO_STAGE: usize = 77;
pub const F_READ_AUTOMAP_LABELS: usize = 78;
pub const F_SET_PENDING_LOAD: usize = 79;
pub const F_PENDING_LOAD_LENGTH: usize = 80;
pub const F_LOAD_PENDING: usize = 81;
pub const F_EVENT_FLAG_CLEAR: usize = 82;
pub const F_GAME_STAGE_SET: usize = 83;
pub const F_GAME_STAGE_GET: usize = 84;
pub const F_LOCATION_ALLOWED: usize = 85;
pub const F_CMD_GAMESTAGE: usize = 86;
pub const F_CMD_SAVEGAME: usize = 87;
pub const F_CMD_LOADGAME: usize = 88;
pub const F_LEVEL_SCRIPT_SELECT: usize = 89;
pub const F_LEVEL_SCRIPT_LOAD_STEPS: usize = 90;
pub const F_LEVEL_ADD_NAVPOINT: usize = 91;
pub const F_NAVPOINTS_RESET: usize = 92;
pub const F_SCRIPT_OBJECT_SUSPEND: usize = 93;
pub const F_SCRIPT_OBJECT_RESUME_INDEX: usize = 94;
pub const F_CONVERSATION_EXECUTE_ACTION: usize = 95;
pub const F_LEVEL_SCRIPT_USE: usize = 96;
pub const F_CMD_DOOR_OPEN: usize = 97;
pub const F_FLAG_HASH_KNOWN: usize = 98;
pub const F_INT_HASH_KNOWN: usize = 99;
pub const F_NAME_HASH_NOCASE: usize = 100;
pub const F_QUEST_FIND_BY_NAME: usize = 101;
pub const F_QUEST_JOURNAL_SET_ENTRY: usize = 102;
pub const F_QUEST_GET_CURRENT_STEP: usize = 103;
pub const F_LEVEL_SCRIPT_FIND: usize = 104;
pub const F_LEVEL_SCRIPT_FIND_INDEX: usize = 105;
pub const F_LEVEL_TABLE_FIND_ID: usize = 106;
pub const F_LEVEL_FORMAT_DISPLAY_NAME: usize = 107;
pub const F_LEVEL_TABLE_DISPLAY_NAME: usize = 108;
pub const F_AMBIENT_PAUSE_ALL: usize = 109;
pub const F_AMBIENT_UNPAUSE_ALL: usize = 110;
pub const F_CMD_DOOR_CLOSE: usize = 111;
pub const F_CMD_DOOR_TOGGLE: usize = 112;
pub const F_COUNT: usize = 113;
/// Events: a name of more than 127 characters (the C++ overruns its 0x80-byte copy; the Rust hashes up to 1023).
pub const E_LONG_NAME: usize = 113;
/// Events: a two-stage name (level script name + object name) longer than the C++'s buffer (0x41 / 0x40 bytes).
pub const E_TWO_STAGE_LONG: usize = 114;
/// Events: a door console command with a name door_find_by_name does not know (the original passes an
/// uninitialised lobj; both sides pass NULL under RUST_LS_CORE / SETTLE_UNINIT).
pub const E_DOOR_UNKNOWN: usize = 115;
pub const C_COUNT: usize = 116;

rs_counters!(rs_ls_core_counters, LsCoreCounters, C_COUNT);

// ---- Constants (the C++ headers'; the glue asserts them) -------------------------------------------------------
pub const NUM_LEVELS: usize = 51;
pub const NUM_SLOTS: usize = 7;
pub const MAX_LIVING: i32 = 175;
pub const MAX_LEVEL_ITEMS: i32 = 0x200;
pub const MAX_TWO_STAGE: i32 = 0x79;
pub const MAX_LABELS: i32 = 0x80;
pub const TWO_STAGE_BYTES: i32 = 0x673f;
pub const TWO_STAGE_BITS_OFF: usize = 0x6138;
pub const MAX_QUESTS: i32 = 200;
pub const MAX_ITEM_TYPES: i32 = 0x209;
pub const MAX_CONTAINERS: i32 = 40;
pub const VERSION: i32 = 0x27;
pub const TAG_HEADER: i32 = 0x67564153;
pub const TAG_ITEM: i32 = 0x4d455449;
pub const TAG_INVT: i32 = 0x54564e49;
pub const TAG_LENT: i32 = 0x544e454c;
pub const TAG_CMRA: i32 = 0x41524d43;
pub const TAG_CONT: i32 = 0x544e4f43;
pub const GF_MULTIPLAYER: i32 = 0x2;
pub const GF_SOLO_MODE: i32 = 0x1000;
pub const CF_HIDDEN: u32 = 0x8;
pub const CF_SUMMON: u32 = 0x100;
pub const CF_LEFT_PARTY: u32 = 0x800000;
pub const CFLAG_IMPORTANT: u16 = 0x08;
pub const CFLAG_PERSISTENT: u16 = 0x10;
pub const OBJ_TYPE_ITEM: i32 = 3;
pub const AI_STATE_COMBAT: i32 = 3;
pub const AI_STATE_SUMMONING: i32 = 6;
pub const ARG_NONE: u32 = 0x01;
pub const ARG_STRING: i32 = 0x02;
pub const ARG_INT: i32 = 0x08;
pub const ARG_TRUE: u32 = 0x40;
pub const ARG_FALSE: u32 = 0x80;

// ---- Mirrors of this unit's data (x64 layout; asserted in engine/rust/ls_core_rust.h too) -----------------------
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Section {
    pub data: *mut u8,
    pub size: i32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LevelData {
    pub data: *mut u8,
    pub num_flags: u32,
    pub num_bits: u32,
    pub num_ints: i32,
    pub num_floats: i32,
    pub size: i32,
}
#[repr(C)]
pub struct Savegame {
    pub buffer: *mut u8,
    pub buffer_size: i32,
    pub used: i32,
    pub header: Section,
    pub thumbnail: Section,
    pub visit_counts: *mut i32,
    pub levels: [LevelData; NUM_LEVELS],
    pub conversation_data: *mut u8,
    pub conversations: [[Section; NUM_SLOTS]; NUM_LEVELS],
    pub items: Section,
    pub inventory: Section,
    pub living: Section,
    pub camera: Section,
    pub item_objects: Section,
    pub quest_flags: Section,
    pub level_item_hashes: Section,
    pub two_stage: Section,
    pub map_labels: Section,
    pub hot_buttons: Section,
    pub pending_load: [u8; 0x80],
    pub pending_slot: i32,
}
const _: () = assert!(core::mem::size_of::<Section>() == 0x10 && core::mem::size_of::<LevelData>() == 0x20);
const _: () = assert!(
    offset_of!(Savegame, header) == 0x10
        && offset_of!(Savegame, visit_counts) == 0x30
        && offset_of!(Savegame, levels) == 0x38
        && offset_of!(Savegame, conversation_data) == 0x698
        && offset_of!(Savegame, conversations) == 0x6a0
        && offset_of!(Savegame, items) == 0x1cf0
        && offset_of!(Savegame, hot_buttons) == 0x1d80
        && offset_of!(Savegame, pending_load) == 0x1d90
        && offset_of!(Savegame, pending_slot) == 0x1e10
        && core::mem::size_of::<Savegame>() == 0x1e18
);

#[repr(C)]
pub struct LevelScriptInfo {
    pub name: *const u8,
    pub init: usize,
    pub frame: usize,
    pub leave: usize,
    pub use_: usize,
    pub unused14: usize,
    pub action: usize,
    pub load_steps: i32,
    pub music: *const u8,
    pub num_flags: i32,
    pub flag_hashes: *mut u32,
    pub automap_layers: i32,
    pub num_ints: i32,
    pub int_hashes: *mut u32,
    pub num_floats: i32,
    pub float_hashes: *mut u32,
}
const _: () = assert!(
    offset_of!(LevelScriptInfo, load_steps) == 0x38
        && offset_of!(LevelScriptInfo, num_flags) == 0x48
        && offset_of!(LevelScriptInfo, automap_layers) == 0x58
        && offset_of!(LevelScriptInfo, num_ints) == 0x5c
        && offset_of!(LevelScriptInfo, float_hashes) == 0x70
        && core::mem::size_of::<LevelScriptInfo>() == 0x78
);

/// conversation_save_info: CONVERSATION_SAVE_INFO(level, slot) is the record at index (level * 7 + slot) * 4 of the
/// `void *` table, so 32 bytes apart in the 64-bit build.
#[repr(C)]
pub struct SaveInfo {
    pub name: *const u8,
    pub num_speakers: i32,
    pub num_topics: i32,
    pub level_cap: i32,
}

#[repr(C)]
pub struct QuestStep {
    pub text: *const u8,
    pub flag_hash: u32,
}
#[repr(C)]
pub struct QuestInfo {
    pub name: *const u8,
    pub side_quest: u8,
    pub steps: [QuestStep; 12],
    pub num_steps: u8,
    pub invalidate_step: i8,
}
const _: () = assert!(offset_of!(QuestInfo, steps) == 0x10 && offset_of!(QuestInfo, num_steps) == 0xd0
    && core::mem::size_of::<QuestInfo>() == 0xd8);

#[repr(C)]
pub struct LevelTableEntry {
    pub id: i32,
    pub display_name: *mut *mut u8,
    pub mp_flags: u32,
    pub unk0c: i32,
}
const _: () = assert!(core::mem::size_of::<LevelTableEntry>() == 0x18);

// conversation_speaker / conversation_topic (x64; engine/rust/conversation_rust.h asserts the same offsets).
const SPK_NEXT: usize = 0;
const SPK_FLAGS: usize = 8;
const SPK_NAME: usize = 0x10;
const SPK_TOPICS: usize = 0x18;
const SPK_GREETING: usize = 0x28;
const TOP_NEXT: usize = 0;
const TOP_FLAGS: usize = 8;
const TOP_NAME: usize = 0x10;

extern "C" {
    // This unit's data (plain names: the Itanium ABI does not mangle namespace-scope variables).
    pub static mut savegame_state: Savegame;
    pub static mut level_script_table: [LevelScriptInfo; NUM_LEVELS];
    pub static mut conversation_save_table: [usize; 357 * 4];
    pub static mut quest_table: [QuestInfo; 200];
    pub static mut quest_count: i32;
    pub static mut level_table: [LevelTableEntry; 26];
    pub static mut cur_level_index: i32;
    pub static mut level_entered_by_load: bool;
    pub static mut flece_joined: bool;
    pub static mut jekhar_joined: bool;
    pub static mut rosalind_joined: bool;
    pub static mut level_script_event_active: bool;
    pub static mut Preparse_scripts: bool;
    pub static mut savegame_file_version: i32;
    pub static mut Script_filenames_tbl_checksum: u32;
    pub static mut level_item_count: i32;
    pub static mut navpoint_count: i32;
    // Other units' plain globals.
    pub static mut level_script_init_fn: usize;
    pub static mut level_script_frame_fn: usize;
    pub static mut level_script_leave_fn: usize;
    pub static mut level_script_use_fn: usize;
    pub static mut level_script_unk14_fn: usize;
    pub static mut level_script_action_fn: usize;
    pub static mut game_flags: i32;
    pub static mut level_time: f32;
    pub static mut obj_handle_next: i32;
    pub static mut ai_goal_next_id: i32;
    pub static mut party_gold: i32;
    pub static mut party_inventory_count: i32;
    pub static mut summon_player: *mut u8;
    pub static mut cur_character: *mut u8;
    pub static mut cur_summon: *mut u8;
    pub static mut combat_mode: bool;
    pub static mut next_arg: [u8; 256];
    pub static mut command_argument_int: i32;
    pub static mut calling_a_command_function: i32;
    pub static mut doing_help_for_comand: i32;
    pub static mut checking_status_for_command: i32;
    pub static mut arg_type: u32;
}

// ---- The shims (modern/rust_ls_core.cpp) -------------------------------------------------------------------------
extern "C" {
    // CRT and output
    fn rs_ls_core_cb_crc32(buf: *const u8, len: i32) -> u32;
    fn rs_ls_core_cb_tolower(c: i32) -> i32;
    fn rs_ls_core_cb_stricmp(a: *const u8, b: *const u8) -> i32;
    fn rs_ls_core_cb_printf(fmt: *const u8);
    fn rs_ls_core_cb_printf_i(fmt: *const u8, v: i32);
    fn rs_ls_core_cb_printf_u(fmt: *const u8, v: u32);
    fn rs_ls_core_cb_printf_ii(fmt: *const u8, a: i32, b: i32);
    fn rs_ls_core_cb_printf_si(fmt: *const u8, s: *const u8, v: i32);
    fn rs_ls_core_cb_printf_set_bit(index: i32, byte: i32, level: i32, name: *const u8, size: i32);
    fn rs_ls_core_cb_sprintf_s(buf: *mut u8, fmt: *const u8, s: *const u8) -> i32;
    fn rs_ls_core_cb_sprintf_i(buf: *mut u8, fmt: *const u8, v: i32) -> i32;
    fn rs_ls_core_cb_sprintf_si(buf: *mut u8, fmt: *const u8, s: *const u8, v: i32) -> i32;
    fn rs_ls_core_cb_sprintf_ss(buf: *mut u8, fmt: *const u8, a: *const u8, b: *const u8) -> i32;
    fn rs_ls_core_cb_sprintf_us(buf: *mut u8, fmt: *const u8, v: u32, s: *const u8) -> i32;
    fn rs_ls_core_cb_string_buffer() -> *mut u8;
    fn rs_ls_core_cb_xstr(id: i32) -> *const u8;
    #[link_name = "rs_localize_string_or_invalid"] fn rs_ls_core_cb_localize(slot: *mut *mut u8) -> *mut u8;
    // console
    #[link_name = "rs_console_saves_process_command"] fn rs_ls_core_cb_process_command(t: i32);
    fn rs_ls_core_cb_print_to_console(s: *const u8);
    // level globals
    fn rs_ls_core_cb_level_filename() -> *mut u8;
    fn rs_ls_core_cb_level_script_name() -> *mut u8;
    // characters
    fn rs_ls_core_cb_char_name_field(c: *mut u8) -> *const u8;
    fn rs_ls_core_cb_char_type(c: *mut u8) -> i32;
    fn rs_ls_core_cb_char_flags(c: *mut u8) -> u32;
    fn rs_ls_core_cb_char_obj_flags(c: *mut u8) -> u32;
    fn rs_ls_core_cb_char_species(c: *mut u8) -> i32;
    fn rs_ls_core_cb_char_handle(c: *mut u8) -> i32;
    fn rs_ls_core_cb_char_level(c: *mut u8) -> i32;
    #[link_name = "rs_char_records_save_state"] fn rs_ls_core_cb_char_save_state(c: *mut u8, buf: *mut u8) -> i32;
    #[link_name = "rs_char_records_load_state"] fn rs_ls_core_cb_char_load_state(c: *mut u8, buf: *mut u8) -> i32;
    #[link_name = "rs_char_records_state_size"] fn rs_ls_core_cb_character_save_state_size() -> i32;
    fn rs_ls_core_cb_char_ai_reset(c: *mut u8);
    fn rs_ls_core_cb_char_ai_is_mode(c: *mut u8, mode: i32) -> bool;
    fn rs_ls_core_cb_char_ai_target(c: *mut u8) -> i32;
    fn rs_ls_core_cb_char_add_xp(c: *mut u8, xp: i32);
    fn rs_ls_core_cb_char_ai_goals_clear(c: *mut u8);
    fn rs_ls_core_cb_char_ai_go_idle(c: *mut u8);
    fn rs_ls_core_cb_char_clear_action_anims(c: *mut u8);
    fn rs_ls_core_cb_living_first(list: i32) -> *mut u8;
    fn rs_ls_core_cb_living_end(list: i32) -> *mut u8;
    fn rs_ls_core_cb_char_live_next(c: *mut u8) -> *mut u8;
    #[link_name = "rs_living_from_handle"] fn rs_ls_core_cb_living_from_handle(h: i32) -> *mut u8;
    fn rs_ls_core_cb_living_create(kind: i32, ci: i32, a8: i32) -> *mut u8;
    #[link_name = "rs_characterinfo_charinfo_find_by_species"] fn rs_ls_core_cb_charinfo_find_by_species(s: i32) -> i32;
    fn rs_ls_core_cb_charinfo_name(ci: i32) -> *const u8;
    // players
    fn rs_ls_core_cb_player_first(list: i32) -> *mut u8;
    fn rs_ls_core_cb_player_end(list: i32) -> *mut u8;
    fn rs_ls_core_cb_player_next(p: *mut u8) -> *mut u8;
    fn rs_ls_core_cb_player_handle(p: *mut u8) -> i32;
    #[link_name = "rs_player_alloc_slot"] fn rs_ls_core_cb_player_alloc_slot() -> *mut u8;
    #[link_name = "rs_player_init_from_character"] fn rs_ls_core_cb_player_init_from_character(p: *mut u8, c: *mut u8);
    fn rs_ls_core_cb_player_lent_max_hp(p: *mut u8) -> f32;
    fn rs_ls_core_cb_player_set_lent_max_hp(p: *mut u8, v: f32);
    fn rs_ls_core_cb_player_skill_points(p: *mut u8) -> i32;
    fn rs_ls_core_cb_player_set_skill_points(p: *mut u8, v: i32);
    fn rs_ls_core_cb_player_set_skill_cap(p: *mut u8, level: i32);
    fn rs_ls_core_cb_party_remove_member(name: *const u8);
    #[link_name = "rs_party_sort_by_species"] fn rs_ls_core_cb_party_sort_by_species();
    fn rs_ls_core_cb_party_toggle_hold();
    fn rs_ls_core_cb_party_member_join(name: *const u8);
    #[link_name = "rs_ls_common_party_set_level"] fn rs_ls_core_cb_party_set_level(level: i32);
    fn rs_ls_core_cb_party_acquire_item(name: *const u8);
    fn rs_ls_core_cb_party_count_item_type(type_: i32) -> i32;
    // AI groups
    fn rs_ls_core_cb_group(k: i32, count: *mut i32, leader: *mut i32, flags: *mut u32) -> *mut u8;
    fn rs_ls_core_cb_group_member(k: i32, i: i32) -> i32;
    #[link_name = "rs_ai_group_create"] fn rs_ls_core_cb_group_create(c: *mut u8) -> *mut u8;
    #[link_name = "rs_ai_group_add_member"] fn rs_ls_core_cb_group_add_member(g: *mut u8, c: *mut u8);
    fn rs_ls_core_cb_group_set_flags(g: *mut u8, flags: u32);
    #[link_name = "rs_ai_groups_reset"] fn rs_ls_core_cb_groups_reset();
    // objects, items, containers
    fn rs_ls_core_cb_obj_first() -> *mut u8;
    fn rs_ls_core_cb_obj_end() -> *mut u8;
    fn rs_ls_core_cb_obj_next(o: *mut u8) -> *mut u8;
    fn rs_ls_core_cb_obj_type(o: *mut u8) -> i32;
    fn rs_ls_core_cb_item_level_item(it: *mut u8) -> i32;
    fn rs_ls_core_cb_item_in_container(it: *mut u8) -> *mut u8;
    fn rs_ls_core_cb_item_set_active(it: *mut u8, on: bool);
    fn rs_ls_core_cb_container_set_active(c: *mut u8, on: bool);
    fn rs_ls_core_cb_item_is_gold(it: *mut u8) -> bool;
    fn rs_ls_core_cb_item_pos(it: *mut u8, out: *mut f32);
    fn rs_ls_core_cb_item_count(it: *mut u8) -> i32;
    fn rs_ls_core_cb_item_type_index(it: *mut u8) -> i32;
    fn rs_ls_core_cb_item_deinit(it: *mut u8);
    fn rs_ls_core_cb_level_item_flag(i: i32, level: *mut i32) -> *const u8;
    fn rs_ls_core_cb_level_item_name(i: i32) -> *const u8;
    fn rs_ls_core_cb_container(ci: i32) -> *mut u8;
    fn rs_ls_core_cb_cont_type(c: *mut u8) -> i32;
    fn rs_ls_core_cb_cont_num_items(c: *mut u8) -> i32;
    #[link_name = "rs_container_get_item"] fn rs_ls_core_cb_cont_get_item(c: *mut u8, i: i32) -> *mut u8;
    #[link_name = "rs_container_remove_item"] fn rs_ls_core_cb_cont_remove_item(c: *mut u8, it: *mut u8);
    #[link_name = "rs_container_add_item"] fn rs_ls_core_cb_cont_add_item(c: *mut u8, it: *mut u8);
    fn rs_ls_core_cb_cont_deinit(c: *mut u8);
    fn rs_ls_core_cb_cont_pos(c: *mut u8, out: *mut f32);
    fn rs_ls_core_cb_cont_lock(c: *mut u8) -> f32;
    fn rs_ls_core_cb_cont_set_lock(c: *mut u8, v: f32);
    fn rs_ls_core_cb_container_create(pos: *const f32) -> *mut u8;
    fn rs_ls_core_cb_item_obj_spawn(item: *mut u8, pos: *const f32, num: i32) -> *mut u8;
    fn rs_ls_core_cb_num_item_types() -> i32;
    fn rs_ls_core_cb_item_type_name(i: i32) -> *const u8;
    fn rs_ls_core_cb_item_type_flags(i: i32) -> u32;
    fn rs_ls_core_cb_item_type_set_flag0(i: i32, on: bool);
    #[link_name = "rs_item_type_find_by_hash"] fn rs_ls_core_cb_item_type_find_by_hash(h: u32) -> i32;
    fn rs_ls_core_cb_item_display_name(buf: *mut u8, type_: i32);
    fn rs_ls_core_cb_inv_item(i: i32, count: *mut i32, charges: *mut i32) -> *const u8;
    #[link_name = "rs_party_inventory_clear"] fn rs_ls_core_cb_inv_clear();
    fn rs_ls_core_cb_inv_add_type(type_: i32, count: i32, charges: i32);
    fn rs_ls_core_cb_inv_find_type(type_: i32) -> i32;
    fn rs_ls_core_cb_inv_slot_count(slot: i32) -> i32;
    fn rs_ls_core_cb_inv_slot_set_count(slot: i32, v: i32);
    fn rs_ls_core_cb_inv_remove(slot: i32);
    // camera
    fn rs_ls_core_cb_cam_get_state(st: *mut u32);
    fn rs_ls_core_cb_cam_reset_default();
    fn rs_ls_core_cb_cam_restore(st: *const u32, target: *mut u8);
    // script objects, doors, level containers, labels, navpoints
    fn rs_ls_core_cb_so_trigger(so: i32, level: *mut i32) -> *const u8;
    fn rs_ls_core_cb_so_handle(so: i32) -> i32;
    fn rs_ls_core_cb_so_suspended(so: i32) -> i32;
    fn rs_ls_core_cb_so_set_suspended(so: i32);
    fn rs_ls_core_cb_so_resume(so: i32);
    #[link_name = "rs_ls_common_lc_find_by_hash"] fn rs_ls_core_cb_lc_find_by_hash(h: u32) -> i32;
    fn rs_ls_core_cb_lc_object(lc: i32) -> *mut u8;
    fn rs_ls_core_cb_lc_mark_flag(lc: i32);
    fn rs_ls_core_cb_lobj_name(o: *mut u8) -> *const u8;
    fn rs_ls_core_cb_lobj_flags(o: *mut u8) -> u32;
    fn rs_ls_core_cb_num_doors() -> i32;
    fn rs_ls_core_cb_door_lobj(d: i32) -> *mut u8;
    fn rs_ls_core_cb_door_state(d: i32) -> u32;
    fn rs_ls_core_cb_door_apply_pose(d: i32, l: *mut u8, open: bool);
    fn rs_ls_core_cb_door_find(name: *const u8) -> *mut u8;
    fn rs_ls_core_cb_door_command(l: *mut u8, which: i32);
    fn rs_ls_core_cb_label_get(label: *mut u8, xz: *mut f32, layer: *mut i32) -> *const u8;
    #[link_name = "rs_automap_label_alloc"] fn rs_ls_core_cb_label_alloc() -> i32;
    fn rs_ls_core_cb_label_set(index: i32, x: f32, z: f32, layer: i32, text: *const u8);
    fn rs_ls_core_cb_navpoint_rec(n: i32) -> *mut u8;
    fn rs_ls_core_cb_s3dnav(src: *mut u8, pos: *mut f32, heading: *mut f32) -> *const u8;
    fn rs_ls_core_cb_raycast(ray: *const f32, flags: *const u32, t: *mut f32, face: *mut i32) -> i32;
    fn rs_ls_core_cb_face_layer(face: i32) -> i32;
    // the rest
    fn rs_ls_core_cb_thumb_pixels() -> *const u8;
    fn rs_ls_core_cb_hud_quest_updated();
    fn rs_ls_core_cb_dialogue_show_line(buf: *const u8);
    fn rs_ls_core_cb_set_topic_available(topic: *const u8, on: bool);
    fn rs_ls_core_cb_action(a: *mut u8, kind: *mut i32, value: *mut i32, species: *mut i32, flag: *mut *const u8) -> *const u8;
    fn rs_ls_core_cb_call_action_hook(f: usize, a: *mut u8);
    fn rs_ls_core_cb_call_use_hook(f: usize, name: *const u8) -> i8;
    #[link_name = "rs_game_misc_gameseq_get_state"] fn rs_ls_core_cb_gameseq_state() -> i32;
    #[link_name = "rs_vfile_file_change_ext"] fn rs_ls_core_cb_file_change_ext(dst: *mut u8, src: *const u8, ext: *const u8);
    #[link_name = "rs_vfile_file_strip_ext"] fn rs_ls_core_cb_file_strip_ext(dst: *mut u8, src: *const u8);
    fn rs_ls_core_cb_save_prepare();
    fn rs_ls_core_cb_savegame_write(filename: *const u8, desc: *const u8) -> i32;
    fn rs_ls_core_cb_savegame_read(filename: *const u8, slot: i32) -> i32;
    fn rs_ls_core_cb_savegame_read_info(filename: *const u8, level_name: *mut u8, script_name: *mut u8, unk: *mut i32, t: *mut f32, desc: *mut u8) -> i32;
    fn rs_ls_core_cb_effect_name_slot() -> *mut u8;
    #[link_name = "rs_console_saves_level_create_world_effects"] fn rs_ls_core_cb_create_world_effects();
    #[link_name = "rs_ls_common_level_script_reparse"] fn rs_ls_core_cb_level_script_reparse();
    fn rs_ls_core_cb_set_level_music(name: *const u8);
    fn rs_ls_core_cb_display_name(i: i32, text: *mut *const u8) -> *const u8;
    fn rs_ls_core_cb_ambient_count() -> i32;
    fn rs_ls_core_cb_ambient_pause(i: i32, pause: bool);
}
#[inline(always)]
unsafe fn rs_ls_core_cb_char_get_name(c: *mut u8) -> *const u8 { crate::char_records::game::rs_char_records_get_name(c.cast()).cast_const().cast() }
#[inline(always)]
unsafe fn rs_ls_core_cb_char_set_ai_active(c: *mut u8, on: i32) { crate::char_motion::rs_char_motion_set_ai_active(c.cast(), on) }
#[inline(always)]
unsafe fn rs_ls_core_cb_char_set_name(c: *mut u8, name: *const u8) { crate::char_records::game::rs_char_records_set_name(c.cast(), name.cast()) }
#[inline(always)]
unsafe fn rs_ls_core_cb_char_get_current_move(c: *mut u8) -> *mut u8 { crate::char_motion::rs_char_motion_get_current_move(c.cast()).cast() }
#[inline(always)]
unsafe fn rs_ls_core_cb_player_from_handle(h: i32) -> *mut u8 { crate::player::rs_player_from_handle(h).cast() }
#[inline(always)]
unsafe fn rs_ls_core_cb_party_set_leader(p: *mut u8) { crate::player::rs_party_set_leader(p.cast()) }
#[inline(always)]
unsafe fn rs_ls_core_cb_item_create(type_: i32) -> *mut u8 { crate::items::rs_item_create(type_).cast() }
#[inline(always)]
unsafe fn rs_ls_core_cb_item_create_by_name(name: *const u8) -> *mut u8 { crate::items::rs_item_create_by_name(name.cast()).cast() }
#[inline(always)]
unsafe fn rs_ls_core_cb_script_object_find(name: *const u8) -> i32 { crate::ls_common::common::rs_ls_common_script_object_find(name.cast()) }
#[inline(always)]
unsafe fn rs_ls_core_cb_game_change_level(level: *const u8, script: *const u8) { crate::visibility_states::rs_visibility_states_game_change_level(level.cast(), script.cast_mut().cast()) }

// ---- C string and memory helpers (the CRT's, for the C locale) -------------------------------------------------
#[inline]
unsafe fn strlen(p: *const u8) -> usize {
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    n
}
unsafe fn strcpy(d: *mut u8, s: *const u8) {
    let mut i = 0;
    loop {
        let c = *s.add(i);
        *d.add(i) = c;
        if c == 0 {
            break;
        }
        i += 1;
    }
}
unsafe fn strcat(d: *mut u8, s: *const u8) {
    strcpy(d.add(strlen(d)), s);
}
/// strncpy: copies up to n characters, pads with NULs to n; no NUL when s has n or more.
unsafe fn strncpy(d: *mut u8, s: *const u8, n: usize) {
    let mut i = 0;
    while i < n && *s.add(i) != 0 {
        *d.add(i) = *s.add(i);
        i += 1;
    }
    while i < n {
        *d.add(i) = 0;
        i += 1;
    }
}
/// strncat: appends up to n characters of s and a NUL.
unsafe fn strncat(d: *mut u8, s: *const u8, n: usize) {
    let mut e = d.add(strlen(d));
    let mut i = 0;
    while i < n && *s.add(i) != 0 {
        *e = *s.add(i);
        e = e.add(1);
        i += 1;
    }
    *e = 0;
}
#[inline]
unsafe fn memset(d: *mut u8, v: u8, n: usize) {
    core::ptr::write_bytes(d, v, n);
}
#[inline]
unsafe fn memcpy(d: *mut u8, s: *const u8, n: usize) {
    core::ptr::copy_nonoverlapping(s, d, n);
}
#[inline]
unsafe fn memmove(d: *mut u8, s: *const u8, n: usize) {
    core::ptr::copy(s, d, n);
}
#[inline]
unsafe fn rd_i32(p: *const u8) -> i32 {
    core::ptr::read_unaligned(p as *const i32)
}
#[inline]
unsafe fn wr_i32(p: *mut u8, v: i32) {
    core::ptr::write_unaligned(p as *mut i32, v)
}
#[inline]
unsafe fn rd_u32(p: *const u8) -> u32 {
    core::ptr::read_unaligned(p as *const u32)
}
#[inline]
unsafe fn wr_u32(p: *mut u8, v: u32) {
    core::ptr::write_unaligned(p as *mut u32, v)
}
#[inline]
unsafe fn rd_ptr(p: *const u8) -> *mut u8 {
    core::ptr::read_unaligned(p as *const *mut u8)
}
unsafe fn stricmp(a: *const u8, b: *const u8) -> i32 {
    rs_ls_core_cb_stricmp(a, b)
}
/// strpbrk(s, set) != NULL.
unsafe fn has_any(s: *const u8, set: &[u8]) -> bool {
    let mut i = 0;
    while *s.add(i) != 0 {
        if set.contains(&*s.add(i)) {
            return true;
        }
        i += 1;
    }
    false
}
macro_rules! cs {
    ($s:expr) => {
        concat!($s, "\0").as_ptr()
    };
}

#[inline]
unsafe fn sg() -> *mut Savegame {
    core::ptr::addr_of_mut!(savegame_state)
}
#[inline]
unsafe fn lst(level: i32) -> *mut LevelScriptInfo {
    (core::ptr::addr_of_mut!(level_script_table) as *mut LevelScriptInfo).offset(level as isize)
}
#[inline]
unsafe fn save_info(level: i32, slot: i32) -> *mut SaveInfo {
    (core::ptr::addr_of_mut!(conversation_save_table) as *mut usize).offset(((level * 7 + slot) * 4) as isize)
        as *mut SaveInfo
}
#[inline]
unsafe fn quest(i: i32) -> *mut QuestInfo {
    (core::ptr::addr_of_mut!(quest_table) as *mut QuestInfo).offset(i as isize)
}
#[inline]
unsafe fn lvl(s: *mut Savegame, level: i32) -> *mut LevelData {
    (core::ptr::addr_of_mut!((*s).levels) as *mut LevelData).offset(level as isize)
}
#[inline]
unsafe fn conv(s: *mut Savegame, level: i32, slot: i32) -> *mut Section {
    (core::ptr::addr_of_mut!((*s).conversations) as *mut Section).offset((level * 7 + slot) as isize)
}

/// The hash search the flag / int / float lookups expand (savegame_find_hash).
unsafe fn find_hash(hashes: *const u32, count: i32, hash: u32) -> i32 {
    let mut i = 0;
    while i < count {
        if *hashes.offset(i as isize) == hash {
            return i;
        }
        i += 1;
    }
    -1
}
/// conversation_slot_is_mp: a slot name ending in "_m1".
unsafe fn slot_is_mp(name: *const u8) -> bool {
    let len = strlen(name) as i32;
    len >= 3 && stricmp(name.offset((len - 3) as isize), cs!("_m1")) == 0
}
pub unsafe fn remap_item_hash(mut hash: u32) -> u32 {
    let brown = name_hash(cs!("Brown Dragon Scale"));
    let gray = name_hash(cs!("Gray Dragon Scale"));
    let ring = name_hash(cs!("Ring of Preservation"));
    let pres = name_hash(cs!("Preservation Ring"));
    if hash == brown {
        hash = gray;
    }
    if hash == ring {
        hash = pres;
    }
    hash
}
#[inline]
unsafe fn name_hash(name: *const u8) -> u32 {
    rs_ls_core_name_hash_nocase(name) as u32
}

// ---- 0x4cef30 cmd_Preparse_scripts --------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cmd_preparse_scripts() {
    count(F_CMD_PREPARSE_SCRIPTS);
    if calling_a_command_function != 0 {
        rs_ls_core_cb_process_command(0xc1); console_stop!();
        if arg_type & ARG_TRUE != 0 {
            Preparse_scripts = true;
        } else if arg_type & ARG_FALSE != 0 {
            Preparse_scripts = false;
        } else if arg_type & ARG_NONE != 0 {
            let p = core::ptr::addr_of_mut!(Preparse_scripts) as *mut u8;
            *p ^= 1;
        }
    }
    if doing_help_for_comand != 0 {
        let b = rs_ls_core_cb_string_buffer();
        rs_ls_core_cb_sprintf_ss(b, cs!("Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n"),
            cs!("Preparse_scripts"), cs!("Preparse_scripts"));
        rs_ls_core_cb_print_to_console(b);
    }
    if checking_status_for_command != 0 {
        let b = rs_ls_core_cb_string_buffer();
        let v = *(core::ptr::addr_of!(Preparse_scripts) as *const u8) != 0;
        rs_ls_core_cb_sprintf_ss(b, cs!("%s is %s\n"), cs!("Preparse_scripts"), if v { cs!("TRUE") } else { cs!("FALSE") });
        rs_ls_core_cb_print_to_console(b);
    }
}

// ---- 0x4ceff0 report_sizes / 0x4cf260 report_read_sizes ------------------------------------------------------------
unsafe fn sizes(s: *mut Savegame) -> [(*const u8, *const u8, i32); 13] {
    let mut level = (NUM_LEVELS * 4) as i32;
    for i in 0..NUM_LEVELS as i32 {
        level += (*lvl(s, i)).size;
    }
    let mut convs = 0;
    for i in 0..NUM_LEVELS as i32 {
        for j in 0..NUM_SLOTS as i32 {
            convs += (*conv(s, i, j)).size;
        }
    }
    [
        (cs!("thumb_size = %d\n"), cs!("i = %d, thumb_size = %d\n"), (*s).thumbnail.size),
        (cs!("level data size = %d\n"), cs!("i = %d, level data size = %d\n"), level),
        (cs!("conversation data size = %d\n"), cs!("i = %d, conversation data size = %d\n"), convs),
        (cs!("items_size = %d\n"), cs!("i = %d, items_size = %d\n"), (*s).items.size),
        (cs!("inv_size = %d\n"), cs!("i = %d, inv_size = %d\n"), (*s).inventory.size),
        (cs!("le_size = %d\n"), cs!("i = %d, le_size = %d\n"), (*s).living.size),
        (cs!("camera_size = %d\n"), cs!("i = %d, camera_size = %d\n"), (*s).camera.size),
        (cs!("item_object_size = %d\n"), cs!("i = %d, item_object_size = %d\n"), (*s).item_objects.size),
        (cs!("quest_flag_size = %d\n"), cs!("i = %d, quest_flag_size = %d\n"), (*s).quest_flags.size),
        (cs!("level_item_size = %d\n"), cs!("i = %d, level_item_size = %d\n"), (*s).level_item_hashes.size),
        (cs!("two_stage_size = %d\n"), cs!("i = %d, two_stage_size = %d\n"), (*s).two_stage.size),
        (cs!("automap_labels_size = %d\n"), cs!("i = %d, automap_labels_size = %d\n"), (*s).map_labels.size),
        (cs!("hot_buttons_size = %d\n"), cs!("i = %d, hot_buttons_size = %d\n"), (*s).hot_buttons.size),
    ]
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_report_sizes(s: *mut Savegame, off: *mut i32) {
    count(F_REPORT_SIZES);
    report_sizes(s, off)
}
unsafe fn report_sizes(s: *mut Savegame, off: *mut i32) {
    // The C++ computes each sum just before its printf; the sums read only sizes, so computing them first is the same.
    for (text, _, v) in sizes(s) {
        rs_ls_core_cb_printf_i(text, v);
        wr_i32((*s).header.data.offset(*off as isize), v);
        *off += 4;
    }
    rs_ls_core_cb_printf_u(cs!("Script_filenames_tbl_checksum = %u\n"), Script_filenames_tbl_checksum);
    wr_u32((*s).header.data.offset(*off as isize), Script_filenames_tbl_checksum);
    *off += 4;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_report_read_sizes(s: *mut Savegame, off: *mut i32) -> i32 {
    count(F_REPORT_READ_SIZES);
    report_read_sizes(s, off)
}
unsafe fn report_read_sizes(s: *mut Savegame, off: *mut i32) -> i32 {
    for (i, (_, text, v)) in sizes(s).into_iter().enumerate() {
        let saved = rd_i32((*s).header.data.offset(*off as isize));
        *off += 4;
        // round 20: a save with other items is read all the same (mods/saves.rs)
        if saved != v && !(i == 3 && crate::mods::saves::is_items_size(saved)) {
            rs_ls_core_cb_printf_ii(text, saved, v);
            return 0;
        }
    }
    *off += 4;
    1
}

// ---- LENT helpers --------------------------------------------------------------------------------------------------
const LIST_LIVE: i32 = 0;
const LIST_INACTIVE: i32 = 1;
const LIST_PARTY: i32 = 0;
const LIST_OTHER: i32 = 1;

/// 0x4cf500 write_party_state: the 0x24-byte record (the bit fields packed as the C++ struct, D16800).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_write_party_state(s: *mut Savegame, off: *mut i32) {
    count(F_WRITE_PARTY_STATE);
    write_party_state(s, off)
}
unsafe fn write_party_state(s: *mut Savegame, off: *mut i32) {
    let mut members: u32 = 0;
    let combat = combat_mode as u32;
    let solo = (game_flags & GF_SOLO_MODE != 0) as u32;
    let mut summon_controlled: u32 = 0;
    let cc = cur_character;
    let selected: i32 = if rs_ls_core_cb_char_flags(cc) & CF_SUMMON != 0 { -1 } else { rs_ls_core_cb_char_species(cc) };
    let mut summon: i32 = -1;
    let mut name = [0u8; 0x20];
    let end = rs_ls_core_cb_player_end(LIST_PARTY);
    let mut p = rs_ls_core_cb_player_first(LIST_PARTY);
    while p != end {
        let c = rs_ls_core_cb_living_from_handle(rs_ls_core_cb_player_handle(p));
        if rs_ls_core_cb_char_flags(c) & CF_SUMMON == 0 {
            members |= 1u32.wrapping_shl(rs_ls_core_cb_char_species(c) as u32);
        }
        p = rs_ls_core_cb_player_next(p);
    }
    if !cur_summon.is_null() {
        summon = rs_ls_core_cb_char_species(cur_summon);
        summon_controlled = (!summon_player.is_null()) as u32;
        strcpy(name.as_mut_ptr(), rs_ls_core_cb_char_get_name(cur_summon));
    }
    let end = rs_ls_core_cb_player_end(LIST_OTHER);
    let mut p = rs_ls_core_cb_player_first(LIST_OTHER);
    while p != end {
        let c = rs_ls_core_cb_living_from_handle(rs_ls_core_cb_player_handle(p));
        members |= 1u32.wrapping_shl(rs_ls_core_cb_char_species(c) as u32);
        p = rs_ls_core_cb_player_next(p);
    }
    let word = (members & 0xf) | (combat & 1) << 4 | (solo & 1) << 5 | (summon_controlled & 1) << 6
        | ((selected as u32) & 7) << 7 | ((summon as u32) & 0x3f_ffff) << 10;
    let d = (*s).living.data.offset(*off as isize);
    wr_u32(d, word);
    memcpy(d.add(4), name.as_ptr(), 0x20);
    *off += 0x24;
}
/// The unpacked party state.
struct PartyState {
    members: u32,
    combat_mode: u32,
    solo: u32,
    summon_controlled: u32,
    selected: i32,
    summon: i32,
    name: [u8; 0x20],
}
unsafe fn unpack_party_state(p: *const u8) -> PartyState {
    let w = rd_u32(p);
    let mut name = [0u8; 0x20];
    memcpy(name.as_mut_ptr(), p.add(4), 0x20);
    PartyState {
        members: w & 0xf,
        combat_mode: (w >> 4) & 1,
        solo: (w >> 5) & 1,
        summon_controlled: (w >> 6) & 1,
        selected: ((w << 22) as i32) >> 29,
        summon: (w as i32) >> 10,
        name,
    }
}
/// 0x4cf680 read_party_state: the record copied out (the glue returns it by value).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_read_party_state(s: *mut Savegame, off: *mut i32, out: *mut u8) {
    count(F_READ_PARTY_STATE);
    memcpy(out, (*s).living.data.offset(*off as isize), 0x24);
    *off += 0x24;
}

/// 0x4cf6c0 write_character.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_write_character(s: *mut Savegame, c: *mut u8, off: *mut i32) -> i32 {
    count(F_WRITE_CHARACTER);
    write_character(s, c, off)
}
unsafe fn write_character(s: *mut Savegame, c: *mut u8, off: *mut i32) -> i32 {
    let hash = name_hash(rs_ls_core_cb_char_get_name(c));
    wr_u32((*s).living.data.offset(*off as isize), hash);
    *off += 4;
    rs_ls_core_cb_printf_si(cs!("saving %s (%d)\n"), rs_ls_core_cb_char_get_name(c), hash as i32);
    let size = rs_ls_core_cb_char_save_state(c, (*s).living.data.offset(*off as isize));
    *off += rs_ls_core_cb_character_save_state_size();
    if size > rs_ls_core_cb_character_save_state_size() {
        return 0;
    }
    if rs_ls_core_cb_char_type(c) == 7 {
        let p = rs_ls_core_cb_player_from_handle(rs_ls_core_cb_char_handle(c));
        let hp = rs_ls_core_cb_player_lent_max_hp(p);
        wr_u32((*s).living.data.offset(*off as isize), hp.to_bits());
        *off += 4;
        wr_i32((*s).living.data.offset(*off as isize), rs_ls_core_cb_player_skill_points(p));
        *off += 4;
    }
    1
}
unsafe fn find_living_by_hash(hash: u32) -> *mut u8 {
    let end = rs_ls_core_cb_living_end(LIST_LIVE);
    let mut c = rs_ls_core_cb_living_first(LIST_LIVE);
    while c != end {
        if hash == name_hash(rs_ls_core_cb_char_get_name(c)) {
            return c;
        }
        c = rs_ls_core_cb_char_live_next(c);
    }
    null_mut()
}
/// 0x4cf790 read_character.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_read_character(s: *mut Savegame, off: *mut i32) -> i32 {
    count(F_READ_CHARACTER);
    read_character(s, off)
}
unsafe fn read_character(s: *mut Savegame, off: *mut i32) -> i32 {
    let mut p: *mut u8 = null_mut();
    let hash = rd_u32((*s).living.data.offset(*off as isize));
    *off += 4;
    let c = find_living_by_hash(hash);
    if c.is_null() {
        // round 20: a character the level does not have (a mod's, now off) is passed over; the party's members (type 7) must be there
        if rd_i32((*s).living.data.offset(*off as isize)) == 7 {
            return 0;
        }
        crate::mods::game::lost_character(hash);
        *off += rs_ls_core_cb_character_save_state_size();
        return 1;
    }
    crate::mods::game::save_record((*s).living.data.offset(*off as isize), rs_ls_core_cb_character_save_state_size());
    if rs_ls_core_cb_char_type(c) == 7 {
        p = rs_ls_core_cb_player_alloc_slot();
        if p.is_null() {
            return 0;
        }
        rs_ls_core_cb_player_init_from_character(p, c);
    }
    let size = rs_ls_core_cb_char_load_state(c, (*s).living.data.offset(*off as isize));
    *off += rs_ls_core_cb_character_save_state_size();
    if size > rs_ls_core_cb_character_save_state_size() {
        return 0;
    }
    if rs_ls_core_cb_char_type(c) == 7 {
        if p.is_null() {
            return 0;
        }
        rs_ls_core_cb_player_set_lent_max_hp(p, f32::from_bits(rd_u32((*s).living.data.offset(*off as isize))));
        *off += 4;
        rs_ls_core_cb_player_set_skill_points(p, rd_i32((*s).living.data.offset(*off as isize)));
        *off += 4;
        rs_ls_core_cb_player_set_skill_cap(p, rs_ls_core_cb_char_level(c));
        if rs_ls_core_cb_char_flags(c) & CF_SUMMON != 0 {
            summon_player = p;
        }
    }
    1
}

/// 0x4cf8d0 write_groups.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_write_groups(s: *mut Savegame, off: *mut i32) {
    count(F_WRITE_GROUPS);
    write_groups(s, off)
}
unsafe fn write_groups(s: *mut Savegame, off: *mut i32) {
    let start = *off;
    let mut n = 0;
    let d = (*s).living.data;
    wr_i32(d.offset(*off as isize), 0);
    *off += 4;
    for k in 0..10 {
        let (mut gc, mut leader, mut flags) = (0i32, 0i32, 0u32);
        rs_ls_core_cb_group(k, &mut gc, &mut leader, &mut flags);
        // EDITOR_FIX: (Ctrl+S) the script editor's Load and Del take characters away and leave the group: one without its leader cannot
        // be saved (the original read through NULL), nor can a member who is gone.
        let here = |h: i32| !rs_ls_core_cb_living_from_handle(h).is_null();
        if gc > 0 && here(leader) {
            wr_u32(d.offset(*off as isize), name_hash(rs_ls_core_cb_char_get_name(rs_ls_core_cb_living_from_handle(leader))));
            *off += 4;
            let gone = (0..gc).map(|i| rs_ls_core_cb_group_member(k, i)).filter(|&m| m != leader && !here(m)).count() as i32;
            wr_i32(d.offset(*off as isize), gc - 1 - gone);
            *off += 4;
            for i in 0..gc {
                let m = rs_ls_core_cb_group_member(k, i);
                if m != leader && here(m) {
                    wr_u32(d.offset(*off as isize), name_hash(rs_ls_core_cb_char_get_name(rs_ls_core_cb_living_from_handle(m))));
                    *off += 4;
                }
            }
            wr_u32(d.offset(*off as isize), flags);
            *off += 4;
            n += 1;
        }
    }
    let end = *off;
    *off = start;
    wr_i32(d.offset(*off as isize), n);
    *off = end;
}
/// 0x4cfa00 read_groups.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_read_groups(s: *mut Savegame, off: *mut i32) -> i32 {
    count(F_READ_GROUPS);
    read_groups(s, off)
}
unsafe fn read_groups(s: *mut Savegame, off: *mut i32) -> i32 {
    let d = (*s).living.data;
    let n = rd_i32(d.offset(*off as isize));
    *off += 4;
    for _ in 0..n.max(0) {
        let hash = rd_u32(d.offset(*off as isize));
        *off += 4;
        let c = find_living_by_hash(hash);
        if c.is_null() {
            // round 20: the group of a leader who is not there (read_character) is passed over
            let members = rd_i32(d.offset(*off as isize));
            if !(0..=MAX_LIVING).contains(&members) {
                return 0;
            }
            *off += 4 + members * 4 + 4;
            continue;
        }
        let g = rs_ls_core_cb_group_create(c);
        let members = rd_i32(d.offset(*off as isize));
        *off += 4;
        let mut j = 0;
        while j < members {
            let hash = rd_u32(d.offset(*off as isize));
            *off += 4;
            let c = find_living_by_hash(hash);
            if !c.is_null() {
                rs_ls_core_cb_group_add_member(g, c);
            }
            j += 1;
        }
        rs_ls_core_cb_group_set_flags(g, rd_u32(d.offset(*off as isize)));
        *off += 4;
    }
    1
}

// ---- The object and the per-level data -----------------------------------------------------------------------------
/// 0x4cfbb0 init_buffer.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_init_buffer(s: *mut Savegame, buf: *mut u8, size: i32) {
    count(F_INIT_BUFFER);
    (*s).buffer = buf;
    (*s).buffer_size = size;
    clear_buffer(s);
}
/// 0x4cfbd0 data_offset: the bit offset of an entry (0 flag, 1 automap bit, 2 int, 3 float).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_data_offset(s: *mut Savegame, level: i32, type_: i32, index: i32) -> i32 {
    count(F_DATA_OFFSET);
    data_offset(s, level, type_, index)
}
unsafe fn data_offset(s: *mut Savegame, level: i32, type_: i32, index: i32) -> i32 {
    let l = lvl(s, level);
    let mut offset: i32 = 0;
    if type_ == 3 {
        offset = (*l).num_ints.wrapping_mul(32);
    }
    if type_ == 3 || type_ == 2 {
        offset = offset.wrapping_add((*l).num_bits as i32);
    }
    if type_ == 3 || type_ == 2 || type_ == 1 {
        offset = offset.wrapping_add((*l).num_flags as i32);
    }
    match type_ {
        0 | 1 => offset = offset.wrapping_add(index),
        2 | 3 => offset = (offset.wrapping_add(7) & !7).wrapping_add(index.wrapping_mul(32)),
        _ => {}
    }
    offset
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_get_visit_count(s: *mut Savegame, level: i32) -> i32 {
    count(F_GET_VISIT_COUNT);
    get_visit_count(s, level)
}
unsafe fn get_visit_count(s: *mut Savegame, level: i32) -> i32 {
    if level >= 0 && level < NUM_LEVELS as i32 && !(*s).visit_counts.is_null() {
        return *(*s).visit_counts.offset(level as isize);
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_set_visit_count(s: *mut Savegame, level: i32, n: i32) {
    count(F_SET_VISIT_COUNT);
    set_visit_count(s, level, n)
}
unsafe fn set_visit_count(s: *mut Savegame, level: i32, n: i32) {
    if level >= 0 && level < NUM_LEVELS as i32 && !(*s).visit_counts.is_null() {
        *(*s).visit_counts.offset(level as isize) = n;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_inc_visit_count(s: *mut Savegame, level: i32) {
    count(F_INC_VISIT_COUNT);
    set_visit_count(s, level, get_visit_count(s, level).wrapping_add(1));
}
#[inline]
unsafe fn level_ok(s: *mut Savegame, level: i32) -> bool {
    level >= 0 && level < NUM_LEVELS as i32 && !(*lvl(s, level)).data.is_null()
}
#[inline]
unsafe fn bit_of(data: *mut u8, index: i32) -> i32 {
    ((*data.offset((index >> 3) as isize) as i32 & (1 << (index & 7))) != 0) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_get_flag(s: *mut Savegame, level: i32, name: *const u8) -> i32 {
    count(F_GET_FLAG);
    get_flag(s, level, name)
}
unsafe fn get_flag(s: *mut Savegame, level: i32, name: *const u8) -> i32 {
    if !level_ok(s, level) {
        return 0;
    }
    let hash = name_hash(name);
    let t = lst(level);
    let index = find_hash((*t).flag_hashes, (*t).num_flags, hash);
    if index < 0 {
        return 0;
    }
    let index = data_offset(s, level, 0, index);
    bit_of((*lvl(s, level)).data, index)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_set_flag(s: *mut Savegame, level: i32, name: *const u8, value: bool) {
    count(F_SET_FLAG);
    set_flag(s, level, name, value)
}
unsafe fn set_flag(s: *mut Savegame, level: i32, name: *const u8, value: bool) {
    if !level_ok(s, level) {
        return;
    }
    let hash = name_hash(name);
    let t = lst(level);
    let index = find_hash((*t).flag_hashes, (*t).num_flags, hash);
    if index < 0 {
        return;
    }
    let index = data_offset(s, level, 0, index);
    let p = (*lvl(s, level)).data.offset((index >> 3) as isize);
    let mask = 1i32 << (index & 7);
    if value {
        *p = (*p as i32 | mask) as u8;
        quest_evaluate(s, hash);
    } else {
        *p = (*p as i32 & !mask) as u8;
    }
    refresh_object_flags();
    refresh_character_flags();
}
/// 0x4cfe00 savegame_refresh_object_flags.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_refresh_object_flags() {
    count(F_REFRESH_OBJECT_FLAGS);
    refresh_object_flags()
}
unsafe fn refresh_object_flags() {
    let end = rs_ls_core_cb_obj_end();
    let mut o = rs_ls_core_cb_obj_first();
    while o != end {
        if rs_ls_core_cb_obj_type(o) == OBJ_TYPE_ITEM {
            let li = rs_ls_core_cb_item_level_item(o);
            if li >= 0 {
                let mut flag_level = 0;
                let flag = rs_ls_core_cb_level_item_flag(li, &mut flag_level);
                if flag_level != -1 {
                    let on = get_flag(sg(), flag_level, flag) != 0;
                    let c = rs_ls_core_cb_item_in_container(o);
                    if !c.is_null() {
                        rs_ls_core_cb_container_set_active(c, on);
                    } else {
                        rs_ls_core_cb_item_set_active(o, on);
                    }
                }
            }
        }
        o = rs_ls_core_cb_obj_next(o);
    }
}
/// 0x4cfea0 savegame_refresh_character_flags.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_refresh_character_flags() {
    count(F_REFRESH_CHARACTER_FLAGS);
    refresh_character_flags()
}
unsafe fn refresh_character_flags() {
    let end = rs_ls_core_cb_living_end(LIST_LIVE);
    let mut c = rs_ls_core_cb_living_first(LIST_LIVE);
    while c != end {
        if rs_ls_core_cb_char_type(c) != 7 {
            let so = rs_ls_core_cb_script_object_find(rs_ls_core_cb_char_name_field(c));
            if so >= 0 {
                let mut tl = 0;
                let trig = rs_ls_core_cb_so_trigger(so, &mut tl);
                if tl != -1 {
                    let on = get_flag(sg(), tl, trig) != 0;
                    rs_ls_core_cb_char_set_ai_active(c, on as i32);
                }
            }
        }
        c = rs_ls_core_cb_char_live_next(c);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_get_bit(s: *mut Savegame, level: i32, index: i32) -> i32 {
    count(F_GET_BIT);
    if !level_ok(s, level) {
        return 0;
    }
    if (index as u32) >= (*lvl(s, level)).num_bits.wrapping_shl(3) {
        return 0;
    }
    let index = data_offset(s, level, 1, index);
    bit_of((*lvl(s, level)).data, index)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_set_bit(s: *mut Savegame, level: i32, index: i32, value: bool) {
    count(F_SET_BIT);
    if !level_ok(s, level) {
        return;
    }
    let l = lvl(s, level);
    if (index as u32) >= (*l).num_bits.wrapping_shl(3) {
        return;
    }
    let offset = data_offset(s, level, 1, index);
    let byte = offset >> 3;
    let mask = 1i32 << (offset & 7);
    if byte >= (*l).size {
        rs_ls_core_cb_printf_set_bit(index, byte, level, (*lst(level)).name, (*l).size);
    }
    let p = (*l).data.offset(byte as isize);
    if value {
        *p = (*p as i32 | mask) as u8;
    } else {
        *p = (*p as i32 & !mask) as u8;
    }
}
unsafe fn var_ptr(s: *mut Savegame, level: i32, type_: i32, name: *const u8) -> *mut u8 {
    if !level_ok(s, level) {
        return null_mut();
    }
    let hash = name_hash(name);
    let t = lst(level);
    let index = if type_ == 2 {
        find_hash((*t).int_hashes, (*t).num_ints, hash)
    } else {
        find_hash((*t).float_hashes, (*t).num_floats, hash)
    };
    if index < 0 {
        return null_mut();
    }
    (*lvl(s, level)).data.offset((data_offset(s, level, type_, index) >> 3) as isize)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_get_int(s: *mut Savegame, level: i32, name: *const u8) -> i32 {
    count(F_GET_INT);
    let p = var_ptr(s, level, 2, name);
    if p.is_null() { 0 } else { rd_i32(p) }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_set_int(s: *mut Savegame, level: i32, name: *const u8, value: i32) {
    count(F_SET_INT);
    let p = var_ptr(s, level, 2, name);
    if !p.is_null() {
        wr_i32(p, value);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_get_float(s: *mut Savegame, level: i32, name: *const u8) -> f32 {
    count(F_GET_FLOAT);
    let p = var_ptr(s, level, 3, name);
    if p.is_null() { 0.0 } else { f32::from_bits(rd_u32(p)) }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_set_float(s: *mut Savegame, level: i32, name: *const u8, value: f32) {
    count(F_SET_FLOAT);
    let p = var_ptr(s, level, 3, name);
    if !p.is_null() {
        wr_u32(p, value.to_bits());
    }
}
/// 0x4d0240 find_flag_level: the flag's bit in the first level whose list has the hash (no data pointer test).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_find_flag_level(s: *mut Savegame, hash: u32) -> i32 {
    count(F_FIND_FLAG_LEVEL);
    find_flag_level(s, hash)
}
unsafe fn find_flag_level(s: *mut Savegame, hash: u32) -> i32 {
    let mut index = -1;
    for level in 0..NUM_LEVELS as i32 {
        let t = lst(level);
        let mut i = 0;
        while i < (*t).num_flags {
            if *(*t).flag_hashes.offset(i as isize) == hash {
                index = i;
                break;
            }
            i += 1;
        }
        if index >= 0 {
            let index = data_offset(s, level, 0, index);
            return bit_of((*lvl(s, level)).data, index);
        }
    }
    0
}

// ---- Conversation blocks ---------------------------------------------------------------------------------------------
#[inline]
unsafe fn conv_ok(s: *mut Savegame, level: i32, slot: i32) -> bool {
    level >= 0 && level < NUM_LEVELS as i32 && !(*s).conversation_data.is_null() && slot >= 0 && slot < NUM_SLOTS as i32
        && !(*save_info(level, slot)).name.is_null()
}
/// 0x4d02d0 init_conversation_slot.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_init_conversation_slot(s: *mut Savegame, level: i32, slot: i32, speakers: *mut u8) {
    count(F_INIT_CONVERSATION_SLOT);
    if !conv_ok(s, level, slot) {
        return;
    }
    let info = save_info(level, slot);
    let data = (*conv(s, level, slot)).data;
    let counts_off = (*info).num_speakers * 4 + 4;
    let topics_off = counts_off + (*info).num_speakers * 4;
    if rd_i32(data) != 0 {
        return;
    }
    let mut num_topics = 0;
    let mut sp = speakers;
    let mut i = 0;
    while !sp.is_null() {
        let mut n = 0;
        wr_u32(data.offset((4 + i * 4) as isize), name_hash(rd_ptr(sp.add(SPK_NAME))));
        let mut t = rd_ptr(sp.add(SPK_TOPICS));
        while !t.is_null() {
            wr_u32(data.offset((topics_off + num_topics * 4) as isize), name_hash(rd_ptr(t.add(TOP_NAME))));
            n += 1;
            num_topics += 1;
            t = rd_ptr(t.add(TOP_NEXT));
        }
        wr_i32(data.offset((counts_off + i * 4) as isize), n);
        sp = rd_ptr(sp.add(SPK_NEXT));
        i += 1;
    }
    wr_i32(data, 1);
    let mut i = 0;
    while i < NUM_SLOTS as i32 {
        if i != slot {
            if (*save_info(level, i)).name.is_null() {
                return;
            }
            if has_conversation_data(s, level, i) {
                break;
            }
        }
        i += 1;
    }
    if i >= NUM_SLOTS as i32 {
        return;
    }
    let mut sp = speakers;
    while !sp.is_null() {
        let flags = sp.add(SPK_FLAGS) as *mut u16;
        if core::ptr::read_unaligned(flags) & CFLAG_PERSISTENT != 0 {
            let name = rd_ptr(sp.add(SPK_NAME));
            let bit = get_speaker_bit(s, level, i, name, 0);
            set_speaker_bit(s, level, slot, name, 0, bit != 0, false);
            let f = core::ptr::read_unaligned(flags);
            core::ptr::write_unaligned(flags, if bit != 0 { f | CFLAG_IMPORTANT } else { f & !CFLAG_IMPORTANT });
            let mut t = rd_ptr(sp.add(SPK_TOPICS));
            while !t.is_null() {
                let tname = rd_ptr(t.add(TOP_NAME));
                for kind in 0..4 {
                    let bit = get_topic_bit(s, level, i, name, tname, kind);
                    // D17002: the source slot i, as the binary (the bit goes back where it was read).
                    set_topic_bit(s, level, i, name, tname, kind, bit != 0, false);
                    let tf = t.add(TOP_FLAGS) as *mut u32;
                    let v = core::ptr::read_unaligned(tf);
                    let m = match kind { 0 => 1, 1 => 8, 2 => 0x20, _ => 0 };
                    if kind < 3 {
                        core::ptr::write_unaligned(tf, if bit != 0 { v | m } else { v & !m });
                    } else if bit != 0 {
                        core::ptr::write_unaligned(sp.add(SPK_GREETING) as *mut *mut u8, t);
                    }
                }
                t = rd_ptr(t.add(TOP_NEXT));
            }
        }
        sp = rd_ptr(sp.add(SPK_NEXT));
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_has_conversation_data(s: *mut Savegame, level: i32, slot: i32) -> bool {
    count(F_HAS_CONVERSATION_DATA);
    has_conversation_data(s, level, slot)
}
unsafe fn has_conversation_data(s: *mut Savegame, level: i32, slot: i32) -> bool {
    if !conv_ok(s, level, slot) {
        return false;
    }
    rd_i32((*conv(s, level, slot)).data) != 0
}
/// The speaker search of get / set_speaker_bit: the speaker's index, or -1; and the speaker bits' offset.
unsafe fn speaker_index(s: *mut Savegame, level: i32, slot: i32, speaker: *const u8) -> Option<(i32, i32, *mut u8)> {
    let info = save_info(level, slot);
    let data = (*conv(s, level, slot)).data;
    let bits_off = ((*info).num_topics + 2 * (*info).num_speakers) * 4 + 4;
    if rd_i32(data) == 0 {
        return None;
    }
    let hash = name_hash(speaker);
    let n = (*info).num_speakers;
    let mut i = 0;
    while i < n {
        if rd_u32(data.offset((4 + i * 4) as isize)) == hash {
            break;
        }
        i += 1;
    }
    if i >= n { None } else { Some((i, bits_off, data)) }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_get_speaker_bit(s: *mut Savegame, level: i32, slot: i32, speaker: *const u8, kind: i32) -> i32 {
    count(F_GET_SPEAKER_BIT);
    get_speaker_bit(s, level, slot, speaker, kind)
}
unsafe fn get_speaker_bit(s: *mut Savegame, level: i32, slot: i32, speaker: *const u8, kind: i32) -> i32 {
    if !conv_ok(s, level, slot) || get_visit_count(s, level) <= 0 {
        return 0;
    }
    let Some((i, bits_off, data)) = speaker_index(s, level, slot, speaker) else { return 0 };
    let bit = i + kind;
    ((1i32 << (bit & 7)) & *data.offset(((bit >> 3) + bits_off) as isize) as i32 != 0) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_set_speaker_bit(s: *mut Savegame, level: i32, slot: i32, speaker: *const u8, kind: i32,
    value: bool, propagate: bool) {
    count(F_SET_SPEAKER_BIT);
    set_speaker_bit(s, level, slot, speaker, kind, value, propagate)
}
unsafe fn set_speaker_bit(s: *mut Savegame, level: i32, slot: i32, speaker: *const u8, kind: i32, value: bool, propagate: bool) {
    if !conv_ok(s, level, slot) || get_visit_count(s, level) <= 0 {
        return;
    }
    let Some((i, bits_off, data)) = speaker_index(s, level, slot, speaker) else { return };
    let bit = i + kind;
    let mask = 1i32 << (bit & 7);
    let p = data.offset(((bit >> 3) + bits_off) as isize);
    *p = if value { (*p as i32 | mask) as u8 } else { (*p as i32 & !mask) as u8 };
    if !propagate {
        return;
    }
    for j in 0..NUM_SLOTS as i32 {
        if j == slot {
            continue;
        }
        let name = (*save_info(level, j)).name;
        if name.is_null() {
            return;
        }
        if slot_is_mp(name) {
            continue;
        }
        if has_conversation_data(s, level, j) {
            set_speaker_bit(s, level, j, speaker, kind, value, false);
        }
    }
}
/// The topic search of get / set_topic_bit: the topic's bit index (kind + 4 * topic), or -1; and the bits' offset.
unsafe fn topic_bit_index(s: *mut Savegame, level: i32, slot: i32, speaker: *const u8, topic: *const u8, kind: i32) -> Option<(i32, i32, *mut u8)> {
    let info = save_info(level, slot);
    let data = (*conv(s, level, slot)).data;
    let ns = (*info).num_speakers;
    let counts_off = ns * 4 + 4;
    let topics_off = counts_off + ns * 4;
    let bits_off = topics_off + ((ns + 7) & !7) + (*info).num_topics * 4;
    if rd_i32(data) == 0 {
        return None;
    }
    let hash = name_hash(speaker);
    let mut count_ = 0;
    let mut first = 0;
    let mut i = 0;
    while i < ns {
        let h = rd_u32(data.offset((4 + i * 4) as isize));
        count_ = rd_i32(data.offset((counts_off + i * 4) as isize));
        if hash == h {
            break;
        }
        first += count_;
        i += 1;
    }
    if i >= ns {
        return None;
    }
    let hash = name_hash(topic);
    let mut j = 0;
    while j < count_ {
        if hash == rd_u32(data.offset((topics_off + (first + j) * 4) as isize)) {
            break;
        }
        j += 1;
    }
    if j >= count_ {
        return None;
    }
    Some((kind + (j + first) * 4, bits_off, data))
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_get_topic_bit(s: *mut Savegame, level: i32, slot: i32, speaker: *const u8,
    topic: *const u8, kind: i32) -> i32 {
    count(F_GET_TOPIC_BIT);
    get_topic_bit(s, level, slot, speaker, topic, kind)
}
unsafe fn get_topic_bit(s: *mut Savegame, level: i32, slot: i32, speaker: *const u8, topic: *const u8, kind: i32) -> i32 {
    if !conv_ok(s, level, slot) || get_visit_count(s, level) <= 0 {
        return 0;
    }
    let Some((i, bits_off, data)) = topic_bit_index(s, level, slot, speaker, topic, kind) else { return 0 };
    (*data.offset((bits_off + (i >> 3)) as isize) as i32 & (1 << (i & 7)) != 0) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_set_topic_bit(s: *mut Savegame, level: i32, slot: i32, speaker: *const u8,
    topic: *const u8, kind: i32, value: bool, propagate: bool) {
    count(F_SET_TOPIC_BIT);
    set_topic_bit(s, level, slot, speaker, topic, kind, value, propagate)
}
unsafe fn set_topic_bit(s: *mut Savegame, level: i32, slot: i32, speaker: *const u8, topic: *const u8, kind: i32,
    value: bool, propagate: bool) {
    if !conv_ok(s, level, slot) || get_visit_count(s, level) <= 0 {
        return;
    }
    let Some((i, bits_off, data)) = topic_bit_index(s, level, slot, speaker, topic, kind) else { return };
    let mask = 1i32 << (i & 7);
    let p = data.offset(((i >> 3) + bits_off) as isize);
    *p = if value { (*p as i32 | mask) as u8 } else { (*p as i32 & !mask) as u8 };
    if !propagate {
        return;
    }
    for j in 0..NUM_SLOTS as i32 {
        if j == slot {
            continue;
        }
        let name = (*save_info(level, j)).name;
        if name.is_null() {
            return;
        }
        if slot_is_mp(name) {
            continue;
        }
        if has_conversation_data(s, level, j) {
            set_topic_bit(s, level, j, speaker, topic, kind, value, false);
        }
    }
}

// ---- Quests, level items -----------------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_get_quest_bit(s: *mut Savegame, q: i32) -> i32 {
    count(F_GET_QUEST_BIT);
    get_quest_bit(s, q)
}
unsafe fn get_quest_bit(s: *mut Savegame, q: i32) -> i32 {
    (*(*s).quest_flags.data.offset((q / 8) as isize) as i32 & 1i32.wrapping_shl((q % 8) as u32) != 0) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_set_quest_bit(s: *mut Savegame, q: i32, value: bool) {
    count(F_SET_QUEST_BIT);
    set_quest_bit(s, q, value)
}
unsafe fn set_quest_bit(s: *mut Savegame, q: i32, value: bool) {
    let p = (*s).quest_flags.data.offset((q / 8) as isize);
    // `1 << bit` as a byte: a negative quest's bit % 8 is negative, a shift the C++ makes with cl & 31.
    let m = (1u32.wrapping_shl((q % 8) as u32)) as u8;
    if !value && *p & m != 0 {
        crate::encyclopedia::record::quest_left(s, q); // round 23: [Game] Encyclopedia
    }
    if value {
        *p |= m;
    } else {
        *p &= !m;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_quest_evaluate(s: *mut Savegame, flag_hash: u32) {
    count(F_QUEST_EVALUATE);
    quest_evaluate(s, flag_hash)
}
unsafe fn quest_evaluate(s: *mut Savegame, flag_hash: u32) {
    rs_ls_core_cb_printf(cs!("Evaluating quests!\n"));
    let mut i = 0;
    while i < quest_count {
        let q = quest(i);
        let inv = (*q).invalidate_step as i32;
        if inv >= 0 && (*(core::ptr::addr_of!((*q).steps) as *const QuestStep).offset(inv as isize)).flag_hash == flag_hash {
            rs_ls_core_cb_printf(cs!("INVALIDATING QUEST!\n"));
            set_quest_bit(s, i, false);
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_item_add(s: *mut Savegame, name: *const u8) -> i32 {
    count(F_LEVEL_ITEM_ADD);
    level_item_add(s, name)
}
unsafe fn level_item_add(s: *mut Savegame, name: *const u8) -> i32 {
    let hash = name_hash(name);
    let d = (*s).level_item_hashes.data;
    let n = rd_i32(d);
    let mut i = 0;
    let mut off = 4;
    while i < n {
        let h = rd_u32(d.offset(off as isize));
        off += 4;
        if hash == h {
            return 1;
        }
        i += 1;
    }
    if i < MAX_LEVEL_ITEMS {
        wr_u32(d.offset(off as isize), hash);
        wr_i32(d, n + 1);
        return 1;
    }
    0
}
unsafe fn level_item_index(d: *mut u8, hash: u32) -> (i32, i32) {
    let n = rd_i32(d);
    let mut i = 0;
    while i < n {
        if rd_u32(d.offset((4 + i * 4) as isize)) == hash {
            break;
        }
        i += 1;
    }
    (i, n)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_item_remove(s: *mut Savegame, name: *const u8) -> i32 {
    count(F_LEVEL_ITEM_REMOVE);
    let hash = name_hash(name);
    let d = (*s).level_item_hashes.data;
    let (i, n) = level_item_index(d, hash);
    if i != n {
        let k = n - i - 1;
        if k > 0 {
            let dst = d.offset((4 + i * 4) as isize);
            memmove(dst, dst.add(4), (k * 4) as usize);
        }
        wr_i32((*s).level_item_hashes.data, n - 1);
    }
    1
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_item_has(s: *mut Savegame, name: *const u8) -> i32 {
    count(F_LEVEL_ITEM_HAS);
    let hash = name_hash(name);
    let (i, n) = level_item_index((*s).level_item_hashes.data, hash);
    (i < n) as i32
}

// ---- Two-stage objects -----------------------------------------------------------------------------------------------
/// name_hash_nocase(level_script_name + obj name), as strncpy(name, .., 0x40) / strncat(name, .., 0x40) build it.
unsafe fn two_stage_hash(obj_name: *const u8, cap: usize) -> u32 {
    let mut name = [0u8; 0x81 + 1];
    strncpy(name.as_mut_ptr(), rs_ls_core_cb_level_script_name(), 0x40);
    // strncpy leaves no NUL when the script name has 0x40 characters or more; the buffer's next byte is 0 here, where
    // the C++ reads its stack (counted with the overflow below).
    strncat(name.as_mut_ptr(), obj_name, 0x40);
    if strlen(name.as_ptr()) >= cap {
        count(E_TWO_STAGE_LONG);
    }
    name_hash(name.as_ptr())
}
#[inline]
unsafe fn ts_bits(s: *mut Savegame) -> *mut u8 {
    (*s).two_stage.data.add(TWO_STAGE_BITS_OFF)
}
/// One entry's two bits: (v << shift) | (old & ~(3 << shift)), with C's signed / and % on the bit number.
unsafe fn ts_store(s: *mut Savegame, bit: i32, v: u8) {
    let p = ts_bits(s).offset((bit / 8) as isize);
    let shift = (bit % 8) as u32;
    let old = *p & !(3u32.wrapping_shl(shift) as u8);
    *p = ((v as u32).wrapping_shl(shift) as u8) | old;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_two_stage_set(s: *mut Savegame, open: bool, locked: bool, obj: *mut u8) {
    count(F_TWO_STAGE_SET);
    let level = cur_level_index;
    let coff = level.wrapping_mul(4);
    let hoff = (NUM_LEVELS as i32) * 4 + level.wrapping_mul(MAX_TWO_STAGE * 4);
    let base = level.wrapping_mul(MAX_TWO_STAGE * 2);
    let mut n = rd_i32((*s).two_stage.data.offset(coff as isize));
    let hash = two_stage_hash(rs_ls_core_cb_lobj_name(obj), 0x41);
    let hashes = |s: *mut Savegame| (*s).two_stage.data.offset(hoff as isize);
    let mut i = 0;
    while i < n {
        if hash == rd_u32(hashes(s).offset((i * 4) as isize)) {
            break;
        }
        i += 1;
    }
    if rs_ls_core_cb_lobj_flags(obj) & 0x100 != 0 {
        let v = open as u8 | if locked { 2 } else { 0 };
        if i < n {
            ts_store(s, base + i * 2, v);
            return;
        }
        if n >= MAX_TWO_STAGE {
            return;
        }
        wr_u32(hashes(s).offset((n * 4) as isize), hash);
        ts_store(s, base + n * 2, v);
        n += 1;
        wr_i32((*s).two_stage.data.offset(coff as isize), n);
        return;
    }
    rs_ls_core_cb_printf(cs!("finding lc\n"));
    if rs_ls_core_cb_lc_find_by_hash(hash) < 0 {
        rs_ls_core_cb_printf(cs!("no lc\n"));
        return;
    }
    if i < n {
        rs_ls_core_cb_printf(if open { cs!("open\n") } else { cs!("closed\n") });
        let bit = base + i * 2;
        let p = ts_bits(s).offset((bit / 8) as isize);
        let shift = (bit % 8) as u32;
        let old = *p & !(3u32.wrapping_shl(shift) as u8);
        rs_ls_core_cb_printf(cs!("stuffing flag\n"));
        // `(open ? true : locked) << shift` with locked set to false first.
        let v: u32 = if open { 1 } else { 0 };
        *p = (v.wrapping_shl(shift) as u8) | old;
        return;
    }
    rs_ls_core_cb_printf(if open { cs!("open 2\n") } else { cs!("closed 2\n") });
    if n >= MAX_TWO_STAGE {
        return;
    }
    wr_u32(hashes(s).offset((n * 4) as isize), hash);
    ts_store(s, base + n * 2, open as u8);
    n += 1;
    wr_i32((*s).two_stage.data.offset(coff as isize), n);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_two_stage_get(s: *mut Savegame, open: *mut bool, locked: *mut bool, obj: *mut u8) {
    count(F_TWO_STAGE_GET);
    two_stage_get(s, open, locked, obj)
}
unsafe fn two_stage_get(s: *mut Savegame, open: *mut bool, locked: *mut bool, obj: *mut u8) {
    let level = cur_level_index;
    let n = rd_i32((*s).two_stage.data.offset(level.wrapping_mul(4) as isize));
    let base = level.wrapping_mul(MAX_TWO_STAGE * 2);
    let hoff = (NUM_LEVELS as i32) * 4 + level.wrapping_mul(MAX_TWO_STAGE * 4);
    let oname = rs_ls_core_cb_lobj_name(obj);
    let hash = two_stage_hash(oname, 0x40);
    let mut i = 0;
    while i < n {
        if hash == rd_u32((*s).two_stage.data.offset((hoff + i * 4) as isize)) {
            break;
        }
        i += 1;
    }
    *open = false;
    *locked = false;
    if i < n {
        let bit = base + i * 2;
        let v = (*ts_bits(s).offset((bit / 8) as isize) as u32).wrapping_shr((bit % 8) as u32) as u8;
        *open = v & 1 != 0;
        *locked = (v >> 1) & 1 != 0;
        return;
    }
    if rs_ls_core_cb_lobj_flags(obj) & 0x100 != 0 {
        let nd = rs_ls_core_cb_num_doors();
        let mut d = 0;
        while d < nd {
            let dn = rs_ls_core_cb_lobj_name(rs_ls_core_cb_door_lobj(d));
            if cstr_eq(oname, dn) {
                break;
            }
            d += 1;
        }
        if d < nd {
            *locked = (rs_ls_core_cb_door_state(d) >> 3) & 1 != 0;
        }
    } else {
        *locked = false;
    }
}
unsafe fn cstr_eq(a: *const u8, b: *const u8) -> bool {
    let mut i = 0;
    loop {
        let (x, y) = (*a.add(i), *b.add(i));
        if x != y {
            return false;
        }
        if x == 0 {
            return true;
        }
        i += 1;
    }
}

// ---- Automap labels ----------------------------------------------------------------------------------------------------
const LABEL_SIZE: i32 = 0x34;
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_automap_label_add(s: *mut Savegame, level: i32, script: i32, label: *mut u8) {
    count(F_AUTOMAP_LABEL_ADD);
    if level == -1 || script < 0 {
        return;
    }
    let d = (*s).map_labels.data;
    let n = rd_i32(d);
    if n >= MAX_LABELS {
        return;
    }
    let mut xz = [0f32; 2];
    let mut layer = 0;
    let text = rs_ls_core_cb_label_get(label, xz.as_mut_ptr(), &mut layer);
    let mut off = n * LABEL_SIZE + 4;
    wr_i32(d.offset(off as isize), level);
    off += 4;
    wr_i32(d.offset(off as isize), script);
    off += 4;
    wr_u32(d.offset(off as isize), xz[0].to_bits());
    off += 4;
    wr_u32(d.offset(off as isize), xz[1].to_bits());
    off += 4;
    wr_i32(d.offset(off as isize), layer);
    off += 4;
    memset(d.offset(off as isize), 0, 0x20);
    memcpy(d.offset(off as isize), text, strlen(text));
    wr_i32(d, n + 1);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_automap_label_remove(s: *mut Savegame, level: i32, script: i32, label: *mut u8) {
    count(F_AUTOMAP_LABEL_REMOVE);
    if level == -1 || script < 0 {
        return;
    }
    let d = (*s).map_labels.data;
    let n = rd_i32(d);
    // FIXED_BUILD K40 MapLabelsFull: no full-list test (the 64-bit player build is a fixed build).
    let mut xz = [0f32; 2];
    let mut layer = 0;
    rs_ls_core_cb_label_get(label, xz.as_mut_ptr(), &mut layer);
    let mut off = 4;
    for i in 0..n.max(0) {
        let start = off;
        let rlevel = rd_i32(d.offset(off as isize));
        let rscript = rd_i32(d.offset((off + 4) as isize));
        let rx = f32::from_bits(rd_u32(d.offset((off + 8) as isize)));
        let rz = f32::from_bits(rd_u32(d.offset((off + 12) as isize)));
        off += LABEL_SIZE;
        if rlevel == level && rscript == script && rx == xz[0] && rz == xz[1] {
            memmove(d.offset(start as isize), d.offset(off as isize), (n * LABEL_SIZE - (i + 1) * LABEL_SIZE) as usize);
            wr_i32(d, n - 1);
            return;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_automap_labels_reset_level(s: *mut Savegame, level: i32, script: i32) {
    count(F_AUTOMAP_LABELS_RESET_LEVEL);
    if level == -1 || script < 0 {
        return;
    }
    let d = (*s).map_labels.data;
    let mut n = rd_i32(d);
    let mut off = 4;
    let mut i = 0;
    while i < n {
        let start = off;
        let rlevel = rd_i32(d.offset(off as isize));
        let rscript = rd_i32(d.offset((off + 4) as isize));
        off += LABEL_SIZE;
        if rlevel == level && rscript == script {
            memmove(d.offset(start as isize), d.offset(off as isize), (n * LABEL_SIZE - (i + 1) * LABEL_SIZE) as usize);
            n -= 1;
            off = start;
        } else {
            i += 1;
        }
    }
    wr_i32(d, n);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_automap_label_count(s: *mut Savegame) -> i32 {
    count(F_AUTOMAP_LABEL_COUNT);
    rd_i32((*s).map_labels.data)
}

// ---- Hot buttons -----------------------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_hot_buttons_clear_member(s: *mut Savegame, member: i32) {
    count(F_HOT_BUTTONS_CLEAR_MEMBER);
    if member >= 0 && member < 5 {
        memset((*s).hot_buttons.data.offset((member * 36) as isize), 0, 36);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_hot_button_clear(s: *mut Savegame, member: i32, slot: i32) {
    count(F_HOT_BUTTON_CLEAR);
    hot_button_clear(s, member, slot)
}
unsafe fn hot_button_clear(s: *mut Savegame, member: i32, slot: i32) {
    if member >= 0 && member < 5 && slot >= 0 && slot < 6 {
        memset((*s).hot_buttons.data.offset(((member * 6 + slot) * 6) as isize), 0, 6);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_hot_button_set(s: *mut Savegame, kind: i32, id: i32, member: i32, slot: i32) {
    count(F_HOT_BUTTON_SET);
    if member < 0 || member >= 5 || slot < 0 || slot >= 6 {
        return;
    }
    let mut off = member * 36;
    let has_kind = (kind != 0) as u8;
    for i in 0..6 {
        let d = (*s).hot_buttons.data;
        if i == slot {
            *d.offset(off as isize) = 1;
            *d.offset((off + 1) as isize) = has_kind;
            wr_i32(d.offset((off + 2) as isize), id);
            off += 6;
        } else {
            let used = *d.offset(off as isize);
            let k = *d.offset((off + 1) as isize);
            let v = rd_i32(d.offset((off + 2) as isize));
            off += 6;
            if used != 0 && k as i32 == kind && v == id {
                hot_button_clear(s, member, i);
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_hot_button_get(s: *mut Savegame, kind: *mut i32, id: *mut i32, member: i32, slot: i32) -> bool {
    count(F_HOT_BUTTON_GET);
    if member < 0 || member >= 5 || slot < 0 || slot >= 6 {
        return false;
    }
    let off = (member * 6 + slot) * 6;
    let d = (*s).hot_buttons.data;
    let used = *d.offset(off as isize);
    if used != 0 {
        *kind = *d.offset((off + 1) as isize) as i32;
        *id = rd_i32(d.offset((off + 2) as isize));
    }
    used != 0
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_clear_buffer(s: *mut Savegame) {
    count(F_CLEAR_BUFFER);
    clear_buffer(s)
}
unsafe fn clear_buffer(s: *mut Savegame) {
    memset((*s).buffer, 0, (*s).buffer_size as usize);
}

// ---- The layout -------------------------------------------------------------------------------------------------------
unsafe fn take(s: *mut Savegame, sec: *mut Section, n: i32) {
    (*sec).data = (*s).buffer.offset((*s).used as isize);
    (*s).used += n;
    (*sec).size = n;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_layout_header(s: *mut Savegame) {
    count(F_LAYOUT_HEADER);
    (*s).header.data = (*s).buffer;
    (*s).used = 0x1f8;
    (*s).header.size = 0x1f8;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_layout_thumbnail(s: *mut Savegame) {
    count(F_LAYOUT_THUMBNAIL);
    let u = (*s).used;
    (*s).used += if u & 0xf == 0 { 0 } else { 0x10 - (u & 0xf) };
    take(s, core::ptr::addr_of_mut!((*s).thumbnail), 0xed1e);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_layout_level_data(s: *mut Savegame) {
    count(F_LAYOUT_LEVEL_DATA);
    (*s).visit_counts = (*s).buffer.offset((*s).used as isize) as *mut i32;
    (*s).used += (NUM_LEVELS * 4) as i32;
    for i in 0..NUM_LEVELS as i32 {
        let l = lvl(s, i);
        let t = lst(i);
        (*l).data = (*s).buffer.offset((*s).used as isize);
        (*l).num_flags = (*t).num_flags as u32;
        (*l).num_bits = ((*t).automap_layers as u32).wrapping_shl(12);
        (*l).num_ints = (*t).num_ints;
        (*l).num_floats = (*t).num_floats;
        (*l).size = ((*l).num_bits.wrapping_add((*l).num_flags).wrapping_add(7) / 8) as i32
            + ((*l).num_floats + (*l).num_ints) * 4;
        (*s).used += (*l).size;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_layout_conversation(s: *mut Savegame) {
    count(F_LAYOUT_CONVERSATION);
    (*s).conversation_data = (*s).buffer.offset((*s).used as isize);
    for level in 0..NUM_LEVELS as i32 {
        for slot in 0..NUM_SLOTS as i32 {
            let info = save_info(level, slot);
            let sec = conv(s, level, slot);
            (*sec).data = (*s).buffer.offset((*s).used as isize);
            (*sec).size = 0;
            if (*info).name.is_null() {
                break;
            }
            if slot_is_mp((*info).name) {
                continue;
            }
            let (ns, nt) = ((*info).num_speakers, (*info).num_topics);
            (*sec).size += 4;
            (*sec).size += ns * 4;
            (*sec).size += ns * 4;
            (*sec).size += nt * 4;
            (*sec).size += (ns + 7) & !7;
            (*sec).size += (nt * 4 + 7) & !7;
            (*s).used += (*sec).size;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_layout_items(s: *mut Savegame) {
    count(F_LAYOUT_ITEMS);
    let n = rs_ls_core_cb_num_item_types();
    take(s, core::ptr::addr_of_mut!((*s).items), 8);
    (*s).used += n * 4;
    (*s).items.size += n * 4;
    (*s).used += (n + 7) >> 3;
    (*s).items.size += (n + 7) >> 3;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_layout_inventory(s: *mut Savegame) {
    count(F_LAYOUT_INVENTORY);
    take(s, core::ptr::addr_of_mut!((*s).inventory), 0x20a0);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_layout_living(s: *mut Savegame) {
    count(F_LAYOUT_LIVING);
    take(s, core::ptr::addr_of_mut!((*s).living), 0x34);
    let records = rs_ls_core_cb_character_save_state_size() + 4;
    (*s).used += records * MAX_LIVING + 0x198;
    (*s).living.size += records * MAX_LIVING + 0x198;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_layout_camera(s: *mut Savegame) {
    count(F_LAYOUT_CAMERA);
    take(s, core::ptr::addr_of_mut!((*s).camera), 0x28);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_layout_item_objects(s: *mut Savegame) {
    count(F_LAYOUT_ITEM_OBJECTS);
    take(s, core::ptr::addr_of_mut!((*s).item_objects), 0x18b4);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_layout_quest_flags(s: *mut Savegame) {
    count(F_LAYOUT_QUEST_FLAGS);
    take(s, core::ptr::addr_of_mut!((*s).quest_flags), 0x19);
    for i in 0..MAX_QUESTS {
        quest_journal_set_entry(i, 0);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_layout_level_items(s: *mut Savegame) {
    count(F_LAYOUT_LEVEL_ITEMS);
    take(s, core::ptr::addr_of_mut!((*s).level_item_hashes), 4 + MAX_LEVEL_ITEMS * 4);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_layout_two_stage(s: *mut Savegame) {
    count(F_LAYOUT_TWO_STAGE);
    take(s, core::ptr::addr_of_mut!((*s).two_stage), TWO_STAGE_BYTES);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_layout_automap_labels(s: *mut Savegame) {
    count(F_LAYOUT_AUTOMAP_LABELS);
    take(s, core::ptr::addr_of_mut!((*s).map_labels), 4 + MAX_LABELS * LABEL_SIZE);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_layout_hot_buttons(s: *mut Savegame) {
    count(F_LAYOUT_HOT_BUTTONS);
    take(s, core::ptr::addr_of_mut!((*s).hot_buttons), 5 * 6 * 6);
}

// ---- Writing ------------------------------------------------------------------------------------------------------------
/// 0x4d1df0 write_header (D12302: the strings memcpy'd without their NUL into zeroed fields).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_write_header(s: *mut Savegame, description: *const u8) -> i32 {
    count(F_WRITE_HEADER);
    let h = (*s).header.data;
    let mut off: i32 = 0;
    wr_i32(h, TAG_HEADER);
    off += 4;
    wr_i32(h.offset(off as isize), VERSION);
    off += 4;
    let lf = rs_ls_core_cb_level_filename();
    memset(h.offset(off as isize), 0, 0x80);
    memcpy(h.offset(off as isize), lf, strlen(lf));
    off += 0x80;
    let ln = rs_ls_core_cb_level_script_name();
    memset(h.offset(off as isize), 0, 0x20);
    memcpy(h.offset(off as isize), ln, strlen(ln));
    off += 0x20;
    wr_i32(h.offset(off as isize), 0);
    off += 4;
    wr_u32(h.offset(off as isize), level_time.to_bits());
    off += 4;
    if strlen(description) > 0xff {
        return 0;
    }
    memset(h.offset(off as isize), 0, 0x100);
    memcpy(h.offset(off as isize), description, strlen(description));
    off += 0x100;
    report_sizes(s, &mut off);
    wr_i32(h.offset(off as isize), off + 4);
    off += 4;
    (off <= (*s).header.size) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_write_thumbnail(s: *mut Savegame) -> i32 {
    count(F_WRITE_THUMBNAIL);
    memcpy((*s).thumbnail.data, rs_ls_core_cb_thumb_pixels(), (*s).thumbnail.size as usize);
    1
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_write_items(s: *mut Savegame) -> i32 {
    count(F_WRITE_ITEMS);
    let d = (*s).items.data;
    let n = rs_ls_core_cb_num_item_types();
    let mut off = 8;
    wr_i32(d, TAG_ITEM);
    wr_i32(d.add(4), n);
    for i in 0..n.max(0) {
        wr_u32(d.offset(off as isize), name_hash(rs_ls_core_cb_item_type_name(i)));
        off += 4;
    }
    let mut bits: u8 = 0;
    for i in 0..n.max(0) {
        if rs_ls_core_cb_item_type_flags(i) & 1 != 0 {
            bits |= 1 << (i % 8);
        }
        if i % 8 == 7 || i == n - 1 {
            *d.offset(off as isize) = bits;
            off += 1;
            bits = 0;
        }
    }
    1
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_write_inventory(s: *mut Savegame) -> i32 {
    count(F_WRITE_INVENTORY);
    let d = (*s).inventory.data;
    wr_i32(d, TAG_INVT);
    wr_i32(d.add(4), party_gold);
    let mut n = party_inventory_count;
    if n < 0 {
        n = 0;
    } else if n > MAX_ITEM_TYPES {
        n = MAX_ITEM_TYPES;
    }
    let mut off = 0xc;
    wr_i32(d.add(8), n);
    for i in 0..n {
        let (mut cnt, mut charges) = (0, 0);
        let name = rs_ls_core_cb_inv_item(i, &mut cnt, &mut charges);
        wr_u32(d.offset(off as isize), name_hash(name));
        off += 4;
        wr_i32(d.offset(off as isize), cnt);
        off += 4;
        wr_i32(d.offset(off as isize), charges);
        off += 4;
    }
    wr_i32(d.offset(off as isize), off + 4);
    (off + 4 <= (*s).inventory.size) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_write_living(s: *mut Savegame) -> i32 {
    count(F_WRITE_LIVING);
    let d = (*s).living.data;
    let mut off: i32 = 0;
    wr_i32(d, TAG_LENT);
    off += 4;
    wr_i32(d.offset(off as isize), obj_handle_next);
    off += 4;
    wr_i32(d.offset(off as isize), ai_goal_next_id);
    off += 4;
    write_party_state(s, &mut off);
    let inactive_counts = |c: *mut u8| {
        let f = rs_ls_core_cb_char_flags(c);
        f & CF_SUMMON == 0 || f & 0x40000 != 0
    };
    let mut n = 0;
    let (e0, e1) = (rs_ls_core_cb_living_end(LIST_LIVE), rs_ls_core_cb_living_end(LIST_INACTIVE));
    let mut c = rs_ls_core_cb_living_first(LIST_LIVE);
    while c != e0 {
        n += 1;
        c = rs_ls_core_cb_char_live_next(c);
    }
    let mut c = rs_ls_core_cb_living_first(LIST_INACTIVE);
    while c != e1 {
        if inactive_counts(c) {
            n += 1;
        }
        c = rs_ls_core_cb_char_live_next(c);
    }
    let pe = rs_ls_core_cb_player_end(LIST_OTHER);
    let mut p = rs_ls_core_cb_player_first(LIST_OTHER);
    while p != pe {
        n += 1;
        p = rs_ls_core_cb_player_next(p);
    }
    if n > MAX_LIVING {
        return 0;
    }
    wr_i32(d.offset(off as isize), n);
    off += 4;
    let mut c = rs_ls_core_cb_living_first(LIST_LIVE);
    while c != e0 {
        if write_character(s, c, &mut off) == 0 {
            return 0;
        }
        c = rs_ls_core_cb_char_live_next(c);
    }
    let mut c = rs_ls_core_cb_living_first(LIST_INACTIVE);
    while c != e1 {
        if inactive_counts(c) && write_character(s, c, &mut off) == 0 {
            return 0;
        }
        c = rs_ls_core_cb_char_live_next(c);
    }
    let mut p = rs_ls_core_cb_player_first(LIST_OTHER);
    while p != pe {
        let c = rs_ls_core_cb_living_from_handle(rs_ls_core_cb_player_handle(p));
        if write_character(s, c, &mut off) == 0 {
            return 0;
        }
        p = rs_ls_core_cb_player_next(p);
    }
    write_groups(s, &mut off);
    wr_i32(d.offset(off as isize), off + 4);
    off += 4;
    (off <= (*s).living.size) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_write_camera(s: *mut Savegame) -> i32 {
    count(F_WRITE_CAMERA);
    let mut st = [0u32; 9];
    wr_i32((*s).camera.data, TAG_CMRA);
    rs_ls_core_cb_cam_get_state(st.as_mut_ptr());
    memcpy((*s).camera.data.add(4), st.as_ptr() as *const u8, 36);
    ((*s).camera.size >= 0x28) as i32
}
/// 0x4d2370 write_item_objects (FIXED_BUILD G41 GoldPilesSaved: as many piles as fit).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_write_item_objects(s: *mut Savegame) -> i32 {
    count(F_WRITE_ITEM_OBJECTS);
    let d = (*s).item_objects.data;
    let mut off: i32 = 8;
    wr_i32(d, TAG_CONT);
    let mut n = 0;
    wr_i32(d.add(4), 0);
    for ci in 0..MAX_CONTAINERS {
        let c = rs_ls_core_cb_container(ci);
        if rs_ls_core_cb_cont_type(c) == 0 || rs_ls_core_cb_cont_num_items(c) <= 0 {
            continue;
        }
        let it = rs_ls_core_cb_cont_get_item(c, 0);
        if it.is_null() {
            return 0;
        }
        if rs_ls_core_cb_item_level_item(it) >= 0 {
            continue;
        }
        let mut pos = [0f32; 3];
        rs_ls_core_cb_cont_pos(c, pos.as_mut_ptr());
        for k in 0..3 {
            wr_u32(d.offset(off as isize), pos[k].to_bits());
            off += 4;
        }
        let ni = rs_ls_core_cb_cont_num_items(c);
        wr_i32(d.offset(off as isize), ni);
        off += 4;
        *d.offset(off as isize) = cvtt(rs_ls_core_cb_cont_lock(c) as f64 * 100.0) as u8;
        off += 1;
        for i in 0..ni {
            let it = rs_ls_core_cb_cont_get_item(c, i);
            wr_i32(d.offset(off as isize), rs_ls_core_cb_item_type_index(it));
            off += 4;
            wr_i32(d.offset(off as isize), rs_ls_core_cb_item_count(it));
            off += 4;
        }
        n += 1;
    }
    wr_i32(d.add(4), n);
    let mut piles = 0;
    let piles_off = off;
    wr_i32(d.offset(off as isize), 0);
    off += 4;
    let end = rs_ls_core_cb_obj_end();
    let mut o = rs_ls_core_cb_obj_first();
    while o != end && off + 16 <= (*s).item_objects.size {
        if rs_ls_core_cb_obj_type(o) == OBJ_TYPE_ITEM
            && rs_ls_core_cb_item_in_container(o).is_null()
            && rs_ls_core_cb_item_is_gold(o)
        {
            let mut pos = [0f32; 3];
            rs_ls_core_cb_item_pos(o, pos.as_mut_ptr());
            for k in 0..3 {
                wr_u32(d.offset(off as isize), pos[k].to_bits());
                off += 4;
            }
            wr_i32(d.offset(off as isize), rs_ls_core_cb_item_count(o));
            off += 4;
            piles += 1;
        }
        o = rs_ls_core_cb_obj_next(o);
    }
    wr_i32(d.offset(piles_off as isize), piles);
    (off <= (*s).item_objects.size) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_chunk_stub(_s: *mut Savegame) -> i32 {
    count(F_CHUNK_STUB);
    1
}

// ---- Reading -----------------------------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_read_header(s: *mut Savegame, level_name: *mut u8, script_name: *mut u8, unk_a8: *mut i32,
    ltime: *mut f32, description: *mut u8, version: *mut i32) -> i32 {
    count(F_READ_HEADER);
    let h = (*s).header.data;
    let mut off: i32 = 0;
    let tag = rd_i32(h);
    off += 4;
    if tag != TAG_HEADER {
        return -1;
    }
    savegame_file_version = rd_i32(h.offset(off as isize));
    off += 4;
    if savegame_file_version < VERSION || savegame_file_version > VERSION {
        return -1;
    }
    if !version.is_null() {
        *version = savegame_file_version;
    }
    strcpy(level_name, h.offset(off as isize));
    off += 0x80;
    strcpy(script_name, h.offset(off as isize));
    off += 0x20;
    let level = level_script_find(level_name);
    if level == -1 {
        return -1;
    }
    if level_script_find_index(level, script_name) < 0 {
        return -1;
    }
    *unk_a8 = rd_i32(h.offset(off as isize));
    off += 4;
    *ltime = f32::from_bits(rd_u32(h.offset(off as isize)));
    off += 4;
    strcpy(description, h.offset(off as isize));
    off += 0x100;
    if report_read_sizes(s, &mut off) == 0 {
        return 0;
    }
    let stored = rd_i32(h.offset(off as isize));
    off += 4;
    (off == stored) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_read_items(s: *mut Savegame) -> i32 {
    count(F_READ_ITEMS);
    let d = (*s).items.data;
    if rd_i32(d) != TAG_ITEM {
        return 0;
    }
    let n = rs_ls_core_cb_num_item_types();
    if rd_i32(d.add(4)) != n {
        return 0;
    }
    let bits_off = n * 4 + 8;
    for i in 0..n.max(0) {
        let hash = remap_item_hash(rd_u32(d.offset((8 + i * 4) as isize)));
        let index = rs_ls_core_cb_item_type_find_by_hash(hash);
        if index < 0 {
            return 0;
        }
        let on = *d.offset((bits_off + (i >> 3)) as isize) as i32 & (1 << (i & 7)) != 0;
        rs_ls_core_cb_item_type_set_flag0(index, on);
    }
    1
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_read_inventory(s: *mut Savegame) -> i32 {
    count(F_READ_INVENTORY);
    rs_ls_core_cb_inv_clear();
    let d = (*s).inventory.data;
    if rd_i32(d) != TAG_INVT {
        return 0;
    }
    party_gold = rd_i32(d.add(4));
    let mut off: i32 = 0xc;
    let n = rd_i32(d.add(8));
    for _ in 0..n.max(0) {
        let hash = rd_u32(d.offset(off as isize));
        off += 4;
        let cnt = rd_i32(d.offset(off as isize));
        off += 4;
        let charges = rd_i32(d.offset(off as isize));
        off += 4;
        let hash = remap_item_hash(hash);
        let t = rs_ls_core_cb_item_type_find_by_hash(hash);
        if t < 0 {
            rs_ls_core_cb_printf(cs!("Couldn't find item type!!!\n"));
            return 0;
        }
        rs_ls_core_cb_inv_add_type(t, cnt, charges);
    }
    let size = rd_i32(d.offset(off as isize));
    off += 4;
    (off == size) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_read_living(s: *mut Savegame) -> i32 {
    count(F_READ_LIVING);
    let d = (*s).living.data;
    let mut off: i32 = 0;
    let tag = rd_i32(d);
    off += 4;
    if tag != TAG_LENT {
        return 0;
    }
    obj_handle_next = rd_i32(d.offset(off as isize));
    off += 4;
    ai_goal_next_id = rd_i32(d.offset(off as isize));
    off += 4;
    let ps = unpack_party_state(d.offset(off as isize));
    off += 0x24;
    combat_mode = ps.combat_mode != 0;
    for i in 0..4 {
        if ps.members & (1 << i) != 0 {
            let ci = rs_ls_core_cb_charinfo_find_by_species(i);
            let c = rs_ls_core_cb_living_create(7, ci, 0);
            if c.is_null() {
                return 0;
            }
            rs_ls_core_cb_char_set_name(c, rs_ls_core_cb_charinfo_name(ci));
            rs_ls_core_cb_char_ai_reset(c);
        }
    }
    if ps.summon >= 0 && ps.summon < 0xe2 {
        let ci = rs_ls_core_cb_charinfo_find_by_species(ps.summon);
        if ci < 0 {
            return 0;
        }
        cur_summon = rs_ls_core_cb_living_create(((ps.summon_controlled << 1) | 5) as i32, ci, 1);
        if cur_summon.is_null() {
            return 0;
        }
        rs_ls_core_cb_char_set_name(cur_summon, ps.name.as_ptr());
        summon_player = null_mut();
        rs_ls_core_cb_char_ai_reset(cur_summon);
    }
    let n = rd_i32(d.offset(off as isize));
    off += 4;
    if n > MAX_LIVING {
        return 0;
    }
    for _ in 0..n.max(0) {
        if read_character(s, &mut off) == 0 {
            return 0;
        }
    }
    rs_ls_core_cb_groups_reset();
    read_groups(s, &mut off);
    let pend = rs_ls_core_cb_player_end(LIST_PARTY);
    let mut p = rs_ls_core_cb_player_first(LIST_PARTY);
    let mut next = rs_ls_core_cb_player_next(p);
    while p != pend {
        let c = rs_ls_core_cb_living_from_handle(rs_ls_core_cb_player_handle(p));
        if !c.is_null() && rs_ls_core_cb_char_flags(c) & CF_LEFT_PARTY != 0 {
            rs_ls_core_cb_party_remove_member(rs_ls_core_cb_char_get_name(c));
        }
        p = next;
        next = rs_ls_core_cb_player_next(next);
    }
    let size = rd_i32(d.offset(off as isize));
    off += 4;
    if size != off {
        rs_ls_core_cb_printf_ii(cs!("total_size = %d, offset = %d\n"), size, off);
        return 0;
    }
    rs_ls_core_cb_party_sort_by_species();
    rs_ls_core_cb_cam_reset_default();
    let sel = ps.selected;
    let mut p = rs_ls_core_cb_player_first(LIST_PARTY);
    while p != pend {
        let c = rs_ls_core_cb_living_from_handle(rs_ls_core_cb_player_handle(p));
        let hit = !c.is_null() && if sel >= 0 && sel <= 3 {
            rs_ls_core_cb_char_species(c) == ps.selected
        } else {
            rs_ls_core_cb_char_flags(c) & CF_SUMMON != 0
        };
        if hit {
            rs_ls_core_cb_party_set_leader(p);
            break;
        }
        p = rs_ls_core_cb_player_next(p);
    }
    if p == pend {
        return 0;
    }
    if ps.solo != 0 {
        rs_ls_core_cb_party_toggle_hold();
    }
    1
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_read_camera(s: *mut Savegame) -> i32 {
    count(F_READ_CAMERA);
    if cur_character.is_null() {
        return 0;
    }
    if rd_i32((*s).camera.data) != TAG_CMRA {
        return 0;
    }
    let mut st = [0u32; 9];
    memcpy(st.as_mut_ptr() as *mut u8, (*s).camera.data.add(4), 36);
    rs_ls_core_cb_cam_restore(st.as_ptr(), cur_character);
    1
}
/// 0x4d31e0 read_item_objects (FIXED_BUILD G40 GoldPileAmount: the saved amount, 1 if not positive).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_read_item_objects(s: *mut Savegame) -> i32 {
    count(F_READ_ITEM_OBJECTS);
    let d = (*s).item_objects.data;
    if rd_i32(d) != TAG_CONT {
        return 0;
    }
    let n = rd_i32(d.add(4));
    let mut off: i32 = 8;
    for _ in 0..n.max(0) {
        let mut pos = [0f32; 3];
        for k in 0..3 {
            pos[k] = f32::from_bits(rd_u32(d.offset(off as isize)));
            off += 4;
        }
        let c = rs_ls_core_cb_container_create(pos.as_ptr());
        if c.is_null() {
            return 0;
        }
        let cnt = rd_i32(d.offset(off as isize));
        off += 4;
        let lock = *d.offset(off as isize);
        off += 1;
        // lock * 0.01f: an int by a float, rounded to the float member (one operation).
        rs_ls_core_cb_cont_set_lock(c, (lock as f64 * 0.01f32 as f64) as f32);
        for _ in 0..cnt.max(0) {
            let t = rd_i32(d.offset(off as isize));
            off += 4;
            let num = rd_i32(d.offset(off as isize));
            off += 4;
            let t = crate::mods::game::saved_item(t);
            if t < 0 {
                continue;
            }
            let item = rs_ls_core_cb_item_create(t);
            if item.is_null() {
                return 0;
            }
            let it = rs_ls_core_cb_item_obj_spawn(item, pos.as_ptr(), num);
            if it.is_null() {
                return 0;
            }
            rs_ls_core_cb_cont_add_item(c, it);
        }
    }
    let piles = rd_i32(d.offset(off as isize));
    off += 4;
    for _ in 0..piles.max(0) {
        let mut pos = [0f32; 3];
        for k in 0..3 {
            pos[k] = f32::from_bits(rd_u32(d.offset(off as isize)));
            off += 4;
        }
        off += 4;
        let item = rs_ls_core_cb_item_create_by_name(cs!("Gold"));
        if item.is_null() {
            return 0;
        }
        let num = rd_i32(d.offset((off - 4) as isize));
        rs_ls_core_cb_item_obj_spawn(item, pos.as_ptr(), if num > 0 { num } else { 1 });
    }
    1
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_read_level_items(s: *mut Savegame) -> i32 {
    count(F_READ_LEVEL_ITEMS);
    let end = rs_ls_core_cb_obj_end();
    let mut o = rs_ls_core_cb_obj_first();
    let mut next = rs_ls_core_cb_obj_next(o);
    while o != end {
        if rs_ls_core_cb_obj_type(o) == OBJ_TYPE_ITEM {
            let li = rs_ls_core_cb_item_level_item(o);
            if li >= 0 {
                let hash = name_hash(rs_ls_core_cb_level_item_name(li));
                let (i, n) = level_item_index((*s).level_item_hashes.data, hash);
                if i == n {
                    let c = rs_ls_core_cb_item_in_container(o);
                    if !c.is_null() {
                        while rs_ls_core_cb_cont_num_items(c) > 0 {
                            let inner = rs_ls_core_cb_cont_get_item(c, 0);
                            rs_ls_core_cb_cont_remove_item(c, inner);
                            rs_ls_core_cb_item_deinit(inner);
                        }
                        rs_ls_core_cb_cont_deinit(c);
                    } else {
                        rs_ls_core_cb_item_deinit(o);
                    }
                }
            }
        }
        o = next;
        next = rs_ls_core_cb_obj_next(next);
    }
    refresh_object_flags();
    1
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_read_two_stage(s: *mut Savegame) -> i32 {
    count(F_READ_TWO_STAGE);
    let level = cur_level_index;
    let n = rd_i32((*s).two_stage.data.offset(level.wrapping_mul(4) as isize));
    let mut hoff = (NUM_LEVELS as i32) * 4 + level.wrapping_mul(MAX_TWO_STAGE * 4);
    let lsn = rs_ls_core_cb_level_script_name();
    let mut l: *mut u8 = null_mut();
    for _ in 0..n.max(0) {
        let hash = rd_u32((*s).two_stage.data.offset(hoff as isize));
        hoff += 4;
        let nd = rs_ls_core_cb_num_doors();
        let mut d = 0;
        while d < nd {
            l = rs_ls_core_cb_door_lobj(d);
            let ln = rs_ls_core_cb_lobj_name(l);
            if strlen(ln) + strlen(lsn) >= 0x40 {
                return 0;
            }
            let mut name = [0u8; 0x81 + 1];
            strncpy(name.as_mut_ptr(), lsn, 0x40);
            strncat(name.as_mut_ptr(), ln, 0x40);
            if hash == name_hash(name.as_ptr()) {
                break;
            }
            d += 1;
        }
        if d < nd {
            let (mut open, mut locked) = (false, false);
            two_stage_get(s, &mut open, &mut locked, l);
            rs_ls_core_cb_door_apply_pose(d, l, open);
            continue;
        }
        let lc = rs_ls_core_cb_lc_find_by_hash(hash);
        if lc >= 0 {
            let (mut used, mut flag2) = (false, false);
            two_stage_get(s, &mut used, &mut flag2, rs_ls_core_cb_lc_object(lc));
            rs_ls_core_cb_printf(cs!("checking lc\n"));
            if used {
                rs_ls_core_cb_printf(cs!("disabled\n"));
                rs_ls_core_cb_lc_mark_flag(lc);
            }
        } else {
            rs_ls_core_cb_sprintf_us(rs_ls_core_cb_string_buffer(),
                cs!("WARNING: two-stage mesh chksum %d doesn't correspond to any mesh in level \"%s\"\n"), hash,
                (*lst(cur_level_index)).name);
        }
    }
    1
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_read_automap_labels(s: *mut Savegame) -> i32 {
    count(F_READ_AUTOMAP_LABELS);
    let script = level_script_find_index(cur_level_index, rs_ls_core_cb_level_script_name());
    let d = (*s).map_labels.data;
    let n = rd_i32(d);
    let mut off = 4;
    for _ in 0..n.max(0) {
        let rlevel = rd_i32(d.offset(off as isize));
        let rscript = rd_i32(d.offset((off + 4) as isize));
        let x = f32::from_bits(rd_u32(d.offset((off + 8) as isize)));
        let z = f32::from_bits(rd_u32(d.offset((off + 12) as isize)));
        let layer = rd_i32(d.offset((off + 16) as isize));
        let mut text = [0u8; 0x20 + 1];
        // strcpy into a 0x20-byte local: the record's text field is zero-padded, so at most 0x20 characters.
        strncpy(text.as_mut_ptr(), d.offset((off + 20) as isize), 0x20);
        off += LABEL_SIZE;
        if rlevel == cur_level_index && rscript == script {
            let index = rs_ls_core_cb_label_alloc();
            if index < 0 {
                break;
            }
            rs_ls_core_cb_label_set(index, x, z, layer, text.as_ptr());
        }
    }
    1
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_set_pending_load(s: *mut Savegame, filename: *const u8, slot: i32) {
    count(F_SET_PENDING_LOAD);
    strcpy((*s).pending_load.as_mut_ptr(), filename);
    (*s).pending_slot = slot;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_pending_load_length(s: *mut Savegame) -> i32 {
    count(F_PENDING_LOAD_LENGTH);
    strlen((*s).pending_load.as_ptr()) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_load_pending(s: *mut Savegame) -> i32 {
    count(F_LOAD_PENDING);
    crate::history::forget(); // round 22: another game begins
    crate::encyclopedia::page::forget(); // round 23
    let r = rs_ls_core_cb_savegame_read((*s).pending_load.as_ptr(), (*s).pending_slot);
    (*s).pending_load[0] = 0;
    (*s).pending_slot = -1;
    r
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_script_event_flag_clear() {
    count(F_EVENT_FLAG_CLEAR);
    level_script_event_active = false;
}

// ---- Game stages ------------------------------------------------------------------------------------------------------
unsafe fn sf(level: i32, name: *const u8) {
    set_flag(sg(), level, name, true);
}
unsafe fn gf(level: i32, name: *const u8) -> bool {
    get_flag(sg(), level, name) != 0
}
/// 0x4d42e0 game_stage_set: the two fall-through switches written as stage tests (each case runs for every stage
/// at or above its own, in the C++'s order).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_game_stage_set(stage: i32) {
    count(F_GAME_STAGE_SET);
    if game_flags & GF_MULTIPLAYER != 0 {
        return;
    }
    // The first switch enters at `stage` (1..22) and falls through to case 1; any other value runs nothing.
    let st = if (1..=22).contains(&stage) { stage } else { 0 };
    let at = |k: i32| st >= k && st != 0;
    if at(21) {
        sf(23, cs!("ready_for_end"));
    }
    if at(20) {
        sf(39, cs!("trapped_titus"));
        sf(22, cs!("trapped_luminar"));
    }
    if at(19) {
        if !gf(22, cs!("trapped_luminar")) {
            sf(39, cs!("trapped_titus"));
        } else if !gf(39, cs!("trapped_titus")) {
            sf(14, cs!("trapped_luminar"));
        }
    }
    if at(18) { sf(27, cs!("trapped_pyrul")); }
    if at(17) { sf(26, cs!("got_scrolls")); }
    if at(16) { sf(22, cs!("found_yago")); }
    if at(15) { sf(34, cs!("got_ring_of_jade")); }
    if at(14) { sf(20, cs!("got_ring_of_forest")); }
    if at(13) { sf(28, cs!("got_ring_of_wind")); }
    if at(12) { sf(16, cs!("got_ring_of_water")); }
    if at(11) { sf(0, cs!("found_rosalind2")); }
    if at(10) { sf(29, cs!("found_joseph")); }
    if at(8) { sf(25, cs!("found_galienne")); }
    if at(7) {
        sf(14, cs!("got_ring_of_fire"));
        sf(12, cs!("got_ring_of_stone"));
    }
    if at(6) {
        if !gf(14, cs!("got_ring_of_fire")) {
            sf(12, cs!("got_ring_of_stone"));
        } else if !gf(12, cs!("got_ring_of_stone")) {
            sf(14, cs!("got_ring_of_fire"));
        }
    }
    if at(5) && !jekhar_joined && !level_entered_by_load {
        rs_ls_core_cb_party_member_join(cs!("Jekhar"));
        jekhar_joined = true;
    }
    if at(4) { sf(1, cs!("got_ring_of_light")); }
    if at(3) {
        sf(15, cs!("iona_ext_found_rosalind"));
        if !rosalind_joined && !level_entered_by_load {
            rs_ls_core_cb_party_member_join(cs!("Rosalind"));
            rosalind_joined = true;
        }
    }
    if at(2) {
        sf(5, cs!("sewer_grate_open"));
        sf(9, cs!("sewer_found_tb"));
        sf(24, cs!("got_ring_of_darkness"));
        sf(24, cs!("lpalaceint_yago_found"));
    }
    if at(1) {
        sf(6, cs!("lenele1c_flag_found_flece"));
        if !flece_joined && !level_entered_by_load {
            rs_ls_core_cb_party_member_join(cs!("Flece"));
            flece_joined = true;
        }
    }
    if level_entered_by_load {
        return;
    }
    // The second switch enters at `stage` (0..22) and falls through to case 0.
    if !(0..=22).contains(&stage) {
        return;
    }
    let at = |k: i32| stage >= k;
    if at(22) { rs_ls_core_cb_party_set_level(30); }
    if at(20) { rs_ls_core_cb_party_set_level(24); }
    if at(19) { rs_ls_core_cb_party_set_level(23); }
    if at(18) { rs_ls_core_cb_party_set_level(22); }
    if at(15) {
        rs_ls_core_cb_party_acquire_item(cs!("Ring of Jade"));
        rs_ls_core_cb_party_set_level(21);
    }
    if at(14) {
        rs_ls_core_cb_party_set_level(20);
        rs_ls_core_cb_party_acquire_item(cs!("Ring of Forest"));
    }
    if at(13) {
        rs_ls_core_cb_party_set_level(19);
        rs_ls_core_cb_party_acquire_item(cs!("Ring of Four Winds"));
    }
    if at(12) {
        rs_ls_core_cb_party_set_level(18);
        rs_ls_core_cb_party_acquire_item(cs!("Ring of Water"));
    }
    if at(11) { rs_ls_core_cb_party_set_level(17); }
    if at(10) { rs_ls_core_cb_party_set_level(15); }
    if at(9) { rs_ls_core_cb_party_set_level(14); }
    if at(7) {
        rs_ls_core_cb_party_set_level(12);
        rs_ls_core_cb_party_acquire_item(cs!("Ring of Fire"));
    }
    if at(6) {
        rs_ls_core_cb_party_set_level(11);
        rs_ls_core_cb_party_acquire_item(cs!("Ring of Stone"));
    }
    if at(5) { rs_ls_core_cb_party_set_level(10); }
    if at(4) {
        rs_ls_core_cb_party_set_level(9);
        rs_ls_core_cb_party_acquire_item(cs!("Ring of Light"));
    }
    if at(2) {
        rs_ls_core_cb_party_set_level(7);
        rs_ls_core_cb_party_acquire_item(cs!("Ring of Darkness"));
    }
    if at(1) { rs_ls_core_cb_party_set_level(5); }
    rs_ls_core_cb_party_set_level(4);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_game_stage_get() -> i32 {
    count(F_GAME_STAGE_GET);
    if gf(23, cs!("ready_for_end")) { return 21; }
    if gf(39, cs!("trapped_titus")) && gf(22, cs!("trapped_luminar")) { return 20; }
    if gf(22, cs!("trapped_luminar")) || gf(39, cs!("trapped_titus")) { return 19; }
    if gf(27, cs!("trapped_pyrul")) { return 18; }
    if gf(26, cs!("got_scrolls")) { return 17; }
    if gf(22, cs!("found_yago")) { return 16; }
    if gf(34, cs!("got_ring_of_jade")) { return 15; }
    if gf(20, cs!("got_ring_of_forest")) { return 14; }
    if gf(28, cs!("got_ring_of_wind")) { return 13; }
    if gf(16, cs!("got_ring_of_water")) { return 12; }
    if gf(0, cs!("found_rosalind2")) { return 11; }
    if gf(29, cs!("found_joseph")) { return 10; }
    if gf(17, cs!("act2_done")) { return 9; }
    if gf(25, cs!("found_galienne")) { return 8; }
    if gf(14, cs!("got_ring_of_fire")) && gf(12, cs!("got_ring_of_stone")) { return 7; }
    if gf(14, cs!("got_ring_of_fire")) || gf(12, cs!("got_ring_of_stone")) { return 6; }
    if gf(24, cs!("found_jekhar")) { return 5; }
    if gf(1, cs!("got_ring_of_light")) { return 4; }
    if gf(15, cs!("iona_ext_found_rosalind")) { return 3; }
    if gf(24, cs!("got_ring_of_darkness")) { return 2; }
    gf(6, cs!("lenele1c_flag_found_flece")) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_savegame_location_allowed() -> i32 {
    count(F_LOCATION_ALLOWED);
    savegame_location_allowed()
}
unsafe fn savegame_location_allowed() -> i32 {
    if level_script_event_active || crate::skirmish::running() { // round 19: the battle mode: no save, quick save or autosave
        return 1;
    }
    if crate::editor_levels::visiting() { return 2; } // round 20: a level opened from the script editor: "Cannot save in this area."
    if !cur_summon.is_null()
        && (rs_ls_core_cb_char_ai_is_mode(cur_summon, AI_STATE_SUMMONING) || rs_ls_core_cb_char_obj_flags(cur_summon) & 1 == 0)
    {
        return 3;
    }
    let end = rs_ls_core_cb_living_end(LIST_LIVE);
    let pend = rs_ls_core_cb_player_end(LIST_PARTY);
    let mut c = rs_ls_core_cb_living_first(LIST_LIVE);
    while c != end {
        let t = rs_ls_core_cb_char_type(c);
        if (t == 5 || t == 9) && rs_ls_core_cb_char_ai_is_mode(c, AI_STATE_COMBAT) {
            let mut p = rs_ls_core_cb_player_first(LIST_PARTY);
            while p != pend {
                if rs_ls_core_cb_player_handle(p) == rs_ls_core_cb_char_ai_target(c) {
                    return 1;
                }
                p = rs_ls_core_cb_player_next(p);
            }
        }
        c = rs_ls_core_cb_char_live_next(c);
    }
    let l = cur_level_index;
    match l {
        -1 => 2,
        9 => 0,
        14 => if gf(l, cs!("room8")) { 0 } else { 2 },
        27 => if gf(l, cs!("pyrulstart")) { 2 } else { 0 },
        34 => if gf(l, cs!("got_laharah_spirit")) { 2 } else { 0 },
        37 => if gf(l, cs!("mach_intro")) { 2 } else { 0 },
        _ => 0,
    }
}

// ---- Console commands ----------------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cmd_gamestage() {
    count(F_CMD_GAMESTAGE);
    if calling_a_command_function != 0 {
        rs_ls_core_cb_process_command(ARG_INT); console_stop!();
        rs_ls_core_game_stage_set(command_argument_int);
        return;
    }
    if checking_status_for_command != 0 {
        let b = rs_ls_core_cb_string_buffer();
        rs_ls_core_cb_sprintf_s(b, cs!("%s"), cs!("Can't properly judge game stage."));
        rs_ls_core_cb_print_to_console(b);
    }
    if doing_help_for_comand != 0 {
        rs_ls_core_cb_print_to_console(cs!("Usage: gamestage <x>, where x is the stage of the game."));
    }
}
/// The filename checks shared by the two commands; false when one printed its message.
unsafe fn check_filename() -> bool {
    let len = strlen((core::ptr::addr_of!(next_arg) as *const u8)) as i32;
    if len <= 0 {
        rs_ls_core_cb_print_to_console(cs!("No filename specified."));
        return false;
    }
    if len > 0x1f - 4 {
        rs_ls_core_cb_print_to_console(cs!("Filename is too long."));
        return false;
    }
    if has_any((core::ptr::addr_of!(next_arg) as *const u8), b"\\/:*?\"<>|.") {
        rs_ls_core_cb_print_to_console(cs!("Filename contains invalid characters."));
        return false;
    }
    true
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cmd_savegame() {
    count(F_CMD_SAVEGAME);
    if doing_help_for_comand != 0 {
        rs_ls_core_cb_print_to_console(cs!("Usage: savegame <x>, where x is the filename (do not include extension)"));
        return;
    }
    if calling_a_command_function == 0 {
        return;
    }
    if rs_ls_core_cb_gameseq_state() != 4 {
        rs_ls_core_cb_print_to_console(cs!("Can only save in gameplay mode."));
        return;
    }
    match savegame_location_allowed() {
        1 => {
            rs_ls_core_cb_print_to_console(cs!("Cannot save in combat."));
            return;
        }
        2 => {
            rs_ls_core_cb_print_to_console(cs!("Cannot save in this area."));
            return;
        }
        3 => {
            rs_ls_core_cb_print_to_console(cs!("Cannot save while summon is emerging."));
            return;
        }
        _ => {}
    }
    rs_ls_core_cb_process_command(ARG_STRING); console_stop!();
    if !check_filename() {
        return;
    }
    let mut filename = [0u8; 0x20];
    rs_ls_core_cb_file_change_ext(filename.as_mut_ptr(), (core::ptr::addr_of!(next_arg) as *const u8), cs!(".sav"));
    rs_ls_core_cb_save_prepare();
    let mut description = [0u8; 0x100];
    strcpy(description.as_mut_ptr(), cs!("No description"));
    let b = rs_ls_core_cb_string_buffer();
    if rs_ls_core_cb_savegame_write(filename.as_ptr(), description.as_ptr()) != 0 {
        rs_ls_core_cb_sprintf_s(b, cs!("Saved \"%s\".\n"), filename.as_ptr());
    } else {
        rs_ls_core_cb_sprintf_s(b, cs!("Error saving \"%s\".\n"), filename.as_ptr());
    }
    rs_ls_core_cb_print_to_console(b);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cmd_loadgame() {
    count(F_CMD_LOADGAME);
    if doing_help_for_comand != 0 {
        rs_ls_core_cb_print_to_console(cs!("Usage: loadgame <x>, where x is the filename (do not include extension)"));
        return;
    }
    if calling_a_command_function == 0 {
        return;
    }
    rs_ls_core_cb_process_command(ARG_STRING); console_stop!();
    if !check_filename() {
        return;
    }
    let mut filename = [0u8; 0x20];
    rs_ls_core_cb_file_change_ext(filename.as_mut_ptr(), (core::ptr::addr_of!(next_arg) as *const u8), cs!(".sav"));
    // The C++'s level and script name locals are 0x40 bytes (the header fields 0x80 and 0x20); room for both here.
    let mut level_name = [0u8; 0x80];
    let mut script_name = [0u8; 0x40];
    let mut description = [0u8; 0x100];
    let mut t = 0f32;
    let mut unk = 0;
    if rs_ls_core_cb_savegame_read_info(filename.as_ptr(), level_name.as_mut_ptr(), script_name.as_mut_ptr(), &mut unk, &mut t,
        description.as_mut_ptr()) != 0
    {
        rs_ls_core_set_pending_load(sg(), filename.as_ptr(), 0);
        rs_ls_core_cb_game_change_level(level_name.as_ptr(), script_name.as_ptr());
    } else {
        rs_ls_core_cb_print_to_console(cs!("Unable to read header from file.\n"));
    }
}

// ---- Level script selection and helpers ---------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_script_select() {
    count(F_LEVEL_SCRIPT_SELECT);
    level_script_init_fn = 0;
    level_script_frame_fn = 0;
    level_script_leave_fn = 0;
    level_script_use_fn = 0;
    level_script_unk14_fn = 0;
    level_script_action_fn = 0;
    cur_level_index = level_script_find(rs_ls_core_cb_level_filename());
    if cur_level_index != -1 && (*lst(cur_level_index)).init != 0 && game_flags & GF_MULTIPLAYER == 0 {
        let t = lst(cur_level_index);
        level_script_init_fn = (*t).init;
        level_script_frame_fn = (*t).frame;
        level_script_leave_fn = (*t).leave;
        level_script_use_fn = (*t).use_;
        level_script_unk14_fn = (*t).unused14;
        level_script_action_fn = (*t).action;
    } else {
        // (the C++ formats "Unable to locate level script info for %s\n" into a local nobody reads)
        let slot = rs_ls_core_cb_effect_name_slot();
        strcpy(slot, rs_ls_core_cb_level_filename());
        strcat(slot, cs!(".vfx"));
        rs_ls_core_cb_create_world_effects();
    }
    rs_ls_core_cb_level_script_reparse();
    if game_flags & GF_MULTIPLAYER != 0 && cur_level_index != -1 {
        rs_ls_core_cb_set_level_music((*lst(cur_level_index)).music);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_script_load_steps(level_file: *const u8) -> i32 {
    count(F_LEVEL_SCRIPT_LOAD_STEPS);
    let mut name = [0u8; 0x100];
    rs_ls_core_cb_file_strip_ext(name.as_mut_ptr(), level_file);
    let i = level_script_find(name.as_ptr());
    if i != -1 {
        return (*lst(i)).load_steps;
    }
    10000
}
/// 0x4d5720 level_add_navpoint: the navpoint dropped onto the geometry below it (a ray 1 up, 1000 down).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_add_navpoint(src: *mut u8) -> bool {
    count(F_LEVEL_ADD_NAVPOINT);
    let n = navpoint_count;
    navpoint_count += 1;
    let rec = rs_ls_core_cb_navpoint_rec(n);
    let mut pos = [0f32; 3];
    let mut h = 0f32;
    let name = rs_ls_core_cb_s3dnav(src, pos.as_mut_ptr(), &mut h);
    strcpy(rec, name);
    let recf = rec.add(0x10) as *mut f32;
    // navpoint: heading +0x10, pos +0x14, layer +0x20, ground_height +0x24 (asserted in the glue)
    core::ptr::write_unaligned(rec.add(0x14) as *mut [f32; 3], pos);
    core::ptr::write_unaligned(recf, h);
    wr_i32(rec.add(0x24), 0);
    wr_i32(rec.add(0x20), 0);
    // lobj_ray: start, dir, _unk18; flags, require_flags, exclude_flags.
    let ray = [pos[0], pos[1] + 1.0, pos[2], 0.0, -1000.0, 0.0, 0.0];
    let flags = [0u32, 0, 0x400];
    let mut t = 0f32;
    let mut face = 0;
    if rs_ls_core_cb_raycast(ray.as_ptr(), flags.as_ptr(), &mut t, &mut face) != 0 {
        // ray.start + ray.dir * t: each product rounded to f32 (the inline operators' vector3 results), then the sums.
        let hit = [ray[0] + ray[3] * t, ray[1] + ray[4] * t, ray[2] + ray[5] * t];
        let mut layer = rs_ls_core_cb_face_layer(face);
        if layer == -1 {
            // (the C++ formats a warning into a local nobody reads)
            layer = 0;
        }
        wr_i32(rec.add(0x20), layer);
        core::ptr::write_unaligned(rec.add(0x14) as *mut [f32; 3], hit);
    }
    true
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_navpoints_reset() {
    count(F_NAVPOINTS_RESET);
    navpoint_count = 0;
    level_item_count = 0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_script_object_suspend(index: i32) {
    count(F_SCRIPT_OBJECT_SUSPEND);
    if index == -1 {
        return;
    }
    let c = rs_ls_core_cb_living_from_handle(rs_ls_core_cb_so_handle(index));
    if rs_ls_core_cb_so_suspended(index) == 0 {
        rs_ls_core_cb_char_ai_goals_clear(c);
        rs_ls_core_cb_char_ai_go_idle(c);
    }
    rs_ls_core_cb_so_set_suspended(index);
    if !rs_ls_core_cb_char_get_current_move(c).is_null() {
        rs_ls_core_cb_char_clear_action_anims(c);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_script_object_resume_index(index: i32) {
    count(F_SCRIPT_OBJECT_RESUME_INDEX);
    if index == -1 {
        return;
    }
    if rs_ls_core_cb_so_suspended(index) != 0 {
        rs_ls_core_cb_so_resume(index);
    }
}
/// 0x4d5990 conversation_execute_action: the +Action: kinds of a dialogue line.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_conversation_execute_action(a: *mut u8) {
    count(F_CONVERSATION_EXECUTE_ACTION);
    let (mut kind, mut value, mut species) = (0, 0, 0);
    let mut flag: *const u8 = null();
    let name = rs_ls_core_cb_action(a, &mut kind, &mut value, &mut species, &mut flag);
    let mut buf = [0u8; 0x100];
    let mut item_name = [0u8; 0x100];
    match kind {
        0 => {
            if level_script_action_fn != 0 {
                rs_ls_core_cb_call_action_hook(level_script_action_fn, a);
            }
        }
        6 => set_flag(sg(), cur_level_index, name, true),
        7 => rs_ls_core_cb_set_topic_available(name, rs_ls_core_cb_party_count_item_type(value) != 0),
        8 => {
            if gf(value, flag) {
                rs_ls_core_cb_set_topic_available(name, true);
            }
        }
        9 => {
            if rs_ls_core_cb_party_count_item_type(value) != 0 {
                rs_ls_core_cb_set_topic_available(name, false);
            }
        }
        10 => {
            if gf(value, flag) {
                rs_ls_core_cb_set_topic_available(name, false);
            }
        }
        11 => rs_ls_core_cb_set_topic_available(name, party_gold >= value),
        12 => {
            if party_gold >= value {
                rs_ls_core_cb_set_topic_available(name, false);
            }
        }
        1 => {
            let end = rs_ls_core_cb_player_end(LIST_PARTY);
            let mut p = rs_ls_core_cb_player_first(LIST_PARTY);
            while p != end {
                let c = rs_ls_core_cb_living_from_handle(rs_ls_core_cb_player_handle(p));
                let f = rs_ls_core_cb_char_flags(c);
                if f & CF_SUMMON == 0 && f & CF_HIDDEN == 0 {
                    if species == -1 {
                        rs_ls_core_cb_char_add_xp(c, value);
                    } else if rs_ls_core_cb_char_species(c) == species {
                        rs_ls_core_cb_char_add_xp(c, value);
                        let fmt = rs_ls_core_cb_xstr(469);
                        rs_ls_core_cb_sprintf_si(buf.as_mut_ptr(), fmt, rs_ls_core_cb_char_get_name(c), value);
                        rs_ls_core_cb_dialogue_show_line(buf.as_ptr());
                        break;
                    }
                }
                p = rs_ls_core_cb_player_next(p);
            }
            if species == -1 {
                rs_ls_core_cb_sprintf_i(buf.as_mut_ptr(), rs_ls_core_cb_xstr(470), value);
                rs_ls_core_cb_dialogue_show_line(buf.as_ptr());
            }
        }
        2 => {
            if species == -1 {
                return;
            }
            let end = rs_ls_core_cb_player_end(LIST_PARTY);
            let mut p = rs_ls_core_cb_player_first(LIST_PARTY);
            while p != end {
                let c = rs_ls_core_cb_living_from_handle(rs_ls_core_cb_player_handle(p));
                let f = rs_ls_core_cb_char_flags(c);
                if f & CF_SUMMON == 0 && f & CF_HIDDEN == 0 && rs_ls_core_cb_char_species(c) == species {
                    rs_ls_core_cb_player_set_skill_points(p, rs_ls_core_cb_player_skill_points(p).wrapping_add(value));
                    let fmt = rs_ls_core_cb_xstr(471);
                    rs_ls_core_cb_sprintf_si(buf.as_mut_ptr(), fmt, rs_ls_core_cb_char_get_name(c), value);
                    rs_ls_core_cb_dialogue_show_line(buf.as_ptr());
                    break;
                }
                p = rs_ls_core_cb_player_next(p);
            }
        }
        3 => {
            party_gold = party_gold.wrapping_add(value);
            if party_gold < 0 {
                party_gold = 0;
            }
            if value >= 0 {
                rs_ls_core_cb_sprintf_i(buf.as_mut_ptr(), rs_ls_core_cb_xstr(472), value);
            } else {
                rs_ls_core_cb_sprintf_i(buf.as_mut_ptr(), rs_ls_core_cb_xstr(473), value.wrapping_neg());
            }
            rs_ls_core_cb_dialogue_show_line(buf.as_ptr());
        }
        4 => {
            rs_ls_core_cb_inv_add_type(value, 1, -1);
            rs_ls_core_cb_item_display_name(item_name.as_mut_ptr(), value);
            rs_ls_core_cb_sprintf_s(buf.as_mut_ptr(), rs_ls_core_cb_xstr(474), item_name.as_ptr());
            rs_ls_core_cb_dialogue_show_line(buf.as_ptr());
        }
        5 => {
            let slot = rs_ls_core_cb_inv_find_type(value);
            if slot < 0 {
                return;
            }
            let n = rs_ls_core_cb_inv_slot_count(slot);
            if n > 1 {
                rs_ls_core_cb_inv_slot_set_count(slot, n - 1);
            } else {
                rs_ls_core_cb_inv_remove(slot);
            }
            rs_ls_core_cb_item_display_name(item_name.as_mut_ptr(), value);
            rs_ls_core_cb_sprintf_s(buf.as_mut_ptr(), rs_ls_core_cb_xstr(475), item_name.as_ptr());
            rs_ls_core_cb_dialogue_show_line(buf.as_ptr());
        }
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_script_use(name: *const u8) -> i8 {
    count(F_LEVEL_SCRIPT_USE);
    if level_script_use_fn != 0 {
        return rs_ls_core_cb_call_use_hook(level_script_use_fn, name);
    }
    0
}
/// The three door commands (0 open, 1 close, 2 toggle). door_find_by_name's result is not tested (an unknown name:
/// NULL on both sides under RUST_LS_CORE, garbage in the original; counted).
unsafe fn cmd_door(which: i32, usage: *const u8) {
    if calling_a_command_function != 0 {
        rs_ls_core_cb_process_command(ARG_STRING); console_stop!();
        let l = rs_ls_core_cb_door_find((core::ptr::addr_of!(next_arg) as *const u8));
        if l.is_null() {
            count(E_DOOR_UNKNOWN);
        }
        rs_ls_core_cb_door_command(l, which);
    }
    if doing_help_for_comand != 0 {
        rs_ls_core_cb_print_to_console(usage);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cmd_door_open() {
    count(F_CMD_DOOR_OPEN);
    cmd_door(0, cs!("Usage: door_open door_name"));
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cmd_door_close() {
    count(F_CMD_DOOR_CLOSE);
    cmd_door(1, cs!("Usage: door_close door_name"));
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cmd_door_toggle() {
    count(F_CMD_DOOR_TOGGLE);
    cmd_door(2, cs!("Usage: door_toggle door_name"));
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_script_flag_hash_known(hash: u32) -> i32 {
    count(F_FLAG_HASH_KNOWN);
    for level in 0..NUM_LEVELS as i32 {
        let t = lst(level);
        for i in 0..(*t).num_flags.max(0) {
            if hash == *(*t).flag_hashes.offset(i as isize) {
                return 1;
            }
        }
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_script_int_hash_known(hash: u32) -> i32 {
    count(F_INT_HASH_KNOWN);
    for level in 0..NUM_LEVELS as i32 {
        let t = lst(level);
        for i in 0..(*t).num_ints.max(0) {
            if hash == *(*t).int_hashes.offset(i as isize) {
                return 1;
            }
        }
    }
    0
}
/// 0x4d5f50 name_hash_nocase: the CRC-32 (vsdk's Crc32, through the shim) of the lower-cased name.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_name_hash_nocase(name: *const u8) -> i32 {
    count(F_NAME_HASH_NOCASE);
    if name.is_null() {
        return 0;
    }
    let len = strlen(name);
    let mut buf = [0u8; 1024];
    if len > 0x7f {
        count(E_LONG_NAME);
    }
    let n = if len < buf.len() { len } else { buf.len() };
    for i in 0..n {
        let c = *name.add(i);
        buf[i] = if c.is_ascii_uppercase() {
            c + 32
        } else if c < 0x80 {
            c
        } else {
            // tolower of a negative char (the CRT's answer, whatever the locale table gives)
            rs_ls_core_cb_tolower(c as i8 as i32) as u8
        };
    }
    rs_ls_core_cb_crc32(buf.as_ptr(), len as i32) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_quest_find_by_name(name: *const u8) -> i32 {
    count(F_QUEST_FIND_BY_NAME);
    if name.is_null() {
        return 0;
    }
    let mut i = 0;
    while i < quest_count {
        if stricmp(name, (*quest(i)).name) == 0 {
            return i;
        }
        i += 1;
    }
    -1
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_quest_journal_set_entry(q: i32, value: i32) {
    count(F_QUEST_JOURNAL_SET_ENTRY);
    quest_journal_set_entry(q, value)
}
unsafe fn quest_journal_set_entry(q: i32, value: i32) {
    if q < 0 || q >= MAX_QUESTS {
        return;
    }
    set_quest_bit(sg(), q, value != 0);
    rs_ls_core_cb_hud_quest_updated();
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_quest_get_current_step(q: i32) -> i32 {
    count(F_QUEST_GET_CURRENT_STEP);
    if q < 0 || q >= quest_count {
        return -1;
    }
    if get_quest_bit(sg(), q) == 0 {
        return -1;
    }
    let mut step = -1;
    let qi = quest(q);
    let inv = (*qi).invalidate_step as i32;
    let steps = core::ptr::addr_of!((*qi).steps) as *const QuestStep;
    for i in 0..(*qi).num_steps as i32 {
        if inv >= 0 && i == inv {
            break;
        }
        let h = (*steps.offset(i as isize)).flag_hash;
        if h != 0 && find_flag_level(sg(), h) == 0 {
            break;
        }
        step += 1;
    }
    step
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_script_find(level_name: *const u8) -> i32 {
    count(F_LEVEL_SCRIPT_FIND);
    level_script_find(level_name)
}
unsafe fn level_script_find(level_name: *const u8) -> i32 {
    for i in 0..NUM_LEVELS as i32 {
        if stricmp(level_name, (*lst(i)).name) == 0 {
            return i;
        }
    }
    -1
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_script_find_index(level: i32, script_name: *const u8) -> i32 {
    count(F_LEVEL_SCRIPT_FIND_INDEX);
    level_script_find_index(level, script_name)
}
unsafe fn level_script_find_index(level: i32, script_name: *const u8) -> i32 {
    for i in 0..NUM_SLOTS as i32 {
        let info = save_info(level, i);
        if (*info).name.is_null() {
            return -1;
        }
        if stricmp((*info).name, script_name) == 0 {
            return i;
        }
    }
    -1
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_table_find_id(level: i32) -> i32 {
    count(F_LEVEL_TABLE_FIND_ID);
    let t = core::ptr::addr_of!(level_table) as *const LevelTableEntry;
    for i in 0..26 {
        if (*t.offset(i)).id == level {
            return i as i32;
        }
    }
    -1
}
/// 0x4d63b0 level_format_display_name: the localized name up to its first digit or '#'.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_format_display_name(out: *mut u8, level: i32) {
    count(F_LEVEL_FORMAT_DISPLAY_NAME);
    if level == -1 {
        strcpy(out, rs_ls_core_cb_xstr(352));
        return;
    }
    let mut i = 0;
    let mut text: *const u8 = null();
    while i < 51 {
        let n = rs_ls_core_cb_display_name(i, &mut text);
        if stricmp(n, (*lst(level)).name) == 0 {
            break;
        }
        i += 1;
    }
    if i >= 51 || strlen(text) == 0 {
        strcpy(out, rs_ls_core_cb_xstr(352));
        return;
    }
    let set = b"#01234567890";
    let mut n = 0;
    while *text.add(n) != 0 && !set.contains(&*text.add(n)) {
        n += 1;
    }
    if n != 0 {
        strncpy(out, text, n);
        *out.add(n) = 0;
    } else {
        strcpy(out, text);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_table_display_name(level: i32) -> *mut u8 {
    count(F_LEVEL_TABLE_DISPLAY_NAME);
    if level < 0 || level >= 26 {
        return null_mut();
    }
    rs_ls_core_cb_localize((*(core::ptr::addr_of!(level_table) as *const LevelTableEntry).offset(level as isize)).display_name)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_ambient_pause_all() {
    count(F_AMBIENT_PAUSE_ALL);
    let mut i = 0;
    while i < rs_ls_core_cb_ambient_count() {
        rs_ls_core_cb_ambient_pause(i, true);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_level_ambient_unpause_all() {
    count(F_AMBIENT_UNPAUSE_ALL);
    let mut i = 0;
    while i < rs_ls_core_cb_ambient_count() {
        rs_ls_core_cb_ambient_pause(i, false);
        i += 1;
    }
}

