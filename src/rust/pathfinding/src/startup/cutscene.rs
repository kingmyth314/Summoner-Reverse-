//! game/unnamed_cutscene_0x434900.cpp's start-up objects (round 13, data_c), in the unit's definition order: the_cutscene (built by its
//! C++ constructor: its 50 camera sequences have a virtual table), then three console commands. cutscene_entries and cutscene_alloc_pool
//! have a zero start value.
use super::*;

extern "C" {
    #[link_name = "rs_ctor_cutscene"] fn startup_c_cutscene(p: *mut core::ffi::c_void);
    static mut the_cutscene: [u8; 6112];
    static mut ccmd_play_cutscene: ConsoleCommand;
    static mut ccmd_play_and_load_cutscene: ConsoleCommand;
    static mut ccmd_stop_cutscene: ConsoleCommand;
    #[link_name = "rs_console_saves_cmd_play_cutscene"]
    fn cmd_play_cutscene();
    #[link_name = "rs_console_saves_cmd_play_and_load_cutscene"]
    fn cmd_play_and_load_cutscene();
    #[link_name = "rs_cutscene_cmd_stop_cutscene"]
    fn cmd_stop_cutscene();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_cutscene() {
    startup_c_cutscene((&raw mut the_cutscene) as *mut core::ffi::c_void);
    console_command(&raw mut ccmd_play_cutscene, c"play_cutscene", c"Play a cutscene", cmd_play_cutscene);
    console_command(&raw mut ccmd_play_and_load_cutscene, c"play_and_load_cutscene", c"Play a cutscene and loads the level associated with it", cmd_play_and_load_cutscene);
    console_command(&raw mut ccmd_stop_cutscene, c"stop_cutscene", c"Stop the current cutscene", cmd_stop_cutscene);
}
