// The Rust port, round 13 (docs/future/rust-port.md, 2026-12-21): the glue of the module editor_world (the script editor, part 3: the frame, input, picking, drawing, placing and deleting, the ray, sphere and small widget helpers only the editor uses)
// for tools/link-build.mjs --rust / --rust-check. Empty without RUST_EDITOR_WORLD. Not original code.
// Slot: every public name below still forwards to its C++ reference (cpp_<name>), so --rust plays as before. The module's agent
// changes each to the Rust export rs_editor_world_<name>, or in the check build to both sides (rust_glue.h, src/rust/notes/README.md).
#ifdef RUST_EDITOR_WORLD

#include "engine/rust/editor_world_rust.h"
#include "engine/objects/living_entity.h"
#include "engine/ai/pathfinding.h"
#include "levelscripts/level_scripts.h"
#include "summoner/unnamed_script_editor_0x4de0b0.h"
#include "summoner/summoner.h"
#include "experimental/experimental.h"

void cutscene_script_rewind_actors() { cpp_cutscene_script_rewind_actors(); }
bool script_editor_no_window_open() { return cpp_script_editor_no_window_open(); }
void script_editor_frame() { cpp_script_editor_frame(); }
void script_editor_pick_hover() { cpp_script_editor_pick_hover(); }
void script_editor_update_buttons() { cpp_script_editor_update_buttons(); }
void script_editor_handle_input() { cpp_script_editor_handle_input(); }
void script_editor_draw_navpoints() { cpp_script_editor_draw_navpoints(); }
bool script_editor_on_pos_ori(int event, int value) { return cpp_script_editor_on_pos_ori(event, value); }
bool script_editor_on_new(int event, int value) { return cpp_script_editor_on_new(event, value); }
bool script_editor_on_delete(int event, int value) { return cpp_script_editor_on_delete(event, value); }
bool script_editor_on_pause(int event, int value) { return cpp_script_editor_on_pause(event, value); }
bool script_editor_on_time_back(int event, int value) { return cpp_script_editor_on_time_back(event, value); }
bool script_editor_name_inputbox_cb(int event, int value) { return cpp_script_editor_name_inputbox_cb(event, value); }
bool script_editor_on_prev_next(int event, int value) { return cpp_script_editor_on_prev_next(event, value); }
void script_editor_clear_selection() { cpp_script_editor_clear_selection(); }
void navpoint_set_name() { cpp_navpoint_set_name(); }
void script_editor_set_status(const char *text) { cpp_script_editor_set_status(text); }
bool script_editor_ray_hit_object(vector3 *pos, matrix *orient, vector3 *size, float radius) { return cpp_script_editor_ray_hit_object(pos, orient, size, radius); }
void script_editor_draw_marker(vector3 *pos, float height, matrix *orient, float size, gr::Mode mode) { cpp_script_editor_draw_marker(pos, height, orient, size, mode); }
void script_editor_place_creature() { cpp_script_editor_place_creature(); }
void script_editor_add_navpoint(int type) { cpp_script_editor_add_navpoint(type); }
void script_editor_show_selection_panel() { cpp_script_editor_show_selection_panel(); }
void script_editor_add_camera_navpoint() { cpp_script_editor_add_camera_navpoint(); }
bool script_editor_navpoint_in_use() { return cpp_script_editor_navpoint_in_use(); }
void script_replace_navpoint_references(navpoint *from, navpoint *to) { cpp_script_replace_navpoint_references(from, to); }
void script_editor_select_prev() { cpp_script_editor_select_prev(); }
void script_editor_select_next() { cpp_script_editor_select_next(); }
void script_editor_select_first() { cpp_script_editor_select_first(); }
void script_editor_focus_selection() { cpp_script_editor_focus_selection(); }
void cmd_render_s3d_navpoints() { cpp_cmd_render_s3d_navpoints(); }
bool gr_draw_sphere(const vector3 *pos, float radius, gr::Mode mode) { return cpp_gr_draw_sphere(pos, radius, mode); }
bool gr_draw_arrow_3d(const vector3 *pos, const matrix *orient, const vector3 *size, gr::Mode mode) { return cpp_gr_draw_arrow_3d(pos, orient, size, mode); }
bool ix_ray_box_oriented(ix_ray *ray, const vector3 *centre, const matrix *orient, const vector3 *size, vector3 *hit) { return cpp_ix_ray_box_oriented(ray, centre, orient, size, hit); }
bool ix_ray_boundingbox(const vector3 *min, const vector3 *max, const vector3 *origin, const vector3 *dir, vector3 *hit) { return cpp_ix_ray_boundingbox(min, max, origin, dir, hit); }
bool ix_ray_sphere(vector3 *hit, float *t, ix_ray *ray, float length, const vector3 *centre, float radius) { return cpp_ix_ray_sphere(hit, t, ray, length, centre, radius); }
int sound_emitter_get_sound(int emitter) { return cpp_sound_emitter_get_sound(emitter); }
int sound_emitter_get_repeat_delay(int emitter) { return cpp_sound_emitter_get_repeat_delay(emitter); }
void ui_button::set_latched(bool latched) { static_cast<ui_button_eo_cpp *>(this)->cpp_set_latched(latched); }
void ui_button::toggle_latched() { static_cast<ui_button_eo_cpp *>(this)->cpp_toggle_latched(); }
bool ui_button::is_latched() { return static_cast<ui_button_eo_cpp *>(this)->cpp_is_latched(); }
ui_window *ui_get_top_modal_window() { return cpp_ui_get_top_modal_window(); }
ui_gadget *ui_window::find_gadget_by_id(int id) { return static_cast<ui_window_eo_cpp *>(this)->cpp_find_gadget_by_id(id); }
bool ui_window::is_shown() { return static_cast<ui_window_eo_cpp *>(this)->cpp_is_shown(); }

void rust_editor_world_frame() {}
void rust_editor_world_level_loaded() {}

#endif // RUST_EDITOR_WORLD
