//! Round 6 of the parallel Rust port (2026-12-16): the test harness, modern/agent.cpp (agent mode, frame mode) and
//! modern/repro.cpp (the state trace of repeatable runs) in Rust, RUST_HARNESS. Notes: src/rust/notes/harness.md.
//!
//! Host code (no Sum.exe original): the reference is the C++ harness, which stays compiled and is the default. The
//! glue (src/decomp/modern/rust_harness.cpp) picks the side by [Debug] RustHarness: 0 the C++ harness, 1 this one,
//! 2 the C++ harness with this side's trace written beside it from the same frames (the trace check) and frame mode's
//! line expansion compared. The command set, the result file and the trace format are the C++'s, byte for byte.
//!
//! - `fields`: the C++'s data, read through a table of compiler-made field descriptors (offsetof, size, kind);
//! - `sys`: Win32, the C runtime and the glue's shims (formatting goes through the same CRT calls as the C++);
//! - `trace`: the state trace (F / D / T / N / R / E lines);
//! - `agent`: the protocol, the commands, frame mode.
//!
//! Left in C++ (with the reason in the notes): rand / srand / repro_rand_get / repro_rand_set and the rand log's
//! capture (thread_local state; every module's check mode calls them), the member-function calls and header inlines
//! the commands make (shims), and the variadic formatting itself (the CRT).
#![allow(clippy::missing_safety_doc)]

pub mod fields_list;
#[macro_use]
pub mod sys;
// (cargo test builds without the parts that call the glue: its test exe links no C++)
#[cfg(not(test))]
pub mod fields;
#[cfg(not(test))]
pub mod trace;
#[cfg(not(test))]
pub mod agent;

#[cfg(not(test))]
use core::ffi::{c_char, c_int};

pub const C_TRACE_FRAMES: usize = 0;
pub const C_DUMPS: usize = 1;
pub const C_SCRIPT_FRAMES: usize = 2;
pub const C_SCRIPTS: usize = 3;
pub const C_COMMANDS: usize = 4;
pub const C_FRAME_LINES: usize = 5;
pub const C_EXPAND_CHECKS: usize = 6;
pub const C_EXPAND_DIFFS: usize = 7;
pub const C_GAME_CALLS: usize = 8;
pub const C_COUNT: usize = 9;
rs_counters!(safe rs_harness_counters, HarnessCounters, C_COUNT);

/// The descriptor table matches this side's list; else the Rust harness stays off (logged).
#[cfg(not(test))]
unsafe fn table_ok() -> bool {
    let bad = fields::check();
    if bad >= 0 {
        hlog!("rust harness: the field table does not match harness/fields_list.rs at entry %d: the Rust harness is off",
              bad as c_int);
        return false;
    }
    true
}

#[cfg(not(test))]
static mut ON: bool = false;

/// [Debug] RustHarnessMutant=N (0 off): a planted fault in one function, for the check's acceptance (notes, "Mutants"):
/// 1 fnv blob, 2 hash_character, 3 dump_name, 4 trigger_status, 5 sv_format, 6 dline ti, 7 frame_expand,
/// 8 hash of the level objects' flags (V line), 9 the party command's line, 10 dump_floats.
static mut MUTANT: i32 = 0;
#[inline(always)]
pub fn mutant(n: i32) -> bool {
    unsafe { MUTANT == n }
}
#[cfg(not(test))]
unsafe fn read_mutant() {
    MUTANT = sys::harness_ini_int(sys::cs!("Debug"), sys::cs!("RustHarnessMutant"), 0);
    if MUTANT != 0 {
        hlog!("rust harness: mutant %d (a planted fault, for the check only)", MUTANT);
    }
}

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn rs_harness_agent_init() {
    if !table_ok() {
        return;
    }
    read_mutant();
    agent::init();
}

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn rs_harness_agent_frame(frame: c_int) {
    agent::frame(frame);
}

/// modern_repro_init: dual = 0, this side's trace and hooks (RustHarness=1); 1, the trace beside the C++ one.
#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn rs_harness_repro_init(dual: c_int) {
    if !table_ok() {
        return;
    }
    read_mutant();
    ON = trace::init(dual != 0);
}

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn rs_harness_repro_flush() {
    trace::flush();
}

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn rs_harness_dual_tick(frame: c_int) {
    if ON {
        trace::dual_tick(frame);
    }
}

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn rs_harness_dual_epoch() {
    if ON {
        trace::epoch();
    }
}

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn rs_harness_expand_compare(line: *const c_char, cpp_text: *const c_char, cpp_result: c_int) {
    if ON {
        agent::expand_compare(line, cpp_text, cpp_result);
    }
}

