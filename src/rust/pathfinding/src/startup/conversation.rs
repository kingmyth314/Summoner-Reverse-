//! game/conversation.cpp's start-up object (round 13 stage 2, data_a; src/rust/notes/data-hand-data_a.md): the conversation database
//! (conversation::conversation, 0x4d7b80: links the 16 free entries). Called from the unit's STARTUP_SLOT under RUST_DATA_SCREENS_HAND.
//! Not original code.
use super::*;

extern "C" {
    static mut conversation_db: [u64; 1552 / 8];
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_conversation() {
    startup_c_conversation(&raw mut conversation_db as *mut c_void);
}
