//! What modern/rust_editor_files.cpp still did for the retired build (`link-build --retire`), as Rust (round 15 stage 2, 2026-12-23): the
//! three deletes whose destructors are inline in the dialogs' unit. Compiled only with `retired_editor_files`, under which the C++
//! glue is gone. The offsets of the members are the machine code's (ui_static 0x420 bytes, ui_button 0x498).
#![allow(clippy::missing_safety_doc)]

extern "C" {
    #[link_name = "rs_dtor_ui_window"]
    fn ui_window_dtor(p: *mut u8);
    #[link_name = "rs_dtor_ui_gadget"]
    fn ui_gadget_dtor(p: *mut u8);
    #[link_name = "rs_object_life_ui_state_bitmap_dtor"]
    fn ui_state_bitmap_dtor(p: *mut u8);
}
#[inline(always)]
unsafe fn rs_allocators_delete(p: *mut u8) { crate::allocators::rs_allocators_delete(p.cast()) }

/// `void editor_files_cb_delete_window(ui_window *w) { delete w; }`
#[no_mangle]
pub unsafe extern "C" fn editor_files_cb_delete_window(w: *mut u8) {
    if !w.is_null() {
        ui_window_dtor(w);
        rs_allocators_delete(w);
    }
}

/// `void editor_files_cb_delete_static(ui_static *s) { delete s; }`: its two state bitmaps, last member first, then the gadget.
#[no_mangle]
pub unsafe extern "C" fn editor_files_cb_delete_static(s: *mut u8) {
    if !s.is_null() {
        for off in [0x3f0, 0x3d0] {
            ui_state_bitmap_dtor(s.add(off));
        }
        ui_gadget_dtor(s);
        rs_allocators_delete(s);
    }
}

/// `void editor_files_cb_delete_button(ui_button *b) { delete b; }`: its five state bitmaps, last member first, then the gadget.
#[no_mangle]
pub unsafe extern "C" fn editor_files_cb_delete_button(b: *mut u8) {
    if !b.is_null() {
        for off in [0x458, 0x438, 0x418, 0x3f8, 0x3d8] {
            ui_state_bitmap_dtor(b.add(off));
        }
        ui_gadget_dtor(b);
        rs_allocators_delete(b);
    }
}
