//! The shared helpers of the Rust port's modules (2026-12-13; src/rust/notes/README.md, "Shared helpers"). The C++
//! side's counterpart is src/decomp/include/engine/rust/rust_glue.h.
//!
//! Pure Rust: no `extern` item, no C++ global, no cargo feature needed, so every build of the crate has it (the
//! pilot's difftest builds without the feature `search`) and so do the stand-alone crate roots of the matrix and
//! khosani_lab difftests, which include this file by path. One exception since round 14 (2026-12-22): the switches'
//! twins (`rust_traces`, below) call the host's C accessors, but only with the feature `search` outside `cargo test`;
//! everywhere else they read a settable stand-in.
//!
//! - `rs_counters!`: a module's call counters, the C ABI static the glue's report reads. It must be 16-byte aligned:
//!   clang assumes an `extern` array of 16 bytes or more is, and sums it with `movdqa`; Rust's own alignment of a
//!   `[u64; N]` is 8, and that crashed the merged build on 2026-12-13.
//! - The rounding helpers the C++'s float semantics need (the 64-bit build compiles with `-ffp-eval-method=double`:
//!   docs/future/rust-port.md, "The floating point"): x86's truncating conversion, floor / ceil to int, SSE2's sqrt.
//!   The widening `w` stays in each module, because each module's negative control switches its precision.

/// The C runtime's formatting and number reading in Rust (round 15): `crate::glue::cfmt`. Named here, by path, so that
/// every stand-alone difftest root that includes the helpers has it.
#[path = "cfmt.rs"]
pub mod cfmt;

/// A module's counters: `rs_counters!(rs_<module>_counters, <Type>, N)` defines the 16-byte aligned
/// `#[repr(C)] struct <Type>([u64; N])`, the `#[no_mangle]` static the C++ declares as
/// `extern "C" unsigned long long rs_<module>_counters[N]`, and `count(i)`, one add to slot i (an `unsafe fn`;
/// with `safe` first, a safe one). Slots past the functions may count events (khosani_lab, pathfinding do).
macro_rules! rs_counters {
    ($sym:ident, $ty:ident, $n:expr) => {
        rs_counters!(@define $sym, $ty, $n);
        #[inline(always)]
        #[allow(dead_code)]
        unsafe fn count(i: usize) {
            let p = core::ptr::addr_of_mut!($sym) as *mut u64;
            *p.add(i) += 1;
        }
    };
    (safe $sym:ident, $ty:ident, $n:expr) => {
        rs_counters!(@define $sym, $ty, $n);
        #[inline(always)]
        #[allow(dead_code)]
        fn count(i: usize) {
            // One add per call; a lost count (another thread) would be harmless.
            unsafe {
                let p = core::ptr::addr_of_mut!($sym) as *mut u64;
                *p.add(i) += 1;
            }
        }
    };
    (@define $sym:ident, $ty:ident, $n:expr) => {
        #[repr(C, align(16))]
        pub struct $ty(pub [u64; $n]);
        #[no_mangle]
        pub static mut $sym: $ty = $ty([0; $n]);
        const _: () = assert!(core::mem::align_of::<$ty>() == 16 && core::mem::size_of::<$ty>() >= 8 * $n);
    };
}

/// x86 cvttsd2si: truncation, i32::MIN (0x80000000, "integer indefinite") when out of range or NaN, where Rust's
/// `as i32` saturates. The crate feature naive_int (an experiment of the pilot's difftest only) uses Rust's `as`.
#[inline(always)]
pub fn cvtt(x: f64) -> i32 {
    if cfg!(feature = "naive_int") {
        return x as i32;
    }
    if x > -2147483649.0 && x < 2147483648.0 {
        x as i32
    } else {
        i32::MIN
    }
}

/// cvtt(floor(x)) (C's floor, then the int conversion; floorf of a float gives the same value).
pub fn floor_i32(x: impl Into<f64>) -> i32 {
    let x: f64 = x.into();
    if cfg!(feature = "naive_int") {
        let t = x as i32;
        return if (t as f64) > x { t.saturating_sub(1) } else { t };
    }
    if !(x > -2147483649.0 && x < 2147483648.0) {
        return i32::MIN;
    }
    let t = x as i32;
    if (t as f64) > x {
        if t == i32::MIN {
            i32::MIN // floor is -2^31 - 1: out of range
        } else {
            t - 1
        }
    } else {
        t
    }
}

/// cvtt(ceil(x)).
pub fn ceil_i32(x: impl Into<f64>) -> i32 {
    let x: f64 = x.into();
    if cfg!(feature = "naive_int") {
        let t = x as i32;
        return if (t as f64) < x { t.saturating_add(1) } else { t };
    }
    if !(x > -2147483649.0 && x < 2147483648.0) {
        return i32::MIN;
    }
    let t = x as i32;
    if (t as f64) < x {
        if t == i32::MAX {
            i32::MIN // ceil is 2^31: out of range
        } else {
            t + 1
        }
    } else {
        t
    }
}

/// C's sqrt (double) as clang emits it where it knows errno cannot be set (a sum of squares): SSE2's sqrtsd (core
/// has no sqrt without std). For a sqrt that may see a negative argument with math-errno, see matrix.rs's
/// sqrt_errno.
#[inline(always)]
pub fn sqrt_f64(x: f64) -> f64 {
    #[cfg(target_arch = "x86_64")]
    {
        use core::arch::x86_64::{_mm_cvtsd_f64, _mm_set_sd, _mm_sqrt_pd};
        #[allow(unused_unsafe)]
        unsafe {
            _mm_cvtsd_f64(_mm_sqrt_pd(_mm_set_sd(x)))
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        compile_error!("the Rust port is x86_64 only (the 64-bit player build)")
    }
}

/// fabsf (the sign bit cleared; a NaN keeps its payload).
#[inline(always)]
pub fn fabsf(x: f32) -> f32 {
    f32::from_bits(x.to_bits() & 0x7fff_ffff)
}

// ---- Round 14's switches (2026-12-22, src/rust/notes/round14-plan.md, step 0) ----
// The host reads them once at start-up (src/decomp/modern/host.cpp, modern_host_init; 0 when SummonerFix is loaded); these
// are the Rust twins of its C accessors (include/modern/modern.h). The only `extern` items of this file, and only with the
// feature `search` outside `cargo test`: the stand-alone difftest roots that include this file by path (no feature) and the
// crate's unit tests get a settable stand-in instead (`set_test_switches`), so they link no C++. `#[inline]`: a library
// that never calls them has no reference to the C symbols.

/// `[Debug] RustTraces`: 0, the C++ writer only (the default in every build in stage 1); 1, the Rust writer only; 2, both.
pub const TRACES_CPP: i32 = 0;
pub const TRACES_RUST: i32 = 1;
pub const TRACES_BOTH: i32 = 2;

#[cfg(all(feature = "search", not(test)))]
extern "C" {
    fn modern_rust_traces() -> i32;
}

/// `[Debug] RustTraces` (0, 1 or 2; host.cpp clamps anything else to 0).
#[cfg(all(feature = "search", not(test)))]
#[inline]
pub fn rust_traces() -> i32 {
    unsafe { modern_rust_traces() }
}

#[cfg(not(all(feature = "search", not(test))))]
static TEST_RUST_TRACES: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(0);

/// `[Debug] RustTraces`: the stand-in's value (0 until `set_test_switches`).
#[cfg(not(all(feature = "search", not(test))))]
#[inline]
pub fn rust_traces() -> i32 {
    TEST_RUST_TRACES.load(core::sync::atomic::Ordering::Relaxed)
}

/// Unit tests and stand-alone difftests only: the value `rust_traces()` returns.
#[cfg(not(all(feature = "search", not(test))))]
#[allow(dead_code)]
pub fn set_test_switches(traces: i32) {
    TEST_RUST_TRACES.store(traces, core::sync::atomic::Ordering::Relaxed);
}

// `[Debug] RustHost` (step 0 item 1): 1 the Rust host (the default in builds with RUST_HOST, i.e. --rust), 0 the C++ host. Stage 1:
// nothing behind it yet.
#[cfg(all(feature = "search", not(test)))]
extern "C" {
    fn modern_rust_host() -> i32;
}

/// `[Debug] RustHost` (0 or 1).
#[cfg(all(feature = "search", not(test)))]
#[inline]
#[allow(dead_code)]
pub fn rust_host() -> i32 {
    unsafe { modern_rust_host() }
}

#[cfg(not(all(feature = "search", not(test))))]
static TEST_RUST_HOST: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(0);

/// `[Debug] RustHost`: the stand-in's value (0 until `set_test_rust_host`).
#[cfg(not(all(feature = "search", not(test))))]
#[inline]
#[allow(dead_code)]
pub fn rust_host() -> i32 {
    TEST_RUST_HOST.load(core::sync::atomic::Ordering::Relaxed)
}

/// Unit tests and stand-alone difftests only: the value `rust_host()` returns.
#[cfg(not(all(feature = "search", not(test))))]
#[allow(dead_code)]
pub fn set_test_rust_host(host: i32) {
    TEST_RUST_HOST.store(host, core::sync::atomic::Ordering::Relaxed);
}

/// Does the Rust writer write (RustTraces 1 or 2)?
#[inline]
#[allow(dead_code)]
pub fn rust_writes_traces() -> bool {
    let t = rust_traces();
    t == TRACES_RUST || t == TRACES_BOTH
}

/// Does the C++ writer write (RustTraces 0 or 2)? The C++ side asks `modern_rust_traces()` itself.
#[inline]
#[allow(dead_code)]
pub fn cpp_writes_traces() -> bool {
    let t = rust_traces();
    t == TRACES_CPP || t == TRACES_BOTH
}

/// The Rust writer's file name: under RustTraces=2, the C++ writer's name with ".rs" before the extension (the last '.'
/// after the last '\\' or '/'; none: ".rs" appended), as host.cpp's `modern_rust_trace_path`; under 1 the name unchanged.
/// Writes `out` NUL-terminated and returns the length, or None if it does not fit. `path` stops at its first NUL.
#[allow(dead_code)]
pub fn trace_path_for(path: &[u8], out: &mut [u8]) -> Option<usize> {
    if rust_traces() == TRACES_BOTH {
        trace_path_rs(path, out)
    } else {
        let n = path.iter().position(|&c| c == 0).unwrap_or(path.len());
        if n + 1 > out.len() {
            return None;
        }
        out[..n].copy_from_slice(&path[..n]);
        out[n] = 0;
        Some(n)
    }
}

/// The ".rs" name whatever the switch (host.cpp's `modern_rust_trace_path`).
#[allow(dead_code)]
pub fn trace_path_rs(path: &[u8], out: &mut [u8]) -> Option<usize> {
    let n = path.iter().position(|&c| c == 0).unwrap_or(path.len());
    let mut dot = n;
    let mut i = n;
    while i > 0 {
        i -= 1;
        let c = path[i];
        if c == b'\\' || c == b'/' {
            break;
        }
        if c == b'.' {
            dot = i;
            break;
        }
    }
    if n + 3 + 1 > out.len() {
        return None;
    }
    out[..dot].copy_from_slice(&path[..dot]);
    out[dot..dot + 3].copy_from_slice(b".rs");
    out[dot + 3..n + 3].copy_from_slice(&path[dot..n]);
    out[n + 3] = 0;
    Some(n + 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cvtt_is_x86() {
        assert_eq!(cvtt(1.9), 1);
        assert_eq!(cvtt(-1.9), -1);
        assert_eq!(cvtt(f64::NAN), i32::MIN);
        assert_eq!(cvtt(3e9), i32::MIN);
        assert_eq!(cvtt(-3e9), i32::MIN);
        assert_eq!(cvtt(2147483647.9), i32::MAX);
        assert_eq!(cvtt(-2147483648.9), i32::MIN);
    }

    #[test]
    fn floor_ceil() {
        assert_eq!(floor_i32(-0.5f32), -1);
        assert_eq!(ceil_i32(-0.5f32), 0);
        assert_eq!(floor_i32(2147483648.0f64), i32::MIN);
        assert_eq!(ceil_i32(2147483646.5f64), i32::MAX);
    }

    #[test]
    fn sqrt_and_fabs() {
        assert_eq!(sqrt_f64(16.0), 4.0);
        assert!(sqrt_f64(-1.0).is_nan());
        assert_eq!(fabsf(-0.0).to_bits(), 0);
        assert_eq!(fabsf(-2.5), 2.5);
    }

    fn rs_name(p: &str) -> std::string::String {
        let mut out = [0u8; 64];
        let n = trace_path_rs(p.as_bytes(), &mut out).unwrap();
        std::string::String::from_utf8(out[..n].to_vec()).unwrap()
    }

    #[test]
    fn trace_paths() {
        assert_eq!(rs_name("trace.txt"), "trace.rs.txt");
        assert_eq!(rs_name("C:\\t\\gr.trace.bin"), "C:\\t\\gr.trace.rs.bin");
        assert_eq!(rs_name("C:\\a.b\\trace"), "C:\\a.b\\trace.rs");
        assert_eq!(rs_name("a/b.c/x"), "a/b.c/x.rs");
        assert_eq!(rs_name("x."), "x.rs.");
        assert_eq!(rs_name("trace.txt\0junk"), "trace.rs.txt");
        let mut small = [0u8; 12];
        assert_eq!(trace_path_rs(b"trace.txt", &mut small), None); // 12 bytes + NUL
        let mut fit = [0u8; 13];
        assert_eq!(trace_path_rs(b"trace.txt", &mut fit), Some(12));
        let mut out = [0u8; 32];
        set_test_switches(TRACES_BOTH);
        assert!(rust_writes_traces() && cpp_writes_traces());
        assert_eq!(trace_path_for(b"s.txt", &mut out), Some(8));
        set_test_switches(TRACES_RUST);
        assert!(rust_writes_traces() && !cpp_writes_traces());
        assert_eq!(trace_path_for(b"s.txt", &mut out), Some(5));
        assert_eq!(&out[..6], b"s.txt\0");
        set_test_switches(TRACES_CPP);
        assert!(!rust_writes_traces() && cpp_writes_traces());
    }

    rs_counters!(rs_test_counters, TestCounters, 3);

    #[test]
    fn counters_aligned() {
        assert_eq!(core::mem::align_of::<TestCounters>(), 16);
        unsafe {
            count(1);
            count(1);
            assert_eq!((*core::ptr::addr_of!(rs_test_counters)).0, [0, 2, 0]);
        }
    }
}

/// Behind every call of the console's process_command (round 15 stage 2, 2026-12-23): in the retired build a wrong or missing argument does
/// not jump over the caller's frame any more, so the command returns here, at the point the jump left it. Nothing in every other build. Only
/// for functions without a result.
#[allow(unused_macros)]
macro_rules! console_stop {
    () => {
        #[cfg(feature = "retired_console_saves")]
        if crate::console_saves::rs_console_saves_arg_error() {
            return;
        }
    };
}
