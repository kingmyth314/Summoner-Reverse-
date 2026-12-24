//! Round 12 of the parallel Rust port (2026-12-20): the table parsers of the game's records: conversations, items,
//! materials, spells, experience, credits, surfaces, music and feedback, sounds, boss attacks. Notes:
//! src/rust/notes/tables_game.md. The glue: src/decomp/modern/rust_tables_game.cpp; the header with the C++'s layout
//! asserts: src/decomp/include/engine/rust/tables_game_rust.h.
//!
//! The ten functions are ported whole (their C++ stays as cpp_<name>, the reference):
//! boss_ai_parse_table 0x4a1790, music_feedback_parse_tables 0x4691e0, surfaces_parse_table 0x468e30,
//! items_parse_table 0x44a090, materials_parse_table 0x449f60, credits_parse_table 0x408620, spells_parse_table
//! 0x47a190, conversation::parse_table 0x4fee50, experience_parse_table 0x489930, sounds_parse_table 0x521a60.
//!
//! - The data stays the C++'s: the globals by their names, gamesound.cpp's file statics through `tables_game_gs_d`.
//!   Records are written by offset (the x64 layouts; tables_game_rust.h asserts every offset used here).
//! - Every call out of the module goes through the glue's shims (`rs_tables_game_cb_*`): TextFile's members, the pools,
//!   the conversation records' members, and the game functions. C library functions are called directly.
//! - Each body parses into a TextFile its caller constructed and destroys (the glue's frame, until the frame-object
//!   device; conversation's three pending pools likewise).
//! - Float semantics of the 64-bit build (-ffp-eval-method=double): products in f64, rounded to f32 at the store.
//! - Writes the C++ does without a bounds check (more than four mods, the status index, the boss stage, the armour
//!   texture slots) use raw pointer arithmetic with the same offsets, so they land where the C++'s land.

#![cfg(not(test))]

use core::ffi::{c_char, c_int, c_void};
use core::ptr::{addr_of, addr_of_mut, null, null_mut};

pub const C_BOSS_AI: usize = 0;
pub const C_MUSIC_FEEDBACK: usize = 1;
pub const C_SURFACES: usize = 2;
pub const C_ITEMS: usize = 3;
pub const C_MATERIALS: usize = 4;
pub const C_CREDITS: usize = 5;
pub const C_SPELLS: usize = 6;
pub const C_CONVERSATION: usize = 7;
pub const C_EXPERIENCE: usize = 8;
pub const C_SOUNDS: usize = 9;
pub const C_COUNT: usize = 10;
rs_counters!(rs_tables_game_counters, TablesGameCounters, C_COUNT);

type Tf = *mut c_void;

/// One f32 widened, as the 64-bit build evaluates (`-ffp-eval-method=double`).
#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}

// ---- Layouts (x64; asserted in tables_game_rust.h) ------------------------------------------------------------------

const IT_SIZE: usize = 0x148;
const IT_NAME: usize = 0x0;
const IT_KIND: usize = 0x8;
const IT_MATERIAL: usize = 0xc;
const IT_MODEL: usize = 0x10;
const IT_MESH: usize = 0x18;
const IT_ANIMATION: usize = 0x20;
const IT_VALUE: usize = 0x28;
const IT_SLOT: usize = 0x2c;
const IT_SKILL_MODS: usize = 0x30;
const IT_RESIST_MODS: usize = 0x50;
const IT_STAT_MODS: usize = 0x70;
const IT_STATUS_EFFECTS: usize = 0x80;
const IT_AP_REGEN: usize = 0x8c;
const IT_CHARGE_EFFECT: usize = 0x90;
const IT_FLAGS: usize = 0x98;
const IT_BITMAP: usize = 0x9a;
const IT_RENDER_MASK: usize = 0x9c;
const IT_RESTRICTED: usize = 0xa3;
const IT_DAMAGE: usize = 0xa8;
const IT_WEAPON_FLAGS: usize = 0xaa;
const IT_WEAPON_SKILL: usize = 0xac;
const IT_SPEED: usize = 0xb0;
const IT_ATTACK_RADIUS: usize = 0xb4;
const IT_WEIGHT: usize = 0xb8;
const IT_DROP_TAG1: usize = 0xbc;
const IT_DROP_TAG2: usize = 0xc0;
const IT_RENDER_DISTANCE: usize = 0xc4;
const IT_WEAPON_CLASS: usize = 0xc8;
const IT_DAMAGE_TYPE: usize = 0xcc;
const IT_ELEMENTAL_DAMAGE: usize = 0xd0;
const IT_WEAPON_TRIGGERED: usize = 0xd8;
const IT_ARMOUR_TEXTURES: usize = 0xa8; // [2][4][4] of 32-bit pointers (PTR32)
const IT_ARMOUR_SPEED: usize = 0x128;
const IT_ARMOUR_WEIGHT: usize = 0x12c;
const IT_PROTECTION: usize = 0x130;
const IT_ARMOUR_TRIGGERED: usize = 0x138;
const IT_DESCRIPTION: usize = 0x140;
const NUM_HERO_MODELS: usize = 7;
const MAX_ITEM_TYPES: i32 = 0x209;
const ITF_NOT_IDENTIFIED: u16 = 0x01;
const ITF_UNIDENTIFIED_TBL: u16 = 0x08;
const ITF_STEALTH: u16 = 0x10;
const ITEM_MOD_SIZE: c_int = 8; // item_mod, item_stat_mod
const CHARGE_EFFECT_SIZE: c_int = 0x18;
const TRIGGERED_EFFECT_SIZE: c_int = 0xc;

const MAT_SIZE: usize = 0x14;
const MAX_MATERIALS: usize = 17;

const SP_SIZE: usize = 0xa8;
const SP_SPELL_CLASS: usize = 0x0;
const SP_INDEX: usize = 0x4;
const SP_NAME: usize = 0x8;
const SP_CAST_EFFECT: usize = 0x10;
const SP_CAST_SOUND: usize = 0x18;
const SP_HIT_EFFECT: usize = 0x28;
const SP_HIT_SOUND: usize = 0x30;
const SP_PRELOADED_HIT_EFFECT: usize = 0x40;
const SP_MISC_EFFECT: usize = 0x48;
const SP_MISC_SOUND: usize = 0x50;
const SP_BANISH_EFFECT: usize = 0x60;
const SP_VARIATION: usize = 0x78;
const SP_COST: usize = 0x7c;
const SP_SKILL: usize = 0x80;
const SP_HIT_CHANCE: usize = 0x84;
const SP_DIE: usize = 0x88;
const SP_DURATION: usize = 0x8c;
const SP_RECOVERY_TIME: usize = 0x8e;
const SP_AI_RECOVERY_TIME: usize = 0x90;
const SP_LOOP_TIME: usize = 0x92;
const SP_EMERGE_TIME: usize = 0x94;
const SP_DISTANCE: usize = 0x98;
const SP_FLAGS: usize = 0x9c;
const SP_DAMAGE_TYPE: usize = 0xa0;
const SP_TARGET_RADIUS: usize = 0xa4;
const MAX_SPELLS: usize = 108;
const NUM_SPELL_GROUPS: i32 = 8;
const NUM_SPELL_CLASSES: c_int = 8;
const SPELL_GROUP_SIZE: usize = 0x10;
const SPELL_EFFECT_SIZE: usize = 0x34;
const MAX_SPELL_EFFECTS: usize = 64;

const BA_SIZE: usize = 0x20;
const BOSS_MAX_OFFENSE_POINTS: usize = 10;
const BOSS_ATTACK_TRIP: u32 = 0x1;
const BOSS_ATTACK_PUSH: u32 = 0x2;
const BOSS_ATTACK_PROJECTILE: u32 = 0x4;
const BOSS_ATTACK_SPELL_ONLY: u32 = 0x8;
const BOSS_ATTACK_PLUS_SPELL: u32 = 0x10;

const XP_SIZE: usize = 0x18;
const NUM_XP_LEVELS: usize = 21;

const MAX_FEEDBACK_EVENTS: u32 = 16;
const MAX_FEEDBACK_ALTERNATIVES: u32 = 4;
const MAX_FEEDBACK_SOUNDS: u32 = 255;

// conversation records
const CONV_POOL: usize = 0x420;
const CONV_NAMES: usize = 0x0;
const SPK_FLAGS: usize = 0x8;
const SPK_MOVE_IN: usize = 0xa;
const SPK_MOVE_OUT: usize = 0xc;
const SPK_NAME: usize = 0x10;
const SPK_TOPICS: usize = 0x18;
const SPK_GREETING: usize = 0x28;
const TOP_NEXT: usize = 0x0;
const TOP_FLAGS: usize = 0x8;
const TOP_NAME: usize = 0x10;
const TOP_LINES: usize = 0x20;
const LINE_SIZE: c_int = 0x28;
const ACTION_SIZE: c_int = 0x20;
const ACT_FLAG: usize = 0x4; // 32-bit pointer (PTR32)
const ACT_VALUE: usize = 0xc;
const TREF_SIZE: c_int = 0x18;
const TREF_TOPIC: usize = 0x0;
const TREF_SPEAKER: usize = 0x8;
const TREF_NEXT: usize = 0x10;
const QREF_SIZE: c_int = 0x10;
const QREF_QUEST: usize = 0x0;
const QREF_NEXT: usize = 0x8;
const SREF_SIZE: c_int = 0x10;
const SREF_SPEAKER: usize = 0x0;
const SREF_NEXT: usize = 0x8;
// the parser's own pending records (dialogue_pending_*, x64)
const PT_SIZE: c_int = 0x18; // ref, name, next
const PE_SIZE: c_int = 0x20; // ref, topic, speaker, next
const PS_SIZE: c_int = 0x18; // ref, name, next
const POOL64_2000: c_int = 0x4000;
const SPECIES_INFO_SIZE: usize = 0x10;
const CTOPIC_FAREWELL: u32 = 0x04;
const CTOPIC_INITIAL: u32 = 0x08;
const CTOPIC_HIDDEN: u32 = 0x20;
const CTOPIC_SHOP: u32 = 0x40;
const CLINE_PC: c_int = 0;
const CLINE_NPC: c_int = 1;
const CLINE_JOSEPH: c_int = 2;
const CLINE_ROSALIND: c_int = 3;
const CLINE_FLECE: c_int = 4;
const CLINE_JEKHAR: c_int = 5;
const SPECIES_JOSEPH: usize = 0;
const SPECIES_JEKHAR: usize = 1;
const SPECIES_FLECE: usize = 2;
const SPECIES_ROSALIND: usize = 3;

const PATH_ANY: c_int = 9999999;
const QQ: c_char = b'"' as c_char;
const BO: c_char = b'{' as c_char;
const BC: c_char = b'}' as c_char;

#[repr(C)]
pub struct GsData {
    pub surface_type_names: *const *const c_char,
    pub surface_types: *mut i32, // [64] of (bitmap, surface)
    pub num_surface_types: *mut i32,
    pub feedback_event_names: *const *const c_char,
    pub feedback_first_sound: *mut u8,
    pub feedback_sound_count: *mut u8,
    pub feedback_chance: *mut u8,
    pub num_feedback_sounds: *mut u32,
    pub feedback_sounds: *mut i32,
}

// --retire tables_game (round 15 stage 2, 2026-12-23): gamesound.cpp's pointer table, here, where the data is.
#[cfg(all(feature = "retired_tables_game", feature = "data_first_auto"))]
unsafe impl Sync for GsData {}
#[cfg(all(feature = "retired_tables_game", feature = "data_first_auto"))]
static tables_game_gs_d: GsData = {
    extern "C" {
        #[link_name = "game_gamesound$_ZL18surface_type_names"]
        static surface_type_names: [*const c_char; 5];
        #[link_name = "game_gamesound$_ZL13surface_types"]
        static mut surface_types: [i32; 128];
        #[link_name = "game_gamesound$_ZL17num_surface_types"]
        static mut num_surface_types: i32;
        #[link_name = "game_gamesound$_ZL20feedback_event_names"]
        static feedback_event_names: *const c_char;
        #[link_name = "game_gamesound$_ZL20feedback_first_sound"]
        static mut feedback_first_sound: u8;
        #[link_name = "game_gamesound$_ZL20feedback_sound_count"]
        static mut feedback_sound_count: u8;
        #[link_name = "game_gamesound$_ZL15feedback_chance"]
        static mut feedback_chance: u8;
        #[link_name = "game_gamesound$_ZL19num_feedback_sounds"]
        static mut num_feedback_sounds: u32;
        #[link_name = "game_gamesound$_ZL15feedback_sounds"]
        static mut feedback_sounds: i32;
    }
    unsafe {
        GsData {
            surface_type_names: (&raw const surface_type_names).cast(),
            surface_types: (&raw mut surface_types).cast(),
            num_surface_types: &raw mut num_surface_types,
            feedback_event_names: &raw const feedback_event_names,
            feedback_first_sound: &raw mut feedback_first_sound,
            feedback_sound_count: &raw mut feedback_sound_count,
            feedback_chance: &raw mut feedback_chance,
            num_feedback_sounds: &raw mut num_feedback_sounds,
            feedback_sounds: &raw mut feedback_sounds,
        }
    }
};

// ---- The shims (modern/rust_tables_game.cpp) and the C library ------------------------------------------------------

extern "C" {
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_file_objects_TextFile_Open")] fn rs_tables_game_cb_tf_open(tf: Tf, name: *const c_char, path_id: c_int) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_parse_strings_Close")] fn rs_tables_game_cb_tf_close(tf: Tf);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_parse_strings_Rewind")] fn rs_tables_game_cb_tf_rewind(tf: Tf);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_parse_strings_SkipTo")] fn rs_tables_game_cb_tf_skip_to(tf: Tf, s: *const c_char, stop: *const c_char) -> bool;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_parse_strings_Expect")] fn rs_tables_game_cb_tf_expect(tf: Tf, s: *const c_char);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_parse_strings_Accept")] fn rs_tables_game_cb_tf_accept(tf: Tf, s: *const c_char) -> bool;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_parse_strings_Peek")] fn rs_tables_game_cb_tf_peek(tf: Tf, s: *const c_char) -> bool;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_parse_strings_ParseInt")] fn rs_tables_game_cb_tf_parse_int(tf: Tf) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_parse_strings_ParseFloat")] fn rs_tables_game_cb_tf_parse_float(tf: Tf) -> f32;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_parse_strings_ParseString")] fn rs_tables_game_cb_tf_parse_string(tf: Tf, buf: *mut c_char, size: c_int, open: c_char, close: c_char) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_parse_strings_ParseTypeString")] fn rs_tables_game_cb_tf_parse_type_string(tf: Tf, names: *const *const c_char, n: c_int) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_parse_strings_ReadLine")] fn rs_tables_game_cb_tf_read_line(tf: Tf, buf: *mut c_char, size: c_int) -> bool;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_file_objects_TextFile_Checksum")] fn rs_tables_game_cb_tf_checksum(tf: Tf) -> u32;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_parse_strings_GetPosition")] fn rs_tables_game_cb_tf_get_position(tf: Tf, pos: *mut c_void);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_parse_strings_SetPosition")] fn rs_tables_game_cb_tf_set_position(tf: Tf, pos: *mut c_void);
    fn rs_tables_game_cb_tf_parse_int_list(tf: Tf, list: *mut c_int, max: c_int) -> c_int;

    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_allocators_NoRlsAllocPool_Init")] fn rs_tables_game_cb_pool_init(pool: *mut c_void, buf: *mut c_void, size: c_int);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_allocators_NoRlsAllocPool_Alloc")] fn rs_tables_game_cb_pool_alloc(pool: *mut c_void, size: c_int) -> *mut u8;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_allocators_NoRlsAllocPool_Reset")] fn rs_tables_game_cb_pool_reset(pool: *mut c_void);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_files_sp_reset")] fn rs_tables_game_cb_sp_reset(sp: *mut c_void);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_files_sp_add_unique")] fn rs_tables_game_cb_sp_add_unique(sp: *mut c_void, s: *const c_char) -> *const c_char;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_files_sp_add_quoted")] fn rs_tables_game_cb_sp_add_quoted(sp: *mut c_void, tf: Tf) -> *mut c_char;

    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_mem_time_DebugError")] fn rs_tables_game_cb_debug_error(file: *const c_char, line: c_int, msg: *const c_char);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_spells_spell_find_by_name")] fn rs_tables_game_cb_spell_find_by_name(name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_vfile_File_find")] fn rs_tables_game_cb_file_find(file: *mut c_void, name: *const c_char, path_id: c_int) -> bool;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_vfile_file_strip_ext")] fn rs_tables_game_cb_file_strip_ext(out: *mut c_char, name: *const c_char);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_bitmaps_find")] fn rs_tables_game_cb_bm_find(name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_bitmaps_load")] fn rs_tables_game_cb_bm_load(name: *const c_char, path_id: c_int, unk: c_int) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_game_sound_surface_sound_table_reset")] fn rs_tables_game_cb_surface_sound_table_reset();
    #[cfg_attr(feature = "retired_tables_game", link_name = "_Z14snd_get_handlePKcfffib")] fn rs_tables_game_cb_snd_get_handle(name: *const c_char, a: f32, b: f32, c: f32, group: c_int, from_start: bool) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_localize_get_language_name")] fn rs_tables_game_cb_localize_get_language_name() -> *const c_char;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_localize_remap_charset")] fn rs_tables_game_cb_localize_remap_charset(text: *mut c_char, to_font: c_int) -> *mut c_char;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_parse_strings_is_blank")] fn rs_tables_game_cb_is_blank(s: *const c_char) -> bool;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_spells_damage_type_to_status")] fn rs_tables_game_cb_damage_type_to_status(spell: c_int) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_hero_model_index")] fn rs_tables_game_cb_hero_model_index(name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_side_screens_credits_exit")] fn rs_tables_game_cb_credits_exit();
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_allocators_set_current_mempool")] fn rs_tables_game_cb_set_current_mempool(pool: *mut c_void);
    fn rs_tables_game_cb_level_mempool() -> *mut c_void;
    fn rs_tables_game_cb_new_chars(n: usize) -> *mut c_char;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_side_screens_credits_get_line_size")] fn rs_tables_game_cb_credits_get_line_size(w: *mut c_int, h: *mut c_int, s: *mut c_char);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_gr2d_split_str")] fn rs_tables_game_cb_gr_split_str(lens: *mut c_int, offs: *mut c_int, s: *const c_char, max_w: c_int, max_lines: c_int,
                                      ignore: c_char, font: c_int) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_vfile_file_add_path")] fn rs_tables_game_cb_file_add_path(dir: *const c_char, exts: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_spells_spells_parse_sound")] fn rs_tables_game_cb_spells_parse_sound(tf: Tf, spell: *mut u8, sref: *mut u8);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_gameplay_experience_parse_level")] fn rs_tables_game_cb_experience_parse_level(tf: Tf, level: *mut u8);
    fn rs_tables_game_cb_snd_init_sounds();
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_sound_lib_sounds_parse_entry")] fn rs_tables_game_cb_sounds_parse_entry(tf: Tf, index: c_int);

    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_conversation_has_speaker")] fn rs_tables_game_cb_conv_has_speaker(conv: *mut u8, name: *const c_char) -> bool;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_conversation_has_speaker_hash")] fn rs_tables_game_cb_conv_has_speaker_hash(conv: *mut u8, hash: u32) -> bool;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_ls_core_name_hash_nocase")] fn rs_tables_game_cb_name_hash_nocase(name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_conversation_find_name")] fn rs_tables_game_cb_conv_find_name(conv: *mut u8, name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_conversation_add_name")] fn rs_tables_game_cb_conv_add_name(conv: *mut u8, name: *mut c_char) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_conversation_alloc_speaker")] fn rs_tables_game_cb_conv_alloc_speaker(conv: *mut u8, name: *const c_char) -> *mut u8;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_dialogue_parse_cflags")] fn rs_tables_game_cb_conv_parse_cflags(conv: *mut u8, tf: Tf) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_conversation_alloc_topic")] fn rs_tables_game_cb_conv_alloc_topic(conv: *mut u8, name: *const c_char, text: *const c_char, listed: bool) -> *mut u8;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_conversation_find_speaker")] fn rs_tables_game_cb_conv_find_speaker(conv: *mut u8, name: *const c_char) -> *mut u8;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_conversation_add_speaker")] fn rs_tables_game_cb_conv_add_speaker(conv: *mut u8, spk: *mut u8);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_dialogue_find_topic")] fn rs_tables_game_cb_speaker_find_topic(spk: *mut u8, name: *const c_char) -> *mut u8;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_dialogue_add_topic")] fn rs_tables_game_cb_speaker_add_topic(spk: *mut u8, topic: *mut u8);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_dialogue_add_line")] fn rs_tables_game_cb_topic_add_line(topic: *mut u8, line: *mut u8);
    /// kind: the +Add topic: .. +Set hail topic: kind (0..10) whose push member the C++ calls.
    fn rs_tables_game_cb_topic_push(topic: *mut u8, kind: c_int, r: *mut u8);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_dialogue_line_rec_init")] fn rs_tables_game_cb_line_init(line: *mut u8, text: *const c_char, kind: c_int, who: *const c_char);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_dialogue_append_action")] fn rs_tables_game_cb_line_append_action(line: *mut u8, a: *mut u8);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_dialogue_action_init")] fn rs_tables_game_cb_action_init(a: *mut u8, name: *const c_char, kind: c_int, value: c_int, species: c_int);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_item_type_find")] fn rs_tables_game_cb_item_type_find(name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_ls_core_level_script_find")] fn rs_tables_game_cb_level_script_find(name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_parse_strings_trim_whitespace")] fn rs_tables_game_cb_trim_whitespace(dest: *mut c_char, src: *const c_char, max: c_int);
    #[cfg_attr(feature = "retired_tables_game", link_name = "rs_ls_core_quest_find_by_name")] fn rs_tables_game_cb_quest_find_by_name(name: *const c_char) -> c_int;
    fn rs_tables_game_cb_savegame_used() -> c_int;

    // the C library (the same CRT functions the C++ calls)
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strcat(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strncpy(d: *mut c_char, s: *const c_char, n: usize) -> *mut c_char;
    fn strchr(s: *const c_char, c: c_int) -> *mut c_char;
    fn memset(d: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn memmove(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void;
    fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
    fn tolower(c: c_int) -> c_int;
    fn cos(x: f64) -> f64;

    // the C++'s data
    #[cfg(not(all(feature = "retired_tables_game", feature = "data_first_auto")))]
    static tables_game_gs_d: GsData;
    static mut item_types: [u8; IT_SIZE * 0x209];
    static mut num_item_types: i32;
    static mut items_alloc_pool: u8; // NoRlsAllocPool (address only)
    static mut items_table_checksum: u32;
    static mut materials: [u8; MAT_SIZE * MAX_MATERIALS];
    static mut item_slot_names: [*const c_char; 10];
    static mut item_flag_names: [*const c_char; 8];
    static mut skill_names: [*const c_char; 36];
    static mut damage_type_names: [*const c_char; 7];
    static mut item_stat_names: [*const c_char; 2];
    static mut material_names: [*const c_char; MAX_MATERIALS];
    static mut weapon_flag_names: [*const c_char; 4];
    static mut num_weapon_flag_names: c_int;
    static mut anim_class_names: [*const c_char; 9];
    static mut variation_names: [*const c_char; 194];
    static mut spell_class_parse_names: [*const c_char; 8];
    static mut spells: [u8; SP_SIZE * MAX_SPELLS];
    static mut spell_groups: [u8; SPELL_GROUP_SIZE * 8];
    static mut spell_effects: [u8; SPELL_EFFECT_SIZE * MAX_SPELL_EFFECTS];
    static mut spell_string_pool: u8; // StringPool (address only)
    static mut spell_sound_path: c_int;
    static mut path_tables: c_int;
    static mut xp_level_table: [u8; XP_SIZE * NUM_XP_LEVELS];
    static mut num_music_tracks: c_int;
    static mut music_tracks: [*const c_char; 2 * 64];
    static mut feedback_string_pool: u8; // StringPool (address only)
    static mut surface_default: c_int;
    static mut credits_lines: *mut c_char;
    static mut credits_line_count: c_int;
    static tables_game_credits_text_width: *const c_int; // new_credits.cpp's credits_text_width[3]
    static tables_game_dlg_names: [*const c_char; 5]; // the dialogue unit's literals "AdjustXP" .. "Lose Item"
    static mut resolution_index: c_int;
    static species_table: [u8; SPECIES_INFO_SIZE * 4]; // only the first four (the heroes) are read here
}
use crate::glue::cfmt::{atoi, printf, sprintf};

#[inline(always)]
unsafe fn wr<T>(base: *mut u8, off: usize, v: T) {
    (base.wrapping_add(off) as *mut T).write_unaligned(v);
}
#[inline(always)]
unsafe fn rd<T: Copy>(base: *const u8, off: usize) -> T {
    (base.wrapping_add(off) as *const T).read_unaligned()
}
#[inline(always)]
unsafe fn accept(tf: Tf, s: &core::ffi::CStr) -> bool {
    rs_tables_game_cb_tf_accept(tf, s.as_ptr())
}
#[inline(always)]
unsafe fn expect(tf: Tf, s: &core::ffi::CStr) {
    rs_tables_game_cb_tf_expect(tf, s.as_ptr())
}
#[inline(always)]
unsafe fn peek(tf: Tf, s: &core::ffi::CStr) -> bool {
    rs_tables_game_cb_tf_peek(tf, s.as_ptr())
}
#[inline(always)]
unsafe fn parse_int(tf: Tf) -> c_int {
    rs_tables_game_cb_tf_parse_int(tf)
}
#[inline(always)]
unsafe fn parse_float(tf: Tf) -> f32 {
    rs_tables_game_cb_tf_parse_float(tf)
}
#[inline(always)]
unsafe fn parse_string(tf: Tf, buf: *mut c_char, size: c_int, open: c_char, close: c_char) -> c_int {
    rs_tables_game_cb_tf_parse_string(tf, buf, size, open, close)
}
#[inline(always)]
unsafe fn parse_type(tf: Tf, names: *const *const c_char, n: c_int) -> c_int {
    rs_tables_game_cb_tf_parse_type_string(tf, names, n)
}
/// The C++'s inline strlen + 1 / Alloc / strcpy into a pool.
#[inline(always)]
unsafe fn pool_strdup(pool: *mut c_void, s: *const c_char) -> *mut c_char {
    let d = rs_tables_game_cb_pool_alloc(pool, (strlen(s) + 1) as c_int) as *mut c_char;
    strcpy(d, s);
    d
}
#[inline(always)]
fn shl1(n: c_int) -> c_int {
    // `1 << n` as the 64-bit build compiles it (shl masks the count to 5 bits)
    1i32.wrapping_shl(n as u32)
}

// ---- 0x4a1790 boss_ai_parse_table -------------------------------------------------------------------------------------

/// A *_boss.tbl into table[stage - 1][0..]: neither the stage count nor the record count bounds a write.
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_boss_ai_parse_table(tf: Tf, filename: *const c_char, _num_stages: c_int,
                                                            table: *mut u8, _num_offense_points: c_int) {
    count(C_BOSS_AI);
    let mut debug_text = [0 as c_char; 0x40];
    let mut point_name = [0 as c_char; 0x20];
    if rs_tables_game_cb_tf_open(tf, filename, PATH_ANY) != 0 {
        let mut msg = [0 as c_char; 0x100];
        sprintf!(msg.as_mut_ptr(), c"Couldn't open %s for parsing".as_ptr(), filename);
        loop {
            rs_tables_game_cb_debug_error(c"D:\\projects\\Summoner\\pccode\\Engine\\ai\\boss_ai.cpp".as_ptr(), 0x41f, msg.as_ptr());
        }
    }
    expect(tf, c"#Boss Info");
    expect(tf, c"$Num Stages:");
    parse_int(tf);
    while !accept(tf, c"#End") {
        expect(tf, c"$Stage:");
        let stage = parse_int(tf);
        if accept(tf, c"$Offense point:") {
            let mut next = table.wrapping_offset((stage as isize - 1) * (BOSS_MAX_OFFENSE_POINTS * BA_SIZE) as isize);
            loop {
                let a = next;
                next = next.wrapping_add(BA_SIZE);
                parse_string(tf, point_name.as_mut_ptr(), 0x20, QQ, QQ);
                wr::<i32>(a, 0x0, atoi(point_name.as_ptr().wrapping_add(8)).wrapping_sub(1));
                wr::<i32>(a, 0x10, 1);
                expect(tf, c"$Range:");
                wr::<f32>(a, 0x4, parse_float(tf));
                wr::<f32>(a, 0x8, parse_float(tf));
                expect(tf, c"$Max angle:");
                let deg = parse_float(tf);
                wr::<f32>(a, 0xc, cos(w(deg) * w(0.017453292f32)) as f32);
                expect(tf, c"$Variation:");
                wr::<i32>(a, 0x18, parse_type(tf, addr_of!(variation_names) as *const *const c_char, 0xc2));
                if accept(tf, c"+Debug:") {
                    parse_string(tf, debug_text.as_mut_ptr(), 0x40, QQ, QQ);
                }
                wr::<u32>(a, 0x1c, 0);
                if accept(tf, c"+Trip:") {
                    wr::<u32>(a, 0x1c, rd::<u32>(a, 0x1c) | BOSS_ATTACK_TRIP);
                }
                if accept(tf, c"+Push:") {
                    wr::<u32>(a, 0x1c, rd::<u32>(a, 0x1c) | BOSS_ATTACK_PUSH);
                }
                wr::<i32>(a, 0x14, -1);
                if accept(tf, c"+Spell:") {
                    let mut spell_name = [0 as c_char; 0x80];
                    parse_string(tf, spell_name.as_mut_ptr(), 0x80, QQ, QQ);
                    wr::<i32>(a, 0x14, rs_tables_game_cb_spell_find_by_name(spell_name.as_ptr()));
                    if accept(tf, c"+Projectile:") {
                        wr::<u32>(a, 0x1c, rd::<u32>(a, 0x1c) | BOSS_ATTACK_PROJECTILE);
                    }
                    if accept(tf, c"+Spell Only:") {
                        wr::<u32>(a, 0x1c, rd::<u32>(a, 0x1c) | BOSS_ATTACK_SPELL_ONLY);
                    }
                    if accept(tf, c"+Plus Spell:") {
                        wr::<u32>(a, 0x1c, rd::<u32>(a, 0x1c) | BOSS_ATTACK_PLUS_SPELL);
                    }
                }
                if peek(tf, c"$Stage:") || peek(tf, c"#End") || !accept(tf, c"$Offense point:") {
                    break;
                }
            }
        }
    }
    rs_tables_game_cb_tf_close(tf);
}

// ---- 0x468e30 surfaces_parse_table ------------------------------------------------------------------------------------

/// "<level>_surfaces.tbl": a default surface type, then (bitmap name, surface type) pairs. An unknown bitmap re-parses
/// the type token with ParseString and size 0x100 into the 64-byte name buffer (the original's defect, kept).
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_surfaces_parse_table(file: *mut c_void, tf: Tf, level_name: *const c_char) {
    count(C_SURFACES);
    let d = &tables_game_gs_d;
    // filename then name: the C++'s frame order; name is 64 bytes, the re-parse writes up to 256 into it, so both
    // buffers sit in one array here and the overrun lands in what follows name (as in a frame: Inferred, the frame
    // layout is clang's and not observable).
    let mut filename = [0 as c_char; 64];
    let mut name = [0 as c_char; 256];
    *d.num_surface_types = 0;
    surface_default = 2;
    rs_tables_game_cb_file_strip_ext(filename.as_mut_ptr(), level_name);
    strcat(filename.as_mut_ptr(), c"_surfaces.tbl".as_ptr());
    if !rs_tables_game_cb_file_find(file, filename.as_ptr(), PATH_ANY) {
        return;
    }
    rs_tables_game_cb_tf_open(tf, filename.as_ptr(), PATH_ANY);
    expect(tf, c"$Default:");
    surface_default = parse_type(tf, d.surface_type_names, 5);
    while !accept(tf, c"#End") {
        parse_string(tf, name.as_mut_ptr(), 64, QQ, QQ);
        let bm = rs_tables_game_cb_bm_find(name.as_ptr());
        if bm == -1 {
            parse_string(tf, name.as_mut_ptr(), 256, QQ, QQ);
        } else {
            let n = *d.num_surface_types;
            let st = d.surface_types.wrapping_offset(2 * n as isize);
            *st = bm;
            *st.wrapping_add(1) = parse_type(tf, d.surface_type_names, 5);
            *d.num_surface_types = n + 1;
        }
    }
    rs_tables_game_cb_tf_close(tf);
}

// ---- 0x4691e0 music_feedback_parse_tables -------------------------------------------------------------------------

const GAMESOUND_CPP: *const c_char = c"D:\\projects\\Summoner\\pccode\\Engine\\gamesound\\gamesound.cpp".as_ptr();

/// music.tbl into music_tracks, then feedback.tbl: per hero the 16 events' chance and up to 4 sound files. feedback.tbl
/// is not closed here (the caller's TextFile destructor closes it, as in the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_music_feedback_parse_tables(tf: Tf) {
    count(C_MUSIC_FEEDBACK);
    let d = &tables_game_gs_d;
    let mut buf = [0 as c_char; 256];
    let mut filename = [0 as c_char; 256];
    let mut names = [[0 as c_char; 256]; MAX_FEEDBACK_ALTERNATIVES as usize];
    let pool = addr_of_mut!(feedback_string_pool) as *mut c_void;

    num_music_tracks = 0;
    rs_tables_game_cb_sp_reset(pool);
    rs_tables_game_cb_tf_open(tf, c"music.tbl".as_ptr(), path_tables);
    let tracks = addr_of_mut!(music_tracks) as *mut *const c_char;
    while !accept(tf, c"#End") {
        expect(tf, c"$Name:");
        parse_string(tf, buf.as_mut_ptr(), 256, QQ, QQ);
        *tracks.wrapping_offset(2 * num_music_tracks as isize) = rs_tables_game_cb_sp_add_unique(pool, buf.as_ptr());
        expect(tf, c"$Filename:");
        parse_string(tf, buf.as_mut_ptr(), 256, QQ, QQ);
        *tracks.wrapping_offset(2 * num_music_tracks as isize + 1) = rs_tables_game_cb_sp_add_unique(pool, buf.as_ptr());
        num_music_tracks += 1;
    }
    rs_tables_game_cb_tf_close(tf);

    rs_tables_game_cb_surface_sound_table_reset();
    memset(d.feedback_sound_count as *mut c_void, 0, 4 * MAX_FEEDBACK_EVENTS as usize);

    rs_tables_game_cb_tf_open(tf, c"feedback.tbl".as_ptr(), path_tables);
    while !accept(tf, c"#End") {
        expect(tf, c"$Name:");
        parse_string(tf, buf.as_mut_ptr(), 256, QQ, QQ);
        let party: usize = if _stricmp(buf.as_ptr(), c"Rosalind".as_ptr()) == 0 {
            3
        } else if _stricmp(buf.as_ptr(), c"Flece".as_ptr()) == 0 {
            2
        } else if _stricmp(buf.as_ptr(), c"Joseph".as_ptr()) == 0 {
            0
        } else if _stricmp(buf.as_ptr(), c"Jekhar".as_ptr()) == 0 {
            1
        } else {
            loop {
                rs_tables_game_cb_debug_error(GAMESOUND_CPP, 661, c"Bad feedback party name.\n".as_ptr());
            }
        };
        let mut event: u32 = 0;
        while event < MAX_FEEDBACK_EVENTS {
            let mut cnt: u32 = 0;
            let name = *d.feedback_event_names.wrapping_add(event as usize);
            let slot = party * MAX_FEEDBACK_EVENTS as usize + event as usize;
            rs_tables_game_cb_tf_expect(tf, name);
            *d.feedback_chance.wrapping_add(slot) = parse_int(tf) as u8;
            while peek(tf, c"\"") {
                if cnt >= MAX_FEEDBACK_ALTERNATIVES {
                    loop {
                        rs_tables_game_cb_debug_error(GAMESOUND_CPP, 680, c"Too many feedback sounds for this action!\n".as_ptr());
                    }
                }
                parse_string(tf, names[cnt as usize].as_mut_ptr(), 256, QQ, QQ);
                cnt += 1;
            }
            *d.feedback_sound_count.wrapping_add(slot) = cnt as u8;
            *d.feedback_first_sound.wrapping_add(slot) = *d.num_feedback_sounds as u8;
            let mut i: u32 = 0;
            while i < cnt {
                if *d.num_feedback_sounds >= MAX_FEEDBACK_SOUNDS {
                    loop {
                        rs_tables_game_cb_debug_error(GAMESOUND_CPP, 695, c"Too many feedback sounds!  c'mon guys ..\n".as_ptr());
                    }
                }
                sprintf!(filename.as_mut_ptr(), c"feedback\\%s".as_ptr(), names[i as usize].as_ptr());
                let h = rs_tables_game_cb_snd_get_handle(filename.as_ptr(), 5.0, 1.0, 1.0, 0, false);
                *d.feedback_sounds.wrapping_add(*d.num_feedback_sounds as usize) = h;
                *d.num_feedback_sounds += 1;
                i += 1;
            }
            event += 1;
        }
    }
}

// ---- 0x449f60 materials_parse_table ----------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_materials_parse_table(tf: Tf) {
    count(C_MATERIALS);
    rs_tables_game_cb_tf_open(tf, c"materials.tbl".as_ptr(), 0x98967f);
    items_table_checksum = items_table_checksum.wrapping_add(rs_tables_game_cb_tf_checksum(tf));
    expect(tf, c"#Materials");
    let m0 = addr_of_mut!(materials) as *mut u8;
    for i in 0..MAX_MATERIALS {
        let m = m0.wrapping_add(i * MAT_SIZE);
        expect(tf, c"$Material:");
        wr::<i32>(m, 0x0, i as i32);
        expect(tf, c"+Damage Modifier:");
        wr::<f32>(m, 0x4, parse_float(tf));
        expect(tf, c"+Weight Multiplier:");
        wr::<f32>(m, 0x8, parse_float(tf));
        expect(tf, c"+Speed Multiplier:");
        wr::<f32>(m, 0xc, parse_float(tf));
        expect(tf, c"+Protection Multiplier:");
        wr::<f32>(m, 0x10, parse_float(tf));
    }
    expect(tf, c"#End");
    rs_tables_game_cb_tf_close(tf);
}

// ---- 0x44a090 items_parse_table ---------------------------------------------------------------------------------------

/// The "#<language>" section's items into item_types (past MAX_ITEM_TYPES into a stack record), strings and the mod,
/// effect and charge records into items_alloc_pool.
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_items_parse_table(tf: Tf) {
    count(C_ITEMS);
    let pool = addr_of_mut!(items_alloc_pool) as *mut c_void;
    let mut lang = [0 as c_char; 0x40];
    let mut buf = [0 as c_char; 0x200];
    let mut list = [0 as c_int; 8];
    let mut model = [0 as c_char; 0x40];
    // The stack record: zeroed (the settled value of its never-written kind; the C++ under RUST_TABLES_GAME /
    // SETTLE_UNINIT zeroes it too).
    #[repr(C, align(8))]
    struct Dummy([u8; IT_SIZE]);
    let mut dummy = Dummy([0; IT_SIZE]);
    let bp = buf.as_mut_ptr();

    rs_tables_game_cb_tf_open(tf, c"items.tbl".as_ptr(), 0x98967f);
    items_table_checksum = items_table_checksum.wrapping_add(rs_tables_game_cb_tf_checksum(tf));
    strcpy(lang.as_mut_ptr(), c"#".as_ptr());
    strcat(lang.as_mut_ptr(), rs_tables_game_cb_localize_get_language_name());
    if lang[0] != 0 {
        let mut p = lang.as_mut_ptr();
        while *p != 0 {
            *p = tolower(*p as c_int) as c_char;
            p = p.add(1);
        }
    }
    rs_tables_game_cb_tf_rewind(tf);
    rs_tables_game_cb_tf_skip_to(tf, lang.as_ptr(), null());
    rs_tables_game_cb_tf_expect(tf, lang.as_ptr());
    expect(tf, c"#Items");
    let types = addr_of_mut!(item_types) as *mut u8;
    while !accept(tf, c"#End") {
        let t: *mut u8 = if num_item_types >= MAX_ITEM_TYPES {
            dummy.0.as_mut_ptr()
        } else {
            let t = types.wrapping_add(num_item_types as usize * IT_SIZE);
            num_item_types += 1;
            t
        };
        wr::<u16>(t, IT_FLAGS, 0);
        expect(tf, c"$Name:");
        parse_string(tf, bp, 0x200, QQ, QQ);
        wr::<*mut c_char>(t, IT_NAME, pool_strdup(pool, bp));
        memset(t.wrapping_add(IT_RENDER_MASK) as *mut c_void, 0, NUM_HERO_MODELS);

        expect(tf, c"$Type:");
        parse_string(tf, bp, 0x200, QQ, QQ);
        if _stricmp(bp, c"Misc".as_ptr()) == 0 {
            wr::<i32>(t, IT_KIND, 2);
        } else if _stricmp(bp, c"Armor".as_ptr()) == 0 {
            wr::<i32>(t, IT_KIND, 1);
        } else if _stricmp(bp, c"Weapon".as_ptr()) == 0 {
            wr::<i32>(t, IT_KIND, 0);
        }

        if accept(tf, c"+Slot:") {
            wr::<i32>(t, IT_SLOT, parse_type(tf, addr_of!(item_slot_names) as *const *const c_char, 10));
        } else if rd::<i32>(t, IT_KIND) == 0 {
            wr::<i32>(t, IT_SLOT, 4);
        } else {
            wr::<i32>(t, IT_SLOT, -1);
        }

        if accept(tf, c"+Flags:") {
            loop {
                let bit = shl1(parse_type(tf, addr_of!(item_flag_names) as *const *const c_char, 8));
                wr::<u16>(t, IT_FLAGS, rd::<u16>(t, IT_FLAGS) | bit as u16);
                if peek(tf, c"$Value:") {
                    break;
                }
            }
        }
        if rd::<u16>(t, IT_FLAGS) & ITF_NOT_IDENTIFIED != 0 {
            wr::<u16>(t, IT_FLAGS, rd::<u16>(t, IT_FLAGS) | ITF_UNIDENTIFIED_TBL);
        }

        expect(tf, c"$Value:");
        wr::<i32>(t, IT_VALUE, parse_int(tf));
        expect(tf, c"$Icon:");
        parse_string(tf, bp, 0x200, QQ, QQ);
        expect(tf, c"$Model:");
        parse_string(tf, bp, 0x200, QQ, QQ);
        wr::<*mut c_char>(t, IT_MODEL, pool_strdup(pool, bp));
        wr::<*mut c_void>(t, IT_MESH, null_mut());
        wr::<*mut c_char>(t, IT_ANIMATION, null_mut());
        if accept(tf, c"+Animation:") {
            parse_string(tf, bp, 0x200, QQ, QQ);
            let kind = rd::<i32>(t, IT_KIND);
            if kind == 0 || (kind == 1 && rd::<i32>(t, IT_SLOT) == 5) {
                wr::<*mut c_char>(t, IT_ANIMATION, pool_strdup(pool, bp));
            }
        }
        if accept(tf, c"+Bitmap:") {
            parse_string(tf, bp, 0x200, QQ, QQ);
            wr::<i16>(t, IT_BITMAP, rs_tables_game_cb_bm_load(bp, -1, -1) as i16);
        }

        // the three mod lists: the count is not bounded, the rest of the four (two) slots is cleared from the count on
        let mut n: usize = 0;
        if accept(tf, c"+Skill Mod:") {
            loop {
                parse_string(tf, bp, 0x200, QQ, QQ);
                let mut i: c_int = 0;
                while i < 36 {
                    if _stricmp(*(addr_of!(skill_names) as *const *const c_char).add(i as usize), bp) == 0 {
                        break;
                    }
                    i += 1;
                }
                let value = parse_int(tf);
                let f = (value as f64 * w(0.01f32)) as f32;
                let m = rs_tables_game_cb_pool_alloc(pool, ITEM_MOD_SIZE);
                wr::<*mut u8>(t, IT_SKILL_MODS + 8 * n, m);
                wr::<i32>(m, 0, i);
                wr::<f32>(m, 4, f);
                n += 1;
                if !accept(tf, c"+Skill Mod:") {
                    break;
                }
            }
        }
        while n < 4 {
            wr::<*mut u8>(t, IT_SKILL_MODS + 8 * n, null_mut());
            n += 1;
        }

        n = 0;
        if accept(tf, c"+Resist Mod:") {
            loop {
                let ty = parse_type(tf, addr_of!(damage_type_names) as *const *const c_char, 7);
                let value = parse_int(tf);
                let f = (value as f64 * w(0.01f32)) as f32;
                let m = rs_tables_game_cb_pool_alloc(pool, ITEM_MOD_SIZE);
                wr::<*mut u8>(t, IT_RESIST_MODS + 8 * n, m);
                wr::<i32>(m, 0, ty);
                wr::<f32>(m, 4, f);
                n += 1;
                if !accept(tf, c"+Resist Mod:") {
                    break;
                }
            }
        }
        while n < 4 {
            wr::<*mut u8>(t, IT_RESIST_MODS + 8 * n, null_mut());
            n += 1;
        }

        n = 0;
        if accept(tf, c"+Stat Mod:") {
            loop {
                let stat = parse_type(tf, addr_of!(item_stat_names) as *const *const c_char, 2);
                let value = parse_int(tf);
                let m = rs_tables_game_cb_pool_alloc(pool, ITEM_MOD_SIZE);
                wr::<*mut u8>(t, IT_STAT_MODS + 8 * n, m);
                wr::<i32>(m, 0, stat);
                wr::<i32>(m, 4, value);
                n += 1;
                if !accept(tf, c"+Stat Mod:") {
                    break;
                }
            }
        }
        while n < 2 {
            wr::<*mut u8>(t, IT_STAT_MODS + 8 * n, null_mut());
            n += 1;
        }

        for i in 0..9 {
            wr::<i8>(t, IT_STATUS_EFFECTS + i, -1);
        }
        wr::<u16>(t, IT_FLAGS, rd::<u16>(t, IT_FLAGS) & !ITF_STEALTH);
        wr::<f32>(t, IT_AP_REGEN, 1.0);
        loop {
            if accept(tf, c"+AP Regen:") {
                wr::<f32>(t, IT_AP_REGEN, (parse_int(tf) as f64 * w(0.01f32)) as f32);
            } else if accept(tf, c"+Stealth") {
                wr::<u16>(t, IT_FLAGS, rd::<u16>(t, IT_FLAGS) | ITF_STEALTH);
            } else if accept(tf, c"+Effect:") {
                parse_string(tf, bp, 0x200, QQ, QQ);
                let spell = rs_tables_game_cb_spell_find_by_name(bp);
                let mut value: c_int = 0;
                rs_tables_game_cb_tf_read_line(tf, bp, 0x200);
                if !rs_tables_game_cb_is_blank(bp) {
                    value = atoi(bp);
                }
                let idx = rs_tables_game_cb_damage_type_to_status(spell);
                wr::<i8>(t.wrapping_offset(idx as isize), IT_STATUS_EFFECTS, value as i8);
            } else {
                break;
            }
        }

        {
            let mut self_only = false;
            let mut charge = true;
            if accept(tf, c"+Charge Effect:") {
                self_only = false;
            } else if accept(tf, c"+Self Only Charge Effect:") {
                self_only = true;
            } else {
                charge = false;
            }
            if charge {
                parse_string(tf, bp, 0x200, QQ, QQ);
                let spell = rs_tables_game_cb_spell_find_by_name(bp);
                let max_charges = parse_int(tf);
                let b = parse_int(tf);
                let mut c: c_int = -1;
                rs_tables_game_cb_tf_read_line(tf, bp, 0x200);
                if !rs_tables_game_cb_is_blank(bp) {
                    c = atoi(bp);
                }
                let mut disposable: f32 = 0.0;
                if accept(tf, c"+Disposable") {
                    if accept(tf, c":") {
                        disposable = (parse_int(tf) as f64 * w(0.01f32)) as f32;
                    } else {
                        disposable = 1.0;
                    }
                }
                let ce = rs_tables_game_cb_pool_alloc(pool, CHARGE_EFFECT_SIZE);
                wr::<*mut u8>(t, IT_CHARGE_EFFECT, ce);
                wr::<i32>(ce, 0x0, spell);
                wr::<i32>(ce, 0x4, max_charges);
                wr::<i32>(ce, 0x8, b);
                wr::<i32>(ce, 0xc, c);
                wr::<u8>(ce, 0x10, self_only as u8);
                wr::<f32>(ce, 0x14, disposable);
            } else {
                wr::<*mut u8>(t, IT_CHARGE_EFFECT, null_mut());
            }
        }

        if accept(tf, c"+Restricted:") {
            wr::<u8>(t, IT_RESTRICTED, 0);
            loop {
                if accept(tf, c"Joseph") {
                    wr::<u8>(t, IT_RESTRICTED, rd::<u8>(t, IT_RESTRICTED) | 1);
                } else if accept(tf, c"Flece") {
                    wr::<u8>(t, IT_RESTRICTED, rd::<u8>(t, IT_RESTRICTED) | 4);
                } else if accept(tf, c"Rosalind") {
                    wr::<u8>(t, IT_RESTRICTED, rd::<u8>(t, IT_RESTRICTED) | 2);
                } else if accept(tf, c"Jekhar") {
                    wr::<u8>(t, IT_RESTRICTED, rd::<u8>(t, IT_RESTRICTED) | 8);
                } else {
                    break;
                }
            }
        } else {
            wr::<u8>(t, IT_RESTRICTED, 0xf);
        }

        match rd::<i32>(t, IT_KIND) {
            1 => {
                for i in 0..32 {
                    wr::<u32>(t, IT_ARMOUR_TEXTURES + 4 * i, 0);
                }
                loop {
                    let hero: usize;
                    let mut ok: bool;
                    let restricted = rd::<u8>(t, IT_RESTRICTED);
                    if accept(tf, c"+Joseph") {
                        hero = 0;
                        ok = restricted & 1 != 0;
                    } else if accept(tf, c"+Flece") {
                        hero = 2;
                        ok = (restricted >> 2) & 1 != 0;
                    } else if accept(tf, c"+Jekhar") {
                        hero = 1;
                        ok = (restricted >> 3) & 1 != 0;
                    } else if accept(tf, c"+Rosalind") {
                        hero = 3;
                        ok = (restricted >> 1) & 1 != 0;
                    } else {
                        break;
                    }
                    let heavy: usize = if accept(tf, c"Heavy") || rd::<i32>(t, IT_SLOT) == 8 { 1 } else { 0 };
                    let slot = rd::<i32>(t, IT_SLOT);
                    match slot {
                        6 | 7 | 8 => ok = ok && (heavy == 0 || hero != 3),
                        2 | 3 => ok = ok && heavy == 0,
                        _ => ok = false,
                    }
                    let part: i32;
                    if accept(tf, c"Head") {
                        part = 0;
                        let s = rd::<i32>(t, IT_SLOT);
                        ok = ok && (s == 6 || s == 8);
                    } else if accept(tf, c"One Hand") {
                        part = 5;
                        ok = ok && rd::<i32>(t, IT_SLOT) == 2;
                    } else if accept(tf, c"Cape") {
                        part = 2;
                        let s = rd::<i32>(t, IT_SLOT);
                        ok = ok && (s == 6 || s == 8);
                    } else if accept(tf, c"Leg") {
                        part = 3;
                        ok = ok && rd::<i32>(t, IT_SLOT) == 8;
                    } else {
                        part = -1;
                    }
                    expect(tf, c"Texture:");
                    parse_string(tf, bp, 0x200, QQ, QQ);
                    if !ok {
                        continue;
                    }
                    let col: Option<usize> = match part {
                        -1 => Some(0),
                        0 => Some(2),
                        2 | 5 => Some(1),
                        3 => Some(3),
                        _ => None,
                    };
                    if let Some(col) = col {
                        let off = IT_ARMOUR_TEXTURES + 4 * ((heavy * 4 + hero) * 4 + col);
                        let s = rs_tables_game_cb_pool_alloc(pool, (strlen(bp) + 1) as c_int) as *mut c_char;
                        wr::<u32>(t, off, s as usize as u32);
                        strcpy(s, bp);
                        let sl = rd::<i32>(t, IT_SLOT);
                        if sl == 2 || sl == 3 {
                            wr::<u32>(t, IT_ARMOUR_TEXTURES + 4 * ((4 + hero) * 4), rd::<u32>(t, IT_ARMOUR_TEXTURES + 4 * (hero * 4)));
                            wr::<u32>(t, IT_ARMOUR_TEXTURES + 4 * ((4 + hero) * 4 + 1),
                                      rd::<u32>(t, IT_ARMOUR_TEXTURES + 4 * (hero * 4 + 1)));
                        }
                    }
                }
                expect(tf, c"$Speed:");
                wr::<f32>(t, IT_ARMOUR_SPEED, parse_float(tf));
                expect(tf, c"$Weight:");
                wr::<f32>(t, IT_ARMOUR_WEIGHT, (w(parse_float(tf)) * w(0.01f32)) as f32);
                expect(tf, c"$Protection:");
                wr::<f32>(t, IT_PROTECTION, (w(parse_float(tf)) * w(0.01f32)) as f32);
                expect(tf, c"$Default Material:");
                wr::<i32>(t, IT_MATERIAL, parse_type(tf, addr_of!(material_names) as *const *const c_char, MAX_MATERIALS as c_int));
                let te = parse_triggered_effect(tf, pool, bp);
                wr::<*mut u8>(t, IT_ARMOUR_TRIGGERED, te);
            }
            0 => {
                wr::<i32>(t, IT_DROP_TAG1, -1);
                wr::<i32>(t, IT_DROP_TAG2, -1);
                if accept(tf, c"+Render distance:") {
                    wr::<f32>(t, IT_RENDER_DISTANCE, parse_float(tf));
                } else {
                    wr::<f32>(t, IT_RENDER_DISTANCE, 1.0);
                }
                wr::<u16>(t, IT_WEAPON_FLAGS, 0);
                if accept(tf, c"+Flags:") {
                    loop {
                        let bit = shl1(parse_type(tf, addr_of!(weapon_flag_names) as *const *const c_char, num_weapon_flag_names));
                        wr::<u16>(t, IT_WEAPON_FLAGS, rd::<u16>(t, IT_WEAPON_FLAGS) | bit as u16);
                        if peek(tf, c"$Skill:") || rd::<u16>(t, IT_WEAPON_FLAGS) & 4 != 0 {
                            break;
                        }
                    }
                }
                if rd::<u16>(t, IT_WEAPON_FLAGS) & 4 != 0 {
                    continue; // to the loop test: no description, no render masks
                }
                expect(tf, c"$Skill:");
                parse_string(tf, bp, 0x200, QQ, QQ);
                let mut i: c_int = 0;
                while i < 36 {
                    if _stricmp(*(addr_of!(skill_names) as *const *const c_char).add(i as usize), bp) == 0 {
                        break;
                    }
                    i += 1;
                }
                wr::<i32>(t, IT_WEAPON_SKILL, i);
                expect(tf, c"$Class:");
                wr::<i32>(t, IT_WEAPON_CLASS, parse_type(tf, addr_of!(anim_class_names) as *const *const c_char, 9));
                expect(tf, c"$Damage:");
                wr::<u16>(t, IT_DAMAGE, parse_int(tf) as u16);
                expect(tf, c"$Damage Type:");
                wr::<i32>(t, IT_DAMAGE_TYPE, parse_type(tf, addr_of!(damage_type_names) as *const *const c_char, 7));
                if accept(tf, c"+Elemental Damage:") {
                    wr::<i32>(t, IT_ELEMENTAL_DAMAGE, parse_type(tf, addr_of!(damage_type_names) as *const *const c_char, 7));
                } else {
                    wr::<i32>(t, IT_ELEMENTAL_DAMAGE, -1);
                }
                expect(tf, c"$Speed:");
                wr::<f32>(t, IT_SPEED, parse_float(tf));
                if accept(tf, c"$Size:") {
                    parse_string(tf, bp, 0x200, QQ, QQ);
                }
                expect(tf, c"$Attack Radius:");
                wr::<f32>(t, IT_ATTACK_RADIUS, parse_float(tf));
                expect(tf, c"$Weight:");
                wr::<f32>(t, IT_WEIGHT, (w(parse_float(tf)) * w(0.01f32)) as f32);
                expect(tf, c"$Default Material:");
                wr::<i32>(t, IT_MATERIAL, parse_type(tf, addr_of!(material_names) as *const *const c_char, MAX_MATERIALS as c_int));
                let te = parse_triggered_effect(tf, pool, bp);
                wr::<*mut u8>(t, IT_WEAPON_TRIGGERED, te);
            }
            _ => {}
        }

        wr::<*mut c_char>(t, IT_DESCRIPTION, null_mut());
        if accept(tf, c"+Description:") {
            parse_string(tf, bp, 0x200, QQ, QQ);
            rs_tables_game_cb_localize_remap_charset(bp, 1);
            let s = rs_tables_game_cb_pool_alloc(pool, (strlen(bp) + 1) as c_int) as *mut c_char;
            wr::<*mut c_char>(t, IT_DESCRIPTION, s);
            strcpy(s, bp);
        }
        while accept(tf, c"+RenderMask:") {
            parse_string(tf, model.as_mut_ptr(), 0x40, QQ, QQ);
            let model_index = rs_tables_game_cb_hero_model_index(model.as_ptr());
            let cnt = rs_tables_game_cb_tf_parse_int_list(tf, list.as_mut_ptr(), 8);
            if model_index >= 0 {
                let mp = t.wrapping_add(IT_RENDER_MASK).wrapping_offset(model_index as isize);
                *mp = 0;
                let mut i: c_int = 0;
                while i < cnt {
                    *mp |= shl1(*list.as_ptr().wrapping_offset(i as isize) - 1) as u8;
                    i += 1;
                }
            }
        }
    }
    rs_tables_game_cb_tf_close(tf);
}

/// +Triggered Effect: (armour and weapons): the record, or NULL without the line.
unsafe fn parse_triggered_effect(tf: Tf, pool: *mut c_void, bp: *mut c_char) -> *mut u8 {
    if accept(tf, c"+Triggered Effect:") {
        parse_string(tf, bp, 0x200, QQ, QQ);
        let spell = rs_tables_game_cb_spell_find_by_name(bp);
        let chance = (parse_int(tf) as f64 * w(0.01f32)) as f32;
        let mut value: c_int = 0;
        rs_tables_game_cb_tf_read_line(tf, bp, 0x200);
        if !rs_tables_game_cb_is_blank(bp) {
            value = atoi(bp);
        }
        let e = rs_tables_game_cb_pool_alloc(pool, TRIGGERED_EFFECT_SIZE);
        wr::<i32>(e, 0, spell);
        wr::<f32>(e, 4, chance);
        wr::<i32>(e, 8, value);
        e
    } else {
        null_mut()
    }
}

// ---- 0x408620 credits_parse_table -------------------------------------------------------------------------------------

/// The "#<language>" section of credits.tbl into credits_lines (0x2000 bytes from level_mempool), wrapping lines wider
/// than the column. `pos` is the caller's TextFilePosition.
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_credits_parse_table(tf: Tf, pos: *mut c_void) {
    count(C_CREDITS);
    let mut section = [0 as c_char; 64];
    let mut starts = [0 as c_int; 16];
    let mut line = [0 as c_char; 512];
    let mut lengths = [0 as c_int; 16];
    let mut wd: c_int = 0;
    let mut h: c_int = 0;

    if rs_tables_game_cb_tf_open(tf, c"credits.tbl".as_ptr(), 9999999) != 0 {
        rs_tables_game_cb_credits_exit();
        return;
    }
    strcpy(section.as_mut_ptr(), c"#".as_ptr());
    strcat(section.as_mut_ptr(), rs_tables_game_cb_localize_get_language_name());
    if section[0] != 0 {
        let mut p = section.as_mut_ptr();
        loop {
            *p = tolower(*p as c_int) as c_char;
            p = p.add(1);
            if *p == 0 {
                break;
            }
        }
    }
    rs_tables_game_cb_tf_rewind(tf);
    rs_tables_game_cb_tf_skip_to(tf, section.as_ptr(), null());
    rs_tables_game_cb_tf_expect(tf, section.as_ptr());

    rs_tables_game_cb_set_current_mempool(rs_tables_game_cb_level_mempool());
    credits_lines = rs_tables_game_cb_new_chars(0x2000);
    rs_tables_game_cb_set_current_mempool(null_mut());

    credits_line_count = 0;
    let mut out: c_int = 0;
    let lp = line.as_mut_ptr();
    while rs_tables_game_cb_tf_read_line(tf, lp, 0x200) {
        rs_tables_game_cb_localize_remap_charset(lp, 1);
        rs_tables_game_cb_credits_get_line_size(&mut wd, &mut h, lp);
        let width = *tables_game_credits_text_width.wrapping_offset(resolution_index as isize);
        if wd > width {
            let mut start: c_int = 0;
            let cnt = rs_tables_game_cb_gr_split_str(lengths.as_mut_ptr(), starts.as_mut_ptr(), lp, width, 16, 0, -1);
            let mut i: c_int = 0;
            while i < cnt {
                let end: c_int = if i == cnt - 1 { strlen(lp) as c_int } else { *starts.as_ptr().wrapping_offset(i as isize + 1) };
                strncpy(credits_lines.wrapping_offset(out as isize), lp.wrapping_offset(start as isize), (end - start) as isize as usize);
                *credits_lines.wrapping_offset((out + end - start) as isize) = 0;
                out += end - start + 1;
                // the output buffer indexed by the input offset (the original's test, kept)
                if *credits_lines.wrapping_offset(start as isize) != b'&' as c_char {
                    credits_line_count += 1;
                }
                start = end;
                i += 1;
            }
        } else {
            let len = strlen(lp) as c_int;
            strncpy(credits_lines.wrapping_offset(out as isize), lp, len as isize as usize);
            *credits_lines.wrapping_offset((out + len) as isize) = 0;
            out += len + 1;
            credits_line_count += 1;
        }
        rs_tables_game_cb_tf_get_position(tf, pos);
        if accept(tf, c"#end") {
            break;
        }
        rs_tables_game_cb_tf_set_position(tf, pos);
    }
    *credits_lines.wrapping_offset(out as isize) = 0;
    rs_tables_game_cb_tf_close(tf);
}

// ---- 0x47a190 spells_parse_table --------------------------------------------------------------------------------------

/// One record per $Spell:, in table order; spell_groups gets (count, first) per class. The FIXED_BUILD branch of G12
/// (SpellRecoveryTimes: the parsed recovery, AI recovery and loop times are stored, not the record index; a build-time
/// fix with no runtime switch).
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_spells_parse_table(tf: Tf) {
    count(C_SPELLS);
    let pool = addr_of_mut!(spell_string_pool) as *mut c_void;
    rs_tables_game_cb_sp_reset(pool);
    let mut prev_class: c_int = NUM_SPELL_GROUPS;
    spell_sound_path = rs_tables_game_cb_file_add_path(c"data\\sounds\\spells".as_ptr(), c".wav".as_ptr());
    rs_tables_game_cb_tf_open(tf, c"spells.tbl".as_ptr(), path_tables);
    expect(tf, c"#Spells");
    let s0 = addr_of_mut!(spells) as *mut u8;
    let groups = addr_of_mut!(spell_groups) as *mut u8;
    for i in 0..MAX_SPELLS {
        let s = s0.wrapping_add(i * SP_SIZE);
        wr::<i32>(s, SP_INDEX, i as i32);
        expect(tf, c"$Spell:");
        expect(tf, c"+Name:");
        wr::<*mut c_char>(s, SP_NAME, rs_tables_game_cb_sp_add_quoted(pool, tf));
        expect(tf, c"+Class:");
        let cls = parse_type(tf, addr_of!(spell_class_parse_names) as *const *const c_char, NUM_SPELL_CLASSES);
        wr::<i32>(s, SP_SPELL_CLASS, cls);
        wr::<i32>(s, SP_DAMAGE_TYPE, -1);
        if accept(tf, c"+Damage type:") {
            wr::<i32>(s, SP_DAMAGE_TYPE, parse_type(tf, addr_of!(damage_type_names) as *const *const c_char, 7));
        }
        wr::<f32>(s, SP_HIT_CHANCE, 1.0);
        if accept(tf, c"+Hit Chance:") {
            wr::<f32>(s, SP_HIT_CHANCE, (parse_int(tf) as f64 * w(0.01f32)) as f32);
        }
        wr::<*mut c_char>(s, SP_CAST_EFFECT, null_mut());
        wr::<*mut c_char>(s, SP_HIT_EFFECT, null_mut());
        wr::<*mut c_char>(s, SP_PRELOADED_HIT_EFFECT, null_mut());
        wr::<*mut c_char>(s, SP_MISC_EFFECT, null_mut());
        wr::<*mut c_char>(s, SP_BANISH_EFFECT, null_mut());
        wr::<i32>(s, SP_VARIATION, 0);
        loop {
            let sound: usize;
            if accept(tf, c"+Cast effect:") {
                wr::<*mut c_char>(s, SP_CAST_EFFECT, rs_tables_game_cb_sp_add_quoted(pool, tf));
                sound = SP_CAST_SOUND;
            } else if accept(tf, c"+Hit effect:") {
                wr::<*mut c_char>(s, SP_HIT_EFFECT, rs_tables_game_cb_sp_add_quoted(pool, tf));
                sound = SP_HIT_SOUND;
            } else if accept(tf, c"+Preloaded Hit effect:") {
                wr::<*mut c_char>(s, SP_PRELOADED_HIT_EFFECT, rs_tables_game_cb_sp_add_quoted(pool, tf));
                sound = SP_HIT_SOUND;
            } else if accept(tf, c"+Misc effect:") {
                wr::<*mut c_char>(s, SP_MISC_EFFECT, rs_tables_game_cb_sp_add_quoted(pool, tf));
                sound = SP_MISC_SOUND;
            } else if accept(tf, c"+Banish effect:") {
                wr::<*mut c_char>(s, SP_BANISH_EFFECT, rs_tables_game_cb_sp_add_quoted(pool, tf));
                sound = SP_MISC_SOUND;
            } else if accept(tf, c"+Variation:") {
                wr::<i32>(s, SP_VARIATION, parse_type(tf, addr_of!(variation_names) as *const *const c_char, 0xc2));
                continue;
            } else {
                break;
            }
            rs_tables_game_cb_spells_parse_sound(tf, s, s.wrapping_add(sound));
        }
        expect(tf, c"+Skill:");
        wr::<f32>(s, SP_SKILL, (w(parse_float(tf)) * w(0.01f32)) as f32);
        expect(tf, c"+Cost:");
        wr::<f32>(s, SP_COST, parse_float(tf));
        expect(tf, c"+Distance:");
        wr::<f32>(s, SP_DISTANCE, parse_float(tf));
        wr::<i32>(s, SP_DIE, 0);
        if accept(tf, c"+Die:") {
            wr::<i32>(s, SP_DIE, parse_int(tf));
        }
        wr::<i16>(s, SP_DURATION, -1);
        if accept(tf, c"+Duration:") {
            wr::<i16>(s, SP_DURATION, parse_int(tf) as i16);
        }
        wr::<i16>(s, SP_RECOVERY_TIME, rd::<i16>(s, SP_DURATION));
        if accept(tf, c"+Recovery time:") {
            wr::<i16>(s, SP_RECOVERY_TIME, parse_int(tf) as i16);
        }
        wr::<i16>(s, SP_AI_RECOVERY_TIME, -1);
        if accept(tf, c"+AI Recovery time:") {
            wr::<i16>(s, SP_AI_RECOVERY_TIME, parse_int(tf) as i16);
        }
        wr::<i32>(s, SP_EMERGE_TIME, 0);
        if accept(tf, c"+Emerge time:") {
            wr::<i32>(s, SP_EMERGE_TIME, parse_int(tf));
        }
        wr::<i16>(s, SP_LOOP_TIME, 0);
        if accept(tf, c"+Loop Time:") {
            wr::<i16>(s, SP_LOOP_TIME, parse_int(tf) as i16);
        }
        wr::<f32>(s, SP_TARGET_RADIUS, 0.0);
        if accept(tf, c"+Target radius:") {
            wr::<f32>(s, SP_TARGET_RADIUS, parse_float(tf));
        }
        wr::<u32>(s, SP_FLAGS, 0);
        loop {
            let bit: u32 = if accept(tf, c"+Offensive") {
                0x1
            } else if accept(tf, c"+Beneficial") {
                0x20
            } else if accept(tf, c"+Target character") {
                0x2
            } else if accept(tf, c"+Target location") {
                0x4
            } else if accept(tf, c"+Server authorize") {
                0x8
            } else if accept(tf, c"+Fade Props") {
                0x10
            } else if accept(tf, c"+Status change") {
                0x40
            } else {
                if accept(tf, c"+Hit only") {
                    wr::<u32>(s, SP_FLAGS, rd::<u32>(s, SP_FLAGS) | 0x80);
                }
                break;
            };
            wr::<u32>(s, SP_FLAGS, rd::<u32>(s, SP_FLAGS) | bit);
        }
        let g = groups.wrapping_offset(cls as isize * SPELL_GROUP_SIZE as isize);
        if cls != prev_class {
            wr::<i32>(g, 0, 0);
            wr::<*mut u8>(g, 8, s);
        }
        wr::<i32>(g, 0, rd::<i32>(g, 0) + 1);
        prev_class = cls;
    }
    expect(tf, c"#End");
    rs_tables_game_cb_tf_close(tf);
    let fx = addr_of_mut!(spell_effects) as *mut u8;
    for i in 0..MAX_SPELL_EFFECTS {
        // used = 0 (bit 0), slot = 0x3f (bits 1-6)
        let e = fx.wrapping_add(i * SPELL_EFFECT_SIZE);
        wr::<u32>(e, 0, (rd::<u32>(e, 0) & !0x7f) | 0x7e);
    }
}

// ---- 0x489930 experience_parse_table ----------------------------------------------------------------------------------

/// experience.tbl: per level the number that starts the line (read and dropped), then experience_parse_level.
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_experience_parse_table(tf: Tf) {
    count(C_EXPERIENCE);
    rs_tables_game_cb_tf_open(tf, c"experience.tbl".as_ptr(), path_tables);
    let mut lv = addr_of_mut!(xp_level_table) as *mut u8;
    let mut i = NUM_XP_LEVELS;
    while i != 0 {
        parse_int(tf);
        rs_tables_game_cb_experience_parse_level(tf, lv);
        i -= 1;
        lv = lv.wrapping_add(XP_SIZE);
    }
    rs_tables_game_cb_tf_close(tf);
}

// ---- 0x521a60 sounds_parse_table --------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_sounds_parse_table(tf: Tf) {
    count(C_SOUNDS);
    let mut i: c_int = 0;
    rs_tables_game_cb_snd_init_sounds();
    if rs_tables_game_cb_tf_open(tf, c"sounds.tbl".as_ptr(), 9999999) == 0 {
        expect(tf, c"#Sounds Start");
        while !accept(tf, c"#Sounds End") {
            rs_tables_game_cb_sounds_parse_entry(tf, i);
            i += 1;
        }
        rs_tables_game_cb_tf_close(tf);
    }
}

// ---- 0x4fee50 conversation::parse_table -------------------------------------------------------------------------------

/// The line kinds of a topic (+PCText: .. +JekharText:); inline in the original (two copies).
unsafe fn accept_line_kind(tf: Tf, kind: &mut c_int) -> bool {
    *kind = if accept(tf, c"+PCText:") {
        CLINE_PC
    } else if accept(tf, c"+NPCText:") {
        CLINE_NPC
    } else if accept(tf, c"+JosephText:") {
        CLINE_JOSEPH
    } else if accept(tf, c"+RosalindText:") {
        CLINE_ROSALIND
    } else if accept(tf, c"+FleceText:") {
        CLINE_FLECE
    } else if accept(tf, c"+JekharText:") {
        CLINE_JEKHAR
    } else {
        return false;
    };
    true
}

/// The topic reference kinds (0..10); the two important kinds take no argument. Inline in the original (two copies).
unsafe fn accept_ref_kind(tf: Tf, kind: &mut c_int, no_arg: &mut bool) -> bool {
    if accept(tf, c"+Add topic:") {
        *kind = 0;
    } else if accept(tf, c"+Remove topic:") {
        *kind = 1;
    } else if accept(tf, c"+Add initial topic:") {
        *kind = 2;
    } else if accept(tf, c"+Remove initial topic:") {
        *kind = 3;
    } else if accept(tf, c"+Hide topic:") {
        *kind = 4;
    } else if accept(tf, c"+Unhide topic:") {
        *kind = 5;
    } else if accept(tf, c"+Hide quest:") {
        *kind = 6;
    } else if accept(tf, c"+Unhide quest:") {
        *kind = 7;
    } else if accept(tf, c"+Set important") {
        *kind = 8;
        *no_arg = true;
    } else if accept(tf, c"+Clear important") {
        *kind = 9;
        *no_arg = true;
    } else if accept(tf, c"+Set hail topic:") {
        *kind = 10;
    } else {
        return false;
    }
    true
}

#[inline(always)]
unsafe fn species_name(i: usize) -> *const c_char {
    rd::<*const c_char>(addr_of!(species_table) as *const u8, i * SPECIES_INFO_SIZE)
}

/// A line action: (name pooled, kind) and appended to the line. The name string is pooled first, then the record.
unsafe fn new_action(pool: *mut c_void, name: *const c_char, kind: c_int) -> *mut u8 {
    let s = pool_strdup(pool, name);
    let a = rs_tables_game_cb_pool_alloc(pool, ACTION_SIZE);
    rs_tables_game_cb_action_init(a, s, kind, 0, -1);
    a
}

/// <script_name>_dlg.tbl into this conversation. Returns TextFile::Open's error, -1 for a bad table, 0 for a good one.
/// The three pending pools (and their buffers) and the TextFile are the caller's, constructed and not yet initialised.
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_conversation_parse_table(conv: *mut u8, tf: Tf, pending_pool: *mut c_void,
                                                                 pending_buffer: *mut c_void, ext_pool: *mut c_void,
                                                                 ext_buffer: *mut c_void, speaker_pool: *mut c_void,
                                                                 speaker_buffer: *mut c_void, script_name: *const c_char)
                                                                 -> c_int {
    count(C_CONVERSATION);
    let mut filename = [0 as c_char; 0x100];
    let mut name = [0 as c_char; 0x100];
    let mut text = [0 as c_char; 0x400];
    let mut speaker_name = [0 as c_char; 0x100];
    let mut ref_speaker = [0 as c_char; 0x100];
    let mut quest_name = [0 as c_char; 0x100];
    let mut pending: *mut u8 = null_mut();
    let mut pending_ext: *mut u8 = null_mut();
    let mut pending_speakers: *mut u8 = null_mut();
    let mut _num_topics: c_int = 0;
    let pool = conv.wrapping_add(CONV_POOL) as *mut c_void;
    let np = name.as_mut_ptr();
    let tp = text.as_mut_ptr();
    let mut kind: c_int = 0;

    strcpy(filename.as_mut_ptr(), script_name);
    strcat(filename.as_mut_ptr(), c"_dlg.tbl".as_ptr());
    rs_tables_game_cb_pool_init(pending_pool, pending_buffer, POOL64_2000);
    rs_tables_game_cb_pool_init(ext_pool, ext_buffer, POOL64_2000);
    rs_tables_game_cb_pool_init(speaker_pool, speaker_buffer, POOL64_2000);
    let err = rs_tables_game_cb_tf_open(tf, filename.as_ptr(), 9999999);
    if err != 0 {
        return err;
    }
    // the bad-table exit: close and -1
    macro_rules! fail {
        () => {{
            rs_tables_game_cb_tf_close(tf);
            return -1;
        }};
    }

    while accept(tf, c"$Character:") {
        if parse_string(tf, np, 0x100, QQ, QQ) == 0 {
            fail!();
        }
        if rs_tables_game_cb_conv_has_speaker(conv, np)
            || rs_tables_game_cb_conv_has_speaker_hash(conv, rs_tables_game_cb_name_hash_nocase(np) as u32)
        {
            fail!();
        }
        let i = rs_tables_game_cb_conv_find_name(conv, np);
        let speaker: *mut u8 = if i < 0 {
            let s = pool_strdup(pool, np);
            rs_tables_game_cb_conv_add_name(conv, s);
            rs_tables_game_cb_conv_alloc_speaker(conv, s)
        } else {
            rs_tables_game_cb_conv_alloc_speaker(conv, rd::<*const c_char>(conv, CONV_NAMES + 8 * i as usize))
        };
        if accept(tf, c"+Move in time:") {
            wr::<u16>(speaker, SPK_MOVE_IN, parse_int(tf) as u16);
        }
        if accept(tf, c"+Move out time:") {
            wr::<u16>(speaker, SPK_MOVE_OUT, parse_int(tf) as u16);
        }
        if accept(tf, c"+Flags:") {
            wr::<u16>(speaker, SPK_FLAGS, rs_tables_game_cb_conv_parse_cflags(conv, tf) as u16);
        }

        while accept(tf, c"+Topic:") {
            if parse_string(tf, np, 0x100, BO, BC) == 0 || !rs_tables_game_cb_speaker_find_topic(speaker, np).is_null() {
                fail!();
            }
            let hash = rs_tables_game_cb_name_hash_nocase(np) as u32;
            let mut tp_ = rd::<*mut u8>(speaker, SPK_TOPICS);
            while !tp_.is_null() {
                if hash == rs_tables_game_cb_name_hash_nocase(rd::<*const c_char>(tp_, TOP_NAME)) as u32 {
                    fail!();
                }
                tp_ = rd::<*mut u8>(tp_, TOP_NEXT);
            }
            // the label; the text the player says is the label up to a '#'
            let s = pool_strdup(pool, np);
            let t = strchr(np, b'#' as c_int);
            let topic: *mut u8 = if !t.is_null() {
                let len = t.offset_from(np) as c_int;
                let label = rs_tables_game_cb_pool_alloc(pool, len + 1) as *mut c_char;
                strncpy(label, np, len as isize as usize);
                *label.wrapping_offset(t.offset_from(np)) = 0;
                rs_tables_game_cb_conv_alloc_topic(conv, s, label, false)
            } else {
                rs_tables_game_cb_conv_alloc_topic(conv, s, s, false)
            };
            loop {
                if accept(tf, c"+Shop") {
                    wr::<u32>(topic, TOP_FLAGS, rd::<u32>(topic, TOP_FLAGS) | CTOPIC_SHOP);
                } else if accept(tf, c"+Hidden") {
                    wr::<u32>(topic, TOP_FLAGS, rd::<u32>(topic, TOP_FLAGS) | CTOPIC_HIDDEN);
                } else {
                    break;
                }
            }

            // the lines and their actions
            while accept_line_kind(tf, &mut kind) {
                let line = rs_tables_game_cb_pool_alloc(pool, LINE_SIZE);
                let mut who: *const c_char = null();
                match kind {
                    CLINE_NPC => {
                        if peek(tf, c"\"") {
                            if parse_string(tf, np, 0x100, QQ, QQ) == 0 {
                                fail!();
                            }
                            let i = rs_tables_game_cb_conv_find_name(conv, np);
                            if i < 0 {
                                // a name not seen before is pooled but not used: the line keeps who = NULL
                                let s = pool_strdup(pool, np);
                                rs_tables_game_cb_conv_add_name(conv, s);
                            } else {
                                who = rd::<*const c_char>(conv, CONV_NAMES + 8 * i as usize);
                            }
                        } else {
                            who = rd::<*const c_char>(speaker, SPK_NAME);
                        }
                    }
                    CLINE_JOSEPH => who = species_name(SPECIES_JOSEPH),
                    CLINE_ROSALIND => who = species_name(SPECIES_ROSALIND),
                    CLINE_FLECE => who = species_name(SPECIES_FLECE),
                    CLINE_JEKHAR => who = species_name(SPECIES_JEKHAR),
                    _ => {}
                }
                if parse_string(tf, tp, 0x400, BO, BC) == 0 {
                    fail!();
                }
                rs_tables_game_cb_localize_remap_charset(tp, 1);
                let s = pool_strdup(pool, tp);
                rs_tables_game_cb_line_init(line, s, kind, who);

                loop {
                    if accept(tf, c"+Trigger:") {
                        parse_string(tf, np, 0x100, QQ, QQ);
                        let a = new_action(pool, np, 0);
                        rs_tables_game_cb_line_append_action(line, a);
                    } else if accept(tf, c"+Event:") {
                        parse_string(tf, np, 0x100, QQ, QQ);
                        let a = new_action(pool, np, 6);
                        rs_tables_game_cb_line_append_action(line, a);
                    } else if accept(tf, c"+Unhide by item:") {
                        parse_string(tf, np, 0x100, BO, BC);
                        let a = new_action(pool, np, 7);
                        parse_string(tf, np, 0x100, QQ, QQ);
                        wr::<i32>(a, ACT_VALUE, rs_tables_game_cb_item_type_find(np));
                        rs_tables_game_cb_line_append_action(line, a);
                    } else if accept(tf, c"+Unhide by gold:") {
                        parse_string(tf, np, 0x100, BO, BC);
                        let a = new_action(pool, np, 11);
                        wr::<i32>(a, ACT_VALUE, parse_int(tf));
                        rs_tables_game_cb_line_append_action(line, a);
                    } else if accept(tf, c"+Unhide by event:") {
                        parse_string(tf, np, 0x100, BO, BC);
                        let a = new_action(pool, np, 8);
                        parse_string(tf, np, 0x100, QQ, QQ);
                        wr::<i32>(a, ACT_VALUE, rs_tables_game_cb_level_script_find(np));
                        parse_string(tf, np, 0x100, QQ, QQ);
                        let s = pool_strdup(pool, np);
                        wr::<u32>(a, ACT_FLAG, s as usize as u32);
                        rs_tables_game_cb_line_append_action(line, a);
                    } else if accept(tf, c"+Hide by item:") {
                        parse_string(tf, np, 0x100, BO, BC);
                        let a = new_action(pool, np, 9);
                        parse_string(tf, np, 0x100, QQ, QQ);
                        wr::<i32>(a, ACT_VALUE, rs_tables_game_cb_item_type_find(np));
                        rs_tables_game_cb_line_append_action(line, a);
                    } else if accept(tf, c"+Hide by gold:") {
                        parse_string(tf, np, 0x100, BO, BC);
                        let a = new_action(pool, np, 12);
                        wr::<i32>(a, ACT_VALUE, parse_int(tf));
                        rs_tables_game_cb_line_append_action(line, a);
                    } else if accept(tf, c"+Hide by event:") {
                        parse_string(tf, np, 0x100, BO, BC);
                        let a = new_action(pool, np, 10);
                        parse_string(tf, np, 0x100, QQ, QQ);
                        wr::<i32>(a, ACT_VALUE, rs_tables_game_cb_level_script_find(np));
                        parse_string(tf, np, 0x100, QQ, QQ);
                        let s = pool_strdup(pool, np);
                        wr::<u32>(a, ACT_FLAG, s as usize as u32);
                        rs_tables_game_cb_line_append_action(line, a);
                    } else if accept(tf, c"+AddXP:") {
                        let value = parse_int(tf);
                        let mut species: c_int = -1;
                        if peek(tf, c"\"") {
                            parse_string(tf, np, 0x100, QQ, QQ);
                            for i in 0..4 {
                                if _stricmp(np, species_name(i)) == 0 {
                                    species = rd::<i32>(addr_of!(species_table) as *const u8, i * SPECIES_INFO_SIZE + 8);
                                    break;
                                }
                            }
                        }
                        let a = rs_tables_game_cb_pool_alloc(pool, ACTION_SIZE);
                        rs_tables_game_cb_action_init(a, tables_game_dlg_names[0], 1, value, species);
                        rs_tables_game_cb_line_append_action(line, a);
                    } else if accept(tf, c"+AddSP:") {
                        // the member's name is required here (no Peek)
                        let value = parse_int(tf);
                        let mut species: c_int = -1;
                        parse_string(tf, np, 0x100, QQ, QQ);
                        for i in 0..4 {
                            if _stricmp(np, species_name(i)) == 0 {
                                species = rd::<i32>(addr_of!(species_table) as *const u8, i * SPECIES_INFO_SIZE + 8);
                                break;
                            }
                        }
                        let a = rs_tables_game_cb_pool_alloc(pool, ACTION_SIZE);
                        rs_tables_game_cb_action_init(a, tables_game_dlg_names[1], 2, value, species);
                        rs_tables_game_cb_line_append_action(line, a);
                    } else if accept(tf, c"+AdjustGP:") {
                        let value = parse_int(tf);
                        let a = rs_tables_game_cb_pool_alloc(pool, ACTION_SIZE);
                        rs_tables_game_cb_action_init(a, tables_game_dlg_names[2], 3, value, -1);
                        rs_tables_game_cb_line_append_action(line, a);
                    } else if accept(tf, c"+Gain item:") {
                        parse_string(tf, np, 0x100, QQ, QQ);
                        let value = rs_tables_game_cb_item_type_find(np);
                        let a = rs_tables_game_cb_pool_alloc(pool, ACTION_SIZE);
                        rs_tables_game_cb_action_init(a, tables_game_dlg_names[3], 4, value, -1);
                        rs_tables_game_cb_line_append_action(line, a);
                    } else if accept(tf, c"+Lose item:") {
                        parse_string(tf, np, 0x100, QQ, QQ);
                        let value = rs_tables_game_cb_item_type_find(np);
                        let a = rs_tables_game_cb_pool_alloc(pool, ACTION_SIZE);
                        rs_tables_game_cb_action_init(a, tables_game_dlg_names[4], 5, value, -1);
                        rs_tables_game_cb_line_append_action(line, a);
                    } else {
                        break;
                    }
                }
                rs_tables_game_cb_topic_add_line(topic, line);
            }

            // the topic references: each kind takes any number of {topic} / {quest} arguments, the two important
            // kinds none (they run once)
            let mut no_arg = false;
            while accept_ref_kind(tf, &mut kind, &mut no_arg) {
                while peek(tf, c"{") || no_arg {
                    let mut target: c_int = -1;
                    let mut qualified = false;
                    no_arg = false;
                    match kind {
                        0 | 2 => {
                            parse_string(tf, tp, 0x400, BO, BC);
                            target = 0;
                            qualified = accept(tf, c"To:");
                        }
                        1 | 3 | 4 | 5 => {
                            parse_string(tf, tp, 0x400, BO, BC);
                            target = 0;
                            qualified = accept(tf, c"From:");
                        }
                        6 | 7 => {
                            parse_string(tf, tp, 0x400, BO, BC);
                            target = 1;
                        }
                        8 | 9 => {
                            target = 2;
                            qualified = accept(tf, c":");
                        }
                        10 => {
                            parse_string(tf, tp, 0x400, BO, BC);
                            target = 0;
                            qualified = accept(tf, c"For:");
                        }
                        _ => {}
                    }
                    match target {
                        0 => {
                            let r = rs_tables_game_cb_pool_alloc(pool, TREF_SIZE);
                            wr::<*mut u8>(r, TREF_NEXT, null_mut());
                            if qualified {
                                parse_string(tf, ref_speaker.as_mut_ptr(), 0x100, QQ, QQ);
                                let other = rs_tables_game_cb_conv_find_speaker(conv, ref_speaker.as_ptr());
                                if other.is_null() {
                                    wr::<*mut u8>(r, TREF_TOPIC, null_mut());
                                    wr::<*mut u8>(r, TREF_SPEAKER, null_mut());
                                    let d = rs_tables_game_cb_pool_alloc(ext_pool, PE_SIZE);
                                    wr::<*mut u8>(d, 0x8, rs_tables_game_cb_pool_alloc(ext_pool, (strlen(tp) + 1) as c_int));
                                    wr::<*mut u8>(d, 0x10, rs_tables_game_cb_pool_alloc(ext_pool, (strlen(ref_speaker.as_ptr()) + 1) as c_int));
                                    strcpy(rd::<*mut c_char>(d, 0x8), tp);
                                    strcpy(rd::<*mut c_char>(d, 0x10), ref_speaker.as_ptr());
                                    wr::<*mut u8>(d, 0x0, r);
                                    wr::<*mut u8>(d, 0x18, pending_ext);
                                    pending_ext = d;
                                } else {
                                    wr::<*mut u8>(r, TREF_SPEAKER, other);
                                    let found = rs_tables_game_cb_speaker_find_topic(other, tp);
                                    wr::<*mut u8>(r, TREF_TOPIC, found);
                                    if found.is_null() {
                                        fail!();
                                    }
                                }
                            } else {
                                wr::<*mut u8>(r, TREF_SPEAKER, speaker);
                                let found = rs_tables_game_cb_speaker_find_topic(speaker, tp);
                                wr::<*mut u8>(r, TREF_TOPIC, found);
                                if found.is_null() {
                                    let d = rs_tables_game_cb_pool_alloc(pending_pool, PT_SIZE);
                                    wr::<*mut u8>(d, 0x8, rs_tables_game_cb_pool_alloc(pending_pool, (strlen(tp) + 1) as c_int));
                                    strcpy(rd::<*mut c_char>(d, 0x8), tp);
                                    wr::<*mut u8>(d, 0x0, r);
                                    wr::<*mut u8>(d, 0x10, pending);
                                    pending = d;
                                }
                            }
                            match kind {
                                0 | 1 | 2 | 3 | 4 | 5 | 10 => rs_tables_game_cb_topic_push(topic, kind, r),
                                _ => {}
                            }
                        }
                        1 => {
                            rs_tables_game_cb_trim_whitespace(quest_name.as_mut_ptr(), tp, 0xff);
                            let qn = quest_name.as_mut_ptr();
                            memmove(qn as *mut c_void, qn.wrapping_add(1) as *const c_void, strlen(qn).wrapping_sub(1));
                            *qn.wrapping_add(strlen(qn).wrapping_sub(2)) = 0;
                            let quest = rs_tables_game_cb_quest_find_by_name(qn);
                            if quest >= 0 {
                                let r = rs_tables_game_cb_pool_alloc(pool, QREF_SIZE);
                                wr::<*mut u8>(r, QREF_NEXT, null_mut());
                                wr::<i32>(r, QREF_QUEST, quest);
                                match kind {
                                    6 | 7 => rs_tables_game_cb_topic_push(topic, kind, r),
                                    _ => {}
                                }
                            } else if rs_tables_game_cb_savegame_used() > 0 {
                                printf!(c"Illegal quest name : %s\n".as_ptr(), qn);
                            }
                        }
                        2 => {
                            let r = rs_tables_game_cb_pool_alloc(pool, SREF_SIZE);
                            wr::<*mut u8>(r, SREF_NEXT, null_mut());
                            if qualified {
                                parse_string(tf, speaker_name.as_mut_ptr(), 0x100, QQ, QQ);
                                let sp = rs_tables_game_cb_conv_find_speaker(conv, speaker_name.as_ptr());
                                wr::<*mut u8>(r, SREF_SPEAKER, sp);
                                if sp.is_null() {
                                    let d = rs_tables_game_cb_pool_alloc(speaker_pool, PS_SIZE);
                                    wr::<*mut u8>(d, 0x8, rs_tables_game_cb_pool_alloc(speaker_pool, (strlen(speaker_name.as_ptr()) + 1) as c_int));
                                    strcpy(rd::<*mut c_char>(d, 0x8), speaker_name.as_ptr());
                                    wr::<*mut u8>(d, 0x10, pending_speakers);
                                    pending_speakers = d;
                                    wr::<*mut u8>(d, 0x0, r);
                                }
                            } else {
                                wr::<*mut u8>(r, SREF_SPEAKER, speaker);
                            }
                            match kind {
                                8 | 9 => rs_tables_game_cb_topic_push(topic, kind, r),
                                _ => {}
                            }
                        }
                        _ => {}
                    }
                }
            }

            if accept(tf, c"+Farewell") {
                wr::<u32>(topic, TOP_FLAGS, rd::<u32>(topic, TOP_FLAGS) | CTOPIC_FAREWELL);
            }
            let flags = rd::<u32>(topic, TOP_FLAGS);
            if rd::<*mut u8>(topic, TOP_LINES).is_null() && flags & CTOPIC_FAREWELL == 0 && flags & CTOPIC_SHOP == 0 {
                fail!();
            }
            rs_tables_game_cb_speaker_add_topic(speaker, topic);
            _num_topics += 1;
        }

        // without a +Farewell topic the speaker gets (or turns into initial farewells) "Farewell."
        let mut topic = rd::<*mut u8>(speaker, SPK_TOPICS);
        while !topic.is_null() {
            if rd::<u32>(topic, TOP_FLAGS) & CTOPIC_FAREWELL != 0 {
                break;
            }
            topic = rd::<*mut u8>(topic, TOP_NEXT);
        }
        if topic.is_null() {
            let fw = c"\"Farewell.\"".as_ptr();
            let found = rs_tables_game_cb_speaker_find_topic(speaker, fw);
            if !found.is_null() {
                wr::<u32>(found, TOP_FLAGS, rd::<u32>(found, TOP_FLAGS) | CTOPIC_FAREWELL | CTOPIC_INITIAL);
            } else {
                let s = pool_strdup(pool, fw);
                let t = rs_tables_game_cb_conv_alloc_topic(conv, s, s, false);
                wr::<u32>(t, TOP_FLAGS, rd::<u32>(t, TOP_FLAGS) | CTOPIC_FAREWELL | CTOPIC_INITIAL);
                rs_tables_game_cb_speaker_add_topic(speaker, t);
                _num_topics += 1;
            }
        }
        // the references to this speaker's later topics
        let mut p = pending;
        while !p.is_null() {
            let found = rs_tables_game_cb_speaker_find_topic(speaker, rd::<*const c_char>(p, 0x8));
            if found.is_null() {
                fail!();
            }
            let r = rd::<*mut u8>(p, 0x0);
            wr::<*mut u8>(r, TREF_TOPIC, found);
            wr::<*mut u8>(r, TREF_SPEAKER, speaker);
            p = rd::<*mut u8>(p, 0x10);
        }
        pending = null_mut();
        rs_tables_game_cb_pool_reset(pending_pool);

        expect(tf, c"$Initial topics:");
        while peek(tf, c"{") {
            parse_string(tf, np, 0x100, BO, BC);
            let found = rs_tables_game_cb_speaker_find_topic(speaker, np);
            if found.is_null() {
                fail!();
            }
            wr::<u32>(found, TOP_FLAGS, rd::<u32>(found, TOP_FLAGS) | CTOPIC_INITIAL);
            if rd::<*mut u8>(speaker, SPK_GREETING).is_null() {
                wr::<*mut u8>(speaker, SPK_GREETING, found);
            }
        }
        rs_tables_game_cb_conv_add_speaker(conv, speaker);
    }
    expect(tf, c"$End");
    rs_tables_game_cb_tf_close(tf);

    // the references to other speakers' topics; the speaker references are only checked
    let mut e = pending_ext;
    while !e.is_null() {
        let other = rs_tables_game_cb_conv_find_speaker(conv, rd::<*const c_char>(e, 0x10));
        if other.is_null() {
            return -1;
        }
        let found = rs_tables_game_cb_speaker_find_topic(other, rd::<*const c_char>(e, 0x8));
        if found.is_null() {
            return -1;
        }
        let r = rd::<*mut u8>(e, 0x0);
        wr::<*mut u8>(r, TREF_TOPIC, found);
        wr::<*mut u8>(r, TREF_SPEAKER, other);
        e = rd::<*mut u8>(e, 0x18);
    }
    let mut p = pending_speakers;
    while !p.is_null() {
        if rs_tables_game_cb_conv_find_speaker(conv, rd::<*const c_char>(p, 0x8)).is_null() {
            return -1;
        }
        p = rd::<*mut u8>(p, 0x10);
    }
    0
}

// ---- The frames (round 12's frame-object device, helper_a: file_objects_*, allocators_*) --------------------------
// With RUST_FILE_OBJECTS the glue's public names call these: the Rust owns the C++'s locals (File, TextFile,
// TextFilePosition, the pending pools and their buffers), constructs them in the C++'s order and destroys them in the
// reverse order on the one return path, as the C++ compiler does. A DebugError never returns (the game), so it skips
// the destructors on both sides alike.

#[repr(C, align(8))]
struct TextFileStore([u8; 0x58]);
#[repr(C, align(8))]
struct FileStore([u8; 0x118]);
#[repr(C, align(8))]
struct PoolStore([u8; 0x30]);
#[repr(C, align(8))]
struct PosStore([u8; 0x10]);
#[repr(C, align(16))]
struct PoolBuffer([u8; POOL64_2000 as usize]);

extern "C" {
    fn file_objects_TextFile_ctor(p: *mut c_void);
    fn file_objects_TextFile_dtor(p: *mut c_void);
    fn file_objects_File_ctor(p: *mut c_void);
    fn file_objects_File_dtor(p: *mut c_void);
    fn allocators_NoRlsAllocPool_ctor(p: *mut c_void);
    fn allocators_NoRlsAllocPool_dtor(p: *mut c_void);
}

macro_rules! slot {
    ($t:ty) => {
        core::mem::MaybeUninit::<$t>::uninit()
    };
}

/// A parser with one TextFile local.
unsafe fn with_textfile(body: unsafe extern "C" fn(Tf)) {
    let mut tf = slot!(TextFileStore);
    let tf = tf.as_mut_ptr() as *mut c_void;
    file_objects_TextFile_ctor(tf);
    body(tf);
    file_objects_TextFile_dtor(tf);
}

#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_frame_boss_ai_parse_table(filename: *const c_char, num_stages: c_int, table: *mut u8,
                                                                  num_offense_points: c_int) {
    let mut f = slot!(FileStore);
    let f = f.as_mut_ptr() as *mut c_void;
    let mut tf = slot!(TextFileStore);
    let tf = tf.as_mut_ptr() as *mut c_void;
    file_objects_File_ctor(f);
    file_objects_TextFile_ctor(tf);
    rs_tables_game_boss_ai_parse_table(tf, filename, num_stages, table, num_offense_points);
    file_objects_TextFile_dtor(tf);
    file_objects_File_dtor(f);
}
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_frame_surfaces_parse_table(level_name: *const c_char) {
    let mut f = slot!(FileStore);
    let f = f.as_mut_ptr() as *mut c_void;
    let mut tf = slot!(TextFileStore);
    let tf = tf.as_mut_ptr() as *mut c_void;
    file_objects_File_ctor(f);
    file_objects_TextFile_ctor(tf);
    rs_tables_game_surfaces_parse_table(f, tf, level_name);
    file_objects_TextFile_dtor(tf);
    file_objects_File_dtor(f);
}
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_frame_music_feedback_parse_tables() { with_textfile(rs_tables_game_music_feedback_parse_tables) }
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_frame_items_parse_table() { with_textfile(rs_tables_game_items_parse_table) }
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_frame_materials_parse_table() { with_textfile(rs_tables_game_materials_parse_table) }
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_frame_spells_parse_table() { with_textfile(rs_tables_game_spells_parse_table) }
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_frame_experience_parse_table() { with_textfile(rs_tables_game_experience_parse_table) }
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_frame_sounds_parse_table() { with_textfile(rs_tables_game_sounds_parse_table) }
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_frame_credits_parse_table() {
    let mut tf = slot!(TextFileStore);
    let tf = tf.as_mut_ptr() as *mut c_void;
    let mut pos = slot!(PosStore); // TextFilePosition: a plain struct (no constructor)
    file_objects_TextFile_ctor(tf);
    rs_tables_game_credits_parse_table(tf, pos.as_mut_ptr() as *mut c_void);
    file_objects_TextFile_dtor(tf);
}
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_frame_conversation_parse_table(conv: *mut u8, script_name: *const c_char) -> c_int {
    let mut pending_buffer = slot!(PoolBuffer);
    let mut ext_buffer = slot!(PoolBuffer);
    let mut speaker_buffer = slot!(PoolBuffer);
    let mut pp = slot!(PoolStore);
    let mut ep = slot!(PoolStore);
    let mut sp = slot!(PoolStore);
    let mut tf = slot!(TextFileStore);
    let (pp, ep, sp) = (pp.as_mut_ptr() as *mut c_void, ep.as_mut_ptr() as *mut c_void, sp.as_mut_ptr() as *mut c_void);
    let tf = tf.as_mut_ptr() as *mut c_void;
    allocators_NoRlsAllocPool_ctor(pp);
    allocators_NoRlsAllocPool_ctor(ep);
    allocators_NoRlsAllocPool_ctor(sp);
    file_objects_TextFile_ctor(tf);
    let r = rs_tables_game_conversation_parse_table(conv, tf, pp, pending_buffer.as_mut_ptr() as *mut c_void, ep,
                                                    ext_buffer.as_mut_ptr() as *mut c_void, sp,
                                                    speaker_buffer.as_mut_ptr() as *mut c_void, script_name);
    file_objects_TextFile_dtor(tf);
    allocators_NoRlsAllocPool_dtor(sp);
    allocators_NoRlsAllocPool_dtor(ep);
    allocators_NoRlsAllocPool_dtor(pp);
    r
}
