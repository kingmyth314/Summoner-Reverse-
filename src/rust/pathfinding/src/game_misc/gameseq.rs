//! game/unnamed_gameseq_0x401000.cpp (the game state sequencer and GameTick, the main loop's one frame),
//! game/unnamed_handleslots_0x4a3640.cpp (the eight handle slots; the slot constructor stays C++) and
//! game/unnamed_containers_0x489730.cpp (the container pool).

use super::ffi::*;
use super::*;
use core::ptr::{addr_of_mut, null_mut};

// ---- gameseq ------------------------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_gameseq_init() {
    count(C_GAMESEQ_INIT);
    gameseq_state_cur = 0;
    gameseq_state_prev = 0;
    gameseq_state_next = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_gameseq_set_state(state: i32) {
    count(C_GAMESEQ_SET_STATE);
    gameseq_state_pending = 1;
    gameseq_state_next = state;
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_gameseq_get_state() -> i32 {
    count(C_GAMESEQ_GET_STATE);
    gameseq_state_cur
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_gameseq_get_prev_state() -> i32 {
    count(C_GAMESEQ_GET_PREV);
    gameseq_state_prev
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_gameseq_get_next_state() -> i32 {
    count(C_GAMESEQ_GET_NEXT);
    gameseq_state_next
}

#[inline(always)]
unsafe fn state_handlers() -> *mut GameStateHandlers {
    (addr_of_mut!(gameseq_state_table) as *mut GameStateHandlers).add(gameseq_state_cur as usize)
}

/// One frame: the pending state switches (leave, swap, enter: an enter may queue another switch), the frame time,
/// the mouse, the multiplayer frame, the effect stream, the state's frame handler, the editor dialogs and FrameEnd;
/// with FIXED_BUILD's hooks (the repeatable runs' frame boundary, the widescreen mouse, the controller, the per-frame
/// work after the state) at the C++'s places (the shims choose the FIXED_BUILD forms).
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_game_tick() -> i32 {
    count(C_GAME_TICK);
    if crate::photo::tick() {
        return gameseq_state_cur; // [Game] PhotoKey: time stands still
    }
    game_misc_cb_repro_tick();
    if gameseq_state_pending != 0 {
        crate::features::play_space::leave();
    }
    while gameseq_state_pending != 0 {
        if let Some(leave) = (*state_handlers()).leave {
            leave();
        }
        rs_game_misc_game_state_swap();
        game_misc_cb_clear_frame_flag_77c();
        game_misc_cb_clear_frame_flag_504();
        if let Some(enter) = (*state_handlers()).enter {
            enter();
        }
    }
    if game_frozen != 0 {
        reported_frametime = 0.0;
    } else {
        game_misc_cb_frame_done();
    }
    crate::features::play_space::update();
    game_misc_cb_mouse_update();
    game_misc_cb_mouse_get_pos();
    game_misc_cb_frame_begin();
    if game_flags & GF_MULTIPLAYER != 0 {
        count(C_EV_TICK_MULTI);
        for i in 0..MP_NUM_PACKET_TYPES {
            game_misc_cb_packet_sent_set(i, 0);
        }
        game_misc_cb_multi_do_frame();
    }
    if effect_stream_state == 1 {
        game_misc_cb_effect_stream_update();
    }
    if let Some(frame) = (*state_handlers()).frame {
        frame();
    }
    if game_flags & GF_MULTIPLAYER != 0 {
        for i in 0..MP_NUM_PACKET_TYPES {
            let sent = game_misc_cb_packet_sent(i);
            if sent > 0 {
                game_misc_cb_packet_print(i, sent);
            }
        }
    }
    game_misc_cb_editor_dialogs_free_closed();
    game_misc_cb_exp_frame_end();
    game_misc_cb_frame_end();
    gameseq_state_cur
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_game_state_swap() {
    count(C_GAME_STATE_SWAP);
    gameseq_state_prev = gameseq_state_cur;
    gameseq_state_cur = gameseq_state_next;
    gameseq_state_pending = 0;
}

// ---- handle slots -------------------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn slot(i: usize) -> *mut handle_slot {
    (addr_of_mut!(handle_slots) as *mut handle_slot).add(i)
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_handle_slot_release(handle: i32) {
    count(C_HANDLE_SLOT_RELEASE);
    if handle < 0 {
        return;
    }
    for i in 0..NUM_HANDLE_SLOTS {
        let s = slot(i);
        if (*s).handle == handle {
            (*s).active = 0;
            game_misc_cb_timer_invalidate(addr_of_mut!((*s).timer));
            (*s).handle = -1;
            return;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_handle_slots_reset_thunk() {
    count(C_HANDLE_SLOTS_RESET_THUNK);
    rs_game_misc_handle_slots_reset();
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_handle_slots_reset() {
    count(C_HANDLE_SLOTS_RESET);
    game_misc_cb_effect_stream_flush();
    for i in 0..NUM_HANDLE_SLOTS {
        let s = slot(i);
        (*s).handle = -1;
        (*s).active = 0;
        game_misc_cb_timer_invalidate(addr_of_mut!((*s).timer));
    }
    (*addr_of_mut!(handle_slot_name_c))[0] = 0; // strcpy(name, "")
    handle_slot_cd74 = 0;
    handle_slot_cd78 = 0;
    handle_slot_cd28 = 0;
    handle_slot_cd2c = 0;
    core::ptr::write_bytes(addr_of_mut!(handle_slot_table) as *mut u8, 0, 0x100);
    (*addr_of_mut!(handle_slot_name_a))[0] = 0;
    handle_slot_current = -1;
    (*addr_of_mut!(handle_slot_name_b))[0] = 0;
}

// ---- containers ---------------------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn container(i: usize) -> *mut u8 {
    (addr_of_mut!(containers) as *mut u8).add(i * CONTAINER_SIZE)
}
#[inline(always)]
unsafe fn fld<T>(c: *mut u8, off: usize) -> *mut T {
    c.add(off) as *mut T
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_containers_reset() {
    count(C_CONTAINERS_RESET);
    for i in 0..MAX_CONTAINERS {
        let c = container(i);
        *fld::<i32>(c, CONTAINER_NUM_ITEMS) = 0;
        *fld::<i32>(c, CONTAINER_TYPE) = OBJ_TYPE_NONE;
        *fld::<f32>(c, CONTAINER_LOCK) = 0.0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_containers_free_all() {
    count(C_CONTAINERS_FREE_ALL);
    for i in 0..MAX_CONTAINERS {
        let c = container(i);
        if *fld::<i32>(c, CONTAINER_TYPE) != 0 {
            game_misc_cb_container_deinit(c);
        }
    }
}

/// A loot container at pos: a "leather bag" or a "backpack" (coin flip), a random yaw, the given lock value. NULL when
/// the pool is full or the mesh's item type is missing (the type is stored before obj_link_new stores it again).
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_container_obj_create(pos: *const vector3, lock: f32) -> *mut u8 {
    count(C_CONTAINER_CREATE);
    let mut c: *mut u8 = null_mut();
    for i in 0..MAX_CONTAINERS {
        if *fld::<i32>(container(i), CONTAINER_TYPE) == OBJ_TYPE_NONE {
            c = container(i);
            break;
        }
    }
    if c.is_null() {
        count(C_EV_CONTAINER_NULL);
        return c;
    }
    *fld::<i32>(c, CONTAINER_NUM_ITEMS) = 0;
    let mesh = if game_misc_cb_frand_range(-1.0, 1.0) < 0.0 {
        game_misc_cb_item_type_find(c!("leather bag"))
    } else {
        game_misc_cb_item_type_find(c!("backpack"))
    };
    *fld::<i32>(c, CONTAINER_MESH_ITEM_TYPE) = mesh;
    if *fld::<i32>(c, CONTAINER_MESH_ITEM_TYPE) == -1 {
        count(C_EV_CONTAINER_NULL);
        return null_mut();
    }
    *fld::<i32>(c, CONTAINER_TYPE) = OBJ_TYPE_CONTAINER;
    game_misc_cb_obj_link_new(c, OBJ_TYPE_CONTAINER);
    *fld::<vector3>(c, CONTAINER_POS) = *pos;
    let axis = vector3::new(0.0, 1.0, 0.0);
    let yaw = game_misc_cb_frand_range(0.0, 359.0) * 0.017453f32; // one float operation, rounded at the parameter
    game_misc_cb_set_from_axis_angle(fld::<matrix>(c, CONTAINER_ORIENT), &axis, yaw);
    *fld::<u32>(c, CONTAINER_OBJ_FLAGS) |= 1;
    *fld::<f32>(c, CONTAINER_BOUND_RADIUS) = 1.0;
    *fld::<f32>(c, CONTAINER_LOCK) = lock;
    *fld::<i32>(c, CONTAINER_USER) = -1;
    c
}

/// Bit 2 of the object flags: objects_delete_marked removes the object.
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_obj_mark_for_delete(o: *mut u8) {
    count(C_OBJ_MARK_DELETE);
    *fld::<u32>(o, OBJ_OBJ_FLAGS) |= 4;
}
