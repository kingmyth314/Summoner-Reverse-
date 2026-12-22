//! game/unnamed_render_scene_0x481680.cpp's start-up objects (round 13, data_c): 8 console commands, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_lod_dist: ConsoleCommand;
    static mut ccmd_main_lod_dist: ConsoleCommand;
    static mut ccmd_render_level: ConsoleCommand;
    static mut ccmd_render_characters: ConsoleCommand;
    static mut ccmd_render_effects: ConsoleCommand;
    static mut ccmd_set_fog: ConsoleCommand;
    static mut ccmd_Cull_ground: ConsoleCommand;
    static mut ccmd_Cull_ground_too: ConsoleCommand;
    #[link_name = "_Z12cmd_lod_distv"]
    fn cmd_lod_dist();
    #[link_name = "_Z17cmd_main_lod_distv"]
    fn cmd_main_lod_dist();
    #[link_name = "_Z16cmd_render_levelv"]
    fn cmd_render_level();
    #[link_name = "_Z21cmd_render_charactersv"]
    fn cmd_render_characters();
    #[link_name = "_Z18cmd_render_effectsv"]
    fn cmd_render_effects();
    #[link_name = "_Z11cmd_set_fogv"]
    fn cmd_set_fog();
    #[link_name = "_Z15cmd_Cull_groundv"]
    fn cmd_Cull_ground();
    #[link_name = "_Z19cmd_Cull_ground_toov"]
    fn cmd_Cull_ground_too();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_render_scene() {
    console_command(&raw mut ccmd_lod_dist, c"lod_dist", c"Sets Character_lod_dist", cmd_lod_dist);
    console_command(&raw mut ccmd_main_lod_dist, c"main_lod_dist", c"Sets Main_character_lod_dist", cmd_main_lod_dist);
    console_command(&raw mut ccmd_render_level, c"render_level", c"Toggles Render_level", cmd_render_level);
    console_command(&raw mut ccmd_render_characters, c"render_characters", c"Toggles Render_characters", cmd_render_characters);
    console_command(&raw mut ccmd_render_effects, c"render_effects", c"Toggles Render_effects", cmd_render_effects);
    console_command(&raw mut ccmd_set_fog, c"set_fog", c"Set the fogging clip plane.", cmd_set_fog);
    console_command(&raw mut ccmd_Cull_ground, c"Cull_ground", c"Toggles Cull_ground", cmd_Cull_ground);
    console_command(&raw mut ccmd_Cull_ground_too, c"Cull_ground_too", c"Toggles Cull_ground_too", cmd_Cull_ground_too);
}
