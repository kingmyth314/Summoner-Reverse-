// engine/rust/editor_world_rust.h - the Rust port, round 13, module editor_world (the script editor, part 3: the frame, input, picking, drawing, placing and deleting, the ray, sphere and small widget helpers only the editor uses; src/rust/notes/round13-loose.md, 2026-12-21).
// Not original source. Used only with RUST_EDITOR_WORLD (tools/link-build.mjs --rust / --rust-check, clang x64).
// The C++ reference bodies: each unit renames only the signature line of a ported function (cpp_<name>; a member moves to the
// class <class>_eo_cpp, derived from the public one with no data of its own; a constructor or destructor body is cpp_ctor /
// cpp_dtor). modern/rust_editor_world.cpp defines the public names again.
// Include it FIRST: ui_button and ui_window are MODERN_FINAL, and the two headers below empty that before the classes are read.
#ifndef ENGINE_RUST_EDITOR_WORLD_RUST_H
#define ENGINE_RUST_EDITOR_WORLD_RUST_H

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

#endif // RUST_EDITOR_WORLD
#endif // ENGINE_RUST_EDITOR_WORLD_RUST_H
