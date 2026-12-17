//! game/unnamed_rand_levels_0x4ee840.cpp (the level scripts of seven random-encounter maps, level_script_table
//! records 0x28-0x2f) and game/unnamed_level_complete_0x4b0960.cpp (the multiplayer level and difficulty completion
//! packets and the combat exchange packet COM_SEQ; mp_level_find_boss and mp_level_complete_check, multiplayer only,
//! are not ported). Every call out goes through the shims; the packets are built in a local buffer as the C++'s
//! MP_BUILD_HEADER / MP_ADD_DATA / MP_END_PACKET macros do.

use super::ffi::*;
use super::strs::*;
use super::*;
use core::ffi::c_void;
use core::ptr::null_mut;

const LEVEL_LENELE1D: i32 = 7;
const LEVEL_LENELE1AA: i32 = 0x23;

#[inline(always)]
unsafe fn disable(name: *const u8) {
    game_misc_cb_npc_set_disabled(name, true);
}
#[inline(always)]
unsafe fn flag(level: i32, name: *const u8) -> bool {
    game_misc_cb_get_flag(level, name) != 0
}
#[inline(always)]
unsafe fn script_is(name: *const u8) -> bool {
    stricmp(game_misc_cb_level_script_name(), name) == 0
}

// ---- rand_levels ----------------------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_rand_iceland01_init() {
    count(C_ICELAND01_INIT);
    level_music = game_misc_cb_music_find_by_name(c!("rand-iceland01"));
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_rand_grasslandnite01_init() {
    count(C_GRASSLANDNITE01_INIT);
    level_music = game_misc_cb_music_find_by_name(c!("rand-grassland01"));
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_rand_desertnite01_init() {
    count(C_DESERTNITE01_INIT);
    level_music = game_misc_cb_music_find_by_name(c!("Rand-Desert"));
}

/// On the _v3 script of the map Death (the cat quest's) is gone once the quest is done.
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_rand_orenianite01_init() {
    count(C_ORENIANITE01_INIT);
    level_music = game_misc_cb_music_find_by_name(c!("rand-orenia01"));
    if script_is(c!("rand-orenianite01_v3")) && flag(cur_level_index, c!("cat_quest_done")) {
        disable(c!("Death"));
    }
}

/// The same for Ahlang on the day map.
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_rand_orenia01_init() {
    count(C_ORENIA01_INIT);
    level_music = game_misc_cb_music_find_by_name(c!("rand-orenia01"));
    if script_is(c!("rand-orenia01_v3")) && flag(cur_level_index, c!("ahlang_quest_done")) {
        disable(c!("Ahlang"));
    }
}

/// character_equip_item, then each old item (when there is one) into the party inventory.
unsafe fn equip(c: *mut Character, slot: i32, item_name: *const u8, both: bool) {
    let mut old1: *mut c_void = null_mut();
    let mut old2: *mut c_void = null_mut();
    game_misc_cb_character_equip_item(&mut old1, &mut old2, c, slot, game_misc_cb_item_create_by_name(item_name));
    if !old1.is_null() {
        game_misc_cb_party_inventory_add_item(old1, 1, 1);
    }
    if both && !old2.is_null() {
        game_misc_cb_party_inventory_add_item(old2, 1, 1);
    }
}

/// The US Open demo starts here with a level 15 party (Rosalind and Jekhar join, equipped; a Joseph hero gets
/// studded armour). On the _v3 script one of three encounters is left: Lord Korel's, Zane's bandits, or the
/// travelling merchant alone.
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_rand_grassland01_init() {
    count(C_GRASSLAND01_INIT);
    level_music = game_misc_cb_music_find_by_name(c!("rand-grassland01"));
    game_misc_cb_game_stage_set(0);
    if US_open_demo != 0 {
        game_misc_cb_party_set_level(15);
        let c = game_misc_cb_party_member_join(c!("Rosalind"), 15, false, true, -1);
        equip(c, 7, c!("Burnt Robe"), true);
        equip(c, 5, c!("Nagitana"), false);
        game_misc_cb_char_set_skill(c, SKILL_HEAL, 80);
        game_misc_cb_char_set_skill(c, SKILL_ICE, 80);
        let c = game_misc_cb_party_member_join(c!("Jekhar"), 15, false, true, -1);
        equip(c, 7, c!("Bougu-Dou"), true);
        equip(c, 5, c!("Spineslicer"), false);
        game_misc_cb_party_inventory_add_item(game_misc_cb_item_create_by_name(c!("Ghork Smashor")), 1, 1);
        game_misc_cb_party_inventory_add_item(game_misc_cb_item_create_by_name(c!("Battleaxe")), 1, 1);
        game_misc_cb_party_inventory_add_item(game_misc_cb_item_create_by_name(c!("Quilted HOly Robe")), 1, 1);
        if game_misc_cb_char_species(game_misc_cb_cur_character()) == SPECIES_JOSEPH {
            equip(game_misc_cb_cur_character(), 7, c!("Studded Leather"), true);
            equip(game_misc_cb_cur_character(), 8, c!("Studded Pants"), true);
            equip(game_misc_cb_cur_character(), 3, c!("Leather Gauntlets"), true);
            game_misc_cb_char_set_skill(game_misc_cb_cur_character(), SKILL_FIRE, 80);
            game_misc_cb_char_set_skill(game_misc_cb_cur_character(), SKILL_HEAL, 80);
        }
    }
    if !script_is(c!("rand-grassland01_v3")) {
        return;
    }
    if flag(LEVEL_LENELE1AA, c!("unhide_korel")) && !flag(cur_level_index, c!("no_more_korel")) {
        disable(c!("Traveling Merchant"));
        disable(c!("Zane"));
        disable(c!("Bandit#1"));
        disable(c!("Bandit#2"));
        disable(c!("Bandit#3"));
        disable(c!("Bandit#4"));
        disable(c!("Bandit#5"));
        disable(c!("Bandit#6"));
    } else if flag(LEVEL_LENELE1D, c!("unhide_zane")) && !flag(cur_level_index, c!("no_more_zane")) {
        disable(c!("Traveling Merchant"));
        disable(c!("Lord Korel"));
    } else {
        disable(c!("Zane"));
        disable(c!("Bandit#1"));
        disable(c!("Bandit#2"));
        disable(c!("Bandit#3"));
        disable(c!("Bandit#4"));
        disable(c!("Bandit#5"));
        disable(c!("Bandit#6"));
        disable(c!("Lord Korel"));
    }
}

/// Korel, or Zane and his six bandits, turn hostile (label 1).
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_rand_grassland01_action(action: *mut dialogue_action) {
    count(C_GRASSLAND01_ACTION);
    if stricmp(game_misc_cb_action_name(action), c!("KorelHostile")) == 0 {
        game_misc_cb_npc_goto_label(c!("Lord Korel"), 1);
    }
    if stricmp(game_misc_cb_action_name(action), c!("ZaneHostile")) == 0 {
        game_misc_cb_npc_goto_label(c!("Zane"), 1);
        game_misc_cb_npc_goto_label(c!("Bandit#1"), 1);
        game_misc_cb_npc_goto_label(c!("Bandit#2"), 1);
        game_misc_cb_npc_goto_label(c!("Bandit#3"), 1);
        game_misc_cb_npc_goto_label(c!("Bandit#4"), 1);
        game_misc_cb_npc_goto_label(c!("Bandit#5"), 1);
        game_misc_cb_npc_goto_label(c!("Bandit#6"), 1);
    }
}

/// Rand-HillsNite01 plays the day map's music.
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_rand_hillsnite01_init() {
    count(C_HILLSNITE01_INIT);
    level_music = game_misc_cb_music_find_by_name(c!("rand-hills01"));
}

// ---- level_complete ---------------------------------------------------------------------------------------------------

/// The C++'s packet macros over a 0x200-byte buffer: the header (type, then the data size, written at the end) and
/// the send counter of the type.
struct Packet {
    data: [u8; MP_MAX_PACKET],
    size: u16,
}
impl Packet {
    unsafe fn new(t: i32) -> Packet {
        let mut p = Packet { data: [0; MP_MAX_PACKET], size: MP_HEADER_SIZE as u16 };
        p.data[0] = t as u8;
        game_misc_cb_packet_sent_set(t, game_misc_cb_packet_sent(t) + 1);
        p
    }
    fn add(&mut self, bytes: &[u8]) {
        let at = self.size as usize;
        self.data[at..at + bytes.len()].copy_from_slice(bytes);
        self.size += bytes.len() as u16;
    }
    fn end(&mut self) {
        let n = self.size - MP_HEADER_SIZE as u16;
        self.data[1..3].copy_from_slice(&n.to_le_bytes());
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_mp_send_level_complete(level: i32) {
    count(C_MP_SEND_LEVEL);
    if !game_misc_cb_mp_is_host() {
        return;
    }
    let mut p = Packet::new(MP_L_CMPLT);
    p.add(&level.to_le_bytes());
    p.end();
    game_misc_cb_mp_broadcast_packet(p.data.as_mut_ptr(), p.size, true);
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_mp_handle_level_complete(data: *mut u8, _from: *mut c_void) {
    count(C_MP_HANDLE_LEVEL);
    if game_misc_cb_mp_is_client() {
        let level = core::ptr::read_unaligned(data as *const i32);
        rs_game_misc_mp_mark_level_complete(level);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_mp_mark_level_complete(level: i32) {
    count(C_MP_MARK_LEVEL);
    if level < 0 || level >= MP_NUM_LEVELS {
        return;
    }
    let sentinel = game_misc_cb_mp_player_sentinel();
    let mut p = game_misc_cb_mp_player_next(sentinel);
    while p != sentinel {
        game_misc_cb_mp_player_set_profile_flags(p, game_misc_cb_mp_player_profile_flags(p) | (1u32 << level));
        p = game_misc_cb_mp_player_next(p);
    }
    if game_misc_cb_mp_is_host() {
        rs_game_misc_mp_send_level_complete(level);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_mp_send_difficulty_complete(difficulty: i32) {
    count(C_MP_SEND_DIFF);
    if !game_misc_cb_mp_is_host() {
        return;
    }
    let mut p = Packet::new(MP_D_CMPLT);
    p.add(&difficulty.to_le_bytes());
    p.end();
    game_misc_cb_mp_broadcast_packet(p.data.as_mut_ptr(), p.size, true);
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_mp_handle_difficulty_complete(data: *mut u8, _from: *mut c_void) {
    count(C_MP_HANDLE_DIFF);
    if game_misc_cb_mp_is_client() {
        let difficulty = core::ptr::read_unaligned(data as *const i32);
        rs_game_misc_mp_mark_difficulty_complete(difficulty);
    }
}

/// The flags word is replaced by the difficulty bits, not or-ed with them: the level bits are cleared on every player
/// that lacks one of the bits (as the original).
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_mp_mark_difficulty_complete(difficulty: i32) {
    count(C_MP_MARK_DIFF);
    if difficulty < 0 || difficulty >= 3 {
        return;
    }
    let mut mask: u32 = 0;
    for i in 0..=difficulty {
        mask |= 1u32 << (i + MP_DIFFICULTY_BIT);
    }
    let sentinel = game_misc_cb_mp_player_sentinel();
    let mut p = game_misc_cb_mp_player_next(sentinel);
    while p != sentinel {
        if game_misc_cb_mp_player_profile_flags(p) & mask != mask {
            game_misc_cb_mp_player_set_profile_flags(p, mask);
        }
        p = game_misc_cb_mp_player_next(p);
    }
    if game_misc_cb_mp_is_host() {
        rs_game_misc_mp_send_difficulty_complete(difficulty);
    }
}

/// The send is buffered: the host to everyone, a client to the host.
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_mp_send_living_combat(attacker: i32, defender: i32, variant: u8, defence: *mut move_info,
                                                            hit: u8, skill: u8, special: bool) {
    count(C_MP_SEND_COMBAT);
    let mut p = Packet::new(MP_COM_SEQ);
    p.add(&[hit]);
    p.add(&[variant]);
    p.add(&[skill]);
    p.add(&attacker.to_le_bytes());
    p.add(&defender.to_le_bytes());
    p.add(&[special as u8]);
    if hit == 0 {
        let mv: i8 = if !defence.is_null() { game_misc_cb_move_info_category(defence) as i8 } else { -1 };
        p.add(&[mv as u8]);
    }
    p.end();
    if game_misc_cb_mp_is_host() {
        game_misc_cb_mp_broadcast_packet_buffered(p.data.as_mut_ptr(), p.size, false);
    } else {
        game_misc_cb_multi_send_packet_buffered(p.data.as_mut_ptr(), p.size, false);
    }
}

/// A host whose party member's target was attacking it already drops that target (ai_go_idle) before the exchange
/// is replayed.
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_mp_handle_combat_sequence(data: *mut u8, from: *mut c_void) {
    count(C_MP_HANDLE_COMBAT);
    let hit = *data;
    let variant = *data.add(1);
    let skill = *data.add(2);
    let attacker_net = core::ptr::read_unaligned(data.add(3) as *const i32);
    let defender_net = core::ptr::read_unaligned(data.add(7) as *const i32);
    let special = *data.add(0xb) != 0;
    let a = game_misc_cb_mp_obj_from_net_handle(attacker_net);
    let t = game_misc_cb_mp_obj_from_net_handle(defender_net);
    if a.is_null() || t.is_null() {
        return;
    }
    if skill == SKILL_BACKSTAB {
        game_misc_cb_ai_net_attack_target(a, t);
    } else if special {
        game_misc_cb_ai_attack_target_sub10(a, t);
    } else {
        game_misc_cb_ai_attack_target(a, t);
    }
    let mut defence: i8 = -1;
    if hit == 0 {
        defence = *data.add(0xc) as i8;
        game_misc_cb_ai_attack_target(t, a);
    } else if game_misc_cb_mp_is_host() && game_misc_cb_char_type(a) == 7 {
        if game_misc_cb_ai_is_mode(t, AI_STATE_COMBAT, -1) && game_misc_cb_ai_target(t) == game_misc_cb_char_handle(a) {
            game_misc_cb_print_resetting(t, a);
            game_misc_cb_ai_go_idle(t);
        }
    }
    game_misc_cb_apply_net_exchange(a, hit as i32, variant as i32, defence as i32, skill as i32, special);
    if game_misc_cb_mp_is_host() {
        game_misc_cb_mp_forward_cur_packet_buffered(from);
    }
}
