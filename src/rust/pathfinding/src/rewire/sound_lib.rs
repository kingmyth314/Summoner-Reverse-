//! The callbacks of modern/rust_sound_lib.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_sound_lib`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `bool sound_lib_nosound_found() { return cmdline_param_nosound.found(); }`: argument 1 = &cmdline_param_nosound.
#[no_mangle]
pub unsafe extern "C" fn sound_lib_nosound_found() -> bool {
    extern "C" { static mut cmdline_param_nosound: u8; fn rs_files_clp_found(a0: *mut u8) -> bool; }
    rs_files_clp_found(&raw mut cmdline_param_nosound)
}
