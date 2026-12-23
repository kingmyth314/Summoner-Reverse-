//! PixTrace in Rust (modern/pix_trace.cpp, round 11's helper; the reference stays compiled as cpp_modern_pix_trace_*):
//! a hash of the finished picture at every frame `[Debug] PixTrace=N` divides and at the last one. Same keys, same
//! file, same lines; under RustTraces=2 the file (and a saved picture) has ".rs" before the extension.
#![allow(static_mut_refs)]

use core::ffi::c_char;

use super::fields::*;
use super::out::{self, Fixed, Sink, PT_COLS, PT_ROWS};
use super::sys::{self, Out};

#[derive(Clone, Copy)]
struct Ref {
    epoch: i32,
    frame: i32,
    h: u64,
}

struct Pix {
    every: i32, // -1: the keys not read yet; 0 off
    last: i32,
    epoch: i32,
    frame: i32,
    line: Fixed<{ 192 + PT_ROWS * PT_COLS * 9 }>, // the line of epoch / frame, not written yet
    written_epoch: i32,
    clears: u32,
    odd: bool,
    cleared: bool,
    refs: *mut Ref,
    nrefs: i32,
    saved: i32,
    save: i32,
    load_epoch: i32,
    load_frame: i32,
    plant: [i32; 3],
    path: [u8; 260],
    file: Out,
    pixels: *mut u8,
    cap: usize,
}

static mut P: Pix = Pix {
    every: -1,
    last: 0,
    epoch: -1,
    frame: -1,
    line: Fixed::new(),
    written_epoch: -1,
    clears: 0,
    odd: false,
    cleared: false,
    refs: core::ptr::null_mut(),
    nrefs: 0,
    saved: 0,
    save: -1,
    load_epoch: -1,
    load_frame: -1,
    plant: [-1, 0, 0],
    path: [0; 260],
    file: Out::none(),
    pixels: core::ptr::null_mut(),
    cap: 0,
};

/// sscanf's %d at s[*k..] (white space skipped, a sign, digits); None if no digit.
fn scan_int(s: &[u8], k: &mut usize) -> Option<i64> {
    while *k < s.len() && matches!(s[*k], b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) {
        *k += 1;
    }
    let mut neg = false;
    if *k < s.len() && (s[*k] == b'-' || s[*k] == b'+') {
        neg = s[*k] == b'-';
        *k += 1;
    }
    let start = *k;
    let mut v: i64 = 0;
    while *k < s.len() && s[*k].is_ascii_digit() {
        v = v.wrapping_mul(10).wrapping_add((s[*k] - b'0') as i64);
        *k += 1;
    }
    if *k == start {
        return None;
    }
    Some(if neg { v.wrapping_neg() } else { v })
}
fn skip_ws(s: &[u8], k: &mut usize) {
    while *k < s.len() && matches!(s[*k], b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) {
        *k += 1;
    }
}
/// sscanf(line, "E %d")
fn scan_e(s: &[u8]) -> Option<i32> {
    if s.first() != Some(&b'E') {
        return None;
    }
    let mut k = 1;
    scan_int(s, &mut k).map(|v| v as i32)
}
/// sscanf(line, "P %d %*s h %llx") == 2
fn scan_p(s: &[u8]) -> Option<(i32, u64)> {
    if s.first() != Some(&b'P') {
        return None;
    }
    let mut k = 1;
    let frame = scan_int(s, &mut k)? as i32;
    skip_ws(s, &mut k);
    let st = k;
    while k < s.len() && !matches!(s[k], b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) {
        k += 1;
    }
    if k == st {
        return None;
    }
    skip_ws(s, &mut k);
    if k >= s.len() || s[k] != b'h' {
        return None;
    }
    k += 1;
    skip_ws(s, &mut k);
    if k + 1 < s.len() && s[k] == b'0' && (s[k + 1] == b'x' || s[k + 1] == b'X') {
        k += 2;
    }
    let st = k;
    let mut h: u64 = 0;
    while k < s.len() && s[k].is_ascii_hexdigit() {
        h = (h << 4) | (s[k] as char).to_digit(16).unwrap() as u64;
        k += 1;
    }
    if k == st {
        return None;
    }
    Some((frame, h))
}

unsafe fn init() {
    let p = &mut P;
    p.every = 0;
    let every = if sys::ta_host() != 0 { sys::ini(cs!("PixTrace"), 0) } else { 0 };
    if every <= 0 {
        return;
    }
    p.last = sys::ini(cs!("PixTraceLast"), sys::ini(cs!("StateTraceLast"), 0));
    let mut name = [0u8; 260];
    sys::ta_ini_str(cs!("Debug"), cs!("PixTracePlant"), cs!(""), name.as_mut_ptr() as *mut c_char, 260);
    if name[0] != 0 {
        let s = &name[..name.iter().position(|&c| c == 0).unwrap_or(260)];
        let mut k = 0;
        let mut got = 0;
        let mut v = [p.plant[0], p.plant[1], p.plant[2]];
        while got < 3 {
            match scan_int(s, &mut k) {
                Some(x) => {
                    v[got] = x as i32;
                    got += 1;
                }
                None => break,
            }
        }
        p.plant = v;
        if got != 3 {
            p.plant[0] = -1;
        }
    }
    sys::ta_ini_str(cs!("Debug"), cs!("PixTraceFile"), cs!("agent\\pixtrace.txt"), name.as_mut_ptr() as *mut c_char, 260);
    sys::trace_path(&name, false, false, &mut p.path);
    p.save = sys::ini(cs!("PixTraceSave"), -1);
    sys::ta_ini_str(cs!("Debug"), cs!("PixTraceRef"), cs!(""), name.as_mut_ptr() as *mut c_char, 260);
    let f = if name[0] != 0 { sys::fopen(name.as_ptr() as *const c_char, cs!("r")) } else { core::ptr::null_mut() };
    let mut lb = Fixed::<512>::new();
    if !f.is_null() {
        static mut LINE: [u8; 4096] = [0; 4096];
        let mut epoch = 0;
        let mut cap = 0;
        while !sys::fgets(LINE.as_mut_ptr() as *mut c_char, 4096, f).is_null() {
            let n = LINE.iter().position(|&c| c == 0).unwrap_or(4096);
            let s = &LINE[..n];
            let mut r = Ref { epoch, frame: 0, h: 0 };
            if let Some(e) = scan_e(s) {
                epoch = e;
                continue;
            }
            match scan_p(s) {
                Some((fr, h)) => {
                    r.frame = fr;
                    r.h = h;
                }
                None => continue,
            }
            if p.nrefs == cap {
                cap = if cap != 0 { cap * 2 } else { 256 };
                p.refs = sys::realloc(p.refs as *mut _, cap as usize * core::mem::size_of::<Ref>()) as *mut Ref;
                if p.refs.is_null() {
                    sys::abort();
                }
            }
            *p.refs.add(p.nrefs as usize) = r;
            p.nrefs += 1;
        }
        sys::fclose(f);
        lb.put(b"pix trace (rust writer): ");
        out::d(&mut lb, p.nrefs as i64);
        lb.put(b" pictures to compare with from ");
        lb.put(sys::cstr_bytes(name.as_ptr() as *const c_char));
        sys::log(&lb);
    } else if name[0] != 0 {
        lb.put(b"pix trace (rust writer): cannot read ");
        lb.put(sys::cstr_bytes(name.as_ptr() as *const c_char));
        sys::log(&lb);
    }
    p.every = every;
}

unsafe fn flush() {
    let p = &mut P;
    if p.file.is_open() {
        if p.epoch != p.written_epoch {
            p.file.put(b"E ");
            out::d(&mut p.file, p.epoch as i64);
            p.file.put(b"\n");
        }
        p.written_epoch = p.epoch;
        let n = p.line.n;
        let line = p.line.b;
        p.file.put(&line[..n]);
        p.file.flush();
    }
    p.line.clear();
}

/// The picture as a 32-bit BMP (agent\pixodd-<epoch>-<frame>.bmp; ".rs.bmp" under RustTraces=2), 10 a run at most.
unsafe fn bmp(px: *const u8, w: i32, h: i32, bottom_up: bool) {
    let p = &mut P;
    let n = p.saved;
    p.saved += 1;
    if n >= 10 {
        return;
    }
    let mut a = Fixed::<260>::new();
    a.put(sys::cstr_bytes(sys::ta_dir()));
    a.put(b"\\agent\\pixodd-");
    out::d(&mut a, gi(G_EXP_EPOCHS) as i64);
    a.put(b"-");
    out::d(&mut a, gi(G_EXP_FRAME) as i64);
    a.put(b".bmp");
    let mut z = [0u8; 261];
    z[..a.n].copy_from_slice(a.as_bytes());
    let mut path = [0u8; 260];
    if crate::glue::trace_path_for(&z[..a.n + 1], &mut path).is_none() {
        return;
    }
    let f = sys::fopen(path.as_ptr() as *const c_char, cs!("wb"));
    if f.is_null() {
        return;
    }
    let size = (w as u32).wrapping_mul(h as u32).wrapping_mul(4);
    let mut hd = [0u8; 54];
    hd[0..2].copy_from_slice(&0x4D42u16.to_le_bytes());
    hd[2..6].copy_from_slice(&(54u32.wrapping_add(size)).to_le_bytes());
    hd[10..14].copy_from_slice(&54u32.to_le_bytes());
    hd[14..18].copy_from_slice(&40u32.to_le_bytes());
    hd[18..22].copy_from_slice(&w.to_le_bytes());
    hd[22..26].copy_from_slice(&(if bottom_up { h } else { -h }).to_le_bytes());
    hd[26..28].copy_from_slice(&1u16.to_le_bytes());
    hd[28..30].copy_from_slice(&32u16.to_le_bytes());
    hd[34..38].copy_from_slice(&size.to_le_bytes());
    sys::fwrite(hd.as_ptr() as *const _, 54, 1, f);
    sys::fwrite(px as *const _, 4, w as usize * h as usize, f);
    sys::fclose(f);
}

/// Whether the picture about to be shown is one to hash (modern_pix_trace_wanted).
#[no_mangle]
pub unsafe extern "C" fn rs_pix_trace_wanted() -> i32 {
    let p = &mut P;
    if p.every <= 0 {
        if p.every == 0 {
            return 0;
        }
        if !super::table_ok() {
            p.every = 0;
            return 0;
        }
        init();
        if p.every <= 0 {
            return 0;
        }
    }
    let frame = gi(G_EXP_FRAME);
    let epochs = gi(G_EXP_EPOCHS);
    let clears = gi(G_GL_CLEARS) as u32;
    p.cleared = clears != p.clears;
    p.clears = clears;
    if p.line.n != 0 && (frame != p.frame || epochs != p.epoch) {
        flush();
    }
    if gt(G_LOADING_SCREEN) {
        p.line.clear();
        p.load_epoch = epochs;
        p.load_frame = frame;
        return 0;
    }
    if epochs <= 0 || frame <= 0 || (p.last > 0 && frame > p.last) {
        return 0;
    }
    if p.load_frame == frame && p.load_epoch == epochs {
        return 0;
    }
    if frame % p.every != 0 && frame != p.last {
        return 0;
    }
    (epochs != p.epoch || frame != p.frame) as i32
}

/// A buffer for w x h pixels of 4 bytes, or NULL (malloc's, kept).
#[no_mangle]
pub unsafe extern "C" fn rs_pix_trace_buffer(w: i32, h: i32) -> *mut u8 {
    let p = &mut P;
    let need = (w as usize).wrapping_mul(h as usize).wrapping_mul(4);
    if w <= 0 || h <= 0 {
        return core::ptr::null_mut();
    }
    if need > p.cap {
        sys::free(p.pixels as *mut _);
        p.pixels = sys::malloc(need) as *mut u8;
        p.cap = if p.pixels.is_null() { 0 } else { need };
    }
    p.pixels
}

/// The picture as B, G, R, x, rows from the top (bottom_up: from the bottom).
#[no_mangle]
pub unsafe extern "C" fn rs_pix_trace_picture(px: *const u8, w: i32, h: i32, bottom_up: i32, renderer: *const c_char) {
    let p = &mut P;
    let fault = sys::fault();
    let mut cell = [[0u64; PT_COLS]; PT_ROWS];
    let mut all = out::pix_cells(px, w, h, bottom_up != 0, &mut cell);
    if fault == 1 {
        all ^= 1; // planted: a wrong seed of the picture's hash
    }
    if !p.file.is_open() {
        if !p.file.open(p.path.as_ptr() as *const c_char, 1 << 14) {
            let mut lb = Fixed::<512>::new();
            lb.put(b"pix trace (rust writer): cannot write ");
            lb.put(sys::cstr_bytes(p.path.as_ptr() as *const c_char));
            sys::log(&lb);
            p.every = 0;
            return;
        }
        let mut lb = Fixed::<512>::new();
        lb.put(b"pix trace (rust writer): ");
        lb.put(sys::cstr_bytes(p.path.as_ptr() as *const c_char));
        sys::log(&lb);
        p.file.put(b"# pixtrace 1 every ");
        out::d(&mut p.file, p.every as i64);
        p.file.put(b" grid ");
        out::d(&mut p.file, PT_COLS as i64);
        p.file.put(b"x");
        out::d(&mut p.file, PT_ROWS as i64);
        p.file.put(b" renderer ");
        out::cs(&mut p.file, renderer);
        p.file.put(b"\n");
    }
    p.epoch = gi(G_EXP_EPOCHS);
    p.frame = gi(G_EXP_FRAME);
    let l = &mut p.line;
    l.clear();
    l.put(b"P ");
    out::d(l, (p.frame + if fault == 3 { 1 } else { 0 }) as i64);
    l.put(b" ");
    out::d(l, w as i64);
    l.put(b"x");
    out::d(l, h as i64);
    l.put(b" h ");
    out::x(l, all, 16);
    for r in 0..PT_ROWS {
        for c in 0..PT_COLS {
            if fault == 2 && r == PT_ROWS - 1 && c == PT_COLS - 1 {
                continue; // planted: a skipped field
            }
            l.put(b" ");
            out::x(l, out::fold32(cell[r][c]) as u64, 8);
        }
    }
    l.put(b"\n");
    p.odd = false;
    for k in 0..p.nrefs as usize {
        let r = *p.refs.add(k);
        if r.epoch == p.epoch && r.frame == p.frame && r.h != all {
            p.odd = true;
        }
    }
    if p.odd || p.frame == p.save {
        bmp(px, w, h, bottom_up != 0);
    }
}

/// OpenGL: the back buffer of a w x h window, read with OpenGL itself (modern_pix_trace_gl). Under RustTraces=2 the
/// C++ writer has already read it and made the PixTracePlant change, which stays in the buffer: nothing is planted here.
#[no_mangle]
pub unsafe extern "C" fn rs_pix_trace_gl(w: i32, h: i32) {
    use sys::*;
    let p = &mut P;
    if !p.cleared {
        return;
    }
    let px = rs_pix_trace_buffer(w, h);
    if px.is_null() {
        return;
    }
    let dual = crate::glue::rust_traces() == crate::glue::TRACES_BOTH;
    let mut old_align = 0i32;
    let mut old_read = 0i32;
    glGetIntegerv(GL_PACK_ALIGNMENT, &mut old_align);
    glGetIntegerv(GL_READ_BUFFER, &mut old_read);
    glPixelStorei(GL_PACK_ALIGNMENT, 4);
    glReadBuffer(GL_BACK);
    let frame = gi(G_EXP_FRAME);
    if frame == p.plant[0] && !dual {
        let x = p.plant[1];
        let y = h - 1 - p.plant[2];
        let mut v = [0u8; 4];
        let mut old = [0f32; 4];
        let mut bx = [0i32; 4];
        let on = glIsEnabled(GL_SCISSOR_TEST);
        glReadPixels(x, y, 1, 1, GL_RGBA, GL_UNSIGNED_BYTE, v.as_mut_ptr() as *mut _);
        glGetFloatv(GL_COLOR_CLEAR_VALUE, old.as_mut_ptr());
        glGetIntegerv(GL_SCISSOR_BOX, bx.as_mut_ptr());
        glEnable(GL_SCISSOR_TEST);
        glScissor(x, y, 1, 1);
        glClearColor((v[0] ^ 1) as f32 / 255.0, v[1] as f32 / 255.0, v[2] as f32 / 255.0, v[3] as f32 / 255.0);
        glClear(GL_COLOR_BUFFER_BIT);
        glScissor(bx[0], bx[1], bx[2], bx[3]);
        glClearColor(old[0], old[1], old[2], old[3]);
        if on == 0 {
            glDisable(GL_SCISSOR_TEST);
        }
        let mut lb = Fixed::<512>::new();
        lb.put(b"pix trace (rust writer): planted at frame ");
        out::d(&mut lb, frame as i64);
        lb.put(b", pixel ");
        out::d(&mut lb, x as i64);
        lb.put(b" ");
        out::d(&mut lb, p.plant[2] as i64);
        lb.put(b": red ");
        out::d(&mut lb, v[0] as i64);
        lb.put(b" -> ");
        out::d(&mut lb, (v[0] ^ 1) as i64);
        sys::log(&lb);
    }
    glReadPixels(0, 0, w, h, GL_BGRA_EXT, GL_UNSIGNED_BYTE, px as *mut _);
    rs_pix_trace_picture(px, w, h, 1, cs!("gl"));
    let n = (w as usize) * (h as usize);
    let again = if p.odd { malloc(n * 4) as *mut u32 } else { core::ptr::null_mut() };
    if !again.is_null() {
        let mut other = 0i32;
        glReadPixels(0, 0, w, h, GL_BGRA_EXT, GL_UNSIGNED_BYTE, again as *mut _);
        let a = px as *const u32;
        for k in 0..n {
            other += (((again.add(k).read_unaligned()) ^ a.add(k).read_unaligned()) & 0xffffff != 0) as i32;
        }
        free(again as *mut _);
        // _snprintf(pt_line + n, sizeof pt_line - 1 - n, ...): what fits
        let l = &mut p.line;
        l.put(b"# frame ");
        out::d(l, p.frame as i64);
        l.put(b": read again, ");
        out::d(l, other as i64);
        l.put(b" pixels otherwise\n");
    }
    glReadBuffer(old_read as u32);
    glPixelStorei(GL_PACK_ALIGNMENT, old_align);
}
