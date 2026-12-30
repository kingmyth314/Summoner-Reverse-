//! The 29 functions of char_records (game/living_entity.cpp). Raw pointers only: the C++ behind every call reads and
//! writes the same records. The C++ text is the reference; a comment here names only what the code does not show.

use super::layout::*;
use super::maths;
use super::shims::*;
use core::ffi::c_char;
use core::mem::size_of;
use core::ptr::{addr_of, addr_of_mut, null, null_mut};

// ---- Counters: one per function (the order of cr_fn in engine/rust/char_records_rust.h), then events ----------------
pub const C_SCALE_STATS: usize = 0;
pub const C_INIT: usize = 1;
pub const C_GET_NAME: usize = 2;
pub const C_SET_NAME: usize = 3;
pub const C_DEINIT: usize = 4;
pub const C_ADD_XP: usize = 5;
pub const C_RING_ADD_XP: usize = 6;
pub const C_RING_CHECK: usize = 7;
pub const C_RINGS_ALL: usize = 8;
pub const C_DROP_LOOT: usize = 9;
pub const C_SET_TEAM: usize = 10;
pub const C_SET_TEAM_MASK: usize = 11;
pub const C_SET_FLAG: usize = 12;
pub const C_CLEAR_FLAG: usize = 13;
pub const C_SAVE_STATE: usize = 14;
pub const C_STATE_SIZE: usize = 15;
pub const C_LOAD_STATE: usize = 16;
pub const C_IS_ENEMY: usize = 17;
pub const C_GET_TEAM: usize = 18;
pub const C_SAY: usize = 19;
pub const C_FLOATING_TEXT: usize = 20;
pub const C_DISPLAY_NAME: usize = 21;
pub const C_IS_MAIN_HERO: usize = 22;
pub const C_APPLY_MODEL: usize = 23;
pub const C_UNDERWEAR: usize = 24;
pub const C_ALT_TEXTURE: usize = 25;
pub const C_RESET_TABLES: usize = 26;
pub const C_MODEL_PREFIX: usize = 27;
pub const C_CMD_CHANCE_GOLD: usize = 28;
pub const C_FN_COUNT: usize = 29;
/// Event: a seventeenth drop (the C++'s `drops[16]` on the stack overflows; the Rust has room for 64).
pub const C_EV_DROPS: usize = C_FN_COUNT;
/// Event: a speech of more than 253 characters (the C++'s `quoted[256]` overflows; the Rust cuts at 1,021).
pub const C_EV_SAY_LONG: usize = C_FN_COUNT + 1;
pub const C_COUNT: usize = C_FN_COUNT + 2;
rs_counters!(rs_char_records_counters, CharRecordsCounters, C_COUNT);

const GF_SINGLE_PLAYER: i32 = 1;
const GF_MULTIPLAYER: i32 = 2;
const CF_COMBAT_READY: u32 = 0x1;
const CF_SUMMONLIKE: u32 = 0x2;
const CF_DEAD: u32 = 0x80;
const CF_SUMMON: u32 = 0x100;
const CF_ALT_CLOAK: u32 = 0x200_0000;
const SKILL_PROTECTION: usize = 1;
const SKILL_SPEED: usize = 2;
const MAX_SKILLS: usize = 84;
const STATUS_ICE_COFFIN: i32 = 16;
const MAX_TIME: i32 = 0x3ff1_a100;
const JOSEPH: i32 = 0;
const JEKHAR: i32 = 1;
const FLECE: i32 = 2;
const ROSALIND: i32 = 3;

macro_rules! s {
    ($t:literal) => {
        concat!($t, "\0").as_ptr() as Str
    };
}

// ---- Small helpers --------------------------------------------------------------------------------------------------
#[inline(always)]
unsafe fn types() -> *mut ItemType {
    addr_of_mut!(item_types) as *mut ItemType
}
/// `type - item_types`.
#[inline(always)]
unsafe fn type_index(t: *mut ItemType) -> i32 {
    ((t as isize).wrapping_sub(types() as isize) / size_of::<ItemType>() as isize) as i32
}
#[inline(always)]
unsafe fn equipment(c: *mut Character) -> *mut *mut item_info {
    addr_of_mut!((*c).equipment) as *mut *mut item_info
}
#[inline(always)]
unsafe fn equip(c: *mut Character, slot: usize) -> *mut item_info {
    *equipment(c).add(slot)
}
#[inline(always)]
unsafe fn texture_of(t: *mut ItemType, heavy: i32, species: i32, part: usize) -> Str {
    let p = addr_of!((*t).armour_textures) as *const u32;
    *p.offset(heavy as isize * 16 + species as isize * 4 + part as isize) as usize as Str
}
#[inline(always)]
unsafe fn same(a: Str, b: Str) -> bool {
    _stricmp(a, b) == 0
}
unsafe fn strlen(s: Str) -> usize {
    let mut n = 0;
    while s.add(n).read_volatile() != 0 {
        n += 1;
    }
    n
}
unsafe fn strcpy(d: *mut c_char, s: Str) {
    let mut i = 0;
    loop {
        let b = s.add(i).read_volatile();
        d.add(i).write_volatile(b);
        if b == 0 {
            return;
        }
        i += 1;
    }
}
unsafe fn strncpy(d: *mut c_char, s: Str, n: usize) {
    let mut i = 0;
    let mut end = false;
    while i < n {
        let b = if end { 0 } else { s.add(i).read_volatile() };
        end = b == 0;
        d.add(i).write_volatile(b);
        i += 1;
    }
}
unsafe fn strcat(d: *mut c_char, s: Str) {
    strcpy(d.add(strlen(d)), s);
}
unsafe fn strncat(d: *mut c_char, s: Str, n: usize) {
    let d = d.add(strlen(d));
    let mut i = 0;
    while i < n && *s.add(i) != 0 {
        d.add(i).write_volatile(*s.add(i));
        i += 1;
    }
    d.add(i).write_volatile(0);
}
unsafe fn live_append(head: *mut Character, c: *mut Character) {
    (*c).live_prev = (*head).live_prev;
    (*c).live_next = head;
    (*(*head).live_prev).live_next = c;
    (*head).live_prev = c;
}
unsafe fn live_remove(c: *mut Character) {
    (*(*c).live_prev).live_next = (*c).live_next;
    (*(*c).live_next).live_prev = (*c).live_prev;
    (*c).live_next = null_mut();
    (*c).live_prev = null_mut();
}
const ZERO: vector3 = vector3 { x: 0.0, y: 0.0, z: 0.0 };
const ZERO_M: matrix = matrix { rvec: ZERO, uvec: ZERO, fvec: ZERO };
unsafe fn free_if(item: *mut item_info) {
    if !item.is_null() {
        char_records_item_free(item);
    }
}
/// character_equip_item, then item_free on what it took off.
unsafe fn equip_and_free(c: *mut Character, slot: i32, item: *mut item_info) {
    let mut old_a: *mut item_info = null_mut();
    let mut old_b: *mut item_info = null_mut();
    char_records_equip(&mut old_a, &mut old_b, c, slot, item);
    free_if(old_a);
    free_if(old_b);
}

// ---- Creation and end -----------------------------------------------------------------------------------------------

/// 0x44ddb0 Character::scale_stats_to_level
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_scale_stats(c: *mut Character) {
    count(C_SCALE_STATS);
    let info = (*c).info;
    let (hp_mult, ap_mult) = if (*c).type_ == 7 && char_records_summon_skill((*info).name) == -1 {
        (1.0, 1.0)
    } else {
        maths::level_mults((*c).level as i32, (*info).level)
    };
    (*c).base_max_hp = maths::scaled_hp((*info).max_hp, hp_mult);
    (*c).hp = maths::scaled_hp((*info).hp, hp_mult);
    (*c).base_max_ap = maths::scaled_ap((*info).max_ap, ap_mult);
    (*c).ap = maths::scaled_ap((*info).ap, ap_mult);
    if game_flags & GF_MULTIPLAYER != 0 && (*c).type_ != 7 {
        (*c).base_max_hp = (char_records_mp_num_players() as f32 as f64 * (*c).base_max_hp as f64) as f32;
        (*c).hp = (*c).base_max_hp;
    }
    let skill = addr_of_mut!((*c).skill) as *mut u8;
    let from = addr_of!((*info).skill) as *const u8;
    for i in 0..MAX_SKILLS {
        let v = *from.add(i);
        *skill.add(i) = if i == SKILL_SPEED || i == SKILL_PROTECTION { v } else { maths::scaled_skill(v, hp_mult) };
    }
}

/// 0x44e1c0 Character::init (the C++'s fifth argument, a bool, is not read)
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_init(
    c: *mut Character, type_: i32, info_index: i32, pos: *const vector3, orient: *const matrix, level: i32,
) {
    count(C_INIT);
    live_append(addr_of_mut!(living_list), c);
    char_records_link_new(c, type_);
    char_records_ai_init(c);
    (*c).light = -1;
    (*c).hit_by_party = 0;
    (*c).light_level = -1.0;
    (*c).target_speed = 0.0;
    (*c).cutscene_object = -1;
    (*c).script_object = -1;
    (*c)._unk710 = -1;
    (*c).ai.owner = c;
    (*c).pos = *pos;
    (*c).orient = *orient;
    (*c).info = char_records_find_info(info_index);
    let summon = (type_ == 7 && char_records_summon_skill((*(*c).info).name) != -1) as i32;
    (*c).instance = char_records_create_instance((*c).info, summon);
    let species = (*(*c).info).species;
    if species >= JOSEPH && species <= ROSALIND && type_ == 7 {
        char_records_apply_model(c, 0);
    }
    let info = (*c).info;
    let weapons = addr_of!((*info).default_weapons) as *const i16;
    let mut weapon_type = 0;
    if *weapons != -1 {
        weapon_type = (*ItemType::weapon(types().offset(*weapons as isize))).weapon_class;
    }
    char_records_load_party_anims(info, weapon_type, summon);
    char_records_equipment_clear(equipment(c));
    if !(*info).alt_parent.is_null() {
        let mut j = 0usize;
        while j < (*(*info).alt_textures).count as usize {
            let bm = char_records_bm_load((addr_of!((*(*info).alt_textures).names) as *const [i8; 41]).add(j) as Str);
            crate::mipmaps::mesh(bm); // [Display] Mipmaps (round 22)
            *(addr_of_mut!((*(*info).alt_textures).bitmaps) as *mut i32).add(j) = bm;
            j += 1;
        }
    }
    (*c).flags = 0;
    (*c).loco_blend = 0.0;
    (*c).frametime = 0.0;
    (*c).slowdown_rate = 0.0;
    (*c).ground_lobj = -1;
    (*c).ground_face = -1;
    (*c).layer = 0;
    (*c).cur_move = null_mut();
    (*c).cur_anim = -1;
    (*c).stance_blend = 1.0;
    char_records_equipment_clear(equipment(c));
    (*c).move_sound = 0;
    (*c).name[0] = 0;
    (*c)._vec6c0 = ZERO;
    (*c).mount_link = -1;
    (*c).mount_flags = 0;
    if type_ == 7 {
        char_records_timer_set(addr_of_mut!((*c).timer2ec), 7500);
    } else {
        (*c).timer2ec.value = -1;
    }
    (*c).net_update_timer.value = -1;
    let mut centre = ZERO;
    char_records_bounding_sphere((*c).instance, &mut centre, addr_of_mut!((*c).bound_radius));
    char_records_fill_locomotion_anims(c);
    char_records_setup_head((*c).info, (*c).instance);
    (*c).prop_tag = (*(*c).info).prop_tag;
    (*c).default_prop_tag = (*c).prop_tag;
    if (*c).loco_anims[LOCO_STAND] == (*c).loco_anims[LOCO_READY] || game_flags & GF_MULTIPLAYER != 0 {
        (*c).flags |= CF_COMBAT_READY;
        (*c).prop_tag = 0;
    }
    char_records_combat_set_owner(c);
    (*c).slowdown_rate = (*(*c).info).slowdown_rate;
    let level = if level <= 0 { 1 } else { level };
    (*c).level = level as i16;
    (*c).xp = char_records_xp_for_level(level);
    char_records_scale_stats(c);
    char_records_set_team(c, (*(*c).info).team);
    char_records_clear_all_effects(c);
    let mut i = 0i32;
    while i < (*(*c).info).num_default_weapons as i32 {
        let t = *(addr_of!((*(*c).info).default_weapons) as *const i16).offset(i as isize) as i32;
        let item = char_records_item_create(t);
        if !item.is_null() {
            let slot = if (*(*item).type_).kind == 1 {
                6
            } else if i == 0 {
                5
            } else {
                i + 8
            };
            equip_and_free(c, slot, item);
        }
        i += 1;
    }
    (*c).num_attachments = 0;
    if (*(*c).info).species == 0xce {
        let held = equip(c, 9);
        char_records_item_page_in(type_index((*held).type_), 9);
        (*c).attachments[0].item_type = type_index((*held).type_);
        (*c).attachments[0].slot = 4;
        (*c).num_attachments = 1;
        free_if(char_records_unequip(c, 9));
    }
    char_records_update_locomotion_anim(c);
    (*c).speed_scale = (*c).run_speed;
    (*c).hp_text_timer = 0.0;
    (*c).float_text_scale = 0.0;
    (*c).float_text[0] = 0;
    (*c).pos_mod_text = 0.0;
    (*c).pos_mod_text_timer = 0.0;
    (*c)._unk690 = 0;
    (*c).move_fx = -1;
    (*c).obj_flags |= 1;
    (*c).forward_speed = 0.0;
    (*c).velocity = ZERO;
    let style = match (*(*c).info).species {
        ROSALIND => 5,
        FLECE => 1,
        _ => 0,
    };
    char_records_ai_set_18(c, style);
    let t = (char_records_frand() as f64 * 10.0) as f32;
    char_records_instance_process((*c).instance, t, false, 1);
    let info = (*c).info;
    if (*info).has_light != 0 {
        let bone = char_records_mesh_tag((*c).instance, (*info).light_pos);
        let mut at = ZERO;
        let mut at_orient = ZERO_M;
        char_records_bone_transform((*c).instance, &mut at, &mut at_orient, bone);
        char_records_unrotate(&mut at, orient);
        at = maths::add(at, (*c).pos);
        let color = (*info).light_color;
        (*c).light = char_records_light_create(&at, (*info).light_atten, color[0], color[1], color[2]);
    }
    if !(*(*c).info).vfx.is_null() {
        char_records_attach_vfx((*(*c).info).vfx, (*c).handle, summon);
    }
    char_records_find_foot_bones(c);
}

/// 0x44edf0 Character::deinit (vtable slot 0)
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_deinit(c: *mut Character) {
    count(C_DEINIT);
    char_records_ai_shutdown(c);
    char_records_equipment_free(equipment(c));
    char_records_equipment_clear(equipment(c));
    if (*c).light > -1 {
        char_records_light_free((*c).light);
    }
    if (*c).flags & CF_SUMMON != 0 && (*c).team == 0 {
        (*c).hp = 0.0;
        let p = char_records_player((*c).handle);
        if !p.is_null() {
            char_records_party_remove(p);
        }
    }
    if c == cur_summon {
        cur_summon = null_mut();
    }
    if (*c).flags & 0x800 != 0 || ((*c).flags & CF_SUMMON != 0 && (*c).flags & 0x40000 == 0) {
        let head = addr_of_mut!(living_list);
        let mut o = (*head).live_next;
        while o != head {
            if o != c && char_records_model((*o).instance) == char_records_model((*c).instance) {
                break;
            }
            o = (*o).live_next;
        }
        if o == head {
            char_records_unload_anims((*c).info);
            char_records_model_release(char_records_model((*c).instance));
        }
    }
    if (*c).type_ == 7 {
        char_records_player_clear_handle((*c).handle);
        if game_flags & GF_MULTIPLAYER != 0 {
            char_records_multi_slot_release((*c).info);
        }
    }
    char_records_obj_deinit(c);
    if !(*c).live_next.is_null() && !(*c).live_prev.is_null() {
        live_remove(c);
    }
    (*c).type_ = 0;
}

// ---- Name, team, flags ----------------------------------------------------------------------------------------------

/// 0x44ed90 Character::get_name
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_get_name(c: *mut Character) -> *mut c_char {
    count(C_GET_NAME);
    addr_of_mut!((*c).name) as *mut c_char
}

/// 0x44edb0 Character::set_name
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_set_name(c: *mut Character, name: Str) {
    count(C_SET_NAME);
    strcpy(addr_of_mut!((*c).name) as *mut c_char, name);
}

/// 0x454610 Character::set_team
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_set_team(c: *mut Character, team: i32) {
    count(C_SET_TEAM);
    char_records_set_team_mask(c, team, *(addr_of!(team_enemy_masks) as *const u32).offset(team as isize));
}

/// 0x454640 Character::set_team_mask
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_set_team_mask(c: *mut Character, team: i32, mask: u32) {
    count(C_SET_TEAM_MASK);
    (*c).team = team;
    (*c).enemy_team_mask = mask;
}

/// 0x454670 Character::set_flag_2_4
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_set_flag(c: *mut Character, arg: i32) {
    count(C_SET_FLAG);
    (*c).flags |= CF_SUMMONLIKE;
    if arg >= 0 {
        (*c).flags |= 0x4;
    }
}

/// 0x4546b0 Character::clear_flag_2_4
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_clear_flag(c: *mut Character) {
    count(C_CLEAR_FLAG);
    (*c).flags &= !(0x4 | CF_SUMMONLIKE);
}

/// 0x461ad0 Character::is_enemy
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_is_enemy(c: *mut Character, o: *mut Character) -> bool {
    count(C_IS_ENEMY);
    if (*o).type_ == 4 || (*o).type_ == 1 || char_records_is_dead_type(o) {
        return false;
    }
    if (*c).enemy_team_mask & 1u32.wrapping_shl((*o).team as u32) != 0 {
        return true;
    }
    (*c).team == 0 && (*o).team == 0 && char_records_has_status(o, STATUS_ICE_COFFIN)
}

/// 0x461b60 Character::get_team
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_get_team(c: *mut Character) -> i32 {
    count(C_GET_TEAM);
    (*c).team
}

/// 0x462380 Character::is_main_hero
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_is_main_hero(c: *mut Character) -> i32 {
    count(C_IS_MAIN_HERO);
    let name = (*(*c).info).name as Str;
    (same(name, s!("Joseph")) || same(name, s!("Rosalind")) || same(name, s!("Flece")) || same(name, s!("Jekhar"))) as i32
}

// ---- Experience -----------------------------------------------------------------------------------------------------

/// 0x44fab0 Character::add_xp (FIXED_BUILD: [Cheats] XpMultiplier)
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_add_xp(c: *mut Character, xp: i32, quiet: bool, from_net: bool) {
    count(C_ADD_XP);
    if crate::skirmish::no_xp() { return; } // round 19: the battle mode
    let xp = if crate::skirmish::running() { xp } else { char_records_cheat_xp(xp) };
    let max_level = char_records_xp_max_level();
    if (*c).level as i32 >= max_level {
        return;
    }
    // char_records_mp_local: -1 without a local multiplayer player, else bit 0 of its flags (1: the host).
    if game_flags & GF_MULTIPLAYER != 0 && char_records_mp_local() == 0 && !from_net {
        return;
    }
    if game_flags & GF_MULTIPLAYER != 0 && char_records_mp_local() == 1 {
        char_records_mp_broadcast_xp(c, xp);
    }
    (*c).xp = (*c).xp.wrapping_add(xp);
    if game_flags & GF_SINGLE_PLAYER != 0 && char_records_summon_level(c) > 0.0 {
        let ring_xp = maths::ring_share(xp, char_records_summon_level(c));
        for slot in 1..3 {
            let ring = equip(c, slot);
            if !ring.is_null() {
                char_records_ring_add_xp((*(*ring).type_).name, ring_xp, (*c).xp.wrapping_mul(2));
            }
        }
        char_records_rings_add_xp_all(ring_xp / 8, (*c).xp.wrapping_mul(2));
    }
    let skill = addr_of_mut!((*c).skill) as *mut u8;
    let mut up = char_records_xp_reached((*c).level as i32, (*c).xp);
    if up {
        while up {
            let mut points = 0;
            let mut cap = 0;
            char_records_xp_gains(
                (*(*c).info).species,
                addr_of_mut!((*c).level),
                addr_of_mut!((*c).base_max_hp),
                addr_of_mut!((*c).base_max_ap),
                &mut points,
                &mut cap,
            );
            (*c).hp = char_records_get_max_stat(c, 0) as f32;
            (*c).ap = char_records_get_max_stat(c, 1) as i16;
            if (*c).type_ == 7 {
                if game_flags & GF_SINGLE_PLAYER != 0 || char_records_locally_controlled(c) {
                    let p = char_records_player((*c).handle);
                    (*p).skill_points = (*p).skill_points.wrapping_add(points);
                    (*p).skill_cap = cap;
                    let mut i = 0;
                    while i < (*p).num_progression {
                        let e = ((*p).progression as *const skill_progression).offset(i as isize);
                        if (*c).level as i32 == (*e).level {
                            *skill.offset((*e).skill as isize) = (*e).value as u8;
                        }
                        i += 1;
                    }
                }
                char_records_hud_level_message(addr_of!((*c).name) as Str, (*c).level as i32);
            }
            char_records_floating_text(c, char_records_string(322), 2.0, 0x46, 0xc8, 0x46);
            if (*c).level as i32 == max_level {
                break;
            }
            up = char_records_xp_reached((*c).level as i32, (*c).xp);
        }
        if !quiet && char_records_species_is_hero((*(*c).info).species) != 0 && char_records_locally_controlled(c) {
            char_records_feedback((*(*c).info).species, 0xe, addr_of!((*c).pos));
        }
    }
    if (*c).type_ == 7 && quiet && Max_skills == 0 {
        // Round-robin over the progression table; endless, as the original, when nothing is left to raise.
        let p = char_records_player((*c).handle);
        let mut k = 0i32;
        while (*p).skill_points > 0 {
            let e = ((*p).progression as *const skill_progression).offset(k as isize);
            if (*c).level as i32 >= (*e).level {
                let sk = skill.offset((*e).skill as isize);
                if *sk < 100 {
                    *sk += 10;
                    (*p).skill_points -= 1;
                }
            }
            k = (k + 1) % (*p).num_progression;
        }
    }
}

/// One ring's integer of the save raised by `xp`, at most `cap`: (old, new).
unsafe fn raise_ring(key: Str, xp: i32, cap: i32) -> (i32, i32) {
    let old = char_records_save_get(key);
    let total = old.wrapping_add(xp).min(cap);
    char_records_save_set(key, total);
    (old, total)
}

/// 0x44ffc0 ring_add_xp
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_ring_add_xp(ring: Str, xp: i32, cap: i32) {
    count(C_RING_ADD_XP);
    let key = if same(ring, s!("Ring of Darkness")) {
        s!("dark_ring_xp")
    } else if same(ring, s!("Ring of Light")) {
        s!("light_ring_xp")
    } else if same(ring, s!("Ring of Fire")) {
        s!("fire_ring_xp")
    } else if same(ring, s!("Ring of Stone")) {
        s!("stone_ring_xp")
    } else if same(ring, s!("Ring of Water")) {
        s!("water_ring_xp")
    } else if same(ring, s!("Ring of Four Winds")) {
        s!("wind_ring_xp")
    } else if same(ring, s!("Ring of Forest")) {
        s!("forest_ring_xp")
    } else if same(ring, s!("Ring of Jade")) {
        s!("jade_ring_xp")
    } else {
        return;
    };
    let (old, total) = raise_ring(key, xp, cap);
    char_records_ring_check(ring, old, total);
}

/// 0x450220 ring_check_summon_unlock (FIXED_BUILD K100: exactly 60,000 unlocks too)
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_ring_check(ring: Str, old_xp: i32, new_xp: i32) {
    count(C_RING_CHECK);
    if old_xp >= 60000 || new_xp < 60000 {
        return;
    }
    if same(ring, s!("Ring of Light")) {
        char_records_hud_string(314);
    }
    if same(ring, s!("Ring of Fire")) {
        char_records_hud_string(315);
    }
    if same(ring, s!("Ring of Stone")) {
        char_records_hud_string(316);
    }
    // The four dragon rings must also be in the party's inventory.
    if same(ring, s!("Ring of Water")) && char_records_party_count_item(s!("Ring of Water")) != 0 {
        char_records_hud_string(317);
    }
    if same(ring, s!("Ring of Four Winds")) && char_records_party_count_item(s!("Ring of Four Winds")) != 0 {
        char_records_hud_string(318);
    }
    if same(ring, s!("Ring of Forest")) && char_records_party_count_item(s!("Ring of Forest")) != 0 {
        char_records_hud_string(319);
    }
    if same(ring, s!("Ring of Jade")) && char_records_party_count_item(s!("Ring of Jade")) != 0 {
        char_records_hud_string(320);
    }
}

/// 0x450420 rings_add_xp_all (the darkness ring has no unlock check)
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_rings_add_xp_all(xp: i32, cap: i32) {
    count(C_RINGS_ALL);
    raise_ring(s!("dark_ring_xp"), xp, cap);
    let rings = [
        (s!("light_ring_xp"), s!("Ring of Light")),
        (s!("fire_ring_xp"), s!("Ring of Fire")),
        (s!("stone_ring_xp"), s!("Ring of Stone")),
        (s!("water_ring_xp"), s!("Ring of Water")),
        (s!("wind_ring_xp"), s!("Ring of Four Winds")),
        (s!("forest_ring_xp"), s!("Ring of Forest")),
        (s!("jade_ring_xp"), s!("Ring of Jade")),
    ];
    for (key, ring) in rings {
        let (old, total) = raise_ring(key, xp, cap);
        char_records_ring_check(ring, old, total);
    }
}

// ---- Loot -----------------------------------------------------------------------------------------------------------

struct Drops {
    items: [*mut item_obj; 64],
    n: usize,
}
impl Drops {
    unsafe fn at(&self, i: usize) -> *mut item_obj {
        *self.items.as_ptr().add(i)
    }
    unsafe fn spawn(&mut self, c: *mut Character, item: *mut item_info, pos: &vector3, n: i32) {
        let it = char_records_item_spawn(item, pos, addr_of!((*c).orient), n);
        if !it.is_null() && self.n < 64 {
            if self.n == 16 {
                count(C_EV_DROPS);
            }
            *self.items.as_mut_ptr().add(self.n) = it;
            self.n += 1;
        }
    }
}
/// LOOT_SCATTER: the character's position, then up to half a metre along its right and forward axes.
unsafe fn scatter(c: *mut Character) -> vector3 {
    let p = maths::add_scaled((*c).pos, (*c).orient.rvec, maths::scatter(char_records_frand()));
    maths::add_scaled(p, (*c).orient.fvec, maths::scatter(char_records_frand()))
}

/// 0x450e30 Character::monster_drop_loot
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_monster_drop_loot(c: *mut Character) {
    count(C_DROP_LOOT);
    if crate::skirmish::running() { return; } // round 19: the battle mode
    let mut drops = Drops { items: [null_mut(); 64], n: 0 };
    let mut unlocked = game_flags & GF_MULTIPLAYER != 0;
    let mut lock = 0.0f32;
    let mut at = ZERO;
    let info = (*c).info;
    if char_records_frand() < Chance_to_drop_gold {
        at = maths::add_scaled((*c).pos, (*c).orient.rvec, 0.5);
        let mut n = maths::gold(char_records_frand(), (*c).level);
        if game_flags & GF_MULTIPLAYER != 0 {
            n = n.wrapping_mul(char_records_mp_num_players());
        }
        drops.spawn(c, char_records_item_create_misc(s!("Gold")), &at, n);
    }
    if (*info).species >= 0x23 && (*info).species <= 0x25 {
        char_records_print_medevan();
    } else {
        let single = game_flags & GF_SINGLE_PLAYER != 0;
        let (num, items, chances) = if single {
            ((*info).num_drops, addr_of!((*info).drop_items) as *const i32, addr_of!((*info).drop_chances) as *const f32)
        } else {
            ((*info).num_mp_drops, addr_of!((*info).mp_drop_items) as *const i32, addr_of!((*info).mp_drop_chances) as *const f32)
        };
        let levels = addr_of!((*info).mp_drop_levels) as *const i32;
        let mut i = -1isize;
        loop {
            i += 1;
            if i >= num as isize {
                break;
            }
            if !single && *levels.offset(i) > (*c).level as i32 {
                continue;
            }
            let only = (*types().offset(*items.offset(i) as isize)).flags;
            let difficulty = char_records_mp_difficulty();
            if (only & 0x20 != 0 && difficulty != 0) || (only & 0x40 != 0 && difficulty != 1) || (only & 0x80 != 0 && difficulty != 2) {
                continue;
            }
            let first = char_records_frand();
            let roll = maths::roll(first, maths::percent(char_records_frand()));
            let chance = *chances.offset(i);
            char_records_print_roll(maths::whole_percent(roll), maths::whole_percent(chance));
            if roll <= chance {
                char_records_print_dropping();
                if chance > 0.98 {
                    unlocked = true;
                }
                at = scatter(c);
                drops.spawn(c, char_records_item_create(*items.offset(i)), &at, 1);
            }
        }
    }
    if game_flags & GF_SINGLE_PLAYER != 0 {
        for slot in [5usize, 9] {
            let item = equip(c, slot);
            if item.is_null() || (*(*item).type_).kind != 0 {
                continue;
            }
            let tag = if slot == 5 { (*c).prop_tag as isize } else { 1 };
            let bone = *(addr_of!((*info).prop_tag_bones) as *const i16).offset(tag) as i32;
            if bone != -1 {
                let mut bone_orient = ZERO_M;
                char_records_bone_world(c, bone, &mut bone_orient, &mut at);
            } else {
                // `rvec + 0.5f` adds the scalar to every component (as the original).
                let side = maths::plus_scalar((*c).orient.rvec, 0.5);
                at = if slot == 5 { maths::add((*c).pos, side) } else { maths::sub((*c).pos, side) };
            }
            if (*ItemType::weapon((*equip(c, slot)).type_)).flags & 2 == 0 {
                drops.spawn(c, char_records_unequip(c, slot as i32), &at, 1);
            }
        }
    }
    let name = addr_of!((*c).name) as Str;
    let mut unique: Str = null();
    if same(name, s!("Slave Driver#$key")) {
        unique = s!("Slave Pit Key");
    } else if same(name, s!("Mortankas")) {
        unique = s!("Parchment#Tome Page 8");
    } else if same(name, s!("Azha the Archlich")) {
        unique = s!("Azha's Femur");
    } else if same(name, s!("Lord Korel")) {
        unique = s!("Jarl's Sword");
    } else if same(name, s!("Zane")) {
        unique = s!("Zane's Bow");
    } else if same(name, s!("Cerval")) {
        unique = s!("Silk Garments");
    } else if same(name, s!("Haenul")) {
        unique = s!("Eraekor Gemstone");
    } else if same(name, s!("Guardian of the Shrine")) {
        unique = s!("Ring of Forest");
    } else if cur_level_index == 3 && same(char_records_level_script_name(), s!("Masad")) && same(name, s!("Orenian Scout#$npc002")) {
        let mut i = 0;
        while i < drops.n {
            if type_index((*(*drops.at(i)).item).type_) == char_records_item_type_find(s!("Worn Katana")) {
                break;
            }
            i += 1;
        }
        if i >= drops.n {
            unique = s!("Worn Katana");
        }
    }
    if !unique.is_null() {
        unlocked = true;
        at = scatter(c);
        drops.spawn(c, char_records_item_create_by_name(unique), &at, 1);
    }
    if drops.n == 0 {
        return;
    }
    let mut i = 0;
    while i < drops.n && (*(*(*drops.at(i)).item).type_).kind != 0 {
        i += 1;
    }
    char_records_sound_at(if i < drops.n { 0xd } else { 0xc }, addr_of!((*c).pos));
    let mut highlight = -1;
    if drops.n > 1 || char_records_item_is_gold(drops.at(0)) == 0 {
        if !unlocked && char_records_frand() < maths::lock_chance((*c).level) {
            lock = char_records_frand();
        }
        let b = char_records_container_create(&at, lock);
        if !b.is_null() {
            highlight = (*b).handle;
            for j in 0..drops.n {
                char_records_container_add(b, drops.at(j));
            }
            let first = char_records_container_get(b, 0);
            if !first.is_null() {
                (*b).pos = (*first).pos;
                (*b).pos.y = maths::raise((*b).pos.y);
            }
            char_records_print_container(b, char_records_container_get(b, 0), cur_character);
        }
    } else {
        highlight = (*drops.at(0)).handle;
    }
    char_records_highlight(highlight);
    if game_flags & GF_MULTIPLAYER != 0 && char_records_mp_local() == 1 {
        char_records_container_spawn_loot(drops.n as i32, drops.items.as_mut_ptr(), highlight, lock, &at);
    }
}

// ---- The LENT save record -------------------------------------------------------------------------------------------

struct Out {
    p: *mut u8,
    n: usize,
}
impl Out {
    #[inline(always)]
    unsafe fn put<T>(&mut self, v: T) {
        (self.p.add(self.n) as *mut T).write_unaligned(v);
        self.n += size_of::<T>();
    }
}
/// The order in which at most four statuses are saved.
static SORT_ORDER: [u8; 18] = [0x10, 0xa, 9, 8, 1, 7, 5, 0xb, 2, 0, 3, 4, 6, 0xc, 0xd, 0xe, 0xf, 0x11];

unsafe fn put_statuses(o: &mut Out, c: *mut Character) {
    let mut n = 0;
    for id in SORT_ORDER {
        if n >= 4 {
            break;
        }
        let st = (addr_of_mut!((*c).status) as *mut status_effect).add(id as usize);
        if (*st).kind == 0 || (*st).kind == 2 {
            o.put((*st).kind as u8);
            o.put(id);
            o.put((*st).spell as u8);
            o.put(char_records_timer_remaining(addr_of_mut!((*st).timer)));
            o.put(char_records_timer_remaining(addr_of_mut!((*st).tick_timer)));
            o.put((*st).tick_ms);
            o.put((*st).value);
            n += 1;
        }
    }
    while n < 4 {
        o.put(0xffu8);
        o.put([0u8; 18]);
        n += 1;
    }
}
unsafe fn put_stats(o: &mut Out, c: *mut Character) {
    o.put((*c).hp);
    o.put((*c).base_max_hp);
    o.put((*c).ap);
    o.put((*c).base_max_ap);
    o.put((*c).prop_tag);
    let n = char_records_ai_save(c, o.p.add(o.n));
    o.n = (o.n as isize + n as isize) as usize;
}

/// 0x457150 Character::save_state
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_save_state(c: *mut Character, out: *mut u8) -> i32 {
    count(C_SAVE_STATE);
    let mut o = Out { p: out, n: 0 };
    o.put((*c).type_);
    o.put((*c).pos);
    o.put(char_records_heading(addr_of!((*c).orient)));
    o.put((*c).layer);
    o.put((*c).obj_flags);
    o.put((*c).flags);
    match (*c).type_ {
        4 | 5 | 9 => {
            put_statuses(&mut o, c);
            o.put((*c).level);
            put_stats(&mut o, c);
            if (*c).script_object >= 0 {
                let so = (addr_of_mut!(script_objects) as *mut script_object).offset((*c).script_object as isize);
                o.put(char_records_timer_remaining(addr_of_mut!((*so).timer)));
                o.put((*so).cur_action);
                o.put(((*so).suspended == 1) as u8);
            } else {
                o.put(0i32);
                o.put(-1i32);
                o.put(0u8);
            }
        }
        7 => {
            put_statuses(&mut o, c);
            for i in 0..9 {
                let item = equip(c, i);
                o.put(if item.is_null() { -1 } else { type_index((*item).type_) });
            }
            let p = char_records_player((*c).handle);
            for i in 0..36 {
                o.put(char_records_timer_remaining((addr_of_mut!((*p).skill_cooldown) as *mut GameTimer).add(i)));
            }
            for i in 0..36 {
                o.put(*(addr_of!((*c).skill) as *const u8).add(i));
            }
            o.put((*c).level);
            o.put((*c).xp);
            put_stats(&mut o, c);
        }
        _ => {}
    }
    o.put(if (*c).flags & CF_DEAD != 0 { (*c).death_move_sub as u8 } else { 0u8 });
    o.n as i32
}

/// 0x4587f0 character_save_state_size
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_state_size() -> i32 {
    count(C_STATE_SIZE);
    0x17c
}

struct In {
    p: *const u8,
    n: usize,
}
impl In {
    #[inline(always)]
    unsafe fn get<T: Copy>(&mut self) -> T {
        let v = (self.p.add(self.n) as *const T).read_unaligned();
        self.n += size_of::<T>();
        v
    }
}
/// A saved remaining time: MAX_TIME (an invalid timer's) leaves the timer invalid.
unsafe fn load_timer(t: *mut GameTimer, ms: i32) {
    if ms == MAX_TIME {
        (*t).value = -1;
    } else {
        char_records_timer_set(t, ms);
    }
}
unsafe fn get_statuses(r: &mut In, c: *mut Character) {
    for _ in 0..4 {
        let kind: u8 = r.get();
        if kind == 0 || kind == 2 {
            let id: u8 = r.get();
            let st = (addr_of_mut!((*c).status) as *mut status_effect).add(id as usize);
            (*st).kind = kind as i32;
            (*st).spell = r.get::<u8>() as i32;
            load_timer(addr_of_mut!((*st).timer), r.get::<i32>().max(0));
            load_timer(addr_of_mut!((*st).tick_timer), r.get::<i32>().max(0));
            (*st).tick_ms = r.get();
            (*st).value = r.get();
            if id as i32 == STATUS_ICE_COFFIN {
                let fx = char_records_attach_coffin((*c).handle);
                char_records_status_set_8(c, STATUS_ICE_COFFIN, fx);
            }
        } else {
            r.n += 18;
        }
    }
}
unsafe fn get_stats(r: &mut In, c: *mut Character) {
    (*c).hp = r.get();
    (*c).base_max_hp = r.get();
    (*c).ap = r.get();
    (*c).base_max_ap = r.get();
    (*c).prop_tag = r.get();
    let n = char_records_ai_load(c, r.p.add(r.n));
    r.n = (r.n as isize + n as isize) as usize;
}

/// 0x458800 Character::load_state
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_load_state(c: *mut Character, in_: *const u8) -> i32 {
    count(C_LOAD_STATE);
    let mut r = In { p: in_, n: 0 };
    (*c).type_ = r.get();
    (*c).pos = r.get();
    let heading: f32 = r.get();
    char_records_set_heading(addr_of_mut!((*c).orient), heading);
    (*c).last_pos = (*c).pos;
    (*c).last_orient = (*c).orient;
    (*c).layer = r.get();
    (*c).obj_flags = r.get();
    (*c).flags = r.get();
    match (*c).type_ {
        4 | 5 | 9 => {
            get_statuses(&mut r, c);
            (*c).level = r.get();
            if (*c).type_ == 4 {
                (*c).xp = char_records_xp_for_level((*c).level as i32);
            }
            char_records_scale_stats(c);
            get_stats(&mut r, c);
            if (*c).script_object >= 0 {
                let so = (addr_of_mut!(script_objects) as *mut script_object).offset((*c).script_object as isize);
                load_timer(addr_of_mut!((*so).timer), r.get());
                (*so).cur_action = r.get();
                (*so).suspended = (r.get::<u8>() != 0) as u8;
            } else {
                r.n += 9;
            }
        }
        7 => {
            get_statuses(&mut r, c);
            for i in 0..9 {
                let t: i32 = r.get();
                char_records_print_slot(i, if t >= 0 { (*types().offset(t as isize)).name as Str } else { s!("nothing") });
                if t >= 0 {
                    equip_and_free(c, i, char_records_item_create(t));
                } else if i != 5 {
                    free_if(char_records_unequip(c, i));
                }
            }
            let p = char_records_player((*c).handle);
            for i in 0..36 {
                load_timer((addr_of_mut!((*p).skill_cooldown) as *mut GameTimer).add(i), r.get());
            }
            for i in 0..36 {
                *(addr_of_mut!((*c).skill) as *mut u8).add(i) = r.get();
            }
            (*c).level = r.get();
            (*c).xp = r.get();
            get_stats(&mut r, c);
            if (*(*c).info).species == 0xce {
                (*c).attachments[0].slot = 1;
            }
        }
        _ => {}
    }
    let sub: u8 = r.get();
    if (*c).flags & CF_DEAD != 0 {
        (*c).death_move_sub = sub as i32;
        if (*c).type_ == 4 {
            (*c).death_move = char_records_find_move(c, 8, (*c).death_move_sub);
            if (*c).death_move.is_null() {
                (*c).death_move = char_records_find_move(c, 6, (*c).death_move_sub);
            }
        } else {
            (*c).death_move = char_records_find_move(c, 6, (*c).death_move_sub);
        }
        if (*c).death_move.is_null() {
            (*c).death_move = char_records_find_move(c, 6, 0x22);
        }
        if (*c).death_move.is_null() {
            (*c).obj_flags &= !1;
        } else {
            let len = char_records_anim_length((*c).instance, (*(*c).death_move).anim);
            char_records_start_anim((*c).instance, (*(*c).death_move).anim, 1.0, true, 1.0);
            char_records_instance_process((*c).instance, len, false, 1);
        }
        if (*c).type_ != 7 {
            for i in 0..9 {
                free_if(char_records_unequip(c, i));
            }
        }
    }
    if (*c).flags & CF_ALT_CLOAK != 0 && (*(*c).info).species == JOSEPH {
        char_records_alt_texture(c, true, true);
    }
    if (*c).flags & CF_DEAD != 0 {
        live_remove(c);
        live_append(addr_of_mut!(living_list_inactive), c);
    }
    r.n as i32
}

// ---- Text -----------------------------------------------------------------------------------------------------------

/// 0x461dc0 Character::say
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_say(c: *mut Character, text: Str, seconds: f32) {
    count(C_SAY);
    let speech = addr_of_mut!(character_speech) as *mut character_speech_record;
    let mut slot = 0;
    while slot < 16 && (*speech.add(slot)).speaker != (*c).handle {
        slot += 1;
    }
    if slot == 16 {
        let mut best = 100.0f32;
        for i in 0..16 {
            if (*speech.add(i)).speaker == -1 {
                slot = i;
                break;
            }
            if best > (*speech.add(i)).time_left {
                best = (*speech.add(i)).time_left;
                slot = i;
            }
        }
        if slot == 16 {
            return;
        }
    }
    let r = speech.add(slot);
    (*r).time_left = seconds;
    let out = addr_of_mut!((*r).text) as *mut c_char;
    for i in 0..0xff {
        out.add(i).write_volatile(0);
    }
    (*r).speaker = (*c).handle;
    let mut quoted = [0 as c_char; 1024];
    let q = quoted.as_mut_ptr();
    if strlen(text) > 253 {
        count(C_EV_SAY_LONG);
    }
    strcpy(q, s!("\""));
    strncat(q, text, 1021);
    strcat(q, s!("\""));
    // One slot more than the C++'s arrays: gr_split_str writes offsets[num_lines] = -1 after the last line.
    let mut lens = [0i32; 6];
    let mut offsets = [0i32; 6];
    let width = *(addr_of!(character_speech_times) as *const i32).offset(resolution_index as isize);
    let lines = char_records_split(lens.as_mut_ptr(), offsets.as_mut_ptr(), q, width);
    strncpy(out, q.offset(offsets[0] as isize), lens[0] as usize);
    let mut total = lens[0];
    let mut i = 1;
    while i < lines {
        let len = *lens.as_ptr().offset(i as isize);
        if len + total + 1 > 0xff {
            break;
        }
        strcat(out, s!("\n"));
        total += len + 1;
        strncat(out, q.offset(*offsets.as_ptr().offset(i as isize) as isize), len as usize);
        i += 1;
    }
}

/// 0x461fe0 Character::set_floating_text
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_set_floating_text(c: *mut Character, text: Str, seconds: f32, r: u8, g: u8, b: u8) {
    count(C_FLOATING_TEXT);
    let out = addr_of_mut!((*c).float_text) as *mut c_char;
    if strlen(text) as i32 > 16 {
        strncpy(out, text, 16);
        (*c).float_text_nul = 0;
    } else {
        strcpy(out, text); // 16 characters put the terminator in float_text_nul
    }
    (*c).float_text_scale = seconds;
    (*c).float_text_rgb = [r, g, b];
}

/// 0x462070 Character::get_display_name
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_display_name(c: *mut Character, buf: *mut c_char) {
    count(C_DISPLAY_NAME);
    let name = addr_of!((*c).name) as Str;
    if *name == 0 {
        strcpy(buf, char_records_string(352));
        return;
    }
    if game_flags & GF_MULTIPLAYER != 0 && (*c).type_ == 7 && (*c).flags & CF_SUMMON == 0 {
        strcpy(buf, name);
        return;
    }
    let mut n = 0;
    while !matches!(*name.add(n) as u8, 0 | b'#' | b'$' | b'0'..=b'9') {
        n += 1;
    }
    if n != 0 {
        strncpy(buf, name, n);
        *buf.add(n) = 0;
    } else {
        strcpy(buf, name);
    }
    if same(buf, s!("onif")) {
        strcpy(buf, char_records_string(351));
        return;
    }
    strcpy(buf, char_records_localize_name(buf));
}

// ---- Hero models ----------------------------------------------------------------------------------------------------

/// 0x4628a0 Character::apply_hero_model
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_apply_hero_model(c: *mut Character, heavy: i32) {
    count(C_APPLY_MODEL);
    let species = (*(*c).info).species;
    let models = match species {
        JOSEPH | JEKHAR | FLECE => 2,
        ROSALIND => 1,
        _ => 0,
    };
    if heavy < 0 || heavy >= models {
        return;
    }
    let mut tex: [Str; 6] = [null(); 6];
    char_records_reload_mesh(c, heavy);
    let worn = |slot: usize| {
        let item = equip(c, slot);
        if item.is_null() {
            null_mut()
        } else {
            (*item).type_
        }
    };
    let (cloak, torso, helmet, legs) = (worn(3), worn(4), worn(7), worn(8));
    if !torso.is_null() {
        tex[4] = texture_of(torso, heavy, species, 0);
    }
    if !cloak.is_null() {
        tex[5] = texture_of(cloak, heavy, species, ((*c).flags & CF_ALT_CLOAK != 0) as usize);
    }
    if !helmet.is_null() {
        tex[0] = texture_of(helmet, heavy, species, 2);
        tex[1] = texture_of(helmet, heavy, species, 0);
        tex[2] = texture_of(helmet, heavy, species, 1);
    }
    if !helmet.is_null() && (*helmet).slot == 8 {
        tex[3] = texture_of(helmet, heavy, species, 3);
    } else if !legs.is_null() {
        tex[3] = texture_of(legs, heavy, species, 0);
    }
    let mut part = 0;
    for t in tex {
        char_records_underwear(c, part, t);
        part += 1;
    }
}

/// 0x462a20 Character::set_underwear_textures
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_set_underwear(c: *mut Character, part: i32, texture: Str) {
    count(C_UNDERWEAR);
    #[rustfmt::skip]
    let defaults: [[Str; 6]; 4] = [
        [s!("Joseph05.tga"), s!("Torso_Uwear_Josp.tga"), null(), s!("Thigh_Uwear_Josp.tga"),
         s!("Leg_Uwear_Josp.tga"), s!("Arms_Uwear_Josp.tga")],
        [s!("Jekhar02.tga"), s!("Torso_Uwear_Jekr.tga"), null(), s!("Thigh_Uwear_Jekr.tga"),
         s!("Leg_Uwear_Jekr.tga"), s!("Arms_Uwear_Jekr.tga")],
        [s!("Flece06.tga"), s!("Torso_Uwear_Flec.tga"), s!("Cape_Uwear_Flec.tga"), s!("Thigh_Uwear_Flec.tga"),
         s!("Leg_Uwear_Flec.tga"), s!("Arms_Uwear_Flec.tga")],
        [s!("Rosal06.tga"), s!("Torso_Uwear_Ros.tga"), s!("Cape_Uwear_Ros.tga"), s!("Thigh_Uwear_Ros.tga"),
         s!("Leg_Uwear_Ros.tga"), s!("Arms_Uwear_Ros.tga")],
    ];
    static SLOTS: [[i32; 6]; 4] = [[4, 0, -1, 1, 2, 3], [1, 0, -1, 3, 4, 2], [5, 2, 0, 1, 4, 3], [5, 1, 0, 3, 4, 2]];
    let species = (*(*c).info).species;
    if species < JOSEPH || species > ROSALIND || (species <= JEKHAR && part == 2) {
        return;
    }
    let at = species as isize * 6 + part as isize; // unchecked, as the C++ (every caller passes 0 to 5)
    let texture = if !texture.is_null() {
        texture
    } else if species == JOSEPH && (*c).flags & CF_ALT_CLOAK != 0 && part == 5 {
        s!("Arms_Underwear1A_Josp.tga")
    } else {
        *(defaults.as_ptr() as *const Str).offset(at)
    };
    let slot = *(SLOTS.as_ptr() as *const i32).offset(at);
    if game_flags & GF_MULTIPLAYER == 0 {
        char_records_replace_texture(c, slot, texture);
        return;
    }
    let app = char_records_multi_appearance((*c).info);
    if !app.is_null() {
        char_records_replace_bitmap(*app.offset(slot as isize), texture);
    }
}

/// 0x462c80 Character::set_armour_alt_texture
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_set_alt_texture(c: *mut Character, on: bool, force: bool) {
    count(C_ALT_TEXTURE);
    if (*(*c).info).species != JOSEPH {
        return;
    }
    if on != ((*c).flags & CF_ALT_CLOAK != 0) {
        (*c).flags ^= CF_ALT_CLOAK;
    } else if !force {
        return;
    }
    let cloak = equip(c, 3);
    let t = if cloak.is_null() {
        null()
    } else {
        texture_of((*cloak).type_, 0, JOSEPH, ((*c).flags & CF_ALT_CLOAK != 0) as usize)
    };
    char_records_underwear(c, 5, t);
}

/// 0x462ec0 Character::hero_model_prefix: the model's render mask (the C++ returns the int as a const char *)
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_model_prefix(c: *mut Character) -> i32 {
    count(C_MODEL_PREFIX);
    let species = (*(*c).info).species;
    if species < JOSEPH || species > ROSALIND {
        return 0;
    }
    let helmet = equip(c, 7);
    if helmet.is_null() {
        return *(addr_of!(hero_model_prefix_table) as *const i32).offset(species as isize);
    }
    let heavy = (*(*helmet).type_).slot == 8;
    let model = match (species, heavy) {
        (JOSEPH, false) => s!("joseph"),
        (JOSEPH, true) => s!("heavy joseph"),
        (JEKHAR, false) => s!("jekhar"),
        (JEKHAR, true) => s!("heavy jekhar"),
        (FLECE, false) => s!("flece"),
        (FLECE, true) => s!("heavy flece"),
        (_, false) => s!("rosalind"),
        (_, true) => s!("heavy rosalind"),
    };
    let index = char_records_hero_model_index(model);
    if index < 0 {
        return 0;
    }
    *(addr_of!((*(*helmet).type_).render_mask) as *const u8).offset(index as isize) as i32
}

// ---- The unit's tables and its console command ----------------------------------------------------------------------

/// 0x462d80 living_entity_reset_tables
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_reset_tables() {
    count(C_RESET_TABLES);
    for i in 0..5 {
        (*(addr_of_mut!(move_fades) as *mut move_fade).add(i)).handle = -1;
    }
    for i in 0..16 {
        (*(addr_of_mut!(character_speech) as *mut character_speech_record).add(i)).speaker = -1;
    }
    for i in 0..100 {
        (*(addr_of_mut!(spell_cooldowns) as *mut spell_cooldown).add(i)).handle = -1;
    }
    for i in 0..108 {
        char_records_timer_set((addr_of_mut!(spell_global_timers) as *mut GameTimer).add(i), 0);
    }
}

/// 0x463080 cmd_chance_gold
#[no_mangle]
pub unsafe extern "C" fn rs_char_records_cmd_chance_gold() {
    count(C_CMD_CHANCE_GOLD);
    if calling_a_command_function != 0 {
        char_records_command_float(); console_stop!();
        Chance_to_drop_gold = command_argument_float;
    }
    if doing_help_for_comand != 0 {
        char_records_command_help();
    }
    if checking_status_for_command != 0 {
        char_records_command_status(Chance_to_drop_gold);
    }
}
