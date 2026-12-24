//! vsdk/console.cpp's start-up objects (round 13 stage 2, data_a; src/rust/notes/data-hand-data_a.md): two console commands, in the unit's definition order.
//! Called from the unit's STARTUP_SLOT under RUST_DATA_<GROUP>_HAND. Not original code.
use super::*;

extern "C" {
    static mut ccmd_print_to_file: ConsoleCommand;
    static mut ccmd_script: ConsoleCommand;
    #[link_name = "rs_console_saves_cmd_print_to_file"]
    fn cmd_print_to_file();
    #[link_name = "rs_console_saves_cmd_script"]
    fn cmd_script();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_console() {
    console_command(&raw mut ccmd_print_to_file, c"print_to_file", c"Print out console commands to the text file console.txt", cmd_print_to_file);
    console_command(&raw mut ccmd_script, c"script", c"Runs a console script file (.vcs)", cmd_script);
}
