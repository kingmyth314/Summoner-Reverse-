//! game/unnamed_dialogue_box_0x4d6660.cpp's start-up objects (round 13 stage 2, data_a; src/rust/notes/data-hand-data_a.md): the
//! conversation's text box and topic list (C++ classes with virtual tables), in the unit's definition order. The six colours are
//! constant start values (data/screens/hand_game_unnamed_dialogue_box_0x4d6660.rs). Called from the unit's STARTUP_SLOT under
//! RUST_DATA_SCREENS_HAND. Not original code.
use super::*;

extern "C" {
    static mut dialogue_text_box: [u64; 6744 / 8];
    static mut dialogue_topic_box: [u64; 2096 / 8];
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_dialogue_box() {
    startup_c_dialogue_box(&raw mut dialogue_text_box as *mut c_void);
    startup_c_dialogue_topic_list(&raw mut dialogue_topic_box as *mut c_void);
}
