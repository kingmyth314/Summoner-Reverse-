//! ls_common: the counters, the 64-bit record offsets, the C++ globals and the shims (src/rust/notes/ls_common.md).
//! The offsets are the 64-bit player build's (clang x64); engine/rust/ls_common_rust.h asserts the same numbers.

#![allow(dead_code)]

use core::ffi::{c_char, c_int};

// ---- The counters: the 103 ported functions in address order (the glue's fn_names follow it), then events ----
pub const C_CMD_DONT_LOAD_FX: usize = 0;
pub const C_CMD_DO_FRAME_CALLBACK: usize = 1;
pub const C_CMD_EAX_SAVE_PROPS: usize = 2;
pub const C_LEVEL_CHECK_TRIGGERS: usize = 3;
pub const C_LEVEL_TRIGGER_POINT_LEFT_OF_LINE: usize = 4;
pub const C_LEVEL_FIND_PLAYER_STARTS: usize = 5;
pub const C_SCRIPT_PLACE_PARTY_AT_STARTS: usize = 6;
pub const C_LEVEL_SCRIPT_RESTART: usize = 7;
pub const C_LEVEL_SCRIPT_RELOAD: usize = 8;
pub const C_LEVEL_SCRIPT_REPARSE: usize = 9;
pub const C_LEVEL_PARSE_AMBIENT: usize = 10;
pub const C_LEVEL_PARSE_TRIGGER: usize = 11;
pub const C_LEVEL_PARSE_SHOPKEEPER: usize = 12;
pub const C_LEVEL_SCRIPT_INIT: usize = 13;
pub const C_LEVEL_SCRIPT_FRAME: usize = 14;
pub const C_LEVEL_AMBIENT_SOUNDS_FRAME: usize = 15;
pub const C_LEVEL_SCRIPT_ENTRIES_FRAME: usize = 16;
pub const C_SCRIPT_CHARACTER_HAS_PENDING_GOAL: usize = 17;
pub const C_LEVEL_SCRIPT_LEAVE: usize = 18;
pub const C_LEVEL_APPLY_PENDING_CHANGE: usize = 19;
pub const C_SCRIPT_CUTSCENE_DONE: usize = 20;
pub const C_CMD_NO_CUTSCENES: usize = 21;
pub const C_SCRIPT_PLAY_CUTSCENE: usize = 22;
pub const C_LEVEL_TRIGGER_SET_EXIT: usize = 23;
pub const C_LEVEL_TRIGGER_SET_SCRIPT_USE: usize = 24;
pub const C_LEVEL_TRIGGER_SET_EXIT_BY_REFNAME: usize = 25;
pub const C_LEVEL_TRIGGER_SET_SCRIPT_USE_BY_REFNAME: usize = 26;
pub const C_LEVEL_TRIGGER_TRIP: usize = 27;
pub const C_LEVEL_AMBIENT_ADD: usize = 28;
pub const C_LEVEL_AMBIENT_REMOVE: usize = 29;
pub const C_LEVEL_AMBIENT_FIND_AT: usize = 30;
pub const C_LC_ENTRY_ADD: usize = 31;
pub const C_LC_ENTRY_CLEAR: usize = 32;
pub const C_LC_ENTRY_EXISTS: usize = 33;
pub const C_LC_ENTRY_MARK_USED: usize = 34;
pub const C_LC_FIND_BY_NAME: usize = 35;
pub const C_LC_FIND_BY_HASH: usize = 36;
pub const C_SCRIPT_OBJECT_RESUME: usize = 37;
pub const C_SCRIPT_OBJECT_FIND: usize = 38;
pub const C_SCRIPT_OBJECT_FIND_CHARACTER: usize = 39;
pub const C_SCRIPT_OBJECT_SAY: usize = 40;
pub const C_SCRIPT_PARTY_MEMBER_SAY: usize = 41;
pub const C_SCRIPT_PARTY_REMOVE_ITEM: usize = 42;
pub const C_SCRIPT_ELEH_STRIP_PARTY_GEAR: usize = 43;
pub const C_SCRIPT_OBJECT_SET_DISABLED: usize = 44;
pub const C_SCRIPT_NPC_SET_DISABLED: usize = 45;
pub const C_SCRIPT_OBJECT_IS_TYPE5: usize = 46;
pub const C_SCRIPT_OBJECT_RECEIVE_GO: usize = 47;
pub const C_SCRIPT_NPC_SEND_GO: usize = 48;
pub const C_SCRIPT_OBJECT_GOTO_LABEL: usize = 49;
pub const C_SCRIPT_NPC_GOTO_LABEL: usize = 50;
pub const C_SCRIPT_CHECK_NAVPOINT: usize = 51;
pub const C_SCRIPT_OBJECT_NEAR_PLAYER: usize = 52;
pub const C_SCRIPT_PLAYER_NEAR_NAVPOINT: usize = 53;
pub const C_SCRIPT_NPC_NEAR_PLAYER: usize = 54;
pub const C_SCRIPT_OBJECT_IS_DEAD: usize = 55;
pub const C_SCRIPT_OBJECT_DROP_LOOT: usize = 56;
pub const C_SCRIPT_NPC_IS_DEAD: usize = 57;
pub const C_SCRIPT_NPC_DROP_LOOT: usize = 58;
pub const C_SCRIPT_OBJECT_TALK: usize = 59;
pub const C_SCRIPT_NPC_TALK: usize = 60;
pub const C_SCRIPT_GUARD_SEES_PLAYER: usize = 61;
pub const C_LEVEL_SHOPKEEPER_FIND: usize = 62;
pub const C_PARTY_COUNT_ITEM_BY_NAME: usize = 63;
pub const C_SCRIPT_PLAYER_HAS_EQUIPPED: usize = 64;
pub const C_SCRIPT_PARTY_ACQUIRE_ITEM: usize = 65;
pub const C_SCRIPT_PARTY_GAIN_XP: usize = 66;
pub const C_SCRIPT_TOPIC_TOGGLE_BY_ITEM: usize = 67;
pub const C_SCRIPT_TOPIC_TOGGLE_BY_ITEM_INV: usize = 68;
pub const C_PARTY_SET_LEVEL: usize = 69;
pub const C_SCRIPT_AVOID_SPLINE_FIND_FREE: usize = 70;
pub const C_SCRIPT_AVOID_SPLINES_RESET: usize = 71;
pub const C_SCRIPT_AVOID_SPLINE_IN_USE: usize = 72;
pub const C_SCRIPT_ALLOC_AVOID_SPLINE: usize = 73;
pub const C_SCRIPT_FREE_AVOID_SPLINE: usize = 74;
pub const C_STR_COPY_APPEND_32: usize = 75;
pub const C_FILENAME_HAS_CSCRIPT_SUFFIX: usize = 76;
pub const C_SCRIPT_OBJECT_SPAWN_AT_NAVPOINT: usize = 77;
pub const C_SCRIPT_PARSE_NAVPOINT: usize = 78;
pub const C_SCRIPT_PARSE_NAVPOINTS: usize = 79;
pub const C_SCRIPT_PARSE_OBJECTS: usize = 80;
pub const C_SCRIPT_OBJECT_COPY_FROM_TEMPLATE: usize = 81;
pub const C_NAVPOINT_FIND: usize = 82;
pub const C_NAVPOINT_GET_POSITION: usize = 83;
pub const C_SCRIPT_ACTION_WALK_TO: usize = 84;
pub const C_SCRIPT_ACTION_WAIT_AT: usize = 85;
pub const C_SCRIPT_ACTION_DO_STATE: usize = 86;
pub const C_SCRIPT_ACTION_PLAY_ACTION: usize = 87;
pub const C_SCRIPT_ACTION_DIE: usize = 88;
pub const C_SCRIPT_ACTION_GOTO: usize = 89;
pub const C_SCRIPT_ACTION_WANDER: usize = 90;
pub const C_SCRIPT_ACTION_FOLLOW: usize = 91;
pub const C_SCRIPT_ACTION_COMBAT_MODE: usize = 92;
pub const C_SCRIPT_ACTION_REPLACE_WEAPON: usize = 93;
pub const C_SCRIPT_ACTION_REPLACE_ARMOR: usize = 94;
pub const C_SCRIPT_ENTRY_START: usize = 95;
pub const C_SCRIPT_ENTRY_ADVANCE: usize = 96;
pub const C_SCRIPT_ENTRY_CHECK_DONE: usize = 97;
pub const C_SCRIPT_OBJECT_NEAR_PLAYER_DIST: usize = 98;
pub const C_SCRIPT_NAVPOINT_NEAR_PLAYER_DIST: usize = 99;
pub const C_SCRIPT_CHECK_VISIT_COUNT: usize = 100;
pub const C_SCRIPT_ENTRY_JUMP_TO_SEQUENCE: usize = 101;
pub const C_SCRIPT_BUILD_AVOID_SPLINE: usize = 102;
pub const C_FN_COUNT: usize = 103;
/// level_find_player_starts' final test read level_player_starts[4] (8 bytes at level_info +0x88: entry_point and
/// the next int) because the plain "$playerNN" markers were used (no error ever fires; NOTES).
pub const C_EV_PLAYER_STARTS_4: usize = 103;
/// lc_entry_add appended at 50 or more (no bound in the original).
pub const C_EV_LC_OVER: usize = 104;
/// lc_find_by_hash: level_script_name + object name longer than the 0x44-byte buffer (the C++ overruns it; the Rust
/// formats into a large buffer).
pub const C_EV_LC_HASH_LONG: usize = 105;
/// A cutscene_saved_equipment record at index 16 or more (no bound in the original).
pub const C_EV_SAVED_EQUIP_OVER: usize = 106;
/// item_types[-1] read: replace_armor with "(none)" and armour worn; script_party_remove_item of an unknown name.
pub const C_EV_ITEM_TYPE_NEG: usize = 107;
/// script_object_receive_go with cur_action -1: the original tests actions[-1] (the bytes before actions[0]).
pub const C_EV_ACTION_NEG: usize = 108;
/// script_parse_objects with +No create: the never-written `trigger` buffer copied into the object (settled to "").
pub const C_EV_TRIGGER_UNSET: usize = 109;
/// party_set_level with skill points left and no progression entries (the C++ divides by zero).
pub const C_EV_PROGRESSION_ZERO: usize = 110;
/// A table written past its size: level_triggers (32), level_shopkeepers (15), level_shop_items (1000), navpoints
/// (750), a script object's actions (54), script_objects (200) or cutscene_script_objects.
pub const C_EV_TABLE_OVER: usize = 111;
/// script_object_spawn_at_navpoint with a missing start navpoint: the never-written position and orientation (settled
/// to zeros here and in the C++ under RUST_LS_COMMON / SETTLE_UNINIT).
pub const C_EV_SPAWN_NO_NAVPOINT: usize = 112;
pub const C_COUNT: usize = 113;
rs_counters!(rs_ls_common_counters, LsCommonCounters, C_COUNT);
#[inline(always)]
pub unsafe fn cnt(i: usize) {
    count(i)
}

// ---- 64-bit record offsets (engine/rust/ls_common_rust.h asserts them) ----
pub const OBJ_NEXT: usize = 0x8;
pub const OBJ_TYPE: usize = 0x18;
pub const OBJ_POS: usize = 0x1c;
pub const OBJ_LAST_POS: usize = 0x28;
pub const OBJ_START_NAVPOINT: usize = 0x40;
pub const OBJ_ORIENT: usize = 0x48;
pub const OBJ_HANDLE: usize = 0x90;
pub const OBJ_OBJ_FLAGS: usize = 0x94;
pub const CH_NAME: usize = 0x308;
pub const CH_INSTANCE: usize = 0x328;
pub const CH_LIVE_NEXT: usize = 0x330;
pub const CH_FLAGS: usize = 0x340;
pub const CH_AI: usize = 0x348;
pub const CH_BASE_MAX_HP: usize = 0x658;
pub const CH_HP: usize = 0x65c;
pub const CH_BASE_MAX_AP: usize = 0x660;
pub const CH_AP: usize = 0x662;
pub const CH_LEVEL: usize = 0x664;
pub const CH_XP: usize = 0x668;
pub const CH_FRAMETIME: usize = 0x674;
pub const CH_SKILL: usize = 0x678;
pub const CH_LAYER: usize = 0x6f0;
pub const CH_CUTSCENE_OBJECT: usize = 0x744;
pub const CH_SCRIPT_OBJECT: usize = 0x748;
pub const CH_INFO: usize = 0x788;
pub const CH_PROP_TAG: usize = 0x790;
pub const CH_DEFAULT_PROP_TAG: usize = 0x794;
pub const CH_EQUIPMENT: usize = 0x7c8;
pub const CH_LIGHT_LEVEL: usize = 0x81c;
pub const CH_LOCO_ANIMS: usize = 0x610;
pub const AI_FLAGS: usize = 0x58;
pub const AI_TARGET: usize = 0x68;
pub const AI_GOALS: usize = 0x98;
pub const AI_GROUP: usize = 0x1c8;
pub const AI_PERCEPTION_TIMER: usize = 0x22c;
pub const AI_GOAL_SIZE: usize = 0x38;
pub const GOAL_FLAGS: usize = 0x4;
pub const GOAL_PATH: usize = 0x30;
pub const PL_NEXT: usize = 0x0;
pub const PL_HANDLE: usize = 0x14;
pub const PL_NUM_PROGRESSION: usize = 0x30;
pub const PL_PROGRESSION: usize = 0x38;
pub const PL_SKILL_POINTS: usize = 0x194;
pub const PL_SKILL_CAP: usize = 0x198;
pub const SP_SIZE: usize = 0xc;
pub const SP_SKILL: usize = 0x0;
pub const SP_LEVEL: usize = 0x4;
pub const CI_NAME: usize = 0x0;
pub const CI_SPECIES: usize = 0x20;
pub const CI_MAX_HP: usize = 0x34;
pub const CI_HP: usize = 0x36;
pub const CI_MAX_AP: usize = 0x38;
pub const CI_AP: usize = 0x3a;
pub const CI_LEVEL: usize = 0x40;
pub const CI_TEAM: usize = 0xe0;
pub const CI_SIZE: usize = 0xe4;
pub const CI_SKILL: usize = 0xe8;
pub const CI_FOV_RANGE: usize = 0x2c0;
pub const CI_DETECTION_RANGE: usize = 0x2c4;
pub const CI_SIZEOF: usize = 0x488;
pub const IT_SIZEOF: usize = 0x148;
pub const IT_NAME: usize = 0x0;
pub const IT_VALUE: usize = 0x28;
pub const IT_SLOT: usize = 0x2c;
pub const II_TYPE: usize = 0x8;
pub const PIE_SIZE: usize = 0x10;
pub const PIE_COUNT: usize = 0x0;
pub const PIE_ITEM: usize = 0x8;
pub const SA_SIZE: usize = 0x20;
pub const SA_TYPE: usize = 0x0;
pub const SA_NAV: usize = 0x8;
/// A 32-bit pointer field (`const char *PTR32 text`, `__ptr32 __uptr`: zero-extended).
pub const SA_TEXT: usize = 0x10;
pub const SA_ARG0C: usize = 0x14;
pub const SA_ARG10: usize = 0x18;
pub const SA_FLAG14: usize = 0x1c;
pub const SO_SIZE: usize = 0x708;
pub const SO_END_MODE: usize = 0x0;
pub const SO_ACTIONS: usize = 0x8;
pub const SO_PATH: usize = 0x6c8;
pub const SO_TIMER: usize = 0x6d0;
pub const SO_NUM_ACTIONS: usize = 0x6d4;
pub const SO_CUR_ACTION: usize = 0x6d8;
pub const SO_HANDLE: usize = 0x6dc;
pub const SO_SUSPENDED: usize = 0x6e0;
pub const SO_HIDDEN: usize = 0x6e1;
pub const SO_TRIGGER_LEVEL: usize = 0x6e4;
pub const SO_TRIGGER: usize = 0x6e8;
pub const NP_SIZE: usize = 0x30;
pub const NP_NAME: usize = 0x0;
pub const NP_HEADING: usize = 0x10;
pub const NP_POS: usize = 0x14;
pub const NP_LAYER: usize = 0x20;
pub const NP_GROUND_HEIGHT: usize = 0x24;
pub const NP_TYPE: usize = 0x28;
pub const NP_LEVEL_ITEM: usize = 0x2c;
pub const LT_SIZE: usize = 0x70;
pub const LT_NAME: usize = 0x0;
pub const LT_SCRIPT: usize = 0x20;
pub const LT_REF_NAME: usize = 0x28;
pub const LT_ID: usize = 0x4c;
pub const LT_TYPE: usize = 0x50;
pub const LT_INDEX: usize = 0x54;
pub const LT_FLAGS: usize = 0x58;
pub const LT_PLANE: usize = 0x5c;
pub const LT_PATH: usize = 0x60;
pub const LT_RADIUS: usize = 0x68;
pub const NPATH_POINTS: usize = 0x10;
pub const LC_SIZE: usize = 0x110;
pub const LC_OBJECT: usize = 0x0;
pub const LC_NAME: usize = 0x8;
pub const LC_FLAGS: usize = 0x108;
pub const LC_GOLD: usize = 0x10c;
pub const LOBJ_SIZE: usize = 0x90;
pub const LOBJ_NAME: usize = 0x0;
pub const LOBJ_POS: usize = 0x28;
pub const LOBJ_ORIENT: usize = 0x34;
pub const DOOR_SIZE: usize = 0x98;
pub const DOOR_LOBJ_INDEX: usize = 0x0;
pub const DOOR_CLOSED_POS: usize = 0xc;
pub const DOOR_CLOSED_ORIENT: usize = 0x18;
pub const DOOR_STATE: usize = 0x54;
pub const LA_SIZE: usize = 0x10;
pub const LA_EMITTER: usize = 0x0;
pub const LA_POS: usize = 0x4;
pub const LE_SIZE: usize = 0x28;
pub const LE_HANDLE: usize = 0x20;
pub const LE_FLAG: usize = 0x24;
pub const SK_SIZE: usize = 0x28;
pub const SK_NAME: usize = 0x0;
pub const SK_NUM_SELL: usize = 0x8;
pub const SK_SELL: usize = 0x10;
pub const SK_NUM_BUY: usize = 0x18;
pub const SK_BUY: usize = 0x20;
pub const SHI_SIZE: usize = 0x8;
pub const LI_SIZE: usize = 0x80;
pub const LI_NAME: usize = 0x0;
pub const LI_TYPE: usize = 0x40;
pub const LI_COUNT: usize = 0x48;
pub const LI_NAVPOINT: usize = 0x50;
pub const SAS_SIZE: usize = 0x8;
pub const ASD_SIZE: usize = 0xc4;
pub const ASD_CELL_X: usize = 0x4;
pub const ASD_CELL_Y: usize = 0x24;
pub const ASD_P0: usize = 0x44;
pub const ASD_P1: usize = 0x84;
pub const CSI_SIZE: usize = 0x18;
pub const CSI_C: usize = 0x0;
pub const CSI_ITEM: usize = 0x8;
pub const CSI_SLOT: usize = 0x10;
pub const LIB_PLAYER_STARTS: usize = 0x68;
pub const LIB_ENTRY_POINT: usize = 0x88;
pub const LIB_FILENAME: usize = 0x0;
pub const LIB_SCRIPT_NAME: usize = 0x20;
pub const LIB_PREV_FILENAME: usize = 0x40;
pub const LIB_SESSION_TIME: usize = 0x60;
pub const AP_POS: usize = 0x0;
pub const AP_LAYER: usize = 0xc;
pub const AP_FLAGS: usize = 0x20;
pub const AP_NEXT: usize = 0x28;
pub const MV_ACTION: usize = 0x0;
pub const MV_ANIM: usize = 0x10;
pub const MV_ID: usize = 0x1c;
pub const IO_LEVEL_ITEM: usize = 0xb4;

pub const MAX_SCRIPT_AVOID_SPLINES: i32 = 10;
pub const MAX_LEVEL_TRIGGERS: i32 = 32;
pub const MAX_SKILLS: usize = 0x54;
pub const NUM_SCRIPT_ACTIONS: c_int = 0x21;
pub const NUM_LOCO_ANIMS: c_int = 18;

pub const GF_SINGLE_PLAYER: i32 = 0x1;
pub const GF_MULTIPLAYER: i32 = 0x2;
pub const GF_CUTSCENE: i32 = 0x20;
pub const GF_SOLO_MODE: i32 = 0x1000;
pub const CF_HIDDEN: u32 = 0x8;
pub const CF_DEAD: u32 = 0x80;
pub const CF_SUMMON: u32 = 0x100;
pub const LEVEL_TRIGGER_ON: u32 = 0x1;
pub const LEVEL_TRIGGER_SCRIPT_USE: u32 = 0x2;
pub const LEVEL_TRIGGER_MULTI: u32 = 0x4;
pub const LEVEL_TRIGGER_TRIPPED: u32 = 0x8000_0000;
pub const ARG_NONE: u32 = 0x01;
pub const ARG_TRUE: u32 = 0x40;
pub const ARG_FALSE: u32 = 0x80;
pub const AI_GOAL_FOLLOW: c_int = 2;
pub const AI_GOAL_SWITCH_COMBAT: c_int = 6;
pub const AI_GOAL_GOTO_NAVPOINT: c_int = 12;
pub const AI_GOAL_WANDER: c_int = 13;
pub const AI_NO_SPELL: c_int = 0x6c;
pub const OBJ_TYPE_ITEM: i32 = 3;

// Script action types (script_internal.h / level_scripts.h).
pub const SA_WALK_TO: i32 = 0x00;
pub const SA_RUN_TO: i32 = 0x01;
pub const SA_MOVE_THROUGH: i32 = 0x02;
pub const SA_WAIT_AT: i32 = 0x03;
pub const SA_WANDER: i32 = 0x04;
pub const SA_WANDER_FOR: i32 = 0x05;
pub const SA_DO_STATE: i32 = 0x06;
pub const SA_PLAY_ACTION: i32 = 0x07;
pub const SA_PLAY_MVF: i32 = 0x08;
pub const SA_PLAY_EFFECT: i32 = 0x09;
pub const SA_TURN_HOSTILE: i32 = 0x0a;
pub const SA_WAIT_GO: i32 = 0x0b;
pub const SA_SAY: i32 = 0x0c;
pub const SA_DIE: i32 = 0x0d;
pub const SA_LABEL: i32 = 0x0e;
pub const SA_GOTO: i32 = 0x0f;
pub const SA_NO_BLOCK: i32 = 0x10;
pub const SA_TRIGGER: i32 = 0x11;
pub const SA_TRIGGER_NAV: i32 = 0x12;
pub const SA_TRIGGER_VISIT: i32 = 0x13;
pub const SA_TELEPORT_TO: i32 = 0x14;
pub const SA_PASS_GO: i32 = 0x15;
pub const SA_SHOW_HIDE: i32 = 0x16;
pub const SA_SYNCH: i32 = 0x17;
pub const SA_SYNCH_TELEPORT: i32 = 0x18;
pub const SA_FOLLOW: i32 = 0x19;
pub const SA_COMBAT_MODE: i32 = 0x1a;
pub const SA_MOUNT_ANIM: i32 = 0x1b;
pub const SA_DISMOUNT_ANIM: i32 = 0x1c;
pub const SA_REPLACE_WEAPON: i32 = 0x1d;
pub const SA_GUARD_SPLINE: i32 = 0x1e;
pub const SA_REPLACE_ARMOR: i32 = 0x1f;
pub const SA_ONE_HAND: i32 = 0x20;

pub const NAVPOINT_TYPE_LEVEL: i32 = 0;
pub const NAVPOINT_TYPE_CUTSCENE: i32 = 1;
pub const NAVPOINT_TYPE_CAMERA: i32 = 2;
pub const NAVPOINT_TYPE_AMBIENT: i32 = 3;

// ---- Raw access ----
pub type P = *mut u8;

#[inline(always)]
pub unsafe fn rd<T: Copy>(p: *const u8, off: usize) -> T {
    core::ptr::read_unaligned(p.wrapping_add(off) as *const T)
}
#[inline(always)]
pub unsafe fn wr<T>(p: *mut u8, off: usize, v: T) {
    core::ptr::write_unaligned(p.wrapping_add(off) as *mut T, v)
}
#[inline(always)]
pub unsafe fn rp(p: *const u8, off: usize) -> P {
    rd::<P>(p, off)
}
#[inline(always)]
pub fn at(p: *const u8, off: usize) -> P {
    p.wrapping_add(off) as P
}
/// Element `i` of an array of records of `size` bytes at `base` (wrapping: no index check, as the C++).
#[inline(always)]
pub fn elem(base: *const u8, i: i64, size: usize) -> P {
    base.wrapping_offset((i as isize).wrapping_mul(size as isize)) as P
}

pub use super::V3;
impl V3 {
    pub const fn new(x: f32, y: f32, z: f32) -> V3 {
        V3 { x, y, z }
    }
    /// `a - b` through vector3's inline operator: each component rounded to float (the constructor's argument).
    #[inline(always)]
    pub fn sub(self, b: V3) -> V3 {
        V3::new(self.x - b.x, self.y - b.y, self.z - b.z)
    }
    #[inline(always)]
    pub fn add(self, b: V3) -> V3 {
        V3::new(self.x + b.x, self.y + b.y, self.z + b.z)
    }
    #[inline(always)]
    pub fn scale(self, s: f32) -> V3 {
        V3::new(self.x * s, self.y * s, self.z * s)
    }
    /// vector3::len_sq: the sum in double, rounded to float at the return.
    #[inline(always)]
    pub fn len_sq(self) -> f32 {
        crate::ls_common::maths::len_sq(self.x, self.y, self.z)
    }
    /// vector3::len: `(double)(float)sqrt(x * x + y * y + z * z)` returned as float.
    #[inline(always)]
    pub fn len(self) -> f32 {
        crate::ls_common::maths::len(self.x, self.y, self.z)
    }
    /// vector3::dot: `x * v.x + y * v.y + z * v.z` in double, rounded at the return.
    #[inline(always)]
    pub fn dot(self, v: V3) -> f32 {
        crate::ls_common::maths::dot(self, v)
    }
    /// vector3::operator== (exact compare).
    #[inline(always)]
    pub fn same(self, v: V3) -> bool {
        self.x == v.x && self.y == v.y && self.z == v.z
    }
}
#[inline(always)]
pub unsafe fn rv3(p: *const u8, off: usize) -> V3 {
    rd::<V3>(p, off)
}
#[inline(always)]
pub unsafe fn wv3(p: *mut u8, off: usize, v: V3) {
    wr::<V3>(p, off, v)
}

/// A matrix (3 x 3 floats, rows r / u / f; 0x24 bytes).
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct M3 {
    pub m: [f32; 9],
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}
/// pf_edge (seg2d's two pointers, then flags, door, pad, search_id; 0x18 bytes in the 64-bit build).
#[repr(C)]
pub struct PfEdge {
    pub a: *mut V2,
    pub b: *mut V2,
    pub flags: u16,
    pub door: u8,
    pub pad: u8,
    pub search_id: i32,
}
/// seg2d (two pointers, 0x10 bytes).
#[repr(C)]
pub struct Seg2d {
    pub a: *mut V2,
    pub b: *mut V2,
}
/// lobj_ray (0x4c bytes); the constructor sets min_radius to 0.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LobjRay {
    pub start: V3,
    pub dir: V3,
    pub unk18: f32,
    pub flags: i32,
    pub require_flags: u32,
    pub exclude_flags: u32,
    pub unk28: i32,
    pub unk2c: u32,
    pub min_radius: f32,
    pub local_start: V3,
    pub local_dir: V3,
}
/// lobj_hit (0x2c bytes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LobjHit {
    pub num_hits: i32,
    pub t: f32,
    pub pos: V3,
    pub normal: V3,
    pub unk20: i32,
    pub face: i32,
    pub unk28: u32,
}
/// avoid_spline_def (0xc4 bytes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AvoidSplineDef {
    pub count: i32,
    pub cell_x: [i32; 8],
    pub cell_y: [i32; 8],
    pub p0: [V2; 8],
    pub p1: [V2; 8],
}
const _: () = assert!(core::mem::size_of::<PfEdge>() == 0x18 && core::mem::size_of::<Seg2d>() == 0x10);
const _: () = assert!(core::mem::size_of::<LobjRay>() == 0x4c && core::mem::size_of::<LobjHit>() == 0x2c);
const _: () = assert!(core::mem::size_of::<AvoidSplineDef>() == 0xc4 && core::mem::size_of::<M3>() == 0x24);
const _: () = assert!(core::mem::offset_of!(LobjRay, min_radius) == 0x30 && core::mem::offset_of!(LobjHit, face) == 0x24);
const _: () = assert!(core::mem::offset_of!(AvoidSplineDef, p0) == 0x44 && core::mem::offset_of!(AvoidSplineDef, p1) == 0x84);

pub type Hook = Option<unsafe extern "C" fn()>;

// ---- The C++ data (plain names; Itanium does not mangle globals) ----
extern "C" {
    pub static mut level_triggers: u8;
    pub static mut level_trigger_count: i32;
    pub static mut level_exit_trigger: *mut c_char;
    pub static mut level_pending_exit_name: *const c_char;
    pub static mut level_exit_trigger_index: i32;
    pub static mut level_exit_block_flags: u32;
    pub static mut game_frozen: u8;
    pub static mut level_exit_return_pos: V3;
    pub static mut level_is_town: u8;
    pub static mut cur_level_index: i32;
    pub static mut level_info: u8;
    pub static mut US_open_demo: u8;
    pub static mut cur_character: P;
    pub static mut game_flags: i32;
    pub static mut party_list: u8;
    pub static mut player_list_other: u8;
    pub static mut living_list: u8;
    pub static mut obj_active_list: u8;
    pub static mut lc_entries: u8;
    pub static mut lc_entry_count: i32;
    pub static mut level_ambients: u8;
    pub static mut level_ambient_count: i32;
    pub static mut level_effects: u8;
    pub static mut level_effect_count: i32;
    pub static mut level_music: i32;
    pub static mut level_music_stop_timer: u8;
    pub static mut level_script_init_fn: Hook;
    pub static mut level_script_frame_fn: Hook;
    pub static mut level_script_leave_fn: Hook;
    pub static mut cutscene_done_callback: Hook;
    pub static mut cutscene_saved_frame_fn: Hook;
    pub static mut script_avoid_splines: u8;
    pub static mut level_script_restarting: u8;
    pub static mut Dont_load_fx: u8;
    pub static mut No_cutscenes: u8;
    pub static mut Do_frame_callback: u8;
    pub static mut script_objects: u8;
    pub static mut script_object_count: i32;
    pub static mut cutscene_script_objects: u8;
    pub static mut cutscene_script_object_count: i32;
    pub static mut navpoints: u8;
    pub static mut navpoint_count: i32;
    pub static mut cutscene_navpoints: u8;
    pub static mut cutscene_navpoint_count: i32;
    pub static mut cutscene_saved_equipment: u8;
    pub static mut cutscene_saved_equipment_count: i32;
    pub static mut item_types: u8;
    pub static mut party_inventory: u8;
    pub static mut char_infos: u8;
    pub static mut script_ambients_dirty: u8;
    pub static mut script_level_items_dirty: u8;
    pub static mut level_shopkeepers: u8;
    pub static mut level_shopkeeper_count: i32;
    pub static mut level_shop_items: u8;
    pub static mut level_shop_item_count: i32;
    pub static mut level_unk_2490c78: i32;
    pub static mut level_items: u8;
    pub static mut level_item_count: i32;
    pub static mut string_buffer: u8;
    pub static mut calling_a_command_function: i32;
    pub static mut doing_help_for_comand: i32;
    pub static mut checking_status_for_command: i32;
    pub static mut arg_type: u32;
    pub static mut path_internal_copy: i32;
    pub static mut reported_frametime: f32;
    pub static mut Max_skills: u8;
    pub static mut player_input: [u32; 3];
    pub static mut script_action_names: [*const c_char; 0x21];
    pub static mut script_navpoint_type_names: [*const c_char; 4];
    pub static mut level_trigger_type_names: [*const c_char; 2];
    pub static mut level_trigger_id_names: [*const c_char; 3];
    pub static mut team_names: [*const c_char; 4];
    pub static mut locomotion_anim_names: [*const c_char; 18];
    pub static mut conversation_save_table: [*mut u8; 357 * 4];
}

// ---- The C runtime (called directly, as the C++ does) ----
extern "C" {
    pub fn sprintf(buf: *mut c_char, fmt: *const c_char, ...) -> c_int;
    pub fn printf(fmt: *const c_char, ...) -> c_int;
    pub fn sscanf(s: *const c_char, fmt: *const c_char, ...) -> c_int;
    pub fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
    pub fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
    pub fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    pub fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    pub fn strcat(d: *mut c_char, s: *const c_char) -> *mut c_char;
    pub fn strncpy(d: *mut c_char, s: *const c_char, n: usize) -> *mut c_char;
    pub fn strncat(d: *mut c_char, s: *const c_char, n: usize) -> *mut c_char;
    pub fn strlen(s: *const c_char) -> usize;
}

// ---- The shims (modern/rust_ls_common.cpp; one per call the C++ bodies make into other code) ----
extern "C" {
    // console, files, errors
    pub fn rs_ls_common_cb_process_command(types: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_engine_misc_print_to_console")]
    pub fn rs_ls_common_cb_print_to_console(text: *const c_char, flags: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_vfile_file_make_path")]
    pub fn rs_ls_common_cb_file_make_path(path: c_int, name: *const c_char, out: *mut c_char);
    pub fn rs_ls_common_cb_eax_save_props(path: *const c_char) -> bool;
    pub fn rs_ls_common_cb_vsdk_error(file: c_int, line: c_int, text: *const c_char);
    pub fn rs_ls_common_cb_xstr(id: c_int) -> *const c_char;
    // objects and characters
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_living_from_handle")]
    pub fn rs_ls_common_cb_living_from_handle(h: c_int) -> P;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_obj_from_handle")]
    pub fn rs_ls_common_cb_obj_from_handle(h: c_int) -> P;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_obj_is_dead_type")]
    pub fn rs_ls_common_cb_obj_is_dead_type(o: P) -> bool;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_obj_is_living")]
    pub fn rs_ls_common_cb_obj_is_living(o: P) -> bool;
    pub fn rs_ls_common_cb_obj_deinit(o: P);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_records_get_name")]
    pub fn rs_ls_common_cb_get_name(c: P) -> *const c_char;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_records_say")]
    pub fn rs_ls_common_cb_say(c: P, text: *const c_char, time: f32);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_ai_is_mode")]
    pub fn rs_ls_common_cb_ai_is_mode(c: P, mode: c_int, sub: c_int) -> bool;
    pub fn rs_ls_common_cb_ai_has_goal_without_flag20(c: P) -> bool;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_motion_ai_suspended")]
    pub fn rs_ls_common_cb_ai_suspended(c: P) -> bool;
    pub fn rs_ls_common_cb_ai_reset(c: P);
    pub fn rs_ls_common_cb_ai_goal_find(c: P, a: c_int, ty: c_int, b: c_int, d: c_int, e: c_int, pos: *const V3, layer: c_int, spell: c_int) -> c_int;
    pub fn rs_ls_common_cb_ai_goal_remove(c: P, g: c_int);
    pub fn rs_ls_common_cb_ai_goal_add(c: P, ty: c_int, prio: c_int, flags: c_int, target: c_int, pos: *const V3, layer: c_int, spell: c_int, f: f32) -> c_int;
    pub fn rs_ls_common_cb_ai_add_move_to(c: P, goal: *mut V3, layer: c_int, walk: bool, prio: c_int) -> c_int;
    pub fn rs_ls_common_cb_ai_add_move_to_timed(c: P, pos: *mut V3, layer: c_int, t: f32, walk: bool, prio: c_int) -> c_int;
    pub fn rs_ls_common_cb_ai_set_combat_mode_goal(c: P, on: bool, prio: c_int) -> c_int;
    pub fn rs_ls_common_cb_ai_goals_remove_unmarked(c: P);
    pub fn rs_ls_common_cb_ai_go_idle(c: P);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_ai_group_create")]
    pub fn rs_ls_common_cb_ai_group_create(c: P);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_ai_group_add_member")]
    pub fn rs_ls_common_cb_ai_group_add_member(group: P, c: P);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_ai_group_remove_member")]
    pub fn rs_ls_common_cb_ai_group_remove_member(c: P);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_motion_place_at_party_start")]
    pub fn rs_ls_common_cb_place_at_party_start(c: P, slot: c_int);
    pub fn rs_ls_common_cb_camera_reset_to_player(a: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_character_is_serpent_part")]
    pub fn rs_ls_common_cb_character_is_serpent_part(c: P) -> bool;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_matrix_set_from_angles")]
    pub fn rs_ls_common_cb_matrix_set_from_angles(m: P, p: f32, b: f32, h: f32);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_matrix_extract_angles")]
    pub fn rs_ls_common_cb_matrix_extract_angles(m: *const M3, p: *mut f32, b: *mut f32, h: *mut f32);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_matrix_set_from_forward_up")]
    pub fn rs_ls_common_cb_matrix_set_from_forward_up(m: *mut M3, f: *const V3, u: *const V3);
    pub fn rs_ls_common_cb_anim_reset(c: P);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_records_scale_stats")]
    pub fn rs_ls_common_cb_scale_stats_to_level(c: P);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_records_add_xp")]
    pub fn rs_ls_common_cb_add_xp(c: P, xp: c_int, a: bool, b: bool);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_records_set_alt_texture")]
    pub fn rs_ls_common_cb_set_armour_alt_texture(c: P, on: bool, b: bool);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_records_set_flag")]
    pub fn rs_ls_common_cb_set_flag_2_4(c: P, v: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_records_clear_flag")]
    pub fn rs_ls_common_cb_clear_flag_2_4(c: P);
    pub fn rs_ls_common_cb_set_ai_active(c: P, on: bool);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_records_monster_drop_loot")]
    pub fn rs_ls_common_cb_monster_drop_loot(c: P);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_harm_has_status")]
    pub fn rs_ls_common_cb_has_status(c: P, s: c_int) -> bool;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_harm_status_value")]
    pub fn rs_ls_common_cb_status_value(c: P, s: c_int) -> f32;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_motion_size_height")]
    pub fn rs_ls_common_cb_size_height(c: P) -> f32;
    pub fn rs_ls_common_cb_walk_to_point(c: P, pos: *const V3, prio: c_int);
    pub fn rs_ls_common_cb_set_state_weight(c: P, anim: c_int, w: f32);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_motion_play_move")]
    pub fn rs_ls_common_cb_play_move(c: P, m: P, speed: f32, a: bool, b: bool, hold: bool);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_motion_find_ground")]
    pub fn rs_ls_common_cb_find_ground(c: P);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_harm_kill")]
    pub fn rs_ls_common_cb_kill(c: P, id: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_harm_resurrect")]
    pub fn rs_ls_common_cb_resurrect(c: P);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_records_set_team")]
    pub fn rs_ls_common_cb_set_team(c: P, team: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_char_records_set_name")]
    pub fn rs_ls_common_cb_set_name(c: P, name: *const c_char);
    pub fn rs_ls_common_cb_get_anim_time_left(c: P, anim: c_int) -> f32;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_living_entity_create")]
    pub fn rs_ls_common_cb_living_entity_create(ty: c_int, ci: c_int, pos: *const V3, m: *const M3, a: bool, layer: c_int, level: c_int, b: c_int, d: bool) -> P;
    pub fn rs_ls_common_cb_species_is_boss(s: c_int) -> c_int;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_characterinfo_species_is_hero")]
    pub fn rs_ls_common_cb_species_is_hero(s: c_int) -> c_int;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_characterinfo_charinfo_find_by_name")]
    pub fn rs_ls_common_cb_charinfo_find_by_name(name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_characterinfo_charinfo_find_move")]
    pub fn rs_ls_common_cb_charinfo_find_move(info: P, a: c_int, n: c_int, b: bool) -> P;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_characterinfo_charinfo_find_move_any")]
    pub fn rs_ls_common_cb_charinfo_find_move_any(info: P, id: c_int, b: bool) -> P;
    pub fn rs_ls_common_cb_charinfo_load_script_anim(info: P, text: *const c_char, path: c_int) -> c_int;
    pub fn rs_ls_common_cb_cutscene_path_id() -> c_int;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_boss_set_ride_anims")]
    pub fn rs_ls_common_cb_boss_set_ride_anims(c: P);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_boss_set_foot_anims")]
    pub fn rs_ls_common_cb_boss_set_foot_anims(c: P);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_boss_script_hook_stub")]
    pub fn rs_ls_common_cb_boss_script_hook_stub(c: P);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_boss_dismount_dispatch")]
    pub fn rs_ls_common_cb_boss_dismount_dispatch(c: P);
    // items and the party
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_item_type_find")]
    pub fn rs_ls_common_cb_item_type_find(name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_item_create_by_name")]
    pub fn rs_ls_common_cb_item_create_by_name(name: *const c_char) -> P;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_item_create")]
    pub fn rs_ls_common_cb_item_create(ty: c_int) -> P;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_item_create_weapon")]
    pub fn rs_ls_common_cb_item_create_weapon(ty: c_int) -> P;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_item_free")]
    pub fn rs_ls_common_cb_item_free(it: P);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_item_is_identified")]
    pub fn rs_ls_common_cb_item_is_identified(it: P) -> bool;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_character_has_equipped_type")]
    pub fn rs_ls_common_cb_character_has_equipped_type(c: P, ty: P) -> bool;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_character_equip_item")]
    pub fn rs_ls_common_cb_character_equip_item(o1: *mut P, o2: *mut P, c: P, slot: c_int, it: P);
    pub fn rs_ls_common_cb_character_unequip_slot(c: P, slot: c_int, a: c_int) -> P;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_party_inventory_find_type")]
    pub fn rs_ls_common_cb_party_inventory_find_type(ty: P) -> c_int;
    pub fn rs_ls_common_cb_party_inventory_remove(slot: c_int, a: c_int, b: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_party_inventory_add_item")]
    pub fn rs_ls_common_cb_party_inventory_add_item(it: P, a: c_int, b: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_party_inventory_add_by_name")]
    pub fn rs_ls_common_cb_party_inventory_add_by_name(name: *const c_char, count: c_int, a: c_int, b: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_localize_item_name")]
    pub fn rs_ls_common_cb_localize_item_name(name: *const c_char) -> *const c_char;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_ui_core_hud_show_message")]
    pub fn rs_ls_common_cb_hud_show_message(text: *const c_char);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_gameplay_xp_for_level")]
    pub fn rs_ls_common_cb_xp_for_level(level: c_int) -> c_int;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_shop_inventory_sort")]
    pub fn rs_ls_common_cb_shop_inventory_sort(items: P, n: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_game_misc_containers_free_all")]
    pub fn rs_ls_common_cb_containers_free_all();
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_game_misc_containers_reset")]
    pub fn rs_ls_common_cb_containers_reset();
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_level_item_spawn")]
    pub fn rs_ls_common_cb_level_item_spawn(it: P, pos: *const V3, m: *const M3, count: c_int, index: c_int, layer: c_int) -> P;
    // the level and its scripts
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_ls_core_level_script_use")]
    pub fn rs_ls_common_cb_level_script_use(name: *const c_char) -> c_char;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_ls_core_level_script_find")]
    pub fn rs_ls_common_cb_level_script_find(name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_ls_core_level_script_find_index")]
    pub fn rs_ls_common_cb_level_script_find_index(level: c_int, name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_ls_core_level_table_find_id")]
    pub fn rs_ls_common_cb_level_table_find_id(level: c_int) -> c_int;
    pub fn rs_ls_common_cb_level_script_parse_table() -> c_int;
    pub fn rs_ls_common_cb_level_items_parse_table();
    pub fn rs_ls_common_cb_level_parse_table();
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_goals_doors_level_trigger_record_find")]
    pub fn rs_ls_common_cb_level_trigger_record_find(name: *const c_char) -> P;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_goals_doors_level_marker_find")]
    pub fn rs_ls_common_cb_level_marker_find(name: *const c_char, pos: *mut V3, m: *mut M3) -> bool;
    pub fn rs_ls_common_cb_mp_is_host() -> bool;
    pub fn rs_ls_common_cb_mp_change_level(entry: c_int);
    pub fn rs_ls_common_cb_mp_set_netgame_level(level: c_int);
    pub fn rs_ls_common_cb_mp_game_difficulty() -> c_int;
    pub fn rs_ls_common_cb_mp_netgame_host_level() -> c_int;
    pub fn rs_ls_common_cb_mp_netgame_level_scale() -> f32;
    pub fn rs_ls_common_cb_mp_netgame_level() -> c_int;
    pub fn rs_ls_common_cb_boss_combat_enable(which: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_game_misc_gameseq_set_state")]
    pub fn rs_ls_common_cb_gameseq_set_state(s: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_game_sound_music_play")]
    pub fn rs_ls_common_cb_music_play(m: c_int, a: bool);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_game_sound_music_stop")]
    pub fn rs_ls_common_cb_music_stop(ms: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_game_misc_cutscene_script_table")]
    pub fn rs_ls_common_cb_cutscene_script_table() -> *const c_char;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_cutscene_play")]
    pub fn rs_ls_common_cb_cutscene_play(name: *const c_char);
    pub fn rs_ls_common_cb_cutscene_data() -> P;
    pub fn rs_ls_common_cb_cutscene_data_name(d: P) -> *const c_char;
    pub fn rs_ls_common_cb_cutscene_cur_sequence() -> c_int;
    pub fn rs_ls_common_cb_script_cutscene_done_ptr() -> Hook;
    pub fn rs_ls_common_cb_sound_emitter_update_position(e: c_int, pos: *const V3, vel: *const V3, f: f32);
    pub fn rs_ls_common_cb_sound_create_emitter(sound: c_int, a: c_int, delay: c_int) -> c_int;
    pub fn rs_ls_common_cb_sound_emitter_delete(e: c_int, a: c_int);
    pub fn rs_ls_common_cb_snd_get_handle(sound: *const c_char, p1: f32, p2: f32, p3: f32) -> c_int;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_fx_fx_stop")]
    pub fn rs_ls_common_cb_fx_stop(h: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_fx_fx_level_restart")]
    pub fn rs_ls_common_cb_fx_level_restart();
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_fx_fx_disable_by_effect_name")]
    pub fn rs_ls_common_cb_fx_disable_by_effect_name(name: *const c_char);
    pub fn rs_ls_common_cb_fx_attach_to_character(name: *const c_char, h: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_engine_misc_frand_range")]
    pub fn rs_ls_common_cb_frand_range(lo: f32, hi: f32) -> f32;
    pub fn rs_ls_common_cb_conversation_is_idle() -> bool;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_conversation_begin")]
    pub fn rs_ls_common_cb_conversation_begin(name: *const c_char, c: P);
    pub fn rs_ls_common_cb_set_topic_available(speaker: *const c_char, topic: *const c_char, on: bool);
    pub fn rs_ls_common_cb_savegame_two_stage_set(a: bool, b: bool, l: P);
    pub fn rs_ls_common_cb_savegame_two_stage_get(open: *mut bool, locked: *mut bool, l: P);
    pub fn rs_ls_common_cb_savegame_get_flag(level: c_int, name: *const c_char) -> bool;
    pub fn rs_ls_common_cb_savegame_get_visit_count(level: c_int) -> c_int;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_vq_q_to_matrix_b")]
    pub fn rs_ls_common_cb_quat_to_matrix_b(q: P, m: P);
    pub fn rs_ls_common_cb_num_doors() -> c_int;
    pub fn rs_ls_common_cb_doors() -> P;
    pub fn rs_ls_common_cb_lobjs() -> P;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_goals_doors_lobj_from_index")]
    pub fn rs_ls_common_cb_lobj_from_index(i: c_int) -> P;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_goals_doors_pick_layer")]
    pub fn rs_ls_common_cb_lobj_pick_layer(l: P, pos: *const V3, r: c_int) -> c_int;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_game_misc_lobj_raycast_all")]
    pub fn rs_ls_common_cb_lobj_raycast_all(ray: *mut LobjRay, hit: *mut LobjHit);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_avoidance_avoid_spline_free")]
    pub fn rs_ls_common_cb_avoid_spline_free(s: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_avoidance_avoid_spline_create")]
    pub fn rs_ls_common_cb_avoid_spline_create(def: *const AvoidSplineDef) -> c_int;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_ai_path_free")]
    pub fn rs_ls_common_cb_ai_path_free(p: P);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_ai_path_find")]
    pub fn rs_ls_common_cb_ai_path_find(from: *const V3, layer: c_int, to: *const V3, to_layer: c_int, size: c_int, f: f32) -> P;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_segments_intersect_xz")]
    pub fn rs_ls_common_cb_segments_intersect_xz(a: *const V3, b: *const V3, c: *const V3, d: *const V3) -> bool;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_vq_distance_squared")]
    pub fn rs_ls_common_cb_distance_squared(a: *const V3, b: *const V3) -> f32;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_vq_distance")]
    pub fn rs_ls_common_cb_distance(a: *const V3, b: *const V3) -> f32;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_vq_v3_normalize")]
    pub fn rs_ls_common_cb_vector3_normalize(v: *mut V3);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_vq_v3_normalize_safe")]
    pub fn rs_ls_common_cb_vector3_normalize_safe(v: *mut V3);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_vector2_from_xz")]
    pub fn rs_ls_common_cb_vector2_from_xz(out: *mut V2, v: *const V3);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_seg2d_point_left_of")]
    pub fn rs_ls_common_cb_seg2d_point_left_of(p: *const V2, s: *const PfEdge, flags: c_int) -> bool;
    pub fn rs_ls_common_cb_pf_trace_edge_crossings(pos: *const V3, layer: c_int, dest: *const V3) -> c_int;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_pf_first_edge_crossing")]
    pub fn rs_ls_common_cb_pf_first_edge_crossing(seg: *const Seg2d, layer: c_int, hit: *mut V2, hit_layer: *mut c_int) -> bool;
    // the TextFile parser (the object the caller passes)
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_parse_strings_Accept")]
    pub fn rs_ls_common_cb_tf_accept(tf: P, s: *const c_char) -> bool;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_parse_strings_Peek")]
    pub fn rs_ls_common_cb_tf_peek(tf: P, s: *const c_char) -> bool;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_parse_strings_Expect")]
    pub fn rs_ls_common_cb_tf_expect(tf: P, s: *const c_char);
    pub fn rs_ls_common_cb_tf_parse_string(tf: P, buf: *mut c_char, n: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_parse_strings_ParseFloat")]
    pub fn rs_ls_common_cb_tf_parse_float(tf: P) -> f32;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_parse_strings_ParseInt")]
    pub fn rs_ls_common_cb_tf_parse_int(tf: P) -> c_int;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_parse_strings_ReadLine")]
    pub fn rs_ls_common_cb_tf_read_line(tf: P, buf: *mut c_char, n: c_int) -> bool;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_parse_strings_ParseTypeString")]
    pub fn rs_ls_common_cb_tf_parse_type_string(tf: P, names: *const *const c_char, n: c_int) -> c_int;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_parse_strings_ParseVector")]
    pub fn rs_ls_common_cb_tf_parse_vector(tf: P, v: *mut V3);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_parse_strings_ParseMatrix")]
    pub fn rs_ls_common_cb_tf_parse_matrix(tf: P, m: *mut M3);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_parse_strings_SkipTo")]
    pub fn rs_ls_common_cb_tf_skip_to(tf: P, a: *const c_char, b: *const c_char) -> bool;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_localize_remap_charset")]
    pub fn rs_ls_common_cb_localize_remap_charset(text: *mut c_char, a: c_int);
    pub fn rs_ls_common_cb_level_stringpool_add(text: *const c_char) -> *const c_char;
    pub fn rs_ls_common_cb_cutscene_stringpool_add(text: *const c_char) -> *const c_char;
    // timers (GameTimer methods on the record's timer)
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_mem_time_gt_invalidate")]
    pub fn rs_ls_common_cb_timer_invalidate(t: P);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_mem_time_gt_SetTimeout")]
    pub fn rs_ls_common_cb_timer_set_timeout(t: P, ms: c_int);
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_mem_time_gt_elapsed")]
    pub fn rs_ls_common_cb_timer_elapsed(t: P) -> bool;
    #[cfg_attr(feature = "retired_ls_common", link_name = "rs_mem_time_gt_valid")]
    pub fn rs_ls_common_cb_timer_valid(t: P) -> bool;
    // the module's own functions that stay C++ but whose settle switch is the glue's
    pub fn rs_ls_common_cb_settle_uninit() -> bool;
}

/// The address of a C++ global as a byte pointer.
#[macro_export]
macro_rules! lsg {
    ($g:ident) => {
        core::ptr::addr_of_mut!($crate::ls_common::defs::$g) as *mut u8
    };
}

/// Script object `i` (no index check).
#[inline(always)]
pub unsafe fn so_at(i: i32) -> P {
    elem(lsg!(script_objects), i as i64, SO_SIZE)
}
/// Action `i` of a script object (no index check).
#[inline(always)]
pub fn action_at(so: P, i: i32) -> P {
    elem(so.wrapping_add(SO_ACTIONS), i as i64, SA_SIZE)
}
/// The PTR32 text of an action (zero-extended).
#[inline(always)]
pub unsafe fn action_text(a: P) -> *const c_char {
    rd::<u32>(a, SA_TEXT) as usize as *const c_char
}
#[inline(always)]
pub unsafe fn trigger_at(i: i32) -> P {
    elem(lsg!(level_triggers), i as i64, LT_SIZE)
}
#[inline(always)]
pub unsafe fn item_type_at(i: i32) -> P {
    elem(lsg!(item_types), i as i64, IT_SIZEOF)
}
#[inline(always)]
pub unsafe fn inv_at(i: i32) -> P {
    elem(lsg!(party_inventory), i as i64, PIE_SIZE)
}
#[inline(always)]
pub unsafe fn lc_at(i: i32) -> P {
    elem(lsg!(lc_entries), i as i64, LC_SIZE)
}
#[inline(always)]
pub unsafe fn ambient_at(i: i32) -> P {
    elem(lsg!(level_ambients), i as i64, LA_SIZE)
}
#[inline(always)]
pub unsafe fn avoid_at(i: i32) -> P {
    elem(lsg!(script_avoid_splines), i as i64, SAS_SIZE)
}
#[inline(always)]
pub unsafe fn saved_equip_at(i: i32) -> P {
    elem(lsg!(cutscene_saved_equipment), i as i64, CSI_SIZE)
}
/// The party list's first record and its sentinel.
#[inline(always)]
pub unsafe fn party_first() -> P {
    rp(lsg!(party_list), PL_NEXT)
}
#[inline(always)]
pub unsafe fn ch_flags(c: P) -> u32 {
    rd::<u32>(c, CH_FLAGS)
}
#[inline(always)]
pub unsafe fn ch_type(c: P) -> i32 {
    rd::<i32>(c, OBJ_TYPE)
}
#[inline(always)]
pub unsafe fn ch_handle(c: P) -> i32 {
    rd::<i32>(c, OBJ_HANDLE)
}
#[inline(always)]
pub unsafe fn ch_info(c: P) -> P {
    rp(c, CH_INFO)
}
#[inline(always)]
pub unsafe fn ch_pos(c: P) -> V3 {
    rv3(c, OBJ_POS)
}
#[inline(always)]
pub unsafe fn ai_flags_p(c: P) -> P {
    at(c, CH_AI + AI_FLAGS)
}
/// A level_info field.
#[inline(always)]
pub unsafe fn li(off: usize) -> P {
    at(lsg!(level_info), off)
}
/// CONVERSATION_SAVE_INFO(level, slot): the record at conversation_save_table[(level * 7 + slot) * 4].
#[inline(always)]
pub unsafe fn conv_save_info(level: i32, slot: i32) -> P {
    let base = core::ptr::addr_of_mut!(conversation_save_table) as *mut *mut u8;
    base.wrapping_offset((level.wrapping_mul(7).wrapping_add(slot).wrapping_mul(4)) as isize) as P
}
/// conversation_save_info::level_cap (+0xc in 32-bit, +0x10 in 64-bit; the table's stride stays four pointers).
pub const CSI_LEVEL_CAP: usize = 0x10;
/// conversation_save_info::name (+0).
pub const CSI_NAME: usize = 0x0;
