//! The objects' members of game/objects.cpp, game/unnamed_fx_0x489c40.cpp and game/characterinfo.cpp: the virtual
//! deinits (obj, item_obj, container, effect_object), Character::process_anim / fill_locomotion_anims /
//! anim_lod_skip, summon_stash_for_cutscene, summon_restore_after_cutscene, charinfo_create_character_instance.

use super::lay::*;
use super::*;
use core::ffi::{c_char, c_int, c_uint};
use core::ptr::{addr_of_mut, null_mut};

type Ch = *mut u8;

// item_obj (0xc8), container (0x138), effect_object (0x130), fx_char_link (0x28), obj_slot (0x18).
const IO_ITEM: usize = 0xa8;
const IO_COUNT: usize = 0xb0;
const IO_IN_CONTAINER: usize = 0xb8;
const FX_PREV: usize = 0xb0;
const FX_INSTANCE: usize = 0xb8;
const FX_BITS: usize = 0xd8;
const FX_AVOID_AREA: usize = 0x11c;
const FX_SPELL_EFFECT: usize = 0x128;
const LK_NEXT: usize = 0x0;
const LK_PREV: usize = 0x8;
const LK_FX: usize = 0x10;
const LK_CHARACTER: usize = 0x20;
const SL_NEXT: usize = 0x0;
const SL_PREV: usize = 0x8;
const SL_OBJECT: usize = 0x10;
// move_info, char_info, character_instance, ca_character, Mempool, item_info, ItemType.
const MV_ANIM: usize = 0x10;
const MV_TRIGGERS: usize = 0x24;
const CI_NAME: usize = 0x0;
const CI_VFX: usize = 0x18;
const CI_ALT_TEXTURES: usize = 0x310;
const CI_ALT_PARENT: usize = 0x320;
const II_TYPE: usize = 0x8;
const IT_WEAPON_CLASS: usize = 0xc8;
const CF_ANIM_LOD: u32 = 0x800_0000;
const CF_ANIM_LOD_PREV: u32 = 0x1000_0000;
const CF_SUMMON: u32 = 0x100;
const NUM_LOCO_ANIMS: usize = 18;

extern "C" {
    static mut game_flags: c_int;
    static mut num_objects: c_int;
    static mut obj_used_list: *mut u8;
    static mut obj_free_list: *mut u8;
    static mut fx_char_link_used: u8;
    static mut fx_char_link_free: u8;
    static mut fx_count: c_int;
    static mut fx_active_list: u8;
    static mut level_is_town: bool;
    static mut cur_character: Ch;
    static mut cur_summon: Ch;
    static mut summon_player: *mut u8;
    static mut stashed_summon: Ch;
    static mut stashed_summon_player: *mut u8;
    static mut summon_stash_level_offset: c_uint;
    static mut living_list: u8;
    static mut living_list_inactive: u8;
    static mut obj_active_list: u8;
    static mut num_char_infos: c_int;
    static mut char_infos: u8;
    static mut charinfo_level_mem_used: c_uint;
    static locomotion_anim_names: [*const c_char; NUM_LOCO_ANIMS];

    #[cfg_attr(feature = "retired_object_life", link_name = "rs_item_free")] fn object_life_cb_item_free(item: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_container_remove_item")] fn object_life_cb_container_remove_item(c: *mut u8, it: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_container_clear")] fn object_life_cb_container_clear(c: *mut u8);
    fn object_life_cb_printf_container(handle: c_int);
    fn object_life_cb_printf_destroying_aa();
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_spells_spell_effect_free")] fn object_life_cb_spell_effect_free(e: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_effect_mem_vfx_instance_free")] fn object_life_cb_vfx_instance_free(i: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_avoidance_avoid_area_remove")] fn object_life_cb_avoid_area_remove(slot: c_int);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_char_motion_is_in_view")] fn object_life_cb_is_in_view(c: Ch, r: f32) -> bool;
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_ci_process")] fn object_life_cb_instance_process(ci: *mut u8, t: f32, visible: bool, lod: c_int);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_characterinfo_charinfo_find_anim")] fn object_life_cb_charinfo_find_anim(info: *mut u8, name: *const c_char) -> c_int;
    // summon_stash_for_cutscene / summon_restore_after_cutscene / charinfo_create_character_instance
    fn object_life_cb_level_mempool() -> *mut u8;
    fn object_life_cb_summon_mempool() -> *mut u8;
    fn object_life_cb_ai_is_mode(c: Ch, mode: c_int, sub: c_int) -> bool;
    fn object_life_cb_ai_begin_emerge(c: Ch);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_ci_get_anim_length")] fn object_life_cb_get_anim_length(ci: *mut u8, anim: c_int) -> f32;
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_ci_process")] fn object_life_cb_instance_process3(ci: *mut u8, t: f32, visible: bool, lod: c_int);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_char_motion_move_trigger_time_left")] fn object_life_cb_move_trigger_time_left(c: Ch, id: c_int) -> f32;
    fn object_life_cb_ai_summon_emerge_update(c: Ch);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_fx_fx_destroy")] fn object_life_cb_fx_destroy(h: c_int);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_characterinfo_charinfo_unload_anims")] fn object_life_cb_charinfo_unload_anims(info: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_skeleton_character_release")] fn object_life_cb_character_release(ca: *mut u8);
    fn object_life_cb_party_remove_member(c: Ch);
    fn object_life_cb_party_add_member(c: Ch);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_ci_clear_action_anims")] fn object_life_cb_clear_action_anims(ci: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_ci_clear_state_anims")] fn object_life_cb_clear_state_anims(ci: *mut u8);
    fn object_life_cb_fx_end_owned(h: c_int, b: bool);
    fn object_life_cb_deinit(o: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_characterinfo_charinfo_free_moves")] fn object_life_cb_charinfo_free_moves(info: *mut u8);
    fn object_life_cb_script_anim_pool_reset();
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_allocators_set_current_mempool")] fn object_life_cb_set_current_mempool(p: *mut u8);
    fn object_life_cb_load_party_anims(info: *mut u8, weapon_class: c_int);
    fn object_life_cb_fx_attach_vfx(vfx: *const c_char, h: c_int);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_characterinfo_charinfo_select_mempool")] fn object_life_cb_select_mempool(species: c_int, summon: c_int) -> *mut u8;
    fn object_life_cb_character_load(name: *mut *mut c_char, alt_textures: c_int) -> *mut u8;
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_new_character_instance")] fn object_life_cb_new_character_instance(ca: *mut u8) -> *mut u8;
    fn object_life_cb_species_is_hero(species: c_int) -> bool;
    fn object_life_cb_reload_slot_textures(info: *mut u8, ca: *mut u8);
}

// ---- the deinits -------------------------------------------------------------------------------------------------

/// obj::deinit 0x469e10 (virtual): unlinks, counts down, gives the handle slot back.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_obj_deinit(o: *mut u8) {
    count(C_OBJ_DEINIT);
    obj_deinit(o);
}
unsafe fn obj_deinit(o: *mut u8) {
    let next: *mut u8 = rd(o, OB_NEXT);
    let prev: *mut u8 = rd(o, OB_PREV);
    if !next.is_null() && !prev.is_null() {
        wr::<*mut u8>(prev, OB_NEXT, next);
        wr::<*mut u8>(next, OB_PREV, prev);
        wr::<*mut u8>(o, OB_NEXT, null_mut());
        wr::<*mut u8>(o, OB_PREV, null_mut());
    }
    num_objects -= 1;
    let mut slot = obj_used_list;
    while !slot.is_null() {
        if rd::<*mut u8>(slot, SL_OBJECT) == o {
            plist_remove(addr_of_mut!(obj_used_list), slot);
            plist_append(addr_of_mut!(obj_free_list), slot);
            wr::<*mut u8>(slot, SL_OBJECT, null_mut());
            break;
        }
        let n: *mut u8 = rd(slot, SL_NEXT);
        slot = if n == obj_used_list { null_mut() } else { n };
    }
}
unsafe fn plist_remove(head: *mut *mut u8, e: *mut u8) {
    if *head == e {
        if rd::<*mut u8>(e, SL_NEXT) == e {
            wr::<*mut u8>(e, SL_NEXT, null_mut());
            wr::<*mut u8>(e, SL_PREV, null_mut());
            *head = null_mut();
            return;
        }
        *head = rd(e, SL_NEXT);
    }
    let n: *mut u8 = rd(e, SL_NEXT);
    let p: *mut u8 = rd(e, SL_PREV);
    wr::<*mut u8>(p, SL_NEXT, n);
    wr::<*mut u8>(n, SL_PREV, p);
    wr::<*mut u8>(e, SL_NEXT, null_mut());
    wr::<*mut u8>(e, SL_PREV, null_mut());
}
unsafe fn plist_append(head: *mut *mut u8, e: *mut u8) {
    if (*head).is_null() {
        wr::<*mut u8>(e, SL_NEXT, e);
        wr::<*mut u8>(e, SL_PREV, e);
        *head = e;
    } else {
        let h = *head;
        let hp: *mut u8 = rd(h, SL_PREV);
        wr::<*mut u8>(e, SL_PREV, hp);
        wr::<*mut u8>(e, SL_NEXT, h);
        wr::<*mut u8>(hp, SL_NEXT, e);
        wr::<*mut u8>(h, SL_PREV, e);
    }
}

/// item_obj::deinit 0x46a710.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_item_obj_deinit(o: *mut u8) {
    count(C_ITEM_OBJ_DEINIT);
    let cont: *mut u8 = rd(o, IO_IN_CONTAINER);
    if !cont.is_null() {
        object_life_cb_container_remove_item(cont, o);
        wr::<*mut u8>(o, IO_IN_CONTAINER, null_mut());
    }
    let item: *mut u8 = rd(o, IO_ITEM);
    if !item.is_null() {
        object_life_cb_item_free(item);
    }
    wr::<*mut u8>(o, IO_ITEM, null_mut());
    wr::<c_int>(o, IO_COUNT, 0);
    wr::<c_int>(o, OB_TYPE, 0);
    count(C_OBJ_DEINIT);
    obj_deinit(o);
}

/// container::deinit 0x46a920.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_container_deinit(o: *mut u8) {
    count(C_CONTAINER_DEINIT);
    object_life_cb_printf_container(rd(o, OB_HANDLE));
    object_life_cb_container_clear(o);
    count(C_OBJ_DEINIT);
    obj_deinit(o);
    wr::<c_int>(o, OB_TYPE, 0);
}

/// effect_object::deinit 0x489dc0.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_effect_object_deinit(o: *mut u8) {
    count(C_EFFECT_OBJECT_DEINIT);
    let se: *mut u8 = rd(o, FX_SPELL_EFFECT);
    if !se.is_null() {
        object_life_cb_spell_effect_free(se);
        wr::<*mut u8>(o, FX_SPELL_EFFECT, null_mut());
    }
    let inst: *mut u8 = rd(o, FX_INSTANCE);
    if !inst.is_null() && rd::<u32>(o, FX_BITS) & 8 == 0 {
        object_life_cb_vfx_instance_free(inst);
        wr::<*mut u8>(o, FX_INSTANCE, null_mut());
    }
    let aa: c_int = rd(o, FX_AVOID_AREA);
    if aa >= 0 {
        object_life_cb_printf_destroying_aa();
        object_life_cb_avoid_area_remove(aa);
    }
    let used = addr_of_mut!(fx_char_link_used);
    let free = addr_of_mut!(fx_char_link_free);
    let mut l: *mut u8 = rd(used, LK_NEXT);
    let mut next: *mut u8 = rd(l, LK_NEXT);
    while l != used {
        if rd::<*mut u8>(l, LK_FX) == o {
            // list_remove(l)
            let n: *mut u8 = rd(l, LK_NEXT);
            let p: *mut u8 = rd(l, LK_PREV);
            wr::<*mut u8>(p, LK_NEXT, n);
            wr::<*mut u8>(n, LK_PREV, p);
            wr::<*mut u8>(l, LK_NEXT, null_mut());
            wr::<*mut u8>(l, LK_PREV, null_mut());
            let c: *mut u8 = rd(l, LK_CHARACTER);
            if !c.is_null() {
                wr::<u32>(c, CH_FLAGS, rd::<u32>(c, CH_FLAGS) & !0x20_0000);
            }
            // list_append(&fx_char_link_free, l)
            let fp: *mut u8 = rd(free, LK_PREV);
            wr::<*mut u8>(l, LK_PREV, fp);
            wr::<*mut u8>(l, LK_NEXT, free);
            wr::<*mut u8>(fp, LK_NEXT, l);
            wr::<*mut u8>(free, LK_PREV, l);
        }
        l = next;
        next = rd(next, LK_NEXT);
    }
    let mut l: *mut u8 = rd(used, LK_NEXT);
    while l != used {
        let c: *mut u8 = rd(l, LK_CHARACTER);
        if !c.is_null() {
            wr::<u32>(c, CH_FLAGS, rd::<u32>(c, CH_FLAGS) | 0x20_0000);
        }
        l = rd(l, LK_NEXT);
    }
    // fx_list_remove(this)
    let n: *mut u8 = rd(o, FX_NEXT);
    let p: *mut u8 = rd(o, FX_PREV);
    wr::<*mut u8>(p, FX_NEXT, n);
    wr::<*mut u8>(n, FX_PREV, p);
    wr::<*mut u8>(o, FX_NEXT, null_mut());
    wr::<*mut u8>(o, FX_PREV, null_mut());
    fx_count -= 1;
    wr::<c_int>(o, OB_TYPE, 0);
    count(C_OBJ_DEINIT);
    obj_deinit(o);
}

// ---- Character -----------------------------------------------------------------------------------------------------

/// Character::anim_lod_skip 0x46ad10.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_anim_lod_skip(c: Ch) -> bool {
    count(C_ANIM_LOD_SKIP);
    anim_lod_skip(c)
}
unsafe fn anim_lod_skip(c: Ch) -> bool {
    let mut f: u32 = rd(c, CH_FLAGS);
    if f & CF_ANIM_LOD != 0 {
        f |= CF_ANIM_LOD_PREV;
    } else {
        f &= !CF_ANIM_LOD_PREV;
    }
    f &= !CF_ANIM_LOD;
    wr(c, CH_FLAGS, f);
    let inst: *mut u8 = rd(c, CH_INSTANCE);
    if rd::<f32>(c, CH_LOCO_BLEND) < 0.0005 && rd::<c_int>(inst, CHI_ACTION_ANIM) == -1 {
        wr(c, CH_FLAGS, rd::<u32>(c, CH_FLAGS) | CF_ANIM_LOD);
        let n = rd::<c_int>(c, CH_ANIM_LOD_COUNTER).wrapping_add(1);
        wr(c, CH_ANIM_LOD_COUNTER, n);
        if n > 4 {
            wr::<c_int>(c, CH_ANIM_LOD_COUNTER, 0);
            return false;
        }
        return true;
    }
    false
}

/// Character::process_anim 0x46adf0 (the profile label is empty in this build).
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_process_anim(c: Ch, frametime: f32) {
    count(C_PROCESS_ANIM);
    let mut lod: c_int = 1;
    if game_flags & 0x8 != 0 || game_flags & 0x20 != 0 {
        lod = 0;
    }
    let mut visible = false;
    if object_life_cb_is_in_view(c, 1.0) || rd::<u32>(c, OB_FLAGS) & 0x20 != 0 {
        visible = true;
    }
    if level_is_town {
        count(C_ANIM_LOD_SKIP);
        if anim_lod_skip(c) && rd::<u32>(c, CH_FLAGS) & CF_ANIM_LOD_PREV != 0 {
            let d = sub(rd(cur_character, OB_POS), rd(c, OB_POS));
            if len_sq(d) > 225.0 {
                object_life_cb_instance_process(rd(c, CH_INSTANCE), frametime, true, lod);
                return;
            }
        }
    }
    object_life_cb_instance_process(rd(c, CH_INSTANCE), frametime, visible, lod);
}

/// Character::fill_locomotion_anims 0x46af70.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_fill_locomotion_anims(c: Ch) {
    count(C_FILL_LOCOMOTION_ANIMS);
    for i in 0..NUM_LOCO_ANIMS {
        let name = locomotion_anim_names[i];
        let a = object_life_cb_charinfo_find_anim(rd(c, CH_INFO), name);
        wr::<c_int>(c, CH_LOCO_ANIMS + i * 4, a);
    }
    let g = |i: usize| rd::<c_int>(c, CH_LOCO_ANIMS + i * 4);
    let s = |i: usize, v: c_int| wr::<c_int>(c, CH_LOCO_ANIMS + i * 4, v);
    // stand 0, norm_walk 1, norm_run 2, ready 3, walk 4, run 5, and the hurt ones 6-11 in the same order
    if g(0) < 0 { s(0, g(3)); }
    if g(3) < 0 { s(3, g(0)); }
    if g(4) < 0 { s(4, g(1)); }
    if g(1) < 0 { s(1, g(4)); }
    if g(5) < 0 { s(5, g(2)); }
    if g(2) < 0 { s(2, g(5)); }
    if g(6) < 0 { s(6, g(0)); }
    if g(9) < 0 { s(9, g(3)); }
    if g(10) < 0 { s(10, g(1)); }
    if g(7) < 0 { s(7, g(4)); }
    if g(11) < 0 { s(11, g(2)); }
    if g(8) < 0 { s(8, g(5)); }
}

// ---- the summon around a cutscene (game/characterinfo.cpp) -----------------------------------------------------

/// summon_stash_for_cutscene 0x448000 (FIXED_BUILD's C317 test of the move included).
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_summon_stash_for_cutscene() {
    count(C_SUMMON_STASH);
    let s = cur_summon;
    let level = object_life_cb_level_mempool();
    let summon_pool = object_life_cb_summon_mempool();
    stashed_summon = null_mut();
    stashed_summon_player = null_mut();
    summon_stash_level_offset = rd(level, MP_OFFSET);
    if !s.is_null() {
        if rd::<u32>(s, CH_FLAGS) & 0x800 != 0 {
            return;
        }
        if rd::<u32>(s, OB_FLAGS) & 1 == 0 && !object_life_cb_ai_is_mode(s, 6, -1) {
            object_life_cb_ai_begin_emerge(cur_summon);
            let mv: *mut u8 = rd(cur_summon, CH_CUR_MOVE);
            if !mv.is_null() {
                let t = object_life_cb_get_anim_length(rd(cur_summon, CH_INSTANCE), rd(mv, MV_ANIM));
                object_life_cb_instance_process3(rd(cur_summon, CH_INSTANCE), t - 0.01, false, 0);
                for i in 0..3usize {
                    let id: c_int = rd(mv, MV_TRIGGERS + i * 8);
                    let left = object_life_cb_move_trigger_time_left(cur_summon, id);
                    let tm: f32 = rd(mv, MV_TRIGGERS + i * 8 + 4);
                    // time -= left + 0.1f: in double, rounded once
                    wr::<f32>(mv, MV_TRIGGERS + i * 8 + 4, (tm as f64 - (left as f64 + 0.1f32 as f64)) as f32);
                }
            }
            object_life_cb_ai_summon_emerge_update(cur_summon);
            let head = addr_of_mut!(fx_active_list);
            let mut fx: *mut u8 = rd(head, FX_NEXT);
            while fx != head {
                if rd::<c_int>(fx, FX_KIND) == 8 && rd::<c_int>(fx, FX_OWNER) == rd::<c_int>(cur_summon, OB_HANDLE) {
                    object_life_cb_fx_destroy(rd(fx, FX_HANDLE));
                    break;
                }
                fx = rd(fx, FX_NEXT);
            }
        }
        object_life_cb_charinfo_unload_anims(rd(cur_summon, CH_INFO));
        object_life_cb_character_release(rd(rd::<*mut u8>(cur_summon, CH_INSTANCE), CHI_CHARACTER));
        stashed_summon = cur_summon;
        stashed_summon_player = summon_player;
        if !summon_player.is_null() {
            object_life_cb_party_remove_member(cur_summon);
        } else {
            let c = cur_summon;
            let ln: Ch = rd(c, CH_LIVE_NEXT);
            let lp: Ch = rd(c, CH_LIVE_PREV);
            wr::<Ch>(lp, CH_LIVE_NEXT, ln);
            let c = cur_summon;
            let ln: Ch = rd(c, CH_LIVE_NEXT);
            let lp: Ch = rd(c, CH_LIVE_PREV);
            wr::<Ch>(ln, CH_LIVE_PREV, lp);
            wr::<Ch>(cur_summon, CH_LIVE_NEXT, null_mut());
            wr::<Ch>(cur_summon, CH_LIVE_PREV, null_mut());
            let c = cur_summon;
            let n: *mut u8 = rd(c, OB_NEXT);
            let p: *mut u8 = rd(c, OB_PREV);
            wr::<*mut u8>(p, OB_NEXT, n);
            let c = cur_summon;
            let n: *mut u8 = rd(c, OB_NEXT);
            let p: *mut u8 = rd(c, OB_PREV);
            wr::<*mut u8>(n, OB_PREV, p);
            wr::<*mut u8>(cur_summon, OB_NEXT, null_mut());
            wr::<*mut u8>(cur_summon, OB_PREV, null_mut());
        }
        wr::<u32>(cur_summon, CH_FLAGS, rd::<u32>(cur_summon, CH_FLAGS) | 8);
        object_life_cb_clear_action_anims(rd(cur_summon, CH_INSTANCE));
        object_life_cb_clear_state_anims(rd(cur_summon, CH_INSTANCE));
        object_life_cb_fx_end_owned(rd(cur_summon, OB_HANDLE), true);
        wr::<c_uint>(summon_pool, MP_OFFSET, 0);
    } else {
        let head = addr_of_mut!(living_list_inactive);
        let mut c: Ch = rd(head, CH_LIVE_NEXT);
        let mut next: Ch = rd(c, CH_LIVE_NEXT);
        while c != head {
            let f: u32 = rd(c, CH_FLAGS);
            if f & 0x80 != 0 && f & CF_SUMMON != 0 && f & 0x40000 == 0 {
                object_life_cb_fx_end_owned(rd(c, OB_HANDLE), true);
                object_life_cb_deinit(c);
            }
            c = next;
            next = rd(next, CH_LIVE_NEXT);
        }
        wr::<c_uint>(summon_pool, MP_OFFSET, 0);
    }
}

/// summon_restore_after_cutscene 0x448500.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_summon_restore_after_cutscene() {
    count(C_SUMMON_RESTORE);
    let level = object_life_cb_level_mempool();
    let summon_pool = object_life_cb_summon_mempool();
    let mut i: c_int = 0;
    while i < num_char_infos {
        object_life_cb_charinfo_free_moves((addr_of_mut!(char_infos) as *mut u8).add(i as usize * CI_SIZE));
        i += 1;
    }
    object_life_cb_script_anim_pool_reset();
    if !stashed_summon.is_null() {
        cur_summon = stashed_summon;
        summon_player = stashed_summon_player;
        if !summon_player.is_null() {
            object_life_cb_party_add_member(cur_summon);
        } else {
            let oal = addr_of_mut!(obj_active_list);
            wr::<*mut u8>(cur_summon, OB_PREV, rd(oal, OB_PREV));
            wr::<*mut u8>(cur_summon, OB_NEXT, oal);
            wr::<*mut u8>(rd(oal, OB_PREV), OB_NEXT, cur_summon);
            wr::<*mut u8>(oal, OB_PREV, cur_summon);
            let ll = addr_of_mut!(living_list);
            wr::<Ch>(cur_summon, CH_LIVE_PREV, rd(ll, CH_LIVE_PREV));
            wr::<Ch>(cur_summon, CH_LIVE_NEXT, ll);
            wr::<Ch>(rd(ll, CH_LIVE_PREV), CH_LIVE_NEXT, cur_summon);
            wr::<Ch>(ll, CH_LIVE_PREV, cur_summon);
        }
        wr::<u32>(cur_summon, CH_FLAGS, rd::<u32>(cur_summon, CH_FLAGS) & !8);
        stashed_summon = null_mut();
        stashed_summon_player = null_mut();
        wr::<c_uint>(summon_pool, MP_OFFSET, 0);
        object_life_cb_set_current_mempool(summon_pool);
        count(C_CREATE_CHARACTER_INSTANCE);
        let ci = create_character_instance(rd(cur_summon, CH_INFO), 1);
        wr::<*mut u8>(cur_summon, CH_INSTANCE, ci);
        let e5: *mut u8 = rd(cur_summon, CH_EQUIPMENT + 5 * 8);
        let wc = if !e5.is_null() { rd::<c_int>(rd::<*mut u8>(e5, II_TYPE), IT_WEAPON_CLASS) } else { 0 };
        object_life_cb_load_party_anims(rd(cur_summon, CH_INFO), wc);
        let vfx: *const c_char = rd(rd::<*mut u8>(cur_summon, CH_INFO), CI_VFX);
        if !vfx.is_null() {
            object_life_cb_fx_attach_vfx(vfx, rd(cur_summon, OB_HANDLE));
        }
        object_life_cb_set_current_mempool(null_mut());
        wr::<c_uint>(level, MP_OFFSET, summon_stash_level_offset);
        return;
    }
    wr::<c_uint>(level, MP_OFFSET, summon_stash_level_offset);
}

/// charinfo_create_character_instance 0x448de0.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_charinfo_create_character_instance(info: *mut u8, summon: c_int) -> *mut u8 {
    count(C_CREATE_CHARACTER_INSTANCE);
    create_character_instance(info, summon)
}
unsafe fn create_character_instance(info: *mut u8, summon: c_int) -> *mut u8 {
    let pool = object_life_cb_select_mempool(rd(info, CI_SPECIES), summon);
    object_life_cb_set_current_mempool(pool);
    let start: c_uint = rd(pool, MP_OFFSET);
    let alt: *mut u8 = rd(info, CI_ALT_PARENT);
    let ca = if !alt.is_null() {
        object_life_cb_character_load(alt.add(CI_NAME) as *mut *mut c_char, rd::<c_int>(info, CI_ALT_TEXTURES))
    } else {
        object_life_cb_character_load(info.add(CI_NAME) as *mut *mut c_char, 0)
    };
    let ci = object_life_cb_new_character_instance(ca);
    object_life_cb_set_current_mempool(null_mut());
    let end: c_uint = rd(pool, MP_OFFSET);
    if summon == 0 && !object_life_cb_species_is_hero(rd(info, CI_SPECIES)) {
        charinfo_level_mem_used = charinfo_level_mem_used.wrapping_add(end.wrapping_sub(start));
    }
    if game_flags & 2 != 0 {
        object_life_cb_reload_slot_textures(info, ca);
    }
    ci
}
