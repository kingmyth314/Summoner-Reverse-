//! The global allocator of the static library (round 14, 2026-12-22): only with feature host_vulkan, because ash is the first
//! dependency that uses `alloc` (without one, rustc refuses: "no global memory allocator found but one is required").
//! It forwards to the C runtime's heap, as the C++ host's own data does (AGENTS.md: the game's `operator new` allocates from
//! the level's memory pool, which is emptied; `malloc` is not). The x64 CRT's `malloc` aligns to 16; a larger alignment goes
//! through `_aligned_malloc`, and `dealloc` picks the matching free by the same test (the layout is the one given to `alloc`).
use core::alloc::{GlobalAlloc, Layout};
use core::ffi::c_void;

extern "C" {
    fn malloc(n: usize) -> *mut c_void;
    fn calloc(n: usize, size: usize) -> *mut c_void;
    fn realloc(p: *mut c_void, n: usize) -> *mut c_void;
    fn free(p: *mut c_void);
    fn _aligned_malloc(n: usize, align: usize) -> *mut c_void;
    fn _aligned_free(p: *mut c_void);
}

const CRT_ALIGN: usize = 16;

struct CHeap;

unsafe impl GlobalAlloc for CHeap {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if l.align() <= CRT_ALIGN { malloc(l.size()) as *mut u8 } else { _aligned_malloc(l.size(), l.align()) as *mut u8 }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        if l.align() <= CRT_ALIGN {
            calloc(1, l.size()) as *mut u8
        } else {
            let p = self.alloc(l);
            if !p.is_null() {
                core::ptr::write_bytes(p, 0, l.size());
            }
            p
        }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if l.align() <= CRT_ALIGN { free(p as *mut c_void) } else { _aligned_free(p as *mut c_void) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        if l.align() <= CRT_ALIGN {
            return realloc(p as *mut c_void, n) as *mut u8;
        }
        let q = self.alloc(Layout::from_size_align_unchecked(n, l.align()));
        if !q.is_null() {
            core::ptr::copy_nonoverlapping(p, q, l.size().min(n));
            self.dealloc(p, l);
        }
        q
    }
}

#[global_allocator]
static HEAP: CHeap = CHeap;
