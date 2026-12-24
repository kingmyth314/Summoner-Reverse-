//! modern/rust_avoidance.cpp in Rust, for the builds that retire the module (`retired_avoidance`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.

/// `pf_graph *avoidance_cb_pf_graph(int size, int layer) { return &pf_graphs[size][layer]; }`
#[no_mangle]
pub unsafe extern "C" fn avoidance_cb_pf_graph(size: i32, layer: i32) -> *mut u8 {
    extern "C" { static mut pf_graphs: u8; }
    (&raw mut pf_graphs).wrapping_offset(size as isize * 0xa00 + layer as isize * 0x80)
}
