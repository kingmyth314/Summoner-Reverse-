//! Round 3 of the parallel Rust port (2026-12-14): game/objects.cpp of Sum.exe (0x4697e0-0x46b45b): the object handle
//! slots, the base object's list and handle functions, the item objects and their pool, containers, the per-frame
//! object update. Not ported: the constructors and destructors, the three virtual deinit, Character::process_anim (a
//! profile_label local with a destructor) and Character's two other members (Character is final in the modern build,
//! so the window device cannot derive its reference class: notes).
//!
//! **Rust owns the unit's data** (src/rust/notes/objects-design.md): `obj_slots`, `obj_used_list`, `obj_free_list`,
//! `obj_slots_unk_9438a8`, `num_objects`, `obj_handle_next`, `obj_handle_max`, `objects_initialized` and the storage of
//! `item_obj_pool` are `#[no_mangle]` statics under their C names; the C++ declarations (engine/objects/objects.h)
//! resolve to them, so C++ that keeps pointers into the slots or the pool (containers, the object list) and the save
//! code that writes `obj_handle_next` work on this memory. The pool's records are C++ objects with a vtable: the glue
//! (modern/rust_objects.cpp) constructs them with placement new before main; this file only reserves the bytes (one
//! spare record after the 1000, see `item_obj_spawn`). `obj_active_list` stays C++.
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`): a float expression is evaluated in f64 and rounded at stores, arguments and returns.
//! The C++ objects (obj, item_obj, container, Character, character_instance, item_info, ItemType, vim, lobj, Player,
//! the speech and cooldown records) are read through byte offsets; the same numbers are static_asserts in
//! src/decomp/include/engine/rust/objects_rust.h. Calls out of the unit go through `extern "C"` shims `rs_cb_ob_*`
//! (modern/rust_objects.cpp); calls between the unit's functions are plain Rust calls.
//!
//! `cargo test` builds the layout constants and the statics only (the game part refers to C++ globals and shims).

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

use core::ptr::null_mut;

pub const MAX_OBJECTS: usize = 1000;
pub const MAX_ITEM_OBJS: usize = 1000;
/// sizeof(item_obj) in the 64-bit build (objects_rust.h asserts it).
pub const ITEM_OBJ_SIZE: usize = 200;

/// One handle slot (obj_slot, 24 bytes): circular lists through next / prev, headed by a pointer (NULL = empty).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjSlot {
    pub next: *mut ObjSlot,
    pub prev: *mut ObjSlot,
    pub object: *mut u8,
}
const _: () = assert!(core::mem::size_of::<ObjSlot>() == 24);

#[repr(C, align(16))]
pub struct ObjSlots(pub [ObjSlot; MAX_OBJECTS]);
/// The item object pool's bytes: 1000 records as the C++ declares, and one spare (`item_obj_spawn` on a full pool
/// indexes record 1000; in Sum.exe that is `obj_active_list`, here a record of its own, counted).
#[repr(C, align(16))]
pub struct ItemObjPool(pub [[u8; ITEM_OBJ_SIZE]; MAX_ITEM_OBJS + 1]);
const _: () = assert!(core::mem::size_of::<ItemObjPool>() >= ITEM_OBJ_SIZE * (MAX_ITEM_OBJS + 1));

const NULL_SLOT: ObjSlot = ObjSlot { next: null_mut(), prev: null_mut(), object: null_mut() };

#[no_mangle]
pub static mut obj_handle_next: i32 = 1;
#[no_mangle]
pub static mut obj_handle_max: i32 = 0x7fffffff / MAX_OBJECTS as i32;
#[no_mangle]
pub static mut num_objects: i32 = 0;
#[no_mangle]
pub static mut obj_used_list: *mut ObjSlot = null_mut();
#[no_mangle]
pub static mut obj_slots_unk_9438a8: i32 = 0;
#[no_mangle]
pub static mut obj_free_list: *mut ObjSlot = null_mut();
#[no_mangle]
pub static mut obj_slots: ObjSlots = ObjSlots([NULL_SLOT; MAX_OBJECTS]);
#[no_mangle]
pub static mut item_obj_pool: ItemObjPool = ItemObjPool([[0; ITEM_OBJ_SIZE]; MAX_ITEM_OBJS + 1]);
#[no_mangle]
pub static mut objects_initialized: bool = false;

/// The Rust's sizes of what it owns, for the glue's first-frame check against the C++ declarations:
/// obj_slots, item_obj_pool (with the spare), sizeof(obj_slot), sizeof(item_obj), records in the pool.
/// 16-byte aligned: the C++ reads it as an extern array of 40 bytes (clang may use movdqa).
#[repr(C, align(16))]
pub struct ObjectsLayout(pub [i64; 5]);
#[no_mangle]
pub static rs_objects_layout: ObjectsLayout = ObjectsLayout([
    core::mem::size_of::<ObjSlots>() as i64,
    (ITEM_OBJ_SIZE * (MAX_ITEM_OBJS + 1)) as i64,
    core::mem::size_of::<ObjSlot>() as i64,
    ITEM_OBJ_SIZE as i64,
    (MAX_ITEM_OBJS + 1) as i64,
]);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_data_has_the_cpp_sizes() {
        assert_eq!(core::mem::size_of::<ObjSlots>(), 24000);
        assert_eq!(core::mem::align_of::<ObjSlots>(), 16);
        assert!(core::mem::size_of::<ItemObjPool>() >= 200200); // 200,208: padded to the alignment
        assert_eq!(rs_objects_layout.0, [24000, 200200, 24, 200, 1001]);
        assert_eq!(core::mem::align_of::<ObjectsLayout>(), 16);
        assert_eq!(0x7fffffff / MAX_OBJECTS as i32, 0x20c49b);
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::*;
    use core::ffi::c_void;
    use core::ptr::addr_of_mut;

    // ---- The counters (the order of objects_rust.h; the glue's names follow it) ---------------------------------
    pub const C_UPDATE_FOOTSTEPS: usize = 0;
    pub const C_OBJECTS_INIT: usize = 1;
    pub const C_LINK_NEW: usize = 2;
    pub const C_OBJ_CREATE: usize = 3;
    pub const C_HANDLE_BASE_NEXT: usize = 4;
    pub const C_FREE_ALL_THUNK: usize = 5;
    pub const C_FREE_ALL: usize = 6;
    pub const C_IS_LIVING: usize = 7;
    pub const C_IS_DEAD_TYPE: usize = 8;
    pub const C_ITEM_OBJ_SPAWN: usize = 9;
    pub const C_LEVEL_ITEM_SPAWN: usize = 10;
    pub const C_IS_GOLD: usize = 11;
    pub const C_ITEM_IS_IN_VIEW: usize = 12;
    pub const C_CONTAINER_IS_IN_VIEW: usize = 13;
    pub const C_ADD_ITEM: usize = 14;
    pub const C_REMOVE_ITEM: usize = 15;
    pub const C_CLEAR: usize = 16;
    pub const C_GET_ITEM: usize = 17;
    pub const C_OBJ_FROM_HANDLE: usize = 18;
    pub const C_LIVING_FROM_HANDLE: usize = 19;
    pub const C_HANDLE_TO_INDEX: usize = 20;
    pub const C_OBJECTS_RESET: usize = 21;
    pub const C_LEVEL_START: usize = 22;
    pub const C_DO_FRAME: usize = 23;
    pub const C_DELETE_MARKED: usize = 24;
    pub const C_MOVE_ALL: usize = 25;
    pub const C_UPDATE_FRAME: usize = 26;
    /// Event: item_obj_spawn found no free record (the original then uses the record after the pool).
    pub const E_SPAWN_POOL_FULL: usize = 27;
    /// Event: obj_create with an empty free list (the original's endless error loop follows).
    pub const E_NO_FREE_SLOT: usize = 28;
    pub const C_COUNT: usize = 29;

    rs_counters!(rs_objects_counters, ObjectsCounters, C_COUNT);

    // ---- The C++ layouts (64-bit; static_asserts in engine/rust/objects_rust.h) --------------------------------
    // obj
    const OB_NEXT: usize = 8;
    const OB_PREV: usize = 16;
    const OB_TYPE: usize = 24;
    const OB_POS: usize = 28;
    const OB_CENTRE: usize = 52;
    const OB_NAVPOINT: usize = 64;
    const OB_ORIENT: usize = 72;
    const OB_HANDLE: usize = 144;
    const OB_FLAGS: usize = 148;
    const OB_NET_HANDLE: usize = 156;
    // item_obj
    const IO_ITEM: usize = 168;
    const IO_COUNT: usize = 176;
    const IO_LEVEL_ITEM: usize = 180;
    const IO_IN_CONTAINER: usize = 184;
    const IO_GROUND_FACE: usize = 192;
    // container
    const CT_ITEMS: usize = 168;
    const CT_NUM_ITEMS: usize = 296;
    const CT_MESH_ITEM_TYPE: usize = 304;
    const MAX_CONTAINER_ITEMS: i32 = 16;
    // Character
    const CH_LIVE_NEXT: usize = 816;
    const CH_LIVE_PREV: usize = 824;
    // item_info, ItemType, vim
    const II_TYPE: usize = 8;
    const IT_NAME: usize = 0;
    const IT_MESH: usize = 24;
    const IT_SIZE: usize = 328;
    const VIM_CENTER: usize = 80;
    const VIM_RADIUS: usize = 92;
    // lobj, lobj_ray, lobj_hit
    const LOBJ_FLAGS: usize = 16;
    const RAY_START: usize = 0;
    const RAY_DIR: usize = 12;
    const RAY_UNK18: usize = 24;
    const RAY_FLAGS: usize = 28;
    const RAY_REQUIRE: usize = 32;
    const RAY_EXCLUDE: usize = 36;
    const RAY_MIN_RADIUS: usize = 48;
    const HIT_NUM: usize = 0;
    const HIT_T: usize = 4;
    const HIT_FACE: usize = 36;
    // Player
    const PL_NEXT: usize = 0;
    const PL_HANDLE: usize = 20;
    // character_speech_record, spell_cooldown
    const SPEECH_SIZE: usize = 264;
    const SPEECH_SPEAKER: usize = 256;
    const SPEECH_TIME_LEFT: usize = 260;
    const MAX_CHARACTER_SPEECH: usize = 16;
    const COOLDOWN_SIZE: usize = 12;
    const COOLDOWN_TIMER: usize = 8;
    const MAX_SPELL_COOLDOWNS: usize = 100;
    const GF_MULTIPLAYER: i32 = 2;
    const OBJ_TYPE_ITEM: i32 = 3;

    /// The C++'s lobj_ray (0x4c bytes) and lobj_hit (0x2c), as bytes on the Rust stack.
    #[repr(C, align(8))]
    struct Ray([u8; 76]);
    #[repr(C, align(8))]
    struct Hit([u8; 44]);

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

    extern "C" {
        static mut obj_active_list: u8;
        static mut living_list: u8;
        static mut living_list_inactive: u8;
        static mut player_list_other: u8;
        static mut game_flags: i32;
        static mut reported_frametime: f32;
        static mut character_speech: u8;
        static mut spell_cooldowns: u8;
        static mut item_types: u8;

        #[cfg_attr(feature = "retired_objects", link_name = "rs_char_motion_update_footsteps")] fn rs_cb_ob_update_footsteps(c: *mut u8);
        #[cfg_attr(feature = "retired_objects", link_name = "rs_char_motion_move_frame")] fn rs_cb_ob_move_frame(c: *mut u8);
        #[cfg_attr(feature = "retired_objects", link_name = "rs_object_life_process_anim")] fn rs_cb_ob_process_anim(c: *mut u8, frametime: f32);
        fn rs_cb_ob_deinit(o: *mut u8);
        #[cfg_attr(feature = "retired_objects", link_name = "rs_delete_obj")] fn rs_cb_ob_delete(o: *mut u8);
        fn rs_cb_ob_no_free_objects() -> !;
        fn rs_cb_ob_mp_local_flag1() -> bool;
        #[cfg_attr(feature = "retired_objects", link_name = "rs_items_init_pool")] fn rs_cb_ob_items_init_pool();
        #[cfg_attr(feature = "retired_objects", link_name = "rs_char_records_reset_tables")] fn rs_cb_ob_living_entity_reset_tables();
        #[cfg_attr(feature = "retired_objects", link_name = "rs_ai_cast_effect_tracks_reset")] fn rs_cb_ob_cast_effect_tracks_reset();
        #[cfg_attr(feature = "retired_objects", link_name = "rs_ai_do_frame")] fn rs_cb_ob_ai_do_frame();
        #[cfg_attr(feature = "retired_objects", link_name = "rs_mem_time_gt_elapsed")] fn rs_cb_ob_timer_elapsed(t: *mut u8) -> bool;
        fn rs_cb_ob_num_lobjs() -> i32;
        fn rs_cb_ob_lobj(i: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_objects", link_name = "rs_goals_doors_pick_layer")] fn rs_cb_ob_pick_layer(l: *mut u8, pos: *const f32, r: i32) -> i32;
        #[cfg_attr(feature = "retired_objects", link_name = "rs_game_misc_lobj_raycast")] fn rs_cb_ob_lobj_raycast(i: i32, ray: *mut c_void, hit: *mut c_void, clear: bool);
        #[cfg_attr(feature = "retired_objects", link_name = "rs_game_misc_lobj_raycast_all")] fn rs_cb_ob_lobj_raycast_all(ray: *mut c_void, hit: *mut c_void);
        #[cfg_attr(feature = "retired_objects", link_name = "rs_goals_doors_door_update")] fn rs_cb_ob_door_update(l: *mut u8);
        #[cfg_attr(feature = "retired_objects", link_name = "rs_vq_v3_unrotate")] fn rs_cb_ob_unrotate(v: *mut f32, m: *const u8);
        #[cfg_attr(feature = "retired_objects", link_name = "rs_gr3d_cull_sphere")] fn rs_cb_ob_gr_cull_sphere(pos: *const f32, radius: f32, ignore_far: bool) -> bool;
        #[cfg_attr(feature = "retired_objects", link_name = "rs_game_misc_container_obj_create")] fn rs_cb_ob_container_obj_create(pos: *const f32, lock: f32) -> *mut u8;
        fn _stricmp(a: *const core::ffi::c_char, b: *const core::ffi::c_char) -> i32;
    }

    #[inline(always)]
    unsafe fn head() -> *mut u8 {
        addr_of_mut!(obj_active_list)
    }
    #[inline(always)]
    unsafe fn slots() -> *mut ObjSlot {
        addr_of_mut!(obj_slots) as *mut ObjSlot
    }
    #[inline(always)]
    unsafe fn pool(i: usize) -> *mut u8 {
        (addr_of_mut!(item_obj_pool) as *mut u8).add(i * ITEM_OBJ_SIZE)
    }

    // vsdk.h's list macros over the obj links (+8 next, +16 prev).
    unsafe fn list_append(h: *mut u8, e: *mut u8) {
        wr::<*mut u8>(e, OB_PREV, rd(h, OB_PREV));
        wr::<*mut u8>(e, OB_NEXT, h);
        let hp: *mut u8 = rd(h, OB_PREV);
        wr::<*mut u8>(hp, OB_NEXT, e);
        wr::<*mut u8>(h, OB_PREV, e);
    }
    // The pointer-headed slot lists (plist_append / plist_remove).
    unsafe fn plist_append(head: *mut *mut ObjSlot, e: *mut ObjSlot) {
        if (*head).is_null() {
            (*e).next = e;
            (*e).prev = e;
            *head = e;
        } else {
            (*e).prev = (**head).prev;
            (*e).next = *head;
            (*(**head).prev).next = e;
            (**head).prev = e;
        }
    }
    unsafe fn plist_remove(head: *mut *mut ObjSlot, e: *mut ObjSlot) {
        if *head == e {
            if (*e).next == e {
                (*e).next = null_mut();
                (*e).prev = null_mut();
                *head = null_mut();
                return;
            }
            *head = (*e).next;
        }
        (*(*e).prev).next = (*e).next;
        (*(*e).next).prev = (*e).prev;
        (*e).next = null_mut();
        (*e).prev = null_mut();
    }

    // ---- The functions (address order) -------------------------------------------------------------------------

    /// 0x4698c0 living_entities_update_footsteps.
    #[no_mangle]
    pub unsafe extern "C" fn rs_living_entities_update_footsteps() {
        update_footsteps();
    }
    unsafe fn update_footsteps() {
        count(C_UPDATE_FOOTSTEPS);
        let ll = addr_of_mut!(living_list);
        let mut c: *mut u8 = rd(ll, CH_LIVE_NEXT);
        while c != ll {
            rs_cb_ob_update_footsteps(c);
            c = rd(c, CH_LIVE_NEXT);
        }
    }

    /// 0x469900 objects_init.
    #[no_mangle]
    pub unsafe extern "C" fn rs_objects_init() {
        objects_init();
    }
    unsafe fn objects_init() {
        count(C_OBJECTS_INIT);
        let h = head();
        wr(h, OB_NEXT, h);
        wr(h, OB_PREV, h);
        let ll = addr_of_mut!(living_list);
        wr(ll, CH_LIVE_NEXT, ll);
        wr(ll, CH_LIVE_PREV, ll);
        let li = addr_of_mut!(living_list_inactive);
        wr(li, CH_LIVE_NEXT, li);
        wr(li, CH_LIVE_PREV, li);
        num_objects = 0;
        obj_free_list = null_mut();
        obj_used_list = null_mut();
        for i in 0..MAX_OBJECTS {
            let s = slots().add(i);
            (*s).object = null_mut();
            plist_append(addr_of_mut!(obj_free_list), s);
        }
        obj_slots_unk_9438a8 = 0;
        objects_initialized = true;
    }

    unsafe fn link_new(this: *mut u8, ty: i32) {
        count(C_LINK_NEW);
        wr(this, OB_TYPE, ty);
        wr(this, OB_HANDLE, 0i32);
        wr(this, OB_FLAGS, 0u32);
        wr(this, OB_NAVPOINT, null_mut::<u8>());
        wr(this, OB_CENTRE, [0.0f32; 3]);
        list_append(head(), this);
        num_objects = num_objects.wrapping_add(1);
        obj_create(this);
    }
    /// 0x469b60 obj::link_new.
    #[no_mangle]
    pub unsafe extern "C" fn rs_obj_link_new(self_: *mut u8, ty: i32) {
        link_new(self_, ty);
    }

    unsafe fn obj_create(o: *mut u8) -> i32 {
        count(C_OBJ_CREATE);
        if o.is_null() {
            return -1;
        }
        if obj_free_list.is_null() {
            count(E_NO_FREE_SLOT);
            rs_cb_ob_no_free_objects();
        }
        let slot = obj_free_list;
        plist_remove(addr_of_mut!(obj_free_list), slot);
        (*slot).object = o;
        plist_append(addr_of_mut!(obj_used_list), slot);
        let idx = slot.offset_from(slots()) as i32;
        let h = idx.wrapping_add(handle_base_next());
        wr(o, OB_HANDLE, h);
        let net = if (game_flags & GF_MULTIPLAYER) != 0 && rs_cb_ob_mp_local_flag1() { h } else { -1 };
        wr(o, OB_NET_HANDLE, net);
        h
    }
    /// 0x469c40 obj_create.
    #[no_mangle]
    pub unsafe extern "C" fn rs_obj_create(o: *mut u8) -> i32 {
        obj_create(o)
    }

    unsafe fn handle_base_next() -> i32 {
        count(C_HANDLE_BASE_NEXT);
        let base = obj_handle_next;
        obj_handle_next = obj_handle_next.wrapping_add(1);
        if obj_handle_next > obj_handle_max {
            obj_handle_next = 1;
        }
        base.wrapping_mul(MAX_OBJECTS as i32)
    }
    /// 0x469dd0 obj_handle_base_next.
    #[no_mangle]
    pub unsafe extern "C" fn rs_obj_handle_base_next() -> i32 {
        handle_base_next()
    }

    /// 0x469fb0 objects_free_all_thunk.
    #[no_mangle]
    pub unsafe extern "C" fn rs_objects_free_all_thunk() {
        free_all_thunk();
    }
    unsafe fn free_all_thunk() {
        count(C_FREE_ALL_THUNK);
        free_all();
    }

    unsafe fn free_all() {
        count(C_FREE_ALL);
        // Literal: never ends unless every object was deinit-ed (unlinked) before (the C++'s comment).
        let h = head();
        loop {
            let o: *mut u8 = rd(h, OB_NEXT);
            if o == h {
                break;
            }
            rs_cb_ob_delete(o);
        }
        let pl = addr_of_mut!(player_list_other);
        let mut p: *mut u8 = rd(pl, PL_NEXT);
        while p != pl {
            let o = obj_from_handle(rd(p, PL_HANDLE));
            if !o.is_null() {
                rs_cb_ob_delete(o);
                wr(p, PL_HANDLE, -1i32);
            }
            p = rd(p, PL_NEXT);
        }
    }
    /// 0x469fc0 objects_free_all.
    #[no_mangle]
    pub unsafe extern "C" fn rs_objects_free_all() {
        free_all();
    }

    #[inline(always)]
    unsafe fn is_living(o: *const u8) -> bool {
        count(C_IS_LIVING);
        matches!(rd::<i32>(o, OB_TYPE), 4 | 5 | 7 | 9)
    }
    /// 0x46a0b0 obj::is_living.
    #[no_mangle]
    pub unsafe extern "C" fn rs_obj_is_living(self_: *mut u8) -> bool {
        is_living(self_)
    }
    /// 0x46a100 obj::is_dead_type.
    #[no_mangle]
    pub unsafe extern "C" fn rs_obj_is_dead_type(self_: *mut u8) -> bool {
        count(C_IS_DEAD_TYPE);
        matches!(rd::<i32>(self_, OB_TYPE), 6 | 8 | 10)
    }

    unsafe fn ray_setup(cast: &mut Ray, pos: [f32; 3]) {
        let r = cast.0.as_mut_ptr();
        // cast.start = io->pos; cast.start.y += 3.0f (a float store)
        wr(r, RAY_START, [pos[0], (w(pos[1]) + 3.0) as f32, pos[2]]);
        wr(r, RAY_DIR, [0.0f32, -10.0, 0.0]);
        wr(r, RAY_UNK18, 0.0f32);
        wr(r, RAY_FLAGS, 0i32);
        wr(r, RAY_REQUIRE, 0u32);
        wr(r, RAY_EXCLUDE, 0x400000u32);
    }

    unsafe fn item_obj_spawn(item: *mut u8, pos: *const f32, orient: *const u8, cnt: i32, level_item: i32, mut layer: i32) -> *mut u8 {
        count(C_ITEM_OBJ_SPAWN);
        let mut i = 0usize;
        while i < MAX_ITEM_OBJS {
            if rd::<i32>(pool(i), OB_TYPE) == 0 {
                break;
            }
            i += 1;
        }
        if i == MAX_ITEM_OBJS {
            count(E_SPAWN_POOL_FULL);
        }
        let io = pool(i);
        wr(io, OB_TYPE, OBJ_TYPE_ITEM);
        link_new(io, rd(io, OB_TYPE));
        wr(io, IO_LEVEL_ITEM, level_item);
        wr(io, IO_ITEM, item);
        wr(io, OB_POS, (pos as *const [f32; 3]).read_unaligned());
        wr(io, OB_ORIENT, (orient as *const [f32; 9]).read_unaligned());
        wr(io, OB_FLAGS, rd::<u32>(io, OB_FLAGS) | 1);
        // The ray's constructor zeroes min_radius; the Rust's other bytes start at zero (the C++'s are stack garbage
        // that lobj_raycast does not read with flags 0: notes, "Undefined behaviour").
        let mut cast = Ray([0; 76]);
        wr(cast.0.as_mut_ptr(), RAY_MIN_RADIUS, 0.0f32);
        let mut h = Hit([0; 44]);
        if layer >= 0 {
            let mut any = false;
            let mut top: f32 = -999999.0;
            let mut floor: i32 = -1;
            let mut k: i32 = 0;
            while k < rs_cb_ob_num_lobjs() {
                let l = rs_cb_ob_lobj(k);
                if rs_cb_ob_pick_layer(l, io.add(OB_POS) as *const f32, 1) != layer {
                    k += 1;
                    continue;
                }
                ray_setup(&mut cast, rd(io, OB_POS));
                rs_cb_ob_lobj_raycast(k, cast.0.as_mut_ptr() as *mut c_void, h.0.as_mut_ptr() as *mut c_void, true);
                let dy: f32 = rd(cast.0.as_ptr(), RAY_DIR + 4);
                let t: f32 = rd(h.0.as_ptr(), HIT_T);
                // `cast.dir.y * h.t > top`: the product in double, unrounded
                if rd::<i32>(h.0.as_ptr(), HIT_NUM) > 0 && w(dy) * w(t) > w(top) {
                    top = (w(dy) * w(t)) as f32;
                    floor = rd(h.0.as_ptr(), HIT_FACE);
                    any = true;
                }
                k += 1;
            }
            if any {
                let sy: f32 = rd(cast.0.as_ptr(), RAY_START + 4);
                wr(io, OB_POS + 4, (w(sy) + w(top)) as f32);
                wr(io, IO_GROUND_FACE, floor);
            }
            if k >= rs_cb_ob_num_lobjs() {
                layer = -1;
            }
        }
        if layer < 0 {
            ray_setup(&mut cast, rd(io, OB_POS));
            rs_cb_ob_lobj_raycast_all(cast.0.as_mut_ptr() as *mut c_void, h.0.as_mut_ptr() as *mut c_void);
            if rd::<i32>(h.0.as_ptr(), HIT_NUM) > 0 {
                let dy: f32 = rd(cast.0.as_ptr(), RAY_DIR + 4);
                let t: f32 = rd(h.0.as_ptr(), HIT_T);
                let sy: f32 = rd(cast.0.as_ptr(), RAY_START + 4);
                // `cast.dir.y * h.t + cast.start.y`: one rounding
                wr(io, OB_POS + 4, (w(dy) * w(t) + w(sy)) as f32);
                wr(io, IO_GROUND_FACE, rd::<i32>(h.0.as_ptr(), HIT_FACE));
            } else {
                wr(io, IO_GROUND_FACE, -1i32);
            }
        }
        wr(io, IO_COUNT, cnt);
        io
    }
    /// 0x46a1b0 item_obj_spawn.
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_obj_spawn(item: *mut u8, pos: *const f32, orient: *const u8, cnt: i32, level_item: i32, layer: i32) -> *mut u8 {
        item_obj_spawn(item, pos, orient, cnt, level_item, layer)
    }

    /// 0x46a640 level_item_spawn.
    #[no_mangle]
    pub unsafe extern "C" fn rs_level_item_spawn(item: *mut u8, pos: *const f32, orient: *const u8, cnt: i32, level_item: i32, layer: i32) -> *mut u8 {
        count(C_LEVEL_ITEM_SPAWN);
        let c = rs_cb_ob_container_obj_create(pos, 0.0);
        let io = item_obj_spawn(item, pos, orient, cnt, level_item, layer);
        add_item(c, io);
        let first = get_item(c, 0);
        if !first.is_null() {
            let p: [f32; 3] = rd(first, OB_POS);
            wr(c, OB_POS, p);
            wr(c, OB_POS + 4, (w(p[1]) + w(0.2f32)) as f32);
        }
        c
    }

    unsafe fn is_gold(io: *mut u8) -> i32 {
        count(C_IS_GOLD);
        let item: *mut u8 = rd(io, IO_ITEM);
        if !item.is_null() {
            let ty: *mut u8 = rd(item, II_TYPE);
            if !ty.is_null() && _stricmp(rd(ty, IT_NAME), b"gold\0".as_ptr() as *const core::ffi::c_char) == 0 {
                return 1;
            }
        }
        0
    }
    /// 0x46a790 item_obj::is_gold.
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_obj_is_gold(self_: *mut u8) -> i32 {
        is_gold(self_)
    }

    // centre = mesh->center; radius = mesh->radius; centre.unrotate(orient); centre += pos; gr_cull_sphere(...)
    unsafe fn sphere_in_view(o: *mut u8, mesh: *mut u8) -> bool {
        let mut centre: [f32; 3] = rd(mesh, VIM_CENTER);
        let radius: f32 = rd(mesh, VIM_RADIUS);
        rs_cb_ob_unrotate(centre.as_mut_ptr(), o.add(OB_ORIENT));
        let p: [f32; 3] = rd(o, OB_POS);
        for j in 0..3 {
            centre[j] = (w(centre[j]) + w(p[j])) as f32;
        }
        rs_cb_ob_gr_cull_sphere(centre.as_ptr(), radius, false)
    }
    /// 0x46a7e0 item_obj::is_in_view.
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_obj_is_in_view(self_: *mut u8) -> bool {
        count(C_ITEM_IS_IN_VIEW);
        let item: *mut u8 = rd(self_, IO_ITEM);
        let ty: *mut u8 = rd(item, II_TYPE);
        sphere_in_view(self_, rd(ty, IT_MESH))
    }
    /// 0x46a960 container::is_in_view.
    #[no_mangle]
    pub unsafe extern "C" fn rs_container_is_in_view(self_: *mut u8) -> bool {
        count(C_CONTAINER_IS_IN_VIEW);
        let t: i32 = rd(self_, CT_MESH_ITEM_TYPE);
        if t < 0 {
            return true;
        }
        let ty = addr_of_mut!(item_types).add(t as usize * IT_SIZE);
        sphere_in_view(self_, rd(ty, IT_MESH))
    }

    #[inline(always)]
    unsafe fn item_at(c: *mut u8, i: i32) -> *mut *mut u8 {
        // items[i] for any i, as the C++ indexes (no check of its own beyond the callers')
        (c.add(CT_ITEMS) as *mut *mut u8).offset(i as isize)
    }
    unsafe fn add_item(c: *mut u8, it: *mut u8) {
        count(C_ADD_ITEM);
        let n: i32 = rd(c, CT_NUM_ITEMS);
        if n >= MAX_CONTAINER_ITEMS {
            return;
        }
        if is_gold(it) != 0 {
            if n > 0 {
                let first = *item_at(c, 0);
                if is_gold(first) != 0 {
                    wr(first, IO_COUNT, rd::<i32>(first, IO_COUNT).wrapping_add(rd(it, IO_COUNT)));
                    rs_cb_ob_deinit(it);
                } else {
                    let mut i = n;
                    while i > 0 {
                        *item_at(c, i) = *item_at(c, i - 1);
                        i -= 1;
                    }
                }
            }
            wr(it, IO_IN_CONTAINER, c);
            *item_at(c, 0) = it;
            wr(c, CT_NUM_ITEMS, rd::<i32>(c, CT_NUM_ITEMS).wrapping_add(1));
        } else {
            wr(it, IO_IN_CONTAINER, c);
            *item_at(c, rd(c, CT_NUM_ITEMS)) = it;
            wr(c, CT_NUM_ITEMS, rd::<i32>(c, CT_NUM_ITEMS).wrapping_add(1));
        }
    }
    /// 0x46aa30 container::add_item.
    #[no_mangle]
    pub unsafe extern "C" fn rs_container_add_item(self_: *mut u8, it: *mut u8) {
        add_item(self_, it);
    }

    /// 0x46ab60 container::remove_item.
    #[no_mangle]
    pub unsafe extern "C" fn rs_container_remove_item(self_: *mut u8, it: *mut u8) {
        count(C_REMOVE_ITEM);
        let c = self_;
        let mut index: i32 = 0;
        while index < rd::<i32>(c, CT_NUM_ITEMS) {
            if *item_at(c, index) == it {
                wr(*item_at(c, index), IO_IN_CONTAINER, null_mut::<u8>());
                break;
            }
            index += 1;
        }
        let mut i = index;
        while i < rd::<i32>(c, CT_NUM_ITEMS).wrapping_sub(1) {
            *item_at(c, i) = *item_at(c, i + 1);
            i += 1;
        }
        wr(c, CT_NUM_ITEMS, rd::<i32>(c, CT_NUM_ITEMS).wrapping_sub(1));
    }

    /// 0x46ac20 container::clear.
    #[no_mangle]
    pub unsafe extern "C" fn rs_container_clear(self_: *mut u8) {
        count(C_CLEAR);
        let c = self_;
        let n: i32 = rd(c, CT_NUM_ITEMS);
        if n <= 0 || n > MAX_CONTAINER_ITEMS {
            wr(c, CT_NUM_ITEMS, 0i32);
            for i in 0..MAX_CONTAINER_ITEMS {
                *item_at(c, i) = null_mut();
            }
        } else {
            let mut i = 0;
            while i < rd::<i32>(c, CT_NUM_ITEMS) {
                wr(*item_at(c, i), IO_IN_CONTAINER, null_mut::<u8>());
                i += 1;
            }
            wr(c, CT_NUM_ITEMS, 0i32);
        }
    }

    unsafe fn get_item(c: *mut u8, i: i32) -> *mut u8 {
        count(C_GET_ITEM);
        if i < 0 || i >= rd::<i32>(c, CT_NUM_ITEMS) {
            return null_mut();
        }
        *item_at(c, i)
    }
    /// 0x46acd0 container::get_item.
    #[no_mangle]
    pub unsafe extern "C" fn rs_container_get_item(self_: *mut u8, i: i32) -> *mut u8 {
        get_item(self_, i)
    }

    unsafe fn obj_from_handle(handle: i32) -> *mut u8 {
        count(C_OBJ_FROM_HANDLE);
        if handle == -1 {
            return null_mut();
        }
        let i = handle.wrapping_rem(MAX_OBJECTS as i32);
        if i < 0 || i >= MAX_OBJECTS as i32 {
            return null_mut();
        }
        let o = (*slots().add(i as usize)).object;
        if !o.is_null() && rd::<i32>(o, OB_HANDLE) == handle {
            return o;
        }
        null_mut()
    }
    /// 0x46b130 obj_from_handle.
    #[no_mangle]
    pub unsafe extern "C" fn rs_obj_from_handle(handle: i32) -> *mut u8 {
        obj_from_handle(handle)
    }
    /// 0x46b1a0 living_from_handle.
    #[no_mangle]
    pub unsafe extern "C" fn rs_living_from_handle(handle: i32) -> *mut u8 {
        count(C_LIVING_FROM_HANDLE);
        let o = obj_from_handle(handle);
        if o.is_null() {
            return null_mut();
        }
        if is_living(o) {
            return o;
        }
        null_mut()
    }
    /// 0x46b1e0 handle_to_index.
    #[no_mangle]
    pub unsafe extern "C" fn rs_handle_to_index(handle: i32) -> i32 {
        count(C_HANDLE_TO_INDEX);
        handle.wrapping_rem(MAX_OBJECTS as i32)
    }

    /// 0x46b200 objects_reset.
    #[no_mangle]
    pub unsafe extern "C" fn rs_objects_reset() {
        count(C_OBJECTS_RESET);
        free_all_thunk();
        rs_cb_ob_items_init_pool();
    }
    /// 0x46b210 living_entity_level_start.
    #[no_mangle]
    pub unsafe extern "C" fn rs_living_entity_level_start() {
        count(C_LEVEL_START);
        rs_cb_ob_living_entity_reset_tables();
        rs_cb_ob_cast_effect_tracks_reset();
    }

    /// 0x46b220 objects_do_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_objects_do_frame() {
        count(C_DO_FRAME);
        delete_marked();
        rs_cb_ob_ai_do_frame();
        update_footsteps();
        move_all();
        update_frame();
        let sp = addr_of_mut!(character_speech);
        for i in 0..MAX_CHARACTER_SPEECH {
            let r = sp.add(i * SPEECH_SIZE);
            if rd::<i32>(r, SPEECH_SPEAKER) != -1 {
                let t = (w(rd(r, SPEECH_TIME_LEFT)) - w(reported_frametime)) as f32;
                wr(r, SPEECH_TIME_LEFT, t);
                if t < 0.0 {
                    wr(r, SPEECH_TIME_LEFT, 0.0f32);
                    wr(r, SPEECH_SPEAKER, -1i32);
                }
            }
        }
        let cd = addr_of_mut!(spell_cooldowns);
        for i in 0..MAX_SPELL_COOLDOWNS {
            let r = cd.add(i * COOLDOWN_SIZE);
            if rd::<i32>(r, 0) != -1 && rs_cb_ob_timer_elapsed(r.add(COOLDOWN_TIMER)) {
                wr(r, 0, -1i32);
            }
        }
    }

    unsafe fn delete_marked() {
        count(C_DELETE_MARKED);
        if !objects_initialized {
            objects_init();
        }
        let h = head();
        let mut o: *mut u8 = rd(h, OB_NEXT);
        while o != h {
            let next: *mut u8 = rd(o, OB_NEXT);
            if rd::<u32>(o, OB_FLAGS) & 4 != 0 {
                rs_cb_ob_deinit(o);
            }
            o = next;
        }
    }
    /// 0x46b330 objects_delete_marked.
    #[no_mangle]
    pub unsafe extern "C" fn rs_objects_delete_marked() {
        delete_marked();
    }

    unsafe fn move_all() {
        count(C_MOVE_ALL);
        let li = addr_of_mut!(living_list_inactive);
        let mut c: *mut u8 = rd(li, CH_LIVE_NEXT);
        loop {
            let next: *mut u8 = rd(c, CH_LIVE_NEXT);
            if c == li {
                break;
            }
            rs_cb_ob_move_frame(c);
            c = next;
        }
    }
    /// 0x46b390 living_entities_move_all.
    #[no_mangle]
    pub unsafe extern "C" fn rs_living_entities_move_all() {
        move_all();
    }

    unsafe fn update_frame() {
        count(C_UPDATE_FRAME);
        let h = head();
        let mut o: *mut u8 = rd(h, OB_NEXT);
        while o != h {
            if rd::<i32>(o, OB_TYPE) == 1 {
                rs_cb_ob_process_anim(o, reported_frametime);
            }
            o = rd(o, OB_NEXT);
        }
        let mut i = 0;
        while i < rs_cb_ob_num_lobjs() {
            let l = rs_cb_ob_lobj(i);
            if rd::<u32>(l, LOBJ_FLAGS) & 0x100 != 0 {
                rs_cb_ob_door_update(l);
            }
            i += 1;
        }
    }
    /// 0x46b3d0 objects_update_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_objects_update_frame() {
        update_frame();
    }
    /// obj::~obj 0x469b40: empty. Called only from the glue under link-build --retire objects (round 15, 2026-12-23).
    #[no_mangle]
    pub unsafe extern "C" fn rs_obj_dtor(_o: *mut u8) {}
}
