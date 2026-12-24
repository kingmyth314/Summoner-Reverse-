//! The callbacks of modern/rust_levelrender.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_levelrender`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void levelrender_cb_draw_arrays(int start, int count) { #ifdef LEVELRENDER_FAULT_DRAW static unsigned calls; if (++calls % 64 == 0 && count >= 6) count -= 3; #endif glDrawArrays(GL_TRIANGLES, start, c`: argument 1 = 4; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_draw_arrays(a0: i32, a1: i32) {
    extern "C" { fn gl_shim_glDrawArrays(a0: i32, a1: i32, a2: i32); }
    gl_shim_glDrawArrays(4, a0, a1)
}

/// `void levelrender_cb_draw_elements(int count) { glDrawElements(GL_TRIANGLES, count, GL_UNSIGNED_SHORT, levelrender_gl_indices); }`: argument 1 = 4; argument 2 = argument 1; argument 3 = 5123; argument 4 = &levelrender_gl_indices.
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_draw_elements(a0: i32) {
    extern "C" { static mut levelrender_gl_indices: u8; fn gl_shim_glDrawElements(a0: i32, a1: i32, a2: i32, a3: *mut u8); }
    gl_shim_glDrawElements(4, a0, 5123, &raw mut levelrender_gl_indices)
}

/// `void levelrender_cb_print(const char *s) { print_to_console(s, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_print(a0: *mut u8) {
    extern "C" { fn rs_engine_misc_print_to_console(a0: *mut u8, a1: i32); }
    rs_engine_misc_print_to_console(a0, 0)
}

/// `void levelrender_cb_process_float_argument() { process_command(ARG_FLOAT); }`: argument 1 = 16.
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_process_float_argument() {
    extern "C" { fn rs_console_saves_process_command(a0: i32); }
    rs_console_saves_process_command(16)
}
