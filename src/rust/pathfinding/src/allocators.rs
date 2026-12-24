//! Round 12 of the parallel Rust port (2026-12-20, step 0 device 4, helper_a): the module `allocators`, the game's
//! allocators: the global operators new / delete (vsdk/memory.cpp: the current Mempool first, else the C runtime's
//! malloc), Mempool, the common block, and NoRlsAllocPool (vsdk/norlsallocpool.cpp). Notes: src/rust/notes/allocators.md.
//! Glue: modern/rust_allocators.cpp; header engine/rust/allocators_rust.h (layout asserts).
//!
//! The data stays C++'s (`Pool`, `Common_block_index`, `Common_block_allocations`: plain globals, not mangled). Every
//! block handed out goes to `modern_alloc_note` when `modern_alloc_hooks` is set ([Debug] FillAlloc / AllocTrace,
//! modern/repro_alloc.h), exactly where the C++ calls it, so both builds fill and log the same blocks.

// The whole module is the game side (the glue's shims and the C++ data): not built by cargo test, which links none of them.
#![cfg(not(test))]

use core::ffi::{c_char, c_int, c_uint, c_void};
use core::ptr::{addr_of_mut, null_mut};

pub const C_NEW_DBG: usize = 0;
pub const C_NEW_ARRAY_DBG: usize = 1;
pub const C_NEW: usize = 2;
pub const C_DELETE: usize = 3;
pub const C_DELETE_ARRAY: usize = 4;
pub const C_ATEXIT_NOP: usize = 5;
pub const C_MEMPOOL_COPY: usize = 6;
pub const C_ALLOCATE_IN_MEMPOOL: usize = 7;
pub const C_SET_CURRENT_MEMPOOL: usize = 8;
pub const C_GET_CURRENT_MEMPOOL: usize = 9;
pub const C_IS_MEMPOOL_ACTIVE: usize = 10;
pub const C_ALLOCATE_IN_COMMONBLOCK: usize = 11;
pub const C_DEALLOCATE_FROM_COMMONBLOCK: usize = 12;
pub const C_NRP_CTOR: usize = 13;
pub const C_NRP_DTOR: usize = 14;
pub const C_NRP_RELEASE: usize = 15;
pub const C_NRP_ADDBLOCK: usize = 16;
pub const C_NRP_INITBLOCKS: usize = 17;
pub const C_NRP_INIT: usize = 18;
pub const C_NRP_RESET: usize = 19;
pub const C_NRP_ALLOC: usize = 20;
pub const C_NRP_ALIGN: usize = 21;
pub const C_COUNT: usize = 22;

// Called from every thread (operator new): one add per call, a lost count would be harmless (glue.rs).
rs_counters!(safe rs_allocators_counters, AllocatorsCounters, C_COUNT);

#[repr(C)]
pub struct Mempool {
    pub destination: *mut c_char, // +0x00
    pub size: c_uint,             // +0x08
    pub offset: c_uint,           // +0x0c
    pub name: [c_char; 0x10],     // +0x10
}
#[repr(C)]
pub struct NoRlsAllocPool {
    pub blocks: *mut c_void,          // +0x00 chain of owned blocks (next at +0)
    pub start: *mut c_char,           // +0x08
    pub current: *mut c_char,         // +0x10
    pub block_size: c_uint,           // +0x18
    pub remaining: c_uint,            // +0x1c
    pub last_allocation: *mut c_char, // +0x20
    pub bits: c_uint,                 // +0x28 bit 0 owns_blocks, bit 1 can_grow
}
const _: () = assert!(core::mem::size_of::<Mempool>() == 0x20);
const _: () = assert!(core::mem::size_of::<NoRlsAllocPool>() == 0x30 && core::mem::offset_of!(NoRlsAllocPool, bits) == 0x28);
const OWNS: c_uint = 1;
const GROW: c_uint = 2;

// memory.cpp's __FILE__ (literals 0x5a76e0 ...): the text DebugError prints.
const MEMORY_CPP: &[u8] = b"D:\\projects\\Summoner\\pccode\\vsdk\\os\\memory.cpp\0";

extern "C" {
    static mut Pool: *mut Mempool;
    static mut Common_block_index: c_int;
    static mut Common_block_allocations: [*mut c_void; 2];
    static modern_alloc_hooks: c_int;
    fn modern_alloc_note(kind: c_int, size: u64, pool: *const c_void, offset: c_uint, p: *mut c_void);
    #[cfg_attr(feature = "retired_allocators", link_name = "rs_mem_time_DebugError")] fn allocators_cb_debug_error(file: *const c_char, line: c_int, msg: *const c_char);
    fn allocators_cb_sprintf_size(buf: *mut c_char, size: u64);
    fn malloc(n: usize) -> *mut c_void;
    fn free(p: *mut c_void);
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
}

#[inline(always)]
unsafe fn note(kind: c_int, size: u64, pool: *const c_void, offset: c_uint, p: *mut c_void) {
    if modern_alloc_hooks != 0 {
        modern_alloc_note(kind, size, pool, offset, p);
    }
}

/// 0x5124c0 operator new(size, file, line). Error line 223; DebugError never returns (VSDK_ERROR loops on it).
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_new_dbg(size: u64, _file: *const c_char, _line: c_int) -> *mut c_void {
    count(C_NEW_DBG);
    let mut error = [0 as c_char; 128];
    if !Pool.is_null() {
        return rs_allocators_Mempool_allocate_in_mempool(Pool, size as c_uint);
    }
    let p = malloc(size as usize);
    if p.is_null() {
        allocators_cb_sprintf_size(error.as_mut_ptr(), size);
        loop {
            allocators_cb_debug_error(MEMORY_CPP.as_ptr() as *const c_char, 223, error.as_ptr());
        }
    }
    note(0, size, core::ptr::null(), 0, p);
    p
}

/// 0x512530 operator new[](size, file, line)
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_new_array_dbg(size: u64, file: *const c_char, line: c_int) -> *mut c_void {
    count(C_NEW_ARRAY_DBG);
    rs_allocators_new_dbg(size, file, line)
}

/// 0x512550 operator new(size)
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_new(size: u64) -> *mut c_void {
    count(C_NEW);
    rs_allocators_new_dbg(size, core::ptr::null(), 0)
}

/// 0x512570 operator delete
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_delete(p: *mut c_void) {
    count(C_DELETE);
    free(p);
}

/// 0x512580 operator delete[]
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_delete_array(p: *mut c_void) {
    count(C_DELETE_ARRAY);
    rs_allocators_delete(p);
}

/// 0x512590 atexit_nop_512590: the empty atexit handler.
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_atexit_nop_512590() {
    count(C_ATEXIT_NOP);
}

/// 0x512770 Mempool::Copy
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_Mempool_Copy(m: *mut Mempool, dest: *mut c_char, size: c_int, name: *const c_char) {
    count(C_MEMPOOL_COPY);
    strcpy((*m).name.as_mut_ptr(), name);
    (*m).destination = dest;
    (*m).size = size as c_uint;
    (*m).offset = 0;
}

/// 0x5127c0 Mempool::allocate_in_mempool: the size rounded to 16, NULL when the pool is full.
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_Mempool_allocate_in_mempool(m: *mut Mempool, size: c_uint) -> *mut c_void {
    count(C_ALLOCATE_IN_MEMPOOL);
    let size = size.wrapping_add(15) & !15;
    if (*m).offset.wrapping_add(size) > (*m).size {
        return null_mut();
    }
    let new_offset = (*m).offset.wrapping_add(size);
    let p = (*m).destination.offset((*m).offset as isize) as *mut c_void;
    note(1, size as u64, m as *const c_void, (*m).offset, p);
    (*m).offset = new_offset;
    p
}

/// 0x5127f0
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_set_current_mempool(pool: *mut Mempool) {
    count(C_SET_CURRENT_MEMPOOL);
    Pool = pool;
}

/// 0x512800
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_get_current_mempool() -> *mut Mempool {
    count(C_GET_CURRENT_MEMPOOL);
    Pool
}

/// 0x512810
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_is_mempool_active() -> bool {
    count(C_IS_MEMPOOL_ACTIVE);
    !Pool.is_null()
}

/// 0x512820 allocate_in_commonblock. Lines 598 and 600. Index 2 is never checked (a third lock writes past the array):
/// kept, through a raw pointer.
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_allocate_in_commonblock(size: c_int) -> *mut c_void {
    count(C_ALLOCATE_IN_COMMONBLOCK);
    let arr = addr_of_mut!(Common_block_allocations) as *mut *mut c_void;
    if !(*arr.offset(Common_block_index as isize)).is_null() {
        loop {
            allocators_cb_debug_error(MEMORY_CPP.as_ptr() as *const c_char, 598, b"Common block is already locked.\0".as_ptr() as *const c_char);
        }
    }
    let p = rs_allocators_new_array_dbg(size as i64 as u64, MEMORY_CPP.as_ptr() as *const c_char, 600);
    let i = Common_block_index;
    Common_block_index = i.wrapping_add(1);
    *arr.offset(i as isize) = p;
    p
}

/// 0x512880 deallocate_from_commonblock (the index is stored before the call)
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_deallocate_from_commonblock(p: *mut c_void) {
    count(C_DEALLOCATE_FROM_COMMONBLOCK);
    Common_block_index = Common_block_index.wrapping_sub(1);
    rs_allocators_delete(p);
    let arr = addr_of_mut!(Common_block_allocations) as *mut *mut c_void;
    *arr.offset(Common_block_index as isize) = null_mut();
}

// ---- NoRlsAllocPool ---------------------------------------------------------------------------------------------------
/// 0x532360 (store order start, blocks, the two bits, last_allocation)
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_NoRlsAllocPool_ctor(n: *mut NoRlsAllocPool) {
    count(C_NRP_CTOR);
    (*n).start = null_mut();
    (*n).blocks = null_mut();
    (*n).bits &= !OWNS;
    (*n).bits &= !GROW;
    (*n).last_allocation = null_mut();
}

/// 0x532380 (jmp Release)
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_NoRlsAllocPool_dtor(n: *mut NoRlsAllocPool) {
    count(C_NRP_DTOR);
    rs_allocators_NoRlsAllocPool_Release(n);
}

/// 0x532390 Release: frees the owned chain; pools set up with Init are left alone.
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_NoRlsAllocPool_Release(n: *mut NoRlsAllocPool) {
    count(C_NRP_RELEASE);
    if (*n).bits & OWNS != 0 {
        let mut block = (*n).blocks as *mut *mut c_void;
        while !block.is_null() {
            let next = *block as *mut *mut c_void;
            rs_allocators_delete(block as *mut c_void);
            block = next;
        }
        (*n).blocks = null_mut();
        (*n).bits &= !OWNS;
        (*n).start = null_mut();
    }
}

/// 0x5323d0 AddBlock: 0 = a new block is current, 1 = not owned or out of memory.
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_NoRlsAllocPool_AddBlock(n: *mut NoRlsAllocPool) -> c_int {
    count(C_NRP_ADDBLOCK);
    if (*n).bits & OWNS == 0 {
        return 1;
    }
    let block = rs_allocators_new(((*n).block_size.wrapping_add(8)) as u64) as *mut *mut c_void;
    if block.is_null() {
        return 1;
    }
    let prev = (*n).blocks;
    (*n).blocks = block as *mut c_void;
    *block = prev;
    (*n).start = block.add(1) as *mut c_char;
    rs_allocators_NoRlsAllocPool_Reset(n);
    0
}

/// 0x532420 InitBlocks
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_NoRlsAllocPool_InitBlocks(n: *mut NoRlsAllocPool, block_size: c_int, can_grow: bool) -> c_int {
    count(C_NRP_INITBLOCKS);
    (*n).block_size = block_size as c_uint;
    (*n).bits = ((*n).bits & !GROW) | if can_grow { GROW } else { 0 };
    (*n).bits |= OWNS;
    (rs_allocators_NoRlsAllocPool_AddBlock(n) != 0) as c_int
}

/// 0x532460 Init (a caller's buffer)
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_NoRlsAllocPool_Init(n: *mut NoRlsAllocPool, buffer: *mut c_void, size: c_int) {
    count(C_NRP_INIT);
    (*n).start = buffer as *mut c_char;
    (*n).bits &= !OWNS;
    (*n).bits &= !GROW;
    (*n).block_size = size as c_uint;
    rs_allocators_NoRlsAllocPool_Reset(n);
}

/// 0x532480 Reset
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_NoRlsAllocPool_Reset(n: *mut NoRlsAllocPool) {
    count(C_NRP_RESET);
    if !(*n).start.is_null() {
        (*n).current = (*n).start;
        rs_allocators_NoRlsAllocPool_Align(n);
    }
}

/// 0x532490 Alloc: a growing pool starts a new block when the current one is short (the old block's rest is lost).
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_NoRlsAllocPool_Alloc(n: *mut NoRlsAllocPool, size: c_int) -> *mut c_void {
    count(C_NRP_ALLOC);
    if (*n).remaining < size as c_uint {
        if (*n).bits & GROW == 0 || rs_allocators_NoRlsAllocPool_AddBlock(n) != 0 || (*n).remaining < size as c_uint {
            return null_mut();
        }
    }
    let p = (*n).current;
    (*n).current = p.offset(size as isize);
    rs_allocators_NoRlsAllocPool_Align(n);
    (*n).last_allocation = p;
    p as *mut c_void
}

/// 0x532510 Align: the cursor to 4 bytes (the low bits of the pointer as an int), remaining clamped at 0.
#[no_mangle]
pub unsafe extern "C" fn rs_allocators_NoRlsAllocPool_Align(n: *mut NoRlsAllocPool) {
    count(C_NRP_ALIGN);
    let misalign = ((*n).current as usize as i32) & 3;
    if misalign != 0 {
        (*n).current = (*n).current.offset(-(misalign as isize) + 4);
    }
    let r = ((*n).start.offset((*n).block_size as isize) as isize).wrapping_sub((*n).current as isize) as i32;
    (*n).remaining = if r < 0 { 0 } else { r as c_uint };
}
