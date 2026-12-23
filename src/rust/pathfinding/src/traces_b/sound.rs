//! modern/sound_trace.cpp's writer in Rust ([Debug] SoundTrace; format there and in docs/tools.md). The C++ wrappers
//! stay the hooks: each logged call hands this side its name, its arguments and its result through `rs_tb_snd_*`
//! (the C++'s `sl_call` methods, one export per kind). This side decides by itself whether it writes (its own key
//! reading, thread test, epoch and frame limits), keeps its own depth and open line, and prints every number itself.
//!
//! Faults: 1 the FNV seed of `bytes` + 1; 2 the float arguments of the snd_play* calls left out; 3 the frame on every
//! line + 1.
use super::fmt::{self, Buf};
use super::layout as L;
use super::sys::*;
use super::{fault, layout_ok, log, mode, trace_path, Out};
use core::ffi::{c_char, c_int, c_void};
use core::sync::atomic::{AtomicI32, Ordering};

extern "C" {
    static exp_repro_frame: c_int;
    static exp_repro_epochs: c_int;
}

static mut ON: c_int = -1;
static mut OUT: Out = Out::none();
static mut THREAD: u32 = 0;
static mut LAST: c_int = 0;
static mut BEFORE_EPOCH: c_int = 0;
static mut EPOCH_SEEN: c_int = -1;
static mut DEPTH: c_int = 0;
static mut OPEN: bool = false;
static OTHER: AtomicI32 = AtomicI32::new(0);

/// The logged calls open on the game thread (their depth; `play` is a snd_play* call, for fault 2).
#[derive(Clone, Copy)]
struct Frame {
    depth: c_int,
    play: bool,
}
const STACK: usize = 64;
static mut FRAMES: [Frame; STACK] = [Frame { depth: 0, play: false }; STACK];
static mut SP: usize = 0;

#[inline]
unsafe fn out() -> &'static Out {
    &*core::ptr::addr_of!(OUT)
}

unsafe fn active() -> bool {
    if ON != 1 {
        return false;
    }
    if GetCurrentThreadId() != THREAD {
        OTHER.fetch_add(1, Ordering::SeqCst);
        return false;
    }
    if exp_repro_epochs == 0 && BEFORE_EPOCH == 0 {
        return false;
    }
    if LAST > 0 && exp_repro_frame > LAST {
        return false;
    }
    true
}

unsafe fn close_line() {
    if OPEN {
        out().c(b'\n');
        OPEN = false;
    }
}

unsafe fn begin(depth: c_int) {
    close_line();
    let mut b: Buf<128> = Buf::new();
    if exp_repro_epochs != EPOCH_SEEN {
        EPOCH_SEEN = exp_repro_epochs;
        b.s(b"E ").dec(exp_repro_epochs).c(b'\n');
    }
    b.dec(exp_repro_frame + if fault() == 3 { 1 } else { 0 }).c(b' ');
    for _ in 0..depth {
        b.c(b'.');
    }
    out().w(b.as_bytes());
}

unsafe fn init() {
    ON = 0;
    if tb_host() == 0 || tb_ini_int(cs!("Debug"), cs!("SoundTrace"), 0) == 0 || mode() == 0 || !layout_ok() {
        return;
    }
    LAST = tb_ini_int(cs!("Debug"), cs!("SoundTraceLast"), tb_ini_int(cs!("Debug"), cs!("StateTraceLast"), 0));
    BEFORE_EPOCH = tb_ini_int(cs!("Debug"), cs!("SoundTraceBeforeEpoch"), 0);
    let mut name = [0 as c_char; MAX_PATH];
    tb_ini_str(cs!("Debug"), cs!("SoundTraceFile"), cs!("agent\\soundtrace.txt"), name.as_mut_ptr(), MAX_PATH as c_int);
    let mut path = [0u8; MAX_PATH + 8];
    trace_path(&mut path, name.as_ptr());
    OUT = Out::open(&path, false, 1 << 18);
    let plen = path.iter().position(|&c| c == 0).unwrap_or(0);
    let mut l: Buf<400> = Buf::new();
    if OUT.0.is_null() {
        l.s(b"sound trace (Rust): cannot write ").s(&path[..plen]);
        log(l.as_bytes());
        return;
    }
    out().w(b"# soundtrace 1\n");
    l.s(b"sound trace (Rust): ").s(&path[..plen]);
    log(l.as_bytes());
    THREAD = GetCurrentThreadId();
    ON = 1;
}

/// modern_sound_trace_frame, once per frame on the game thread (after the C++ writer's part).
#[no_mangle]
pub unsafe extern "C" fn rs_tb_snd_frame() {
    if ON < 0 {
        init();
    }
    if ON != 1 {
        return;
    }
    let other = OTHER.swap(0, Ordering::SeqCst);
    if other != 0 && (exp_repro_epochs > 0 || BEFORE_EPOCH != 0) {
        close_line();
        let mut b: Buf<64> = Buf::new();
        b.s(b"X ").dec(exp_repro_frame).s(b" other-thread ").dec(other).c(b'\n');
        out().w(b.as_bytes());
    }
    close_line();
    out().flush();
}

/// sl_call's constructor: nonzero when this side logs the call (then every argument and the end follow).
#[no_mangle]
pub unsafe extern "C" fn rs_tb_snd_begin(name: *const c_char) -> c_int {
    if !active() {
        return 0;
    }
    let depth = DEPTH;
    DEPTH += 1;
    let n = core::ffi::CStr::from_ptr(name).to_bytes();
    if SP < STACK {
        FRAMES[SP] = Frame { depth, play: n.starts_with(b"snd_play") };
    }
    SP += 1;
    begin(depth);
    out().w(n);
    OPEN = true;
    1
}

/// sl_call's destructor.
#[no_mangle]
pub unsafe extern "C" fn rs_tb_snd_end() {
    close_line();
    DEPTH -= 1;
    if SP > 0 {
        SP -= 1;
    }
}

unsafe fn top() -> Frame {
    if SP > 0 && SP <= STACK {
        FRAMES[SP - 1]
    } else {
        Frame { depth: DEPTH - 1, play: false }
    }
}

pub const A_I: c_int = 0;
pub const A_B: c_int = 1;
pub const A_F: c_int = 2;
pub const A_SIG: c_int = 3;
pub const A_EM: c_int = 4;
pub const A_H: c_int = 5;
pub const A_V3: c_int = 6;
pub const A_STR: c_int = 7;
pub const A_FILE: c_int = 8;
pub const A_BYTES: c_int = 9;

unsafe fn put_h(b: &mut Buf<1024>, v: c_int) {
    b.c(b'h').dec(v);
    if v >= 0 && (v as i64) < L::at(L::SND_MAX) {
        let name = L::p(L::SND_ADDR).add(v as usize * L::u(L::SND_SIZE) + L::u(L::SND_NAME));
        if *name != 0 {
            b.c(b':');
            fmt::word_sl(b, name, L::u(L::SND_NAME_SIZE));
        }
    }
}

unsafe fn put_v3(b: &mut Buf<1024>, p: *const f32) {
    if p.is_null() {
        b.s(b"null");
    } else {
        b.g9(*p as f64).c(b',').g9(*p.add(1) as f64).c(b',').g9(*p.add(2) as f64);
    }
}

/// One argument: `kind` A_*; `i` the integer (bool, handle, sig, emitter), `f` the float, `p` the vector, string or
/// block, `n` the block's size.
#[no_mangle]
pub unsafe extern "C" fn rs_tb_snd_arg(kind: c_int, i: i64, f: f32, p: *const c_void, n: usize) {
    if kind == A_F && fault() == 2 && top().play {
        return;
    }
    let mut b: Buf<1024> = Buf::new();
    b.c(b' ');
    match kind {
        A_I => {
            b.dec(i as c_int);
        }
        A_B => {
            b.c(if i != 0 { b'1' } else { b'0' });
        }
        A_F => {
            b.g9(f as f64);
        }
        A_SIG => {
            b.c(b's').dec(i as c_int);
        }
        A_EM => {
            b.c(b'e').dec(i as c_int);
        }
        A_H => put_h(&mut b, i as c_int),
        A_V3 => put_v3(&mut b, p as *const f32),
        A_STR | A_FILE => {
            let mut t = p as *const u8;
            if kind == A_FILE && !t.is_null() {
                // The last part after '\' (strrchr).
                let mut k = 0;
                let mut last: *const u8 = core::ptr::null();
                while *t.add(k) != 0 {
                    if *t.add(k) == b'\\' {
                        last = t.add(k);
                    }
                    k += 1;
                }
                if !last.is_null() {
                    t = last.add(1);
                }
            }
            fmt::word_sl(&mut b, t, 256);
        }
        _ => {
            if p.is_null() {
                b.s(b"null");
            } else {
                let seed = fmt::FNV0.wrapping_add(if fault() == 1 { 1 } else { 0 });
                let h = fmt::fnv1a(seed, core::slice::from_raw_parts(p as *const u8, n));
                b.c(b'#').hex64_16(h);
            }
        }
    }
    out().w(b.as_bytes());
}

/// sl_call::result_start.
unsafe fn result_start() {
    if OPEN {
        out().w(b" =");
    } else {
        begin(top().depth);
        out().c(b'=');
        OPEN = true;
    }
}

pub const R_START: c_int = 0;
pub const R_I: c_int = 1;
pub const R_B: c_int = 2;
pub const R_F: c_int = 3;
pub const R_SIG: c_int = 4;
pub const R_EM: c_int = 5;
pub const R_FREQ: c_int = 6;
pub const R_H: c_int = 7;

/// A result: R_START alone (the start of a result the C++ writes with its argument writers: unused), R_I .. R_EM a
/// value, R_FREQ snd_get_frequency's (`i` the result, `p` the frequency pointer), R_H snd_get_handle's handle.
#[no_mangle]
pub unsafe extern "C" fn rs_tb_snd_result(kind: c_int, i: i64, f: f32, p: *const c_void) {
    result_start();
    let mut b: Buf<1024> = Buf::new();
    match kind {
        R_I => {
            b.c(b' ').dec(i as c_int);
        }
        R_B => {
            b.c(b' ').c(if i != 0 { b'1' } else { b'0' });
        }
        R_F => {
            b.c(b' ').g9(f as f64);
        }
        R_SIG => {
            b.s(b" s").dec(i as c_int);
            if i >= 0 {
                b.s(b" ch").dec(tb_ds_get_channel(i as c_int));
            }
        }
        R_EM => {
            b.s(b" e").dec(i as c_int);
        }
        R_FREQ => {
            if i == 0 && !p.is_null() {
                b.c(b' ').dec(i as c_int).c(b' ').udec(*(p as *const u32));
            } else {
                b.c(b' ').dec(i as c_int).s(b" -");
            }
        }
        R_H => {
            b.c(b' ');
            put_h(&mut b, i as c_int);
        }
        _ => {}
    }
    out().w(b.as_bytes());
}
