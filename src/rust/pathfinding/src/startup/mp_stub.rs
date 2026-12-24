//! `--retire mp_stub` (round 15, 2026-12-23): the console commands of the multiplayer units, registered from the one slot in
//! modern/rust_mp_shared.cpp. The console keeps its commands sorted by name, so the slot's place in the order does not matter. The
//! units' other start-up objects were timers (-1, in mp_stub/data.rs where still used) and the windows of game state 6 (gone).
use super::*;

// The C++ names, for the objects and the commands: the console calls the forwarders, and the images and lists compare by name.
extern "C" {
    #[link_name = "rs_mp_shared_cmd_load_mlayout"]
    fn cmd_load_mlayout();
    #[link_name = "rs_mp_shared_cmd_save_mlayout"]
    fn cmd_save_mlayout();
    #[link_name = "rs_mp_shared_cmd_all_multi_levels"]
    fn cmd_all_multi_levels();
    #[link_name = "rs_mp_shared_cmd_Multi_path_type"]
    fn cmd_Multi_path_type();
}

#[export_name = "ccmd_all_multi_levels"]
static mut CCMD_ALL_MULTI_LEVELS: ConsoleCommand = ConsoleCommand([0; 24]);
#[export_name = "ccmd_load_mlayout"]
static mut CCMD_LOAD_MLAYOUT: ConsoleCommand = ConsoleCommand([0; 24]);
#[export_name = "ccmd_save_mlayout"]
static mut CCMD_SAVE_MLAYOUT: ConsoleCommand = ConsoleCommand([0; 24]);
#[export_name = "ccmd_disp_rate"]
static mut CCMD_DISP_RATE: ConsoleCommand = ConsoleCommand([0; 24]);
#[export_name = "ccmd_Multi_path_type"]
static mut CCMD_MULTI_PATH_TYPE: ConsoleCommand = ConsoleCommand([0; 24]);

#[no_mangle]
pub unsafe extern "C" fn rs_startup_mp_stub() {
    console_command(&raw mut CCMD_ALL_MULTI_LEVELS, c"all_multi_levels", c"Toggles All_multi_levels", cmd_all_multi_levels);
    console_command(&raw mut CCMD_LOAD_MLAYOUT, c"load_mlayout", c"Load a monster layout file", cmd_load_mlayout);
    console_command(&raw mut CCMD_SAVE_MLAYOUT, c"save_mlayout", c"Save a monster layout file", cmd_save_mlayout);
    console_command(&raw mut CCMD_DISP_RATE, c"disp_rate", c"Toggle whether net rate info for a packet is displayed", crate::mp_stub::cmd_disp_rate);
    console_command(&raw mut CCMD_MULTI_PATH_TYPE, c"Multi_path_type", c"Sets the method used to generate paths on multiplayer machiens", cmd_Multi_path_type);
}
