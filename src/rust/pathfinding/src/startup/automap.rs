//! game/new_automap.cpp's start-up objects (round 13 stage 2, data_a; src/rust/notes/data-hand-data_a.md): four console commands (the colours and the timer are constant start values), in the unit's definition order.
//! Called from the unit's STARTUP_SLOT under RUST_DATA_<GROUP>_HAND. Not original code.
use super::*;

extern "C" {
    static mut ccmd_map_grid: ConsoleCommand;
    static mut ccmd_show_coordinates: ConsoleCommand;
    static mut ccmd_reset_map_labels: ConsoleCommand;
    static mut ccmd_map_mask: ConsoleCommand;
    #[link_name = "rs_automap_cmd_map_grid"]
    fn cmd_map_grid();
    #[link_name = "rs_automap_cmd_show_coordinates"]
    fn cmd_show_coordinates();
    #[link_name = "rs_automap_cmd_reset_map_labels"]
    fn cmd_reset_map_labels();
    #[link_name = "rs_automap_cmd_map_mask"]
    fn cmd_map_mask();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_automap() {
    console_command(&raw mut ccmd_map_grid, c"map_grid", c"Toggles Map_grid", cmd_map_grid);
    console_command(&raw mut ccmd_show_coordinates, c"show_coordinates", c"Toggles Show_coordinates", cmd_show_coordinates);
    console_command(&raw mut ccmd_reset_map_labels, c"reset_map_labels", c"Reset automap labels for this level/script", cmd_reset_map_labels);
    console_command(&raw mut ccmd_map_mask, c"map_mask", c"Toggles Map_mask", cmd_map_mask);
}
