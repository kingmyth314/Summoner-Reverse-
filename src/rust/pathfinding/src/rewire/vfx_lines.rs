//! The callbacks of modern/rust_vfx_lines.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_vfx_lines`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void vfx_lines_cb_process_command() { process_command(ARG_TRUE | ARG_FALSE | ARG_NONE); }`: argument 1 = 193.
#[no_mangle]
pub unsafe extern "C" fn vfx_lines_cb_process_command() {
    extern "C" { fn rs_console_saves_process_command(a0: i32); }
    rs_console_saves_process_command(193)
}
