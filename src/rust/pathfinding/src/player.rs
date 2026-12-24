//! Round 3 of the parallel Rust port (2026-12-14): the party unit of Sum.exe (game/player.cpp, 0x433340-0x43439f):
//! the party lists and Player records (allocating, removing, sorting, counting, the lookup by handle), the leader
//! change, a record's AI control, a hero's creation and set-up from a character (skill progressions, cooldowns), the
//! skill unlock tests, the members who leave and rejoin the party, and the max_skills console command.
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`), as read in the clang x64 assembly of the unit (2026-12-14):
//! - `c->info - char_infos` (stride 0x488 = 8 * 145) is clang's exact division: a shift by 3, then a 32-bit multiply by
//!   0x0FE3C071 (the inverse of 145 modulo 2^32), truncated to the int it is stored in; the Rust computes the same.
//! - `skill_table[skill].recovery * 1000` is a 32-bit `imul` (wraps), and `(int)xp_level_skill_cap(level)` a
//!   `cvttss2si` (i32::MIN out of range): `wrapping_mul`, `cvtt`.
//! - `(float)c->get_max_stat(0)` is `cvtsi2ss` (Rust `as f32`), `(short)c->get_max_stat(1)` a 16-bit store (`as i16`).
//! - The bool parameters and globals are 0 or 1; the tests of `Max_skills`, `All_summons` and `leader` are byte
//!   tests against 0, and `Max_skills ^= 1` an `xor` of the byte.
//! - Indexes are not bounded, as in the C++ (`c->skill[progression[i].skill]`, `skill_cooldown[skill]`,
//!   `skill_table[skill]`, `char_infos[char_info]`): the Rust computes the same addresses (wrapping pointer
//!   arithmetic), so no index check stops where the C++ would go on.
//! - Pointers the C++ dereferences without a test (living_from_handle's result in party_remove_player's single-player
//!   test, in party_set_leader, party_remove_member and party_add_member) are dereferenced the same way.
//!
//! The FIXED_BUILD branch of party_remove_player (G8 SummonKeepsLeader: in single player another record that leads
//! keeps the lead) is always on, as the 64-bit experimental build compiles it.
//!
//! All data stays C++'s (party_list, player_free_list, player_list_other, Players, party_leader, summon_player,
//! cur_character, cur_summon, party_lists_initialized, Max_skills, player_input, the four progression tables and
//! their counts), reached by its plain names, as are game_flags, char_infos, skill_table, All_summons,
//! mp_local_player, mp_player_list, obj_active_list, living_list, cur_level_index, hud_target_mode and the console
//! globals. Player is a `#[repr(C)]` mirror with compile-time asserts; Character, char_info, skill_info, ai_group and
//! mp_player are read through byte offsets (the same numbers are static_asserts in
//! src/decomp/include/engine/rust/player_rust.h). Every call out of the unit goes through an `extern "C"` shim
//! `rs_cb_pl_*` (src/decomp/modern/rust_player.cpp), except sprintf and _stricmp, called in the C runtime directly.
//! Calls between the unit's own functions are plain Rust calls (counted); every external call of the C++ is made in
//! the same order.
//!
//! Every export counts its calls in `rs_player_counters` (one slot per function, address order).
//!
//! `cargo test` builds only the pure arithmetic below (`maths`) and its tests: the game part refers to C++ globals
//! and shims that a host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the unit that is worth a host test.
pub mod maths {
    /// The inverse of 145 modulo 2^32: clang's exact division by sizeof(char_info) = 0x488 = 8 * 145.
    pub const INV145: i32 = 0x0FE3_C071;
    /// `info - char_infos` as clang computes it and the int stores it (shift by 3, 32-bit multiply by INV145).
    #[inline(always)]
    pub fn char_info_index(p: usize, base: usize) -> i32 {
        ((((p as i64).wrapping_sub(base as i64)) >> 3) as i32).wrapping_mul(INV145)
    }
    /// party_sort_by_species's slot: Joseph, Flece, Rosalind, Jekhar, then the rest (jump table 0x434338, D9100).
    #[inline(always)]
    pub fn sort_slot(species: i32) -> usize {
        match species {
            0 => 0,
            2 => 1,
            3 => 2,
            1 => 3,
            _ => 4,
        }
    }
    /// player_start_skill_cooldown's timeout: the 32-bit imul of the recovery seconds by 1000.
    #[inline(always)]
    pub fn cooldown_ms(recovery: i32) -> i32 {
        recovery.wrapping_mul(1000)
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use crate::glue::cvtt;
    use core::ffi::{c_char, c_int};
    use core::ptr::{addr_of_mut, null_mut};

    // ---- The counters (address order; the glue's fn_names follow it) ----
    pub const C_CMD_MAX_SKILLS: usize = 0;
    pub const C_ALLOC_SLOT: usize = 1;
    pub const C_CLEAR_HANDLE_OF: usize = 2;
    pub const C_REMOVE_PLAYER: usize = 3;
    pub const C_REMOVE_ALL: usize = 4;
    pub const C_INPUT_RESET: usize = 5;
    pub const C_SET_AI_CONTROL: usize = 6;
    pub const C_CREATE: usize = 7;
    pub const C_MAKE_LEADER: usize = 8;
    pub const C_DROP_LEADER: usize = 9;
    pub const C_IS_LEADER: usize = 10;
    pub const C_SKILL_UNLOCKED: usize = 11;
    pub const C_SKILL_UNLOCKED_AT_LEVEL: usize = 12;
    pub const C_INIT_FROM_CHARACTER: usize = 13;
    pub const C_LISTS_INIT: usize = 14;
    pub const C_LISTS_ATEXIT_CLEANUP: usize = 15;
    pub const C_SET_LEADER: usize = 16;
    pub const C_FROM_HANDLE: usize = 17;
    pub const C_START_SKILL_COOLDOWN: usize = 18;
    pub const C_REMOVE_MEMBER: usize = 19;
    pub const C_ADD_MEMBER: usize = 20;
    pub const C_SORT_BY_SPECIES: usize = 21;
    pub const C_COUNT_ACTIVE: usize = 22;
    pub const C_COUNT: usize = 23;
    rs_counters!(rs_player_counters, PlayerCounters, C_COUNT);

    // ---- The records ----
    pub const MAX_PLAYERS: usize = 5;
    pub const MAX_SKILLS: usize = 0x54;

    /// game/player.h `skill_progression` {skill, level, value}.
    #[repr(C)]
    pub struct SkillProg {
        pub skill: i32,
        pub level: i32,
        pub value: i32,
    }
    const _: () = assert!(core::mem::size_of::<SkillProg>() == 12);

    /// game/player.h `Player` (64-bit layout, 0x1a0 bytes).
    #[repr(C)]
    pub struct Player {
        pub next: *mut Player,                  // +0x000
        pub prev: *mut Player,                  // +0x008
        pub char_info: i32,                     // +0x010
        pub handle: i32,                        // +0x014
        pub flags: u32,                         // +0x018 PF_*
        pub _pad1c: u32,                        // +0x01c
        pub mp_owner: *mut u8,                  // +0x020
        pub _unk18: i32,                        // +0x028
        pub _unk1c: i32,                        // +0x02c
        pub num_progression: i32,               // +0x030
        pub _pad34: u32,                        // +0x034
        pub progression: *mut SkillProg,        // +0x038
        pub skill_cooldown: [i32; MAX_SKILLS],  // +0x040 GameTimer (one int)
        pub lent_max_hp: f32,                   // +0x190
        pub skill_points: i32,                  // +0x194
        pub skill_cap: i32,                     // +0x198
        pub default_chain: i32,                 // +0x19c
    }
    const _: () = assert!(core::mem::size_of::<Player>() == 0x1a0);
    const _: () = assert!(core::mem::offset_of!(Player, handle) == 0x14);
    const _: () = assert!(core::mem::offset_of!(Player, mp_owner) == 0x20);
    const _: () = assert!(core::mem::offset_of!(Player, num_progression) == 0x30);
    const _: () = assert!(core::mem::offset_of!(Player, progression) == 0x38);
    const _: () = assert!(core::mem::offset_of!(Player, skill_cooldown) == 0x40);
    const _: () = assert!(core::mem::offset_of!(Player, lent_max_hp) == 0x190);
    const _: () = assert!(core::mem::offset_of!(Player, default_chain) == 0x19c);

    // Player flags
    const PF_HOLD: u32 = 0x4;
    const PF_LEADER: u32 = 0x8;

    // Character (64-bit offsets; player_rust.h asserts them)
    const CH_NEXT: usize = 0x8;
    const CH_PREV: usize = 0x10;
    const CH_HANDLE: usize = 0x90;
    const CH_LIVE_NEXT: usize = 0x330;
    const CH_LIVE_PREV: usize = 0x338;
    const CH_FLAGS: usize = 0x340;
    const CH_AI: usize = 0x348;
    const CH_AI_FLAGS: usize = 0x3a0;
    const CH_AI_GROUP: usize = 0x510;
    const CH_HP: usize = 0x65c;
    const CH_AP: usize = 0x662;
    const CH_LEVEL: usize = 0x664;
    const CH_SKILL: usize = 0x678;
    const CH_INFO: usize = 0x788;
    const CHAR_INFO_SIZE: isize = 0x488;
    const CI_SPECIES: usize = 0x20;
    const SKILL_INFO_SIZE: isize = 0x48;
    const SI_RECOVERY: usize = 0xc;
    const GROUP_LEADER: usize = 0x48;
    const MP_NEXT: usize = 0;
    const MP_OBJECT: usize = 0x30;

    const CF_SUMMONLIKE: u32 = 0x2;
    const CF_HIDDEN: u32 = 0x8;
    const CF_DEAD: u32 = 0x80;
    const CF_LEFT_PARTY: u32 = 0x80_0000;
    const AI_FLAG_PLAYER_CONTROL: u32 = 0x1;
    const GF_SINGLE_PLAYER: i32 = 0x1;
    const GF_MULTIPLAYER: i32 = 0x2;
    const GF_LEADER_SOUND: i32 = 0x200;
    const GF_SOLO_MODE: i32 = 0x1000;
    const ARG_NONE: c_int = 0x01;
    const ARG_TRUE: u32 = 0x40;
    const ARG_FALSE: u32 = 0x80;

    const PLAYER_CPP: &[u8] = b"D:\\projects\\Summoner\\pccode\\Summoner\\player\\player.cpp\0";

    extern "C" {
        // the unit's data (C++)
        static mut party_list: Player;
        static mut player_free_list: Player;
        static mut player_list_other: Player;
        static mut Players: [Player; MAX_PLAYERS];
        static mut party_leader: *mut Player;
        static mut summon_player: *mut Player;
        static mut cur_character: *mut u8;
        static mut cur_summon: *mut u8;
        static mut party_lists_initialized: u8;
        static mut Max_skills: u8;
        static mut player_input: [u32; 3];
        static mut joseph_skill_progression: [SkillProg; 17];
        static mut joseph_skill_progression_count: i32;
        static mut jekhar_skill_progression: [SkillProg; 13];
        static mut jekhar_skill_progression_count: i32;
        static mut flece_skill_progression: [SkillProg; 16];
        static mut flece_skill_progression_count: i32;
        static mut rosalind_skill_progression: [SkillProg; 14];
        static mut rosalind_skill_progression_count: i32;
        // the game's data
        static mut game_flags: i32;
        static mut All_summons: u8;
        static mut char_infos: [u8; 0];
        static mut skill_table: [u8; 0];
        static mut mp_local_player: *mut u8;
        static mut mp_player_list: [u8; 0];
        static mut obj_active_list: [u8; 0];
        static mut living_list: [u8; 0];
        static mut cur_level_index: i32;
        static mut hud_target_mode: i32;
        static mut calling_a_command_function: i32;
        static mut doing_help_for_comand: i32;
        static mut checking_status_for_command: i32;
        static mut arg_type: u32;
        static mut string_buffer: [c_char; 0];

        // the C runtime
        fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;

        // the shims (modern/rust_player.cpp)
        #[cfg_attr(feature = "retired_player", link_name = "rs_console_saves_process_command")] fn rs_cb_pl_process_command(types: c_int);
        #[cfg_attr(feature = "retired_player", link_name = "rs_engine_misc_print_to_console")] fn rs_cb_pl_print_to_console(text: *const c_char, flags: c_int);
        #[cfg_attr(feature = "retired_player", link_name = "rs_mem_time_DebugError")] fn rs_cb_pl_debug_error(file: *const c_char, line: c_int, msg: *const c_char);
        #[cfg_attr(feature = "retired_player", link_name = "rs_living_from_handle")] fn rs_cb_pl_living_from_handle(handle: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_player", link_name = "rs_obj_from_handle")] fn rs_cb_pl_obj_from_handle(handle: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_player", link_name = "rs_ai_group_remove_member")] fn rs_cb_pl_ai_group_remove_member(c: *mut u8);
        #[cfg_attr(feature = "retired_player", link_name = "rs_ai_group_add_member")] fn rs_cb_pl_ai_group_add_member(group: *mut u8, c: *mut u8);
        #[cfg_attr(feature = "retired_player", link_name = "rs_ai_group_create")] fn rs_cb_pl_ai_group_create(c: *mut u8) -> *mut u8;
        fn rs_cb_pl_deinit(o: *mut u8);
        #[cfg_attr(feature = "retired_player", link_name = "rs_living_entity_create")] fn rs_cb_pl_living_entity_create(ty: i32, char_info: i32, pos: *const u8, orient: *const u8, a: bool, layer: i32,
                                         level: i32, unused: i32, placed: bool) -> *mut u8;
        #[cfg_attr(feature = "retired_player", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_cb_pl_set_timeout(timer: *mut i32, ms: i32);
        #[cfg_attr(feature = "retired_player", link_name = "rs_char_records_set_name")] fn rs_cb_pl_set_name(c: *mut u8, name: *const c_char);
        #[cfg_attr(feature = "retired_player", link_name = "rs_char_records_get_name")] fn rs_cb_pl_get_name(c: *mut u8) -> *mut c_char;
        #[cfg_attr(feature = "retired_player", link_name = "rs_char_records_set_team")] fn rs_cb_pl_set_team(c: *mut u8, team: i32);
        #[cfg_attr(feature = "retired_player", link_name = "rs_char_harm_resurrect")] fn rs_cb_pl_resurrect(c: *mut u8);
        #[cfg_attr(feature = "retired_player", link_name = "rs_char_harm_get_max_stat")] fn rs_cb_pl_get_max_stat(c: *mut u8, stat: i32) -> i32;
        #[cfg_attr(feature = "retired_player", link_name = "rs_char_harm_clear_all_effects")] fn rs_cb_pl_clear_all_effects(c: *mut u8);
        #[cfg_attr(feature = "retired_player", link_name = "rs_ai_reset")] fn rs_cb_pl_ai_reset(ai: *mut u8);
        #[cfg_attr(feature = "retired_player", link_name = "rs_goals_doors_goals_remove_type1")] fn rs_cb_pl_ai_goals_remove_type1(ai: *mut u8);
        #[cfg_attr(feature = "retired_player", link_name = "rs_ai_is_disabled_any")] fn rs_cb_pl_ai_is_disabled_any(ai: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_player", link_name = "rs_ai_is_casting")] fn rs_cb_pl_ai_is_casting(ai: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_player", link_name = "rs_ai_go_idle")] fn rs_cb_pl_ai_go_idle(ai: *mut u8);
        #[cfg_attr(feature = "retired_player", link_name = "rs_characterinfo_skill_is_summon")] fn rs_cb_pl_skill_is_summon(skill: i32) -> bool;
        fn rs_cb_pl_get_flag(level: i32, name: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_player", link_name = "rs_gameplay_xp_level_skill_cap")] fn rs_cb_pl_xp_level_skill_cap(level: i32) -> f32;
        #[cfg_attr(feature = "retired_player", link_name = "atexit")] fn rs_cb_pl_atexit(f: unsafe extern "C" fn()) -> c_int;
        #[cfg_attr(feature = "retired_player", link_name = "rs_ui_core_interface_refresh_cur_screen")] fn rs_cb_pl_interface_refresh_cur_screen();
        #[cfg_attr(feature = "retired_player", link_name = "rs_ui_core_ui_clear_pick_overrides")] fn rs_cb_pl_ui_clear_pick_overrides();
        #[cfg_attr(feature = "retired_player", link_name = "rs_world_pick_clear_filter")] fn rs_cb_pl_world_pick_clear_filter();
        fn rs_cb_pl_camera_set_target(c: *mut u8);
        #[cfg_attr(feature = "retired_player", link_name = "rs_render_scene_levelrender_clear_draw_lists")] fn rs_cb_pl_levelrender_clear_draw_lists();
        #[cfg_attr(feature = "retired_player", link_name = "rs_game_sound_game_play_sound")] fn rs_cb_pl_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
        #[cfg_attr(feature = "retired_player", link_name = "rs_ui_core_hud_show_message")] fn rs_cb_pl_hud_show_message(text: *const c_char);
        fn rs_cb_pl_xstr(id: i32) -> *const c_char;
    }
    use crate::glue::cfmt::sprintf;

    // ---- Small helpers ----
    #[inline(always)]
    unsafe fn rd<T: Copy>(p: *mut u8, off: usize) -> T {
        (p.wrapping_add(off) as *mut T).read_unaligned()
    }
    #[inline(always)]
    unsafe fn wr<T>(p: *mut u8, off: usize, v: T) {
        (p.wrapping_add(off) as *mut T).write_unaligned(v)
    }
    #[inline(always)]
    fn cs(s: &[u8]) -> *const c_char {
        s.as_ptr() as *const c_char
    }
    #[inline(always)]
    unsafe fn species_of_info(info: *mut u8) -> i32 {
        rd::<i32>(info, CI_SPECIES)
    }
    #[inline(always)]
    unsafe fn char_info_rec(i: i32) -> *mut u8 {
        (addr_of_mut!(char_infos) as *mut u8).wrapping_offset(i as isize * CHAR_INFO_SIZE)
    }
    #[inline(always)]
    unsafe fn ai_group_of(c: *mut u8) -> *mut u8 {
        rd::<*mut u8>(c, CH_AI_GROUP)
    }

    // vsdk.h's list macros, in their store order.
    #[inline(always)]
    unsafe fn list_init(head: *mut Player) {
        (*head).next = head;
        (*head).prev = head;
    }
    #[inline(always)]
    unsafe fn list_append(head: *mut Player, e: *mut Player) {
        (*e).prev = (*head).prev;
        (*e).next = head;
        (*(*head).prev).next = e;
        (*head).prev = e;
    }
    #[inline(always)]
    unsafe fn list_remove(e: *mut Player) {
        (*(*e).prev).next = (*e).next;
        (*(*e).next).prev = (*e).prev;
        (*e).next = null_mut();
        (*e).prev = null_mut();
    }

    // ---- 0x433430 cmd_max_skills ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_max_skills() {
        count(C_CMD_MAX_SKILLS);
        if calling_a_command_function != 0 {
            rs_cb_pl_process_command(0x40 | 0x80 | ARG_NONE);
            let a = arg_type;
            if a & ARG_TRUE != 0 {
                Max_skills = 1;
            } else if a & ARG_FALSE != 0 {
                Max_skills = 0;
            } else if a & ARG_NONE as u32 != 0 {
                Max_skills ^= 1;
            }
        }
        if doing_help_for_comand != 0 {
            sprintf!(addr_of_mut!(string_buffer) as *mut c_char,
                    cs(b"Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n\0"),
                    cs(b"max_skills\0"), cs(b"Max_skills\0"));
            rs_cb_pl_print_to_console(addr_of_mut!(string_buffer) as *const c_char, 0);
        }
        if checking_status_for_command != 0 {
            sprintf!(addr_of_mut!(string_buffer) as *mut c_char, cs(b"%s is %s\n\0"), cs(b"max_skills\0"),
                    if Max_skills != 0 { cs(b"TRUE\0") } else { cs(b"FALSE\0") });
            rs_cb_pl_print_to_console(addr_of_mut!(string_buffer) as *const c_char, 0);
        }
    }

    // ---- 0x4334f0 player_alloc_slot ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_player_alloc_slot() -> *mut Player {
        count(C_ALLOC_SLOT);
        let free = addr_of_mut!(player_free_list);
        let p = (*free).next;
        if p == free {
            loop {
                rs_cb_pl_debug_error(cs(PLAYER_CPP), 421,
                                     cs(b"No more player slots availeble -- something went horribly wrong -- find allender\0"));
            }
        }
        list_remove(p);
        (*p).mp_owner = null_mut();
        input_reset(p);
        (*p).handle = -1;
        (*p).flags = 0;
        (*p).num_progression = 0;
        (*p).skill_points = 0;
        (*p).skill_cap = 0;
        (*p).progression = null_mut();
        (*p).lent_max_hp = 0.0;
        list_append(addr_of_mut!(party_list), p);
        p
    }

    // ---- 0x433580 player_clear_handle_of ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_player_clear_handle_of(handle: i32) {
        count(C_CLEAR_HANDLE_OF);
        let p = from_handle(handle);
        if !p.is_null() {
            (*p).handle = -1;
        }
    }

    // ---- 0x4335a0 party_remove_player (with FIXED_BUILD G8 SummonKeepsLeader) ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_party_remove_player(p: *mut Player, delete_obj: bool) {
        remove_player(p, delete_obj)
    }
    unsafe fn remove_player(p: *mut Player, delete_obj: bool) {
        count(C_REMOVE_PLAYER);
        list_remove(p);
        list_append(addr_of_mut!(player_free_list), p);

        let head = addr_of_mut!(party_list);
        let mut q = if (game_flags & GF_SINGLE_PLAYER) != 0 && !party_leader.is_null() && party_leader != p {
            head
        } else {
            (*head).next
        };
        while q != head {
            if q != p {
                let c = rs_cb_pl_living_from_handle((*q).handle);
                if (game_flags & GF_SINGLE_PLAYER) != 0 && rd::<u32>(c, CH_FLAGS) & CF_DEAD == 0 {
                    set_leader(q);
                    break;
                }
                if (game_flags & GF_MULTIPLAYER) != 0 && (*q).mp_owner == mp_local_player {
                    set_leader(q);
                }
            }
            q = (*q).next;
        }

        if (*p).handle != -1 {
            let mut o = rs_cb_pl_living_from_handle((*p).handle);
            if !o.is_null() {
                rs_cb_pl_ai_group_remove_member(o);
            } else {
                o = rs_cb_pl_obj_from_handle((*p).handle);
            }
            if delete_obj {
                rs_cb_pl_deinit(o);
                if p == summon_player {
                    cur_summon = null_mut();
                }
            }
        }
        (*p).handle = -1;
        if p == summon_player {
            summon_player = null_mut();
        }
    }

    /// The safe-iterate loop of party_remove_all and the atexit cleanup: `next` is read before each call.
    unsafe fn remove_list(head: *mut Player) {
        let mut p = (*head).next;
        let mut next = (*p).next;
        while p != head {
            remove_player(p, true);
            p = next;
            next = (*p).next;
        }
    }

    // ---- 0x4336b0 party_remove_all ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_party_remove_all() {
        count(C_REMOVE_ALL);
        remove_list(addr_of_mut!(party_list));
        remove_list(addr_of_mut!(player_list_other));
        if game_flags & GF_MULTIPLAYER != 0 {
            let head = addr_of_mut!(mp_player_list) as *mut u8;
            let mut mp = rd::<*mut u8>(head, MP_NEXT);
            while mp != head {
                wr::<*mut u8>(mp, MP_OBJECT, null_mut());
                mp = rd::<*mut u8>(mp, MP_NEXT);
            }
        }
        party_leader = null_mut();
    }

    // ---- 0x433730 Player::input_reset ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_player_input_reset(this: *mut Player) {
        input_reset(this)
    }
    unsafe fn input_reset(_this: *mut Player) {
        count(C_INPUT_RESET);
        let pi = addr_of_mut!(player_input) as *mut u32;
        *pi = 0;
        *pi.add(1) = 0;
        *pi.add(2) = 0;
    }

    // ---- 0x433750 Player::set_ai_control ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_player_set_ai_control(this: *mut Player, on: bool) {
        set_ai_control(this, on)
    }
    unsafe fn set_ai_control(this: *mut Player, on: bool) {
        count(C_SET_AI_CONTROL);
        if (*this).handle == -1 {
            return;
        }
        let c = rs_cb_pl_living_from_handle((*this).handle);
        let f = rd::<u32>(c, CH_AI_FLAGS);
        wr::<u32>(c, CH_AI_FLAGS, if on { f & !AI_FLAG_PLAYER_CONTROL } else { f | AI_FLAG_PLAYER_CONTROL });
    }

    /// The progression table of a species and its length (`counts`: the count variables, as Player::create reads
    /// them; else the array sizes, as Player::init_from_character uses them).
    unsafe fn progression_of(species: i32, counts: bool) -> (*mut SkillProg, i32) {
        match species {
            0 => (addr_of_mut!(joseph_skill_progression) as *mut SkillProg,
                  if counts { joseph_skill_progression_count } else { 17 }),
            1 => (addr_of_mut!(jekhar_skill_progression) as *mut SkillProg,
                  if counts { jekhar_skill_progression_count } else { 13 }),
            2 => (addr_of_mut!(flece_skill_progression) as *mut SkillProg,
                  if counts { flece_skill_progression_count } else { 16 }),
            3 => (addr_of_mut!(rosalind_skill_progression) as *mut SkillProg,
                  if counts { rosalind_skill_progression_count } else { 14 }),
            _ => (null_mut(), 0),
        }
    }

    unsafe fn reset_cooldowns(this: *mut Player) {
        let t = addr_of_mut!((*this).skill_cooldown) as *mut i32;
        for i in 0..MAX_SKILLS {
            rs_cb_pl_set_timeout(t.add(i), 0);
        }
    }

    // ---- 0x433790 Player::create ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_player_create(this: *mut Player, pos: *const u8, orient: *const u8, name: *const c_char,
                                              leader: bool) -> *mut u8 {
        count(C_CREATE);
        let c = rs_cb_pl_living_entity_create(7, (*this).char_info, pos, orient, true, 0, 0, 0, false);
        if c.is_null() {
            return null_mut();
        }
        (*this).handle = rd::<i32>(c, CH_HANDLE);
        if leader {
            cur_character = c;
        }
        let (prog, n) = progression_of(species_of_info(char_info_rec((*this).char_info)), true);
        (*this).progression = prog;
        (*this).num_progression = n;

        for i in 0..MAX_SKILLS {
            if i > 2 {
                wr::<u8>(c, CH_SKILL + i, 0);
            }
        }
        let skill = c.wrapping_add(CH_SKILL);
        let mut i: i32 = 0;
        while i < (*this).num_progression {
            let pr = (*this).progression.wrapping_offset(i as isize);
            if Max_skills == 0 {
                if rd::<i16>(c, CH_LEVEL) as i32 >= (*pr).level {
                    *skill.wrapping_offset((*pr).skill as isize) = (*pr).value as u8;
                }
            } else {
                *skill.wrapping_offset((*pr).skill as isize) = 100;
                (*pr).level = 1;
            }
            i += 1;
        }
        (*this).default_chain = 0;
        reset_cooldowns(this);

        rs_cb_pl_set_name(c, name);
        if (game_flags & GF_MULTIPLAYER) == 0 && !leader {
            set_ai_control(this, true);
        } else {
            set_ai_control(this, false);
        }
        rs_cb_pl_ai_reset(c.wrapping_add(CH_AI));
        rs_cb_pl_set_team(c, 0);
        if game_flags & GF_SINGLE_PLAYER != 0 {
            if !leader {
                rs_cb_pl_ai_group_add_member(ai_group_of(cur_character), c);
            } else {
                rs_cb_pl_ai_group_create(c);
            }
        } else {
            rs_cb_pl_ai_group_create(c);
        }
        c
    }

    // ---- 0x433960 Player::make_leader ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_player_make_leader(this: *mut Player) -> bool {
        make_leader(this)
    }
    unsafe fn make_leader(this: *mut Player) -> bool {
        count(C_MAKE_LEADER);
        if (*this).flags & PF_LEADER != 0 {
            return false;
        }
        if rs_cb_pl_obj_from_handle((*this).handle).is_null() {
            return false;
        }
        (*this).flags = ((*this).flags & !PF_HOLD) | PF_LEADER;
        set_ai_control(this, false);
        true
    }

    // ---- 0x4339a0 Player::drop_leader ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_player_drop_leader(this: *mut Player) -> bool {
        drop_leader(this)
    }
    unsafe fn drop_leader(this: *mut Player) -> bool {
        count(C_DROP_LEADER);
        if (*this).flags & PF_LEADER != 0 {
            (*this).flags &= !PF_LEADER;
            if game_flags & GF_SOLO_MODE != 0 {
                (*this).flags |= PF_HOLD;
            } else {
                (*this).flags &= !PF_HOLD;
            }
            set_ai_control(this, true);
            return true;
        }
        false
    }

    // ---- 0x4339e0 Player::is_leader ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_player_is_leader(this: *mut Player) -> bool {
        is_leader(this)
    }
    unsafe fn is_leader(this: *mut Player) -> bool {
        count(C_IS_LEADER);
        (*this).flags & PF_LEADER != 0
    }

    // ---- 0x4339f0 Player::skill_unlocked ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_player_skill_unlocked(this: *mut Player, skill: i32) -> bool {
        count(C_SKILL_UNLOCKED);
        if (0..=2).contains(&skill) {
            return true;
        }
        if skill != 0x34 && !rs_cb_pl_skill_is_summon(skill) {
            if (All_summons == 0
                && (skill == 0x1b || rs_cb_pl_skill_is_summon(skill))
                && (game_flags & GF_SINGLE_PLAYER) != 0
                && (rs_cb_pl_get_flag(0x18, cs(b"got_ring_of_darkness\0")) == 0
                    || (rs_cb_pl_get_flag(0x11, cs(b"act2_done\0")) != 0
                        && rs_cb_pl_get_flag(0x10, cs(b"got_ring_of_water\0")) == 0)))
                || (Max_skills == 0
                    && (game_flags & GF_SINGLE_PLAYER) != 0
                    && (skill == 0x16 || skill == 0x17)
                    && rs_cb_pl_get_flag(0x18, cs(b"lpalaceint_yago_found\0")) == 0)
            {
                return false;
            }
            let mut i: i32 = 0;
            while i < (*this).num_progression {
                if skill == (*(*this).progression.wrapping_offset(i as isize)).skill {
                    return true;
                }
                i += 1;
            }
            return false;
        }
        species_of_info(char_info_rec((*this).char_info)) == 0
    }

    // ---- 0x433b10 Player::skill_unlocked_at_level ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_player_skill_unlocked_at_level(this: *mut Player, skill: i32) -> i32 {
        count(C_SKILL_UNLOCKED_AT_LEVEL);
        let c = rs_cb_pl_living_from_handle((*this).handle);
        if !c.is_null() {
            if skill == 2 {
                return 1;
            }
            let mut i: i32 = 0;
            while i < (*this).num_progression {
                let pr = (*this).progression.wrapping_offset(i as isize);
                if skill == (*pr).skill && rd::<i16>(c, CH_LEVEL) as i32 >= (*pr).level {
                    return 1;
                }
                i += 1;
            }
        }
        0
    }

    // ---- 0x433b70 Player::init_from_character ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_player_init_from_character(this: *mut Player, c: *mut u8) {
        count(C_INIT_FROM_CHARACTER);
        (*this).char_info = maths::char_info_index(rd::<*mut u8>(c, CH_INFO) as usize, addr_of_mut!(char_infos) as usize);
        (*this).handle = rd::<i32>(c, CH_HANDLE);
        let (prog, n) = progression_of(species_of_info(rd::<*mut u8>(c, CH_INFO)), false);
        (*this).progression = prog;
        (*this).num_progression = n;
        reset_cooldowns(this);
        (*this).lent_max_hp = 0.0;
        (*this).skill_points = 0;
        (*this).skill_cap = cvtt(rs_cb_pl_xp_level_skill_cap(rd::<i16>(c, CH_LEVEL) as i32) as f64);
        set_ai_control(this, true);
        rs_cb_pl_ai_reset(c.wrapping_add(CH_AI));
        rs_cb_pl_set_team(c, 0);
        if c != cur_character && !cur_character.is_null() && !ai_group_of(cur_character).is_null() {
            rs_cb_pl_ai_group_add_member(ai_group_of(cur_character), c);
        }
    }

    // ---- 0x433ca0 party_lists_init ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_party_lists_init() {
        count(C_LISTS_INIT);
        let free = addr_of_mut!(player_free_list);
        list_init(addr_of_mut!(party_list));
        list_init(free);
        let recs = addr_of_mut!(Players) as *mut Player;
        for i in 0..MAX_PLAYERS {
            let r = recs.add(i);
            (*r).next = (*free).next;
            (*(*free).next).prev = r;
            (*free).next = r;
            (*r).prev = free;
        }
        list_init(addr_of_mut!(player_list_other));
        party_lists_initialized = 1;
        party_leader = null_mut();
        cur_character = null_mut();
        rs_cb_pl_atexit(rs_party_lists_atexit_cleanup);
    }

    // ---- 0x433d10 party_lists_atexit_cleanup (static in the C++; registered by party_lists_init) ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_party_lists_atexit_cleanup() {
        count(C_LISTS_ATEXIT_CLEANUP);
        remove_list(addr_of_mut!(party_list));
        remove_list(addr_of_mut!(player_list_other));
    }

    // ---- 0x433d60 party_set_leader ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_party_set_leader(p: *mut Player) {
        set_leader(p)
    }
    unsafe fn set_leader(p: *mut Player) {
        count(C_SET_LEADER);
        if rs_cb_pl_obj_from_handle((*p).handle).is_null() {
            return;
        }
        if p == party_leader {
            make_leader(party_leader);
            return;
        }
        let c = rs_cb_pl_living_from_handle((*p).handle);
        if rd::<u32>(c, CH_AI_FLAGS) & AI_FLAG_PLAYER_CONTROL != 0 {
            return;
        }
        if !is_leader(p) && !party_leader.is_null() {
            drop_leader(party_leader);
        }

        party_leader = p;
        cur_character = c;
        make_leader(p);
        rs_cb_pl_interface_refresh_cur_screen();
        let head = addr_of_mut!(party_list);
        let mut q = (*head).next;
        while q != head {
            set_ai_control(q, q != party_leader);
            q = (*q).next;
        }
        if rd::<u32>(cur_character, CH_FLAGS) & CF_DEAD == 0 {
            wr::<i32>(ai_group_of(cur_character), GROUP_LEADER, rd::<i32>(cur_character, CH_HANDLE));
        }

        let ai = c.wrapping_add(CH_AI);
        rs_cb_pl_ai_goals_remove_type1(ai);
        if !rs_cb_pl_ai_is_disabled_any(ai) && !rs_cb_pl_ai_is_casting(ai) {
            rs_cb_pl_ai_go_idle(ai);
        }
        input_reset(party_leader);
        rs_cb_pl_ui_clear_pick_overrides();
        rs_cb_pl_world_pick_clear_filter();
        hud_target_mode = -1;
        rs_cb_pl_camera_set_target(cur_character);
        rs_cb_pl_levelrender_clear_draw_lists();
        if game_flags & GF_LEADER_SOUND != 0 {
            rs_cb_pl_game_play_sound(0x28, 1.0, 0.0, 0, 0);
        }
    }

    // ---- 0x433eb0 player_from_handle ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_player_from_handle(handle: i32) -> *mut Player {
        from_handle(handle)
    }
    unsafe fn from_handle(handle: i32) -> *mut Player {
        count(C_FROM_HANDLE);
        for head in [addr_of_mut!(party_list), addr_of_mut!(player_list_other)] {
            let mut p = (*head).next;
            while p != head {
                if (*p).handle == handle {
                    return p;
                }
                p = (*p).next;
            }
        }
        null_mut()
    }

    // ---- 0x433ef0 player_start_skill_cooldown ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_player_start_skill_cooldown(c: *mut u8, skill: i32) {
        count(C_START_SKILL_COOLDOWN);
        if Max_skills != 0 {
            return;
        }
        let p = from_handle(rd::<i32>(c, CH_HANDLE));
        if !p.is_null() {
            let timer = (addr_of_mut!((*p).skill_cooldown) as *mut i32).wrapping_offset(skill as isize);
            let rec = (addr_of_mut!(skill_table) as *mut u8).wrapping_offset(skill as isize * SKILL_INFO_SIZE);
            rs_cb_pl_set_timeout(timer, maths::cooldown_ms(rd::<i32>(rec, SI_RECOVERY)));
        }
    }

    /// The party message of a hero who leaves or joins (species 0..3 only).
    unsafe fn party_message(c: *mut u8, id: i32) {
        let species = species_of_info(rd::<*mut u8>(c, CH_INFO));
        if (0..=3).contains(&species) {
            let mut buf = [0 as c_char; 256];
            let fmt = rs_cb_pl_xstr(id);
            sprintf!(buf.as_mut_ptr(), fmt, rs_cb_pl_get_name(c));
            rs_cb_pl_hud_show_message(buf.as_ptr());
        }
    }

    /// The first record of the list whose character has this name (case-insensitive), with its character; the head
    /// when none has.
    unsafe fn find_by_name(head: *mut Player, name: *const c_char) -> (*mut Player, *mut u8) {
        let mut c = null_mut();
        let mut p = (*head).next;
        while p != head {
            c = rs_cb_pl_living_from_handle((*p).handle);
            if _stricmp(rs_cb_pl_get_name(c), name) == 0 {
                break;
            }
            p = (*p).next;
        }
        (p, c)
    }

    // ---- 0x433f40 party_remove_member ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_party_remove_member(name: *const c_char) -> bool {
        count(C_REMOVE_MEMBER);
        let head = addr_of_mut!(party_list);
        let (p, c) = find_by_name(head, name);
        if p == head {
            return false;
        }
        list_remove(p);
        list_append(addr_of_mut!(player_list_other), p);
        rs_cb_pl_ai_group_remove_member(c);
        // list_remove(c) on the object list, in the macro's order
        wr::<*mut u8>(rd::<*mut u8>(c, CH_PREV), CH_NEXT, rd::<*mut u8>(c, CH_NEXT));
        wr::<*mut u8>(rd::<*mut u8>(c, CH_NEXT), CH_PREV, rd::<*mut u8>(c, CH_PREV));
        wr::<*mut u8>(c, CH_NEXT, null_mut());
        wr::<*mut u8>(c, CH_PREV, null_mut());
        // the living list, by hand (the same order)
        wr::<*mut u8>(rd::<*mut u8>(c, CH_LIVE_PREV), CH_LIVE_NEXT, rd::<*mut u8>(c, CH_LIVE_NEXT));
        wr::<*mut u8>(rd::<*mut u8>(c, CH_LIVE_NEXT), CH_LIVE_PREV, rd::<*mut u8>(c, CH_LIVE_PREV));
        wr::<*mut u8>(c, CH_LIVE_NEXT, null_mut());
        wr::<*mut u8>(c, CH_LIVE_PREV, null_mut());
        wr::<u32>(c, CH_FLAGS, rd::<u32>(c, CH_FLAGS) | CF_LEFT_PARTY);

        party_message(c, 934);

        let mut q = (*head).next;
        while q != head {
            let m = rs_cb_pl_living_from_handle((*q).handle);
            let f = rd::<u32>(m, CH_FLAGS);
            if f & CF_DEAD == 0 && f & CF_LEFT_PARTY == 0 {
                set_leader(q);
                break;
            }
            q = (*q).next;
        }
        true
    }

    // ---- 0x4340d0 party_add_member ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_party_add_member(name: *const c_char) -> *mut Player {
        count(C_ADD_MEMBER);
        let other = addr_of_mut!(player_list_other);
        let (p, c) = find_by_name(other, name);
        if p == other {
            return null_mut();
        }
        list_remove(p);
        list_append(addr_of_mut!(party_list), p);
        rs_cb_pl_ai_group_add_member(ai_group_of(cur_character), c);

        let oal = addr_of_mut!(obj_active_list) as *mut u8;
        wr::<*mut u8>(c, CH_PREV, rd::<*mut u8>(oal, CH_PREV));
        wr::<*mut u8>(c, CH_NEXT, oal);
        wr::<*mut u8>(rd::<*mut u8>(oal, CH_PREV), CH_NEXT, c);
        wr::<*mut u8>(oal, CH_PREV, c);

        let f = rd::<u32>(c, CH_FLAGS);
        wr::<u32>(c, CH_FLAGS, f & !(CF_LEFT_PARTY | CF_HIDDEN | CF_SUMMONLIKE));
        if rd::<u32>(c, CH_FLAGS) & CF_DEAD != 0 {
            rs_cb_pl_resurrect(c);
        } else {
            let ll = addr_of_mut!(living_list) as *mut u8;
            wr::<*mut u8>(c, CH_LIVE_PREV, rd::<*mut u8>(ll, CH_LIVE_PREV));
            wr::<*mut u8>(c, CH_LIVE_NEXT, ll);
            wr::<*mut u8>(rd::<*mut u8>(ll, CH_LIVE_PREV), CH_LIVE_NEXT, c);
            wr::<*mut u8>(ll, CH_LIVE_PREV, c);
        }
        let hp = rs_cb_pl_get_max_stat(c, 0);
        wr::<f32>(c, CH_HP, hp as f32);
        let ap = rs_cb_pl_get_max_stat(c, 1);
        wr::<i16>(c, CH_AP, ap as i16);
        rs_cb_pl_clear_all_effects(c);
        set_ai_control(p, true);
        sort_by_species();

        party_message(c, 622);
        p
    }

    // ---- 0x434270 party_sort_by_species ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_party_sort_by_species() {
        sort_by_species()
    }
    unsafe fn sort_by_species() {
        count(C_SORT_BY_SPECIES);
        let mut sorted: [*mut Player; MAX_PLAYERS] = [null_mut(); MAX_PLAYERS];
        let head = addr_of_mut!(party_list);
        let mut p = (*head).next;
        while p != head {
            let c = rs_cb_pl_living_from_handle((*p).handle);
            if !c.is_null() {
                sorted[maths::sort_slot(species_of_info(rd::<*mut u8>(c, CH_INFO)))] = p;
            }
            p = (*p).next;
        }
        for s in sorted {
            if !s.is_null() {
                list_remove(s);
                list_append(head, s);
            }
        }
    }

    // ---- 0x434350 party_count_active ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_party_count_active() -> i32 {
        count(C_COUNT_ACTIVE);
        let mut n = 0;
        let head = addr_of_mut!(party_list);
        let mut p = (*head).next;
        while p != head {
            let c = rs_cb_pl_living_from_handle((*p).handle);
            if !c.is_null() {
                let f = rd::<u32>(c, CH_FLAGS);
                if (cur_level_index == 4 || f & CF_HIDDEN == 0) && f & CF_LEFT_PARTY == 0 {
                    n += 1;
                }
            }
            p = (*p).next;
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn char_info_index_is_exact_division() {
        let base = 0x6d_7e50usize;
        for i in [0usize, 1, 2, 77, 255] {
            assert_eq!(char_info_index(base + i * 0x488, base), i as i32);
        }
        // 145 * INV145 == 1 (mod 2^32)
        assert_eq!(145i32.wrapping_mul(INV145), 1);
    }

    #[test]
    fn sort_slots() {
        assert_eq!([0, 1, 2, 3, 4, -1, 99].map(sort_slot), [0, 3, 1, 2, 4, 4, 4]);
    }

    #[test]
    fn cooldown_wraps() {
        assert_eq!(cooldown_ms(3), 3000);
        assert_eq!(cooldown_ms(3_000_000), 3_000_000i32.wrapping_mul(1000));
    }
}
