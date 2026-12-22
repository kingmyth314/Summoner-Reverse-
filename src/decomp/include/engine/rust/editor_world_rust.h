// engine/rust/editor_world_rust.h - the Rust port, round 13, module editor_world (the script editor, part 3: the frame, input, picking, drawing, placing and deleting, the ray, sphere and small widget helpers only the editor uses; src/rust/notes/round13-loose.md, 2026-12-21).
// Not original source. Used only with RUST_EDITOR_WORLD (tools/link-build.mjs --rust / --rust-check, clang x64).
// The C++ reference bodies: each unit renames only the signature line of a ported function (cpp_<name>; a member moves to the
// class <class>_eo_cpp, derived from the public one with no data of its own; a constructor or destructor body is cpp_ctor /
// cpp_dtor). modern/rust_editor_world.cpp defines the public names again.
// Include it FIRST: ui_button and ui_window are MODERN_FINAL, and the two headers below empty that before the classes are read.
#ifndef ENGINE_RUST_EDITOR_WORLD_RUST_H
#define ENGINE_RUST_EDITOR_WORLD_RUST_H

// 2026-12-21: MODERN_FINAL emptied here too under RUST_EDITOR_WORLD, so the reference classes below compile without
// RUST_UI_GADGET / RUST_UI_WINDOW (tools/rust-editor_world-difftest.mjs); the --rust builds define those anyway.
#ifdef RUST_EDITOR_WORLD
#include "vsdk/vsdk.h"
#undef MODERN_FINAL
#define MODERN_FINAL
#endif
#include "engine/rust/ui_gadget_rust.h"
#include "engine/rust/ui_window_rust.h"
#include "vsdk/ui/ui.h"
#include "vsdk/ui/ui_gadgets.h"
#include "vsdk/ui/window.h"
#include "vsdk/math/ix.h"
#include "vsdk/gr/gr.h"
#include "vsdk/snd/snd.h"

#ifdef RUST_EDITOR_WORLD

struct ui_button_eo_cpp : ui_button {
    void cpp_set_latched(bool latched);
    void cpp_toggle_latched();
    bool cpp_is_latched();
};

struct ui_window_eo_cpp : ui_window {
    ui_gadget *cpp_find_gadget_by_id(int id);
    bool cpp_is_shown();
};

class Character; struct navpoint; struct lobj;
void cpp_cutscene_script_rewind_actors();
bool cpp_script_editor_no_window_open();
void cpp_script_editor_frame();
void cpp_script_editor_pick_hover();
void cpp_script_editor_update_buttons();
void cpp_script_editor_handle_input();
void cpp_script_editor_draw_navpoints();
bool cpp_script_editor_on_pos_ori(int event, int value);
bool cpp_script_editor_on_new(int event, int value);
bool cpp_script_editor_on_delete(int event, int value);
bool cpp_script_editor_on_pause(int event, int value);
bool cpp_script_editor_on_time_back(int event, int value);
bool cpp_script_editor_name_inputbox_cb(int event, int value);
bool cpp_script_editor_on_prev_next(int event, int value);
void cpp_script_editor_clear_selection();
void cpp_navpoint_set_name();
void cpp_script_editor_set_status(const char *text);
bool cpp_script_editor_ray_hit_object(vector3 *pos, matrix *orient, vector3 *size, float radius);
void cpp_script_editor_draw_marker(vector3 *pos, float height, matrix *orient, float size, gr::Mode mode);
void cpp_script_editor_place_creature();
void cpp_script_editor_add_navpoint(int type);
void cpp_script_editor_show_selection_panel();
void cpp_script_editor_add_camera_navpoint();
bool cpp_script_editor_navpoint_in_use();
void cpp_script_replace_navpoint_references(navpoint *from, navpoint *to);
void cpp_script_editor_select_prev();
void cpp_script_editor_select_next();
void cpp_script_editor_select_first();
void cpp_script_editor_focus_selection();
void cpp_cmd_render_s3d_navpoints();
bool cpp_gr_draw_sphere(const vector3 *pos, float radius, gr::Mode mode);
bool cpp_gr_draw_arrow_3d(const vector3 *pos, const matrix *orient, const vector3 *size, gr::Mode mode);
bool cpp_ix_ray_box_oriented(ix_ray *ray, const vector3 *centre, const matrix *orient, const vector3 *size, vector3 *hit);
bool cpp_ix_ray_boundingbox(const vector3 *min, const vector3 *max, const vector3 *origin, const vector3 *dir, vector3 *hit);
bool cpp_ix_ray_sphere(vector3 *hit, float *t, ix_ray *ray, float length, const vector3 *centre, float radius);
int cpp_sound_emitter_get_sound(int emitter);
int cpp_sound_emitter_get_repeat_delay(int emitter);
ui_window *cpp_ui_get_top_modal_window();

// The Rust exports (src/rust/pathfinding/src/editor_world.rs, 2026-12-21). Game objects are passed as they are.
extern "C" {
extern unsigned long long rs_editor_world_counters[43];
extern int rs_editor_world_fault;
void rs_editor_world_cutscene_script_rewind_actors();
bool rs_editor_world_no_window_open();
void rs_editor_world_frame();
void rs_editor_world_pick_hover();
void rs_editor_world_update_buttons();
void rs_editor_world_handle_input();
void rs_editor_world_draw_navpoints();
bool rs_editor_world_on_pos_ori(int event, int value);
bool rs_editor_world_on_new(int event, int value);
bool rs_editor_world_on_delete(int event, int value);
bool rs_editor_world_on_pause(int event, int value);
bool rs_editor_world_on_time_back(int event, int value);
bool rs_editor_world_name_inputbox_cb(int event, int value);
bool rs_editor_world_on_prev_next(int event, int value);
void rs_editor_world_clear_selection();
void rs_editor_world_navpoint_set_name();
void rs_editor_world_set_status(const char *text);
bool rs_editor_world_ray_hit_object(vector3 *pos, matrix *orient, vector3 *size, float radius);
void rs_editor_world_draw_marker(vector3 *pos, float height, matrix *orient, float size, gr::Mode mode);
void rs_editor_world_place_creature();
void rs_editor_world_add_navpoint(int type);
void rs_editor_world_show_selection_panel();
void rs_editor_world_add_camera_navpoint();
bool rs_editor_world_navpoint_in_use();
void rs_editor_world_replace_navpoint_references(navpoint *from, navpoint *to);
void rs_editor_world_select_prev();
void rs_editor_world_select_next();
void rs_editor_world_select_first();
void rs_editor_world_focus_selection();
void rs_editor_world_cmd_render_s3d_navpoints();
bool rs_editor_world_gr_draw_sphere(const vector3 *pos, float radius, gr::Mode mode);
bool rs_editor_world_gr_draw_arrow_3d(const vector3 *pos, const matrix *orient, const vector3 *size, gr::Mode mode);
bool rs_editor_world_ix_ray_box_oriented(ix_ray *ray, const vector3 *centre, const matrix *orient, const vector3 *size, vector3 *hit);
bool rs_editor_world_ix_ray_boundingbox(const vector3 *min, const vector3 *max, const vector3 *origin, const vector3 *dir, vector3 *hit);
bool rs_editor_world_ix_ray_sphere(vector3 *hit, float *t, ix_ray *ray, float length, const vector3 *centre, float radius);
int rs_editor_world_sound_emitter_get_sound(int emitter);
int rs_editor_world_sound_emitter_get_repeat_delay(int emitter);
void rs_editor_world_set_latched(ui_button *b, bool latched);
void rs_editor_world_toggle_latched(ui_button *b);
bool rs_editor_world_is_latched(ui_button *b);
ui_window *rs_editor_world_ui_get_top_modal_window();
bool rs_editor_world_is_shown(ui_window *w);
ui_gadget *rs_editor_world_find_gadget_by_id(ui_window *w, int id);
}
// The counters' function slots (editor_world.rs's EW_* order).
enum {
    EW_CUTSCENE_SCRIPT_REWIND_ACTORS, EW_HANDLE_INPUT, EW_DRAW_NAVPOINTS, EW_ON_DELETE, EW_FRAME, EW_ADD_NAVPOINT,
    EW_PICK_HOVER, EW_DRAW_MARKER, EW_UPDATE_BUTTONS, EW_PLACE_CREATURE, EW_NAVPOINT_IN_USE,
    EW_REPLACE_NAVPOINT_REFERENCES, EW_SELECT_PREV, EW_RAY_HIT_OBJECT, EW_ON_NEW, EW_SHOW_SELECTION_PANEL,
    EW_SELECT_NEXT, EW_FOCUS_SELECTION, EW_NAVPOINT_SET_NAME, EW_CMD_RENDER_S3D_NAVPOINTS, EW_SELECT_FIRST,
    EW_ADD_CAMERA_NAVPOINT, EW_ON_POS_ORI, EW_CLEAR_SELECTION, EW_ON_PREV_NEXT, EW_NO_WINDOW_OPEN, EW_ON_TIME_BACK,
    EW_NAME_INPUTBOX_CB, EW_ON_PAUSE, EW_SET_STATUS, EW_GR_DRAW_SPHERE, EW_GR_DRAW_ARROW_3D, EW_IX_RAY_BOUNDINGBOX,
    EW_IX_RAY_SPHERE, EW_IX_RAY_BOX_ORIENTED, EW_SOUND_EMITTER_GET_SOUND, EW_SOUND_EMITTER_GET_REPEAT_DELAY,
    EW_SET_LATCHED, EW_IS_LATCHED, EW_TOGGLE_LATCHED, EW_GET_TOP_MODAL_WINDOW, EW_IS_SHOWN, EW_FIND_GADGET_BY_ID,
    EW_COUNT
};

#endif // RUST_EDITOR_WORLD
#endif // ENGINE_RUST_EDITOR_WORLD_RUST_H
