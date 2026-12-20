//! Round 12 of the parallel Rust port (2026-12-20): the data pilot: one unit's variables defined in Rust (round 12's pilot for round 13).
//!
//! Only with the cargo feature `data_pilot`, which link-build sets for `--define RUST_DATA_PILOT` (never for a normal `--rust`). The C++
//! definitions of game/new_journal.cpp's 37 data objects are then compiled out (`#ifndef RUST_DATA_PILOT`), and these define them, with
//! the same type layout, size, alignment and start value. 36 come unedited from `tools/data-to-rust.mjs` (journal_gen.rs); one is by hand
//! below. Notes: src/rust/notes/pilots-r12.md.
#[cfg(feature = "data_pilot")]
#[path = "data_pilot/journal_gen.rs"]
pub mod journal_gen;

#[cfg(feature = "data_pilot")]
pub mod by_hand {
    /// vsdk/os/timestamp.h's RealtimeTimer (one int).
    #[repr(C)]
    pub struct RealtimeTimer {
        pub value: i32,
    }
    const _: () = assert!(core::mem::size_of::<RealtimeTimer>() == 4);
    /// 0x5c18bc journal_repeat_timer. In C++ a dynamic initialiser (`_GLOBAL__sub_I_new_journal.cpp`, Sum.exe's static_initializers entry
    /// 56) ran `RealtimeTimer::RealtimeTimer()`, which only stores `value = -1`; here that is the start value, so the initialiser is gone.
    #[export_name = "journal_repeat_timer"]
    pub static mut journal_repeat_timer: RealtimeTimer = RealtimeTimer { value: -1 };
}
