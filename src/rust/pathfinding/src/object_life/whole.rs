//! The whole constructors and destructors of the game's classes (round 15 stage 2, 2026-12-23; src/rust/notes/objects_r15.md): what clang
//! wrote around the bodies of ctors.rs in the C++ glue, in the same order, for the retired build.
//! - A constructor: the base's constructor, the object's own table, the members' constructors in the order of their declaration, the body.
//! - A destructor: the object's own table, the body, the members' destructors backwards, the base's destructor.
//! The order and the offsets were read from the machine code of the C++ (the retired build of 2026-12-23) and compared with the classes'
//! headers. The original does the same work in the same order, so the bytes of an object are the same after every step.
//!
//! `rs_ctor_<class>`, `rs_dtor_<class>`, `rs_delete_<class>` (destructor and operator delete). The C++ names (`_ZN3objC1Ev` ...) are aliases of
//! them in tools/link-build.mjs (RETIRE), so C++ of other modules still builds these objects. Classes whose constructor is only a body have
//! no function here: their C++ names are aliases of the body.
//! The C++ glue also skipped a body when a check build's reference constructor asked for it (fo_ref_guard); no retired build does.

use super::vtables::Table;
use core::ffi::{c_int, c_void};

extern "C" {
    static _ZTV3obj: Table<1>;
    static _ZTV9Character: Table<1>;
    static _ZTV8item_obj: Table<1>;
    static _ZTV9container: Table<1>;
    static _ZTV13effect_object: Table<1>;
    static _ZTV15camera_sequence: Table<4>;
    static _ZTV24cutscene_camera_sequence: Table<4>;
    static _ZTV13dialogue_line: Table<1>;
    static _ZTV20dialogue_topic_entry: Table<1>;
    static _ZTV17dialogue_box_base: Table<2>;
    static _ZTV12dialogue_box: Table<3>;
    static _ZTV19dialogue_topic_list: Table<3>;
    static _ZTV16ui_listbox_entry: Table<1>;
    static _ZTV21ui_listbox_text_entry: Table<1>;
    static _ZTV10ui_element: Table<5>;
    static _ZTV9ui_window: Table<5>;
    static _ZTV9ui_gadget: Table<9>;
    static _ZTV9ui_button: Table<9>;
    static _ZTV9ui_static: Table<9>;
    static _ZTV14ui_slider_base: Table<9>;
    static _ZTV9ui_slider: Table<9>;
    static _ZTV11ui_checkbox: Table<9>;
    static _ZTV15ui_radio_button: Table<9>;
    static _ZTV11ui_inputbox: Table<9>;
    static _ZTV12ui_container: Table<9>;
    static _ZTV10ui_listbox: Table<9>;

    fn rs_allocators_new(size: u64) -> *mut c_void;
    fn rs_allocators_delete(p: *mut c_void);
    fn rs_file_objects_GameTimer_ctor(t: *mut u8);
    fn rs_file_objects_RealtimeTimer_ctor(t: *mut u8);
    fn rs_obj_dtor(p: *mut u8);
    fn rs_characters_ctor(p: *mut u8);
    fn rs_characters_dtor(p: *mut u8);
    fn rs_listbox_e_ctor(p: *mut u8);
    fn rs_listbox_e_dtor(p: *mut u8);
    fn rs_listbox_te_ctor(p: *mut u8);
    fn rs_listbox_ctor(p: *mut u8);
    fn rs_mem_time_DebugError(file: *const core::ffi::c_char, line: c_int, msg: *const core::ffi::c_char);
}
#[inline(always)]
unsafe fn rs_allocators_NoRlsAllocPool_ctor(p: *mut u8) { crate::allocators::rs_allocators_NoRlsAllocPool_ctor(p.cast()) }
use super::ctors::*;
use super::small::{rs_object_life_camera_sequence_ctor, rs_object_life_cutscene_camera_sequence_ctor};

/// The table store: the object's first word is the address of the table's first function.
macro_rules! vt {
    ($p:expr, $t:ident) => {
        ($p as *mut *const c_void).write((&raw const $t as *const u8).add(16) as *const c_void)
    };
}
unsafe fn timers(p: *mut u8, at: &[usize]) {
    for &o in at {
        rs_file_objects_GameTimer_ctor(p.add(o));
    }
}
unsafe fn new(size: u64) -> *mut u8 {
    rs_allocators_new(size) as *mut u8
}

/// A slot of an abstract class that no object of a finished class has (the C++ runtime's __cxa_pure_virtual, which ends the process, too).
pub unsafe extern "C" fn pure_virtual() {
    rs_mem_time_DebugError(c"object_life/whole.rs".as_ptr(), 0, c"pure virtual function called".as_ptr());
    core::arch::asm!("ud2", options(noreturn));
}

/// The function in slot `i` of an object's table (slot 0 is the first one behind the two words of the ABI): what a virtual call loads.
#[inline(always)]
pub unsafe fn vfn(p: *mut u8, i: usize) -> *const c_void {
    (p as *const *const *const c_void).read().add(i).read()
}

// ---- the objects of a level ----------------------------------------------------------------------------------------------
/// obj::obj()
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_obj(p: *mut u8) {
    vt!(p, _ZTV3obj);
    rs_object_life_obj_ctor(p);
}
/// obj::obj(int type)
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_obj_int(p: *mut u8, ty: c_int) {
    vt!(p, _ZTV3obj);
    rs_object_life_obj_ctor_int(p, ty);
}
/// obj::~obj()
#[no_mangle]
pub unsafe extern "C" fn rs_dtor_obj(p: *mut u8) {
    vt!(p, _ZTV3obj);
    rs_obj_dtor(p);
}
/// `o->obj::~obj(); ::operator delete(o)`: every object of the pool list goes through the base's destructor.
#[no_mangle]
pub unsafe extern "C" fn rs_delete_obj(p: *mut u8) {
    rs_dtor_obj(p);
    rs_allocators_delete(p as *mut c_void);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_item_obj(p: *mut u8) {
    rs_ctor_obj(p);
    vt!(p, _ZTV8item_obj);
    rs_object_life_item_obj_ctor(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_dtor_item_obj(p: *mut u8) {
    vt!(p, _ZTV8item_obj);
    rs_object_life_item_obj_dtor(p);
    rs_dtor_obj(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_container(p: *mut u8) {
    rs_ctor_obj(p);
    vt!(p, _ZTV9container);
    rs_object_life_container_ctor(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_dtor_container(p: *mut u8) {
    vt!(p, _ZTV9container);
    rs_object_life_container_dtor(p);
    rs_dtor_obj(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_effect_object(p: *mut u8) {
    rs_ctor_obj(p);
    vt!(p, _ZTV13effect_object);
    timers(p, &[0xf8, 0x120]);
    rs_object_life_effect_object_ctor(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_dtor_effect_object(p: *mut u8) {
    vt!(p, _ZTV13effect_object);
    rs_object_life_effect_object_dtor(p);
    rs_dtor_obj(p);
}

/// ai_state::ai_state(): 16 timers.
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_ai_state(p: *mut u8) {
    timers(p, &[0x1c, 0x30, 0x3c, 0x40, 0x44, 0x1bc, 0x1c0, 0x1d8, 0x1e0, 0x1e8, 0x1f0, 0x1f8, 0x22c, 0x250, 0x254, 0x258]);
    rs_object_life_ai_state_ctor(p);
}
/// Character::Character(): obj, 37 timers (36 of them 16 bytes apart: the first word of each skill's or spell effect's record), ai_state,
/// living_combat, two timers.
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_Character(p: *mut u8) {
    rs_ctor_obj(p);
    vt!(p, _ZTV9Character);
    let mut o = 0xc4;
    while o <= 0x2f4 {
        rs_file_objects_GameTimer_ctor(p.add(o));
        o += 0x10;
    }
    rs_file_objects_GameTimer_ctor(p.add(0x300));
    rs_ctor_ai_state(p.add(0x348));
    rs_object_life_living_combat_ctor(p.add(0x5a8));
    timers(p, &[0x740, 0x820]);
    rs_characters_ctor(p);
}
/// Character::~Character(): its table is not stored again (living_entity.cpp's body needs none; clang left the store out).
#[no_mangle]
pub unsafe extern "C" fn rs_dtor_Character(p: *mut u8) {
    rs_characters_dtor(p);
    rs_object_life_ai_state_dtor(p.add(0x348));
    rs_dtor_obj(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_delete_Character(p: *mut u8) {
    rs_dtor_Character(p);
    rs_allocators_delete(p as *mut c_void);
}
/// new character_instance(ca)
#[no_mangle]
pub unsafe extern "C" fn rs_new_character_instance(ca: *mut u8) -> *mut u8 {
    let p = new(0xe8);
    rs_object_life_character_instance_ctor_ca(p, ca);
    p
}
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_tentacle_slot(p: *mut u8) {
    timers(p, &[0x14]);
    rs_object_life_tentacle_slot_ctor(p);
}

// ---- decals and shadows ----------------------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_decal_record(p: *mut u8) {
    timers(p, &[0]);
    rs_object_life_projector_record_ctor(p.add(0x40));
    rs_object_life_decal_record_ctor(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_shadow_record(p: *mut u8) {
    rs_object_life_projector_record_ctor(p);
    rs_object_life_shadow_record_ctor(p);
}

// ---- conversations ---------------------------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_conversation(p: *mut u8) {
    rs_allocators_NoRlsAllocPool_ctor(p.add(0x420));
    rs_object_life_conversation_ctor(p);
}
/// conversation_controller::conversation_controller(): two timers, the two list heads (slots, too), the 16 slots.
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_conversation_controller(p: *mut u8) {
    timers(p, &[0x8, 0x24]);
    rs_object_life_conversation_slot_ctor(p.add(0xd8));
    rs_object_life_conversation_slot_ctor(p.add(0x100));
    for i in 0..16 {
        rs_object_life_conversation_slot_ctor(p.add(0x128 + i * 0x28));
    }
    rs_object_life_conversation_controller_ctor(p);
}

// ---- cutscenes ---------------------------------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_camera_sequence(p: *mut u8, state: c_int) {
    vt!(p, _ZTV15camera_sequence);
    rs_object_life_camera_sequence_ctor(p, state);
}
#[no_mangle]
pub unsafe extern "C" fn rs_dtor_camera_sequence(p: *mut u8) {
    vt!(p, _ZTV15camera_sequence);
    rs_object_life_camera_sequence_dtor(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_cutscene_camera_sequence(p: *mut u8) {
    rs_ctor_camera_sequence(p, 0);
    vt!(p, _ZTV24cutscene_camera_sequence);
    rs_object_life_cutscene_camera_sequence_ctor(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_dtor_cutscene_camera_sequence(p: *mut u8) {
    vt!(p, _ZTV24cutscene_camera_sequence);
    rs_object_life_cutscene_camera_sequence_dtor(p);
    rs_dtor_camera_sequence(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_delete_cutscene_camera_sequence(p: *mut u8) {
    rs_dtor_cutscene_camera_sequence(p);
    rs_allocators_delete(p as *mut c_void);
}
const CS_SEQUENCES: usize = 0x20;
const CS_NUM_SEQUENCES: usize = 50;
const CCS_SIZE: usize = 0x78;
/// cutscene::cutscene(): the 50 camera sequences.
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_cutscene(p: *mut u8) {
    for i in 0..CS_NUM_SEQUENCES {
        rs_ctor_cutscene_camera_sequence(p.add(CS_SEQUENCES + i * CCS_SIZE));
    }
    rs_object_life_cutscene_ctor(p);
}
/// cutscene::~cutscene(): the camera sequences backwards.
#[no_mangle]
pub unsafe extern "C" fn rs_dtor_cutscene(p: *mut u8) {
    rs_object_life_cutscene_dtor(p);
    for i in (0..CS_NUM_SEQUENCES).rev() {
        rs_dtor_cutscene_camera_sequence(p.add(CS_SEQUENCES + i * CCS_SIZE));
    }
}

// ---- the conversation screen's boxes ---------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_dialogue_box_base(p: *mut u8) {
    vt!(p, _ZTV17dialogue_box_base);
    timers(p, &[0x2c]);
    rs_object_life_dialogue_box_base_ctor(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_dtor_dialogue_box_base(p: *mut u8) {
    vt!(p, _ZTV17dialogue_box_base);
    rs_object_life_dialogue_box_base_dtor(p);
}
/// dialogue_box::dialogue_box(): 64 lines of 0x28 bytes (their constructor stores the table only), 32 labels of 0x81 bytes (first two bytes 0).
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_dialogue_box(p: *mut u8) {
    rs_ctor_dialogue_box_base(p);
    vt!(p, _ZTV12dialogue_box);
    for i in 0..64 {
        vt!(p.add(0x30 + i * 0x28), _ZTV13dialogue_line);
    }
    for i in 0..32 {
        (p.add(0xa30 + i * 0x81) as *mut u16).write_unaligned(0);
    }
    rs_object_life_dialogue_box_ctor(p);
}
/// dialogue_topic_list::dialogue_topic_list(): 64 entries of 0x20 bytes.
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_dialogue_topic_list(p: *mut u8) {
    rs_ctor_dialogue_box_base(p);
    vt!(p, _ZTV19dialogue_topic_list);
    for i in 0..64 {
        vt!(p.add(0x30 + i * 0x20), _ZTV20dialogue_topic_entry);
    }
    rs_object_life_dialogue_topic_list_ctor(p);
}

// ---- the widgets -------------------------------------------------------------------------------------------------------------
const UEL_TOOLTIP: usize = 0x128;
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_ui_element(p: *mut u8) {
    vt!(p, _ZTV10ui_element);
    rs_object_life_ui_element_ctor(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_dtor_ui_element(p: *mut u8) {
    vt!(p, _ZTV10ui_element);
    rs_object_life_ui_element_dtor(p);
    rs_object_life_ui_tooltip_dtor(p.add(UEL_TOOLTIP));
}
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_ui_gadget(p: *mut u8) {
    rs_ctor_ui_element(p);
    vt!(p, _ZTV9ui_gadget);
    rs_object_life_ui_gadget_ctor(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_dtor_ui_gadget(p: *mut u8) {
    vt!(p, _ZTV9ui_gadget);
    rs_object_life_ui_gadget_dtor(p);
    rs_dtor_ui_element(p);
}
/// `delete g` of a ui_gadget *: the class's destructor is not virtual, so any gadget goes through the base's.
#[no_mangle]
pub unsafe extern "C" fn rs_delete_ui_gadget(p: *mut u8) {
    rs_dtor_ui_gadget(p);
    rs_allocators_delete(p as *mut c_void);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_ui_button(p: *mut u8) {
    rs_ctor_ui_gadget(p);
    vt!(p, _ZTV9ui_button);
    rs_file_objects_RealtimeTimer_ctor(p.add(0x3b8));
    rs_file_objects_RealtimeTimer_ctor(p.add(0x3bc));
    for o in [0x3d8, 0x3f8, 0x418, 0x438, 0x458] {
        rs_object_life_ui_state_bitmap_ctor(p.add(o));
    }
    rs_object_life_ui_button_ctor(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_ui_static(p: *mut u8) {
    rs_ctor_ui_gadget(p);
    vt!(p, _ZTV9ui_static);
    rs_object_life_ui_state_bitmap_ctor(p.add(0x3d0));
    rs_object_life_ui_state_bitmap_ctor(p.add(0x3f0));
    rs_object_life_ui_static_ctor(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_ui_checkbox(p: *mut u8) {
    rs_ctor_ui_gadget(p);
    vt!(p, _ZTV11ui_checkbox);
    rs_object_life_ui_checkbox_ctor(p);
}
/// ui_radio_button has no constructor of its own: the checkbox's, then its table.
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_ui_radio_button(p: *mut u8) {
    rs_ctor_ui_checkbox(p);
    vt!(p, _ZTV15ui_radio_button);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_ui_inputbox(p: *mut u8) {
    rs_ctor_ui_gadget(p);
    vt!(p, _ZTV11ui_inputbox);
    rs_object_life_ui_inputbox_ctor(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_ui_container(p: *mut u8) {
    rs_ctor_ui_gadget(p);
    vt!(p, _ZTV12ui_container);
    rs_object_life_ui_container_ctor(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_ui_slider_base(p: *mut u8) {
    rs_ctor_ui_gadget(p);
    vt!(p, _ZTV14ui_slider_base);
    rs_file_objects_RealtimeTimer_ctor(p.add(0x2b0));
    rs_object_life_ui_slider_base_ctor(p);
}
/// ui_slider has no constructor of its own.
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_ui_slider(p: *mut u8) {
    rs_ctor_ui_slider_base(p);
    vt!(p, _ZTV9ui_slider);
}
/// ui_window::ui_window(): an element with a gadget inside (the head of its gadget list).
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_ui_window(p: *mut u8) {
    rs_ctor_ui_element(p);
    vt!(p, _ZTV9ui_window);
    rs_ctor_ui_gadget(p.add(0x270));
    rs_object_life_ui_window_ctor(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_dtor_ui_window(p: *mut u8) {
    vt!(p, _ZTV9ui_window);
    rs_object_life_ui_window_dtor(p);
    rs_dtor_ui_gadget(p.add(0x270));
    rs_dtor_ui_element(p);
}

// ---- the list box --------------------------------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_ui_listbox_entry(p: *mut u8) {
    vt!(p, _ZTV16ui_listbox_entry);
    rs_listbox_e_ctor(p);
}
#[no_mangle]
pub unsafe extern "C" fn rs_dtor_ui_listbox_entry(p: *mut u8) {
    vt!(p, _ZTV16ui_listbox_entry);
    rs_listbox_e_dtor(p);
}
/// Both classes' delete: ui_listbox_text_entry's destructor is empty and its own table's store was left out by clang.
#[no_mangle]
pub unsafe extern "C" fn rs_delete_ui_listbox_entry(p: *mut u8) {
    rs_dtor_ui_listbox_entry(p);
    rs_allocators_delete(p as *mut c_void);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_ui_listbox_text_entry(p: *mut u8) {
    rs_ctor_ui_listbox_entry(p);
    vt!(p, _ZTV21ui_listbox_text_entry);
    rs_listbox_te_ctor(p);
}
/// ui_listbox::ui_listbox(): the type-ahead timer and the entry list's head.
#[no_mangle]
pub unsafe extern "C" fn rs_ctor_ui_listbox(p: *mut u8) {
    rs_ctor_ui_gadget(p);
    vt!(p, _ZTV10ui_listbox);
    rs_file_objects_RealtimeTimer_ctor(p.add(0x2d8));
    rs_ctor_ui_listbox_entry(p.add(0x318));
    rs_listbox_ctor(p);
}

// ---- operator new and a constructor ----------------------------------------------------------------------------------------------
/// new ui_button
#[no_mangle]
pub unsafe extern "C" fn rs_new_ui_button() -> *mut u8 {
    let p = new(0x498);
    rs_ctor_ui_button(p);
    p
}
/// new ui_slider
#[no_mangle]
pub unsafe extern "C" fn rs_new_ui_slider() -> *mut u8 {
    let p = new(0x2f8);
    rs_ctor_ui_slider(p);
    p
}
/// new ui_listbox_entry (`preallocated`), new ui_listbox_text_entry
#[no_mangle]
pub unsafe extern "C" fn rs_new_ui_listbox_entry(preallocated: bool) -> *mut u8 {
    if preallocated {
        let p = new(0x58);
        rs_ctor_ui_listbox_entry(p);
        return p;
    }
    let p = new(0x158);
    rs_ctor_ui_listbox_text_entry(p);
    p
}

/// `vector3 operator*(float s, const vector3 &v)` for C++ callers: the result's address comes as a hidden first argument and goes back in rax.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_op_mul_fv_ret(out: *mut u8, f: f32, v: *const u8) -> *mut u8 {
    extern "C" {
        fn rs_object_life_op_mul_fv(out: *mut u8, f: f32, v: *const u8);
    }
    rs_object_life_op_mul_fv(out, f, v);
    out
}
