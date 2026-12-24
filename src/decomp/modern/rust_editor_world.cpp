// The Rust port, round 13 (docs/future/rust-port.md, 2026-12-21): the glue of the module editor_world (the script editor, part 3: the frame, input, picking, drawing, placing and deleting, the ray, sphere and small widget helpers only the editor uses)
// for tools/link-build.mjs --rust / --rust-check. Empty without RUST_EDITOR_WORLD. Not original code.
// Notes: src/rust/notes/editor_world.md.
//
// --rust: every public name below forwards to the Rust export rs_editor_world_<name> (src/rust/pathfinding/src/editor_world.rs).
// --rust-check (the outermost call only, the depth guard of rust_glue.h):
// - compared (the Rust first on a snapshot, written back, then the C++; the game keeps the C++'s state): the three ray
//   tests, the two sound emitter getters, the three ui_button latch functions, ui_window::is_shown /
//   find_gadget_by_id, ui_get_top_modal_window, script_editor_no_window_open, script_editor_ray_hit_object and
//   script_editor_pick_hover (the hover record and the pick distance), script_editor_set_status and
//   script_editor_navpoint_in_use (the status text and string_buffer; the status timer is set by both sides, the C++'s
//   last), script_editor_focus_selection and select_prev / next / first (the selection record and the New and Change
//   buttons' flags). Nothing here draws a random number.
// - trace-only (they draw, open windows, create or delete characters and navpoints, or change the UI): the rest.
// Differences go to experimental.log ("rust editor_world: <name> differs ..."), with counters every 5 s and at exit
// ([Debug] ExperimentalLog=1). [Debug] RustEditorWorldFault=N plants a fault (editor_world.rs).
#ifdef RUST_EDITOR_WORLD
#ifndef RUST_EDITOR_WORLD_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/editor_world.rs, the alias rows in tools/retire-aliases-screens.mjs)

#include "engine/rust/editor_world_rust.h"
#include <stddef.h>
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/camera/camera.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/ai/pathfinding.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/script_internal.h"
#include "summoner/unnamed_script_editor_0x4de0b0.h"
#include "summoner/level_info.h"
#include "summoner/summoner.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// ---- The layout the Rust uses (editor_world.rs's constants; x64) -------------------------------------------------
#define EW_OFF(T, f, v) static_assert(__builtin_offsetof(T, f) == (v), "editor_world.rs: " #T "::" #f)
#define EW_SIZE(T, v) static_assert(sizeof(T) == (v), "editor_world.rs: sizeof " #T)
EW_OFF(Character, type, 0x18); EW_OFF(Character, pos, 0x1c); EW_OFF(Character, start_navpoint, 0x40);
EW_OFF(Character, orient, 0x48); EW_OFF(Character, live_next, 0x330); EW_OFF(Character, live_prev, 0x338);
EW_OFF(Character, flags, 0x340); EW_OFF(Character, ai, 0x348); EW_OFF(Character, layer, 0x6f0);
EW_OFF(Character, cutscene_object, 0x744); EW_OFF(Character, info, 0x788);
EW_OFF(char_info, name, 0); EW_OFF(char_info, species, 0x20); EW_OFF(char_info, team, 0xe0); EW_OFF(char_info, size, 0xe4);
EW_SIZE(char_info, 0x488);
EW_OFF(navpoint, name, 0); EW_OFF(navpoint, heading, 0x10); EW_OFF(navpoint, pos, 0x14); EW_OFF(navpoint, layer, 0x20);
EW_OFF(navpoint, ground_height, 0x24); EW_OFF(navpoint, type, 0x28); EW_OFF(navpoint, level_item, 0x2c); EW_SIZE(navpoint, 0x30);
EW_OFF(s3d_navpoint, orient, 0x8); EW_OFF(s3d_navpoint, pos, 0x2c); EW_SIZE(s3d_navpoint, 0x38);
EW_OFF(lobj, name, 0); EW_OFF(lobj, mesh, 0x8); EW_OFF(lobj, flags, 0x10); EW_OFF(lobj, pos, 0x28); EW_OFF(lobj, orient, 0x34);
EW_OFF(lobj, bbox_min, 0x64); EW_OFF(lobj, bbox_max, 0x70); EW_OFF(s3d_geometry, _unk30, 0x4c);
EW_OFF(lc_entry, object, 0); EW_SIZE(lc_entry, 0x110);
EW_OFF(level_ambient, emitter, 0); EW_OFF(level_ambient, pos, 4); EW_SIZE(level_ambient, 0x10);
EW_OFF(snd_sound, min_range, 0x2c); EW_OFF(snd_sound, max_range, 0x30); EW_SIZE(snd_sound, 0x40);
EW_OFF(sound_emitter, sound, 0x10); EW_OFF(sound_emitter, repeat_delay, 0x5c); EW_SIZE(sound_emitter, 0x80);
EW_OFF(script_object, actions, 0x8); EW_OFF(script_object, num_actions, 0x6d4); EW_OFF(script_object, cur_action, 0x6d8);
EW_OFF(script_object, handle, 0x6dc); EW_SIZE(script_object, 0x708);
EW_OFF(script_action, type, 0); EW_OFF(script_action, nav, 0x8); EW_SIZE(script_action, 0x20);
EW_OFF(level_trigger, name, 0); EW_OFF(level_trigger, type, 0x50); EW_OFF(level_trigger, nav, 0x60); EW_SIZE(level_trigger, 0x70);
EW_OFF(cutscene_saved_item, c, 0); EW_OFF(cutscene_saved_item, item, 8); EW_OFF(cutscene_saved_item, slot, 0x10);
EW_SIZE(cutscene_saved_item, 0x18);
EW_OFF(ui_element, hidden, 0x20); EW_OFF(ui_element, id, 0x124); EW_OFF(ui_gadget, window_next, 0x290);
EW_OFF(ui_button, flags, 0x2b0); EW_OFF(ui_inputbox, max_length, 0x5c0); EW_OFF(ui_listbox_entry, data, 0x48);
EW_OFF(ui_window, flags, 0x268); EW_OFF(ui_window, gadgets, 0x270); EW_OFF(ui_window, next, 0x558);
EW_OFF(camera, target, 0x158); EW_OFF(camera, view_pos, 0x288); EW_OFF(camera, view_orient, 0x294);
EW_OFF(gr_vertex, sx, 0xc); EW_OFF(gr_vertex, sy, 0x10); EW_OFF(gr_vertex, flags, 0x19); EW_SIZE(gr_vertex, 0x30);
EW_OFF(lobj_ray, start, 0); EW_OFF(lobj_ray, dir, 0xc); EW_OFF(lobj_ray, _unk18, 0x18); EW_OFF(lobj_ray, flags, 0x1c);
EW_OFF(lobj_ray, require_flags, 0x20); EW_OFF(lobj_ray, exclude_flags, 0x24); EW_SIZE(lobj_ray, 0x4c);
EW_OFF(lobj_hit, num_hits, 0); EW_OFF(lobj_hit, t, 4); EW_OFF(lobj_hit, face, 0x24); EW_SIZE(lobj_hit, 0x2c);
EW_SIZE(plane, 0x10); EW_OFF(ix_ray, origin, 0); EW_OFF(ix_ray, dir, 0xc); EW_SIZE(ix_ray, 0x18); EW_SIZE(matrix, 0x24);
EW_SIZE(script_editor_pick, 0x48); EW_OFF(script_editor_pick, object, 0x40);
EW_OFF(decltype(level_info), session_time, 0x60);
EW_OFF(decltype(level_s3d), num_navpoints, 0x58); EW_OFF(decltype(level_s3d), navpoints, 0x60);
static_assert(UI_BUTTON_LATCHED == 0x20 && UI_WINDOW_MODAL == 0x20 && UI_EVENT_PRESSED == 12, "editor_world.rs: UI constants");
static_assert(MAX_NAVPOINTS == 750 && SOUND_MAX_EMITTERS == 128, "editor_world.rs: table sizes");

static const char *const fn_names[EW_COUNT] = {
    "cutscene_script_rewind_actors", "script_editor_handle_input", "script_editor_draw_navpoints",
    "script_editor_on_delete", "script_editor_frame", "script_editor_add_navpoint", "script_editor_pick_hover",
    "script_editor_draw_marker", "script_editor_update_buttons", "script_editor_place_creature",
    "script_editor_navpoint_in_use", "script_replace_navpoint_references", "script_editor_select_prev",
    "script_editor_ray_hit_object", "script_editor_on_new", "script_editor_show_selection_panel",
    "script_editor_select_next", "script_editor_focus_selection", "navpoint_set_name", "cmd_render_s3d_navpoints",
    "script_editor_select_first", "script_editor_add_camera_navpoint", "script_editor_on_pos_ori",
    "script_editor_clear_selection", "script_editor_on_prev_next", "script_editor_no_window_open",
    "script_editor_on_time_back", "script_editor_name_inputbox_cb", "script_editor_on_pause", "script_editor_set_status",
    "gr_draw_sphere", "gr_draw_arrow_3d", "ix_ray_boundingbox", "ix_ray_sphere", "ix_ray_box_oriented",
    "sound_emitter_get_sound", "sound_emitter_get_repeat_delay", "ui_button::set_latched", "ui_button::is_latched",
    "ui_button::toggle_latched", "ui_get_top_modal_window", "ui_window::is_shown", "ui_window::find_gadget_by_id",
};
// 1 = compared in the check build, 0 = trace-only.
static const unsigned char fn_checked[EW_COUNT] = {
    0, 0, 0, 0, 0, 0, 1, 0, 0, 0,     // rewind_actors .. place_creature (pick_hover compared)
    1, 0, 1, 1, 0, 0, 1, 1, 0, 0,     // navpoint_in_use .. cmd_render_s3d_navpoints
    1, 0, 0, 0, 0, 1, 0, 0, 0, 1,     // select_first .. set_status
    0, 0, 1, 1, 1, 1, 1, 1, 1, 1,     // the spheres and arrows (trace-only), the ray tests, getters, latches
    1, 1, 1,                          // top modal window, is_shown, find_gadget_by_id
};
RG_COUNTERS(EW_COUNT);
RG_MODULE(M, "editor_world", EW_COUNT, fn_names, rs_editor_world_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_EDITOR_WORLD_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }
void rust_editor_world_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        rs_editor_world_fault = exp_ini_int("Debug", "RustEditorWorldFault", 0);
        if (rs_editor_world_fault)
            exp_log("rust editor_world: PLANTED FAULT %d ([Debug] RustEditorWorldFault): a test run, not a game",
                    rs_editor_world_fault);
        exp_log("rust editor_world: %s", check ? "check mode (--rust-check)" : "--rust");
    }
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
void rust_editor_world_level_loaded() {}

#ifndef RUST_EDITOR_WORLD_CHECK
// ---- --rust: the public names forward to the Rust ------------------------------------------------------------------
void cutscene_script_rewind_actors() { rs_editor_world_cutscene_script_rewind_actors(); }
bool script_editor_no_window_open() { return rs_editor_world_no_window_open(); }
void script_editor_frame() { rs_editor_world_frame(); }
void script_editor_pick_hover() { rs_editor_world_pick_hover(); }
void script_editor_update_buttons() { rs_editor_world_update_buttons(); }
void script_editor_handle_input() { rs_editor_world_handle_input(); }
void script_editor_draw_navpoints() { rs_editor_world_draw_navpoints(); }
bool script_editor_on_pos_ori(int event, int value) { return rs_editor_world_on_pos_ori(event, value); }
bool script_editor_on_new(int event, int value) { return rs_editor_world_on_new(event, value); }
bool script_editor_on_delete(int event, int value) { return rs_editor_world_on_delete(event, value); }
bool script_editor_on_pause(int event, int value) { return rs_editor_world_on_pause(event, value); }
bool script_editor_on_time_back(int event, int value) { return rs_editor_world_on_time_back(event, value); }
bool script_editor_name_inputbox_cb(int event, int value) { return rs_editor_world_name_inputbox_cb(event, value); }
bool script_editor_on_prev_next(int event, int value) { return rs_editor_world_on_prev_next(event, value); }
void script_editor_clear_selection() { rs_editor_world_clear_selection(); }
void navpoint_set_name() { rs_editor_world_navpoint_set_name(); }
void script_editor_set_status(const char *text) { rs_editor_world_set_status(text); }
bool script_editor_ray_hit_object(vector3 *pos, matrix *orient, vector3 *size, float radius) { return rs_editor_world_ray_hit_object(pos, orient, size, radius); }
void script_editor_draw_marker(vector3 *pos, float height, matrix *orient, float size, gr::Mode mode) { rs_editor_world_draw_marker(pos, height, orient, size, mode); }
void script_editor_place_creature() { rs_editor_world_place_creature(); }
void script_editor_add_navpoint(int type) { rs_editor_world_add_navpoint(type); }
void script_editor_show_selection_panel() { rs_editor_world_show_selection_panel(); }
void script_editor_add_camera_navpoint() { rs_editor_world_add_camera_navpoint(); }
bool script_editor_navpoint_in_use() { return rs_editor_world_navpoint_in_use(); }
void script_replace_navpoint_references(navpoint *from, navpoint *to) { rs_editor_world_replace_navpoint_references(from, to); }
void script_editor_select_prev() { rs_editor_world_select_prev(); }
void script_editor_select_next() { rs_editor_world_select_next(); }
void script_editor_select_first() { rs_editor_world_select_first(); }
void script_editor_focus_selection() { rs_editor_world_focus_selection(); }
void cmd_render_s3d_navpoints() { rs_editor_world_cmd_render_s3d_navpoints(); }
bool gr_draw_sphere(const vector3 *pos, float radius, gr::Mode mode) { return rs_editor_world_gr_draw_sphere(pos, radius, mode); }
bool gr_draw_arrow_3d(const vector3 *pos, const matrix *orient, const vector3 *size, gr::Mode mode) { return rs_editor_world_gr_draw_arrow_3d(pos, orient, size, mode); }
bool ix_ray_box_oriented(ix_ray *ray, const vector3 *centre, const matrix *orient, const vector3 *size, vector3 *hit) { return rs_editor_world_ix_ray_box_oriented(ray, centre, orient, size, hit); }
bool ix_ray_boundingbox(const vector3 *min, const vector3 *max, const vector3 *origin, const vector3 *dir, vector3 *hit) { return rs_editor_world_ix_ray_boundingbox(min, max, origin, dir, hit); }
bool ix_ray_sphere(vector3 *hit, float *t, ix_ray *ray, float length, const vector3 *centre, float radius) { return rs_editor_world_ix_ray_sphere(hit, t, ray, length, centre, radius); }
int sound_emitter_get_sound(int emitter) { return rs_editor_world_sound_emitter_get_sound(emitter); }
int sound_emitter_get_repeat_delay(int emitter) { return rs_editor_world_sound_emitter_get_repeat_delay(emitter); }
void ui_button::set_latched(bool latched) { rs_editor_world_set_latched(this, latched); }
void ui_button::toggle_latched() { rs_editor_world_toggle_latched(this); }
bool ui_button::is_latched() { return rs_editor_world_is_latched(this); }
ui_window *ui_get_top_modal_window() { return rs_editor_world_ui_get_top_modal_window(); }
ui_gadget *ui_window::find_gadget_by_id(int id) { return rs_editor_world_find_gadget_by_id(this, id); }
bool ui_window::is_shown() { return rs_editor_world_is_shown(this); }

#else
// ---- --rust-check ----------------------------------------------------------------------------------------------------
static rg_snapshot snap;
static void begin(rg_check *k, int f)
{
    rg_begin(k, &M, f);
    rg_snap_clear(&snap);
}
static void finish(rg_check *k)
{
    rg_snap_compare(&snap, k, true);
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}
// The selection record and the two buttons focus_selection unlatches.
static void snap_selection()
{
    RG_SNAP_VAR(&snap, script_editor_sel);
    rg_snap_add(&snap, "new_button.flags", &script_editor_new_button.flags, sizeof script_editor_new_button.flags);
    rg_snap_add(&snap, "change_button.flags", &script_editor_change_button.flags, sizeof script_editor_change_button.flags);
}
// A void function of the selection: Rust on the snapshot, written back, then the C++.
static void compare_selection(int f, void (*rs)(), void (*cpp)())
{
    rg_check k;
    begin(&k, f);
    snap_selection();
    rg_snap_save(&snap);
    rs();
    rg_snap_mid(&snap);
    M.cpp[f]++;
    cpp();
    finish(&k);
}

void cutscene_script_rewind_actors() { RG_TRACE_ONLY(&M, EW_CUTSCENE_SCRIPT_REWIND_ACTORS, cpp_cutscene_script_rewind_actors()); }
bool script_editor_no_window_open()
{
    RG_NESTED(&M, EW_NO_WINDOW_OPEN, cpp_script_editor_no_window_open());
    rg_check k;
    begin(&k, EW_NO_WINDOW_OPEN);
    bool r = rs_editor_world_no_window_open();
    M.cpp[EW_NO_WINDOW_OPEN]++;
    bool c = cpp_script_editor_no_window_open();
    rg_ck_i(&k, "result", r, c);
    finish(&k);
    return c;
}
void script_editor_frame() { RG_TRACE_ONLY(&M, EW_FRAME, cpp_script_editor_frame()); }
void script_editor_pick_hover()
{
    RG_NESTED(&M, EW_PICK_HOVER, cpp_script_editor_pick_hover());
    rg_check k;
    begin(&k, EW_PICK_HOVER);
    RG_SNAP_VAR(&snap, script_editor_hover);
    RG_SNAP_VAR(&snap, script_editor_pick_distance);
    rg_snap_save(&snap);
    rs_editor_world_pick_hover();
    rg_snap_mid(&snap);
    M.cpp[EW_PICK_HOVER]++;
    cpp_script_editor_pick_hover();
    finish(&k);
}
void script_editor_update_buttons() { RG_TRACE_ONLY(&M, EW_UPDATE_BUTTONS, cpp_script_editor_update_buttons()); }
void script_editor_handle_input() { RG_TRACE_ONLY(&M, EW_HANDLE_INPUT, cpp_script_editor_handle_input()); }
void script_editor_draw_navpoints() { RG_TRACE_ONLY(&M, EW_DRAW_NAVPOINTS, cpp_script_editor_draw_navpoints()); }
bool script_editor_on_pos_ori(int event, int value) { RG_TRACE_ONLY(&M, EW_ON_POS_ORI, cpp_script_editor_on_pos_ori(event, value)); }
bool script_editor_on_new(int event, int value) { RG_TRACE_ONLY(&M, EW_ON_NEW, cpp_script_editor_on_new(event, value)); }
bool script_editor_on_delete(int event, int value) { RG_TRACE_ONLY(&M, EW_ON_DELETE, cpp_script_editor_on_delete(event, value)); }
bool script_editor_on_pause(int event, int value) { RG_TRACE_ONLY(&M, EW_ON_PAUSE, cpp_script_editor_on_pause(event, value)); }
bool script_editor_on_time_back(int event, int value) { RG_TRACE_ONLY(&M, EW_ON_TIME_BACK, cpp_script_editor_on_time_back(event, value)); }
bool script_editor_name_inputbox_cb(int event, int value) { RG_TRACE_ONLY(&M, EW_NAME_INPUTBOX_CB, cpp_script_editor_name_inputbox_cb(event, value)); }
bool script_editor_on_prev_next(int event, int value) { RG_TRACE_ONLY(&M, EW_ON_PREV_NEXT, cpp_script_editor_on_prev_next(event, value)); }
void script_editor_clear_selection() { RG_TRACE_ONLY(&M, EW_CLEAR_SELECTION, cpp_script_editor_clear_selection()); }
void navpoint_set_name() { RG_TRACE_ONLY(&M, EW_NAVPOINT_SET_NAME, cpp_navpoint_set_name()); }
static const char *ss_text;
static void rs_ss() { rs_editor_world_set_status(ss_text); }
static void cpp_ss() { cpp_script_editor_set_status(ss_text); }
void script_editor_set_status(const char *text)
{
    RG_NESTED(&M, EW_SET_STATUS, cpp_script_editor_set_status(text));
    rg_check k;
    begin(&k, EW_SET_STATUS);
    RG_SNAP_VAR(&snap, script_editor_status_text);
    rg_snap_save(&snap);
    ss_text = text;
    rs_ss();
    rg_snap_mid(&snap);
    M.cpp[EW_SET_STATUS]++;
    cpp_ss();
    finish(&k);
}
bool script_editor_ray_hit_object(vector3 *pos, matrix *orient, vector3 *size, float radius)
{
    RG_NESTED(&M, EW_RAY_HIT_OBJECT, cpp_script_editor_ray_hit_object(pos, orient, size, radius));
    rg_check k;
    begin(&k, EW_RAY_HIT_OBJECT);
    RG_SNAP_VAR(&snap, script_editor_hover);
    RG_SNAP_VAR(&snap, script_editor_pick_distance);
    rg_snap_save(&snap);
    bool r = rs_editor_world_ray_hit_object(pos, orient, size, radius);
    rg_snap_mid(&snap);
    M.cpp[EW_RAY_HIT_OBJECT]++;
    bool c = cpp_script_editor_ray_hit_object(pos, orient, size, radius);
    rg_ck_i(&k, "result", r, c);
    finish(&k);
    return c;
}
void script_editor_draw_marker(vector3 *pos, float height, matrix *orient, float size, gr::Mode mode) { RG_TRACE_ONLY(&M, EW_DRAW_MARKER, cpp_script_editor_draw_marker(pos, height, orient, size, mode)); }
void script_editor_place_creature() { RG_TRACE_ONLY(&M, EW_PLACE_CREATURE, cpp_script_editor_place_creature()); }
void script_editor_add_navpoint(int type) { RG_TRACE_ONLY(&M, EW_ADD_NAVPOINT, cpp_script_editor_add_navpoint(type)); }
void script_editor_show_selection_panel() { RG_TRACE_ONLY(&M, EW_SHOW_SELECTION_PANEL, cpp_script_editor_show_selection_panel()); }
void script_editor_add_camera_navpoint() { RG_TRACE_ONLY(&M, EW_ADD_CAMERA_NAVPOINT, cpp_script_editor_add_camera_navpoint()); }
bool script_editor_navpoint_in_use()
{
    RG_NESTED(&M, EW_NAVPOINT_IN_USE, cpp_script_editor_navpoint_in_use());
    rg_check k;
    begin(&k, EW_NAVPOINT_IN_USE);
    RG_SNAP_VAR(&snap, script_editor_status_text);
    rg_snap_add(&snap, "string_buffer", string_buffer, 0x200);
    rg_snap_save(&snap);
    bool r = rs_editor_world_navpoint_in_use();
    rg_snap_mid(&snap);
    M.cpp[EW_NAVPOINT_IN_USE]++;
    bool c = cpp_script_editor_navpoint_in_use();
    rg_ck_i(&k, "result", r, c);
    finish(&k);
    return c;
}
void script_replace_navpoint_references(navpoint *from, navpoint *to) { RG_TRACE_ONLY(&M, EW_REPLACE_NAVPOINT_REFERENCES, cpp_script_replace_navpoint_references(from, to)); }
void script_editor_select_prev()
{
    RG_NESTED(&M, EW_SELECT_PREV, cpp_script_editor_select_prev());
    compare_selection(EW_SELECT_PREV, rs_editor_world_select_prev, cpp_script_editor_select_prev);
}
void script_editor_select_next()
{
    RG_NESTED(&M, EW_SELECT_NEXT, cpp_script_editor_select_next());
    compare_selection(EW_SELECT_NEXT, rs_editor_world_select_next, cpp_script_editor_select_next);
}
void script_editor_select_first()
{
    RG_NESTED(&M, EW_SELECT_FIRST, cpp_script_editor_select_first());
    compare_selection(EW_SELECT_FIRST, rs_editor_world_select_first, cpp_script_editor_select_first);
}
void script_editor_focus_selection()
{
    RG_NESTED(&M, EW_FOCUS_SELECTION, cpp_script_editor_focus_selection());
    compare_selection(EW_FOCUS_SELECTION, rs_editor_world_focus_selection, cpp_script_editor_focus_selection);
}
void cmd_render_s3d_navpoints() { RG_TRACE_ONLY(&M, EW_CMD_RENDER_S3D_NAVPOINTS, cpp_cmd_render_s3d_navpoints()); }
bool gr_draw_sphere(const vector3 *pos, float radius, gr::Mode mode) { RG_TRACE_ONLY(&M, EW_GR_DRAW_SPHERE, cpp_gr_draw_sphere(pos, radius, mode)); }
bool gr_draw_arrow_3d(const vector3 *pos, const matrix *orient, const vector3 *size, gr::Mode mode) { RG_TRACE_ONLY(&M, EW_GR_DRAW_ARROW_3D, cpp_gr_draw_arrow_3d(pos, orient, size, mode)); }
bool ix_ray_box_oriented(ix_ray *ray, const vector3 *centre, const matrix *orient, const vector3 *size, vector3 *hit)
{
    RG_NESTED(&M, EW_IX_RAY_BOX_ORIENTED, cpp_ix_ray_box_oriented(ray, centre, orient, size, hit));
    rg_check k;
    begin(&k, EW_IX_RAY_BOX_ORIENTED);
    rg_snap_add(&snap, "hit", hit, sizeof *hit);
    rg_snap_save(&snap);
    bool r = rs_editor_world_ix_ray_box_oriented(ray, centre, orient, size, hit);
    rg_snap_mid(&snap);
    M.cpp[EW_IX_RAY_BOX_ORIENTED]++;
    bool c = cpp_ix_ray_box_oriented(ray, centre, orient, size, hit);
    rg_ck_i(&k, "result", r, c);
    finish(&k);
    return c;
}
bool ix_ray_boundingbox(const vector3 *min, const vector3 *max, const vector3 *origin, const vector3 *dir, vector3 *hit)
{
    RG_NESTED(&M, EW_IX_RAY_BOUNDINGBOX, cpp_ix_ray_boundingbox(min, max, origin, dir, hit));
    rg_check k;
    begin(&k, EW_IX_RAY_BOUNDINGBOX);
    rg_snap_add(&snap, "hit", hit, sizeof *hit);
    rg_snap_save(&snap);
    bool r = rs_editor_world_ix_ray_boundingbox(min, max, origin, dir, hit);
    rg_snap_mid(&snap);
    M.cpp[EW_IX_RAY_BOUNDINGBOX]++;
    bool c = cpp_ix_ray_boundingbox(min, max, origin, dir, hit);
    rg_ck_i(&k, "result", r, c);
    finish(&k);
    return c;
}
bool ix_ray_sphere(vector3 *hit, float *t, ix_ray *ray, float length, const vector3 *centre, float radius)
{
    RG_NESTED(&M, EW_IX_RAY_SPHERE, cpp_ix_ray_sphere(hit, t, ray, length, centre, radius));
    rg_check k;
    begin(&k, EW_IX_RAY_SPHERE);
    rg_snap_add(&snap, "hit", hit, sizeof *hit);
    rg_snap_add(&snap, "t", t, sizeof *t);
    rg_snap_save(&snap);
    bool r = rs_editor_world_ix_ray_sphere(hit, t, ray, length, centre, radius);
    rg_snap_mid(&snap);
    M.cpp[EW_IX_RAY_SPHERE]++;
    bool c = cpp_ix_ray_sphere(hit, t, ray, length, centre, radius);
    rg_ck_i(&k, "result", r, c);
    finish(&k);
    return c;
}
int sound_emitter_get_sound(int emitter)
{
    RG_NESTED(&M, EW_SOUND_EMITTER_GET_SOUND, cpp_sound_emitter_get_sound(emitter));
    rg_check k;
    begin(&k, EW_SOUND_EMITTER_GET_SOUND);
    int r = rs_editor_world_sound_emitter_get_sound(emitter);
    M.cpp[EW_SOUND_EMITTER_GET_SOUND]++;
    int c = cpp_sound_emitter_get_sound(emitter);
    rg_ck_i(&k, "result", r, c);
    finish(&k);
    return c;
}
int sound_emitter_get_repeat_delay(int emitter)
{
    RG_NESTED(&M, EW_SOUND_EMITTER_GET_REPEAT_DELAY, cpp_sound_emitter_get_repeat_delay(emitter));
    rg_check k;
    begin(&k, EW_SOUND_EMITTER_GET_REPEAT_DELAY);
    int r = rs_editor_world_sound_emitter_get_repeat_delay(emitter);
    M.cpp[EW_SOUND_EMITTER_GET_REPEAT_DELAY]++;
    int c = cpp_sound_emitter_get_repeat_delay(emitter);
    rg_ck_i(&k, "result", r, c);
    finish(&k);
    return c;
}
void ui_button::set_latched(bool latched)
{
    RG_NESTED(&M, EW_SET_LATCHED, RG_CPP_REF(ui_button_eo_cpp, this)->cpp_set_latched(latched));
    rg_check k;
    begin(&k, EW_SET_LATCHED);
    rg_snap_add(&snap, "flags", &flags, sizeof flags);
    rg_snap_save(&snap);
    rs_editor_world_set_latched(this, latched);
    rg_snap_mid(&snap);
    M.cpp[EW_SET_LATCHED]++;
    RG_CPP_REF(ui_button_eo_cpp, this)->cpp_set_latched(latched);
    finish(&k);
}
void ui_button::toggle_latched()
{
    RG_NESTED(&M, EW_TOGGLE_LATCHED, RG_CPP_REF(ui_button_eo_cpp, this)->cpp_toggle_latched());
    rg_check k;
    begin(&k, EW_TOGGLE_LATCHED);
    rg_snap_add(&snap, "flags", &flags, sizeof flags);
    rg_snap_save(&snap);
    rs_editor_world_toggle_latched(this);
    rg_snap_mid(&snap);
    M.cpp[EW_TOGGLE_LATCHED]++;
    RG_CPP_REF(ui_button_eo_cpp, this)->cpp_toggle_latched();
    finish(&k);
}
bool ui_button::is_latched()
{
    RG_NESTED(&M, EW_IS_LATCHED, RG_CPP_REF(ui_button_eo_cpp, this)->cpp_is_latched());
    rg_check k;
    begin(&k, EW_IS_LATCHED);
    bool r = rs_editor_world_is_latched(this);
    M.cpp[EW_IS_LATCHED]++;
    bool c = RG_CPP_REF(ui_button_eo_cpp, this)->cpp_is_latched();
    rg_ck_i(&k, "result", r, c);
    finish(&k);
    return c;
}
ui_window *ui_get_top_modal_window()
{
    RG_NESTED(&M, EW_GET_TOP_MODAL_WINDOW, cpp_ui_get_top_modal_window());
    rg_check k;
    begin(&k, EW_GET_TOP_MODAL_WINDOW);
    ui_window *r = rs_editor_world_ui_get_top_modal_window();
    M.cpp[EW_GET_TOP_MODAL_WINDOW]++;
    ui_window *c = cpp_ui_get_top_modal_window();
    rg_ck_p(&k, "result", r, c);
    finish(&k);
    return c;
}
ui_gadget *ui_window::find_gadget_by_id(int id)
{
    RG_NESTED(&M, EW_FIND_GADGET_BY_ID, RG_CPP_REF(ui_window_eo_cpp, this)->cpp_find_gadget_by_id(id));
    rg_check k;
    begin(&k, EW_FIND_GADGET_BY_ID);
    ui_gadget *r = rs_editor_world_find_gadget_by_id(this, id);
    M.cpp[EW_FIND_GADGET_BY_ID]++;
    ui_gadget *c = RG_CPP_REF(ui_window_eo_cpp, this)->cpp_find_gadget_by_id(id);
    rg_ck_p(&k, "result", r, c);
    finish(&k);
    return c;
}
bool ui_window::is_shown()
{
    RG_NESTED(&M, EW_IS_SHOWN, RG_CPP_REF(ui_window_eo_cpp, this)->cpp_is_shown());
    rg_check k;
    begin(&k, EW_IS_SHOWN);
    bool r = rs_editor_world_is_shown(this);
    M.cpp[EW_IS_SHOWN]++;
    bool c = RG_CPP_REF(ui_window_eo_cpp, this)->cpp_is_shown();
    rg_ck_i(&k, "result", r, c);
    finish(&k);
    return c;
}
#endif // RUST_EDITOR_WORLD_CHECK

#endif // RUST_EDITOR_WORLD_RETIRED
#endif // RUST_EDITOR_WORLD
