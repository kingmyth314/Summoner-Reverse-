//! game/gameplay.cpp's start-up objects (round 13, data_c), in the unit's definition order: loading_bar_corners (computed from the
//! screen size, which is 0 before WinMain), nine console commands, the help window (a ui_window). game_camera has a constant start
//! value (data/party/hand_game_gameplay.rs).
use super::*;

extern "C" {
    static mut loading_bar_corners: [i32; 8];
    static mut gameplay_help_window: [u8; 1384];
    #[link_name = "rs_gr2d_screen_width"]
    fn gr_screen_width() -> i32;
    #[link_name = "rs_gr2d_screen_height"]
    fn gr_screen_height() -> i32;
    static mut ccmd_full_party: ConsoleCommand;
    static mut ccmd_dump_sound_usage: ConsoleCommand;
    static mut ccmd_add_xp: ConsoleCommand;
    static mut ccmd_Give_all_items: ConsoleCommand;
    static mut ccmd_render_3d_obstacles: ConsoleCommand;
    static mut ccmd_character: ConsoleCommand;
    static mut ccmd_flece: ConsoleCommand;
    static mut ccmd_jekhar: ConsoleCommand;
    static mut ccmd_rosalind: ConsoleCommand;
    #[link_name = "rs_gameplay_cmd_full_party"]
    fn cmd_full_party();
    #[link_name = "rs_gameplay_cmd_dump_sound_usage"]
    fn cmd_dump_sound_usage();
    #[link_name = "rs_gameplay_cmd_add_xp"]
    fn cmd_add_xp();
    #[link_name = "rs_gameplay_cmd_give_all_items"]
    fn cmd_Give_all_items();
    #[link_name = "rs_gameplay_cmd_render_3d_obstacles"]
    fn cmd_render_3d_obstacles();
    #[link_name = "rs_gameplay_cmd_character"]
    fn cmd_character();
    #[link_name = "rs_gameplay_cmd_flece"]
    fn cmd_flece();
    #[link_name = "rs_gameplay_cmd_jekhar"]
    fn cmd_jekhar();
    #[link_name = "rs_gameplay_cmd_rosalind"]
    fn cmd_rosalind();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_gameplay() {
    // int loading_bar_corners[8] = { ... } (0x609fc0): the C++ evaluates each product in double (-ffp-eval-method=double) and truncates.
    let w = |k: f32| (gr_screen_width() as f64 * k as f64) as i32;
    let h = |k: f32| (gr_screen_height() as f64 * k as f64) as i32;
    let c = &raw mut loading_bar_corners;
    (*c)[0] = w(0.25);
    (*c)[1] = h(0.71875);
    (*c)[2] = w(0.25) - w(-0.5);
    (*c)[3] = h(0.71875);
    (*c)[4] = w(0.25) - w(-0.5);
    (*c)[5] = h(0.71875) - h(-0.058333334);
    (*c)[6] = w(0.25);
    (*c)[7] = h(0.71875) - h(-0.058333334);
    console_command(&raw mut ccmd_full_party, c"full_party", c"Toggles Full_party", cmd_full_party);
    console_command(&raw mut ccmd_dump_sound_usage, c"dump_sound_usage", c"Toggles Dump_sound_usage", cmd_dump_sound_usage);
    console_command(&raw mut ccmd_add_xp, c"add_xp", c"Adds experience points to currently selected character", cmd_add_xp);
    console_command(&raw mut ccmd_Give_all_items, c"Give_all_items", c"Toggles Give_all_items", cmd_Give_all_items);
    console_command(&raw mut ccmd_render_3d_obstacles, c"render_3d_obstacles", c"Toggles Render_3d_obstacles", cmd_render_3d_obstacles);
    console_command(&raw mut ccmd_character, c"character", c"Set the current main character", cmd_character);
    console_command(&raw mut ccmd_flece, c"flece", c"Add Flece to the game", cmd_flece);
    console_command(&raw mut ccmd_jekhar, c"jekhar", c"Add Jekhar to the game", cmd_jekhar);
    console_command(&raw mut ccmd_rosalind, c"rosalind", c"Add Rosalind to the game", cmd_rosalind);
    ui_window((&raw mut gameplay_help_window) as *mut core::ffi::c_void);
}
