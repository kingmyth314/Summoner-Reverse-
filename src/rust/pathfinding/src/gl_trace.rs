//! gl_trace: the Rust writer of `[Debug] GlTrace` (round 14 stage 1, 2026-12-22; src/rust/notes/gl_trace.md), the trace half
//! of `modern/gl_shims.cpp`: the `glt_*` functions (what each OpenGL call contributes), the texture numbering, the followed
//! array and unit state, and `gl_trace_frame` (the per-frame line). Define `RUST_GL_TRACE`.
//!
//! The C++ writer stays whole as the reference. `[Debug] RustTraces` (helper_a's switch) picks the writer: 0 the C++ (the
//! default), 1 this one, 2 both, each from the same calls, this one into the same file name with `.rs` before the
//! extension. The C++ shims call `rs_gl_trace_<entry>` after their own record, for every call that reaches OpenGL (never in
//! a check-mode replay, whose calls are not made and whose state is a copy: the C++ log skips those too).
//!
//! Not here (stage 2 or the switch): the check-mode recorder (`gls_*`), the forwarding shims, and the CRT's FILE (the file
//! is written through the C runtime's `fopen("w")` / `fwrite`, so the text-mode line ends are the C++ writer's). Numbers
//! are printed here, `%.9g` and `%g` included (`fmt_g`, checked against the CRT's `_snprintf` by
//! tools/rust-gl_trace-difftest.mjs).
//!
//! `[Debug] RustGlTraceFault=1..3` (test only, the Rust writer only): 1 a wrong seed of the pixel hash of uploads, 2 the
//! fog colour's alpha left out, 3 the frame number of the F lines one too high.
#![allow(non_upper_case_globals, non_snake_case, static_mut_refs, clashing_extern_declarations, dead_code)]

use core::ffi::{c_char, c_int, c_void};
use core::fmt::Write;

// ---- the C++ and the C runtime -----------------------------------------------------------------------------------------
// Round 15: the --retire build has no rust_gl_trace.cpp; the host's names and the counters directly.
#[cfg(feature = "retired_gl_trace")]
use crate::host_api::{dir as gl_trace_rs_dir, host as gl_trace_rs_host, ini_int as gl_trace_rs_ini_int, ini_str as gl_trace_rs_ini_str, log as gl_trace_rs_log};
#[cfg(feature = "retired_gl_trace")]
extern "C" {
    static exp_repro_frame: c_int;
    static exp_repro_epochs: c_int;
}
#[cfg(feature = "retired_gl_trace")]
unsafe fn gl_trace_rs_frame() -> c_int {
    exp_repro_frame
}
#[cfg(feature = "retired_gl_trace")]
unsafe fn gl_trace_rs_epochs() -> c_int {
    exp_repro_epochs
}
#[cfg(not(feature = "retired_gl_trace"))]
extern "C" {
    // modern/rust_gl_trace.cpp: experimental/repro's frame (since the epoch) and epochs (0: none yet); the host's
    // settings and log (C++ names)
    fn gl_trace_rs_frame() -> c_int;
    fn gl_trace_rs_epochs() -> c_int;
    fn gl_trace_rs_host() -> c_int;
    fn gl_trace_rs_ini_int(sec: *const c_char, key: *const c_char, def: c_int) -> c_int;
    fn gl_trace_rs_ini_str(sec: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, size: c_int);
    fn gl_trace_rs_dir() -> *const c_char;
    fn gl_trace_rs_log(s: *const c_char);
}
extern "C" {
    fn fopen(name: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fwrite(p: *const c_void, size: usize, n: usize, f: *mut c_void) -> usize;
    fn fflush(f: *mut c_void) -> c_int;
    fn setvbuf(f: *mut c_void, buf: *mut c_char, mode: c_int, size: usize) -> c_int;
    fn realloc(p: *mut c_void, n: usize) -> *mut c_void;
    fn abort() -> !;
}
#[link(name = "kernel32")]
extern "system" {
    fn CreateDirectoryA(name: *const c_char, sa: *mut c_void) -> i32;
}

macro_rules! cs {
    ($s:literal) => {
        concat!($s, "\0").as_ptr() as *const c_char
    };
}

// ---- OpenGL constants (gl_min.h) ----------------------------------------------------------------------------------------
const GL_FLOAT: u32 = 0x1406;
const GL_UNSIGNED_BYTE: u32 = 0x1401;
const GL_UNSIGNED_SHORT: u32 = 0x1403;
const GL_RGB: u32 = 0x1907;
const GL_TEXTURE_2D: u32 = 0x0DE1;
const GL_VERTEX_ARRAY: u32 = 0x8074;
const GL_COLOR_ARRAY: u32 = 0x8076;
const GL_TEXTURE_COORD_ARRAY: u32 = 0x8078;
const GL_FOG_COLOR: u32 = 0x0B66;
const GL_UNPACK_ALIGNMENT: u32 = 0x0CF5;
const GL_TEXTURE0_ARB: u32 = 0x84C0;

const H0: u64 = 1469598103934665603;
const PRIME: u64 = 1099511628211;
const UNITS: usize = 2;
const MAX_PATH: usize = 260;

// The kinds, in the C++'s order (glt_kind).
const T_STATE: usize = 0;
const T_MATRIX: usize = 1;
const T_TEXPARAM: usize = 2;
const T_BIND: usize = 3;
const T_UPLOAD: usize = 4;
const T_DELETE: usize = 5;
const T_POINTER: usize = 6;
const T_DRAW: usize = 7;
const T_IMMEDIATE: usize = 8;
const T_CLEAR: usize = 9;
const T_QUERY: usize = 10;
const T_COUNT: usize = 11;
const NAMES: [&str; T_COUNT] =
    ["state", "matrix", "texparam", "bind", "upload", "delete", "pointer", "draw", "immediate", "clear", "query"];

#[derive(Clone, Copy)]
struct Arr {
    on: bool,
    size: i32,
    ty: u32,
    stride: i32,
    p: *const u8,
}
const ARR0: Arr = Arr { on: false, size: 0, ty: 0, stride: 0, p: core::ptr::null() };

#[repr(C)]
#[derive(Clone, Copy)]
struct Tex {
    content: u64,
    id: i32,
    epoch: i32,
}

const DET: usize = 512;

struct Glt {
    on: bool,
    fault: i32,
    file: *mut c_void,
    last: i32,
    dump_from: i32,
    dump_to: i32,
    epoch_seen: i32,
    frame_h: u64,
    call_h: u64,
    kind_h: [u64; T_COUNT],
    calls: i32,
    kind_n: [i32; T_COUNT],
    rec: bool,
    dumping: bool,
    det: [u8; DET],
    detn: usize,
    // the followed state (the C++'s gls_real)
    vertex: Arr,
    color: Arr,
    tc: [Arr; UNITS],
    tex2d: [bool; UNITS],
    bound: [u32; UNITS],
    unit: usize,
    client_unit: usize,
    unpack: i32,
    // the textures by OpenGL name (C memory, as the C++: never the game's pools)
    textures: *mut Tex,
    textures_n: u32,
    next_id: i32,
    id_epoch: i32,
}

static mut G: Glt = Glt {
    on: false,
    fault: 0,
    file: core::ptr::null_mut(),
    last: 0,
    dump_from: -1,
    dump_to: -1,
    epoch_seen: 0,
    frame_h: H0,
    call_h: H0,
    kind_h: [H0; T_COUNT],
    calls: 0,
    kind_n: [0; T_COUNT],
    rec: false,
    dumping: false,
    det: [0; DET],
    detn: 0,
    vertex: ARR0,
    color: ARR0,
    tc: [ARR0; UNITS],
    tex2d: [false; UNITS],
    bound: [0; UNITS],
    unit: 0,
    client_unit: 0,
    unpack: 4,
    textures: core::ptr::null_mut(),
    textures_n: 0,
    next_id: 0,
    id_epoch: -1,
};

#[inline]
fn frame() -> i32 {
    unsafe { gl_trace_rs_frame() }
}
#[inline]
fn epochs() -> i32 {
    unsafe { gl_trace_rs_epochs() }
}

// ---- text ---------------------------------------------------------------------------------------------------------------
/// A fixed buffer; what does not fit is cut (never reached by the lines written here).
pub struct Buf<const N: usize> {
    pub b: [u8; N],
    pub n: usize,
}
impl<const N: usize> Buf<N> {
    pub const fn new() -> Self {
        Buf { b: [0; N], n: 0 }
    }
    pub fn s(&mut self, s: &[u8]) -> &mut Self {
        for &c in s {
            if self.n < N {
                self.b[self.n] = c;
                self.n += 1;
            }
        }
        self
    }
    pub fn c(&mut self, c: u8) -> &mut Self {
        self.s(&[c])
    }
    /// `%d`
    pub fn d(&mut self, v: i32) -> &mut Self {
        if v < 0 {
            self.c(b'-');
        }
        self.u(v.unsigned_abs() as u64)
    }
    pub fn u(&mut self, mut v: u64) -> &mut Self {
        let mut t = [0u8; 20];
        let mut k = 20;
        loop {
            k -= 1;
            t[k] = b'0' + (v % 10) as u8;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        self.s(&t[k..])
    }
    /// `%x` (an int: as unsigned 32 bits), `%08x`, `%016llx`: lower case, at least `width` digits with zeros.
    pub fn x(&mut self, v: u64, width: usize) -> &mut Self {
        let mut t = [0u8; 16];
        let mut k = 16;
        let mut v = v;
        loop {
            k -= 1;
            t[k] = b"0123456789abcdef"[(v & 15) as usize];
            v >>= 4;
            if v == 0 {
                break;
            }
        }
        while 16 - k < width {
            k -= 1;
            t[k] = b'0';
        }
        self.s(&t[k..])
    }
    pub fn xi(&mut self, v: i32) -> &mut Self {
        self.x(v as u32 as u64, 0)
    }
    /// `%.<prec>g` of a double, as the C runtime prints it.
    pub fn g(&mut self, v: f64, prec: usize) -> &mut Self {
        fmt_g(self, v, prec);
        self
    }
    pub fn bytes(&self) -> &[u8] {
        &self.b[..self.n]
    }
}
impl<const N: usize> Write for Buf<N> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.s(s.as_bytes());
        Ok(())
    }
}

/// `%.<prec>g` as the UCRT prints it (C99 rules; NaN as `nan`, `-nan(ind)` or `nan(snan)`, infinity as `inf`). The digits
/// come from core's exact formatting (correctly rounded, ties to even, as the UCRT).
pub fn fmt_g<const N: usize>(out: &mut Buf<N>, v: f64, prec: usize) {
    let p = if prec == 0 { 1 } else { prec };
    let bits = v.to_bits();
    let neg = bits >> 63 != 0;
    if v.is_nan() {
        if neg {
            out.c(b'-');
        }
        let quiet = bits & (1u64 << 51) != 0;
        let payload = bits & ((1u64 << 51) - 1);
        if !quiet {
            out.s(b"nan(snan)");
        } else if neg && payload == 0 {
            out.s(b"nan(ind)");
        } else {
            out.s(b"nan");
        }
        return;
    }
    if neg {
        out.c(b'-');
    }
    let a = f64::from_bits(bits & !(1u64 << 63));
    if a.is_infinite() {
        out.s(b"inf");
        return;
    }
    // The exponent of the value rounded to p digits (style e with precision p - 1).
    let mut e: Buf<64> = Buf::new();
    let _ = write!(e, "{:.*e}", p - 1, a);
    let eb = e.bytes();
    let at = eb.iter().position(|&c| c == b'e').unwrap_or(eb.len());
    let mut x: i32 = 0;
    let mut neg_x = false;
    for &c in &eb[(at + 1).min(eb.len())..] {
        if c == b'-' {
            neg_x = true;
        } else {
            x = x * 10 + (c - b'0') as i32;
        }
    }
    if neg_x {
        x = -x;
    }
    if (p as i32) > x && x >= -4 {
        let mut f: Buf<400> = Buf::new();
        let _ = write!(f, "{:.*}", (p as i32 - 1 - x) as usize, a);
        out.s(strip(f.bytes()));
    } else {
        out.s(strip(&eb[..at]));
        out.c(b'e').c(if x < 0 { b'-' } else { b'+' });
        let ax = x.unsigned_abs();
        if ax < 10 {
            out.c(b'0');
        }
        out.u(ax as u64);
    }
}
/// The trailing zeros of a fraction, and its point if nothing is left after it.
fn strip(s: &[u8]) -> &[u8] {
    if !s.contains(&b'.') {
        return s;
    }
    let mut n = s.len();
    while n > 0 && s[n - 1] == b'0' {
        n -= 1;
    }
    if n > 0 && s[n - 1] == b'.' {
        n -= 1;
    }
    &s[..n]
}

// ---- hashing ------------------------------------------------------------------------------------------------------------
#[inline]
unsafe fn h_bytes(h: &mut u64, p: *const u8, n: usize) {
    let mut b = p;
    let mut n = n;
    while n >= 8 {
        let w = core::ptr::read_unaligned(b as *const u64);
        *h = (*h ^ w).wrapping_mul(PRIME);
        *h ^= *h >> 29;
        n -= 8;
        b = b.add(8);
    }
    while n > 0 {
        *h = (*h ^ *b as u64).wrapping_mul(PRIME);
        n -= 1;
        b = b.add(1);
    }
}
#[inline]
fn h_slice(h: &mut u64, s: &[u8]) {
    unsafe { h_bytes(h, s.as_ptr(), s.len()) }
}

// The log's half of the C++'s c_* helpers (c_rec and c_shown are the recorder's).
#[inline]
unsafe fn c_log(s: &[u8]) {
    if G.rec {
        h_slice(&mut G.call_h, s);
    }
}
#[inline]
unsafe fn c_i(v: i32) {
    c_log(&v.to_le_bytes());
}

/// A piece of the C line: as the C++'s det with `_vsnprintf` into 512 bytes (what does not fit is cut at 511).
unsafe fn det_put(piece: &[u8]) {
    if !G.dumping || G.detn >= DET - 1 {
        return;
    }
    let room = DET - 1 - G.detn;
    let k = piece.len().min(room);
    G.det[G.detn..G.detn + k].copy_from_slice(&piece[..k]);
    G.detn += k;
    G.det[G.detn] = 0;
}
macro_rules! det {
    (|$b:ident| $body:expr) => {
        if G.dumping {
            let mut $b: Buf<256> = Buf::new();
            $body;
            det_put($b.bytes());
        }
    };
}

// ---- the file -----------------------------------------------------------------------------------------------------------
unsafe fn put(b: &[u8]) {
    if !G.file.is_null() && !b.is_empty() {
        fwrite(b.as_ptr() as *const c_void, 1, b.len(), G.file);
    }
}

fn frame_reset() {
    unsafe {
        G.frame_h = H0;
        G.calls = 0;
        G.kind_n = [0; T_COUNT];
        G.kind_h = [H0; T_COUNT];
    }
}

fn window() -> bool {
    unsafe { epochs() > 0 && !(G.last > 0 && frame() > G.last) }
}

unsafe fn log_line(b: &[u8]) {
    let mut l = [0u8; 600];
    let n = b.len().min(l.len() - 1);
    l[..n].copy_from_slice(&b[..n]);
    gl_trace_rs_log(l.as_ptr() as *const c_char);
}

unsafe fn cstr_len(p: *const u8, cap: usize) -> usize {
    let mut n = 0;
    while n < cap && *p.add(n) != 0 {
        n += 1;
    }
    n
}

/// The log is on (round 15: host_gl.rs's test before each `rs_gl_trace_<entry>`; the game thread's, as every call here).
#[inline]
pub fn on() -> bool {
    unsafe { G.on }
}

/// Opens the Rust writer's file (the C++'s glt_init). `dual`: the C++ writer writes too, so this one's file name gets
/// `.rs` before its extension. Returns 1 when the log is on.
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_init(dual: c_int) -> c_int {
    G.on = false;
    if gl_trace_rs_host() == 0 || gl_trace_rs_ini_int(cs!("Debug"), cs!("GlTrace"), 0) == 0 {
        return 0;
    }
    G.last = gl_trace_rs_ini_int(cs!("Debug"), cs!("GlTraceLast"), gl_trace_rs_ini_int(cs!("Debug"), cs!("StateTraceLast"), 0));
    G.dump_from = gl_trace_rs_ini_int(cs!("Debug"), cs!("GlTraceDumpFrom"), -1);
    G.dump_to = gl_trace_rs_ini_int(cs!("Debug"), cs!("GlTraceDumpTo"), -1);
    G.fault = gl_trace_rs_ini_int(cs!("Debug"), cs!("RustGlTraceFault"), 0);
    let mut name = [0u8; MAX_PATH];
    gl_trace_rs_ini_str(cs!("Debug"), cs!("GlTraceFile"), cs!("agent\\gltrace.txt"), name.as_mut_ptr() as *mut c_char,
                        MAX_PATH as c_int);
    name[MAX_PATH - 1] = 0;
    let nn = cstr_len(name.as_ptr(), MAX_PATH);
    let dirp = gl_trace_rs_dir() as *const u8;
    let dir = core::slice::from_raw_parts(dirp, cstr_len(dirp, 4096));
    let mut path: Buf<{ MAX_PATH * 2 }> = Buf::new();
    if nn >= 2 && name[1] == b':' {
        path.s(&name[..nn]);
    } else {
        let mut d: Buf<{ MAX_PATH * 2 }> = Buf::new();
        d.s(dir).s(b"\\agent");
        d.n = d.n.min(MAX_PATH - 1);
        d.c(0);
        CreateDirectoryA(d.b.as_ptr() as *const c_char, core::ptr::null_mut());
        path.s(dir).c(b'\\').s(&name[..nn]);
    }
    path.n = path.n.min(MAX_PATH - 1); // the C++'s _snprintf into MAX_PATH
    if dual != 0 {
        // ".rs" before the extension (glue.rs, as host.cpp's modern_rust_trace_path)
        let mut q: Buf<{ MAX_PATH * 2 }> = Buf::new();
        q.n = crate::glue::trace_path_rs(path.bytes(), &mut q.b).unwrap_or(0);
        path = q;
    }
    path.c(0);
    G.file = fopen(path.b.as_ptr() as *const c_char, cs!("w"));
    let shown = &path.b[..path.n - 1];
    if G.file.is_null() {
        let mut l: Buf<600> = Buf::new();
        l.s(b"gl trace (Rust): cannot write ").s(shown);
        log_line(l.bytes());
        return 0;
    }
    setvbuf(G.file, core::ptr::null_mut(), 0 /* _IOFBF */, 1 << 20);
    put(b"# gltrace 1\n");
    let mut l: Buf<600> = Buf::new();
    l.s(b"gl trace (Rust): ").s(shown);
    log_line(l.bytes());
    frame_reset();
    G.on = true;
    1
}

// ---- one call -----------------------------------------------------------------------------------------------------------
unsafe fn begin(name: &str) {
    G.rec = G.on && window();
    let f = frame();
    G.dumping = G.rec && f >= G.dump_from && f <= G.dump_to;
    G.call_h = H0;
    G.detn = 0;
    G.det[0] = 0;
    c_log(name.as_bytes());
    det!(|b| b.c(b' ').s(name.as_bytes()));
}

unsafe fn end(kind: usize) {
    if !G.rec {
        return;
    }
    let ch = G.call_h.to_le_bytes();
    h_slice(&mut G.frame_h, &ch);
    h_slice(&mut G.kind_h[kind], &ch);
    G.kind_n[kind] += 1;
    if G.dumping {
        let mut l: Buf<700> = Buf::new();
        l.s(b"C ").d(frame()).c(b' ').d(G.calls).c(b' ').s(NAMES[kind].as_bytes()).c(b' ').x(G.call_h, 16);
        l.s(&G.det[..G.detn]).c(b'\n');
        put(l.bytes());
    }
    G.calls += 1;
}

unsafe fn ints(name: &str, kind: usize, v: &[i32]) {
    begin(name);
    for &x in v {
        c_i(x);
        det!(|b| b.c(b' ').xi(x));
    }
    end(kind);
}

unsafe fn reals(name: &str, kind: usize, pname: i32, v: &[f64]) {
    begin(name);
    c_i(pname);
    for &x in v {
        let bits: u64 = if x != x { 0x7ff8000000000000 } else { x.to_bits() }; // every NaN alike
        c_log(&bits.to_le_bytes());
    }
    det!(|b| b.c(b' ').xi(pname));
    for &x in v {
        det!(|b| b.c(b' ').g(x, 9));
    }
    end(kind);
}

/// The texture an OpenGL name stands for; its number is given at the first bind of an epoch.
unsafe fn tex(name: u32) -> *mut Tex {
    if name >= G.textures_n {
        let n = (name.wrapping_add(1024)) & !1023u32;
        let p = realloc(G.textures as *mut c_void, n as usize * core::mem::size_of::<Tex>()) as *mut Tex;
        if p.is_null() {
            abort();
        }
        for k in G.textures_n..n {
            *p.add(k as usize) = Tex { content: 0, id: 0, epoch: 0 };
        }
        G.textures = p;
        G.textures_n = n;
    }
    let t = &mut *G.textures.add(name as usize);
    let ep = epochs();
    if t.id == 0 || t.epoch != ep {
        if G.id_epoch != ep {
            G.id_epoch = ep;
            G.next_id = 0;
        }
        t.epoch = ep;
        G.next_id += 1;
        t.id = G.next_id;
    }
    t
}

fn type_size(ty: u32) -> usize {
    if ty == GL_FLOAT {
        4
    } else if ty == GL_UNSIGNED_BYTE {
        1
    } else {
        2
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn upload(name: &str, level: i32, internal: i32, x: i32, y: i32, w: i32, h: i32, format: u32, ty: u32,
                 pixels: *const c_void) {
    begin(name);
    let v: [i32; 8] = [level, internal, x, y, w, h, format as i32, ty as i32];
    let px: usize = if ty == GL_UNSIGNED_BYTE { if format == GL_RGB { 3 } else { 4 } } else { 2 };
    let row = (w as isize as usize).wrapping_mul(px);
    let un = G.unpack as isize as usize;
    let stride = (row.wrapping_add(un).wrapping_sub(1)) / un * un;
    let mut ph = if G.fault == 1 { H0 ^ 1 } else { H0 };
    let mut vb = [0u8; 32];
    for k in 0..8 {
        vb[k * 4..k * 4 + 4].copy_from_slice(&v[k].to_le_bytes());
    }
    h_slice(&mut ph, &vb);
    if !pixels.is_null() {
        let mut r = 0;
        while r < h {
            h_bytes(&mut ph, (pixels as *const u8).wrapping_add((r as isize as usize).wrapping_mul(stride)), row);
            r += 1;
        }
    }
    let t = &mut *tex(G.bound[G.unit]);
    if level == 0 && x == 0 && y == 0 {
        t.content = H0; // the content: every upload since level 0's last one
    }
    h_slice(&mut t.content, &ph.to_le_bytes());
    c_log(&t.id.to_le_bytes());
    c_log(&ph.to_le_bytes());
    let id = t.id;
    det!(|b| {
        b.s(b" tex ").d(id).s(b" level ").d(level).s(b" internal ").xi(internal).c(b' ').d(w).c(b'x').d(h);
        b.s(b" format ").xi(format as i32).s(b" type ").xi(ty as i32).s(b" pixels ").x(ph, 16)
    });
    end(T_UPLOAD);
}

/// The arrays a draw reads, each hashed over the vertices in the order they are read.
unsafe fn draw_arrays(count: i32, first: i32, idx: *const u16) {
    let labels: [&[u8]; 2 + UNITS] = [b"v", b"c", b"t0", b"t1"];
    for k in 0..2 + UNITS {
        let a = match k {
            0 => G.vertex,
            1 => G.color,
            _ => G.tc[k - 2],
        };
        if !a.on || a.p.is_null() || (k >= 2 && !G.tex2d[k - 2]) {
            continue;
        }
        let el = (a.size as isize as usize).wrapping_mul(type_size(a.ty));
        let stride = if a.stride != 0 { a.stride as isize as usize } else { el };
        let mut h = H0;
        let mut i = 0;
        while i < count {
            let n: i32 = if idx.is_null() { first.wrapping_add(i) } else { *idx.add(i as usize) as i32 };
            let mut p = a.p.wrapping_add((n as isize as usize).wrapping_mul(stride));
            let mut f = [0u32; 4];
            if a.ty == GL_FLOAT && el <= 16 {
                // every NaN alike
                core::ptr::copy_nonoverlapping(p, f.as_mut_ptr() as *mut u8, el);
                let mut c = 0;
                while c < a.size {
                    if (f[c as usize] & 0x7fffffff) > 0x7f800000 {
                        f[c as usize] = 0x7fc00000;
                    }
                    c += 1;
                }
                p = f.as_ptr() as *const u8;
            }
            h_bytes(&mut h, p, el);
            i += 1;
        }
        c_log(&(k as i32).to_le_bytes());
        c_log(&h.to_le_bytes());
        det!(|b| b.c(b' ').s(labels[k]).c(b':').x((h ^ (h >> 32)) & 0xffff_ffff, 8));
        if k == 0 && count > 0 && a.ty == GL_FLOAT && G.dumping {
            let n: i32 = if idx.is_null() { first } else { *idx as i32 };
            let fp = a.p.wrapping_add((n as isize as usize).wrapping_mul(stride)) as *const f32;
            let (f0, f1, f2) = (fp.read_unaligned(), fp.add(1).read_unaligned(), fp.add(2).read_unaligned());
            det!(|b| {
                b.s(b" (").g(f0 as f64, 6).c(b',').g(f1 as f64, 6).c(b',').g(f2 as f64, 6).c(b')')
            });
        }
    }
    for u in 0..UNITS {
        if G.tex2d[u] {
            if !G.rec {
                continue;
            }
            let t = &*tex(G.bound[u]);
            c_log(&t.content.to_le_bytes());
            let (id, c) = (t.id, t.content);
            det!(|b| b.s(b" tex").d(u as i32).c(b' ').d(id).c(b':').x((c ^ (c >> 32)) & 0xffff_ffff, 8));
        }
    }
}

// ---- one export per entry point (the C++'s glt_<name>), called before the call ------------------------------------------
type GLenum = u32;
type GLint = i32;
type GLsizei = i32;
type GLuint = u32;

#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glAlphaFunc(func: GLenum, r: f32) {
    reals("AlphaFunc", T_STATE, func as i32, &[r as f64]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glArrayElement(i: GLint) {
    begin("ArrayElement");
    if G.rec {
        draw_arrays(1, i, core::ptr::null());
    }
    end(T_IMMEDIATE);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glBegin(mode: GLenum) {
    ints("Begin", T_IMMEDIATE, &[mode as i32]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glBindTexture(_target: GLenum, texture: GLuint) {
    G.bound[G.unit] = texture;
    begin("BindTexture");
    if !G.rec {
        return;
    }
    c_i(G.unit as i32);
    // numbered by the binds of the recorded frames only
    let id = (*tex(texture)).id;
    c_log(&id.to_le_bytes());
    let unit = G.unit as i32;
    det!(|b| b.c(b' ').xi(unit).c(b' ').xi(id));
    end(T_BIND);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glBlendFunc(s: GLenum, d: GLenum) {
    ints("BlendFunc", T_STATE, &[s as i32, d as i32]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glClear(mask: u32) {
    ints("Clear", T_CLEAR, &[mask as i32]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glClearDepth(depth: f64) {
    reals("ClearDepth", T_STATE, 0, &[depth]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glColor4ub(r: u8, g: u8, b: u8, a: u8) {
    ints("Color4ub", T_IMMEDIATE, &[r as i32, g as i32, b as i32, a as i32]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glColor4ubv(v: *const u8) {
    ints("Color4ubv", T_IMMEDIATE, &[*v as i32, *v.add(1) as i32, *v.add(2) as i32, *v.add(3) as i32]);
}
unsafe fn pointer(name: &str, which: usize, unit: usize, size: GLint, ty: GLenum, stride: GLsizei, p: *const c_void) {
    let a = match which {
        0 => &mut G.vertex,
        1 => &mut G.color,
        _ => &mut G.tc[unit],
    };
    a.size = size;
    a.ty = ty;
    a.stride = stride;
    a.p = p as *const u8;
    ints(name, T_POINTER, &[unit as i32, size, ty as i32, stride]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glColorPointer(size: GLint, ty: GLenum, stride: GLsizei, p: *const c_void) {
    pointer("ColorPointer", 1, 0, size, ty, stride, p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glVertexPointer(size: GLint, ty: GLenum, stride: GLsizei, p: *const c_void) {
    pointer("VertexPointer", 0, 0, size, ty, stride, p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glTexCoordPointer(size: GLint, ty: GLenum, stride: GLsizei, p: *const c_void) {
    pointer("TexCoordPointer", 2, G.client_unit, size, ty, stride, p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glCullFace(mode: GLenum) {
    ints("CullFace", T_STATE, &[mode as i32]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glDeleteTextures(n: GLsizei, textures: *const GLuint) {
    let mut k = 0;
    while k < n {
        let name = *textures.add(k as usize);
        let t: *mut Tex = if name < G.textures_n { G.textures.add(name as usize) } else { core::ptr::null_mut() };
        let id = if !t.is_null() && (*t).epoch == epochs() { (*t).id } else { 0 }; // 0: not bound since the epoch
        begin("DeleteTextures");
        c_log(&id.to_le_bytes());
        det!(|b| b.c(b' ').xi(id));
        end(T_DELETE);
        if !t.is_null() {
            *t = Tex { content: 0, id: 0, epoch: 0 };
        }
        k += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glDepthFunc(func: GLenum) {
    ints("DepthFunc", T_STATE, &[func as i32]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glDepthMask(flag: u8) {
    ints("DepthMask", T_STATE, &[flag as i32]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glDepthRange(n: f64, f: f64) {
    reals("DepthRange", T_STATE, 0, &[n, f]);
}
unsafe fn enable(name: &str, cap: GLenum, on: bool) {
    if cap == GL_TEXTURE_2D {
        G.tex2d[G.unit] = on;
    }
    ints(name, T_STATE, &[cap as i32, if cap == GL_TEXTURE_2D { G.unit as i32 } else { 0 }]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glDisable(cap: GLenum) {
    enable("Disable", cap, false);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glEnable(cap: GLenum) {
    enable("Enable", cap, true);
}
unsafe fn client_state(name: &str, array: GLenum, on: bool) {
    if array == GL_VERTEX_ARRAY {
        G.vertex.on = on;
    } else if array == GL_COLOR_ARRAY {
        G.color.on = on;
    } else if array == GL_TEXTURE_COORD_ARRAY {
        G.tc[G.client_unit].on = on;
    }
    ints(name, T_STATE, &[array as i32, G.client_unit as i32]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glDisableClientState(array: GLenum) {
    client_state("DisableClientState", array, false);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glEnableClientState(array: GLenum) {
    client_state("EnableClientState", array, true);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glDrawArrays(mode: GLenum, first: GLint, count: GLsizei) {
    begin("DrawArrays");
    c_i(mode as i32);
    c_i(first);
    c_i(count);
    det!(|b| b.s(b" mode ").xi(mode as i32).s(b" first ").d(first).s(b" count ").d(count));
    if G.rec {
        draw_arrays(count, first, core::ptr::null());
    }
    end(T_DRAW);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glDrawElements(mode: GLenum, count: GLsizei, ty: GLenum, indices: *const c_void) {
    begin("DrawElements");
    c_i(mode as i32);
    c_i(count);
    c_i(ty as i32);
    det!(|b| b.s(b" mode ").xi(mode as i32).s(b" count ").d(count));
    if G.rec && ty == GL_UNSIGNED_SHORT && !indices.is_null() && count > 0 {
        let mut h = H0;
        h_bytes(&mut h, indices as *const u8, (count as usize) * 2);
        c_log(&h.to_le_bytes());
        det!(|b| b.s(b" idx:").x((h ^ (h >> 32)) & 0xffff_ffff, 8));
        draw_arrays(count, 0, indices as *const u16);
    }
    end(T_DRAW);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glEnd() {
    ints("End", T_IMMEDIATE, &[]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glFinish() {
    ints("Finish", T_QUERY, &[]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glFogf(pname: GLenum, param: f32) {
    reals("Fogf", T_STATE, pname as i32, &[param as f64]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glFogfv(pname: GLenum, p: *const f32) {
    let mut v = [*p as f64, 0.0, 0.0, 0.0];
    let n = if pname == GL_FOG_COLOR { if G.fault == 2 { 3 } else { 4 } } else { 1 };
    for k in 1..n {
        v[k] = *p.add(k) as f64;
    }
    reals("Fogfv", T_STATE, pname as i32, &v[..n]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glFogi(pname: GLenum, param: GLint) {
    ints("Fogi", T_STATE, &[pname as i32, param]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glGetIntegerv(pname: GLenum, _out: *mut GLint) {
    ints("GetIntegerv", T_QUERY, &[pname as i32]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glGetString(name: GLenum) {
    ints("GetString", T_QUERY, &[name as i32]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glHint(target: GLenum, mode: GLenum) {
    ints("Hint", T_STATE, &[target as i32, mode as i32]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glLoadIdentity() {
    ints("LoadIdentity", T_MATRIX, &[]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glMatrixMode(mode: GLenum) {
    ints("MatrixMode", T_MATRIX, &[mode as i32]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glOrtho(l: f64, r: f64, b: f64, t: f64, n: f64, f: f64) {
    reals("Ortho", T_MATRIX, 0, &[l, r, b, t, n, f]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glPixelStorei(pname: GLenum, param: GLint) {
    if pname == GL_UNPACK_ALIGNMENT && param > 0 {
        G.unpack = param;
    }
    ints("PixelStorei", T_STATE, &[pname as i32, param]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glPushMatrix() {
    ints("PushMatrix", T_MATRIX, &[]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glReadBuffer(mode: GLenum) {
    ints("ReadBuffer", T_QUERY, &[mode as i32]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glReadPixels(x: GLint, y: GLint, w: GLsizei, h: GLsizei, format: GLenum, ty: GLenum,
                                                  _out: *mut c_void) {
    ints("ReadPixels", T_QUERY, &[x, y, w, h, format as i32, ty as i32]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glRecti(x1: GLint, y1: GLint, x2: GLint, y2: GLint) {
    ints("Recti", T_IMMEDIATE, &[x1, y1, x2, y2]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glTexEnvi(target: GLenum, pname: GLenum, param: GLint) {
    ints("TexEnvi", T_TEXPARAM, &[G.unit as i32, target as i32, pname as i32, param]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glTexImage2D(_target: GLenum, level: GLint, internal: GLint, w: GLsizei, h: GLsizei,
                                                  _border: GLint, format: GLenum, ty: GLenum, pixels: *const c_void) {
    upload("TexImage2D", level, internal, 0, 0, w, h, format, ty, pixels);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glTexSubImage2D(_target: GLenum, level: GLint, x: GLint, y: GLint, w: GLsizei, h: GLsizei,
                                                     format: GLenum, ty: GLenum, pixels: *const c_void) {
    upload("TexSubImage2D", level, 0, x, y, w, h, format, ty, pixels);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glTexParameteri(target: GLenum, pname: GLenum, param: GLint) {
    ints("TexParameteri", T_TEXPARAM, &[G.unit as i32, target as i32, pname as i32, param]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glVertex2i(x: GLint, y: GLint) {
    ints("Vertex2i", T_IMMEDIATE, &[x, y]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glVertex3f(x: f32, y: f32, z: f32) {
    reals("Vertex3f", T_IMMEDIATE, 0, &[x as f64, y as f64, z as f64]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_glViewport(x: GLint, y: GLint, w: GLsizei, h: GLsizei) {
    ints("Viewport", T_MATRIX, &[x, y, w, h]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_gl_active_texture_arb(unit: GLenum) {
    G.unit = (unit.wrapping_sub(GL_TEXTURE0_ARB) as i32 & (UNITS as i32 - 1)) as usize;
    ints("ActiveTexture", T_STATE, &[unit as i32]);
}
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_gl_client_active_texture_arb(unit: GLenum) {
    G.client_unit = (unit.wrapping_sub(GL_TEXTURE0_ARB) as i32 & (UNITS as i32 - 1)) as usize;
    ints("ClientActiveTexture", T_STATE, &[unit as i32]);
}

/// Once per game frame (the C++'s gl_trace_frame, after the C++ writer's line).
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_frame() {
    if !G.on {
        return;
    }
    if window() {
        let ep = epochs();
        let mut l: Buf<512> = Buf::new();
        if ep != G.epoch_seen {
            G.epoch_seen = ep;
            l.s(b"E ").d(ep).c(b'\n');
        }
        let f = if G.fault == 3 { frame() + 1 } else { frame() };
        l.s(b"F ").d(f).s(b" h ").x(G.frame_h, 16).s(b" n ").d(G.calls);
        for k in 0..T_COUNT {
            if G.kind_n[k] != 0 {
                let h = G.kind_h[k];
                l.s(b" | ").s(NAMES[k].as_bytes()).c(b' ').d(G.kind_n[k]).c(b' ').x((h ^ (h >> 32)) & 0xffff_ffff, 8);
            }
        }
        l.c(b'\n');
        put(l.bytes());
        fflush(G.file); // every frame: the run may end by the process being stopped
    }
    frame_reset();
}
