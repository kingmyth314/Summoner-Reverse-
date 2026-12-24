//! game/summoner.cpp's start-up objects: the options' default values (0x43d190), nine command-line parameters
//! (0x43d230 to 0x43d4b0) and three console commands (0x43d500 on).
use super::*;
use crate::main_loop::SummonerOptions;

extern "C" {
    static mut Summoner_options: SummonerOptions;
    static mut cmdline_param_port: CmdLineParam;
    static mut cmdline_param_directsound3d: CmdLineParam;
    static mut cmdline_param_eax: CmdLineParam;
    static mut cmdline_param_pack: CmdLineParam;
    static mut cmdline_param_glide: CmdLineParam;
    static mut cmdline_param_direct3d: CmdLineParam;
    static mut cmdline_param_800: CmdLineParam;
    static mut cmdline_param_1024: CmdLineParam;
    static mut cmdline_param_dsinit: CmdLineParam;
    static mut ccmd_gamma: ConsoleCommand;
    static mut ccmd_play_sound: ConsoleCommand;
    static mut ccmd_stop_sound: ConsoleCommand;
    #[link_name = "rs_main_loop_cmd_gamma"]
    fn cmd_gamma();
    #[link_name = "rs_main_loop_cmd_play_sound"]
    fn cmd_play_sound();
    #[link_name = "rs_main_loop_cmd_stop_sound"]
    fn cmd_stop_sound();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_summoner() {
    set_defaults(&raw mut Summoner_options);
    cmdline_param(&raw mut cmdline_param_port, c"-port", c"", true);
    cmdline_param(&raw mut cmdline_param_directsound3d, c"-directsound3d", c"", false);
    cmdline_param(&raw mut cmdline_param_eax, c"-eax", c"", false);
    cmdline_param(&raw mut cmdline_param_pack, c"-pack", c"", false);
    cmdline_param(&raw mut cmdline_param_glide, c"-glide", c"", false);
    cmdline_param(&raw mut cmdline_param_direct3d, c"-direct3d", c"", false);
    cmdline_param(&raw mut cmdline_param_800, c"-800", c"", false);
    cmdline_param(&raw mut cmdline_param_1024, c"-1024", c"", false);
    cmdline_param(&raw mut cmdline_param_dsinit, c"-dsinit", c"", false);
    console_command(&raw mut ccmd_gamma, c"gamma", c"Sets Summoner_options.gamma_correction", cmd_gamma);
    console_command(&raw mut ccmd_play_sound, c"play_sound", c"Streams a wav file from disk", cmd_play_sound);
    console_command(&raw mut ccmd_stop_sound, c"stop_sound", c"Stops all sounds that are playing", cmd_stop_sound);
}

/// SummonerOptions::SummonerOptions (set_defaults, D605).
unsafe fn set_defaults(o: *mut SummonerOptions) {
    (*o).sfx_volume = 1.0;
    (*o).music_volume = 1.0;
    (*o).eax = 1;
    (*o).invert_camera = 0;
    (*o).unk_0a = 0;
    (*o).unk_0b = 0;
    (*o).combat_flag = 0;
    (*o).solo_confirm = 0;
    (*o).dialogue_camera = 0;
    (*o).detail_14 = 2;
    (*o).detail_18 = 2;
    (*o).texture_quality = 2;
    (*o).lightmaps_off = 0;
    (*o).cfg_21 = 1;
    (*o).detail_24 = 2;
    (*o).fog_quality = 0;
    (*o).antialias = 0;
    (*o).gamma_correction = 1.0;
    (*o).cfg_34 = 1;
    (*o).camera_speed = 1.0;
    (*o).cfg_3c = 1;
}
