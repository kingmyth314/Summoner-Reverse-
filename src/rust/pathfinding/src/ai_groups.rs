//! Round 3 of the parallel Rust port (2026-12-14): the AI groups unit of Sum.exe
//! (game/unnamed_ai_groups_0x492b00.cpp, 0x492b00-0x493e41): ten groups of up to six members that share an enemy
//! list and think together (who attacks whom, the casters' support spells), and the party_controller_check console
//! toggle.
//!
//! **Rust owns the unit's data** (src/rust/notes/objects-design.md): `ai_groups[10]`, `ai_think_enemies[10]`,
//! `ai_think_num_members` and `ai_think_members[6]` are `#[no_mangle]` statics under their C names; the C++
//! declarations (engine/ai/ai.h) resolve to them. Every Character's `ai.group` points into `ai_groups`, and C++ outside
//! the unit writes through it (player.cpp the leader, level_scripts.cpp the flags and timer after a load) and reads it
//! by name (the save's write_groups): that is the same memory. `Party_controller_check` and the console object stay C++.
//! The groups start as the C++ array constructor leaves them: zero, each timer -1 (GameTimer::GameTimer).
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD), read in the clang x64 assembly (2026-12-14):
//! - ai_group_combat_think's `a / b > 0.4f` and ai_group_think_caster's `ap / max > 0.25f` and `foe / own > 3.0f`
//!   divide in f64 and compare unrounded; `frac = hp / (float)max` is a float division (stored);
//! - the caster's score `(float)n * 10 + (30 - frac * 30)` is evaluated in f64 and rounded once at the store;
//!   `own += rating`, `total += score`, `score /= total` are float operations;
//! - ai_group_collect_enemies' dot product `dir.x * f.x + dir.z * f.z + dir.y * f.y` is f64 in that order (against
//!   the double of 0.71f); the direction's components are float differences; `fabsf` takes the float difference.
//! The FIXED_BUILD forms: G211 (think_style1 returns after its order), C210 (think_caster counts a member once),
//! G210 (collect_enemies' detection cone `>= 0.71`).
//!
//! The C++ objects (Character, ai_state, ai_goal, char_info, boss_target, Player) are read through byte offsets; the
//! same numbers are static_asserts in src/decomp/include/engine/rust/ai_groups_rust.h. Calls out of the unit go through
//! `extern "C"` shims `rs_cb_ag_*` (modern/rust_ai_groups.cpp); calls between the unit's functions are plain Rust calls
//! (each counts in `rs_ai_groups_counters`, as the C++'s calls through the public names do).
//!
//! `cargo test` builds the data and its layout asserts only (the game part refers to C++ globals and shims).

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

use core::ptr::null_mut;

/// One group (ai_group, 0x54 bytes in both builds: no pointer in it).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AiGroup {
    pub count: i32,
    pub members: [i32; 6],
    pub num_enemies: i32,
    pub enemies: [i32; 10],
    pub leader: i32,
    pub flags: u32,
    /// GameTimer::value (-1 invalid)
    pub timer: i32,
}
const _: () = assert!(core::mem::size_of::<AiGroup>() == 0x54);
const _: () = assert!(core::mem::offset_of!(AiGroup, members) == 4 && core::mem::offset_of!(AiGroup, num_enemies) == 0x1c);
const _: () = assert!(core::mem::offset_of!(AiGroup, enemies) == 0x20 && core::mem::offset_of!(AiGroup, leader) == 0x48);
const _: () = assert!(core::mem::offset_of!(AiGroup, flags) == 0x4c && core::mem::offset_of!(AiGroup, timer) == 0x50);

#[repr(C, align(16))]
pub struct AiGroups(pub [AiGroup; 10]);
#[repr(C, align(16))]
pub struct ThinkEnemies(pub [*mut u8; 10]);
#[repr(C, align(16))]
pub struct ThinkMembers(pub [*mut u8; 6]);

const EMPTY_GROUP: AiGroup = AiGroup { count: 0, members: [0; 6], num_enemies: 0, enemies: [0; 10], leader: 0, flags: 0, timer: -1 };

#[no_mangle]
pub static mut ai_groups: AiGroups = AiGroups([EMPTY_GROUP; 10]);
#[no_mangle]
pub static mut ai_think_enemies: ThinkEnemies = ThinkEnemies([null_mut(); 10]);
#[no_mangle]
pub static mut ai_think_num_members: i32 = 0;
#[no_mangle]
pub static mut ai_think_members: ThinkMembers = ThinkMembers([null_mut(); 6]);

/// The Rust's sizes of what it owns, for the glue's first-frame check: ai_groups, ai_think_enemies,
/// ai_think_members, sizeof(ai_group).
/// 16-byte aligned: the C++ reads it as an extern array of 32 bytes (clang may use movdqa).
#[repr(C, align(16))]
pub struct AiGroupsLayout(pub [i64; 4]);
#[no_mangle]
pub static rs_ai_groups_layout: AiGroupsLayout = AiGroupsLayout([
    (10 * core::mem::size_of::<AiGroup>()) as i64,
    core::mem::size_of::<ThinkEnemies>() as i64,
    core::mem::size_of::<ThinkMembers>() as i64,
    core::mem::size_of::<AiGroup>() as i64,
]);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_start_as_the_cpp_constructor_leaves_them() {
        let g = EMPTY_GROUP;
        assert_eq!((g.count, g.flags, g.timer), (0, 0, -1));
        assert!(core::mem::size_of::<AiGroups>() >= 840); // 848: padded to the 16-byte alignment
        assert_eq!(core::mem::size_of::<ThinkEnemies>(), 80);
        assert_eq!(core::mem::size_of::<ThinkMembers>(), 48);
        assert_eq!(rs_ai_groups_layout.0, [840, 80, 48, 84]);
        assert_eq!(core::mem::align_of::<AiGroupsLayout>(), 16);
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::*;
    use core::ptr::addr_of_mut;

    // ---- The counters (address order; the glue's names follow it) ---------------------------------------------
    pub const C_RESET: usize = 0;
    pub const C_RESTART_TIMERS: usize = 1;
    pub const C_CREATE: usize = 2;
    pub const C_ADD_MEMBER: usize = 3;
    pub const C_REMOVE_MEMBER: usize = 4;
    pub const C_FRAME: usize = 5;
    pub const C_COMBAT_THINK: usize = 6;
    pub const C_COUNT_HELPLESS: usize = 7;
    pub const C_IS_HELPLESS: usize = 8;
    pub const C_SKIPS_ORDERS: usize = 9;
    pub const C_STYLE0: usize = 10;
    pub const C_ORDER_ATTACK: usize = 11;
    pub const C_STYLE1: usize = 12;
    pub const C_STYLE2: usize = 13;
    pub const C_CASTER: usize = 14;
    pub const C_COLLECT_ENEMIES: usize = 15;
    pub const C_SHUFFLE: usize = 16;
    pub const C_CMD: usize = 17;
    /// Event: ai_group_remove_member's `members[j] = -1` landed outside members[0..6] (on num_enemies or beyond).
    pub const E_REMOVE_WRITES_PAST: usize = 18;
    pub const C_COUNT: usize = 19;

    rs_counters!(rs_ai_groups_counters, AiGroupsCounters, C_COUNT);

    // ---- The C++ layouts (64-bit; static_asserts in engine/rust/ai_groups_rust.h) ------------------------------
    type Ch = *mut u8;
    const CH_TYPE: usize = 24;
    const CH_POS: usize = 28;
    const CH_FVEC: usize = 72 + 24;
    const CH_HANDLE: usize = 144;
    const CH_OBJ_FLAGS: usize = 148;
    const CH_LIVE_NEXT: usize = 816;
    const CH_FLAGS: usize = 832;
    const CH_AI: usize = 840;
    const CH_COMBAT: usize = 1448;
    const CH_HP: usize = 1628;
    const CH_AP: usize = 1634;
    const CH_INFO: usize = 1928;
    const AI_FLAGS: usize = 88;
    const AI_TARGET: usize = 104;
    const AI_GOAL0_FLAGS: usize = 152 + 4;
    const AI_GROUP: usize = 456;
    const INFO_FOV: usize = 704;
    const INFO_DETECTION: usize = 708;
    const BT_SIZE: usize = 24;
    const BT_CHARACTER: usize = 0;
    const BT_SCORE: usize = 12;
    const BT_FLAGS: usize = 16;
    // ai_group (as bytes, for the C++'s unchecked indexes)
    const G_COUNT: usize = 0;
    const G_MEMBERS: usize = 4;
    const G_NUM_ENEMIES: usize = 0x1c;
    const G_ENEMIES: usize = 0x20;
    const G_LEADER: usize = 0x48;
    const G_FLAGS: usize = 0x4c;
    const G_TIMER: usize = 0x50;
    // constants
    const GF_SINGLE_PLAYER: i32 = 1;
    const GF_MULTIPLAYER: i32 = 2;
    const AI_GROUP_PARTY: u32 = 1;
    const AI_GROUP_FIGHTING: u32 = 4;
    const AI_GROUP_COMBAT_SET: u32 = 8;
    const AI_GROUP_LOCAL: u32 = 16;
    const AI_FLAG_PLAYER_CONTROL: u32 = 1;
    const CF_COMBAT_READY: u32 = 1;
    const CF_SUMMONLIKE: u32 = 2;
    const STATUS_SILENCE: i32 = 1;
    const STATUS_BLESS: i32 = 4;
    const STATUS_INVISIBLE: i32 = 8;
    const STATUS_SLEEP: i32 = 9;
    const STATUS_PARALYZE: i32 = 10;
    const STATUS_ICE_COFFIN: i32 = 16;
    const STATUS_BLIND: i32 = 0;
    const AI_STATE_DISABLED: i32 = 8;
    const CHAR_TYPE_PARTY: i32 = 7;
    const CHAR_TYPE_4: i32 = 4;
    const SPELL_GROUP_SUPPORT: i32 = 0x15;
    const SPELL_MEMBER_SUPPORT: i32 = 0x13;
    const ARG_NONE: u32 = 0x01;
    const ARG_TRUE: u32 = 0x40;
    const ARG_FALSE: u32 = 0x80;

    #[inline(always)]
    unsafe fn rd<T: Copy>(p: *const u8, off: usize) -> T {
        (p.add(off) as *const T).read_unaligned()
    }
    #[inline(always)]
    unsafe fn wr<T>(p: *mut u8, off: usize, v: T) {
        (p.add(off) as *mut T).write_unaligned(v)
    }
    #[inline(always)]
    fn w(x: f32) -> f64 {
        x as f64
    }
    #[inline(always)]
    unsafe fn ai(c: Ch) -> *mut u8 {
        c.add(CH_AI)
    }
    // the group's fields at any index, as the C++ indexes them (no check beyond its own)
    #[inline(always)]
    unsafe fn member(g: *mut u8, i: i32) -> *mut i32 {
        (g.add(G_MEMBERS) as *mut i32).offset(i as isize)
    }
    #[inline(always)]
    unsafe fn enemy_handle(g: *mut u8, i: i32) -> *mut i32 {
        (g.add(G_ENEMIES) as *mut i32).offset(i as isize)
    }
    #[inline(always)]
    unsafe fn think_enemy(i: i32) -> *mut Ch {
        (addr_of_mut!(ai_think_enemies) as *mut Ch).offset(i as isize)
    }
    #[inline(always)]
    unsafe fn think_member(i: i32) -> *mut Ch {
        (addr_of_mut!(ai_think_members) as *mut Ch).offset(i as isize)
    }
    #[inline(always)]
    unsafe fn group(i: usize) -> *mut u8 {
        (addr_of_mut!(ai_groups) as *mut u8).add(i * 0x54)
    }
    #[inline(always)]
    unsafe fn ne(g: *mut u8) -> i32 {
        rd(g, G_NUM_ENEMIES)
    }
    #[inline(always)]
    unsafe fn gflags(g: *mut u8) -> u32 {
        rd(g, G_FLAGS)
    }
    #[inline(always)]
    unsafe fn set_gflags(g: *mut u8, f: u32) {
        wr(g, G_FLAGS, f)
    }
    #[inline(always)]
    unsafe fn aiflags_or(c: Ch, v: u32) {
        wr(c, CH_AI + AI_FLAGS, rd::<u32>(c, CH_AI + AI_FLAGS) | v)
    }
    #[inline(always)]
    unsafe fn aiflags_and(c: Ch, v: u32) {
        wr(c, CH_AI + AI_FLAGS, rd::<u32>(c, CH_AI + AI_FLAGS) & v)
    }

    extern "C" {
        static mut living_list: u8;
        static mut cur_character: Ch;
        static mut game_flags: i32;
        static mut Party_controller_check: bool;
        static mut calling_a_command_function: i32;
        static mut doing_help_for_comand: i32;
        static mut checking_status_for_command: i32;
        static mut arg_type: u32;

        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_living_from_handle")] fn rs_cb_ag_living_from_handle(h: i32) -> Ch;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_mem_time_gt_invalidate")] fn rs_cb_ag_timer_invalidate(t: *mut u8);
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_cb_ag_timer_set(t: *mut u8, ms: i32);
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_mem_time_gt_SetRandomTimeout")] fn rs_cb_ag_timer_set_random(t: *mut u8, min_ms: i32, max_ms: i32);
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_mem_time_gt_elapsed")] fn rs_cb_ag_timer_elapsed(t: *mut u8) -> bool;
        fn rs_cb_ag_mp_local_flag1() -> bool;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_char_harm_has_status")] fn rs_cb_ag_has_status(c: Ch, id: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_ai_get_combat_style")] fn rs_cb_ag_get_combat_style(ai: *mut u8) -> i32;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_char_harm_get_max_stat")] fn rs_cb_ag_get_max_stat(c: Ch, stat: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_char_motion_has_line_of_sight_to")] fn rs_cb_ag_has_line_of_sight_to(c: Ch, t: Ch) -> bool;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_goals_doors_goals_remove_type1")] fn rs_cb_ag_goals_remove_type1(ai: *mut u8);
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_ai_is_mode")] fn rs_cb_ag_is_mode(ai: *mut u8, mode: i32, sub: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_vq_distance")] fn rs_cb_ag_distance(a: *const f32, b: *const f32) -> f32;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_gameplay_combat_mode_set")] fn rs_cb_ag_combat_mode_set(on: bool);
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_ai_add_attack")] fn rs_cb_ag_add_attack(ai: *mut u8, t: Ch, priority: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_goals_doors_process_goals")] fn rs_cb_ag_process_goals(ai: *mut u8);
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_ai_count_engaged_attackers")] fn rs_cb_ag_count_engaged_attackers(ai: *mut u8, ignore_goals: bool) -> i32;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_ai_is_casting")] fn rs_cb_ag_is_casting(ai: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_ai_count_attackers")] fn rs_cb_ag_count_attackers(ai: *mut u8) -> i32;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_char_harm_can_cast_spell")] fn rs_cb_ag_can_cast_spell(c: Ch, spell: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_ac_choose_support_spell")] fn rs_cb_ag_choose_support_spell(ai: *mut u8, list: *mut u8, n: i32, chosen: *mut *mut u8) -> i32;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_ai_add_cast_spell")] fn rs_cb_ag_add_cast_spell(ai: *mut u8, spell: i32, priority: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_ai_add_cast_at_target")] fn rs_cb_ag_add_cast_at_target(ai: *mut u8, spell: i32, t: Ch, priority: i32) -> i32;
        fn rs_cb_ag_attack_rating(combat: *mut u8) -> f32;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_engine_misc_frand")] fn rs_cb_ag_frand() -> f32;
        fn rs_cb_ag_player_flag4(h: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_char_records_is_enemy")] fn rs_cb_ag_is_enemy(c: Ch, o: Ch) -> bool;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_vq_v3_normalize")] fn rs_cb_ag_normalize(v: *mut f32);
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rand")] fn rs_cb_ag_rand() -> i32;
        #[cfg_attr(feature = "retired_ai_groups", link_name = "rs_console_saves_process_command")] fn rs_cb_ag_process_command(mask: u32);
        fn rs_cb_ag_cmd_help();
        fn rs_cb_ag_cmd_status();
    }

    // ---- The functions (address order) -------------------------------------------------------------------------

    /// 0x492b30 ai_groups_reset.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_groups_reset() {
        count(C_RESET);
        for i in 0..10 {
            let g = group(i);
            wr(g, G_COUNT, 0i32);
            wr(g, G_FLAGS, 0u32);
            rs_cb_ag_timer_invalidate(g.add(G_TIMER));
        }
    }

    /// 0x492b60 ai_groups_restart_timers.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_groups_restart_timers() {
        count(C_RESTART_TIMERS);
        for i in 0..10 {
            let g = group(i);
            if rd::<i32>(g, G_COUNT) > 0 && (gflags(g) & AI_GROUP_PARTY) != 0 {
                rs_cb_ag_timer_set(g.add(G_TIMER), 0);
            } else {
                rs_cb_ag_timer_invalidate(g.add(G_TIMER));
                wr(g, G_COUNT, 0i32);
            }
        }
    }

    /// 0x492ba0 ai_group_create.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_group_create(c: Ch) -> *mut u8 {
        count(C_CREATE);
        let mut i = 0;
        while i < 10 {
            if rd::<i32>(group(i), G_COUNT) == 0 {
                break;
            }
            i += 1;
        }
        if i == 10 {
            return null_mut();
        }
        let g = group(i);
        wr(g, G_COUNT, rd::<i32>(g, G_COUNT).wrapping_add(1));
        wr(g, G_MEMBERS, rd::<i32>(c, CH_HANDLE));
        wr(g, G_LEADER, rd::<i32>(c, CH_HANDLE));
        rs_cb_ag_timer_set(g.add(G_TIMER), 0);
        wr(c, CH_AI + AI_GROUP, g);
        if rd::<i32>(c, CH_TYPE) == CHAR_TYPE_PARTY {
            set_gflags(g, gflags(g) | AI_GROUP_PARTY);
        }
        if game_flags & GF_MULTIPLAYER != 0 {
            let party = gflags(g) & AI_GROUP_PARTY != 0;
            if (party && c == cur_character) || (!party && rs_cb_ag_mp_local_flag1()) {
                set_gflags(g, gflags(g) | AI_GROUP_LOCAL);
            }
        }
        g
    }

    /// 0x492c50 ai_group_add_member.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_group_add_member(g: *mut u8, c: Ch) {
        count(C_ADD_MEMBER);
        if rd::<i32>(g, G_COUNT) == 6 {
            return;
        }
        let mut i = 0;
        while i < rd::<i32>(g, G_COUNT) {
            if *member(g, i) == rd::<i32>(c, CH_HANDLE) {
                return;
            }
            i += 1;
        }
        *member(g, rd(g, G_COUNT)) = rd(c, CH_HANDLE);
        wr(g, G_COUNT, rd::<i32>(g, G_COUNT).wrapping_add(1));
        wr(c, CH_AI + AI_GROUP, g);
    }

    /// 0x492ca0 ai_group_remove_member. The -1 after the shift goes to members[j] with j >= 6 (num_enemies, or
    /// enemies[0] for a full group without the member), as the C++ indexes with the loop variable after the loop.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_group_remove_member(c: Ch) {
        count(C_REMOVE_MEMBER);
        let g: *mut u8 = rd(c, CH_AI + AI_GROUP);
        if g.is_null() {
            return;
        }
        wr(c, CH_AI + AI_GROUP, null_mut::<u8>());
        if rd::<i32>(g, G_COUNT) == 1 {
            wr(g, G_FLAGS, 0u32);
            wr(g, G_COUNT, 0i32);
            wr(g, G_LEADER, -1i32);
            return;
        }
        let mut i = 0;
        while i < rd::<i32>(g, G_COUNT) {
            if *member(g, i) == rd::<i32>(c, CH_HANDLE) {
                break;
            }
            i += 1;
        }
        let mut j = i + 1;
        while j < 6 {
            *member(g, j - 1) = *member(g, j);
            j += 1;
        }
        if j >= 6 {
            count(E_REMOVE_WRITES_PAST);
        }
        *member(g, j) = -1;
        wr(g, G_COUNT, rd::<i32>(g, G_COUNT).wrapping_sub(1));
        if rd::<i32>(g, G_LEADER) == rd::<i32>(c, CH_HANDLE) {
            wr(g, G_LEADER, *member(g, 0));
        }
    }

    /// 0x492d30 ai_groups_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_groups_frame() {
        count(C_FRAME);
        for i in 0..10 {
            let g = group(i);
            if !rs_cb_ag_timer_elapsed(g.add(G_TIMER)) {
                continue;
            }
            if (game_flags & GF_MULTIPLAYER) != 0 && (gflags(g) & AI_GROUP_LOCAL) == 0 {
                continue;
            }
            set_gflags(g, gflags(g) & !AI_GROUP_COMBAT_SET);
            collect_enemies(g);
            combat_think(g);
            if gflags(g) & AI_GROUP_FIGHTING == 0 {
                rs_cb_ag_timer_set_random(g.add(G_TIMER), 1500, 2500);
            } else {
                rs_cb_ag_timer_set(g.add(G_TIMER), 1000);
            }
        }
    }

    unsafe fn combat_think(g: *mut u8) {
        count(C_COMBAT_THINK);
        let mut i = 0;
        while i < ai_think_num_members {
            if *think_member(i) == cur_character {
                i += 1;
                continue;
            }
            if count_helpless(g) < ne(g) && !skips_group_orders(*think_member(i)) {
                aiflags_and(*think_member(i), !0x10);
            }
            let style = rs_cb_ag_get_combat_style(ai(*think_member(i)));
            if (style == 4 || style == 5)
                && !rs_cb_ag_has_status(*think_member(i), STATUS_SILENCE)
                && (rd::<u32>(*think_member(i), CH_AI + AI_FLAGS) & 0x80) != 0
            {
                let max_ap = rs_cb_ag_get_max_stat(*think_member(i), 1);
                let a = rd::<i16>(*think_member(i), CH_AP) as f32;
                let b = max_ap as f32;
                // `a / b > 0.4f`: the division in double, unrounded
                if w(a) / w(b) > w(0.4f32) {
                    aiflags_and(*think_member(i), !0x80);
                }
            }
            if style == 3 || style == 5 {
                think_caster(*think_member(i), g, 1);
                let tgt: i32 = rd(*think_member(i), CH_AI + AI_TARGET);
                if tgt != -1 {
                    let t = rs_cb_ag_living_from_handle(tgt);
                    if !t.is_null() && !rs_cb_ag_has_line_of_sight_to(*think_member(i), t) {
                        wr(*think_member(i), CH_AI + AI_TARGET, -1i32);
                        rs_cb_ag_goals_remove_type1(ai(*think_member(i)));
                    }
                }
            }
            i += 1;
        }
        if ne(g) == 0 {
            set_gflags(g, gflags(g) & !AI_GROUP_FIGHTING);
            return;
        }
        let mut i = 0;
        while i < ai_think_num_members {
            let m = *think_member(i);
            if rd::<i32>(m, CH_TYPE) != CHAR_TYPE_4 && rs_cb_ag_get_combat_style(ai(m)) == 0 {
                think_style0(m, g);
            }
            i += 1;
        }
        let mut i = 0;
        while i < ai_think_num_members {
            let m = *think_member(i);
            if rd::<i32>(m, CH_TYPE) != CHAR_TYPE_4 && rs_cb_ag_get_combat_style(ai(m)) == 1 {
                think_style1(m, g);
            }
            i += 1;
        }
        let mut i = 0;
        while i < ai_think_num_members {
            let m = *think_member(i);
            if rd::<i32>(m, CH_TYPE) != CHAR_TYPE_4 {
                let style = rs_cb_ag_get_combat_style(ai(m));
                if style == 2 || style == 4 {
                    think_style2(m, g);
                }
            }
            i += 1;
        }
        let mut i = 0;
        while i < ai_think_num_members {
            let m = *think_member(i);
            if rd::<i32>(m, CH_TYPE) != CHAR_TYPE_4 {
                let style = rs_cb_ag_get_combat_style(ai(m));
                if style == 3 || style == 5 {
                    think_caster(m, g, 0);
                }
            }
            i += 1;
        }
    }
    /// 0x492db0 ai_group_combat_think.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_group_combat_think(g: *mut u8) {
        combat_think(g);
    }

    unsafe fn count_helpless(g: *mut u8) -> i32 {
        count(C_COUNT_HELPLESS);
        let mut n = 0;
        let mut i = 0;
        while i < ne(g) {
            if is_helpless(*think_enemy(i)) != 0 {
                n += 1;
            }
            i += 1;
        }
        n
    }
    /// 0x493000 ai_group_count_helpless.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_group_count_helpless(g: *mut u8) -> i32 {
        count_helpless(g)
    }

    unsafe fn is_helpless(c: Ch) -> i32 {
        count(C_IS_HELPLESS);
        if c.is_null()
            || rs_cb_ag_has_status(c, STATUS_SLEEP)
            || rs_cb_ag_has_status(c, STATUS_PARALYZE)
            || rs_cb_ag_has_status(c, STATUS_ICE_COFFIN)
        {
            return 1;
        }
        0
    }
    /// 0x493040 character_is_helpless.
    #[no_mangle]
    pub unsafe extern "C" fn rs_character_is_helpless(c: Ch) -> i32 {
        is_helpless(c)
    }

    unsafe fn skips_group_orders(c: Ch) -> bool {
        count(C_SKIPS_ORDERS);
        if rd::<i32>(c, CH_TYPE) == CHAR_TYPE_PARTY {
            if rd::<u32>(c, CH_AI + AI_FLAGS) & AI_FLAG_PLAYER_CONTROL != 0 {
                return true;
            }
            if rs_cb_ag_player_flag4(rd(c, CH_HANDLE)) {
                return true;
            }
        }
        (rd::<u32>(c, CH_AI + AI_GOAL0_FLAGS) >> 8) & 1 != 0
    }
    /// 0x493080 ai_member_skips_group_orders.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_member_skips_group_orders(c: Ch) -> bool {
        skips_group_orders(c)
    }

    // The tests every style pass starts with (the order differs per style; each function writes its own).
    #[inline(always)]
    unsafe fn has_live_target(c: Ch) -> bool {
        let t: i32 = rd(c, CH_AI + AI_TARGET);
        t != -1 && !rs_cb_ag_living_from_handle(t).is_null()
    }

    unsafe fn think_style0(c: Ch, g: *mut u8) {
        count(C_STYLE0);
        if skips_group_orders(c) {
            return;
        }
        if has_live_target(c) {
            return;
        }
        if rs_cb_ag_has_status(c, STATUS_INVISIBLE) || rs_cb_ag_has_status(c, STATUS_SLEEP) {
            return;
        }
        if rd::<u32>(c, CH_FLAGS) & CF_SUMMONLIKE != 0 {
            return;
        }
        if rs_cb_ag_is_mode(ai(c), AI_STATE_DISABLED, -1) {
            return;
        }
        if ne(g) == 1 {
            order_attack(c, *think_enemy(0), g, true);
            return;
        }
        let mut best: Ch = null_mut();
        let mut best_dist: f32 = -1.0;
        let mut i = 0;
        while i < ne(g) {
            let e = *think_enemy(i);
            if !e.is_null() && is_helpless(e) == 0 {
                let d = rs_cb_ag_distance(c.add(CH_POS) as *const f32, e.add(CH_POS) as *const f32);
                if best.is_null() || d < best_dist {
                    best_dist = d;
                    best = e;
                }
            }
            i += 1;
        }
        if !best.is_null() {
            order_attack(c, best, g, false);
            return;
        }
        if !(*think_enemy(0)).is_null() {
            order_attack(c, *think_enemy(0), g, true);
        }
    }
    /// 0x4930d0 ai_group_think_style0.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_group_think_style0(c: Ch, g: *mut u8) {
        think_style0(c, g);
    }

    unsafe fn order_attack(c: Ch, target: Ch, g: *mut u8, mark: bool) {
        count(C_ORDER_ATTACK);
        if (gflags(g) & AI_GROUP_PARTY) != 0
            && (rd::<u32>(c, CH_FLAGS) & CF_COMBAT_READY) == 0
            && (gflags(g) & AI_GROUP_COMBAT_SET) == 0
        {
            rs_cb_ag_combat_mode_set(true);
            set_gflags(g, gflags(g) | AI_GROUP_COMBAT_SET);
        }
        rs_cb_ag_add_attack(ai(c), target, 1000);
        rs_cb_ag_process_goals(ai(c));
        if mark {
            aiflags_or(c, 0x10);
        }
    }
    /// 0x493220 ai_group_order_attack.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_group_order_attack(c: Ch, target: Ch, g: *mut u8, mark: bool) {
        order_attack(c, target, g, mark);
    }

    unsafe fn think_style1(c: Ch, g: *mut u8) {
        count(C_STYLE1);
        if skips_group_orders(c) {
            return;
        }
        if rs_cb_ag_has_status(c, STATUS_INVISIBLE) || rs_cb_ag_has_status(c, STATUS_SLEEP) {
            return;
        }
        if rd::<u32>(c, CH_FLAGS) & CF_SUMMONLIKE != 0 {
            return;
        }
        if rs_cb_ag_is_mode(ai(c), AI_STATE_DISABLED, -1) {
            return;
        }
        if ne(g) == 1 {
            order_attack(c, *think_enemy(0), g, true);
            return;
        }
        let mut i = 0;
        while i < ne(g) {
            let e = *think_enemy(i);
            if !e.is_null() {
                let et: i32 = rd(e, CH_AI + AI_TARGET);
                if et != -1 {
                    let t = rs_cb_ag_living_from_handle(et);
                    if !t.is_null() && is_helpless(t) == 0 {
                        let style = rs_cb_ag_get_combat_style(ai(t));
                        if rd::<*mut u8>(t, CH_AI + AI_GROUP) == g && (style == 3 || style == 2 || style == 4 || style == 5) {
                            order_attack(c, e, g, false);
                            aiflags_or(c, 0x10);
                            return;
                        }
                    }
                }
            }
            i += 1;
        }
        let mut best: Ch = null_mut();
        let mut engaged: Ch = null_mut();
        let mut first: Ch = null_mut();
        let mut best_dist: f32 = -1.0;
        if has_live_target(c) {
            return;
        }
        let mut i = 0;
        while i < ne(g) {
            let e = *think_enemy(i);
            if e.is_null() {
                return;
            }
            if is_helpless(e) != 0 {
                i += 1;
                continue;
            }
            if first.is_null() {
                first = e;
            }
            let n = rs_cb_ag_count_engaged_attackers(ai(e), false);
            if n > 0 {
                if n < 10 {
                    engaged = e;
                }
                i += 1;
                continue;
            }
            let d = rs_cb_ag_distance(c.add(CH_POS) as *const f32, e.add(CH_POS) as *const f32);
            if best.is_null() || d < best_dist {
                best_dist = d;
                best = e;
            }
            i += 1;
        }
        let mut lowest: f32 = 1.0;
        if best.is_null() {
            let mut i = 0;
            while i < ai_think_num_members {
                let m = *think_member(i);
                let mt: i32 = rd(m, CH_AI + AI_TARGET);
                if mt != -1 {
                    let frac = (w(rd::<f32>(m, CH_HP)) / w(rs_cb_ag_get_max_stat(m, 0) as f32)) as f32;
                    if frac < lowest {
                        lowest = frac;
                        best = rs_cb_ag_living_from_handle(mt);
                    }
                }
                i += 1;
            }
        }
        if best.is_null() || is_helpless(best) != 0 {
            best = engaged;
        }
        if !best.is_null() && is_helpless(best) != 0 {
            best = first;
        }
        // FIXED_BUILD: G211 SupportAiTarget (return after the order)
        if !best.is_null() {
            order_attack(c, best, g, false);
            return;
        }
        if !(*think_enemy(0)).is_null() {
            order_attack(c, *think_enemy(0), g, true);
        }
    }
    /// 0x493290 ai_group_think_style1.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_group_think_style1(c: Ch, g: *mut u8) {
        think_style1(c, g);
    }

    unsafe fn think_style2(c: Ch, g: *mut u8) {
        count(C_STYLE2);
        if skips_group_orders(c) {
            return;
        }
        if has_live_target(c) {
            return;
        }
        if rs_cb_ag_has_status(c, STATUS_INVISIBLE) || rs_cb_ag_has_status(c, STATUS_SLEEP) {
            return;
        }
        if rd::<u32>(c, CH_FLAGS) & CF_SUMMONLIKE != 0 {
            return;
        }
        if rs_cb_ag_is_mode(ai(c), AI_STATE_DISABLED, -1) {
            return;
        }
        if ne(g) == 1 {
            order_attack(c, *think_enemy(0), g, true);
            return;
        }
        let mut first: Ch = null_mut();
        let mut target: Ch = null_mut();
        let mut i = 0;
        while i < ne(g) {
            let e = *think_enemy(i);
            if e.is_null() {
                return;
            }
            if is_helpless(e) != 0 {
                return;
            }
            if first.is_null() {
                first = e;
            }
            if rs_cb_ag_count_engaged_attackers(ai(e), false) > 0 {
                target = e;
                break;
            }
            i += 1;
        }
        if target.is_null() {
            target = first;
        }
        if !target.is_null() {
            order_attack(c, target, g, false);
            return;
        }
        if !(*think_enemy(0)).is_null() {
            order_attack(c, *think_enemy(0), g, true);
        }
    }
    /// 0x493570 ai_group_think_style2.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_group_think_style2(c: Ch, g: *mut u8) {
        think_style2(c, g);
    }

    unsafe fn think_caster(c: Ch, g: *mut u8, first_pass: i32) {
        count(C_CASTER);
        // boss_target list[6] (0x18 bytes each in the 64-bit build); the C++'s stack bytes are uninitialised where
        // the code does not write them (the dist field; the records past the member count): zero here
        let mut list = [0u8; BT_SIZE * 6];
        let lp = list.as_mut_ptr();
        let rec = |i: i32| lp.add(i as usize * BT_SIZE);
        if skips_group_orders(c) {
            return;
        }
        if rs_cb_ag_has_status(c, STATUS_INVISIBLE) || rs_cb_ag_has_status(c, STATUS_SLEEP) {
            return;
        }
        if rd::<u32>(c, CH_FLAGS) & CF_SUMMONLIKE != 0 {
            return;
        }
        let a = ai(c);
        if rs_cb_ag_is_casting(a) {
            return;
        }
        if rs_cb_ag_is_mode(a, AI_STATE_DISABLED, -1) {
            return;
        }
        if rs_cb_ag_count_attackers(a) > 0 {
            return;
        }
        let can_group = rs_cb_ag_can_cast_spell(c, SPELL_GROUP_SUPPORT);
        let can_member = rs_cb_ag_can_cast_spell(c, SPELL_MEMBER_SUPPORT);
        let ap = rd::<i16>(c, CH_AP) as f32;
        // `ap / (float)max > 0.25f`: the division in double, unrounded
        let has_ap = w(ap) / w(rs_cb_ag_get_max_stat(c, 1) as f32) > 0.25;
        let mut i = 0;
        while i < ai_think_num_members {
            wr(rec(i), BT_CHARACTER, *think_member(i));
            wr(rec(i), BT_SCORE, 0.0f32);
            wr(rec(i), BT_FLAGS, 0u32);
            i += 1;
        }
        if has_ap {
            let mut chosen: *mut u8 = null_mut();
            let spell = rs_cb_ag_choose_support_spell(a, lp, ai_think_num_members, &mut chosen);
            if spell != -1 {
                if chosen.is_null() {
                    rs_cb_ag_add_cast_spell(a, spell, 999999);
                } else {
                    rs_cb_ag_add_cast_at_target(a, spell, rd(chosen, BT_CHARACTER), 999999);
                }
                rs_cb_ag_process_goals(a);
                return;
            }
            if first_pass != 0 {
                return;
            }
            let mut foe: f32 = 0.0;
            let mut own: f32 = 0.0;
            let mut i = 0;
            while i < ai_think_num_members {
                own = (w(own) + w(rs_cb_ag_attack_rating((*think_member(i)).add(CH_COMBAT)))) as f32;
                i += 1;
            }
            let mut i = 0;
            while i < ne(g) {
                foe = (w(foe) + w(rs_cb_ag_attack_rating((*think_enemy(i)).add(CH_COMBAT)))) as f32;
                i += 1;
            }
            if w(foe) / w(own) > 3.0 {
                let mut total: f32 = 0.0;
                let mut count_ = 0i32;
                let mut i = 0;
                while i < ai_think_num_members {
                    let m = *think_member(i);
                    wr(rec(i), BT_FLAGS, 0u32);
                    wr(rec(i), BT_SCORE, 0.0f32);
                    if can_member && !rs_cb_ag_has_status(m, STATUS_BLESS) {
                        let frac = (w(rd::<f32>(m, CH_HP)) / w(rs_cb_ag_get_max_stat(m, 0) as f32)) as f32;
                        let n = rs_cb_ag_count_engaged_attackers(ai(m), true);
                        let score = (w(n as f32) * 10.0 + (30.0 - w(frac) * 30.0)) as f32;
                        wr(rec(i), BT_FLAGS, rd::<u32>(rec(i), BT_FLAGS) | 4);
                        // FIXED_BUILD: C210 AiBlessCount (a member is counted once, below)
                        if score > 0.0 {
                            total = (w(total) + w(score)) as f32;
                            count_ += 1;
                            wr(rec(i), BT_SCORE, total);
                        }
                    }
                    i += 1;
                }
                if count_ > 0 {
                    if can_group && count_ > 2 {
                        rs_cb_ag_add_cast_spell(a, SPELL_GROUP_SUPPORT, 999999);
                        rs_cb_ag_process_goals(a);
                        return;
                    }
                    for i in 0..count_ {
                        wr(rec(i), BT_SCORE, (w(rd::<f32>(rec(i), BT_SCORE)) / w(total)) as f32);
                    }
                    let r = rs_cb_ag_frand();
                    let mut pick = -1;
                    for i in 0..count_ {
                        if r <= rd::<f32>(rec(i), BT_SCORE) {
                            pick = i;
                            break;
                        }
                    }
                    if pick != -1 {
                        rs_cb_ag_add_cast_at_target(a, SPELL_MEMBER_SUPPORT, *think_member(pick), 999999);
                        rs_cb_ag_process_goals(a);
                        return;
                    }
                }
            }
        } else if first_pass != 0 {
            return;
        }
        if rs_cb_ag_get_combat_style(a) == 3 {
            think_style0(c, g);
        } else {
            think_style2(c, g);
        }
    }
    /// 0x4936c0 ai_group_think_caster.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_group_think_caster(c: Ch, g: *mut u8, first_pass: i32) {
        think_caster(c, g, first_pass);
    }

    unsafe fn collect_enemies(g: *mut u8) {
        count(C_COLLECT_ENEMIES);
        let leader = rs_cb_ag_living_from_handle(rd(g, G_LEADER));
        if leader.is_null() {
            return;
        }
        ai_think_num_members = 0;
        let mut i = 0;
        while i < rd::<i32>(g, G_COUNT) {
            *think_member(ai_think_num_members) = rs_cb_ag_living_from_handle(*member(g, i));
            if !(*think_member(ai_think_num_members)).is_null() {
                ai_think_num_members += 1;
            }
            i += 1;
        }
        wr(g, G_NUM_ENEMIES, 0i32);
        let ll = addr_of_mut!(living_list);
        let mut e: Ch = rd(ll, CH_LIVE_NEXT);
        while e != ll {
            if !rs_cb_ag_is_enemy(leader, e)
                || rd::<u32>(e, CH_FLAGS) & 0x20000 != 0
                || rd::<u32>(e, CH_OBJ_FLAGS) & 1 == 0
                || ((game_flags & GF_SINGLE_PLAYER) != 0 && (rd::<u32>(e, CH_AI + AI_FLAGS) & 0x40) != 0)
            {
                e = rd(e, CH_LIVE_NEXT);
                continue;
            }
            let mut found = false;
            let mut i = 0;
            while i < ai_think_num_members {
                let m = *think_member(i);
                let d = rs_cb_ag_distance(e.add(CH_POS) as *const f32, m.add(CH_POS) as *const f32);
                let info: *mut u8 = rd(m, CH_INFO);
                if d <= rd::<f32>(info, INFO_FOV) && rs_cb_ag_has_line_of_sight_to(m, e) {
                    let info: *mut u8 = rd(*think_member(i), CH_INFO);
                    if d < rd::<f32>(info, INFO_DETECTION) {
                        found = true;
                        break;
                    }
                    if !rs_cb_ag_has_status(*think_member(i), STATUS_BLIND) {
                        let m = *think_member(i);
                        let ep: [f32; 3] = rd(e, CH_POS);
                        let mp: [f32; 3] = rd(m, CH_POS);
                        let mut dir = [
                            (w(ep[0]) - w(mp[0])) as f32,
                            (w(ep[1]) - w(mp[1])) as f32,
                            (w(ep[2]) - w(mp[2])) as f32,
                        ];
                        rs_cb_ag_normalize(dir.as_mut_ptr());
                        let f: [f32; 3] = rd(*think_member(i), CH_FVEC);
                        let dot = w(dir[0]) * w(f[0]) + w(dir[2]) * w(f[2]) + w(dir[1]) * w(f[1]);
                        // FIXED_BUILD: G210 DetectionCone
                        if dot >= w(0.71f32) {
                            found = true;
                            break;
                        }
                    }
                }
                i += 1;
            }
            if found {
                let cy: f32 = rd(cur_character, CH_POS + 4);
                let diff = (w(cy) - w(rd::<f32>(e, CH_POS + 4))) as f32;
                if diff.abs() <= 3.0 && ne(g) < 10 {
                    *enemy_handle(g, ne(g)) = rd(e, CH_HANDLE);
                    *think_enemy(ne(g)) = e;
                    wr(g, G_NUM_ENEMIES, ne(g) + 1);
                }
            }
            e = rd(e, CH_LIVE_NEXT);
        }
        shuffle_enemies(g);
    }
    /// 0x493ac0 ai_group_collect_enemies.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_group_collect_enemies(g: *mut u8) {
        collect_enemies(g);
    }

    unsafe fn shuffle_enemies(g: *mut u8) {
        count(C_SHUFFLE);
        if ne(g) <= 1 {
            return;
        }
        let mut i = 0;
        while i < ne(g).wrapping_mul(2) {
            let a = rs_cb_ag_rand() % ne(g);
            let b = rs_cb_ag_rand() % ne(g);
            let t = *enemy_handle(g, a);
            *enemy_handle(g, a) = *enemy_handle(g, b);
            *enemy_handle(g, b) = t;
            i += 1;
        }
        let mut i = 0;
        while i < ne(g) {
            *think_enemy(i) = rs_cb_ag_living_from_handle(*enemy_handle(g, i));
            i += 1;
        }
    }
    /// 0x493ce0 ai_group_shuffle_enemies.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_group_shuffle_enemies(g: *mut u8) {
        shuffle_enemies(g);
    }

    /// 0x493d90 cmd_party_controller_check (the console's bool command macro).
    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_party_controller_check() {
        count(C_CMD);
        if calling_a_command_function != 0 {
            rs_cb_ag_process_command(ARG_TRUE | ARG_FALSE | ARG_NONE); console_stop!();
            if arg_type & ARG_TRUE != 0 {
                Party_controller_check = true;
            } else if arg_type & ARG_FALSE != 0 {
                Party_controller_check = false;
            } else if arg_type & ARG_NONE != 0 {
                Party_controller_check = !Party_controller_check;
            }
        }
        if doing_help_for_comand != 0 {
            rs_cb_ag_cmd_help();
        }
        if checking_status_for_command != 0 {
            rs_cb_ag_cmd_status();
        }
    }
}
