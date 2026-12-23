//! The crate root of tools/rust-host_display-difftest.mjs (round 14 stage 2, 2026-12-22): host_display's pure part (pure.rs, the
//! arithmetic of display.cpp, gamma.cpp and host.cpp; cfmt.rs, the printf conversions) alone, compiled with rustc and linked with
//! difftest.cpp, which runs the C++ units' own code (extracted from their source by the tool) and the C runtime on the same
//! inputs. Not part of the game's library (lib.rs does not name it).
#![no_std]
#![allow(clippy::missing_safety_doc, dead_code)]

#[path = "cfmt.rs"]
pub mod cfmt;
#[path = "pure.rs"]
pub mod pure;

use core::ffi::c_char;
use pure::*;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}

#[repr(C)]
pub struct WRect {
    l: i32,
    t: i32,
    r: i32,
    b: i32,
}
#[link(name = "user32")]
extern "system" {
    fn AdjustWindowRect(r: *mut WRect, style: u32, menu: i32) -> i32;
}

/// get_map's arithmetic: out = cw, ch, off_x, off_y, off_y_top, menu_shift; *scale. 0 when there is no map.
#[no_mangle]
pub unsafe extern "C" fn dd_map(cw: i32, ch: i32, max_w: i32, max_h: i32, state: i32, panel: i32, center: i32, out: *mut i32, scale: *mut f64,
                                panel_asked: *mut i32) -> i32 {
    *panel_asked = 0;
    let asked = core::cell::Cell::new(0);
    let r = compute_map(cw, ch, max_w, max_h, state, || {
        asked.set(1);
        panel != 0
    }, center);
    *panel_asked = asked.get();
    let Some(m) = r else { return 0 };
    let o = core::slice::from_raw_parts_mut(out, 6);
    o.copy_from_slice(&[m.cw, m.ch, m.off_x, m.off_y, m.off_y_top, m.menu_shift as i32]);
    *scale = m.scale;
    1
}

/// window_rect's windowed branch, with the real AdjustWindowRect.
#[no_mangle]
pub unsafe extern "C" fn dd_window_rect(w: i32, h: i32, l: i32, t: i32, r: i32, b: i32, out: *mut i32) {
    let mut adjust = |x: &mut Rect| {
        let mut wr = WRect { l: x.left, t: x.top, r: x.right, b: x.bottom };
        AdjustWindowRect(&mut wr, 0x00CF_0000, 0);
        *x = Rect { left: wr.l, top: wr.t, right: wr.r, bottom: wr.b };
    };
    let o = window_rect_windowed(w, h, Rect { left: l, top: t, right: r, bottom: b }, &mut adjust);
    core::slice::from_raw_parts_mut(out, 4).copy_from_slice(&[o.left, o.top, o.right, o.bottom]);
}

/// The viewport's mapped edges.
#[no_mangle]
pub unsafe extern "C" fn dd_map_rect(off_x: i32, off_y: i32, scale: f64, x: i32, y: i32, w: i32, h: i32, out: *mut i32) {
    let m = Map { off_x, off_y, scale, ..Default::default() };
    let (a, b, c, d) = map_rect(&m, x, y, w, h);
    core::slice::from_raw_parts_mut(out, 4).copy_from_slice(&[a, b, c, d]);
}

#[no_mangle]
pub unsafe extern "C" fn dd_box(src: *const u8, fw: i32, fh: i32, dst: *mut u8, w: i32, h: i32) {
    box_filter(core::slice::from_raw_parts(src, (fw * fh * 4) as usize), fw, fh, core::slice::from_raw_parts_mut(dst, (w * h * 4) as usize), w, h);
}

#[no_mangle]
pub unsafe extern "C" fn dd_down_bgr(full: *const u8, stride: i32, h: i32, s: i32, ow: i32, oh: i32, ostride: i32, out: *mut u8) {
    downsample_bgr(core::slice::from_raw_parts(full, (stride * h) as usize), stride, s, ow, oh, ostride,
                   core::slice::from_raw_parts_mut(out, (ostride * oh) as usize));
}

#[no_mangle]
pub unsafe extern "C" fn dd_down_bgra(bgra: *const u8, w: i32, h: i32, s: i32, ow: i32, oh: i32, ostride: i32, out: *mut u8) {
    downsample_bgra(core::slice::from_raw_parts(bgra, (w * h * 4) as usize), w, h, s, ow, oh, ostride,
                    core::slice::from_raw_parts_mut(out, (ostride * oh) as usize));
}

#[no_mangle]
pub unsafe extern "C" fn dd_bmp_header(ow: i32, oh: i32, ostride: i32, out: *mut u8) {
    core::slice::from_raw_parts_mut(out, 54).copy_from_slice(&bmp_header(ow, oh, ostride));
}

/// The rows `fscanf("%x %x %I64x")` reads from the text; the count.
#[no_mangle]
pub unsafe extern "C" fn dd_scan(text: *const u8, len: usize, rows: *mut AddrRow, max: i32) -> i32 {
    let t = core::slice::from_raw_parts(text, len);
    let mut i = 0usize;
    let mut n = 0;
    while n < max {
        let Some(r) = scan_row(t, &mut i) else { break };
        *rows.add(n as usize) = r;
        n += 1;
    }
    let s = core::slice::from_raw_parts_mut(rows, n as usize);
    s.sort_unstable_by_key(|r| r.orig);
    n
}

#[no_mangle]
pub unsafe extern "C" fn dd_sum_va(rows: *const AddrRow, n: i32, slide: i64, a: u32) -> usize {
    sum_va(core::slice::from_raw_parts(rows, n as usize), slide, a)
}

/// modern_log's line for a message formatted with "%s" (the glue's call), given the time.
#[no_mangle]
pub unsafe extern "C" fn dd_log_line(h: u16, m: u16, s: u16, ms: u16, msg: *const u8, len: usize, out: *mut u8) -> usize {
    let r = if len <= 1008 { len as i32 } else { -1 };
    let mut line = [0u8; 1024];
    let n = log_line(&mut line, (h, m, s, ms), core::slice::from_raw_parts(msg, len), r);
    core::ptr::copy_nonoverlapping(line.as_ptr(), out, n);
    n
}

/// One conversion: 0 %g of a double, 1 %.4f, 2 %.2f, 3 %#lx, 4 %08x, 5 %ld, 6 %lu, 7 "FAST x%g" of a float cut to 31 bytes.
#[no_mangle]
pub unsafe extern "C" fn dd_fmt(kind: i32, bits: u64, out: *mut c_char) -> usize {
    let mut b: cfmt::Buf<128> = cfmt::Buf::new();
    match kind {
        0 => {
            b.g(f64::from_bits(bits));
        }
        1 => {
            b.f(f64::from_bits(bits), 4);
        }
        2 => {
            b.f(f64::from_bits(bits), 2);
        }
        3 => {
            b.hx(bits as u32 as u64);
        }
        4 => {
            b.x08(bits as u32);
        }
        5 => {
            b.d(bits as i32 as i64);
        }
        6 => {
            b.u(bits as u32 as u64);
        }
        _ => {
            let mut t: cfmt::Buf<32> = cfmt::Buf::new();
            t.s(b"FAST x").g(f32::from_bits(bits as u32) as f64);
            b.s(t.bytes());
        }
    }
    let n = b.n;
    core::ptr::copy_nonoverlapping(b.b.as_ptr() as *const c_char, out, n);
    *out.add(n) = 0;
    n
}

#[no_mangle]
pub unsafe extern "C" fn dd_ramp(table: *const i32, out: *mut u16) -> u64 {
    let t = &*(table as *const [i32; 256]);
    let o = &mut *(out as *mut [[u16; 256]; 3]);
    ramp_from(t, o);
    fnv1a64(core::slice::from_raw_parts(out as *const u8, 1536))
}

#[no_mangle]
pub unsafe extern "C" fn dd_fnv(p: *const u8, n: usize) -> u64 {
    fnv1a64(core::slice::from_raw_parts(p, n))
}
