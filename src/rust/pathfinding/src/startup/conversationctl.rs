//! game/conversationctl.cpp's start-up objects (round 13 stage 2, data_a; src/rust/notes/data-hand-data_a.md): the conversation controller and three console commands, in the unit's definition order.
//! Called from the unit's STARTUP_SLOT under RUST_DATA_<GROUP>_HAND. Not original code.
use super::*;

extern "C" {
    static mut conversation_active: [u64; 936 / 8];
    static mut ccmd_dialogue_make_topic_available: ConsoleCommand;
    static mut ccmd_dialogue_make_topic_unavailable: ConsoleCommand;
    static mut ccmd_dcamera: ConsoleCommand;
    #[link_name = "rs_conversation_cmd_dialogue_make_topic_available"]
    fn cmd_dialogue_make_topic_available();
    #[link_name = "rs_conversation_cmd_dialogue_make_topic_unavailable"]
    fn cmd_dialogue_make_topic_unavailable();
    #[link_name = "rs_conversation_cmd_dcamera"]
    fn cmd_dcamera();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_conversationctl() {
    startup_c_conversation_controller(&raw mut conversation_active as *mut c_void);
    console_command(&raw mut ccmd_dialogue_make_topic_available, c"dialogue_make_topic_available", c"mark a specific dialogue topic as available.", cmd_dialogue_make_topic_available);
    console_command(&raw mut ccmd_dialogue_make_topic_unavailable, c"dialogue_make_topic_unavailable", c"mark a specific dialogue topic as unavailable.", cmd_dialogue_make_topic_unavailable);
    console_command(&raw mut ccmd_dcamera, c"dcamera", c"Change the dialog camera options.", cmd_dcamera);
}
