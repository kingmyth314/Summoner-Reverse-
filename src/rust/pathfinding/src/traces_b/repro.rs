//! experimental/repro.cpp in Rust: the repeatable runs' keys (FixedSeed, FixedFrameTime, FixedFramePace), the virtual
//! clock, the frame counter and the epoch (docs/future/repeatable-runs.md). It writes no file of its own, so the two
//! sides are compared another way:
//! - RustTraces=1: this side drives (the glue's exp_repro_* call it); the proof is a run under 0 and a run under 1 of
//!   the same scenario giving the same state trace and the same other traces (the game agent's acceptance);
//! - RustTraces=2: the C++ drives, and after each of its calls the glue hands this side the same call and the C++'s
//!   result; this side runs its own state alongside (no side effects: no seed, key flush, hooks, pacing or log) and
//!   compares the results and the public values (exp_repro_frame, _epochs, _virtual, _dt, the epoch's bases, the
//!   pulse and the animation clock). The counts and the first 20 differences go to agent\reprocheck.txt
//!   ([Debug] ReproCheckFile), rewritten at each epoch and every 600 frames.
//! The public data stay defined in C++ (experimental/repro.cpp) and are written by whichever side drives.
//!
//! Faults: 1 the seed + 1; 2 the epoch's real-time ticker base not taken (it was the millisecond carry's reset until
//! 2026-12-22: the game agent found it caught nothing, the carry being 0 at the epochs of the scenarios); 3 the frame
//! counter 1 at the epoch.
use super::fmt::Buf;
use super::layout as L;
use super::sys::*;
use super::{fault, trace_path};
use core::ffi::{c_char, c_int, c_void};

extern "C" {
    static mut exp_repro_frame: c_int;
    static mut exp_repro_epochs: c_int;
    static mut exp_repro_virtual: c_int;
    static mut exp_repro_dt: f32;
    static mut exp_repro_ticker_base: c_int;
    static mut exp_repro_realtime_base: c_int;
    static mut exp_repro_unpaused_base: c_int;
}

struct St {
    loaded: bool,
    seed_set: bool,
    seed: c_int,
    pace: bool,
    on: bool,
    dt_us: i64,
    clock_us: i64,
    ms_carry: f64,
    qpc_freq: i64,
    qpc_next: i64,
    // The public values (this side's copy).
    frame: c_int,
    epochs: c_int,
    virt: c_int,
    dt: f32,
}
static mut S: St = St { loaded: false, seed_set: false, seed: 0, pace: false, on: false, dt_us: 0, clock_us: 0, ms_carry: 0.0,
    qpc_freq: 0, qpc_next: 0, frame: 0, epochs: 0, virt: 0, dt: 0.0 };

#[inline]
unsafe fn s() -> &'static mut St {
    &mut *core::ptr::addr_of_mut!(S)
}

// ---- the check (RustTraces=2) -------------------------------------------------------------------------------------
const F_SEED: usize = 0;
const F_CLOCK_ON: usize = 1;
const F_TIMER: usize = 2;
const F_TIME_MS: usize = 3;
const F_FRAME_DONE: usize = 4;
const F_TICK: usize = 5;
const F_EPOCH: usize = 6;
const NF: usize = 7;
const FNAMES: [&[u8]; NF] = [b"game_seed", b"clock_on", b"timer_get", b"time_ms", b"frame_done", b"tick", b"epoch"];
static mut CALLS: [u64; NF] = [0; NF];
static mut DIFFS: [u64; NF] = [0; NF];
static mut FIRST: Buf<4096> = Buf::new();
static mut NFIRST: c_int = 0;
static mut TICKS: c_int = 0;

unsafe fn differ(f: usize, what: &[u8], cpp: i64, rust: i64) {
    DIFFS[f] += 1;
    if NFIRST < 20 {
        NFIRST += 1;
        let b = &mut *core::ptr::addr_of_mut!(FIRST);
        b.s(b"D epoch ").dec(exp_repro_epochs).s(b" frame ").dec(exp_repro_frame).c(b' ').s(FNAMES[f]).c(b' ').s(what)
            .s(b" C++ ").dec64(cpp).s(b" Rust ").dec64(rust).c(b'\n');
    }
}
#[inline]
unsafe fn cmp(f: usize, what: &[u8], cpp: i64, rust: i64) {
    if cpp != rust {
        differ(f, what, cpp, rust);
    }
}

unsafe fn write_check() {
    let mut name = [0 as c_char; MAX_PATH];
    tb_ini_str(cs!("Debug"), cs!("ReproCheckFile"), cs!("agent\\reprocheck.txt"), name.as_mut_ptr(), MAX_PATH as c_int);
    let mut path = [0u8; MAX_PATH + 8];
    trace_path(&mut path, name.as_ptr());
    let f = fopen(path.as_ptr() as *const c_char, cs!("w"));
    if f.is_null() {
        return;
    }
    let mut b: Buf<8192> = Buf::new();
    let mut total = 0;
    b.s(b"# reprocheck 1\n");
    for k in 0..NF {
        b.s(b"F ").s(FNAMES[k]).c(b' ').udec64(CALLS[k]).s(b" calls ").udec64(DIFFS[k]).s(b" differences\n");
        total += DIFFS[k];
    }
    b.s((*core::ptr::addr_of!(FIRST)).as_bytes());
    b.s(b"T epochs ").dec(exp_repro_epochs).s(b" frame ").dec(exp_repro_frame).s(b" differences ").udec64(total).c(b'\n');
    fwrite(b.b.as_ptr() as *const c_void, 1, b.n, f);
    fclose(f);
}

// ---- the logic ----------------------------------------------------------------------------------------------------

unsafe fn publish() {
    let st = s();
    exp_repro_frame = st.frame;
    exp_repro_epochs = st.epochs;
    exp_repro_virtual = st.virt;
    exp_repro_dt = st.dt;
}

unsafe fn load(drive: bool) {
    let st = s();
    if st.loaded {
        return;
    }
    st.loaded = true;
    let mut buf = [0 as c_char; 64];
    tb_exp_ini_string(cs!("Debug"), cs!("FixedSeed"), cs!(""), buf.as_mut_ptr(), 64);
    if buf[0] != 0 {
        st.seed_set = true;
        st.seed = atoi(buf.as_ptr());
        if st.seed == -1 {
            st.seed_set = false;
        }
    }
    if fault() == 1 {
        st.seed = st.seed.wrapping_add(1);
    }
    tb_exp_ini_string(cs!("Debug"), cs!("FixedFrameTime"), cs!(""), buf.as_mut_ptr(), 64);
    if buf[0] != 0 {
        let t: f64;
        let slash = strchr(buf.as_ptr(), b'/' as c_int);
        if !slash.is_null() {
            let den = atof(slash.add(1));
            *slash = 0;
            t = if den > 0.0 { atof(buf.as_ptr()) / den } else { 0.0 };
        } else {
            t = atof(buf.as_ptr()) / 1000.0;
        }
        if t > 0.0005 && t <= 0.25 {
            st.dt = t as f32;
            st.dt_us = (t * 1000000.0 + 0.5) as i64;
            st.virt = 1;
            st.clock_us = 1000000;
        }
    }
    st.pace = tb_exp_ini_int(cs!("Debug"), cs!("FixedFramePace"), 0) != 0;
    st.on = st.seed_set || st.virt != 0 || tb_exp_ini_int(cs!("Debug"), cs!("StateTrace"), 0) != 0;
    QueryPerformanceFrequency(&mut st.qpc_freq);
    st.qpc_next = 0;
    if drive {
        publish();
        let mut l: Buf<300> = Buf::new();
        l.s(b"repro: FixedSeed ").s(if st.seed_set { b"" } else { b"off " }).dec(st.seed).s(b", FixedFrameTime ").f6(st.dt as f64)
            .s(b" s (").dec(st.dt_us as c_int).s(b" us), FixedFramePace ").dec(st.pace as c_int).c(0);
        tb_exp_log(l.b.as_ptr() as *const c_char);
    }
}

/// The check: what the C++'s repro_load wrote (once, after the C++ has loaded).
static mut LOAD_CHECKED: bool = false;
unsafe fn check_loaded() {
    if LOAD_CHECKED {
        return;
    }
    LOAD_CHECKED = true;
    let st = s();
    cmp(F_SEED, b"virtual", exp_repro_virtual as i64, st.virt as i64);
    cmp(F_SEED, b"dt-bits", exp_repro_dt.to_bits() as i64, st.dt.to_bits() as i64);
}

/// x86's cvttsd2si ((int) of a double): truncation, 0x80000000 out of range.
fn cvtt(x: f64) -> c_int {
    if x > -2147483649.0 && x < 2147483648.0 {
        x as c_int
    } else {
        c_int::MIN
    }
}

/// exp_repro_game_seed. drive 0: the check of the C++'s result `cpp`.
#[no_mangle]
pub unsafe extern "C" fn rs_tb_rp_game_seed(drive: c_int, cpp: c_int) -> c_int {
    load(drive != 0);
    let st = s();
    let r = if st.seed_set { st.seed } else { -1 };
    if drive == 0 {
        check_loaded();
        CALLS[F_SEED] += 1;
        cmp(F_SEED, b"result", cpp as i64, r as i64);
        return cpp;
    }
    r
}

#[no_mangle]
pub unsafe extern "C" fn rs_tb_rp_clock_on(drive: c_int, cpp: c_int) -> c_int {
    load(drive != 0);
    let r = s().virt;
    if drive == 0 {
        check_loaded();
        CALLS[F_CLOCK_ON] += 1;
        cmp(F_CLOCK_ON, b"result", cpp as i64, r as i64);
        return cpp;
    }
    r
}

#[no_mangle]
pub unsafe extern "C" fn rs_tb_rp_timer_get(drive: c_int, scale: c_int, cpp: c_int) -> c_int {
    let r = (s().clock_us.wrapping_mul(scale as i64) / 1000000) as c_int;
    if drive == 0 {
        CALLS[F_TIMER] += 1;
        cmp(F_TIMER, b"result", cpp as i64, r as i64);
        return cpp;
    }
    r
}

#[no_mangle]
pub unsafe extern "C" fn rs_tb_rp_time_ms(drive: c_int, cpp: u32) -> u32 {
    load(drive != 0);
    let st = s();
    if st.virt != 0 {
        let r = (st.clock_us / 1000) as u32;
        if drive == 0 {
            CALLS[F_TIME_MS] += 1;
            cmp(F_TIME_MS, b"result", cpp as i64, r as i64);
            return cpp;
        }
        return r;
    }
    if drive == 0 {
        return cpp; // the wall clock: not compared
    }
    timeGetTime()
}

/// exp_repro_frame_done: drive 0 checks the C++'s result `cpp` and its *ms.
#[no_mangle]
pub unsafe extern "C" fn rs_tb_rp_frame_done(drive: c_int, reported: f32, ms: *mut c_int, cpp: c_int) -> c_int {
    let st = s();
    if *(L::p(L::RP_LOADING) as *const u8) != 0 {
        if drive == 0 {
            CALLS[F_FRAME_DONE] += 1;
            cmp(F_FRAME_DONE, b"result", cpp as i64, 0);
            return cpp;
        }
        return 0;
    }
    st.clock_us += st.dt_us;
    if st.pace && drive != 0 {
        let mut now: i64 = 0;
        let step = st.qpc_freq * st.dt_us / 1000000;
        QueryPerformanceCounter(&mut now);
        if st.qpc_next == 0 || now - st.qpc_next > st.qpc_freq / 4 {
            st.qpc_next = now;
        }
        st.qpc_next += step;
        loop {
            QueryPerformanceCounter(&mut now);
            let left = st.qpc_next - now;
            if left <= 0 {
                break;
            }
            Sleep(if left * 1000 / st.qpc_freq > 2 { 1 } else { 0 });
        }
    }
    let exact = reported as f64 * 1000.0 + st.ms_carry;
    let m = cvtt(exact);
    st.ms_carry = exact - m as f64;
    if drive == 0 {
        CALLS[F_FRAME_DONE] += 1;
        cmp(F_FRAME_DONE, b"result", cpp as i64, 1);
        cmp(F_FRAME_DONE, b"ms", *ms as i64, m as i64);
        return cpp;
    }
    *ms = m;
    1
}

/// `drive`: 1 this side drives; 2 the check's first half, before the C++'s call (this side's state moves, as the C++'s will:
/// the C++ calls the agent's hook inside its tick and epoch, and the hook can start an epoch or read the clock, which this
/// side must already answer like the C++); 0 the second half, after it (the comparison).
const DRIVE: c_int = 1;
const PRE: c_int = 2;

#[no_mangle]
pub unsafe extern "C" fn rs_tb_rp_tick(drive: c_int) {
    let st = s();
    if drive == 0 {
        check_loaded();
        CALLS[F_TICK] += 1;
        cmp(F_TICK, b"frame", exp_repro_frame as i64, st.frame as i64);
        if st.virt != 0 {
            cmp(F_TICK, b"main_wnd_active", *(L::p(L::RP_MAIN_WND_ACTIVE) as *const u8) as i64, 1);
        }
        TICKS += 1;
        if TICKS % 600 == 0 {
            write_check();
        }
        return;
    }
    load(drive == DRIVE);
    st.frame += 1;
    if drive == DRIVE {
        publish();
        if st.virt != 0 {
            *(L::p(L::RP_MAIN_WND_ACTIVE) as *mut u8) = 1;
        }
        tb_call_tick_hook(st.frame);
    }
}

/// The epoch's expected bases (taken in the check's first half).
static mut E_BASES: [c_int; 2] = [0; 2];

#[no_mangle]
pub unsafe extern "C" fn rs_tb_rp_epoch(drive: c_int) {
    let st = s();
    let pulse = L::p(L::RP_PULSE) as *mut f32;
    let unpaused = L::p(L::RP_UNPAUSED) as *mut c_int;
    let ticker = L::p(L::RP_TICKER) as *const c_int;
    let realtime = L::p(L::RP_REALTIME) as *const c_int;
    if drive == 0 {
        check_loaded();
        CALLS[F_EPOCH] += 1;
        cmp(F_EPOCH, b"epochs", exp_repro_epochs as i64, st.epochs as i64);
        if st.on {
            cmp(F_EPOCH, b"frame", exp_repro_frame as i64, st.frame as i64);
            cmp(F_EPOCH, b"pulse-bits", (*pulse).to_bits() as i64, 1.0f32.to_bits() as i64);
            cmp(F_EPOCH, b"unpaused", *unpaused as i64, 0);
            cmp(F_EPOCH, b"ticker_base", exp_repro_ticker_base as i64, E_BASES[0] as i64);
            cmp(F_EPOCH, b"realtime_base", exp_repro_realtime_base as i64, E_BASES[1] as i64);
            cmp(F_EPOCH, b"unpaused_base", exp_repro_unpaused_base as i64, 0);
        }
        write_check();
        return;
    }
    load(drive == DRIVE);
    if !st.on {
        return;
    }
    st.epochs += 1;
    st.frame = if fault() == 3 { 1 } else { 0 };
    if st.virt != 0 {
        st.clock_us = 1000000;
        st.qpc_next = 0;
    }
    st.ms_carry = 0.0;
    if drive == PRE {
        E_BASES = [*ticker, if fault() == 2 { E_BASES[1] } else { *realtime }];
        return;
    }
    publish();
    if st.seed_set {
        tb_os_seed_random(st.seed);
    }
    *pulse = 1.0;
    let unpaused_was = *unpaused;
    *unpaused = 0;
    tb_key_flush();
    exp_repro_ticker_base = *ticker;
    if fault() != 2 {
        exp_repro_realtime_base = *realtime;
    }
    exp_repro_unpaused_base = *unpaused;
    let mut l: Buf<300> = Buf::new();
    l.s(b"repro: epoch ").dec(st.epochs).s(b" (seed ").s(if st.seed_set { b"" } else { b"not set, " }).dec(st.seed)
        .s(b", tickers ").dec(*ticker).s(b" / ").dec(*realtime).s(b", animation clock ").dec(unpaused_was).s(b" -> 0)").c(0);
    tb_exp_log(l.b.as_ptr() as *const c_char);
    tb_call_epoch_hook();
}
