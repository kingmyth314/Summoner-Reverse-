//! modern/globals_image.cpp's writer in Rust ([Debug] GlobalsImage, the second form "GIMG2"; the format there and in
//! docs/tools.md): every writable byte of the exe's image at WinMain and after GameInit, and the committed memory
//! outside it. The same bytes in the same order: the PE headers read here, the regions from VirtualQuery, the 64-byte
//! blocks that are not all zero.
//!
//! Both writers in one run (RustTraces=2) must see the same memory, so the glue opens both files, sets both states,
//! takes the C++ image, then this one, then closes both and logs (modern/globals_image.cpp): what either writer
//! changes in the image or the heap happens before or after both pictures. This side allocates as the C++ does
//! (the region list grows by realloc from 1024 entries), so the heap is the same at both.
//!
//! Faults: 1 the regions' kind written 0 (no hash in this file); 2 the region list's last entry left out; 3 the image
//! size + 1.
use super::fmt::Buf;
use super::sys::*;
use super::{fault, log, mode, trace_path, Out};
use core::ffi::{c_char, c_int, c_void};

/// 0 unread, 1 on, -1 off, 2 done.
static mut STATE: c_int = 0;
static mut OUT: Out = Out::none();
static mut KB: [u32; 2] = [0; 2];

#[inline]
unsafe fn out() -> &'static Out {
    &*core::ptr::addr_of!(OUT)
}
unsafe fn put32(v: u32) {
    out().w(&v.to_le_bytes());
}
unsafe fn put64(v: u64) {
    out().w(&v.to_le_bytes());
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Region {
    lo: u64,
    hi: u64,
    kind: u32,
}

unsafe fn list_regions(count: &mut usize, image_lo: u64, image_hi: u64) -> *mut Region {
    let mut r: *mut Region = core::ptr::null_mut();
    let mut n = 0usize;
    let mut cap = 0usize;
    let mut a: u64 = 0x10000;
    let mut mi: MemoryBasicInformation = core::mem::zeroed();
    while a < 0x7ffffffeffff && VirtualQuery(a as usize as *const c_void, &mut mi, core::mem::size_of::<MemoryBasicInformation>()) != 0 {
        let lo = mi.base_address as usize as u64;
        let hi = lo + mi.region_size as u64;
        if mi.state == MEM_COMMIT && !(lo >= image_lo && lo < image_hi) {
            let kind = if mi.kind == MEM_IMAGE { 2 } else { 1 };
            if n != 0 && (*r.add(n - 1)).hi == lo && (*r.add(n - 1)).kind == kind {
                (*r.add(n - 1)).hi = hi;
            } else {
                if n == cap {
                    cap = if cap != 0 { cap * 2 } else { 1024 };
                    let more = realloc(r as *mut c_void, cap * core::mem::size_of::<Region>()) as *mut Region;
                    if more.is_null() {
                        break;
                    }
                    r = more;
                }
                *r.add(n) = Region { lo, hi, kind };
                n += 1;
            }
        }
        if hi <= a {
            break;
        }
        a = hi;
    }
    *count = n;
    r
}

fn block_zero(b: &[u8]) -> bool {
    b.iter().all(|&x| x == 0)
}

/// One point: 'P', the label, the image, the regions; the 'C' runs; 'E'. Returns the KB written.
unsafe fn take(label_in: &[u8]) -> u32 {
    let m = GetModuleHandleA(core::ptr::null()) as *const u8;
    let e_lfanew = (m.add(0x3c) as *const i32).read_unaligned() as usize;
    let nt = m.add(e_lfanew);
    // IMAGE_NT_HEADERS64: Signature 4, FileHeader 20 (NumberOfSections at +2, SizeOfOptionalHeader at +16), then the
    // optional header (SizeOfImage at +56).
    let nsec = (nt.add(4 + 2) as *const u16).read_unaligned() as usize;
    let opt_size = (nt.add(4 + 16) as *const u16).read_unaligned() as usize;
    let size_of_image = (nt.add(24 + 56) as *const u32).read_unaligned();
    let sections = nt.add(24 + opt_size);
    let base = m as usize as u64;
    let mut written: u64 = 0;
    let mut label = [0u8; 16];
    let ln = label_in.len().min(15);
    label[..ln].copy_from_slice(&label_in[..ln]);
    let mut n = 0usize;
    let r = list_regions(&mut n, base, base + size_of_image as u64);
    put32(b'P' as u32);
    out().w(&label);
    put64(base);
    put32(size_of_image + if fault() == 3 { 1 } else { 0 });
    let shown = if fault() == 2 && n > 0 { n - 1 } else { n };
    put32(shown as u32);
    for i in 0..shown {
        let g = *r.add(i);
        put64(g.lo);
        put64(g.hi);
        put32(if fault() == 1 { 0 } else { g.kind });
        put32(0);
    }
    free(r as *mut c_void);
    for i in 0..nsec {
        // IMAGE_SECTION_HEADER (40 bytes): VirtualSize +8, VirtualAddress +12, Characteristics +36.
        let s = sections.add(i * 40);
        let ch = (s.add(36) as *const u32).read_unaligned();
        if ch & 0x8000_0000 == 0 {
            continue; // not IMAGE_SCN_MEM_WRITE
        }
        let size = (s.add(8) as *const u32).read_unaligned();
        let va = (s.add(12) as *const u32).read_unaligned();
        let b = m.add(va as usize);
        let blk = |at: u32| -> &[u8] {
            let len = if size - at < 64 { size - at } else { 64 };
            core::slice::from_raw_parts(b.add(at as usize), len as usize)
        };
        let mut at: u32 = 0;
        while at < size {
            let len = if size - at < 64 { size - at } else { 64 };
            if block_zero(blk(at)) {
                at += len;
                continue;
            }
            let from = at;
            while at < size && at - from < (1u32 << 20) {
                let len = if size - at < 64 { size - at } else { 64 };
                if block_zero(blk(at)) {
                    break;
                }
                at += len;
            }
            put32(b'C' as u32);
            put32(va + from);
            put32(at - from);
            out().w(core::slice::from_raw_parts(b.add(from as usize), (at - from) as usize));
            written += (at - from) as u64;
        }
    }
    put32(b'E' as u32);
    out().flush();
    (written >> 10) as u32
}

unsafe fn log_kb(label: &[u8], kb: u32) {
    let mut l: Buf<96> = Buf::new();
    l.s(b"globals image (Rust): ").s(label).s(b": ").udec(kb).s(b" KB");
    log(l.as_bytes());
}

/// modern_globals_image_winmain, the open: the key, the file and its header. Nonzero when on.
#[no_mangle]
pub unsafe extern "C" fn rs_tb_gi_open() -> c_int {
    STATE = -1;
    let _ = fault(); // read now: a first read inside take would change this side's statics between the two pictures
    if tb_host() == 0 || tb_ini_int(cs!("Debug"), cs!("GlobalsImage"), 0) == 0 || mode() == 0 {
        return 0;
    }
    let mut name = [0 as c_char; MAX_PATH];
    tb_ini_str(cs!("Debug"), cs!("GlobalsImageFile"), cs!("agent\\globalsimage.bin"), name.as_mut_ptr(), MAX_PATH as c_int);
    let mut path = [0u8; MAX_PATH + 8];
    trace_path(&mut path, name.as_ptr());
    OUT = Out::open(&path, true, 1 << 20);
    let plen = path.iter().position(|&c| c == 0).unwrap_or(0);
    let mut l: Buf<400> = Buf::new();
    if OUT.0.is_null() {
        l.s(b"globals image (Rust): cannot write ").s(&path[..plen]);
        log(l.as_bytes());
        return 0;
    }
    out().w(b"GIMG2\0\0\0");
    STATE = 1;
    l.s(b"globals image (Rust): on, to ").s(&path[..plen]);
    log(l.as_bytes());
    1
}

/// The WinMain point (after rs_tb_gi_open; the log waits for rs_tb_gi_log).
#[no_mangle]
pub unsafe extern "C" fn rs_tb_gi_take_winmain() {
    if STATE == 1 {
        KB[0] = take(b"winmain");
    }
}

/// modern_globals_image_frame, first part: the state (before either picture). Nonzero when the point is due.
#[no_mangle]
pub unsafe extern "C" fn rs_tb_gi_frame_mark() -> c_int {
    if STATE != 1 {
        return 0;
    }
    STATE = 2; // once: the point after GameInit
    1
}

/// The point after GameInit (after rs_tb_gi_frame_mark returned 1), then the file's close.
#[no_mangle]
pub unsafe extern "C" fn rs_tb_gi_take_init() {
    KB[1] = take(b"init");
}
#[no_mangle]
pub unsafe extern "C" fn rs_tb_gi_close() {
    if !OUT.0.is_null() {
        fclose(OUT.0);
        OUT = Out::none();
    }
}

/// The deferred log line of point 0 (winmain) or 1 (init).
#[no_mangle]
pub unsafe extern "C" fn rs_tb_gi_log(point: c_int) {
    log_kb(if point == 0 { b"winmain" } else { b"init" }, KB[(point != 0) as usize]);
}
