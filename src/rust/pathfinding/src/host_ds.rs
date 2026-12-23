//! host_ds: the DirectSound, ACM, mmio and multimedia-timer shims of the sound units in Rust (round 14 stage 2, ds2, 2026-12-22;
//! src/rust/notes/ds_host.md), the forwarding half of modern/ds_shims.cpp: the proxies and their method tables (in the slot order
//! of vsdk/snd/ds.h), `QueryInterface`'s wrapping, ACM with its enumeration trampoline, mmio, the timer, and the argument words
//! of each `DsTrace` call line. Define `RUST_HOST_DS`, cargo feature `host_ds`.
//!
//! **The public C names are these** (`ds_shim_*`, host-cnames.md): the C++ sound units reach them through the proxies' tables,
//! the Rust ones by name. Each one calls the C++ host's reference (`cpp_ds_shim_*`, modern/ds_shims.cpp) when `[Debug]
//! RustHost=0`, and in check mode (`ds_shim_mode() != 0`: the recorder stays C++, so a recorded or replayed call is the C++'s
//! whole); otherwise it makes the device call itself. Under `--retire host_ds` (feature `retired_host_ds`) there is no C++
//! forwarding and only this body runs.
//!
//! **What stays C++** (ds_shims.cpp, behind `RustHost=0`, `RustTraces` and check mode): the recorder, the handle table (the ids of
//! mmio files, ACM streams, drivers and timers: `ds_host_handle_*`, which also feeds the Rust writer's table), the lock (`ds_lock`)
//! and the two writers (`ds_host_line_*` hands this module's line to the C++ writer and to ds_trace.rs, exactly as the C++ shims'
//! `dsc` destructor does, so `RustTraces` 0, 1 and 2 behave as in stage 1). The handle words and the block hashes come from there.
//!
//! **Threads.** The stream timer calls the shims from a multimedia-timer thread. This module keeps no state of its own but the
//! proxy id counters (atomics) and the two settings read once (atomics); it never holds a lock: the C++ takes `ds_lock` inside
//! each `ds_host_*` call, after the device call, never across one (`timeKillEvent` waits for a running callback, which takes the
//! lock). Nothing here allocates except a proxy (`calloc`, never freed, as the C++), and nothing panics (no indexing that can
//! fail: every buffer write is bounded; no unwrap).
//!
//! **The line.** As the C++ `dsc`: one 900-byte buffer, the C++ writer's frame and thread words first, a word cut at 898
//! characters in all (then the line has no newline, as the C++'s `put`), file names cut at 896. Numbers printed here as the C
//! runtime prints them: `%lld`, `0x%llx`, `%lu`, `%016llx`, `%p` (16 upper-case digits), `%.9g` (`fmt_g`, the UCRT's rules, checked
//! by tools/rust-host_ds-difftest.mjs).
//!
//! **`[Debug] DsReadBack=1`** (test only, both hosts): after each Set call (volume, pan, frequency, format, the 3D buffer's and the
//! listener's values, a property), the matching Get, written on the Set's line after its result: ` rb 0x<hr>` and the values.
//!
//! **Planted faults** `[Debug] RustDsFault=1..3` (test only, this host only): 1 `SetVolume` gets the volume 100 off (the forwarding
//! only: the line shows the game's value; DsReadBack shows the device's), 2 the value word of `dsb.set_pan` left out of the line,
//! 3 `mmioSeek` from the start goes 2 bytes further (the forwarding only: the data hashes of the reads after it differ).
#![allow(non_snake_case, non_upper_case_globals, clippy::missing_safety_doc, clashing_extern_declarations, dead_code)]

use core::ffi::{c_char, c_int, c_void};
use core::sync::atomic::{AtomicI32, Ordering};

type HRESULT = i32;
type MMRESULT = u32;
const HR_NOTIMPL: HRESULT = 0x80004001u32 as i32;
const FNV0: u64 = 1469598103934665603;
const FNV_PRIME: u64 = 1099511628211;

// ---- the C++ side (modern/ds_shims.cpp, RUST_HOST_DS) and the C runtime ------------------------------------------------
extern "C" {
    fn ds_host_line_begin(pre: *mut c_char, cap: c_int, npre: *mut c_int, rpre: *mut c_char, rcap: c_int, nrpre: *mut c_int) -> c_int;
    fn ds_host_line_end(log_cpp: c_int, line: *const c_char, n: c_int, npre: c_int, rpre: *const c_char, nrpre: c_int);
    fn ds_host_handle_add(kind: c_char, h: *const c_void);
    fn ds_host_handle_remove(kind: c_char, h: *const c_void);
    fn ds_host_handle_id(kind: c_char, h: *const c_void) -> c_int;
    fn ds_host_hblocks(kind: c_char, h: *const c_void, p: *const c_void, n: usize);
    fn ds_host_refill_lock(buffer: *const c_void);
    fn ds_host_refill_convert(stream: *const c_void, used: usize);
    fn ds_host_refill_unlock(buffer: *const c_void, p1: *const c_void, n1: u32, p2: *const c_void, n2: u32);
    fn ds_shim_mode() -> c_int;
    fn ds_trace_host_ini_int(sec: *const c_char, key: *const c_char, def: c_int) -> c_int;
    fn modern_rust_host() -> c_int;
    fn calloc(n: usize, size: usize) -> *mut c_void;
    // the interface ids (dxguid; vsdk/snd/ds.h declares them)
    static IID_IDirectSound3DBuffer: [u8; 16];
    static IID_IDirectSound3DListener: [u8; 16];
    static IID_IKsPropertySet: [u8; 16];
}

// The Win32 functions (dsound, ole32, msacm32, winmm; x64_stubs.c's EAXDirectSoundCreate). Handles as pointers, the timer's
// callback passed through as a pointer.
extern "system" {
    fn DirectSoundCreate(guid: *const c_void, out: *mut *mut c_void, outer: *mut c_void) -> HRESULT;
    fn EAXDirectSoundCreate(guid: *const c_void, out: *mut *mut c_void, outer: *mut c_void) -> HRESULT;
    fn CoUninitialize();
    fn acmGetVersion() -> u32;
    fn acmDriverEnum(f: *const c_void, instance: usize, flags: u32) -> MMRESULT;
    fn acmDriverDetailsA(id: *mut c_void, details: *mut c_void, flags: u32) -> MMRESULT;
    fn acmMetrics(obj: *mut c_void, metric: u32, out: *mut c_void) -> MMRESULT;
    fn acmDriverOpen(out: *mut *mut c_void, id: *mut c_void, flags: u32) -> MMRESULT;
    fn acmDriverPriority(id: *mut c_void, priority: u32, flags: u32) -> MMRESULT;
    fn acmDriverClose(h: *mut c_void, flags: u32) -> MMRESULT;
    fn acmStreamOpen(out: *mut *mut c_void, drv: *mut c_void, src: *mut c_void, dst: *mut c_void, filter: *mut c_void,
                     callback: usize, instance: usize, flags: u32) -> MMRESULT;
    fn acmStreamClose(s: *mut c_void, flags: u32) -> MMRESULT;
    fn acmStreamSize(s: *mut c_void, input: u32, output: *mut u32, flags: u32) -> MMRESULT;
    fn acmStreamPrepareHeader(s: *mut c_void, h: *mut c_void, flags: u32) -> MMRESULT;
    fn acmStreamConvert(s: *mut c_void, h: *mut c_void, flags: u32) -> MMRESULT;
    fn acmStreamUnprepareHeader(s: *mut c_void, h: *mut c_void, flags: u32) -> MMRESULT;
    fn mmioOpenA(path: *mut c_char, info: *mut c_void, flags: u32) -> *mut c_void;
    fn mmioClose(h: *mut c_void, flags: u32) -> MMRESULT;
    fn mmioSeek(h: *mut c_void, offset: i32, origin: c_int) -> i32;
    fn mmioRead(h: *mut c_void, buf: *mut c_char, n: i32) -> i32;
    fn mmioDescend(h: *mut c_void, ck: *mut c_void, parent: *const c_void, flags: u32) -> MMRESULT;
    fn mmioAscend(h: *mut c_void, ck: *mut c_void, flags: u32) -> MMRESULT;
    fn mmioGetInfo(h: *mut c_void, info: *mut c_void, flags: u32) -> MMRESULT;
    fn mmioAdvance(h: *mut c_void, info: *mut c_void, flags: u32) -> MMRESULT;
    fn mmioSetInfo(h: *mut c_void, info: *const c_void, flags: u32) -> MMRESULT;
    fn timeSetEvent(delay: u32, resolution: u32, f: *const c_void, user: usize, flags: u32) -> MMRESULT;
    fn timeKillEvent(id: u32) -> MMRESULT;
    fn timeBeginPeriod(period: u32) -> MMRESULT;
    fn timeEndPeriod(period: u32) -> MMRESULT;
}

// The C++ host (modern/ds_shims.cpp, renamed under RUST_HOST_DS; not in the rehearsal exe).
#[cfg(not(feature = "retired_host_ds"))]
extern "C" {
    fn cpp_ds_shim_DirectSoundCreate(guid: *const c_void, out: *mut *mut c_void, outer: *mut c_void) -> HRESULT;
    fn cpp_ds_shim_EAXDirectSoundCreate(guid: *const c_void, out: *mut *mut c_void, outer: *mut c_void) -> HRESULT;
    fn cpp_ds_shim_CoUninitialize();
    fn cpp_ds_shim_query_interface(this: *mut c_void, iid: *const c_void, out: *mut *mut c_void) -> HRESULT;
    fn cpp_ds_shim_add_ref(this: *mut c_void) -> u32;
    fn cpp_ds_shim_release(this: *mut c_void) -> u32;
    fn cpp_ds_shim_ds_create_sound_buffer(this: *mut c_void, desc: *const c_void, out: *mut *mut c_void, outer: *mut c_void) -> HRESULT;
    fn cpp_ds_shim_ds_duplicate_sound_buffer(this: *mut c_void, src: *mut c_void, out: *mut *mut c_void) -> HRESULT;
    fn cpp_ds_shim_ds_set_cooperative_level(this: *mut c_void, hwnd: *mut c_void, level: u32) -> HRESULT;
    fn cpp_ds_shim_dsb_get_caps(this: *mut c_void, caps: *mut c_void) -> HRESULT;
    fn cpp_ds_shim_dsb_get_current_position(this: *mut c_void, play: *mut u32, write: *mut u32) -> HRESULT;
    fn cpp_ds_shim_dsb_get_frequency(this: *mut c_void, freq: *mut u32) -> HRESULT;
    fn cpp_ds_shim_dsb_get_status(this: *mut c_void, status: *mut u32) -> HRESULT;
    fn cpp_ds_shim_dsb_lock(this: *mut c_void, offset: u32, bytes: u32, p1: *mut *mut c_void, n1: *mut u32, p2: *mut *mut c_void,
                            n2: *mut u32, flags: u32) -> HRESULT;
    fn cpp_ds_shim_dsb_play(this: *mut c_void, reserved1: u32, priority: u32, flags: u32) -> HRESULT;
    fn cpp_ds_shim_dsb_set_format(this: *mut c_void, fmt: *const c_void) -> HRESULT;
    fn cpp_ds_shim_dsb_set_volume(this: *mut c_void, v: i32) -> HRESULT;
    fn cpp_ds_shim_dsb_set_pan(this: *mut c_void, v: i32) -> HRESULT;
    fn cpp_ds_shim_dsb_set_frequency(this: *mut c_void, v: u32) -> HRESULT;
    fn cpp_ds_shim_dsb_stop(this: *mut c_void) -> HRESULT;
    fn cpp_ds_shim_dsb_unlock(this: *mut c_void, p1: *mut c_void, n1: u32, p2: *mut c_void, n2: u32) -> HRESULT;
    fn cpp_ds_shim_ds3db_set_max_distance(this: *mut c_void, d: f32, apply: u32) -> HRESULT;
    fn cpp_ds_shim_ds3db_set_min_distance(this: *mut c_void, d: f32, apply: u32) -> HRESULT;
    fn cpp_ds_shim_ds3db_set_mode(this: *mut c_void, mode: u32, apply: u32) -> HRESULT;
    fn cpp_ds_shim_ds3db_set_position(this: *mut c_void, x: f32, y: f32, z: f32, apply: u32) -> HRESULT;
    fn cpp_ds_shim_ds3db_set_velocity(this: *mut c_void, x: f32, y: f32, z: f32, apply: u32) -> HRESULT;
    fn cpp_ds_shim_ds3dl_set_doppler_factor(this: *mut c_void, f: f32, apply: u32) -> HRESULT;
    fn cpp_ds_shim_ds3dl_set_orientation(this: *mut c_void, fx: f32, fy: f32, fz: f32, tx: f32, ty: f32, tz: f32, apply: u32) -> HRESULT;
    fn cpp_ds_shim_ds3dl_set_position(this: *mut c_void, x: f32, y: f32, z: f32, apply: u32) -> HRESULT;
    fn cpp_ds_shim_ds3dl_set_rolloff_factor(this: *mut c_void, f: f32, apply: u32) -> HRESULT;
    fn cpp_ds_shim_ds3dl_set_velocity(this: *mut c_void, x: f32, y: f32, z: f32, apply: u32) -> HRESULT;
    fn cpp_ds_shim_ds3dl_commit_deferred_settings(this: *mut c_void) -> HRESULT;
    fn cpp_ds_shim_ksps_get(this: *mut c_void, set: *const c_void, id: u32, inst: *mut c_void, inst_len: u32, data: *mut c_void,
                            len: u32, returned: *mut u32) -> HRESULT;
    fn cpp_ds_shim_ksps_set(this: *mut c_void, set: *const c_void, id: u32, inst: *mut c_void, inst_len: u32, data: *mut c_void,
                            len: u32) -> HRESULT;
    fn cpp_ds_shim_ksps_query_support(this: *mut c_void, set: *const c_void, id: u32, support: *mut u32) -> HRESULT;
    fn cpp_ds_unshimmed(this: *mut c_void) -> HRESULT;
    fn cpp_ds_shim_acmGetVersion() -> u32;
    fn cpp_ds_shim_acmDriverEnum(f: *const c_void, instance: usize, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_acmDriverDetailsA(id: *mut c_void, details: *mut c_void, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_acmMetrics(obj: *mut c_void, metric: u32, out: *mut c_void) -> MMRESULT;
    fn cpp_ds_shim_acmDriverOpen(out: *mut *mut c_void, id: *mut c_void, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_acmDriverPriority(id: *mut c_void, priority: u32, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_acmDriverClose(h: *mut c_void, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_acmStreamOpen(out: *mut *mut c_void, drv: *mut c_void, src: *mut c_void, dst: *mut c_void, filter: *mut c_void,
                                 callback: usize, instance: usize, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_acmStreamClose(s: *mut c_void, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_acmStreamSize(s: *mut c_void, input: u32, output: *mut u32, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_acmStreamPrepareHeader(s: *mut c_void, h: *mut c_void, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_acmStreamConvert(s: *mut c_void, h: *mut c_void, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_acmStreamUnprepareHeader(s: *mut c_void, h: *mut c_void, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_mmioOpenA(path: *mut c_char, info: *mut c_void, flags: u32) -> *mut c_void;
    fn cpp_ds_shim_mmioClose(h: *mut c_void, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_mmioSeek(h: *mut c_void, offset: i32, origin: c_int) -> i32;
    fn cpp_ds_shim_mmioRead(h: *mut c_void, buf: *mut c_char, n: i32) -> i32;
    fn cpp_ds_shim_mmioDescend(h: *mut c_void, ck: *mut c_void, parent: *const c_void, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_mmioAscend(h: *mut c_void, ck: *mut c_void, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_mmioGetInfo(h: *mut c_void, info: *mut c_void, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_mmioAdvance(h: *mut c_void, info: *mut c_void, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_mmioSetInfo(h: *mut c_void, info: *const c_void, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_timeSetEvent(delay: u32, resolution: u32, f: *const c_void, user: usize, flags: u32) -> MMRESULT;
    fn cpp_ds_shim_timeKillEvent(id: u32) -> MMRESULT;
    fn cpp_ds_shim_timeBeginPeriod(period: u32) -> MMRESULT;
    fn cpp_ds_shim_timeEndPeriod(period: u32) -> MMRESULT;
}

/// The C++ host's turn: `[Debug] RustHost=0`, or check mode on this thread (the recorder is C++: a recorded or replayed call
/// is the C++ shim's whole).
#[inline]
unsafe fn cpp_turn() -> bool {
    modern_rust_host() == 0 || ds_shim_mode() != 0
}
/// `if cpp_turn() { return cpp_<name>(args) }`, absent from the rehearsal exe.
macro_rules! cpp_or_rust {
    ($f:ident ( $($a:expr),* )) => {
        #[cfg(not(feature = "retired_host_ds"))]
        if cpp_turn() {
            return $f($($a),*);
        }
    };
}

// ---- the settings (read once, from any thread: both writes store the same value) -------------------------------------
static FAULT: AtomicI32 = AtomicI32::new(-1);
#[inline]
fn fault() -> i32 {
    let f = FAULT.load(Ordering::Relaxed);
    if f >= 0 {
        return f;
    }
    let v = unsafe { ds_trace_host_ini_int(c"Debug".as_ptr(), c"RustDsFault".as_ptr(), 0) }.max(0);
    FAULT.store(v, Ordering::Relaxed);
    v
}

// ---- the layouts the Rust reads (ds_shims.cpp static_asserts the same numbers against this compiler's headers) ----------
mod off {
    // WAVEFORMATEX (packed, 18 bytes)
    pub const WF_TAG: usize = 0;
    pub const WF_CH: usize = 2;
    pub const WF_RATE: usize = 4;
    pub const WF_BITS: usize = 14;
    pub const WF_CBSIZE: usize = 16;
    pub const WF_SIZE: usize = 18;
    // DSBUFFERDESC (vsdk/snd/ds.h)
    pub const BD_FLAGS: usize = 4;
    pub const BD_BYTES: usize = 8;
    pub const BD_FORMAT: usize = 16;
    // DSBCAPS
    pub const BC_SIZE: usize = 0;
    pub const BC_FLAGS: usize = 4;
    pub const BC_BYTES: usize = 8;
    // MMCKINFO
    pub const CK_ID: usize = 0;
    pub const CK_SIZE: usize = 4;
    pub const CK_TYPE: usize = 8;
    pub const CK_OFFSET: usize = 12;
    // MMIOINFO (packed)
    pub const MI_BUFFER: usize = 32;
    pub const MI_NEXT: usize = 40;
    pub const MI_ENDREAD: usize = 48;
    // ACMSTREAMHEADER (packed)
    pub const SH_STRUCT: usize = 0;
    pub const SH_STATUS: usize = 4;
    pub const SH_SRC: usize = 16;
    pub const SH_SRCLEN: usize = 24;
    pub const SH_SRCUSED: usize = 28;
    pub const SH_DST: usize = 40;
    pub const SH_DSTLEN: usize = 48;
    pub const SH_DSTUSED: usize = 52;
    // ACMDRIVERDETAILSA (packed)
    pub const DD_STRUCT: usize = 0;
    pub const DD_SHORTNAME: usize = 44;
}
#[inline]
unsafe fn rd16(p: *const c_void, o: usize) -> u16 {
    core::ptr::read_unaligned((p as *const u8).add(o) as *const u16)
}
#[inline]
unsafe fn rd32(p: *const c_void, o: usize) -> u32 {
    core::ptr::read_unaligned((p as *const u8).add(o) as *const u32)
}
#[inline]
unsafe fn rdp(p: *const c_void, o: usize) -> *mut u8 {
    core::ptr::read_unaligned((p as *const u8).add(o) as *const *mut u8)
}

// ---- the proxies and their tables ------------------------------------------------------------------------------------
/// A proxy (modern/ds_shims.cpp `ds_proxy`): the table first (the COM layout), the real interface, the kind and its id.
#[repr(C)]
pub struct Proxy {
    vtbl: *const c_void,
    real: *mut c_void,
    kind: c_char,
    id: c_int,
}
const _: () = assert!(
    core::mem::size_of::<Proxy>() == 24
        && core::mem::offset_of!(Proxy, real) == 8
        && core::mem::offset_of!(Proxy, kind) == 16
        && core::mem::offset_of!(Proxy, id) == 20
);

#[repr(C)]
pub struct Table<const N: usize>(pub [*const c_void; N]);
unsafe impl<const N: usize> Sync for Table<N> {}

const U: *const c_void = ds_rs_unshimmed as *const c_void;
macro_rules! f {
    ($n:ident) => {
        $n as *const c_void
    };
}
// The slots of vsdk/snd/ds.h's interfaces (IUnknown's 3, then each interface's own in declaration order); the slots the sound
// units never call answer E_NOTIMPL with a "!unshimmed" line. tools/rust-host_ds-difftest.mjs checks every named slot against
// ds.h by its method name.
#[no_mangle]
pub static ds_rs_vt_D: Table<11> = Table([
    f!(ds_shim_query_interface), f!(ds_shim_add_ref), f!(ds_shim_release),
    f!(ds_shim_ds_create_sound_buffer), U, f!(ds_shim_ds_duplicate_sound_buffer), f!(ds_shim_ds_set_cooperative_level), U, U, U, U,
]);
#[no_mangle]
pub static ds_rs_vt_B: Table<21> = Table([
    f!(ds_shim_query_interface), f!(ds_shim_add_ref), f!(ds_shim_release),
    f!(ds_shim_dsb_get_caps), f!(ds_shim_dsb_get_current_position), U, U, U, f!(ds_shim_dsb_get_frequency),
    f!(ds_shim_dsb_get_status), U, f!(ds_shim_dsb_lock), f!(ds_shim_dsb_play), U, f!(ds_shim_dsb_set_format),
    f!(ds_shim_dsb_set_volume), f!(ds_shim_dsb_set_pan), f!(ds_shim_dsb_set_frequency), f!(ds_shim_dsb_stop),
    f!(ds_shim_dsb_unlock), U,
]);
#[no_mangle]
pub static ds_rs_vt_P: Table<21> = Table([
    f!(ds_shim_query_interface), f!(ds_shim_add_ref), f!(ds_shim_release),
    U, U, U, U, U, U, U, U, U, U, U, U, U, f!(ds_shim_ds3db_set_max_distance), f!(ds_shim_ds3db_set_min_distance),
    f!(ds_shim_ds3db_set_mode), f!(ds_shim_ds3db_set_position), f!(ds_shim_ds3db_set_velocity),
]);
#[no_mangle]
pub static ds_rs_vt_L: Table<18> = Table([
    f!(ds_shim_query_interface), f!(ds_shim_add_ref), f!(ds_shim_release),
    U, U, U, U, U, U, U, U, U, f!(ds_shim_ds3dl_set_doppler_factor), f!(ds_shim_ds3dl_set_orientation),
    f!(ds_shim_ds3dl_set_position), f!(ds_shim_ds3dl_set_rolloff_factor), f!(ds_shim_ds3dl_set_velocity),
    f!(ds_shim_ds3dl_commit_deferred_settings),
]);
#[no_mangle]
pub static ds_rs_vt_K: Table<6> = Table([
    f!(ds_shim_query_interface), f!(ds_shim_add_ref), f!(ds_shim_release),
    f!(ds_shim_ksps_get), f!(ds_shim_ksps_set), f!(ds_shim_ksps_query_support),
]);

/// The proxies' ids per kind (D B P L K), in creation order from 1.
static IDS: [AtomicI32; 5] = [AtomicI32::new(0), AtomicI32::new(0), AtomicI32::new(0), AtomicI32::new(0), AtomicI32::new(0)];

fn table_of(kind: u8) -> (*const c_void, usize) {
    match kind {
        b'D' => (&ds_rs_vt_D as *const Table<11> as *const c_void, 0),
        b'B' => (&ds_rs_vt_B as *const Table<21> as *const c_void, 1),
        b'P' => (&ds_rs_vt_P as *const Table<21> as *const c_void, 2),
        b'L' => (&ds_rs_vt_L as *const Table<18> as *const c_void, 3),
        _ => (&ds_rs_vt_K as *const Table<6> as *const c_void, 4),
    }
}

/// A proxy of `real` (NULL for NULL), for both hosts (the C++ `ds_wrap` calls this under RUST_HOST_DS). Never freed.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_host_wrap(kind: c_char, real: *mut c_void) -> *mut c_void {
    if real.is_null() {
        return core::ptr::null_mut();
    }
    let p = calloc(1, core::mem::size_of::<Proxy>()) as *mut Proxy;
    if p.is_null() {
        return core::ptr::null_mut();
    }
    let (vt, k) = table_of(kind as u8);
    (*p).vtbl = vt;
    (*p).real = real;
    (*p).kind = kind;
    (*p).id = IDS[k].fetch_add(1, Ordering::Relaxed) + 1;
    p as *mut c_void
}
/// Is `p` one of the proxies (its first word one of the five tables)?
#[no_mangle]
pub unsafe extern "C" fn rs_ds_host_is_proxy(p: *const c_void) -> c_int {
    if p.is_null() {
        return 0;
    }
    let v = *(p as *const *const c_void);
    for k in [b'D', b'B', b'P', b'L', b'K'] {
        if v == table_of(k).0 {
            return 1;
        }
    }
    0
}
#[inline]
unsafe fn is_proxy(p: *const c_void) -> bool {
    rs_ds_host_is_proxy(p) != 0
}
#[inline]
unsafe fn real(this: *mut c_void) -> *mut c_void {
    (*(this as *const Proxy)).real
}
#[inline]
unsafe fn unwrap(p: *mut c_void) -> *mut c_void {
    if is_proxy(p) {
        real(p)
    } else {
        p
    }
}
/// The `slot`-th method of a COM object.
#[inline]
unsafe fn slot(obj: *mut c_void, k: usize) -> *const c_void {
    *(*(obj as *const *const *const c_void)).add(k)
}
macro_rules! com {
    ($obj:expr, $k:expr, fn($($t:ty),*) -> $r:ty $(, $a:expr)*) => {{
        let o = $obj;
        let m: unsafe extern "system" fn(*mut c_void $(, $t)*) -> $r = core::mem::transmute(slot(o, $k));
        m(o $(, $a)*)
    }};
}

// ---- the line ----------------------------------------------------------------------------------------------------------
const CAP: usize = 900;
/// One call line (modern/ds_shims.cpp `dsc`'s buffer and its log half): written to the writers when dropped, as the C++
/// writes it in `dsc`'s destructor, after everything the shim did.
struct Line {
    b: [u8; CAP],
    n: usize,
    npre: usize,
    log: bool,
    log_cpp: bool,
    rb: bool,
    rpre: [u8; 24],
    nrpre: c_int,
}
impl Line {
    unsafe fn begin(name: &[u8], obj: *const c_void) -> Line {
        let mut l = Line { b: [0; CAP], n: 0, npre: 0, log: false, log_cpp: false, rb: false, rpre: [0; 24], nrpre: 0 };
        let mut npre: c_int = 0;
        let flags = ds_host_line_begin(l.b.as_mut_ptr() as *mut c_char, 24, &mut npre, l.rpre.as_mut_ptr() as *mut c_char, 24,
                                       &mut l.nrpre);
        l.log_cpp = flags & 1 != 0;
        l.log = flags & 2 != 0;
        l.rb = flags & 4 != 0;
        if l.log {
            l.n = (npre.max(0) as usize).min(23);
            l.npre = l.n;
            l.put(name);
            if !obj.is_null() {
                l.obj_word(obj);
            }
        }
        l
    }
    /// The C++ `put`: nothing once 898 characters are written; a word that does not fit is cut there.
    fn put(&mut self, s: &[u8]) {
        if !self.log || self.n >= CAP - 2 {
            return;
        }
        let room = CAP - 2 - self.n;
        let k = s.len().min(room);
        self.b[self.n..self.n + k].copy_from_slice(&s[..k]);
        self.n = (self.n + s.len()).min(CAP - 2);
    }
    fn word(&mut self, f: impl FnOnce(&mut Num)) {
        if !self.log {
            return;
        }
        let mut t = Num::new();
        f(&mut t);
        let n = t.n;
        self.put(&t.b[..n]);
    }
    /// `" %lld"`
    fn ai(&mut self, v: i64) {
        self.word(|t| {
            t.c(b' ');
            t.d(v);
        });
    }
    /// `" 0x%llx"`
    fn ax(&mut self, v: u64) {
        self.word(|t| {
            t.s(b" 0x");
            t.x(v, 0, false);
        });
    }
    /// `" %.9g"` of the float as a double
    fn af(&mut self, v: f32) {
        self.word(|t| {
            t.c(b' ');
            fmt_g(t, v as f64, 9);
        });
    }
    /// `" %c%d"` for a proxy, `" ?%p"` for anything else
    unsafe fn obj_word(&mut self, o: *const c_void) {
        if is_proxy(o) {
            let p = o as *const Proxy;
            let (k, id) = ((*p).kind as u8, (*p).id);
            self.word(|t| {
                t.c(b' ').c(k);
                t.d(id as i64);
            });
        } else {
            self.word(|t| {
                t.s(b" ?");
                t.x(o as usize as u64, 16, true);
            });
        }
    }
    /// A handle: `" %c%d"`, `" %c?"` (not in the table), `" null"`
    unsafe fn hword(&mut self, kind: u8, h: *const c_void) {
        if !self.log {
            return;
        }
        let id = ds_host_handle_id(kind as c_char, h);
        if id == 0 && h.is_null() {
            self.put(b" null");
            return;
        }
        self.word(|t| {
            t.c(b' ').c(kind);
            if id != 0 {
                t.d(id as i64);
            } else {
                t.c(b'?');
            }
        });
    }
    /// `" #%016llx"` of the bytes, or `" null"`
    unsafe fn abytes(&mut self, p: *const c_void, n: usize) {
        if !self.log {
            return;
        }
        if p.is_null() {
            self.put(b" null");
        } else {
            let h = fnv(FNV0, p, n);
            self.hash(h);
        }
    }
    fn hash(&mut self, h: u64) {
        self.word(|t| {
            t.s(b" #");
            t.x(h, 16, false);
        });
    }
    /// `hash_word`: `" #%016llx"` of the bytes (none for a null pointer)
    unsafe fn hash_word(&mut self, p: *const c_void, n: usize) {
        if self.log {
            self.hash(fnv(FNV0, p, if p.is_null() { 0 } else { n }));
        }
    }
    /// A file name without its folder, spaces as '_', or `" null"`; the characters stop at 896 in all.
    unsafe fn astr(&mut self, s: *const c_char) {
        if !self.log {
            return;
        }
        if s.is_null() {
            self.put(b" null");
            return;
        }
        let mut b = s as *const u8;
        let mut k = 0usize;
        while *b.add(k) != 0 {
            if *b.add(k) == b'\\' {
                b = b.add(k + 1);
                k = 0;
            } else {
                k += 1;
            }
        }
        self.put(b" ");
        let mut c = b;
        while *c != 0 && self.n < CAP - 4 {
            let ch = if *c == b' ' { b'_' } else { *c };
            self.put(&[ch]);
            c = c.add(1);
        }
    }
    /// `" = %lld"`
    fn res(&mut self, v: i64) {
        self.word(|t| {
            t.s(b" = ");
            t.d(v);
        });
    }
    /// `" = 0x%llx"` of the low 32 bits
    fn resx(&mut self, v: i32) {
        self.word(|t| {
            t.s(b" = 0x");
            t.x(v as u32 as u64, 0, false);
        });
    }
    /// DsReadBack's `" rb 0x%llx"`
    fn rb_hr(&mut self, h: HRESULT) {
        self.word(|t| {
            t.s(b" rb 0x");
            t.x(h as u32 as u64, 0, false);
        });
    }
    /// `" %lu"`
    fn lu(&mut self, v: u32) {
        self.ai(v as i64);
    }
    /// `" 0x%lx"`
    fn lx(&mut self, v: u32) {
        self.ax(v as u64);
    }
}
impl Drop for Line {
    fn drop(&mut self) {
        if !self.log {
            return;
        }
        self.put(b"\n");
        let n = self.n.min(CAP - 1);
        self.b[n] = 0;
        unsafe {
            ds_host_line_end(self.log_cpp as c_int, self.b.as_ptr() as *const c_char, n as c_int, self.npre as c_int,
                             self.rpre.as_ptr() as *const c_char, self.nrpre);
        }
    }
}

unsafe fn fnv(mut x: u64, p: *const c_void, n: usize) -> u64 {
    if p.is_null() {
        return x;
    }
    let c = p as *const u8;
    for k in 0..n {
        x = (x ^ *c.add(k) as u64).wrapping_mul(FNV_PRIME);
    }
    x
}

// ---- numbers as the C runtime prints them -------------------------------------------------------------------------------
pub struct Num {
    pub b: [u8; 400],
    pub n: usize,
}
impl Num {
    pub fn new() -> Self {
        Num { b: [0; 400], n: 0 }
    }
    pub fn c(&mut self, ch: u8) -> &mut Self {
        if self.n < self.b.len() {
            self.b[self.n] = ch;
            self.n += 1;
        }
        self
    }
    pub fn s(&mut self, s: &[u8]) -> &mut Self {
        for &ch in s {
            self.c(ch);
        }
        self
    }
    /// `%lld`
    pub fn d(&mut self, v: i64) -> &mut Self {
        if v < 0 {
            self.c(b'-');
        }
        self.u(v.unsigned_abs())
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
    /// hexadecimal, at least `width` digits with zeros
    pub fn x(&mut self, mut v: u64, width: usize, upper: bool) -> &mut Self {
        let digits: &[u8; 16] = if upper { b"0123456789ABCDEF" } else { b"0123456789abcdef" };
        let mut t = [0u8; 16];
        let mut k = 16;
        loop {
            k -= 1;
            t[k] = digits[(v & 15) as usize];
            v >>= 4;
            if v == 0 {
                break;
            }
        }
        while 16 - k < width && k > 0 {
            k -= 1;
            t[k] = b'0';
        }
        self.s(&t[k..])
    }
}
impl core::fmt::Write for Num {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.s(s.as_bytes());
        Ok(())
    }
}

/// `%.<prec>g` as the UCRT prints it (gl_trace.rs's `fmt_g`, the same rules: C99, NaN as `nan`, `-nan(ind)` or `nan(snan)`,
/// infinity as `inf`; the digits from core's exact formatting, correctly rounded as the UCRT).
pub fn fmt_g(out: &mut Num, v: f64, prec: usize) {
    use core::fmt::Write;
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
    let mut e = Num::new();
    let _ = write!(e, "{:.*e}", p - 1, a);
    let eb = &e.b[..e.n];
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
        let mut f = Num::new();
        let _ = write!(f, "{:.*}", (p as i32 - 1 - x) as usize, a);
        let n = f.n;
        out.s(strip(&f.b[..n]));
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

/// The difftest's check of the number words against the C runtime: `kind` 0 `%.9g` of `f`, 1 `%lld` of `i`, 2 `0x%llx` of `i`,
/// 3 `%p` of `i`, 4 `%016llx` of `i`. Returns the length written into `out` (no NUL).
#[no_mangle]
pub unsafe extern "C" fn rs_ds_host_fmt(kind: c_int, f: f64, i: i64, out: *mut u8, cap: c_int) -> c_int {
    let mut t = Num::new();
    match kind {
        0 => fmt_g(&mut t, f, 9),
        1 => {
            t.d(i);
        }
        2 => {
            t.s(b"0x").x(i as u64, 0, false);
        }
        3 => {
            t.x(i as u64, 16, true);
        }
        _ => {
            t.x(i as u64, 16, false);
        }
    }
    let n = t.n.min(cap.max(0) as usize);
    core::ptr::copy_nonoverlapping(t.b.as_ptr(), out, n);
    n as c_int
}

// ---- creation and COM ----------------------------------------------------------------------------------------------------
unsafe fn create(name: &[u8], eax: bool, guid: *const c_void, out: *mut *mut c_void, outer: *mut c_void) -> HRESULT {
    let mut c = Line::begin(name, core::ptr::null());
    c.abytes(guid, 16);
    c.obj_word(outer);
    let mut ds: *mut c_void = core::ptr::null_mut();
    let r = if eax { EAXDirectSoundCreate(guid, &mut ds, outer) } else { DirectSoundCreate(guid, &mut ds, outer) };
    let p = if r >= 0 { rs_ds_host_wrap(b'D' as c_char, ds) } else { core::ptr::null_mut() };
    if !out.is_null() {
        *out = p;
    }
    c.resx(r);
    if !p.is_null() {
        c.obj_word(p);
    }
    r
}
#[no_mangle]
pub unsafe extern "system" fn ds_shim_DirectSoundCreate(guid: *const c_void, out: *mut *mut c_void, outer: *mut c_void) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_DirectSoundCreate(guid, out, outer));
    create(b"DirectSoundCreate", false, guid, out, outer)
}
#[no_mangle]
pub unsafe extern "system" fn ds_shim_EAXDirectSoundCreate(guid: *const c_void, out: *mut *mut c_void, outer: *mut c_void) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_EAXDirectSoundCreate(guid, out, outer));
    create(b"EAXDirectSoundCreate", true, guid, out, outer)
}
#[no_mangle]
pub unsafe extern "system" fn ds_shim_CoUninitialize() {
    cpp_or_rust!(cpp_ds_shim_CoUninitialize());
    let _c = Line::begin(b"CoUninitialize", core::ptr::null());
    CoUninitialize();
}

unsafe fn kind_of(iid: *const c_void) -> u8 {
    if iid.is_null() {
        return 0;
    }
    let g = core::slice::from_raw_parts(iid as *const u8, 16);
    if g == &IID_IDirectSound3DBuffer[..] {
        b'P'
    } else if g == &IID_IDirectSound3DListener[..] {
        b'L'
    } else if g == &IID_IKsPropertySet[..] {
        b'K'
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_query_interface(this: *mut c_void, iid: *const c_void, out: *mut *mut c_void) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_query_interface(this, iid, out));
    let mut c = Line::begin(b"query_interface", this);
    let kind = kind_of(iid);
    if kind != 0 {
        c.put(&[b' ', kind]);
    } else {
        c.abytes(iid, 16);
    }
    let mut o: *mut c_void = core::ptr::null_mut();
    let r = com!(real(this), 0, fn(*const c_void, *mut *mut c_void) -> HRESULT, iid, &mut o);
    let mut p = o;
    if r >= 0 && !o.is_null() {
        if kind != 0 {
            p = rs_ds_host_wrap(kind as c_char, o);
        } else {
            c.put(b" !unwrapped");
        }
    }
    if !out.is_null() {
        *out = p;
    }
    c.resx(r);
    if !p.is_null() && kind != 0 {
        c.obj_word(p);
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_add_ref(this: *mut c_void) -> u32 {
    cpp_or_rust!(cpp_ds_shim_add_ref(this));
    let mut c = Line::begin(b"add_ref", this);
    let r = com!(real(this), 1, fn() -> u32);
    c.res(r as i64);
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_release(this: *mut c_void) -> u32 {
    cpp_or_rust!(cpp_ds_shim_release(this));
    let mut c = Line::begin(b"release", this);
    let r = com!(real(this), 2, fn() -> u32);
    c.res(r as i64);
    r
}

// ---- IDirectSound ----------------------------------------------------------------------------------------------------------
/// A wave format's words: tag, channels, rate, bits and the hash of its bytes (with cbSize's extra bytes unless PCM), or null.
unsafe fn arg_format(c: &mut Line, f: *const c_void) {
    if f.is_null() {
        c.abytes(core::ptr::null(), 0);
        return;
    }
    let tag = rd16(f, off::WF_TAG);
    c.ai(tag as i64);
    c.ai(rd16(f, off::WF_CH) as i64);
    c.ai(rd32(f, off::WF_RATE) as i64);
    c.ai(rd16(f, off::WF_BITS) as i64);
    let extra = if tag != 1 { rd16(f, off::WF_CBSIZE) as usize } else { 0 };
    c.abytes(f, off::WF_SIZE + extra);
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ds_create_sound_buffer(this: *mut c_void, desc: *const c_void, out: *mut *mut c_void,
                                                        outer: *mut c_void) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ds_create_sound_buffer(this, desc, out, outer));
    let mut c = Line::begin(b"ds.create_sound_buffer", this);
    c.ax(if desc.is_null() { 0 } else { rd32(desc, off::BD_FLAGS) as u64 });
    c.ai(if desc.is_null() { -1 } else { rd32(desc, off::BD_BYTES) as i64 });
    arg_format(&mut c, if desc.is_null() { core::ptr::null() } else { rdp(desc, off::BD_FORMAT) as *const c_void });
    let mut b: *mut c_void = core::ptr::null_mut();
    let r = com!(real(this), 3, fn(*const c_void, *mut *mut c_void, *mut c_void) -> HRESULT, desc, &mut b, outer);
    let p = if r >= 0 { rs_ds_host_wrap(b'B' as c_char, b) } else { core::ptr::null_mut() };
    if !out.is_null() {
        *out = p;
    }
    c.resx(r);
    if !p.is_null() {
        c.obj_word(p);
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ds_duplicate_sound_buffer(this: *mut c_void, src: *mut c_void, out: *mut *mut c_void) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ds_duplicate_sound_buffer(this, src, out));
    let mut c = Line::begin(b"ds.duplicate_sound_buffer", this);
    c.obj_word(src);
    let mut b: *mut c_void = core::ptr::null_mut();
    let r = com!(real(this), 5, fn(*mut c_void, *mut *mut c_void) -> HRESULT, unwrap(src), &mut b);
    let p = if r >= 0 { rs_ds_host_wrap(b'B' as c_char, b) } else { core::ptr::null_mut() };
    if !out.is_null() {
        *out = p;
    }
    c.resx(r);
    if !p.is_null() {
        c.obj_word(p);
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ds_set_cooperative_level(this: *mut c_void, hwnd: *mut c_void, level: u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ds_set_cooperative_level(this, hwnd, level));
    let mut c = Line::begin(b"ds.set_cooperative_level", this);
    c.ai(level as i64); // the window is hashed for the recorder only, never written
    let r = com!(real(this), 6, fn(*mut c_void, u32) -> HRESULT, hwnd, level);
    c.resx(r);
    r
}

// ---- IDirectSoundBuffer ----------------------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn ds_shim_dsb_get_caps(this: *mut c_void, caps: *mut c_void) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_dsb_get_caps(this, caps));
    let mut c = Line::begin(b"dsb.get_caps", this);
    c.ai(if caps.is_null() { -1 } else { rd32(caps, off::BC_SIZE) as i64 });
    let r = com!(real(this), 3, fn(*mut c_void) -> HRESULT, caps);
    c.resx(r);
    if r >= 0 && !caps.is_null() {
        c.lx(rd32(caps, off::BC_FLAGS));
        c.lu(rd32(caps, off::BC_BYTES));
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_dsb_get_current_position(this: *mut c_void, play: *mut u32, write: *mut u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_dsb_get_current_position(this, play, write));
    let mut c = Line::begin(b"?dsb.get_current_position", this);
    c.ai(!play.is_null() as i64);
    c.ai(!write.is_null() as i64);
    let (mut pl, mut wr) = (0u32, 0u32);
    let r = com!(real(this), 4, fn(*mut u32, *mut u32) -> HRESULT,
                 if play.is_null() { core::ptr::null_mut() } else { &mut pl as *mut u32 },
                 if write.is_null() { core::ptr::null_mut() } else { &mut wr as *mut u32 });
    if !play.is_null() {
        *play = pl;
    }
    if !write.is_null() {
        *write = wr;
    }
    c.resx(r);
    c.ai(pl as i64);
    c.ai(wr as i64);
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_dsb_get_frequency(this: *mut c_void, freq: *mut u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_dsb_get_frequency(this, freq));
    let mut c = Line::begin(b"?dsb.get_frequency", this);
    let r = com!(real(this), 8, fn(*mut u32) -> HRESULT, freq);
    c.resx(r);
    if r >= 0 && !freq.is_null() {
        c.ai(*freq as i64);
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_dsb_get_status(this: *mut c_void, status: *mut u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_dsb_get_status(this, status));
    let mut c = Line::begin(b"?dsb.get_status", this);
    let r = com!(real(this), 9, fn(*mut u32) -> HRESULT, status);
    c.resx(r);
    if r >= 0 && !status.is_null() {
        c.ai(*status as i64);
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_dsb_lock(this: *mut c_void, offset: u32, bytes: u32, p1: *mut *mut c_void, n1: *mut u32,
                                          p2: *mut *mut c_void, n2: *mut u32, flags: u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_dsb_lock(this, offset, bytes, p1, n1, p2, n2, flags));
    let mut c = Line::begin(b"dsb.lock", this);
    c.ai(offset as i64);
    c.ai(bytes as i64);
    c.ai(flags as i64);
    c.ai(!p2.is_null() as i64);
    let r = com!(real(this), 11, fn(u32, u32, *mut *mut c_void, *mut u32, *mut *mut c_void, *mut u32, u32) -> HRESULT,
                 offset, bytes, p1, n1, p2, n2, flags);
    c.resx(r);
    if r >= 0 {
        ds_host_refill_lock(this);
        c.ai(if n1.is_null() { 0 } else { *n1 } as i64);
        c.ai(if n2.is_null() { 0 } else { *n2 } as i64);
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_dsb_unlock(this: *mut c_void, p1: *mut c_void, n1: u32, p2: *mut c_void, n2: u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_dsb_unlock(this, p1, n1, p2, n2));
    let mut c = Line::begin(b"dsb.unlock", this);
    c.ai(n1 as i64);
    c.ai(n2 as i64);
    let a = if p1.is_null() { 0 } else { n1 };
    let b = if p2.is_null() { 0 } else { n2 };
    if c.log {
        let h = fnv(fnv(FNV0, p1, a as usize), p2, b as usize);
        c.hash(h);
    }
    ds_host_refill_unlock(this, p1, a, p2, b);
    let r = com!(real(this), 19, fn(*mut c_void, u32, *mut c_void, u32) -> HRESULT, p1, n1, p2, n2);
    c.resx(r);
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_dsb_play(this: *mut c_void, reserved1: u32, priority: u32, flags: u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_dsb_play(this, reserved1, priority, flags));
    let mut c = Line::begin(b"dsb.play", this);
    c.ai(reserved1 as i64);
    c.ai(priority as i64);
    c.ai(flags as i64);
    let r = com!(real(this), 12, fn(u32, u32, u32) -> HRESULT, reserved1, priority, flags);
    c.resx(r);
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_dsb_set_format(this: *mut c_void, fmt: *const c_void) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_dsb_set_format(this, fmt));
    let mut c = Line::begin(b"dsb.set_format", this);
    arg_format(&mut c, fmt);
    let r = com!(real(this), 14, fn(*const c_void) -> HRESULT, fmt);
    c.resx(r);
    if c.rb {
        let mut back = [0u8; 64];
        let mut written = 0u32;
        let h = com!(real(this), 5, fn(*mut u8, u32, *mut u32) -> HRESULT, back.as_mut_ptr(), 64, &mut written);
        c.rb_hr(h);
        if h >= 0 {
            c.lu(written);
            c.hash(fnv(FNV0, back.as_ptr() as *const c_void, (written as usize).min(64)));
        }
    }
    r
}
/// A buffer's Set with one integer (volume, pan, frequency) and DsReadBack's Get.
unsafe fn set1(c: &mut Line, this: *mut c_void, set: usize, get: usize, v: i64, fwd: i64, unsigned: bool, skip_word: bool) -> HRESULT {
    if !skip_word {
        c.ai(v);
    }
    let r = if unsigned {
        com!(real(this), set, fn(u32) -> HRESULT, fwd as u32)
    } else {
        com!(real(this), set, fn(i32) -> HRESULT, fwd as i32)
    };
    c.resx(r);
    if c.rb {
        let mut back = 0u32;
        let h = com!(real(this), get, fn(*mut u32) -> HRESULT, &mut back);
        c.rb_hr(h);
        if h >= 0 {
            c.ai(if unsigned { back as i64 } else { back as i32 as i64 });
        }
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_dsb_set_volume(this: *mut c_void, v: i32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_dsb_set_volume(this, v));
    let mut c = Line::begin(b"dsb.set_volume", this);
    // fault 1: the device gets another volume than the game asked for (the line shows the game's)
    let fwd = if fault() == 1 { if v > -9000 { v - 100 } else { v + 100 } } else { v };
    set1(&mut c, this, 15, 6, v as i64, fwd as i64, false, false)
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_dsb_set_pan(this: *mut c_void, v: i32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_dsb_set_pan(this, v));
    let mut c = Line::begin(b"dsb.set_pan", this);
    // fault 2: the pan word left out of the line
    set1(&mut c, this, 16, 7, v as i64, v as i64, false, fault() == 2)
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_dsb_set_frequency(this: *mut c_void, v: u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_dsb_set_frequency(this, v));
    let mut c = Line::begin(b"dsb.set_frequency", this);
    set1(&mut c, this, 17, 8, v as i64, v as i64, true, false)
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_dsb_stop(this: *mut c_void) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_dsb_stop(this));
    let mut c = Line::begin(b"dsb.stop", this);
    let r = com!(real(this), 18, fn() -> HRESULT);
    c.resx(r);
    r
}

// ---- IDirectSound3DBuffer / IDirectSound3DListener ---------------------------------------------------------------------------
unsafe fn f1(name: &[u8], this: *mut c_void, d: f32, apply: u32, set: usize, get: usize) -> HRESULT {
    let mut c = Line::begin(name, this);
    c.af(d);
    c.ai(apply as i64);
    let r = com!(real(this), set, fn(f32, u32) -> HRESULT, d, apply);
    c.resx(r);
    if c.rb {
        let mut back = 0f32;
        let h = com!(real(this), get, fn(*mut f32) -> HRESULT, &mut back);
        c.rb_hr(h);
        if h >= 0 {
            c.af(back);
        }
    }
    r
}
unsafe fn f3(name: &[u8], this: *mut c_void, x: f32, y: f32, z: f32, apply: u32, set: usize, get: usize, skip_z: bool) -> HRESULT {
    let mut c = Line::begin(name, this);
    c.af(x);
    c.af(y);
    if !skip_z {
        c.af(z);
    }
    c.ai(apply as i64);
    let r = com!(real(this), set, fn(f32, f32, f32, u32) -> HRESULT, x, y, z, apply);
    c.resx(r);
    if c.rb {
        let mut back = [0f32; 3];
        let h = com!(real(this), get, fn(*mut f32) -> HRESULT, back.as_mut_ptr());
        c.rb_hr(h);
        if h >= 0 {
            c.af(back[0]);
            c.af(back[1]);
            c.af(back[2]);
        }
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ds3db_set_max_distance(this: *mut c_void, d: f32, apply: u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ds3db_set_max_distance(this, d, apply));
    f1(b"ds3db.set_max_distance", this, d, apply, 16, 7)
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ds3db_set_min_distance(this: *mut c_void, d: f32, apply: u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ds3db_set_min_distance(this, d, apply));
    f1(b"ds3db.set_min_distance", this, d, apply, 17, 8)
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ds3db_set_mode(this: *mut c_void, mode: u32, apply: u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ds3db_set_mode(this, mode, apply));
    let mut c = Line::begin(b"ds3db.set_mode", this);
    c.ai(mode as i64);
    c.ai(apply as i64);
    let r = com!(real(this), 18, fn(u32, u32) -> HRESULT, mode, apply);
    c.resx(r);
    if c.rb {
        let mut back = 0u32;
        let h = com!(real(this), 9, fn(*mut u32) -> HRESULT, &mut back);
        c.rb_hr(h);
        if h >= 0 {
            c.ai(back as i64);
        }
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ds3db_set_position(this: *mut c_void, x: f32, y: f32, z: f32, apply: u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ds3db_set_position(this, x, y, z, apply));
    f3(b"ds3db.set_position", this, x, y, z, apply, 19, 10, false)
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ds3db_set_velocity(this: *mut c_void, x: f32, y: f32, z: f32, apply: u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ds3db_set_velocity(this, x, y, z, apply));
    f3(b"ds3db.set_velocity", this, x, y, z, apply, 20, 11, false)
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ds3dl_set_doppler_factor(this: *mut c_void, f: f32, apply: u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ds3dl_set_doppler_factor(this, f, apply));
    f1(b"ds3dl.set_doppler_factor", this, f, apply, 12, 5)
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ds3dl_set_rolloff_factor(this: *mut c_void, f: f32, apply: u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ds3dl_set_rolloff_factor(this, f, apply));
    f1(b"ds3dl.set_rolloff_factor", this, f, apply, 15, 8)
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ds3dl_set_position(this: *mut c_void, x: f32, y: f32, z: f32, apply: u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ds3dl_set_position(this, x, y, z, apply));
    f3(b"ds3dl.set_position", this, x, y, z, apply, 14, 7, false)
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ds3dl_set_velocity(this: *mut c_void, x: f32, y: f32, z: f32, apply: u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ds3dl_set_velocity(this, x, y, z, apply));
    f3(b"ds3dl.set_velocity", this, x, y, z, apply, 16, 9, false)
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ds3dl_set_orientation(this: *mut c_void, fx: f32, fy: f32, fz: f32, tx: f32, ty: f32, tz: f32,
                                                       apply: u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ds3dl_set_orientation(this, fx, fy, fz, tx, ty, tz, apply));
    let mut c = Line::begin(b"ds3dl.set_orientation", this);
    for v in [fx, fy, fz, tx, ty, tz] {
        c.af(v);
    }
    c.ai(apply as i64);
    let r = com!(real(this), 13, fn(f32, f32, f32, f32, f32, f32, u32) -> HRESULT, fx, fy, fz, tx, ty, tz, apply);
    c.resx(r);
    if c.rb {
        let mut front = [0f32; 3];
        let mut top = [0f32; 3];
        let h = com!(real(this), 6, fn(*mut f32, *mut f32) -> HRESULT, front.as_mut_ptr(), top.as_mut_ptr());
        c.rb_hr(h);
        if h >= 0 {
            for v in [front[0], front[1], front[2], top[0], top[1], top[2]] {
                c.af(v);
            }
        }
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ds3dl_commit_deferred_settings(this: *mut c_void) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ds3dl_commit_deferred_settings(this));
    let mut c = Line::begin(b"ds3dl.commit_deferred_settings", this);
    let r = com!(real(this), 17, fn() -> HRESULT);
    c.resx(r);
    r
}

// ---- IKsPropertySet (EAX) ----------------------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ksps_get(this: *mut c_void, set: *const c_void, id: u32, inst: *mut c_void, inst_len: u32,
                                          data: *mut c_void, len: u32, returned: *mut u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ksps_get(this, set, id, inst, inst_len, data, len, returned));
    let mut c = Line::begin(b"ksps.get", this);
    c.abytes(set, 16);
    c.ai(id as i64);
    c.abytes(inst, if inst.is_null() { 0 } else { inst_len as usize });
    c.ai(len as i64);
    let mut ret = 0u32;
    let r = com!(real(this), 3, fn(*const c_void, u32, *mut c_void, u32, *mut c_void, u32, *mut u32) -> HRESULT,
                 set, id, inst, inst_len, data, len, &mut ret);
    if !returned.is_null() {
        *returned = ret;
    }
    c.resx(r);
    c.ai(ret as i64);
    c.hash_word(data, if r >= 0 { len as usize } else { 0 });
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ksps_set(this: *mut c_void, set: *const c_void, id: u32, inst: *mut c_void, inst_len: u32,
                                          data: *mut c_void, len: u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ksps_set(this, set, id, inst, inst_len, data, len));
    let mut c = Line::begin(b"ksps.set", this);
    c.abytes(set, 16);
    c.ai(id as i64);
    c.abytes(inst, if inst.is_null() { 0 } else { inst_len as usize });
    c.abytes(data, len as usize);
    let r = com!(real(this), 4, fn(*const c_void, u32, *mut c_void, u32, *mut c_void, u32) -> HRESULT, set, id, inst, inst_len, data, len);
    c.resx(r);
    if c.rb && len <= 512 {
        let mut back = [0u8; 512];
        let mut ret = 0u32;
        let h = com!(real(this), 3, fn(*const c_void, u32, *mut c_void, u32, *mut c_void, u32, *mut u32) -> HRESULT,
                     set, id, inst, inst_len, back.as_mut_ptr() as *mut c_void, len, &mut ret);
        c.rb_hr(h);
        if h >= 0 {
            c.lu(ret);
            c.hash(fnv(FNV0, back.as_ptr() as *const c_void, len as usize));
        }
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_ksps_query_support(this: *mut c_void, set: *const c_void, id: u32, support: *mut u32) -> HRESULT {
    cpp_or_rust!(cpp_ds_shim_ksps_query_support(this, set, id, support));
    let mut c = Line::begin(b"ksps.query_support", this);
    c.abytes(set, 16);
    c.ai(id as i64);
    let mut s = 0u32;
    let r = com!(real(this), 5, fn(*const c_void, u32, *mut u32) -> HRESULT, set, id, &mut s);
    if !support.is_null() {
        *support = s;
    }
    c.resx(r);
    c.ai(s as i64);
    r
}

/// The slots the sound units never call: a "!unshimmed" line, E_NOTIMPL (extra arguments are harmless on x64).
pub unsafe extern "C" fn ds_rs_unshimmed(this: *mut c_void) -> HRESULT {
    cpp_or_rust!(cpp_ds_unshimmed(this));
    let mut c = Line::begin(b"!unshimmed", this);
    c.put(b" = E_NOTIMPL");
    HR_NOTIMPL
}

// ---- ACM -------------------------------------------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn ds_shim_acmGetVersion() -> u32 {
    cpp_or_rust!(cpp_ds_shim_acmGetVersion());
    let mut c = Line::begin(b"acmGetVersion", core::ptr::null());
    let r = acmGetVersion();
    c.resx(r as i32);
    r
}
/// The enumeration's callback and the caller's instance, handed to the trampoline as its instance (the C++ keeps the callback
/// in a thread_local; acmDriverEnum calls back on the calling thread, before it returns).
#[repr(C)]
struct EnumCtx {
    f: unsafe extern "system" fn(*mut c_void, usize, u32) -> i32,
    instance: usize,
}
unsafe extern "system" fn enum_tramp(id: *mut c_void, instance: usize, support: u32) -> i32 {
    let ctx = &*(instance as *const EnumCtx);
    let mut c = Line::begin(b"acm_enum_callback", core::ptr::null());
    ds_host_handle_add(b'i' as c_char, id); // the driver ids by the order of the enumeration
    c.hword(b'i', id);
    c.ax(support as u64);
    let r = (ctx.f)(id, ctx.instance, support);
    c.res(r as i64);
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_acmDriverEnum(f: *const c_void, instance: usize, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_acmDriverEnum(f, instance, flags));
    let mut c = Line::begin(b"acmDriverEnum", core::ptr::null());
    c.ai(instance as i64);
    c.ax(flags as u64);
    if f.is_null() {
        let r = acmDriverEnum(core::ptr::null(), instance, flags);
        c.res(r as i64);
        return r;
    }
    let ctx = EnumCtx { f: core::mem::transmute::<*const c_void, unsafe extern "system" fn(*mut c_void, usize, u32) -> i32>(f), instance };
    let r = acmDriverEnum(enum_tramp as *const c_void, &ctx as *const EnumCtx as usize, flags);
    c.res(r as i64);
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_acmDriverDetailsA(id: *mut c_void, details: *mut c_void, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_acmDriverDetailsA(id, details, flags));
    let mut c = Line::begin(b"acmDriverDetails", core::ptr::null());
    c.hword(b'i', id);
    c.ai(if details.is_null() { -1 } else { rd32(details, off::DD_STRUCT) as i64 });
    c.ax(flags as u64);
    let r = acmDriverDetailsA(id, details, flags);
    c.res(r as i64);
    if r == 0 && !details.is_null() {
        c.astr((details as *const u8).add(off::DD_SHORTNAME) as *const c_char);
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_acmMetrics(obj: *mut c_void, metric: u32, out: *mut c_void) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_acmMetrics(obj, metric, out));
    let mut c = Line::begin(b"acmMetrics", core::ptr::null());
    c.hword(b'i', obj);
    c.ai(metric as i64);
    let r = acmMetrics(obj, metric, out);
    c.res(r as i64);
    if r == 0 && !out.is_null() {
        c.ai(*(out as *const u32) as i64);
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_acmDriverOpen(out: *mut *mut c_void, id: *mut c_void, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_acmDriverOpen(out, id, flags));
    let mut c = Line::begin(b"acmDriverOpen", core::ptr::null());
    c.hword(b'i', id);
    c.ax(flags as u64);
    let r = acmDriverOpen(out, id, flags);
    c.res(r as i64);
    if r == 0 && !out.is_null() {
        ds_host_handle_add(b'r' as c_char, *out);
        c.hword(b'r', *out);
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_acmDriverPriority(id: *mut c_void, priority: u32, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_acmDriverPriority(id, priority, flags));
    let mut c = Line::begin(b"acmDriverPriority", core::ptr::null());
    c.hword(b'i', id);
    c.ai(priority as i64);
    c.ax(flags as u64);
    let r = acmDriverPriority(id, priority, flags);
    c.res(r as i64);
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_acmDriverClose(h: *mut c_void, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_acmDriverClose(h, flags));
    let mut c = Line::begin(b"acmDriverClose", core::ptr::null());
    c.hword(b'r', h);
    c.ax(flags as u64);
    let r = acmDriverClose(h, flags);
    c.res(r as i64);
    if r == 0 {
        ds_host_handle_remove(b'r' as c_char, h);
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_acmStreamOpen(out: *mut *mut c_void, drv: *mut c_void, src: *mut c_void, dst: *mut c_void,
                                               filter: *mut c_void, callback: usize, instance: usize, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_acmStreamOpen(out, drv, src, dst, filter, callback, instance, flags));
    let mut c = Line::begin(b"acmStreamOpen", core::ptr::null());
    c.hword(b'r', drv);
    arg_format(&mut c, src);
    arg_format(&mut c, dst);
    c.ai(!filter.is_null() as i64);
    c.ai((callback != 0) as i64);
    c.ai(instance as i64);
    c.ax(flags as u64);
    let r = acmStreamOpen(out, drv, src, dst, filter, callback, instance, flags);
    c.res(r as i64);
    if r == 0 && !out.is_null() {
        ds_host_handle_add(b'a' as c_char, *out);
        c.hword(b'a', *out);
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_acmStreamClose(s: *mut c_void, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_acmStreamClose(s, flags));
    let mut c = Line::begin(b"acmStreamClose", core::ptr::null());
    c.hword(b'a', s);
    c.ax(flags as u64);
    let r = acmStreamClose(s, flags);
    c.res(r as i64);
    if r == 0 {
        ds_host_handle_remove(b'a' as c_char, s);
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_acmStreamSize(s: *mut c_void, input: u32, output: *mut u32, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_acmStreamSize(s, input, output, flags));
    let mut c = Line::begin(b"acmStreamSize", core::ptr::null());
    c.hword(b'a', s);
    c.ai(input as i64);
    c.ax(flags as u64);
    let r = acmStreamSize(s, input, output, flags);
    c.res(r as i64);
    if r == 0 && !output.is_null() {
        c.ai(*output as i64);
    }
    r
}
/// The header's words (the C++ `ds_arg_header`): its size, status, source and destination lengths, or null.
unsafe fn arg_header(c: &mut Line, h: *const c_void) {
    if h.is_null() {
        c.abytes(core::ptr::null(), 0);
        return;
    }
    c.ai(rd32(h, off::SH_STRUCT) as i64);
    c.ax(rd32(h, off::SH_STATUS) as u64);
    c.ai(rd32(h, off::SH_SRCLEN) as i64);
    c.ai(rd32(h, off::SH_DSTLEN) as i64);
}
/// After the call (`ds_header_out`): its status and the lengths used.
unsafe fn header_out(c: &mut Line, h: *const c_void) {
    if h.is_null() {
        return;
    }
    c.lx(rd32(h, off::SH_STATUS));
    c.lu(rd32(h, off::SH_SRCUSED));
    c.lu(rd32(h, off::SH_DSTUSED));
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_acmStreamPrepareHeader(s: *mut c_void, h: *mut c_void, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_acmStreamPrepareHeader(s, h, flags));
    let mut c = Line::begin(b"acmStreamPrepareHeader", core::ptr::null());
    c.hword(b'a', s);
    arg_header(&mut c, h);
    c.ax(flags as u64);
    let r = acmStreamPrepareHeader(s, h, flags);
    c.res(r as i64);
    header_out(&mut c, h);
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_acmStreamConvert(s: *mut c_void, h: *mut c_void, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_acmStreamConvert(s, h, flags));
    let mut c = Line::begin(b"acmStreamConvert", core::ptr::null());
    c.hword(b'a', s);
    arg_header(&mut c, h);
    c.ax(flags as u64);
    if !h.is_null() {
        c.abytes(rdp(h, off::SH_SRC) as *const c_void, rd32(h, off::SH_SRCLEN) as usize); // the source data
    }
    let r = acmStreamConvert(s, h, flags);
    c.res(r as i64);
    if !h.is_null() {
        header_out(&mut c, h);
        let dst = rdp(h, off::SH_DST) as *const c_void;
        let used = rd32(h, off::SH_DSTUSED) as usize;
        c.hash_word(dst, if r == 0 { used } else { 0 });
        if r == 0 {
            // before the log's window too: the blocks count from the stream's opening
            ds_host_hblocks(b'a' as c_char, s, dst, used);
            ds_host_refill_convert(s, used);
        }
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_acmStreamUnprepareHeader(s: *mut c_void, h: *mut c_void, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_acmStreamUnprepareHeader(s, h, flags));
    let mut c = Line::begin(b"acmStreamUnprepareHeader", core::ptr::null());
    c.hword(b'a', s);
    arg_header(&mut c, h);
    c.ax(flags as u64);
    let r = acmStreamUnprepareHeader(s, h, flags);
    c.res(r as i64);
    header_out(&mut c, h);
    r
}

// ---- mmio ----------------------------------------------------------------------------------------------------------------------
const MMIO_FINDCHUNK: u32 = 0x10;
const MMIO_FINDRIFF: u32 = 0x20;
const MMIO_FINDLIST: u32 = 0x40;

#[no_mangle]
pub unsafe extern "C" fn ds_shim_mmioOpenA(path: *mut c_char, info: *mut c_void, flags: u32) -> *mut c_void {
    cpp_or_rust!(cpp_ds_shim_mmioOpenA(path, info, flags));
    let mut c = Line::begin(b"mmioOpen", core::ptr::null());
    c.astr(path);
    c.ai(!info.is_null() as i64);
    c.ax(flags as u64);
    let h = mmioOpenA(path, info, flags);
    if !h.is_null() {
        ds_host_handle_add(b'm' as c_char, h);
        c.put(b" =");
        c.hword(b'm', h);
    } else {
        c.put(b" = null");
    }
    h
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_mmioClose(h: *mut c_void, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_mmioClose(h, flags));
    let mut c = Line::begin(b"mmioClose", core::ptr::null());
    c.hword(b'm', h);
    c.ax(flags as u64);
    let r = mmioClose(h, flags);
    c.res(r as i64);
    ds_host_handle_remove(b'm' as c_char, h);
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_mmioSeek(h: *mut c_void, offset: i32, origin: c_int) -> i32 {
    cpp_or_rust!(cpp_ds_shim_mmioSeek(h, offset, origin));
    let mut c = Line::begin(b"mmioSeek", core::ptr::null());
    c.hword(b'm', h);
    c.ai(offset as i64);
    c.ai(origin as i64);
    // fault 3: a seek from the start lands 2 bytes further (the line shows the game's offset)
    let fwd = if fault() == 3 && origin == 0 { offset.wrapping_add(2) } else { offset };
    let r = mmioSeek(h, fwd, origin);
    c.res(r as i64);
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_mmioRead(h: *mut c_void, buf: *mut c_char, n: i32) -> i32 {
    cpp_or_rust!(cpp_ds_shim_mmioRead(h, buf, n));
    let mut c = Line::begin(b"mmioRead", core::ptr::null());
    c.hword(b'm', h);
    c.ai(n as i64);
    let r = mmioRead(h, buf, n);
    c.res(r as i64);
    let got = if r > 0 { r as usize } else { 0 };
    c.hash_word(buf as *const c_void, got);
    ds_host_hblocks(b'm' as c_char, h, buf as *const c_void, got);
    r
}
/// A chunk's words (the C++ `ds_arg_ck`): id, type, size, data offset, or null.
unsafe fn arg_ck(c: &mut Line, ck: *const c_void) {
    if ck.is_null() {
        c.abytes(core::ptr::null(), 0);
        return;
    }
    c.ax(rd32(ck, off::CK_ID) as u64);
    c.ax(rd32(ck, off::CK_TYPE) as u64);
    c.ai(rd32(ck, off::CK_SIZE) as i64);
    c.ai(rd32(ck, off::CK_OFFSET) as i64);
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_mmioDescend(h: *mut c_void, ck: *mut c_void, parent: *const c_void, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_mmioDescend(h, ck, parent, flags));
    let mut c = Line::begin(b"mmioDescend", core::ptr::null());
    c.hword(b'm', h);
    c.ax(flags as u64);
    if !ck.is_null() {
        // the chunk asked for (the rest of *ck is output)
        c.ax(if flags & MMIO_FINDCHUNK != 0 { rd32(ck, off::CK_ID) as u64 } else { 0 });
        c.ax(if flags & (MMIO_FINDRIFF | MMIO_FINDLIST) != 0 { rd32(ck, off::CK_TYPE) as u64 } else { 0 });
    }
    arg_ck(&mut c, parent);
    let r = mmioDescend(h, ck, parent, flags);
    c.res(r as i64);
    if !ck.is_null() {
        c.put(b" ->");
        c.lx(rd32(ck, off::CK_ID));
        c.lu(rd32(ck, off::CK_SIZE));
        c.lu(rd32(ck, off::CK_OFFSET));
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_mmioAscend(h: *mut c_void, ck: *mut c_void, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_mmioAscend(h, ck, flags));
    let mut c = Line::begin(b"mmioAscend", core::ptr::null());
    c.hword(b'm', h);
    arg_ck(&mut c, ck);
    c.ax(flags as u64);
    let r = mmioAscend(h, ck, flags);
    c.res(r as i64);
    r
}
/// The buffer pointers of an MMIOINFO as offsets from pchBuffer (the C++ `ds_arg_info`), or null.
unsafe fn arg_info(c: &mut Line, i: *const c_void) {
    if i.is_null() {
        c.abytes(core::ptr::null(), 0);
        return;
    }
    let b = rdp(i, off::MI_BUFFER);
    c.ai(if b.is_null() { -1 } else { rdp(i, off::MI_NEXT).offset_from(b) as i64 });
    c.ai(if b.is_null() { -1 } else { rdp(i, off::MI_ENDREAD).offset_from(b) as i64 });
}
/// After GetInfo / Advance (`ds_info_out`): the offsets and the hash of the bytes from pchNext to pchEndRead.
unsafe fn info_out(c: &mut Line, i: *const c_void, r: MMRESULT) {
    if i.is_null() || r != 0 {
        return;
    }
    let b = rdp(i, off::MI_BUFFER);
    let (nx, er) = if b.is_null() {
        (0i64, 0i64)
    } else {
        (rdp(i, off::MI_NEXT).offset_from(b) as i64, rdp(i, off::MI_ENDREAD).offset_from(b) as i64)
    };
    c.ai(nx);
    c.ai(er);
    c.hash_word(rdp(i, off::MI_NEXT) as *const c_void, if !b.is_null() && er > nx { (er - nx) as usize } else { 0 });
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_mmioGetInfo(h: *mut c_void, info: *mut c_void, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_mmioGetInfo(h, info, flags));
    let mut c = Line::begin(b"mmioGetInfo", core::ptr::null());
    c.hword(b'm', h);
    c.ax(flags as u64);
    let r = mmioGetInfo(h, info, flags);
    c.res(r as i64);
    info_out(&mut c, info, r);
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_mmioAdvance(h: *mut c_void, info: *mut c_void, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_mmioAdvance(h, info, flags));
    let mut c = Line::begin(b"mmioAdvance", core::ptr::null());
    c.hword(b'm', h);
    arg_info(&mut c, info);
    c.ax(flags as u64);
    let r = mmioAdvance(h, info, flags);
    c.res(r as i64);
    info_out(&mut c, info, r);
    if r == 0 && !info.is_null() {
        let b = rdp(info, off::MI_BUFFER);
        let (nx, er) = (rdp(info, off::MI_NEXT), rdp(info, off::MI_ENDREAD));
        if !b.is_null() && er > nx {
            ds_host_hblocks(b'm' as c_char, h, nx as *const c_void, er.offset_from(nx) as usize);
        }
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_mmioSetInfo(h: *mut c_void, info: *const c_void, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_mmioSetInfo(h, info, flags));
    let mut c = Line::begin(b"mmioSetInfo", core::ptr::null());
    c.hword(b'm', h);
    arg_info(&mut c, info);
    c.ax(flags as u64);
    let r = mmioSetInfo(h, info, flags);
    c.res(r as i64);
    r
}

// ---- the multimedia timer ----------------------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn ds_shim_timeSetEvent(delay: u32, resolution: u32, f: *const c_void, user: usize, flags: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_timeSetEvent(delay, resolution, f, user, flags));
    let mut c = Line::begin(b"timeSetEvent", core::ptr::null());
    c.ai(delay as i64);
    c.ai(resolution as i64);
    c.ai(user as i64);
    c.ax(flags as u64); // not the callback: the C++'s and the Rust's differ
    let r = timeSetEvent(delay, resolution, f, user, flags); // the unit's callback, passed through
    if r != 0 {
        ds_host_handle_add(b't' as c_char, r as usize as *const c_void);
        c.put(b" =");
        c.hword(b't', r as usize as *const c_void);
    } else {
        c.put(b" = 0");
    }
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_timeKillEvent(id: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_timeKillEvent(id));
    let mut c = Line::begin(b"timeKillEvent", core::ptr::null());
    c.hword(b't', id as usize as *const c_void);
    let r = timeKillEvent(id); // waits for a running callback: no lock is held here
    c.res(r as i64);
    ds_host_handle_remove(b't' as c_char, id as usize as *const c_void);
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_timeBeginPeriod(period: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_timeBeginPeriod(period));
    let mut c = Line::begin(b"timeBeginPeriod", core::ptr::null());
    c.ai(period as i64);
    let r = timeBeginPeriod(period);
    c.res(r as i64);
    r
}
#[no_mangle]
pub unsafe extern "C" fn ds_shim_timeEndPeriod(period: u32) -> MMRESULT {
    cpp_or_rust!(cpp_ds_shim_timeEndPeriod(period));
    let mut c = Line::begin(b"timeEndPeriod", core::ptr::null());
    c.ai(period as i64);
    let r = timeEndPeriod(period);
    c.res(r as i64);
    r
}
