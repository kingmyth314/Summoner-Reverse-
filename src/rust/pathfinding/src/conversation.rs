//! Round 5 of the parallel Rust port (2026-12-15): the conversation units of Sum.exe, game/conversation.cpp
//! (0x4d7b30-0x4d87ce: the conversation object conversation_db, its speakers and topics, the offered-topic list and
//! the topic state in the savegame) and game/conversationctl.cpp (0x4d87d0-0x4db249: the running conversation
//! conversation_active, the walk-up, the conversation camera, the talk animations, topic selection and the end, and
//! three console commands). src/rust/notes/conversation.md has the ledger.
//!
//! Each `rs_conversation_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD, with the pre-port fixes D27216-D27219), as read
//! in the clang x64 assembly of the units (2026-12-15):
//! - Every float expression of more than one operation is evaluated in f64 and rounded to f32 where the C++ stores
//!   it (an assignment, a float parameter, a return). The vector3 operators round every component, so a vector sum or
//!   product is one f32 operation per component here.
//! - `len_sq` and `dot` sum three double products and round once (their return).
//! - camera_compute_shot reads `side.y`, which the original never writes (stack garbage in Sum.exe and in the plain
//!   64-bit build). Under RUST_CONVERSATION both sides set it to 0.0 (the C++ under its own define), and the Rust
//!   counts every read (E_SIDE_Y).
//! - The `+Remove initial topic:` loop of apply_topic_effects steps with the outer entry's next pointer (a game bug,
//!   kept): it ends only when the outer entry is the last one, as in the C++.
//! - Ring indexes of the text box (`% 64` of the first line plus a count) use the same address arithmetic as the C++
//!   (no index check): a negative index reads before the array there too.
//!
//! All data stays C++'s: conversation_db, conversation_active, conversation_dest_found, the dialogue boxes,
//! living_list, cur_character, Summoner_options, reported_frametime, the console globals, cur_level_index and
//! conversation_save_table are reached by their plain names (Itanium does not mangle globals). The records are
//! `#[repr(C)]` mirrors with size and offset asserts (the same numbers are static_asserts in
//! engine/rust/conversation_rust.h); Character, char_info and the dialogue boxes are read through byte offsets. Every
//! call out of the units goes through an `extern "C"` shim `rs_conversation_cb_*` (modern/rust_conversation.cpp),
//! except _stricmp and strtok, called in the C runtime directly. Calls between the units' own ported functions are
//! plain Rust calls (each counted). Every external call is made in the C++'s order.
//!
//! `cargo test` builds only the arithmetic (`maths`) and its tests: the game part refers to C++ globals and shims that
//! a host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The float arithmetic of the units, as the 64-bit build evaluates it.
pub mod maths {
    pub const PI: f32 = 3.1415927;

    #[inline(always)]
    pub fn w(x: f32) -> f64 {
        x as f64
    }
    /// camera_blend's easing: `t * 4 - t * t * 2 - 1` above one half, `t * t * 2` below, in double.
    #[inline(always)]
    pub fn ease(t: f32) -> f32 {
        if t > 0.5 {
            (w(t) * 4.0 - w(t) * w(t) * 2.0 - 1.0) as f32
        } else {
            (w(t) * w(t) * 2.0) as f32
        }
    }
    /// `x*x + y*y + z*z` in double, rounded once (vector3::len_sq, dot).
    #[inline(always)]
    pub fn dot3(ax: f32, ay: f32, az: f32, bx: f32, by: f32, bz: f32) -> f32 {
        (w(ax) * w(bx) + w(ay) * w(by) + w(az) * w(bz)) as f32
    }
    /// matrix43::transform of (0, 0, 1) for one column of a rotation with zero position.
    #[inline(always)]
    pub fn fwd_component(r: f32, u: f32, f: f32) -> f32 {
        (0.0f64 * w(r) + 0.0f64 * w(u) + 1.0f64 * w(f) + 0.0f64) as f32
    }
    /// camera_update's blend parameter: `1 - remaining / total` in double, rounded.
    #[inline(always)]
    pub fn blend_t(remaining: i32, total: f32) -> f32 {
        (1.0 - remaining as f64 / w(total)) as f32
    }
    /// camera_begin's frame height: `(a + b) * 0.5 + 0.25` in double.
    #[inline(always)]
    pub fn frame_height(a: f32, b: f32) -> f32 {
        ((w(a) + w(b)) * 0.5 + 0.25) as f32
    }

    /// The ring index of the text box's line at `position` (counted from the ring's first line `first`), -1 for none.
    #[inline(always)]
    pub fn ring_index(first: i32, position: i32) -> i32 {
        if position < 0 { -1 } else { (first + position) % 64 }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn ring_index_turns() {
            assert_eq!(ring_index(0, 41), 41); // the ring has not turned: the count itself
            assert_eq!(ring_index(10, 62), 8);
            assert_eq!(ring_index(63, 1), 0);
            assert_eq!(ring_index(10, -1), -1);
        }
        #[test]
        fn ease_halves() {
            assert_eq!(ease(0.5), 0.5);
            assert_eq!(ease(1.0), 1.0);
            assert_eq!(ease(0.25), 0.125);
            assert_eq!(ease(0.0), 0.0);
        }
        #[test]
        fn blend_t_rounds_once() {
            assert_eq!(blend_t(0, 3000.0), 1.0);
            assert_eq!(blend_t(1500, 3000.0), 0.5);
            assert_eq!(blend_t(1, 3.0), (1.0f64 - 1.0 / 3.0) as f32);
        }
        #[test]
        fn dot_in_double() {
            let a = 16777217.0f64 as f32; // rounds to 2^24
            assert_eq!(dot3(a, 1.0, 0.0, 1.0, 1.0, 0.0), 16777216.0 + 1.0);
            assert_eq!(fwd_component(5.0, 7.0, -0.25), -0.25);
        }
        #[test]
        fn frame_height_double() {
            assert_eq!(frame_height(1.8, 2.2), ((1.8f32 as f64 + 2.2f32 as f64) * 0.5 + 0.25) as f32);
        }
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths::*;
    use core::ffi::c_char;
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    // ---- the counters (address order; engine/rust/conversation_rust.h RS_CV_COUNT / RS_CV_SLOTS) ----
    pub const C_ALLOC_STORAGE: usize = 0;
    pub const C_CLEAR: usize = 1;
    pub const C_FREE: usize = 2;
    pub const C_ADD_SPEAKER: usize = 3;
    pub const C_ALLOC_SPEAKER: usize = 4;
    pub const C_ALLOC_TOPIC: usize = 5;
    pub const C_SET_SPEAKER: usize = 6;
    pub const C_CLEAR_SPEAKER: usize = 7;
    pub const C_SET_TOPIC: usize = 8;
    pub const C_SELECT_GREETING: usize = 9;
    pub const C_APPLY_TOPIC_EFFECTS: usize = 10;
    pub const C_HAS_SPEAKER: usize = 11;
    pub const C_HAS_SPEAKER_HASH: usize = 12;
    pub const C_FIRST_TOPIC: usize = 13;
    pub const C_NEXT_TOPIC: usize = 14;
    pub const C_ADD_NAME: usize = 15;
    pub const C_FIND_NAME: usize = 16;
    pub const C_SET_TOPIC_AVAILABLE: usize = 17;
    pub const C_FIND_SPEAKER: usize = 18;
    pub const C_LOAD: usize = 19;
    pub const C_SAVE_STATE: usize = 20;
    pub const C_SAVE_TOPICS: usize = 21;
    pub const C_RESTORE_STATE: usize = 22;
    pub const C_BUILD_TOPIC_LIST: usize = 23;
    pub const C_REMOVE_TOPIC_ENTRY: usize = 24;
    pub const C_FAREWELL: usize = 25;
    pub const C_ADD_TALKER: usize = 26;
    pub const C_TOPIC_TALKER: usize = 27;
    pub const C_LINE_TALKER: usize = 28;
    pub const C_UPDATE_TALK_ANIMS: usize = 29;
    pub const C_SLOT_RESET: usize = 30;
    pub const C_OPEN_DIALOGUE: usize = 31;
    pub const C_CAMERA_CAPTURE: usize = 32;
    pub const C_CAMERA_COMPUTE_SHOT: usize = 33;
    pub const C_CAMERA_BLEND: usize = 34;
    pub const C_CAMERA_UPDATE: usize = 35;
    pub const C_FRAME: usize = 36;
    pub const C_HAS_AI_GOAL_10: usize = 37;
    pub const C_CAMERA_BEGIN: usize = 38;
    pub const C_END_CLEANUP: usize = 39;
    pub const C_CHOOSE_TOPIC: usize = 40;
    pub const C_REQUEST_END: usize = 41;
    pub const C_RESET_STATE: usize = 42;
    pub const C_IS_IDLE: usize = 43;
    pub const C_END: usize = 44;
    pub const C_SELECT_TOPIC: usize = 45;
    pub const C_LOAD_FOR_LEVEL: usize = 46;
    pub const C_BEGIN: usize = 47;
    pub const C_CMD_AVAILABLE: usize = 48;
    pub const C_CMD_UNAVAILABLE: usize = 49;
    pub const C_CMD_DCAMERA: usize = 50;
    pub const C_COUNT: usize = 51;
    /// Event: camera_compute_shot read the never-written side.y (0.0 under RUST_CONVERSATION).
    pub const E_SIDE_Y: usize = 51;
    pub const SLOTS: usize = 52;
    rs_counters!(rs_conversation_counters, ConversationCounters, SLOTS);

    // ---- the records (64-bit layouts; asserts below and in conversation_rust.h) ----
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct V3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    #[repr(C)]
    pub struct Speaker {
        pub next: *mut Speaker,
        pub flags: u16,
        pub move_in_time: u16,
        pub move_out_time: u16,
        pub _pad: u16,
        pub name: *const c_char,
        pub topics: *mut Topic,
        pub topics_tail: *mut Topic,
        pub greeting: *mut Topic,
    }
    #[repr(C)]
    pub struct Topic {
        pub next: *mut Topic,
        pub flags: u32,
        pub _pad: u32,
        pub name: *const c_char,
        pub text: *const c_char,
        pub lines: *mut Line,
        pub lines_tail: *mut Line,
        pub add_topics: *mut TopicRef,
        pub remove_topics: *mut TopicRef,
        pub add_initial_topics: *mut TopicRef,
        pub remove_initial_topics: *mut TopicRef,
        pub hide_topics: *mut TopicRef,
        pub unhide_topics: *mut TopicRef,
        pub hide_quests: *mut QuestRef,
        pub unhide_quests: *mut QuestRef,
        pub set_important: *mut SpeakerRef,
        pub clear_important: *mut SpeakerRef,
        pub set_hail_topics: *mut TopicRef,
    }
    #[repr(C)]
    pub struct TopicRef {
        pub topic: *mut Topic,
        pub speaker: *mut Speaker,
        pub next: *mut TopicRef,
    }
    #[repr(C)]
    pub struct QuestRef {
        pub quest: i32,
        pub _pad: i32,
        pub next: *mut QuestRef,
    }
    #[repr(C)]
    pub struct SpeakerRef {
        pub speaker: *mut Speaker,
        pub next: *mut SpeakerRef,
    }
    #[repr(C)]
    pub struct Line {
        pub next: *mut Line,
        pub text: *const c_char,
        pub kind: i32,
        pub _pad: i32,
        pub who: *const c_char,
        pub actions: *mut Action,
    }
    #[repr(C)]
    pub struct Action {
        pub name: u32,
        pub flag: u32,
        pub kind: i32,
        pub value: i32,
        pub species: i32,
        pub _pad: i32,
        pub next: *mut Action,
    }
    #[repr(C)]
    pub struct Entry {
        pub next: *mut Entry,
        pub prev: *mut Entry,
        pub topic: *mut Topic,
    }
    #[repr(C)]
    pub struct Conversation {
        pub names: [*mut c_char; 128],
        pub name_count: u32,
        pub _pad0: u32,
        pub speaker: *mut Speaker,
        pub topic: *mut Topic,
        pub speakers: *mut Speaker,
        pub pool: [u64; 6],
        pub level: i32,
        pub slot: i32,
        pub journal_updated: i32,
        pub _pad1: i32,
        pub topic_list: Entry,
        pub free_entries: Entry,
        pub entries: [Entry; 16],
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct Pose {
        pub pos: V3,
        pub dir: V3,
    }
    #[repr(C)]
    pub struct Slot {
        pub next: *mut Slot,
        pub prev: *mut Slot,
        pub character: *mut u8,
        pub move_: i32,
        pub talking: bool,
        pub _pad: [u8; 3],
        pub kind: i32,
        pub _pad2: i32,
    }
    #[repr(C)]
    pub struct Controller {
        pub speaker: *mut u8,
        pub timer: i32,
        pub state: i32,
        pub approach: i32,
        pub cam_mode: i32,
        pub facing: i32,
        pub slide_x: f32,
        pub slide_z: f32,
        pub cam_timer: i32,
        pub move_in_time: f32,
        pub move_out_time: f32,
        pub name: *const c_char,
        pub frame_height: f32,
        pub speaker_flags: i32,
        pub bits: u32,
        pub player_pos: V3,
        pub game: Pose,
        pub start: Pose,
        pub shot: Pose,
        pub blend: Pose,
        pub out: Pose,
        pub speaker_dir: V3,
        pub _pad: u32,
        pub active: Slot,
        pub free_slots: Slot,
        pub slots: [Slot; 16],
    }
    const _: () = {
        use core::mem::{offset_of, size_of};
        assert!(size_of::<Speaker>() == 0x30 && offset_of!(Speaker, flags) == 8 && offset_of!(Speaker, move_in_time) == 0xa);
        assert!(offset_of!(Speaker, move_out_time) == 0xc && offset_of!(Speaker, name) == 0x10);
        assert!(offset_of!(Speaker, topics) == 0x18 && offset_of!(Speaker, greeting) == 0x28);
        assert!(size_of::<Topic>() == 0x88 && offset_of!(Topic, flags) == 8 && offset_of!(Topic, name) == 0x10);
        assert!(offset_of!(Topic, text) == 0x18 && offset_of!(Topic, lines) == 0x20 && offset_of!(Topic, add_topics) == 0x30);
        assert!(offset_of!(Topic, hide_quests) == 0x60 && offset_of!(Topic, set_hail_topics) == 0x80);
        assert!(size_of::<TopicRef>() == 0x18 && offset_of!(TopicRef, next) == 0x10);
        assert!(size_of::<QuestRef>() == 0x10 && offset_of!(QuestRef, next) == 8);
        assert!(size_of::<SpeakerRef>() == 0x10 && offset_of!(SpeakerRef, next) == 8);
        assert!(size_of::<Line>() == 0x28 && offset_of!(Line, text) == 8 && offset_of!(Line, kind) == 0x10);
        assert!(offset_of!(Line, actions) == 0x20 && size_of::<Action>() == 0x20 && offset_of!(Action, next) == 0x18);
        assert!(size_of::<Entry>() == 0x18 && offset_of!(Entry, topic) == 0x10);
        assert!(size_of::<Conversation>() == 0x610 && offset_of!(Conversation, name_count) == 0x400);
        assert!(offset_of!(Conversation, speaker) == 0x408 && offset_of!(Conversation, topic) == 0x410);
        assert!(offset_of!(Conversation, speakers) == 0x418 && offset_of!(Conversation, pool) == 0x420);
        assert!(offset_of!(Conversation, level) == 0x450 && offset_of!(Conversation, slot) == 0x454);
        assert!(offset_of!(Conversation, journal_updated) == 0x458 && offset_of!(Conversation, topic_list) == 0x460);
        assert!(offset_of!(Conversation, free_entries) == 0x478 && offset_of!(Conversation, entries) == 0x490);
        assert!(size_of::<Slot>() == 0x28 && offset_of!(Slot, character) == 0x10 && offset_of!(Slot, move_) == 0x18);
        assert!(offset_of!(Slot, talking) == 0x1c && offset_of!(Slot, kind) == 0x20);
        assert!(size_of::<Controller>() == 0x3a8 && offset_of!(Controller, timer) == 8 && offset_of!(Controller, state) == 0xc);
        assert!(offset_of!(Controller, cam_timer) == 0x24 && offset_of!(Controller, name) == 0x30);
        assert!(offset_of!(Controller, speaker_flags) == 0x3c && offset_of!(Controller, bits) == 0x40);
        assert!(offset_of!(Controller, player_pos) == 0x44 && offset_of!(Controller, game) == 0x50);
        assert!(offset_of!(Controller, start) == 0x68 && offset_of!(Controller, shot) == 0x80);
        assert!(offset_of!(Controller, blend) == 0x98 && offset_of!(Controller, out) == 0xb0);
        assert!(offset_of!(Controller, speaker_dir) == 0xc8 && offset_of!(Controller, active) == 0xd8);
        assert!(offset_of!(Controller, free_slots) == 0x100 && offset_of!(Controller, slots) == 0x128);
    };

    // Topic flag bits (conversation_topic, +8).
    const T_FLAG0: u32 = 0x01;
    const T_LISTED: u32 = 0x02;
    const T_FAREWELL: u32 = 0x04;
    const T_INITIAL: u32 = 0x08;
    const T_FRESH: u32 = 0x10;
    const T_HIDDEN: u32 = 0x20;
    const T_SHOP: u32 = 0x40;
    // Speaker flags (CFLAG_*).
    const CF_NO_CAMERA_MOVEMENT: i32 = 0x01;
    const CF_DONT_FACE_PLAYER: i32 = 0x02;
    const CF_IMPORTANT: u16 = 0x08;
    // Controller bits (+0x40).
    const B_FLAG0: u32 = 1 << 0;
    const B_BUSY: u32 = 1 << 1;
    const B_SHOT_VALID: u32 = 1 << 2;
    const B_SHOT_SIDE: u32 = 1 << 3;
    const B_SHOT_CUT: u32 = 1 << 4;
    const B_SLIDING: u32 = 1 << 5;

    // Character, char_info, the dialogue boxes: byte offsets (64-bit; conversation_rust.h asserts them).
    const CH_POS: usize = 0x1c;
    const CH_CENTRE: usize = 0x34;
    const CH_ORIENT: usize = 0x48;
    const CH_LIVE_NEXT: usize = 0x330;
    const CH_FLAGS: usize = 0x340;
    const CH_AI_TARGET: usize = 0x3b0;
    const CH_LAYER: usize = 0x6f0;
    const CH_SCRIPT_OBJECT: usize = 0x748;
    const CH_INFO: usize = 0x788;
    const CH_HANDLE: usize = 0x90;
    const CI_SPECIES: usize = 0x20;
    const CI_FLAGS: usize = 0x300;
    const CI_SIZE: usize = 0xe4;
    const BOX_SCROLL_TARGET: usize = 0x14;
    const BOX_TEXT_HEIGHT: usize = 0x1c;
    const BOX_LINES: usize = 0x20;
    const BOX_FIRST: usize = 0x24;
    const BOX_COUNT: usize = 0x28;
    const BOX_LINE: usize = 0x30;
    const LINE_SIZE: usize = 0x28;
    const LINE_TOP: usize = 8;
    const LINE_HEIGHT: usize = 0x10;
    const LINE_KIND: usize = 0x14;
    const LINE_TEXT: usize = 0x18;
    const LINE_TALKER: usize = 0x20;
    const OPT_DIALOGUE_CAMERA: usize = 0x10;

    const SPECIES_JOSEPH: i32 = 0;
    const SPECIES_ROSALIND: i32 = 3;
    const SPECIES_FLECE: i32 = 2;
    const SPECIES_JEKHAR: i32 = 1;

    extern "C" {
        static mut conversation_db: Conversation;
        static mut conversation_active: Controller;
        static mut conversation_dest_found: bool;
        static mut cur_character: *mut u8;
        static mut living_list: u8;
        static mut dialogue_text_box: u8;
        static mut dialogue_topic_box: u8;
        static mut dialogue_selected_topic: i32;
        static mut Summoner_options: u8;
        static reported_frametime: f32;
        static mut next_arg: [c_char; 256];
        static mut command_argument_int: i32;
        static mut calling_a_command_function: i32;
        static mut doing_help_for_comand: i32;
        static cur_level_index: i32;
        static conversation_save_table: [usize; 357 * 4];

        fn _stricmp(a: *const c_char, b: *const c_char) -> i32;
        fn strtok(s: *mut c_char, delim: *const c_char) -> *mut c_char;

        // conversation.cpp's calls out of the unit
        #[link_name = "rs_allocators_NoRlsAllocPool_InitBlocks"] fn rs_conversation_cb_pool_init_blocks(pool: *mut u64, size: i32, grow: bool) -> i32;
        fn rs_conversation_cb_storage_error();
        #[link_name = "rs_object_life_empty_function"] fn rs_conversation_cb_empty_function();
        #[link_name = "rs_allocators_NoRlsAllocPool_Release"] fn rs_conversation_cb_pool_release(pool: *mut u64);
        #[link_name = "rs_dialogue_speaker_init"] fn rs_conversation_cb_speaker_init(s: *mut Speaker, name: *const c_char);
        #[link_name = "rs_dialogue_topic_init"] fn rs_conversation_cb_topic_init(t: *mut Topic, name: *const c_char, text: *const c_char);
        #[link_name = "rs_dialogue_refresh_topic_flags"] fn rs_conversation_cb_refresh_topic_flags(s: *mut Speaker);
        #[link_name = "rs_ls_core_quest_journal_set_entry"] fn rs_conversation_cb_quest_journal_set_entry(quest: i32, value: i32);
        #[link_name = "rs_tables_game_frame_conversation_parse_table"] fn rs_conversation_cb_parse_table(db: *mut Conversation, script: *const c_char) -> i32;
        #[link_name = "rs_ls_core_level_script_find"] fn rs_conversation_cb_level_script_find(name: *const c_char) -> i32;
        #[link_name = "rs_ls_core_level_script_find_index"] fn rs_conversation_cb_level_script_find_index(level: i32, name: *const c_char) -> i32;
        fn rs_conversation_cb_sg_has_data(level: i32, slot: i32) -> bool;
        fn rs_conversation_cb_sg_init_slot(level: i32, slot: i32, speakers: *mut Speaker);
        fn rs_conversation_cb_sg_set_speaker_bit(level: i32, slot: i32, s: *const c_char, kind: i32, v: bool, p: bool);
        fn rs_conversation_cb_sg_set_topic_bit(level: i32, slot: i32, s: *const c_char, t: *const c_char, kind: i32, v: bool, p: bool);
        fn rs_conversation_cb_sg_get_speaker_bit(level: i32, slot: i32, s: *const c_char, kind: i32) -> i32;
        fn rs_conversation_cb_sg_get_topic_bit(level: i32, slot: i32, s: *const c_char, t: *const c_char, kind: i32) -> i32;
        fn rs_conversation_cb_xstr(id: i32) -> *const c_char;
        #[link_name = "rs_dialogue_topic_box_add_kind3"] fn rs_conversation_cb_topic_box_add_kind3(t: *mut Topic) -> i32;
        // conversationctl.cpp's
        #[link_name = "rs_char_motion_pick_talk_move"] fn rs_conversation_cb_pick_talk_move(c: *mut u8) -> i32;
        fn rs_conversation_cb_last_visible_line() -> i32;
        fn rs_conversation_cb_first_visible_line() -> i32;
        #[link_name = "rs_dialogue_screen_open"] fn rs_conversation_cb_dialogue_screen_open(name: *const c_char);
        #[link_name = "rs_dialogue_screen_close"] fn rs_conversation_cb_dialogue_screen_close();
        fn rs_conversation_cb_camera_eye_pos() -> *const V3;
        fn rs_conversation_cb_camera_eye_orient() -> *const f32;
        fn rs_conversation_cb_camera_push_state();
        fn rs_conversation_cb_camera_pop_state();
        fn rs_conversation_cb_camera_resume_follow();
        fn rs_conversation_cb_camera_set_follow_flags(a: bool, b: bool);
        fn rs_conversation_cb_view_pos() -> *mut V3;
        fn rs_conversation_cb_view_orient_set_from_forward(dir: *const V3);
        #[link_name = "rs_mem_time_gt_SetTimeout"] fn rs_conversation_cb_timer_set_timeout(t: *mut i32, ms: i32);
        #[link_name = "rs_char_motion_size_height"] fn rs_conversation_cb_size_height(c: *mut u8) -> f32;
        #[link_name = "rs_vq_v3_normalize_safe"] fn rs_conversation_cb_normalize_safe(v: *mut V3);
        #[link_name = "rs_matrix_get_axis_angle"] fn rs_conversation_cb_matrix_get_axis_angle(m: *mut f32, axis: *mut V3, angle: *mut f32);
        fn rs_conversation_cb_distance_between_edges(c: *mut u8, other: *mut u8) -> f32;
        fn rs_conversation_cb_stopping_distance(c: *mut u8) -> f32;
        #[link_name = "rs_char_motion_clip_move_to_navmesh"] fn rs_conversation_cb_clip_move_to_navmesh(c: *mut u8, mv: *mut V3) -> bool;
        fn rs_conversation_cb_walk_to_point(c: *mut u8, p: *const V3, priority: i32);
        fn rs_conversation_cb_ai_is_combat_e_or_sneak_attack(c: *mut u8) -> bool;
        fn rs_conversation_cb_ai_goals_clear(c: *mut u8);
        fn rs_conversation_cb_ai_go_idle(c: *mut u8);
        fn rs_conversation_cb_ai_is_traveling_sub0(c: *mut u8) -> bool;
        fn rs_conversation_cb_ai_goal_find(c: *mut u8, a: i32, ty: i32) -> i32;
        #[link_name = "rs_gameplay_combat_mode_set"] fn rs_conversation_cb_combat_mode_set(on: bool);
        fn rs_conversation_cb_ai_path_find(from: *mut V3, from_layer: i32, to: *mut V3, to_layer: i32, size: i32) -> *mut u8;
        fn rs_conversation_cb_pf_trace_edge_crossings(p: *mut V3, layer: i32, dest: *const V3) -> i32;
        fn rs_conversation_cb_status_effect_update_fx(handle: i32, status: i32);
        #[link_name = "rs_ls_core_script_object_suspend"] fn rs_conversation_cb_script_object_suspend(i: i32);
        #[link_name = "rs_ls_core_script_object_resume_index"] fn rs_conversation_cb_script_object_resume_index(i: i32);
        fn rs_conversation_cb_level_shopkeeper_find(name: *const c_char) -> bool;
        fn rs_conversation_cb_interface_set_screen(screen: i32);
        #[link_name = "rs_dialogue_topic_box_reset"] fn rs_conversation_cb_topic_box_reset();
        #[link_name = "rs_dialogue_show_line"] fn rs_conversation_cb_show_line(text: *const c_char, kind: i32, talker: *mut Slot);
        #[link_name = "rs_ls_core_conversation_execute_action"] fn rs_conversation_cb_execute_action(a: *mut Action);
        fn rs_conversation_cb_font_height() -> i32;
        fn rs_conversation_cb_level_script_name() -> *const c_char;
        #[link_name = "rs_console_saves_process_command"] fn rs_conversation_cb_process_command(ty: i32);
        fn rs_conversation_cb_print_to_console(msg: *const c_char);
    }
    #[inline(always)]
    unsafe fn rs_conversation_cb_pool_reset(pool: *mut u64) { crate::allocators::rs_allocators_NoRlsAllocPool_Reset(pool.cast()) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_pool_alloc(pool: *mut u64, size: i32) -> *mut u8 { crate::allocators::rs_allocators_NoRlsAllocPool_Alloc(pool.cast(), size).cast() }
    #[inline(always)]
    unsafe fn rs_conversation_cb_find_topic(s: *mut Speaker, name: *const c_char) -> *mut Topic { crate::dialogue::rs_dialogue_find_topic(s.cast(), name.cast()).cast() }
    #[inline(always)]
    unsafe fn rs_conversation_cb_name_hash_nocase(s: *const c_char) -> u32 { crate::ls_core::rs_ls_core_name_hash_nocase(s.cast()) as _ }
    #[inline(always)]
    unsafe fn rs_conversation_cb_stristr(s: *const c_char, word: *const c_char) -> *const c_char { crate::parse_strings::rs_parse_strings_stristr(s, word).cast_const() }
    #[inline(always)]
    unsafe fn rs_conversation_cb_move_finished(c: *mut u8, mv: i32) -> bool { crate::char_motion::rs_char_motion_move_finished(c.cast(), mv) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_play_move(c: *mut u8, mv: i32, speed: f32, keep: bool, clear: bool, held: bool) -> i32 { crate::char_motion::rs_char_motion_play_move(c.cast(), mv, speed, keep, clear, held) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_get_display_name(c: *mut u8, buf: *mut c_char) { crate::char_records::game::rs_char_records_display_name(c.cast(), buf) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_timer_elapsed(t: *mut i32) -> bool { crate::mem_time::rs_mem_time_gt_elapsed(t.cast_const()) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_timer_remaining(t: *mut i32) -> i32 { crate::mem_time::rs_mem_time_gt_GetRemainingTime(t.cast_const()) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_size_radius(c: *mut u8) -> f32 { crate::char_motion::rs_char_motion_size_radius(c.cast()) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_vector2_len(v: *const f32) -> f32 { crate::vecquat::rs_vq_v2_len(v.cast()) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_distance(a: *const V3, b: *const V3) -> f32 { crate::vecquat::rs_vq_distance(a.cast(), b.cast()) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_matrix_set_from_forward(m: *mut f32, dir: *const V3) { crate::matrix::rs_matrix_set_from_forward(m.cast(), dir.cast()) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_matrix_set_from_axis_angle(m: *mut f32, axis: *const V3, angle: f32) { crate::matrix::rs_matrix_set_from_axis_angle(m.cast(), axis.cast(), angle) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_is_moving(c: *mut u8) -> i32 { crate::char_motion::rs_char_motion_is_moving(c.cast()) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_ai_add_goal9(c: *mut u8, p: *mut V3, layer: i32, priority: i32, a: bool) { crate::char_motion::rs_char_motion_ai_add_goal9(c.cast(), p.cast(), layer, priority, a) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_pf_find_nearest_navigable_point(p: *mut V3, size: i32, layer: i32) -> bool { crate::search::rs_pf_find_nearest_navigable_point(p.cast(), size, layer) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_ai_path_free(p: *mut u8) { crate::search::rs_ai_path_free(p.cast()) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_has_status(c: *mut u8, status: i32) -> bool { crate::char_harm::status::rs_char_harm_has_status(c.cast(), status) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_status_effect_cure(c: *mut u8, status: i32, force: bool, restore: bool) { crate::char_harm::status::rs_char_harm_status_effect_cure(c.cast(), status, force, restore) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_get_name(c: *mut u8) -> *mut c_char { crate::char_records::game::rs_char_records_get_name(c.cast()) }
    #[inline(always)]
    unsafe fn rs_conversation_cb_shop_set_shopkeeper_from_char(c: *mut u8) { crate::shops::rs_shops_set_shopkeeper_from_char(c.cast()) }

    // ---- small helpers ----
    #[inline(always)]
    unsafe fn at<T>(p: *mut u8, off: usize) -> *mut T {
        p.wrapping_add(off) as *mut T
    }
    #[inline(always)]
    unsafe fn v3(p: *mut u8, off: usize) -> V3 {
        *at::<V3>(p, off)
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
    fn len_sq(a: V3) -> f32 {
        dot3(a.x, a.y, a.z, a.x, a.y, a.z)
    }
    /// Character::get_center(): pos + centre_offset per component.
    #[inline(always)]
    unsafe fn center(c: *mut u8) -> V3 {
        add(v3(c, CH_POS), v3(c, CH_CENTRE))
    }
    #[inline(always)]
    unsafe fn info(c: *mut u8) -> *mut u8 {
        *at::<*mut u8>(c, CH_INFO)
    }
    #[inline(always)]
    unsafe fn layer(c: *mut u8) -> i32 {
        *at::<i32>(c, CH_LAYER)
    }
    /// matrix43(rot).transform((0, 0, 1)) of a 3x3 rotation (rvec, uvec, fvec).
    #[inline(always)]
    unsafe fn forward_of(m: *const f32) -> V3 {
        let r = core::slice::from_raw_parts(m, 9);
        V3 { x: fwd_component(r[0], r[3], r[6]), y: fwd_component(r[1], r[4], r[7]), z: fwd_component(r[2], r[5], r[8]) }
    }
    unsafe fn cstr_eq(a: *const c_char, b: &[u8]) -> bool {
        let mut i = 0;
        loop {
            let c = *a.add(i) as u8;
            let d = if i < b.len() { b[i] } else { 0 };
            if c != d {
                return false;
            }
            if c == 0 {
                return true;
            }
            i += 1;
        }
    }
    unsafe fn has_quote(s: *const c_char) -> bool {
        let mut p = s;
        loop {
            let c = *p as u8;
            if c == b'"' {
                return true;
            }
            if c == 0 {
                return false;
            }
            p = p.add(1);
        }
    }
    // The vsdk.h list macros (the same stores in the same order).
    macro_rules! list_remove {
        ($e:expr) => {{
            let e = $e;
            (*(*e).prev).next = (*e).next;
            (*(*e).next).prev = (*e).prev;
            (*e).next = null_mut();
            (*e).prev = null_mut();
        }};
    }
    macro_rules! list_append {
        ($h:expr, $e:expr) => {{
            let h = $h;
            let e = $e;
            (*e).prev = (*h).prev;
            (*e).next = h;
            (*(*h).prev).next = e;
            (*h).prev = e;
        }};
    }
    #[inline(always)]
    fn tbit(t: &Topic, b: u32) -> bool {
        t.flags & b != 0
    }
    #[inline(always)]
    fn tset(t: &mut Topic, b: u32, on: bool) {
        if on {
            t.flags |= b;
        } else {
            t.flags &= !b;
        }
    }

    // =========================================== conversation.cpp ===========================================

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_alloc_storage(this: *mut Conversation) -> i32 {
        count(C_ALLOC_STORAGE);
        if rs_conversation_cb_pool_init_blocks(addr_of_mut!((*this).pool) as *mut u64, 0x20000, false) != 0 {
            loop {
                rs_conversation_cb_storage_error();
            }
        }
        rs_conversation_cb_empty_function();
        (*this).level = -1;
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_clear(this: *mut Conversation) {
        count(C_CLEAR);
        let s = &mut *this;
        s.level = -1;
        s.name_count = 0;
        s.speaker = null_mut();
        s.topic = null_mut();
        s.speakers = null_mut();
        rs_conversation_cb_pool_reset(addr_of_mut!(s.pool) as *mut u64);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_free(this: *mut Conversation) {
        count(C_FREE);
        rs_conversation_clear(this);
        rs_conversation_cb_pool_release(addr_of_mut!((*this).pool) as *mut u64);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_add_speaker(this: *mut Conversation, s: *mut Speaker) {
        count(C_ADD_SPEAKER);
        (*s).next = (*this).speakers;
        (*this).speakers = s;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_alloc_speaker(this: *mut Conversation, name: *const c_char) -> *mut Speaker {
        count(C_ALLOC_SPEAKER);
        let s = rs_conversation_cb_pool_alloc(addr_of_mut!((*this).pool) as *mut u64, 0x30) as *mut Speaker;
        rs_conversation_cb_speaker_init(s, name);
        s
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_alloc_topic(
        this: *mut Conversation,
        name: *const c_char,
        text: *const c_char,
        listed: bool,
    ) -> *mut Topic {
        count(C_ALLOC_TOPIC);
        let t = rs_conversation_cb_pool_alloc(addr_of_mut!((*this).pool) as *mut u64, 0x88) as *mut Topic;
        rs_conversation_cb_topic_init(t, name, text);
        if listed {
            (*t).flags |= T_LISTED | T_FRESH;
        }
        t
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_set_speaker(this: *mut Conversation, name: *const c_char) -> i32 {
        count(C_SET_SPEAKER);
        let s = rs_conversation_find_speaker(this, name);
        if s.is_null() {
            return -1;
        }
        (*this).speaker = s;
        if (*s).greeting.is_null() {
            (*this).speaker = null_mut();
            return -1;
        }
        if tbit(&*(*s).greeting, T_HIDDEN) {
            (*this).speaker = null_mut();
            return -1;
        }
        rs_conversation_cb_refresh_topic_flags(s);
        (*this).topic = null_mut();
        (*this).journal_updated = 0;
        let head = addr_of_mut!((*this).topic_list);
        let free = addr_of_mut!((*this).free_entries);
        let mut e = (*head).next;
        while e != head {
            list_remove!(e);
            list_append!(free, e);
            e = (*head).next;
        }
        rs_conversation_build_topic_list(this);
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_clear_speaker(this: *mut Conversation) {
        count(C_CLEAR_SPEAKER);
        if !(*this).speaker.is_null() {
            // speaker->release() is empty (folded into empty_function)
            (*this).speaker = null_mut();
            (*this).topic = null_mut();
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_set_topic(this: *mut Conversation, t: *mut Topic) {
        count(C_SET_TOPIC);
        if !t.is_null() && tbit(&*t, T_LISTED) && !tbit(&*t, T_HIDDEN) {
            tset(&mut *t, T_LISTED, false);
            (*this).topic = t;
            rs_conversation_apply_topic_effects(this);
            rs_conversation_remove_topic_entry(this, t);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_select_greeting(this: *mut Conversation) -> *mut Topic {
        count(C_SELECT_GREETING);
        let t = (*(*this).speaker).greeting;
        if !t.is_null() {
            rs_conversation_set_topic(this, t);
        }
        t
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_apply_topic_effects(this: *mut Conversation) {
        count(C_APPLY_TOPIC_EFFECTS);
        let mut t = (*(*this).speaker).topics;
        while !t.is_null() {
            tset(&mut *t, T_FRESH, false);
            t = (*t).next;
        }
        let topic = (*this).topic;
        let mut r = (*topic).set_hail_topics;
        while !r.is_null() {
            (*(*r).speaker).greeting = (*r).topic;
            tset(&mut *(*r).topic, T_INITIAL, true);
            r = (*r).next;
        }
        r = (*topic).add_topics;
        while !r.is_null() {
            tset(&mut *(*r).topic, T_FRESH, true);
            tset(&mut *(*r).topic, T_LISTED, true);
            r = (*r).next;
        }
        r = (*topic).add_initial_topics;
        while !r.is_null() {
            tset(&mut *(*r).topic, T_FRESH, true);
            tset(&mut *(*r).topic, T_INITIAL, true);
            r = (*r).next;
        }
        r = (*topic).remove_topics;
        while !r.is_null() {
            tset(&mut *(*r).topic, T_LISTED, false);
            rs_conversation_remove_topic_entry(this, (*r).topic);
            r = (*r).next;
        }
        r = (*topic).remove_initial_topics;
        while !r.is_null() {
            tset(&mut *(*r).topic, T_INITIAL, false);
            tset(&mut *(*r).topic, T_LISTED, false);
            if (*r).topic == (*(*r).speaker).greeting {
                // the original's loop steps with the outer entry's next (game bug kept)
                let mut m = (*topic).add_initial_topics;
                while !m.is_null() {
                    (*(*r).speaker).greeting = (*m).topic;
                    m = (*r).next;
                }
            }
            r = (*r).next;
        }
        r = (*topic).hide_topics;
        while !r.is_null() {
            tset(&mut *(*r).topic, T_HIDDEN, true);
            r = (*r).next;
        }
        r = (*topic).unhide_topics;
        while !r.is_null() {
            tset(&mut *(*r).topic, T_HIDDEN, false);
            r = (*r).next;
        }
        let mut q = (*topic).hide_quests;
        while !q.is_null() {
            (*this).journal_updated = 1;
            rs_conversation_cb_quest_journal_set_entry((*q).quest, 0);
            q = (*q).next;
        }
        q = (*topic).unhide_quests;
        while !q.is_null() {
            (*this).journal_updated = 1;
            rs_conversation_cb_quest_journal_set_entry((*q).quest, 1);
            q = (*q).next;
        }
        let mut s = (*topic).set_important;
        while !s.is_null() {
            if !(*s).speaker.is_null() {
                (*(*s).speaker).flags |= CF_IMPORTANT;
            }
            s = (*s).next;
        }
        s = (*topic).clear_important;
        while !s.is_null() {
            if !(*s).speaker.is_null() {
                (*(*s).speaker).flags &= !CF_IMPORTANT;
            }
            s = (*s).next;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_has_speaker(this: *mut Conversation, name: *const c_char) -> bool {
        count(C_HAS_SPEAKER);
        let mut s = (*this).speakers;
        while !s.is_null() {
            if _stricmp(name, (*s).name) == 0 {
                return true;
            }
            s = (*s).next;
        }
        false
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_has_speaker_hash(this: *mut Conversation, hash: u32) -> bool {
        count(C_HAS_SPEAKER_HASH);
        let mut s = (*this).speakers;
        while !s.is_null() {
            if hash == rs_conversation_cb_name_hash_nocase((*s).name) {
                return true;
            }
            s = (*s).next;
        }
        false
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_first_topic(this: *mut Conversation) -> *mut Topic {
        count(C_FIRST_TOPIC);
        let mut t = (*(*this).speaker).topics;
        while !t.is_null() {
            if tbit(&*t, T_LISTED) && !tbit(&*t, T_HIDDEN) {
                return t;
            }
            t = (*t).next;
        }
        null_mut()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_next_topic(_this: *mut Conversation, t: *mut Topic) -> *mut Topic {
        count(C_NEXT_TOPIC);
        let mut t = (*t).next;
        while !t.is_null() {
            if tbit(&*t, T_LISTED) && !tbit(&*t, T_HIDDEN) {
                return t;
            }
            t = (*t).next;
        }
        null_mut()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_add_name(this: *mut Conversation, name: *mut c_char) -> i32 {
        count(C_ADD_NAME);
        let n = (*this).name_count;
        // names[name_count] with no bound, as the C++ (address arithmetic)
        *(addr_of_mut!((*this).names) as *mut *mut c_char).wrapping_add(n as usize) = name;
        (*this).name_count = n.wrapping_add(1);
        (*this).name_count.wrapping_sub(1) as i32
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_find_name(this: *mut Conversation, name: *const c_char) -> i32 {
        count(C_FIND_NAME);
        let mut i: u32 = 0;
        while i < (*this).name_count {
            let n = *(addr_of!((*this).names) as *const *mut c_char).wrapping_add(i as usize);
            if _stricmp(n, name) == 0 {
                return i as i32;
            }
            i += 1;
        }
        -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_set_topic_available(
        this: *mut Conversation,
        speaker_name: *const c_char,
        topic_name: *const c_char,
        available: bool,
    ) -> i32 {
        count(C_SET_TOPIC_AVAILABLE);
        let s = rs_conversation_find_speaker(this, speaker_name);
        if s.is_null() {
            return -1;
        }
        let t = rs_conversation_cb_find_topic(s, topic_name);
        if t.is_null() {
            return -1;
        }
        if available {
            tset(&mut *t, T_HIDDEN, false);
            return 0;
        }
        tset(&mut *t, T_HIDDEN, true);
        if t == (*s).greeting {
            let mut g = (*s).topics;
            while !g.is_null() {
                if !tbit(&*g, T_HIDDEN) && tbit(&*g, T_INITIAL) {
                    (*s).greeting = g;
                    break;
                }
                g = (*g).next;
            }
        }
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_find_speaker(this: *mut Conversation, name: *const c_char) -> *mut Speaker {
        count(C_FIND_SPEAKER);
        let mut s = (*this).speakers;
        while !s.is_null() {
            if _stricmp((*s).name, name) == 0 {
                return s;
            }
            s = (*s).next;
        }
        null_mut()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_load(this: *mut Conversation, level_name: *const c_char, script_name: *const c_char) -> i32 {
        count(C_LOAD);
        let result = rs_conversation_cb_parse_table(this, script_name);
        if result == 0 {
            (*this).level = rs_conversation_cb_level_script_find(level_name);
            (*this).slot = rs_conversation_cb_level_script_find_index((*this).level, script_name);
            if rs_conversation_cb_sg_has_data((*this).level, (*this).slot) {
                rs_conversation_restore_state(this);
            } else {
                rs_conversation_cb_sg_init_slot((*this).level, (*this).slot, (*this).speakers);
            }
        } else {
            (*this).level = -1;
        }
        result
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_save_state(this: *mut Conversation) {
        count(C_SAVE_STATE);
        if (*this).level != -1 {
            rs_conversation_save_topics(this);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_save_topics(this: *mut Conversation) {
        count(C_SAVE_TOPICS);
        let (level, slot) = ((*this).level, (*this).slot);
        // round 23: once spoken stays spoken, also where a speaker's bits go to another script of the level
        let keep = crate::encyclopedia::record::on();
        let mut s = (*this).speakers;
        while !s.is_null() {
            let persistent = ((*s).flags >> 4) & 1 != 0;
            rs_conversation_cb_sg_set_speaker_bit(level, slot, (*s).name, 0, ((*s).flags >> 3) & 1 != 0, persistent);
            let mut t = (*s).topics;
            while !t.is_null() {
                let f = (*t).flags;
                if f & T_FLAG0 != 0 || !keep {
                    rs_conversation_cb_sg_set_topic_bit(level, slot, (*s).name, (*t).name, 0, f & T_FLAG0 != 0, persistent);
                }
                rs_conversation_cb_sg_set_topic_bit(level, slot, (*s).name, (*t).name, 1, (*t).flags & T_INITIAL != 0, persistent);
                rs_conversation_cb_sg_set_topic_bit(level, slot, (*s).name, (*t).name, 2, (*t).flags & T_HIDDEN != 0, persistent);
                rs_conversation_cb_sg_set_topic_bit(level, slot, (*s).name, (*t).name, 3, (*s).greeting == t, persistent);
                t = (*t).next;
            }
            s = (*s).next;
        }
    }

    /// Round 23 (encyclopedia/record.rs): the running conversations, if they are this script's: speaker, important, topic, the topic's flags.
    pub unsafe fn running(level: i32, slot: i32, f: &mut dyn FnMut(&[u8], bool, &[u8], u32)) {
        let db = addr_of!(conversation_db);
        if ((*db).level, (*db).slot) != (level, slot) {
            return;
        }
        let name = |p: *const c_char| core::ffi::CStr::from_ptr(p).to_bytes();
        let mut s = (*db).speakers;
        while !s.is_null() {
            let mut t = (*s).topics;
            while !t.is_null() {
                f(name((*s).name), (*s).flags & CF_IMPORTANT != 0, name((*t).name), (*t).flags);
                t = (*t).next;
            }
            s = (*s).next;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_restore_state(this: *mut Conversation) {
        count(C_RESTORE_STATE);
        let mut s = (*this).speakers;
        while !s.is_null() {
            if rs_conversation_cb_sg_get_speaker_bit((*this).level, (*this).slot, (*s).name, 0) != 0 {
                (*s).flags |= CF_IMPORTANT;
            } else {
                (*s).flags &= !CF_IMPORTANT;
            }
            let mut t = (*s).topics;
            while !t.is_null() {
                let b0 = rs_conversation_cb_sg_get_topic_bit((*this).level, (*this).slot, (*s).name, (*t).name, 0);
                let b1 = rs_conversation_cb_sg_get_topic_bit((*this).level, (*this).slot, (*s).name, (*t).name, 1);
                let b2 = rs_conversation_cb_sg_get_topic_bit((*this).level, (*this).slot, (*s).name, (*t).name, 2);
                let b3 = rs_conversation_cb_sg_get_topic_bit((*this).level, (*this).slot, (*s).name, (*t).name, 3);
                tset(&mut *t, T_FLAG0, b0 != 0);
                tset(&mut *t, T_INITIAL, b1 != 0);
                tset(&mut *t, T_HIDDEN, b2 != 0);
                if b3 != 0 {
                    (*s).greeting = t;
                }
                t = (*t).next;
            }
            s = (*s).next;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_build_topic_list(this: *mut Conversation) {
        count(C_BUILD_TOPIC_LIST);
        let head = addr_of_mut!((*this).topic_list);
        let free = addr_of_mut!((*this).free_entries);
        let mut t = rs_conversation_first_topic(this);
        while !t.is_null() {
            if tbit(&*t, T_FRESH) {
                let e = (*free).next;
                list_remove!(e);
                (*e).topic = t;
                if !cstr_eq((*t).name, b"\"Farewell.\"") {
                    (*e).next = (*head).next;
                    (*(*head).next).prev = e;
                    (*head).next = e;
                    (*e).prev = head;
                } else {
                    list_append!(head, e);
                }
            }
            t = rs_conversation_next_topic(this, t);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_remove_topic_entry(this: *mut Conversation, t: *mut Topic) {
        count(C_REMOVE_TOPIC_ENTRY);
        let head = addr_of_mut!((*this).topic_list);
        let mut e = (*head).next;
        while e != head {
            if (*e).topic == t {
                list_remove!(e);
                list_append!(addr_of_mut!((*this).free_entries), e);
                return;
            }
            e = (*e).next;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_farewell(this: *mut Conversation) {
        count(C_FAREWELL);
        let word = rs_conversation_cb_xstr(467);
        let head = addr_of_mut!((*this).topic_list);
        let mut e = (*head).next;
        while e != head {
            if rs_conversation_cb_stristr((*(*e).topic).text, word).is_null() {
                rs_conversation_cb_topic_box_add_kind3((*e).topic);
            }
            e = (*e).next;
        }
        e = (*head).next;
        while e != head {
            if !rs_conversation_cb_stristr((*(*e).topic).text, word).is_null() {
                rs_conversation_cb_topic_box_add_kind3((*e).topic);
            }
            e = (*e).next;
        }
    }

    // ========================================= conversationctl.cpp ==========================================

    #[inline(always)]
    unsafe fn bit(c: *mut Controller, b: u32) -> bool {
        (*c).bits & b != 0
    }
    #[inline(always)]
    unsafe fn setbit(c: *mut Controller, b: u32, on: bool) {
        if on {
            (*c).bits |= b;
        } else {
            (*c).bits &= !b;
        }
    }
    #[inline(always)]
    unsafe fn tb(off: usize) -> *mut u8 {
        (addr_of_mut!(dialogue_text_box) as *mut u8).wrapping_add(off)
    }
    #[inline(always)]
    unsafe fn tb_i(off: usize) -> i32 {
        *(tb(off) as *mut i32)
    }
    /// &dialogue_text_box.line[idx] (no index check, as the C++).
    #[inline(always)]
    unsafe fn tb_line(idx: i32) -> *mut u8 {
        tb(BOX_LINE).wrapping_offset(idx as isize * LINE_SIZE as isize)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_add_talker(this: *mut Controller, c: *mut u8, kind: i32) -> *mut Slot {
        count(C_ADD_TALKER);
        let free = addr_of_mut!((*this).free_slots);
        let s = (*free).next;
        if s == free {
            return null_mut();
        }
        list_remove!(s);
        rs_conversation_slot_reset(s);
        (*s).character = c;
        (*s).kind = kind;
        list_append!(addr_of_mut!((*this).active), s);
        s
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_topic_talker(this: *mut Controller, topic: *mut Topic) -> *mut Slot {
        count(C_TOPIC_TALKER);
        if !has_quote((*topic).text) {
            return null_mut();
        }
        rs_conversation_add_talker(this, cur_character, 0)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_line_talker(this: *mut Controller, line: *mut Line) -> *mut Slot {
        count(C_LINE_TALKER);
        if !has_quote((*line).text) {
            return null_mut();
        }
        let species = match (*line).kind {
            0 => return rs_conversation_add_talker(this, cur_character, 1),
            1 => return rs_conversation_add_talker(this, (*this).speaker, 1),
            2 => SPECIES_JOSEPH,
            3 => SPECIES_ROSALIND,
            4 => SPECIES_FLECE,
            5 => SPECIES_JEKHAR,
            _ => return null_mut(),
        };
        let ll = addr_of_mut!(living_list);
        let mut c = *at::<*mut u8>(ll, CH_LIVE_NEXT);
        while c != ll {
            if *at::<i32>(info(c), CI_SPECIES) == species {
                return rs_conversation_add_talker(this, c, 1);
            }
            c = *at::<*mut u8>(c, CH_LIVE_NEXT);
        }
        null_mut()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_update_talk_anims(this: *mut Controller) {
        count(C_UPDATE_TALK_ANIMS);
        let active = addr_of_mut!((*this).active);
        let free = addr_of_mut!((*this).free_slots);
        let mut talker: *mut Slot = null_mut();

        let s = (*active).next;
        if s != active && (*s).talking && rs_conversation_cb_move_finished((*s).character, (*s).move_) {
            list_remove!(s);
            list_append!(free, s);
        }

        let last = rs_conversation_cb_last_visible_line();
        let mut i = 0;
        while i < tb_i(BOX_COUNT) {
            let idx = (tb_i(BOX_FIRST) + i) % 64;
            let line = tb_line(idx);
            let kind = *at::<i32>(line, LINE_KIND);
            let lt = *at::<*mut Slot>(line, LINE_TALKER);
            if (kind == 0 || kind == 2) && !lt.is_null() && !(*lt).talking {
                (*lt).talking = true;
            }
            if idx == last {
                break;
            }
            i += 1;
        }

        // RUST_FIX: K293. first_visible_line counts from the ring's first line; the original compares that count with a ring
        // index, which is the same only until the ring turns (the 65th line).
        let first = super::maths::ring_index(tb_i(BOX_FIRST), rs_conversation_cb_first_visible_line());
        i = 0;
        while i < tb_i(BOX_COUNT) {
            let idx = (i + tb_i(BOX_FIRST)) % 64;
            let line = tb_line(idx);
            let kind = *at::<i32>(line, LINE_KIND);
            let lt = *at::<*mut Slot>(line, LINE_TALKER);
            if (kind == 0 || kind == 2) && !lt.is_null() {
                talker = lt;
            }
            if idx == first {
                break;
            }
            i += 1;
        }

        let mut s = (*active).next;
        while s != active {
            if s == talker {
                break;
            }
            s = (*s).next;
        }
        if s != active && !talker.is_null() && talker != (*active).next && talker != (*(*active).next).next {
            s = (*active).next;
            let mut next = (*s).next;
            while s != active && s != talker && (*s).talking {
                if (*s).move_ < 0 {
                    list_remove!(s);
                    list_append!(free, s);
                }
                s = next;
                next = (*next).next;
            }
        }

        let s = (*active).next;
        if s != active && (*s).talking && (*s).move_ < 0 {
            let mv = rs_conversation_cb_pick_talk_move((*s).character);
            if mv != 0 {
                (*s).move_ = rs_conversation_cb_play_move((*s).character, mv, 1.0, false, false, false);
            }
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_slot_reset(this: *mut Slot) {
        count(C_SLOT_RESET);
        (*this).character = null_mut();
        (*this).move_ = -1;
        (*this).talking = false;
        (*this).kind = -1;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_open_dialogue(this: *mut Controller) {
        count(C_OPEN_DIALOGUE);
        let mut name = [0 as c_char; 256];
        rs_conversation_cb_get_display_name((*this).speaker, name.as_mut_ptr());
        rs_conversation_cb_dialogue_screen_open(name.as_ptr());
        (*this).state = 1;
        setbit(this, B_BUSY, true);
        let g = rs_conversation_select_greeting(addr_of_mut!(conversation_db));
        rs_conversation_select_topic(this, g);
        setbit(this, B_BUSY, false);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_camera_capture(this: *mut Controller) {
        count(C_CAMERA_CAPTURE);
        let pos = *rs_conversation_cb_camera_eye_pos();
        let dir = forward_of(rs_conversation_cb_camera_eye_orient());
        (*this).game.pos = pos;
        (*this).game.dir = dir;
        if !bit(this, B_SHOT_CUT) || (*this).cam_mode == 3 {
            (*this).start = (*this).game;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_camera_compute_shot(this: *mut Controller) {
        count(C_CAMERA_COMPUTE_SHOT);
        let speaker = (*this).speaker;
        let cur = cur_character;
        let speaker_centre = add(v3(speaker, CH_POS), v3(speaker, CH_CENTRE));
        let player_centre = add(v3(cur, CH_POS), v3(cur, CH_CENTRE));
        let mut d = sub(speaker_centre, player_centre);
        // side.y is never written by the original (stack garbage): 0.0 under RUST_CONVERSATION, on both sides
        count(E_SIDE_Y);
        let mut side = V3 { x: 0.0, y: 0.0, z: 0.0 };
        side.z = -d.x;
        d.y = 0.0;
        side.x = d.z;
        rs_conversation_cb_normalize_safe(&mut d);
        rs_conversation_cb_normalize_safe(&mut side);

        let f = *at::<u32>(info(speaker), CI_FLAGS);
        let mut look;
        let mut pos_a;
        let mut pos_b;
        let h = |c: *mut u8| rs_conversation_cb_size_height(c);
        if f & 0x1000 != 0 {
            look = add(mul(player_centre, 0.25), mul(speaker_centre, 0.75));
            let a = h(speaker);
            let b = h(cur);
            look.y = (w(look.y) + (w((w(a) * 0.75) as f32) + w(b) * 0.25)) as f32; // D27217
            pos_a = add(sub(player_centre, d), side);
            pos_b = sub(sub(player_centre, d), side);
            pos_a.y = (w(h(cur)) + w(*at::<f32>(cur, CH_POS + 4))) as f32;
            pos_b.y = (w(h(cur)) + w(*at::<f32>(cur, CH_POS + 4))) as f32;
        } else if f & 0x2000 != 0 {
            look = add(mul(player_centre, 0.25), mul(speaker_centre, 0.75));
            look.y = (w(h(cur)) + w(look.y) + 0.5) as f32;
            pos_a = add(mul(side, 5.0), add(player_centre, d));
            pos_b = sub(add(player_centre, d), mul(side, 5.0));
            pos_a.y = (w(h(cur)) * 2.0 + w(*at::<f32>(cur, CH_POS + 4))) as f32;
            pos_b.y = (w(h(cur)) * 2.0 + w(*at::<f32>(cur, CH_POS + 4))) as f32;
        } else if f & 0x4000 != 0 {
            look = add(mul(player_centre, 0.25), mul(speaker_centre, 0.75));
            look.y = (w(h(cur)) + w(look.y) + 0.25) as f32;
            pos_a = add(mul(side, 0.5), sub(player_centre, d));
            pos_b = sub(sub(player_centre, d), mul(side, 0.5));
            pos_a.y = (w(h(cur)) + w(*at::<f32>(cur, CH_POS + 4))) as f32;
            pos_b.y = (w(h(cur)) + w(*at::<f32>(cur, CH_POS + 4))) as f32;
        } else {
            look = add(mul(player_centre, 0.25), mul(speaker_centre, 0.75));
            let a = h(speaker);
            let b = h(cur);
            look.y = (w(look.y) + (w((w(a) * 0.75) as f32) + w(b) * 0.25)) as f32; // D27217
            pos_a = add(mul(side, 0.5), sub(player_centre, d));
            pos_b = sub(sub(player_centre, d), mul(side, 0.5));
            pos_a.y = (w(h(cur)) + w(*at::<f32>(cur, CH_POS + 4))) as f32;
            pos_b.y = (w(h(cur)) + w(*at::<f32>(cur, CH_POS + 4))) as f32;
        }

        let view = *rs_conversation_cb_view_pos();
        let side_b: i32;
        let mut chosen;
        if (*this).cam_mode != 1 && bit(this, B_SHOT_VALID) {
            side_b = bit(this, B_SHOT_SIDE) as i32;
            chosen = if side_b != 0 { pos_b } else { pos_a };
        } else {
            let dist_a = len_sq(sub(pos_a, view));
            if len_sq(sub(pos_b, view)) < dist_a {
                side_b = 1;
                chosen = pos_b;
            } else {
                side_b = 0;
                chosen = pos_a;
            }
        }

        if !bit(this, B_SHOT_VALID) {
            setbit(this, B_SHOT_SIDE, side_b & 1 != 0);
            setbit(this, B_SHOT_VALID, true);
        } else {
            chosen = if side_b != 0 { pos_b } else { pos_a };
            if side_b != bit(this, B_SHOT_SIDE) as i32 {
                setbit(this, B_SHOT_SIDE, side_b & 1 != 0);
                setbit(this, B_SHOT_CUT, true);
                // out.pos - chosen: computed and not used
                if !rs_conversation_cb_timer_elapsed(addr_of_mut!((*this).cam_timer)) {
                    (*this).start = (*this).out;
                    (*this).move_in_time = rs_conversation_cb_timer_remaining(addr_of_mut!((*this).cam_timer)) as f32;
                } else {
                    (*this).start = (*this).game;
                }
            }
        }
        (*this).shot.pos = chosen;
        (*this).shot.dir = sub(look, chosen);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_camera_blend(_this: *mut Controller, out: *mut Pose, a: *mut Pose, b: *mut Pose, t: f32) {
        count(C_CAMERA_BLEND);
        let t = ease(t);
        let mut m = [0f32; 9];
        let mut mb = [0f32; 9];
        let mut axis_a = V3::default();
        let mut axis_b = V3::default();
        let mut angle_a = 0f32;
        let mut angle_b = 0f32;
        rs_conversation_cb_matrix_set_from_forward(m.as_mut_ptr(), addr_of!((*a).dir));
        rs_conversation_cb_matrix_get_axis_angle(m.as_mut_ptr(), &mut axis_a, &mut angle_a);
        rs_conversation_cb_matrix_set_from_forward(mb.as_mut_ptr(), addr_of!((*b).dir));
        rs_conversation_cb_matrix_get_axis_angle(mb.as_mut_ptr(), &mut axis_b, &mut angle_b);

        if dot3(axis_a.x, axis_a.y, axis_a.z, axis_b.x, axis_b.y, axis_b.z) < 0.0 {
            axis_b = mul(axis_b, -1.0);
            angle_b = -angle_b;
        }
        if crate::glue::fabsf(angle_a - angle_b) > PI {
            if angle_b > angle_a {
                angle_b = (w(angle_b) - 2.0 * w(PI)) as f32;
            } else {
                angle_b = (w(angle_b) + 2.0 * w(PI)) as f32;
            }
        }
        // D27216: axis_b times the unrounded 1 - t, z's two products summed unrounded; the angle's 1 - t rounded
        let omt = 1.0f64 - w(t);
        let axis = V3 {
            x: (w((w(axis_a.x) * w(t)) as f32) + w((w(axis_b.x) * omt) as f32)) as f32,
            y: (w((w(axis_a.y) * w(t)) as f32) + w((w(axis_b.y) * omt) as f32)) as f32,
            z: (w(axis_a.z) * w(t) + w(axis_b.z) * omt) as f32,
        };
        let angle = (w(angle_a) * w(t) + w(angle_b) * w(omt as f32)) as f32;
        rs_conversation_cb_matrix_set_from_axis_angle(m.as_mut_ptr(), &axis, angle);
        (*out).dir = forward_of(m.as_ptr());
        let s = 1.0 - t;
        (*out).pos = add(mul((*a).pos, t), mul((*b).pos, s));
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_camera_update(this: *mut Controller) -> i32 {
        count(C_CAMERA_UPDATE);
        let mut result = 0;
        rs_conversation_camera_capture(this);
        let opt = *at::<i32>(addr_of_mut!(Summoner_options), OPT_DIALOGUE_CAMERA);
        let flags = (*this).speaker_flags;
        let still = (flags & CF_NO_CAMERA_MOVEMENT) != 0 || opt == 1 || (opt == 2 && (flags & CF_IMPORTANT as i32) == 0);
        if still {
            (*this).out.pos = (*this).game.pos;
            (*this).out.dir = (*this).game.dir;
            if (*this).cam_mode != 1 && (*this).cam_mode != 0 && (*this).cam_mode == 3 {
                rs_conversation_cb_camera_pop_state();
                rs_conversation_cb_camera_resume_follow();
                (*this).state = 0;
                result = -1;
            }
        } else if (*this).cam_mode == 0 {
            (*this).out.pos = (*this).game.pos;
            (*this).out.dir = (*this).game.dir;
        } else if (*this).cam_mode == 2 {
            (*this).out.pos = (*this).shot.pos;
            (*this).out.dir = (*this).shot.dir;
        } else {
            let mode = (*this).cam_mode;
            if mode != 3 {
                rs_conversation_camera_compute_shot(this);
            }
            if (*this).cam_mode == 1 || (*this).cam_mode == 3 {
                let total = if (*this).cam_mode == 1 { (*this).move_in_time } else { (*this).move_out_time };
                let mut t = blend_t(rs_conversation_cb_timer_remaining(addr_of_mut!((*this).cam_timer)), total);
                if t >= 1.0 {
                    t = 1.0;
                    if (*this).cam_mode == 1 {
                        (*this).cam_mode = 2;
                    } else {
                        rs_conversation_cb_camera_pop_state();
                        rs_conversation_cb_camera_resume_follow();
                        (*this).state = 0;
                        result = -1;
                    }
                }
                let t = if mode == 1 { t } else { 1.0 - t };
                rs_conversation_camera_blend(this, addr_of_mut!((*this).blend), addr_of_mut!((*this).shot), addr_of_mut!((*this).start), t);
            } else {
                (*this).blend.pos = (*this).shot.pos;
                (*this).blend.dir = (*this).shot.dir;
            }
            (*this).out.pos = (*this).blend.pos;
            (*this).out.dir = (*this).blend.dir;
        }
        *rs_conversation_cb_view_pos() = (*this).out.pos;
        rs_conversation_cb_view_orient_set_from_forward(addr_of!((*this).out.dir));
        result
    }

    unsafe fn give_up(this: *mut Controller, cur: *mut u8, speaker: *mut u8) -> i32 {
        rs_conversation_cb_ai_goals_clear(cur);
        rs_conversation_cb_ai_go_idle(cur);
        let c = center(speaker);
        rs_conversation_cb_walk_to_point(cur, &c, 999999);
        (*this).approach = 2;
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_frame(this: *mut Controller) -> i32 {
        count(C_FRAME);
        if (*this).state == 0 && (*this).cam_mode == 0 {
            return -1;
        }
        let r = rs_conversation_camera_update(this);
        if r != 0 || (*this).cam_mode == 3 {
            return r;
        }
        let cur = cur_character;
        let speaker = (*this).speaker;
        let dist = rs_conversation_cb_distance_between_edges(cur, speaker);
        let other_layer = layer(cur) != layer(speaker);
        if (*this).cam_mode == 0
            && (dist <= 0.675 || bit(this, B_SLIDING) || ((*this).approach == 3 && (*this).facing == 1))
        {
            (*this).cam_mode = 1;
            rs_conversation_cb_timer_set_timeout(addr_of_mut!((*this).cam_timer), crate::glue::cvtt(w((*this).move_in_time)));
        }

        match (*this).approach {
            0 => {
                if rs_conversation_cb_ai_is_combat_e_or_sneak_attack(cur) {
                    return 0;
                }
                if rs_conversation_cb_timer_elapsed(addr_of_mut!((*this).timer)) {
                    (*this).approach = 1;
                    return 0;
                }
                let cf = *at::<u32>(cur, CH_FLAGS);
                if cf & 0x1 != 0 && cf & 0x100 == 0 {
                    rs_conversation_cb_combat_mode_set(false);
                    return 0;
                }
                let mut target;
                if rs_conversation_cb_is_moving(speaker) != 0 {
                    let ahead = (w(rs_conversation_cb_stopping_distance(speaker)) * 0.5) as f32;
                    let step = mul(v3(speaker, CH_ORIENT + 0x18), ahead);
                    target = add(add(v3(speaker, CH_POS), v3(speaker, CH_CENTRE)), step);
                } else {
                    target = add(v3(speaker, CH_POS), v3(speaker, CH_CENTRE));
                }
                let mut dir = sub(add(v3(cur, CH_POS), v3(cur, CH_CENTRE)), target);
                rs_conversation_cb_normalize_safe(&mut dir);
                // D27218: the radius in double, x and y products rounded, z's added unrounded
                let rr = w(rs_conversation_cb_size_radius(speaker)) + w(rs_conversation_cb_size_radius(cur)) + w(0.2f32);
                dir.x = (w(dir.x) * rr) as f32;
                dir.y = (w(dir.y) * rr) as f32;
                target.x = target.x + dir.x;
                target.y = target.y + dir.y;
                target.z = (w(target.z) + w(dir.z) * rr) as f32;
                let mut dest = target;
                conversation_dest_found =
                    rs_conversation_cb_pf_find_nearest_navigable_point(&mut dest, *at::<i32>(info(cur), CI_SIZE), layer(speaker));
                let mut lay = layer(speaker);
                if other_layer {
                    let path = rs_conversation_cb_ai_path_find(
                        at::<V3>(cur, CH_POS),
                        layer(cur),
                        &mut dest,
                        lay,
                        *at::<i32>(info(cur), CI_SIZE),
                    );
                    if !path.is_null() {
                        rs_conversation_cb_ai_path_free(path);
                        lay = layer(speaker);
                    } else {
                        dest = target;
                        rs_conversation_cb_pf_find_nearest_navigable_point(&mut dest, *at::<i32>(info(cur), CI_SIZE), layer(cur));
                        lay = layer(cur);
                    }
                }
                rs_conversation_cb_ai_goals_clear(cur);
                *at::<i32>(cur, CH_AI_TARGET) = *at::<i32>(speaker, CH_HANDLE);
                if rs_conversation_cb_distance(at::<V3>(cur, CH_POS), &dest) < 0.75
                    && rs_conversation_cb_distance(at::<V3>(speaker, CH_POS), at::<V3>(cur, CH_POS))
                        < rs_conversation_cb_distance(at::<V3>(speaker, CH_POS), &dest)
                {
                    setbit(this, B_SLIDING, true);
                    (*this).slide_x = dest.x;
                    (*this).slide_z = dest.z;
                    (*this).approach = 1;
                    return 0;
                }
                rs_conversation_cb_ai_add_goal9(cur, &mut dest, lay, 999999, false);
                (*this).approach = 1;
                return 0;
            }
            1 => {
                if rs_conversation_cb_timer_elapsed(addr_of_mut!((*this).timer)) {
                    return give_up(this, cur, speaker);
                }
                if bit(this, B_SLIDING) {
                    let pos = at::<V3>(cur, CH_POS);
                    let mut d = [-(*pos).x, -(*pos).z];
                    d[0] += (*this).slide_x;
                    d[1] += (*this).slide_z;
                    let len = rs_conversation_cb_vector2_len(d.as_ptr());
                    let (mx, mz);
                    if len < 0.05 {
                        mz = 0.0f32;
                        mx = 0.0f32;
                        setbit(this, B_SLIDING, false);
                    } else if reported_frametime > len {
                        setbit(this, B_SLIDING, false);
                        mz = d[1];
                        mx = d[0];
                    } else {
                        // D27219: the quotient unrounded for both products
                        let q = w(reported_frametime) / w(len);
                        mx = (w(d[0]) * q) as f32;
                        mz = (w(d[1]) * q) as f32;
                    }
                    let mut mv = V3 { x: mx, y: 0.0, z: mz };
                    rs_conversation_cb_clip_move_to_navmesh(cur, &mut mv);
                    let dest = add(mv, *pos);
                    *at::<i32>(cur, CH_LAYER) = rs_conversation_cb_pf_trace_edge_crossings(pos, layer(cur), &dest);
                    (*pos).x = (*pos).x + mv.x;
                    (*pos).z = (*pos).z + mv.z;
                    return 0;
                }
                if !rs_conversation_cb_ai_is_traveling_sub0(cur) && rs_conversation_cb_ai_goal_find(cur, 1, 9) == -1 {
                    if rs_conversation_cb_is_moving(cur) == 0 && rs_conversation_cb_is_moving(speaker) == 0 {
                        return give_up(this, cur, speaker);
                    }
                    if dist <= 0.45 {
                        return give_up(this, cur, speaker);
                    }
                    if other_layer && dist < 1.5 {
                        return give_up(this, cur, speaker);
                    }
                    if !conversation_dest_found {
                        (*this).approach = 0;
                    }
                    return 0;
                }
                if rs_conversation_cb_is_moving(speaker) != 0 {
                    return 0;
                }
                if dist > 0.45 {
                    return 0;
                }
                rs_conversation_cb_ai_goals_clear(cur);
                rs_conversation_cb_ai_go_idle(cur);
                return give_up(this, cur, speaker);
            }
            2 => {
                if !rs_conversation_character_has_ai_goal_10(cur) {
                    (*this).approach = 3;
                }
            }
            _ => {}
        }

        if (*this).facing == 0 && rs_conversation_cb_is_moving(speaker) == 0 && rs_conversation_cb_is_moving(cur) == 0 {
            (*this).facing = 1;
            if (*this).speaker_flags & CF_DONT_FACE_PLAYER == 0 {
                let c = center(cur);
                rs_conversation_cb_walk_to_point(speaker, &c, 999999);
            }
        }
        if (*this).state == 3 && (*this).approach == 3 {
            rs_conversation_open_dialogue(this);
        }
        // the speaker of open_dialogue is the same; re-read the members as the C++ does
        let speaker = (*this).speaker;
        let cur = cur_character;
        if (*this).speaker_flags & CF_DONT_FACE_PLAYER == 0 && !rs_conversation_character_has_ai_goal_10(speaker) {
            let c = center(cur);
            if len_sq(sub((*this).player_pos, c)) >= 0.1 {
                let c2 = center(cur);
                rs_conversation_cb_walk_to_point(speaker, &c2, 999999);
                (*this).player_pos = center(cur);
            }
        }
        if (*this).state == 1 || (*this).state == 2 {
            rs_conversation_update_talk_anims(this);
        }
        setbit(this, B_BUSY, false);
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_character_has_ai_goal_10(c: *mut u8) -> bool {
        count(C_HAS_AI_GOAL_10);
        rs_conversation_cb_ai_goal_find(c, 1, 10) != -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_camera_begin(this: *mut Controller, name: *const c_char, character: *mut u8) -> i32 {
        count(C_CAMERA_BEGIN);
        let db = addr_of_mut!(conversation_db);
        if rs_conversation_set_speaker(db, name) != 0 {
            rs_conversation_end_cleanup(this, false);
            return -1;
        }
        let active = addr_of_mut!((*this).active);
        let mut s = (*active).next;
        while s != active {
            list_remove!(s);
            list_append!(addr_of_mut!((*this).free_slots), s);
            s = (*active).next;
        }
        setbit(this, B_FLAG0, false);
        (*this).move_in_time = (*(*db).speaker).move_in_time as f32;
        (*this).move_out_time = (*(*db).speaker).move_out_time as f32;
        (*this).speaker_flags = (*(*db).speaker).flags as i32;
        (*this).name = name;
        rs_conversation_cb_camera_push_state();
        rs_conversation_cb_camera_set_follow_flags(true, false);
        (*this).speaker = character;
        let h1 = rs_conversation_cb_size_height(cur_character);
        let h2 = rs_conversation_cb_size_height(character);
        (*this).frame_height = frame_height(h1, h2);
        rs_conversation_cb_timer_set_timeout(addr_of_mut!((*this).timer), 4000);
        (*this).state = 3;
        (*this).approach = 0;
        (*this).cam_mode = 0;
        (*this).facing = 0;
        setbit(this, B_SHOT_CUT, false);
        setbit(this, B_SLIDING, false);
        (*this).player_pos = center(cur_character);
        let so = *at::<i32>(character, CH_SCRIPT_OBJECT);
        if so >= 0 {
            rs_conversation_cb_script_object_suspend(so);
        }
        (*this).speaker_dir = forward_of(at::<f32>(character, CH_ORIENT));
        rs_conversation_cb_ai_go_idle(character);
        setbit(this, B_SHOT_VALID, false);
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_end_cleanup(this: *mut Controller, open_shop: bool) {
        count(C_END_CLEANUP);
        if (*this).state == 0 {
            return;
        }
        let speaker = (*this).speaker;
        rs_conversation_cb_ai_goals_clear(speaker);
        let p = add(center(speaker), (*this).speaker_dir);
        rs_conversation_cb_walk_to_point(speaker, &p, 999999);
        let so = *at::<i32>(speaker, CH_SCRIPT_OBJECT);
        if so >= 0 {
            rs_conversation_cb_script_object_resume_index(so);
        }
        (*this).shot = (*this).out;
        (*this).start = (*this).game;
        rs_conversation_cb_timer_set_timeout(addr_of_mut!((*this).cam_timer), crate::glue::cvtt(w((*this).move_out_time)));
        (*this).state = 0;
        (*this).cam_mode = 3;
        rs_conversation_clear_speaker(addr_of_mut!(conversation_db));
        if open_shop && rs_conversation_cb_level_shopkeeper_find(rs_conversation_cb_get_name((*this).speaker)) {
            rs_conversation_cb_dialogue_screen_close();
            rs_conversation_cb_shop_set_shopkeeper_from_char((*this).speaker);
            rs_conversation_cb_interface_set_screen(7);
            return;
        }
        rs_conversation_cb_dialogue_screen_close();
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_choose_topic(this: *mut Controller, topic: *mut Topic) {
        count(C_CHOOSE_TOPIC);
        if (*this).state == 1 {
            setbit(this, B_BUSY, true);
            rs_conversation_set_topic(addr_of_mut!(conversation_db), topic);
            rs_conversation_select_topic(this, topic);
            setbit(this, B_BUSY, false);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_request_end(this: *mut Controller) {
        count(C_REQUEST_END);
        if !bit(this, B_BUSY) {
            setbit(this, B_BUSY, true);
            if (*this).state == 2 {
                rs_conversation_end(this);
            }
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_reset_state(this: *mut Controller) {
        count(C_RESET_STATE);
        (*this).state = 0;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_is_idle(this: *mut Controller) -> bool {
        count(C_IS_IDLE);
        (*this).state == 0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_end(this: *mut Controller) {
        count(C_END);
        (*this).state = 1;
        let db = addr_of_mut!(conversation_db);
        if !tbit(&*(*db).topic, T_FAREWELL) {
            if tbit(&*(*db).topic, T_SHOP) {
                rs_conversation_end_cleanup(this, true);
                return;
            }
            if !rs_conversation_first_topic(db).is_null() {
                rs_conversation_cb_topic_box_reset();
                rs_conversation_build_topic_list(db);
                rs_conversation_farewell(db);
                if *((addr_of_mut!(dialogue_topic_box) as *mut u8).wrapping_add(BOX_COUNT) as *mut i32) > 0 {
                    dialogue_selected_topic = 0;
                }
                return;
            }
        }
        rs_conversation_end_cleanup(this, false);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_select_topic(this: *mut Controller, topic: *mut Topic) {
        count(C_SELECT_TOPIC);
        if !topic.is_null() {
            crate::encyclopedia::record::spoken(addr_of_mut!((*topic).flags)); // round 23: [Game] Encyclopedia
        }
        if topic.is_null() || ((*topic).lines.is_null() && (tbit(&*topic, T_FAREWELL) || tbit(&*topic, T_SHOP))) {
            rs_conversation_end(this);
            return;
        }
        rs_conversation_cb_topic_box_reset();
        (*this).state = 2;

        let show_lines = |this: *mut Controller| {
            let mut line = (*topic).lines;
            while !line.is_null() {
                let talker = rs_conversation_line_talker(this, line);
                crate::history::speaker((*line).kind, (*this).speaker); // round 22: [Game] HistoryKey
                rs_conversation_cb_show_line((*line).text, 0, talker);
                let mut a = (*line).actions;
                while !a.is_null() {
                    rs_conversation_cb_execute_action(a);
                    a = (*a).next;
                }
                line = (*line).next;
            }
            if !(*topic).hide_quests.is_null() || !(*topic).unhide_quests.is_null() {
                rs_conversation_cb_show_line(rs_conversation_cb_xstr(468), 1, null_mut());
            }
        };

        if tb_i(BOX_COUNT) == 0 {
            show_lines(this);
            return;
        }

        let talker = rs_conversation_topic_talker(this, topic);
        rs_conversation_cb_show_line((*topic).text, 2, talker);
        let last = (tb_i(BOX_FIRST) + tb_i(BOX_COUNT) - 1) % 64;
        *(tb(BOX_SCROLL_TARGET) as *mut i32) = (*at::<i32>(tb_line(last), LINE_TOP)).wrapping_neg();
        show_lines(this);

        let mut lim = rs_conversation_cb_font_height().wrapping_mul(tb_i(BOX_LINES)).wrapping_sub(tb_i(BOX_TEXT_HEIGHT));
        let st = tb_i(BOX_SCROLL_TARGET);
        lim = if st > lim { st } else { lim };
        *(tb(BOX_SCROLL_TARGET) as *mut i32) = if lim < 0 { lim } else { 0 };
        let mut i = 0;
        while i < tb_i(BOX_COUNT) {
            let idx = (i + tb_i(BOX_FIRST)) % 64;
            let line = tb_line(idx);
            let neg = tb_i(BOX_SCROLL_TARGET).wrapping_neg();
            let top = *at::<i32>(line, LINE_TOP);
            if neg >= top && neg < top.wrapping_add(*at::<i32>(line, LINE_HEIGHT)) {
                if *at::<u32>(line, LINE_TEXT) == 0 {
                    *(tb(BOX_SCROLL_TARGET) as *mut i32) = (*at::<i32>(tb_line((idx + 1) % 64), LINE_TOP)).wrapping_neg();
                }
                return;
            }
            i += 1;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_load_for_level(
        _this: *mut Controller,
        level_name: *const c_char,
        script_name: *const c_char,
    ) -> i32 {
        count(C_LOAD_FOR_LEVEL);
        rs_conversation_cb_empty_function();
        let db = addr_of_mut!(conversation_db);
        rs_conversation_clear(db);
        let slot = rs_conversation_cb_level_script_find_index(cur_level_index, rs_conversation_cb_level_script_name());
        let i = ((cur_level_index * 7 + slot) * 4 + 1) as isize;
        let v = *(addr_of!(conversation_save_table) as *const usize).wrapping_offset(i);
        if v as i32 > 0 {
            return rs_conversation_load(db, level_name, script_name);
        }
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_begin(name: *const c_char, speaker: *mut u8) -> i32 {
        count(C_BEGIN);
        let cur = cur_character;
        if !rs_conversation_cb_ai_is_combat_e_or_sneak_attack(cur) {
            rs_conversation_cb_ai_goals_clear(cur_character);
            rs_conversation_cb_ai_go_idle(cur_character);
        }
        if rs_conversation_cb_has_status(cur_character, 8) {
            rs_conversation_cb_status_effect_update_fx(*at::<i32>(cur_character, CH_HANDLE), 6);
            rs_conversation_cb_status_effect_cure(cur_character, 8, true, false);
        }
        rs_conversation_camera_begin(addr_of_mut!(conversation_active), name, speaker)
    }

    const DELIM: &[u8] = b" \r\n\t\0";

    unsafe fn cmd_topic(available: bool, usage: &[u8]) {
        if calling_a_command_function != 0 {
            rs_conversation_cb_process_command(2); console_stop!();
            // _alloca(strlen(next_arg) + 1): next_arg is char[256], so 256 bytes hold any copy
            let mut buf = [0 as c_char; 257];
            let src = addr_of!(next_arg) as *const c_char;
            let mut i = 0;
            loop {
                let c = *src.add(i);
                buf[i] = c;
                if c == 0 || i >= 255 {
                    break;
                }
                i += 1;
            }
            let speaker_name = strtok(buf.as_mut_ptr(), DELIM.as_ptr() as *const c_char);
            let topic_name = strtok(null_mut(), DELIM.as_ptr() as *const c_char);
            let extra = strtok(null_mut(), DELIM.as_ptr() as *const c_char);
            if speaker_name.is_null() || topic_name.is_null() || !extra.is_null() {
                rs_conversation_cb_print_to_console(usage.as_ptr() as *const c_char);
                return;
            }
            rs_conversation_set_topic_available(addr_of_mut!(conversation_db), speaker_name, topic_name, available);
        }
        if doing_help_for_comand != 0 {
            rs_conversation_cb_print_to_console(usage.as_ptr() as *const c_char);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_cmd_dialogue_make_topic_available() {
        count(C_CMD_AVAILABLE);
        cmd_topic(true, b"Usage: dialogue_make_topic_available person topic\0");
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_cmd_dialogue_make_topic_unavailable() {
        count(C_CMD_UNAVAILABLE);
        cmd_topic(false, b"Usage: dialogue_make_topic_unavailable person topic\0");
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_conversation_cmd_dcamera() {
        count(C_CMD_DCAMERA);
        if calling_a_command_function != 0 {
            rs_conversation_cb_process_command(8); console_stop!();
            if command_argument_int >= 0 && command_argument_int <= 2 {
                *at::<i32>(addr_of_mut!(Summoner_options), OPT_DIALOGUE_CAMERA) = command_argument_int;
            } else {
                doing_help_for_comand = 1;
            }
        }
        if doing_help_for_comand != 0 {
            rs_conversation_cb_print_to_console(
                b"Usage: 0 -- always zoom, 1 -- never zoom, 2 -- zoom only on important characters\0".as_ptr() as *const c_char,
            );
        }
    }
}
