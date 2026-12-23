//! The crate root of tools/rust-host_vk_draw-difftest.mjs (2026-12-22, round 14 stage 2, vk_b): host_vk_draw/pure.rs alone
//! (rustc, no cargo, `--cfg vkb_mutants`), with C exports the C++ difftest (host_vk_draw/difftest.cpp) calls next to the real
//! C++ units. Not part of the game's library (lib.rs does not name this file).
#![no_std]
#![allow(clippy::missing_safety_doc)]

#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "pure.rs"]
pub mod pure;

use pure::*;

#[no_mangle]
pub extern "C" fn rs_vkb_mutant(n: i32) {
    MUTANT.store(n, core::sync::atomic::Ordering::Relaxed);
}

#[no_mangle]
pub unsafe extern "C" fn rs_vkb_pack(c: *const u8) -> u32 {
    pack_color(*(c as *const [u8; 4]))
}

/// apply_mode on `s` (in and out); returns the stage action (0 none, 1 unbind, 2 clamp false, 3 clamp true); the two flags
/// in and out.
#[no_mangle]
pub unsafe extern "C" fn rs_vkb_mode(s: *mut State, mode: u32, add_one_one: i32, fog: i32, vc: *mut bool, va: *mut bool) -> i32 {
    match apply_mode(&mut *s, mode, add_one_one != 0, fog != 0, &mut *vc, &mut *va) {
        TexAction::None => 0,
        TexAction::Unbind => 1,
        TexAction::Clamp(false) => 2,
        TexAction::Clamp(true) => 3,
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_vkb_viewport(s: *mut State, x: i32, y: i32, w: i32, h: i32, max_h: i32, sc: f32, ox: f32, oy: f32, th: u32) {
    set_viewport(&mut *s, x, y, w, h, max_h, sc, ox, oy, th, 0);
}

/// The scissor and push constants of a draw with state `s`: t[0..2] the slots bound on stages 0, 1 (-1 none), c their clamps.
#[no_mangle]
pub unsafe extern "C" fn rs_vkb_draw_state(
    s: *const State, lines: i32, t: *const i32, c: *const bool, tw: u32, th: u32, sc: *mut i32, pc: *mut Push,
) {
    let st = &*s;
    let (x, y, w, h) = scissor([st.view_x, st.view_y, st.view_w, st.view_h], tw, th);
    *sc = x;
    *sc.add(1) = y;
    *sc.add(2) = w as i32;
    *sc.add(3) = h as i32;
    *pc = push(st, lines != 0, |stage| (*t.add(stage as usize), *c.add(stage as usize)));
}

#[no_mangle]
pub unsafe extern "C" fn rs_vkb_tmapper(
    has: u8, rgba: *const u8, color: *const u8, vc: i32, va: i32, lut: *const [f32; 256], sw: f32, u: f32, v: f32, us: f32, vs: f32,
    z: f32, ds: f32, zm: f32, zmax: f32, out_c: *mut u8, out_uv: *mut f32, out_z: *mut f32,
) {
    let c = tmapper_color(has, *(rgba as *const [u8; 4]), *(color as *const [u8; 4]), vc != 0, va != 0, &*lut);
    core::ptr::copy_nonoverlapping(c.as_ptr(), out_c, 4);
    let t = tmapper_uv(has, sw, u, v, us, vs);
    core::ptr::copy_nonoverlapping(t.as_ptr(), out_uv, 4);
    *out_z = vertex_depth(z, ds, zm, zmax);
}

#[no_mangle]
pub unsafe extern "C" fn rs_vkb_bitmap_uv(sx: i32, sy: i32, sw: i32, sh: i32, bw: i32, bh: i32, us: f32, vs: f32, out: *mut f32) {
    let u = bitmap_uv(sx, sy, sw, sh, bw, bh, us, vs);
    core::ptr::copy_nonoverlapping(u.as_ptr(), out, 4);
}

/// read_rect then box_filter: returns 0 when the mapped rectangle is empty (out zeroed by the caller's rule), else 1;
/// r[0..4] the rectangle.
#[no_mangle]
pub unsafe extern "C" fn rs_vkb_readback(
    x: i32, y: i32, w: i32, h: i32, sc: f32, ox: f32, oy: f32, r: *mut i32, src: *const u8, out: *mut u8,
) -> i32 {
    let (x0, y0, x1, y1) = read_rect(x, y, w, h, sc, ox, oy);
    *r = x0;
    *r.add(1) = y0;
    *r.add(2) = x1;
    *r.add(3) = y1;
    let (fw, fh) = (x1 - x0, y1 - y0);
    if fw <= 0 || fh <= 0 {
        return 0;
    }
    let n = w as usize * h as usize * 4;
    box_filter(core::slice::from_raw_parts(src, fw as usize * fh as usize * 4), fw, fh, w, h, core::slice::from_raw_parts_mut(out, n));
    1
}

/// tex_size of both sides and tex_levels: out = [tex_w, tex_h, gl_levels, img_levels, bytes (low 32 bits)].
#[no_mangle]
pub unsafe extern "C" fn rs_vkb_tex(w: i32, h: i32, levels: i32, minw: i32, minh: i32, maxw: i32, maxh: i32, out: *mut i32) {
    let tw = tex_size(w, minw, maxw);
    let th = tex_size(h, minh, maxh);
    let (g, i) = tex_levels(w, h, tw, th, levels);
    *out = tw;
    *out.add(1) = th;
    *out.add(2) = g;
    *out.add(3) = i;
    *out.add(4) = levels_bytes(tw, th, i) as i32;
}

/// One free-list operation on (list, count): op 0 free_insert(a, b), op 1 block_take(size a, align b) -> offset or -1.
#[no_mangle]
pub unsafe extern "C" fn rs_vkb_free_op(list: *mut Range, count: *mut i32, cap: i32, op: i32, a: u64, b: u64) -> i64 {
    let l = core::slice::from_raw_parts_mut(list, cap as usize);
    let mut n = *count as usize;
    let r = if op == 0 {
        free_insert(l, &mut n, a, b);
        0
    } else {
        match block_take(l, &mut n, a, b) {
            Some(o) => o as i64,
            None => -1,
        }
    };
    *count = n as i32;
    r
}

/// renumber: returns the distinct count; out the renumbered indices, first the element of each slot.
#[no_mangle]
pub unsafe extern "C" fn rs_vkb_renumber(idx: *const u16, n: i32, stamp: *mut u32, slot: *mut u16, gen: u32, out: *mut u16, first: *mut u16) -> i32 {
    renumber(
        core::slice::from_raw_parts(idx, n as usize),
        core::slice::from_raw_parts_mut(stamp, 65536),
        core::slice::from_raw_parts_mut(slot, 65536),
        gen,
        core::slice::from_raw_parts_mut(out, n as usize),
        core::slice::from_raw_parts_mut(first, n as usize),
    ) as i32
}

#[no_mangle]
pub extern "C" fn rs_vkb_blend(p: i32, fault: i32, out: *mut i32) {
    let f = blend_factors(p as usize, fault);
    unsafe { core::ptr::copy_nonoverlapping(f.as_ptr(), out, 4) };
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
