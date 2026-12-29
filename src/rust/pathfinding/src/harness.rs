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
//! - `agent`: the protocol, the commands, frame mode;
//! - `battle`: the `battle` commands of the battle simulator's trial (round 19; not in the C++ harness).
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
// Round 19 (2026-12-25, notes/r19-battle.md): the agent's battle commands.
#[cfg(not(test))]
pub mod battle;
pub mod battle_plan;
pub mod summon_plan;
// Round 20 (2026-12-26, notes/r20-editor.md): the agent's commands for the script editor's undo.
#[cfg(not(test))]
pub mod editor;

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

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn rs_harness_agent_init() {
    if !table_ok() {
        return;
    }
    agent::init();
}

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn rs_harness_agent_frame(frame: c_int) {
    agent::frame(frame);
}

/// modern_repro_init: the trace and the hooks.
#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn rs_harness_repro_init() {
    if !table_ok() {
        return;
    }
    ON = trace::init();
}

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn rs_harness_repro_flush() {
    trace::flush();
}



#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn rs_harness_expand_compare(line: *const c_char, cpp_text: *const c_char, cpp_result: c_int) {
    if ON {
        agent::expand_compare(line, cpp_text, cpp_result);
    }
}

