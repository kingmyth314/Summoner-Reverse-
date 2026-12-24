//! The 26 virtual tables of the game's classes as Rust statics (round 15 stage 2, 2026-12-23; src/rust/notes/objects_r15.md). Each is compiled under
//! the `retired_<m>` feature of the module whose C++ made it, and has the C++ symbol (`_ZTV...`): the globals image and exe-objects.mjs name
//! an object's first word by it, and other modules' C++ still builds objects with it.
//!
//! The layout is the Itanium ABI's, as clang builds it for x86_64-pc-windows-gnu: offset to top (0: no class has two bases), the type information, then
//! the functions in the order of their declaration (a virtual destructor takes two slots: complete, deleting). An object's first word is the
//! address of the first function, &table + 16. The type information's place is 0: nothing in the game asks for it (no dynamic_cast, no
//! typeid, no throw). Slots written by a script from the C++ tables of the retired build of 2026-12-23, each function followed to the Rust
//! it jumped to; tools/vtable-diff.mjs compares them in the linked exes.

use super::whole::pure_virtual;

type F = unsafe extern "C" fn();

/// One table: `N` functions behind the two words of the ABI.
#[repr(C)]
pub struct Table<const N: usize> {
    offset_to_top: usize,
    type_info: usize,
    f: [F; N],
}

macro_rules! table {
    ($cfg:meta; $sym:ident: $n:literal = [$($f:ident),*]) => {
        #[cfg($cfg)]
        #[no_mangle]
        pub static $sym: Table<$n> = Table { offset_to_top: 0, type_info: 0, f: [$($f),*] };
    };
}
macro_rules! fns {
    ($($f:ident),*) => { $(fn $f();)* };
}
// Only the addresses are used here, so every function has the same dummy signature.
#[allow(clashing_extern_declarations)]
extern "C" {
    fns!(rs_char_records_deinit, rs_delete_cutscene_camera_sequence, rs_dialogue_base_reset, rs_dialogue_box_draw, rs_dialogue_box_layout,
        rs_dialogue_box_reset, rs_dialogue_entry_draw, rs_dialogue_line_draw, rs_dialogue_topic_draw, rs_dialogue_topic_layout,
        rs_dialogue_topic_reset, rs_dtor_camera_sequence, rs_dtor_cutscene_camera_sequence, rs_listbox_draw, rs_listbox_dtor,
        rs_listbox_e_set_text, rs_listbox_process, rs_listbox_te_set_text, rs_object_life_camseq_get_orient, rs_object_life_camseq_get_pos,
        rs_object_life_container_deinit, rs_object_life_effect_object_deinit, rs_object_life_item_obj_deinit, rs_object_life_obj_deinit,
        rs_ui_gadget_button_draw, rs_ui_gadget_button_dtor, rs_ui_gadget_button_is_selectable, rs_ui_gadget_button_process,
        rs_ui_gadget_draw, rs_ui_gadget_dtor, rs_ui_gadget_get_mask_pixel, rs_ui_gadget_is_disabled, rs_ui_gadget_is_selectable,
        rs_ui_gadget_process, rs_ui_gadget_send_event, rs_ui_gadget_set_disabled, rs_ui_gadget_set_enabled, rs_ui_gadget_static_draw,
        rs_ui_gadget_static_dtor, rs_ui_gadget_static_process, rs_ui_widgets_cb_draw, rs_ui_widgets_cb_dtor, rs_ui_widgets_cb_is_selectable,
        rs_ui_widgets_cb_process, rs_ui_widgets_ct_draw, rs_ui_widgets_ct_dtor, rs_ui_widgets_ct_get_mask_pixel, rs_ui_widgets_ct_process,
        rs_ui_widgets_el_dtor, rs_ui_widgets_el_is_disabled, rs_ui_widgets_el_set_disabled, rs_ui_widgets_el_set_enabled,
        rs_ui_widgets_ib_draw, rs_ui_widgets_ib_dtor, rs_ui_widgets_ib_is_selectable, rs_ui_widgets_ib_process, rs_ui_widgets_rb_process,
        rs_ui_widgets_sl_draw, rs_ui_widgets_sl_process, rs_ui_window_dtor, rs_ui_window_is_disabled, rs_ui_window_send_event);
}

table!(feature = "retired_object_life"; _ZTV3obj: 1 = [rs_object_life_obj_deinit]); // obj
table!(all(feature = "retired_char_records", feature = "retired_object_life"); _ZTV9Character: 1 = [rs_char_records_deinit]); // Character
table!(feature = "retired_object_life"; _ZTV8item_obj: 1 = [rs_object_life_item_obj_deinit]); // item_obj
table!(feature = "retired_object_life"; _ZTV9container: 1 = [rs_object_life_container_deinit]); // container
table!(feature = "retired_object_life"; _ZTV13effect_object: 1 = [rs_object_life_effect_object_deinit]); // effect_object
table!(feature = "retired_object_life"; _ZTV15camera_sequence: 4 = [rs_dtor_camera_sequence, pure_virtual, pure_virtual, pure_virtual]); // camera_sequence
table!(feature = "retired_object_life"; _ZTV24cutscene_camera_sequence: 4 = [rs_dtor_cutscene_camera_sequence, rs_delete_cutscene_camera_sequence, rs_object_life_camseq_get_pos, rs_object_life_camseq_get_orient]); // cutscene_camera_sequence
table!(feature = "retired_dialogue"; _ZTV13dialogue_line: 1 = [rs_dialogue_line_draw]); // dialogue_line
table!(feature = "retired_dialogue"; _ZTV20dialogue_topic_entry: 1 = [rs_dialogue_entry_draw]); // dialogue_topic_entry
table!(feature = "retired_dialogue"; _ZTV17dialogue_box_base: 2 = [rs_dialogue_base_reset, pure_virtual]); // dialogue_box_base
table!(feature = "retired_dialogue"; _ZTV12dialogue_box: 3 = [rs_dialogue_box_reset, rs_dialogue_box_draw, rs_dialogue_box_layout]); // dialogue_box
table!(feature = "retired_dialogue"; _ZTV19dialogue_topic_list: 3 = [rs_dialogue_topic_reset, rs_dialogue_topic_draw, rs_dialogue_topic_layout]); // dialogue_topic_list
table!(feature = "retired_listbox"; _ZTV16ui_listbox_entry: 1 = [rs_listbox_e_set_text]); // ui_listbox_entry
table!(feature = "retired_listbox"; _ZTV21ui_listbox_text_entry: 1 = [rs_listbox_te_set_text]); // ui_listbox_text_entry
table!(feature = "retired_ui_widgets"; _ZTV10ui_element: 5 = [rs_ui_widgets_el_dtor, pure_virtual, rs_ui_widgets_el_set_disabled, rs_ui_widgets_el_set_enabled, rs_ui_widgets_el_is_disabled]); // ui_element
table!(feature = "retired_ui_window"; _ZTV9ui_window: 5 = [rs_ui_window_dtor, rs_ui_window_send_event, rs_ui_widgets_el_set_disabled, rs_ui_widgets_el_set_enabled, rs_ui_window_is_disabled]); // ui_window
table!(feature = "retired_ui_gadget"; _ZTV9ui_gadget: 9 = [rs_ui_gadget_dtor, rs_ui_gadget_send_event, rs_ui_gadget_set_disabled, rs_ui_gadget_set_enabled, rs_ui_gadget_is_disabled, rs_ui_gadget_process, rs_ui_gadget_get_mask_pixel, rs_ui_gadget_draw, rs_ui_gadget_is_selectable]); // ui_gadget
table!(feature = "retired_ui_gadget"; _ZTV9ui_button: 9 = [rs_ui_gadget_button_dtor, rs_ui_gadget_send_event, rs_ui_gadget_set_disabled, rs_ui_gadget_set_enabled, rs_ui_gadget_is_disabled, rs_ui_gadget_button_process, rs_ui_gadget_get_mask_pixel, rs_ui_gadget_button_draw, rs_ui_gadget_button_is_selectable]); // ui_button
table!(feature = "retired_ui_gadget"; _ZTV9ui_static: 9 = [rs_ui_gadget_static_dtor, rs_ui_gadget_send_event, rs_ui_gadget_set_disabled, rs_ui_gadget_set_enabled, rs_ui_gadget_is_disabled, rs_ui_gadget_static_process, rs_ui_gadget_get_mask_pixel, rs_ui_gadget_static_draw, rs_ui_gadget_is_selectable]); // ui_static
table!(feature = "retired_ui_widgets"; _ZTV14ui_slider_base: 9 = [rs_ui_gadget_dtor, rs_ui_gadget_send_event, rs_ui_gadget_set_disabled, rs_ui_gadget_set_enabled, rs_ui_gadget_is_disabled, rs_ui_widgets_sl_process, rs_ui_gadget_get_mask_pixel, rs_ui_widgets_sl_draw, rs_ui_gadget_is_selectable]); // ui_slider_base
table!(feature = "retired_listbox"; _ZTV9ui_slider: 9 = [rs_ui_gadget_dtor, rs_ui_gadget_send_event, rs_ui_gadget_set_disabled, rs_ui_gadget_set_enabled, rs_ui_gadget_is_disabled, rs_ui_widgets_sl_process, rs_ui_gadget_get_mask_pixel, rs_ui_widgets_sl_draw, rs_ui_gadget_is_selectable]); // ui_slider
table!(feature = "retired_ui_widgets"; _ZTV11ui_checkbox: 9 = [rs_ui_widgets_cb_dtor, rs_ui_gadget_send_event, rs_ui_gadget_set_disabled, rs_ui_gadget_set_enabled, rs_ui_gadget_is_disabled, rs_ui_widgets_cb_process, rs_ui_gadget_get_mask_pixel, rs_ui_widgets_cb_draw, rs_ui_widgets_cb_is_selectable]); // ui_checkbox
table!(feature = "retired_ui_widgets"; _ZTV15ui_radio_button: 9 = [rs_ui_widgets_cb_dtor, rs_ui_gadget_send_event, rs_ui_gadget_set_disabled, rs_ui_gadget_set_enabled, rs_ui_gadget_is_disabled, rs_ui_widgets_rb_process, rs_ui_gadget_get_mask_pixel, rs_ui_widgets_cb_draw, rs_ui_widgets_cb_is_selectable]); // ui_radio_button
table!(feature = "retired_ui_widgets"; _ZTV11ui_inputbox: 9 = [rs_ui_widgets_ib_dtor, rs_ui_gadget_send_event, rs_ui_gadget_set_disabled, rs_ui_gadget_set_enabled, rs_ui_gadget_is_disabled, rs_ui_widgets_ib_process, rs_ui_gadget_get_mask_pixel, rs_ui_widgets_ib_draw, rs_ui_widgets_ib_is_selectable]); // ui_inputbox
table!(feature = "retired_ui_widgets"; _ZTV12ui_container: 9 = [rs_ui_widgets_ct_dtor, rs_ui_gadget_send_event, rs_ui_gadget_set_disabled, rs_ui_gadget_set_enabled, rs_ui_gadget_is_disabled, rs_ui_widgets_ct_process, rs_ui_widgets_ct_get_mask_pixel, rs_ui_widgets_ct_draw, rs_ui_gadget_is_selectable]); // ui_container
table!(feature = "retired_listbox"; _ZTV10ui_listbox: 9 = [rs_listbox_dtor, rs_ui_gadget_send_event, rs_ui_gadget_set_disabled, rs_ui_gadget_set_enabled, rs_ui_gadget_is_disabled, rs_listbox_process, rs_ui_gadget_get_mask_pixel, rs_listbox_draw, rs_ui_gadget_is_selectable]); // ui_listbox
