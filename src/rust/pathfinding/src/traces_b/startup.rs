//! modern/startup_lists.cpp's writer in Rust ([Debug] StartupLists; the format there and in docs/tools.md): the
//! lists the static initialisers build (the command-line parameters, the console commands, the windows), element by
//! element, at WinMain. The structures through the layout table.
//!
//! Faults: 1 the callbacks' rva + 1 (no hash in this file); 2 the "found" field left out of the cmdline lines; 3 the
//! element numbers + 1.
use super::fmt::Buf;
use super::layout as L;
use super::sys::*;
use super::{fault, log, mode, trace_path, Out};
use core::ffi::{c_char, c_int};

#[inline]
unsafe fn ptr_at(base: *const u8, off: usize) -> *const u8 {
    (base.add(off) as *const *const u8).read_unaligned()
}

unsafe fn text(b: &mut Buf<4096>, s: *const u8) {
    if s.is_null() {
        b.s(b"(null)");
    } else {
        b.cstr(s);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_tb_startup_lists() {
    if tb_host() == 0 || tb_ini_int(cs!("Debug"), cs!("StartupLists"), 0) == 0 || mode() == 0 || !super::layout_ok() {
        return;
    }
    let mut name = [0 as c_char; MAX_PATH];
    tb_ini_str(cs!("Debug"), cs!("StartupListsFile"), cs!("agent\\startuplists.txt"), name.as_mut_ptr(), MAX_PATH as c_int);
    let mut path = [0u8; MAX_PATH + 8];
    trace_path(&mut path, name.as_ptr());
    let plen = path.iter().position(|&c| c == 0).unwrap_or(0);
    let o = Out::open(&path, false, 4096);
    let mut l: Buf<400> = Buf::new();
    if o.0.is_null() {
        l.s(b"startup lists (Rust): cannot write ").s(&path[..plen]);
        log(l.as_bytes());
        return;
    }
    let plus = if fault() == 3 { 1 } else { 0 };
    let mut b: Buf<4096> = Buf::new();
    // The command-line parameters: the head is the one element without a name.
    let (next, prev, nm, help) = (L::u(L::CL_NEXT), L::u(L::CL_PREV), L::u(L::CL_NAME), L::u(L::CL_HELP));
    let mut head = L::p(L::CL_HEAD) as *const u8;
    let mut i = 0;
    while !head.is_null() && !ptr_at(head, nm).is_null() && {
        i += 1;
        i - 1 < 1000
    } {
        head = ptr_at(head, prev);
    }
    if head.is_null() || !ptr_at(head, nm).is_null() {
        o.w(b"cmdline BROKEN (no head)\n");
    } else {
        i = 0;
        let mut p = ptr_at(head, next);
        while !p.is_null() && p != head && i < 1000 {
            b.clear();
            b.s(b"cmdline ").dec(i + plus).c(b' ');
            text(&mut b, ptr_at(p, nm));
            b.s(b" | ");
            text(&mut b, ptr_at(p, help));
            b.s(b" | arg ").dec(*p.add(L::u(L::CL_HAS_ARGUMENT)) as c_int);
            if fault() != 2 {
                b.s(b" | found ").dec(*p.add(L::u(L::CL_NAME_FOUND)) as c_int);
            }
            let pp = ptr_at(p, prev);
            let ok = !pp.is_null() && ptr_at(pp, next) == p && (i != 0 || pp == head);
            if !ok {
                b.s(b" | BROKEN");
            }
            b.c(b'\n');
            o.w(b.as_bytes());
            p = ptr_at(p, next);
            i += 1;
        }
        b.clear();
        b.s(b"cmdline end ").dec(i);
        if p != head {
            b.s(b" BROKEN");
        }
        b.c(b'\n');
        o.w(b.as_bytes());
    }
    // The console commands.
    let count = *(L::p(L::CC_COUNT) as *const c_int);
    let module = GetModuleHandleA(core::ptr::null()) as usize;
    let arr = L::p(L::CC_ARRAY) as *const *const u8;
    for k in 0..count.max(0) {
        let c = *arr.add(k as usize);
        b.clear();
        b.s(b"command ").dec(k + plus).c(b' ');
        text(&mut b, ptr_at(c, L::u(L::CC_NAME)));
        b.s(b" | ");
        text(&mut b, ptr_at(c, L::u(L::CC_DESCRIPTION)));
        let cb = ptr_at(c, L::u(L::CC_CALLBACK)) as usize;
        let rva = (cb.wrapping_sub(module) as u64).wrapping_add(if fault() == 1 { 1 } else { 0 });
        b.s(b" | rva:");
        // %llx
        let mut started = false;
        for s in (0..16).rev() {
            let d = ((rva >> (s * 4)) & 15) as usize;
            if d != 0 || started || s == 0 {
                started = true;
                b.c(b"0123456789abcdef"[d]);
            }
        }
        b.c(b'\n');
        o.w(b.as_bytes());
    }
    b.clear();
    b.s(b"command end ").dec(count).c(b'\n');
    o.w(b.as_bytes());
    // The windows from the sentinel.
    let sent = L::p(L::UW_SENTINEL) as *const u8;
    let (wn, wp, wid) = (L::u(L::UW_NEXT), L::u(L::UW_PREV), L::u(L::UW_ID));
    let mut w = ptr_at(sent, wn);
    i = 0;
    while !w.is_null() && w != sent && i < 1000 {
        b.clear();
        b.s(b"window ").dec(i + plus).c(b' ').dec((w.add(wid) as *const c_int).read_unaligned()).c(b'\n');
        o.w(b.as_bytes());
        w = ptr_at(w, wn);
        i += 1;
    }
    b.clear();
    b.s(b"window end ").dec(i).s(b" next ").s(if ptr_at(sent, wn).is_null() { b"null" } else { b"set" })
        .s(b" prev ").s(if ptr_at(sent, wp).is_null() { b"null" } else { b"set" }).c(b'\n');
    o.w(b.as_bytes());
    fclose(o.0);
    l.s(b"startup lists (Rust): written to ").s(&path[..plen]);
    log(l.as_bytes());
}
