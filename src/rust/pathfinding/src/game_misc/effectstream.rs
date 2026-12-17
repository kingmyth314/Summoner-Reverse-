//! game/unnamed_effectstream_0x440400.cpp: the effect streamer. A queue of up to 100 files (.rfx effect bases, .mvf
//! skeletons, .vim meshes; .peg queues nothing to read) read one at a time with asynchronous File reads, polled once
//! per frame by GameTick. The File object (effect_stream_file) and every file, effect-memory and mempool call stay
//! C++'s (the shims); only .rfx names are ever queued in v1.40, so the .mvf / .vim branches are counted as an event.

use super::ffi::*;
use super::strs::*;
use super::*;
use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut};

const EFFECT_FILE_PEG: i32 = 0;
const EFFECT_FILE_RFX: i32 = 1;
const EFFECT_FILE_MVF: i32 = 2;
const EFFECT_FILE_VIM: i32 = 3;
const EFFECT_HEADER_SIZE: i32 = 0x14;

#[inline(always)]
unsafe fn entry(i: i32) -> *mut effect_stream_entry {
    (addr_of_mut!(effect_stream_queue) as *mut effect_stream_entry).add(i as usize)
}
#[inline(always)]
unsafe fn cur_name() -> *const u8 {
    (*entry(effect_stream_cur)).name.as_ptr()
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_effects_read_all_bases() {
    count(C_ES_READ_ALL_BASES);
    let (mut num_nodes, mut table_size, mut size, mut version) = (0i32, 0i32, 0i32, 0i32);
    let mut i = 0;
    while i < game_misc_cb_effects_get_num_bases() {
        game_misc_cb_effect_base_read(i as u32, &mut num_nodes, &mut table_size, &mut size, &mut version);
        i += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_effect_stream_init() {
    count(C_ES_INIT);
    effect_stream_queue_count = 0;
    rs_game_misc_effects_read_all_bases();
    effect_stream_state = EFFECT_STREAM_IDLE;
}

/// Only while idle or reading; the target is stored before the name, the pool after it.
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_effect_stream_queue_add(name: *const u8, pool: *mut Mempool, target: *mut c_void) -> i32 {
    count(C_ES_QUEUE_ADD);
    if effect_stream_state != EFFECT_STREAM_IDLE && effect_stream_state != EFFECT_STREAM_READING {
        return 0;
    }
    if effect_stream_queue_count >= EFFECT_STREAM_QUEUE_SIZE {
        return 0;
    }
    if name.is_null() {
        return 0;
    }
    let e = entry(effect_stream_queue_count);
    (*e).target = target;
    strncpy((*e).name.as_mut_ptr(), name, EFFECT_STREAM_NAME_LEN);
    (*e).pool = pool;
    effect_stream_queue_count += 1;
    1
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_effect_stream_queue_contains(name: *const u8) -> i32 {
    count(C_ES_QUEUE_CONTAINS);
    let mut i = 0;
    while i < effect_stream_queue_count {
        if stricmp((*entry(i)).name.as_ptr(), name) == 0 {
            return 1;
        }
        i += 1;
    }
    0
}

/// effect_stream_next never returns a negative value, so its test is dead (kept, as the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_effect_stream_start() -> i32 {
    count(C_ES_START);
    if effect_stream_state != EFFECT_STREAM_IDLE {
        return 0;
    }
    effect_stream_cur = -1;
    if effect_stream_queue_count <= 0 {
        effect_stream_state = EFFECT_STREAM_DONE;
    } else {
        if rs_game_misc_effect_stream_next() < 0 {
            return 0;
        }
        if effect_stream_cur >= effect_stream_queue_count {
            effect_stream_state = EFFECT_STREAM_DONE;
        } else {
            if rs_game_misc_effect_stream_open_current() == 0 {
                return 0;
            }
            effect_stream_state = EFFECT_STREAM_READING;
        }
    }
    1
}

/// Skips the .rfx bases that are already resident; 1 (not the cursor) when the queue is done.
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_effect_stream_next() -> i32 {
    count(C_ES_NEXT);
    effect_stream_cur += 1;
    while effect_stream_cur < effect_stream_queue_count {
        if rs_game_misc_file_type_from_ext(cur_name()) != EFFECT_FILE_RFX || !game_misc_cb_effects_base_is_resident(cur_name()) {
            return effect_stream_cur;
        }
        effect_stream_cur += 1;
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_file_type_from_ext(name: *const u8) -> i32 {
    count(C_ES_FILE_TYPE);
    if name.is_null() {
        return -1;
    }
    let ext = game_misc_cb_file_get_ext(name);
    if stricmp(ext, c!(".peg")) == 0 {
        return EFFECT_FILE_PEG;
    }
    if stricmp(ext, c!(".rfx")) == 0 {
        return EFFECT_FILE_RFX;
    }
    if stricmp(ext, c!(".mvf")) == 0 {
        return EFFECT_FILE_MVF;
    }
    if stricmp(ext, c!(".vim")) != 0 {
        -1
    } else {
        EFFECT_FILE_VIM
    }
}

/// An .rfx base is read straight into its own buffer behind the 0x14-byte header; an .mvf / .vim file (at most
/// 0x40000 bytes) into effect_stream_buffer. A .peg starts a read of nothing (on the file as it is: the C++ too).
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_effect_stream_open_current() -> i32 {
    count(C_ES_OPEN_CURRENT);
    let mut buf: *mut u8 = null_mut();
    let mut size: i32 = 0;
    let e = entry(effect_stream_cur);
    // `fail` closes the file when it is open; `none` returns at once.
    let fail = || -> i32 {
        if game_misc_cb_file_is_open() {
            game_misc_cb_file_close();
        }
        0
    };
    match rs_game_misc_file_type_from_ext((*e).name.as_ptr()) {
        -1 => return 0,
        EFFECT_FILE_RFX => {
            if game_misc_cb_file_open((*e).name.as_ptr(), 1, PATH_ANY) != 0 {
                return 0;
            }
            rs_game_misc_effect_stream_push_mempool((*e).pool);
            effect_stream_base = game_misc_cb_effects_find_base((*e).name.as_ptr());
            if effect_stream_base < 0 {
                rs_game_misc_effect_stream_pop_mempool();
                return fail();
            }
            size = game_misc_cb_file_size().wrapping_sub(EFFECT_HEADER_SIZE);
            buf = game_misc_cb_effect_base_alloc_stream_buffer(effect_stream_base);
            if buf.is_null() {
                rs_game_misc_effect_stream_pop_mempool();
                return fail();
            }
            rs_game_misc_effect_stream_pop_mempool();
            game_misc_cb_file_seek(EFFECT_HEADER_SIZE, 0);
        }
        EFFECT_FILE_MVF | EFFECT_FILE_VIM => {
            if game_misc_cb_file_open((*e).name.as_ptr(), 1, PATH_ANY) != 0 {
                return 0;
            }
            size = game_misc_cb_file_size();
            if size > EFFECT_STREAM_BUFFER_SIZE {
                return fail();
            }
            buf = addr_of_mut!(effect_stream_buffer) as *mut u8;
        }
        _ => {}
    }
    game_misc_cb_file_read(buf, size, 0, 1);
    1
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_effect_stream_push_mempool(pool: *mut Mempool) {
    count(C_ES_PUSH_MEMPOOL);
    effect_stream_saved_mempool = game_misc_cb_get_current_mempool();
    game_misc_cb_set_current_mempool(pool);
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_effect_stream_pop_mempool() {
    count(C_ES_POP_MEMPOOL);
    game_misc_cb_set_current_mempool(effect_stream_saved_mempool);
    effect_stream_saved_mempool = null_mut();
}

/// The state (1 = still reading).
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_effect_stream_update() -> i32 {
    count(C_ES_UPDATE);
    if effect_stream_state != EFFECT_STREAM_READING {
        return effect_stream_state;
    }
    match game_misc_cb_file_async_status() {
        1 => {
            if rs_game_misc_effect_stream_finish_entry() == 0 {
                effect_stream_state = EFFECT_STREAM_ERROR;
            } else if effect_stream_cur >= effect_stream_queue_count {
                effect_stream_state = EFFECT_STREAM_DONE;
            } else {
                effect_stream_state =
                    if rs_game_misc_effect_stream_open_current() != 0 { EFFECT_STREAM_READING } else { EFFECT_STREAM_ERROR };
            }
        }
        0 => effect_stream_state = EFFECT_STREAM_READING,
        -1 => {
            game_misc_cb_file_close();
            effect_stream_state = EFFECT_STREAM_ERROR;
        }
        _ => {}
    }
    effect_stream_state
}

/// The read data goes to its owner: the .rfx base is relocated, an .mvf parsed into the target skeleton, a .vim
/// loaded into *target, each with the entry's mempool current.
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_effect_stream_finish_entry() -> i32 {
    count(C_ES_FINISH_ENTRY);
    let e = entry(effect_stream_cur);
    match rs_game_misc_file_type_from_ext((*e).name.as_ptr()) {
        EFFECT_FILE_RFX => {
            game_misc_cb_file_close();
            if effect_stream_base < 0 {
                return 0;
            }
            rs_game_misc_effect_stream_push_mempool((*e).pool);
            game_misc_cb_effect_base_finish_stream(effect_stream_base);
            rs_game_misc_effect_stream_pop_mempool();
            effect_stream_base = -1;
        }
        EFFECT_FILE_MVF => {
            count(C_EV_MVF_VIM);
            let size = game_misc_cb_file_size();
            game_misc_cb_file_close();
            if (*e).target.is_null() {
                return 0;
            }
            rs_game_misc_effect_stream_push_mempool((*e).pool);
            game_misc_cb_skeleton_read((*e).target, size);
            rs_game_misc_effect_stream_pop_mempool();
        }
        EFFECT_FILE_VIM => {
            count(C_EV_MVF_VIM);
            let size = game_misc_cb_file_size();
            game_misc_cb_file_close();
            if (*e).target.is_null() {
                return 0;
            }
            rs_game_misc_effect_stream_push_mempool((*e).pool);
            let slot = (*e).target as *mut *mut c_void;
            *slot = game_misc_cb_vim_load(size);
            if (*slot).is_null() {
                rs_game_misc_effect_stream_pop_mempool();
                return 0;
            }
            rs_game_misc_effect_stream_pop_mempool();
        }
        -1 => return 0,
        _ => {}
    }
    if rs_game_misc_effect_stream_next() < 0 {
        effect_stream_state = EFFECT_STREAM_ERROR;
        return 0;
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_effect_stream_reset() {
    count(C_ES_RESET);
    effect_stream_queue_count = 0;
    effect_stream_state = EFFECT_STREAM_IDLE;
}

/// Reads the rest of the queue synchronously (handle_slots_reset).
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_effect_stream_flush() {
    count(C_ES_FLUSH);
    while rs_game_misc_effect_stream_update() == EFFECT_STREAM_READING {}
    rs_game_misc_effect_stream_reset();
}
