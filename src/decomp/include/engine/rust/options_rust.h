// engine/rust/options_rust.h - the Rust port, round 9, module options (docs/future/rust-port.md, src/rust/notes/options.md,
// 2026-12-17): the options screen (screen 12, game/new_options.cpp, Sum.exe 0x41ee90-0x4205ae) also written in Rust
// (src/rust/pathfinding/src/options.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_OPTIONS (tools/link-build.mjs --rust / --rust-check, clang x64).
// With RUST_OPTIONS each of the unit's 36 functions sits in a window that renames its definition to cpp_<name>; the calls
// inside the bodies keep the public names, which modern/rust_options.cpp defines (forwarding to the Rust export
// rs_options_<name>, or with RUST_OPTIONS_CHECK running both sides for the compared calls). The unit's data stays C++'s;
// the Rust reads it by its plain names. Everything the Rust calls in other C++ goes through the glue's extern "C" shims
// options_cb_*. Under RUST_OPTIONS_CHECK the unit's own calls that change the world outside it are #defined to the
// recorders options_rec_* (the registry module's device, src/rust/notes/registry.md): they log the call for the
// comparison, then make it.
#ifndef ENGINE_RUST_OPTIONS_RUST_H
#define ENGINE_RUST_OPTIONS_RUST_H

#include <stddef.h>
#include "vsdk/gr/gr.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"

#ifdef _WIN64
// The layouts the Rust mirrors (options.rs asserts the same numbers).
static_assert(sizeof(ui_button_def) == 0x40 && offsetof(ui_button_def, pos) == 0x24 && offsetof(ui_button_def, flags) == 0x3c,
              "options_rust: ui_button_def");
static_assert(sizeof(ui_button_state) == 0x18 && offsetof(ui_button_state, bitmap) == 4 && offsetof(ui_button_state, x) == 8
              && offsetof(ui_button_state, w) == 0x10, "options_rust: ui_button_state");
static_assert(sizeof(SummonerOptions) == 0x40 && offsetof(SummonerOptions, eax) == 8 && offsetof(SummonerOptions, invert_camera) == 9
              && offsetof(SummonerOptions, combat_flag) == 0x0c && offsetof(SummonerOptions, solo_confirm) == 0x0d
              && offsetof(SummonerOptions, dialogue_camera) == 0x10 && offsetof(SummonerOptions, detail_14) == 0x14
              && offsetof(SummonerOptions, detail_18) == 0x18 && offsetof(SummonerOptions, texture_quality) == 0x1c
              && offsetof(SummonerOptions, lightmaps_off) == 0x20 && offsetof(SummonerOptions, cfg_21) == 0x21
              && offsetof(SummonerOptions, detail_24) == 0x24 && offsetof(SummonerOptions, fog_quality) == 0x28
              && offsetof(SummonerOptions, antialias) == 0x2c && offsetof(SummonerOptions, gamma_correction) == 0x30
              && offsetof(SummonerOptions, cfg_34) == 0x34 && offsetof(SummonerOptions, camera_speed) == 0x38
              && offsetof(SummonerOptions, cfg_3c) == 0x3c, "options_rust: SummonerOptions");
static_assert(sizeof(Color) == 4, "options_rust: Color");
#endif

// The C++ reference bodies (the unit compiled with RUST_OPTIONS).
void cpp_options_load_bitmaps();
void cpp_options_init(bool in_game);
void cpp_options_set_sfx_volume(float volume);
void cpp_options_set_music_volume(float volume);
void cpp_options_set_camera_speed(float speed);
void cpp_options_apply_gamma(float gamma);
void cpp_options_set_eax(bool on);
void cpp_options_set_solo_confirm(bool on);
void cpp_options_set_invert_camera(bool on);
void cpp_options_set_dialogue_camera(int mode);
void cpp_options_set_cfg_3c(bool on);
void cpp_options_set_combat_flag(bool on);
void cpp_options_set_party_model_detail(int level);
void cpp_options_set_model_detail(int level);
void cpp_options_set_texture_quality(int quality);
void cpp_options_set_lightmaps_off(bool off);
void cpp_options_set_cfg_21(bool on);
void cpp_options_set_detail_24(int level);
void cpp_options_set_fog_quality(int quality);
void cpp_options_set_antialias(bool on);
void cpp_options_set_cfg_34(bool on);
void cpp_options_leave();
bool cpp_options_mouse_in_panel(int x, int y);
void cpp_options_apply_and_save();
void cpp_options_restore_volumes();
int  cpp_options_frame(int key);
int  cpp_options_handle_click(int key);
void cpp_options_close();
void cpp_options_update_buttons();
void cpp_options_button_action(int button);
void cpp_options_drag_sliders();
void cpp_options_draw();
void cpp_options_draw_sfx_slider();
void cpp_options_draw_music_slider();
void cpp_options_draw_camera_speed_slider();
void cpp_options_draw_gamma_slider();

// The public name no header declares (the interface manager declares it locally).
bool options_mouse_in_panel(int x, int y);

// The function slots of the counters (the order of options.rs's C_* constants).
enum {
    RS_OPTIONS_LOAD_BITMAPS, RS_OPTIONS_INIT, RS_OPTIONS_SET_SFX_VOLUME, RS_OPTIONS_SET_MUSIC_VOLUME,
    RS_OPTIONS_SET_CAMERA_SPEED, RS_OPTIONS_APPLY_GAMMA, RS_OPTIONS_SET_EAX, RS_OPTIONS_SET_SOLO_CONFIRM,
    RS_OPTIONS_SET_INVERT_CAMERA, RS_OPTIONS_SET_DIALOGUE_CAMERA, RS_OPTIONS_SET_CFG_3C, RS_OPTIONS_SET_COMBAT_FLAG,
    RS_OPTIONS_SET_PARTY_MODEL_DETAIL, RS_OPTIONS_SET_MODEL_DETAIL, RS_OPTIONS_SET_TEXTURE_QUALITY,
    RS_OPTIONS_SET_LIGHTMAPS_OFF, RS_OPTIONS_SET_CFG_21, RS_OPTIONS_SET_DETAIL_24, RS_OPTIONS_SET_FOG_QUALITY,
    RS_OPTIONS_SET_ANTIALIAS, RS_OPTIONS_SET_CFG_34, RS_OPTIONS_LEAVE, RS_OPTIONS_MOUSE_IN_PANEL,
    RS_OPTIONS_APPLY_AND_SAVE, RS_OPTIONS_RESTORE_VOLUMES, RS_OPTIONS_FRAME, RS_OPTIONS_HANDLE_CLICK, RS_OPTIONS_CLOSE,
    RS_OPTIONS_UPDATE_BUTTONS, RS_OPTIONS_BUTTON_ACTION, RS_OPTIONS_DRAG_SLIDERS, RS_OPTIONS_DRAW,
    RS_OPTIONS_DRAW_SFX_SLIDER, RS_OPTIONS_DRAW_MUSIC_SLIDER, RS_OPTIONS_DRAW_CAMERA_SPEED_SLIDER,
    RS_OPTIONS_DRAW_GAMMA_SLIDER,
    RS_OPTIONS_COUNT
};

extern "C" {
extern unsigned long long rs_options_counters[RS_OPTIONS_COUNT];
extern int rs_options_fault;
void rs_options_load_bitmaps();
void rs_options_init(bool in_game);
void rs_options_set_sfx_volume(float volume);
void rs_options_set_music_volume(float volume);
void rs_options_set_camera_speed(float speed);
void rs_options_apply_gamma(float gamma);
void rs_options_set_eax(bool on);
void rs_options_set_solo_confirm(bool on);
void rs_options_set_invert_camera(bool on);
void rs_options_set_dialogue_camera(int mode);
void rs_options_set_cfg_3c(bool on);
void rs_options_set_combat_flag(bool on);
void rs_options_set_party_model_detail(int level);
void rs_options_set_model_detail(int level);
void rs_options_set_texture_quality(int quality);
void rs_options_set_lightmaps_off(bool off);
void rs_options_set_cfg_21(bool on);
void rs_options_set_detail_24(int level);
void rs_options_set_fog_quality(int quality);
void rs_options_set_antialias(bool on);
void rs_options_set_cfg_34(bool on);
void rs_options_leave();
bool rs_options_mouse_in_panel(int x, int y);
void rs_options_apply_and_save();
void rs_options_restore_volumes();
int  rs_options_frame(int key);
int  rs_options_handle_click(int key);
void rs_options_close();
void rs_options_update_buttons();
void rs_options_button_action(int button);
void rs_options_drag_sliders();
void rs_options_draw();
void rs_options_draw_sfx_slider();
void rs_options_draw_music_slider();
void rs_options_draw_camera_speed_slider();
void rs_options_draw_gamma_slider();
}

#ifdef RUST_OPTIONS_CHECK
// The recorders of the unit's world calls (modern/rust_options.cpp): log the call when a comparison records, then make it.
void options_rec_snd_set_group_volume(int group, float volume);
void options_rec_music_set_volume(float volume);
void options_rec_eax_restore_reverb();
void options_rec_eax_mute_reverb();
void options_rec_gr_set_gamma(float gamma);
void options_rec_game_pause(int a, int b);
void options_rec_game_unpause();
void options_rec_summoner_cfg_save();
void options_rec_options_apply_detail();
int  options_rec_game_play_sound(int handle, float volume, float pan, int unused, int group);
void options_rec_interface_set_screen(int id, void *arg);
#endif

#endif
