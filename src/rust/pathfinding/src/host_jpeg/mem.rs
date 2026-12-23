//! The memory manager (jmemmgr.c over jmemnobs.c: everything in memory, from malloc), as far as compression uses it:
//! two pools (permanent, image), small and large objects, sample arrays, and the whole-image coefficient arrays, which
//! are allocated in full when requested (jmemnobs never uses backing store). Objects are not zeroed (as in the C).
//! Derived from the Independent JPEG Group's software (notes/jpeg.md).

use super::err::errexit1;
use super::messages::*;
use super::types::*;
use core::ffi::c_void;
use core::ptr::null_mut;

extern "C" {
    fn malloc(n: usize) -> *mut c_void;
    fn free(p: *mut c_void);
}

pub const JPOOL_PERMANENT: usize = 0;
pub const JPOOL_IMAGE: usize = 1;
/// jmemmgr.c's MAX_ALLOC_CHUNK (jmorecfg.h default).
const MAX_ALLOC_CHUNK: usize = 1_000_000_000;

/// Each allocation carries this header (16 bytes, so the object stays 16-byte aligned like malloc's).
#[repr(C)]
struct Hdr {
    next: *mut Hdr,
    _pad: usize,
}

/// cinfo->mem in this port (opaque to every caller).
#[repr(C)]
pub struct MemMgr {
    pools: [*mut Hdr; 2],
}

/// jinit_memory_mgr: the C ends with JERR_OUT_OF_MEMORY 0 when malloc fails.
pub unsafe fn jinit_memory_mgr(c: *mut Compress) {
    (*c).mem = null_mut();
    let m = malloc(core::mem::size_of::<MemMgr>()) as *mut MemMgr;
    if m.is_null() {
        errexit1(c, JERR_OUT_OF_MEMORY, 0);
    }
    (*m).pools = [null_mut(); 2];
    (*c).mem = m as *mut c_void;
}

unsafe fn alloc(c: *mut Compress, pool: usize, size: usize, which: i32) -> *mut u8 {
    if size > MAX_ALLOC_CHUNK - core::mem::size_of::<Hdr>() {
        errexit1(c, JERR_OUT_OF_MEMORY, which);
    }
    let m = (*c).mem as *mut MemMgr;
    let h = malloc(size + core::mem::size_of::<Hdr>()) as *mut Hdr;
    if h.is_null() {
        errexit1(c, JERR_OUT_OF_MEMORY, which + 1);
    }
    (*h).next = (*m).pools[pool];
    (*m).pools[pool] = h;
    (h as *mut u8).add(core::mem::size_of::<Hdr>())
}

/// alloc_small (out_of_memory codes 1 and 2 as in the C's checks, approximately: notes/jpeg.md).
pub unsafe fn alloc_small(c: *mut Compress, pool: usize, size: usize) -> *mut u8 {
    alloc(c, pool, size, 1)
}

/// alloc_large.
pub unsafe fn alloc_large(c: *mut Compress, pool: usize, size: usize) -> *mut u8 {
    alloc(c, pool, size, 3)
}

/// alloc_sarray: `numrows` rows of `samplesperrow` samples.
pub unsafe fn alloc_sarray(c: *mut Compress, pool: usize, samplesperrow: JDimension, numrows: JDimension) -> JSampArray {
    let result = alloc_small(c, pool, numrows as usize * core::mem::size_of::<JSampRow>()) as JSampArray;
    let data = alloc_large(c, pool, numrows as usize * samplesperrow as usize);
    for r in 0..numrows as usize {
        *result.add(r) = data.add(r * samplesperrow as usize);
    }
    result
}

/// alloc_barray: `numrows` rows of `blocksperrow` blocks.
pub unsafe fn alloc_barray(c: *mut Compress, pool: usize, blocksperrow: JDimension, numrows: JDimension) -> JBlockArray {
    let result = alloc_small(c, pool, numrows as usize * core::mem::size_of::<JBlockRow>()) as JBlockArray;
    let data = alloc_large(c, pool, numrows as usize * blocksperrow as usize * core::mem::size_of::<JBlock>()) as JBlockRow;
    for r in 0..numrows as usize {
        *result.add(r) = data.add(r * blocksperrow as usize);
    }
    result
}

/// free_pool.
pub unsafe fn free_pool(c: *mut Compress, pool: usize) {
    let m = (*c).mem as *mut MemMgr;
    let mut h = (*m).pools[pool];
    while !h.is_null() {
        let next = (*h).next;
        free(h as *mut c_void);
        h = next;
    }
    (*m).pools[pool] = null_mut();
}

/// self_destruct: both pools, then the manager.
pub unsafe fn self_destruct(c: *mut Compress) {
    free_pool(c, JPOOL_IMAGE);
    free_pool(c, JPOOL_PERMANENT);
    free((*c).mem);
    (*c).mem = null_mut();
}
