//! game/player.cpp's start-up objects (round 13, data_c): one console command, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_max_skills: ConsoleCommand;
    #[link_name = "_Z14cmd_max_skillsv"]
    fn cmd_max_skills();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_player() {
    console_command(&raw mut ccmd_max_skills, c"max_skills", c"Toggles Max_skills", cmd_max_skills);
}
