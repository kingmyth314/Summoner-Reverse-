// The differential test of the Rust port's editor_world module (2026-12-21, round 13; src/rust/notes/editor_world.md):
// each of the lane's 43 functions on random states, the C++ reference body (cpp_<name>, the units compiled with
// RUST_EDITOR_WORLD) against the Rust export (rs_editor_world_<name>), with stand-ins for every function they call,
// the lane's own public names included (each function is tested alone). Each stand-in logs its call (an id and its
// arguments: vectors, matrices and vertices by content, strings by hash, world objects by address; never the address of
// a local) and answers from a hash of the case seed and the call's position in the log, so two sides that make the same
// calls in the same order get the same answers; out parameters are written whole. After each side the log, the result
// and the world (the editor's globals and gadgets, the characters, the navpoint tables, script objects, triggers,
// level ambients, the cutscene tables, string_buffer, the argument buffers) are kept; the world is written back before
// the other side runs. Built and run by tools/rust-editor_world-difftest.mjs. Not original code; no game files.
//
//   editor_world-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
// Include the rename classes first (ui_button and ui_window are MODERN_FINAL otherwise).
#include "engine/rust/editor_world_rust.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/ix.h"
#include "vsdk/gr/gr.h"
#include "vsdk/snd/snd.h"
#include "vsdk/ui/ui.h"
#include "vsdk/ui/ui_gadgets.h"
#include "vsdk/ui/ui_container.h"
#include "vsdk/ui/window.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/camera/camera.h"
#include "engine/ai/ai.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/ai/pathfinding.h"
#include "summoner/summoner.h"
#include "summoner/level_info.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "summoner/unnamed_script_editor_0x4de0b0.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/script_internal.h"
#include "experimental/experimental.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "summoner/player/player.h"
// The cast to a reference class of the rename windows (rust_glue.h's RG_CPP_REF, from an untyped pointer).
#define RG_CPP_REF_EW(Ref, p) static_cast<Ref *>(p)

// ---- Data the tool would stub too small, defined here -----------------------------------------------------------------
script_object script_objects[MAX_SCRIPT_OBJECTS];
char_info char_infos[256];
// experimental/widescreen.cpp's cursor (the tool would take the exp_ names for functions).
int exp_mouse_raw_x, exp_mouse_raw_y;

// ---- A crash in one side is a result, not the end of the test: the access violation jumps back to the case loop ----------
#include <windows.h>
static void *crash_buf[5];
static volatile int in_side;
static LONG WINAPI crash_handler(EXCEPTION_POINTERS *e)
{
    if (in_side && e->ExceptionRecord->ExceptionCode == EXCEPTION_ACCESS_VIOLATION) {
        in_side = 0;
        __builtin_longjmp(crash_buf, 1);
    }
    return EXCEPTION_CONTINUE_SEARCH;
}
// Runs one side; true when it crashed.
static bool __attribute__((noinline)) run_side(void (*fn)())
{
    if (__builtin_setjmp(crash_buf))
        return true;
    in_side = 1;
    fn();
    in_side = 0;
    return false;
}

// ---- The call log and the answers -------------------------------------------------------------------------------------
static uint64_t case_seed;
static int call_no;
static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
static uint64_t ans(int id) { return mix(case_seed * 0x9e3779b97f4a7c15ull + (uint64_t)call_no * 1000003u + (uint64_t)id); }
static int ans_int(int id, int n) { return (int)(ans(id) % (uint64_t)n); }
static bool ans_bool(int id, int num, int den) { return ans_int(id, den) < num; }
// Floats of a game's size: mostly -100..100 with three decimals, some 0, -0, small integers, tiny values.
static float float_of(uint64_t h)
{
    int k = (int)(h % 16);
    h >>= 4;
    if (k == 0) return 0.0f;
    if (k == 1) return -0.0f;
    if (k == 2) return (float)(int)(h % 9) - 4.0f;
    float v = (float)((int64_t)(h % 200001) - 100000) / 1000.0f;
    if (k == 3) return v * 1e-4f;
    if (k == 4) return v * 37.0f;
    return v;
}
static float ans_f(int id) { return float_of(ans(id)); }

#define LOG_MAX 8192
struct log_t {
    int n;
    uint64_t v[LOG_MAX];
};
static log_t *cur_log;
static void lg(uint64_t x)
{
    if (cur_log->n < LOG_MAX)
        cur_log->v[cur_log->n++] = x;
}
static uint64_t sh(const char *s)
{
    if (!s)
        return 0x5a5a;
    uint64_t h = 1469598103934665603ull;
    for (; *s; s++)
        h = (h ^ (unsigned char)*s) * 1099511628211ull;
    return h;
}
static uint64_t bh(const void *p, size_t n)
{
    uint64_t h = 1469598103934665603ull;
    for (size_t i = 0; i < n; i++)
        h = (h ^ ((const unsigned char *)p)[i]) * 1099511628211ull;
    return h;
}
static unsigned fb(float f) { unsigned u; memcpy(&u, &f, 4); return u; }
static void lf(float f) { lg(fb(f)); }
static void lv(const vector3 *v) { lg(v ? bh(v, 12) : 0x77); }
static void lm(const matrix *m) { lg(m ? bh(m, 36) : 0x77); }
static void lp(const void *p) { lg((uint64_t)(uintptr_t)p); }
static void call(int id) { lg(0x1000 + id); call_no++; }
static void fill_vec(vector3 *v, int id) { v->x = ans_f(id); v->y = ans_f(id + 1); v->z = ans_f(id + 2); }
static void fill_bytes(void *p, size_t n, int id)
{
    for (size_t i = 0; i < n; i++)
        ((unsigned char *)p)[i] = (unsigned char)(ans(id + (int)i) >> 13);
}

// ---- The world's own objects --------------------------------------------------------------------------------------------
#define NCH 10
#define NLO 4
alignas(16) static unsigned char charmem[NCH][sizeof(Character)];
alignas(16) static unsigned char lobjmem[NLO][sizeof(lobj)];
alignas(16) static unsigned char meshmem[NLO][sizeof(s3d_geometry)];
alignas(16) static unsigned char entrymem[4][0x100];
alignas(16) static unsigned char gadmem[6][sizeof(ui_gadget)];
alignas(16) static unsigned char itemmem[4][0x40];
alignas(16) static unsigned char s3dnav[4][sizeof(s3d_navpoint)];
alignas(16) static float argbuf[96];
static char names[8][40];
static const char *const name_pool[8] = { "$npc001", "$cut001", "guard", "  spaced  ", "$ambient002", "$camera001",
                                          "a_rather_long_character_name_x", "" };
#define CH(i) ((Character *)charmem[i])
#define LO(i) ((lobj *)lobjmem[i])

// The virtual tables the C++ and the Rust call through (ui_listbox_entry slot 0, ui_window slot 4).
static void entry_set_text(void *self, const char *s) { call(900); lp(self); lg(sh(s)); }
static bool win_is_disabled_v(void *self) { call(901); lp(self); return ans_bool(1, 1, 2); }
static void *entry_vt[1] = { (void *)entry_set_text };
static void *win_vt[8] = { 0, 0, 0, 0, (void *)win_is_disabled_v, 0, 0, 0 };

// The editor's windows (a modal / disabled list for is_shown and ui_get_top_modal_window).
static ui_window *const windows[] = {
    &script_editor_window, &script_editor_action_window, &script_editor_save_window, &script_editor_load_window,
    &script_editor_ambient_window, &script_editor_params_window, &script_editor_new_window, &script_editor_choice_window,
    &script_editor_door_window, &script_editor_creature_window, &script_editor_level_item_window,
    &script_editor_door_lock_window,
};
#define NWIN (int)(sizeof windows / sizeof windows[0])
static ui_button *const buttons[] = {
    &script_editor_mode_button, &script_editor_pos_button, &script_editor_ori_button, &script_editor_y_button,
    &script_editor_new_button, &script_editor_delete_button, &script_editor_save_button, &script_editor_load_button,
    &script_editor_pause_button, &script_editor_time_back_button, &script_editor_prev_button, &script_editor_next_button,
    &script_editor_cutscene_button, &script_editor_append_action_button, &script_editor_insert_action_button,
    &script_editor_delete_action_button, &script_editor_action_up_button, &script_editor_action_down_button,
    &script_editor_change_button, &script_editor_edit_button, &script_editor_new_ok_button,
    &script_editor_action_ok_button,
};
#define NBUT (int)(sizeof buttons / sizeof buttons[0])

static navpoint *any_navpoint(int k)
{
    switch (k % 4) {
    case 0: return &navpoints[k % 6];
    case 1: return &cutscene_navpoints[k % 4];
    case 2: return navpoint_count ? &navpoints[navpoint_count - 1] : &navpoints[0];
    default: return NULL;
    }
}

// ---- The stand-ins: the lane's own public names ----------------------------------------------------------------------------
void cutscene_script_rewind_actors() { call(1); }
bool script_editor_no_window_open() { call(2); return ans_bool(1, 1, 2); }
void script_editor_frame() { call(3); }
void script_editor_pick_hover() { call(4); }
void script_editor_update_buttons() { call(5); }
void script_editor_handle_input() { call(6); }
void script_editor_draw_navpoints() { call(7); }
bool script_editor_on_pos_ori(int e, int v) { call(8); lg(e); lg(v); return ans_bool(1, 1, 2); }
bool script_editor_on_new(int e, int v) { call(9); lg(e); lg(v); return ans_bool(1, 1, 2); }
bool script_editor_on_delete(int e, int v) { call(10); lg(e); lg(v); return ans_bool(1, 1, 2); }
bool script_editor_on_pause(int e, int v) { call(11); lg(e); lg(v); return ans_bool(1, 1, 2); }
bool script_editor_on_time_back(int e, int v) { call(12); lg(e); lg(v); return ans_bool(1, 1, 2); }
bool script_editor_name_inputbox_cb(int e, int v) { call(13); lg(e); lg(v); return ans_bool(1, 1, 2); }
bool script_editor_on_prev_next(int e, int v) { call(14); lg(e); lg(v); return ans_bool(1, 1, 2); }
void script_editor_clear_selection() { call(15); }
void navpoint_set_name() { call(16); }
void script_editor_set_status(const char *text) { call(17); lg(sh(text)); }
bool script_editor_ray_hit_object(vector3 *pos, matrix *orient, vector3 *size, float radius)
{
    call(18); lv(pos); lm(orient); lv(size); lf(radius);
    return ans_bool(1, 1, 3);
}
void script_editor_draw_marker(vector3 *pos, float height, matrix *orient, float size, gr::Mode mode)
{
    call(19); lv(pos); lf(height); lm(orient); lf(size); lg(*(unsigned *)&mode);
}
void script_editor_place_creature() { call(20); }
void script_editor_add_navpoint(int type) { call(21); lg(type); }
void script_editor_show_selection_panel() { call(22); }
void script_editor_add_camera_navpoint() { call(23); }
bool script_editor_navpoint_in_use() { call(24); return ans_bool(1, 1, 2); }
void script_replace_navpoint_references(navpoint *from, navpoint *to) { call(25); lp(from); lp(to); }
void script_editor_select_prev() { call(26); }
void script_editor_select_next() { call(27); }
void script_editor_select_first() { call(28); }
void script_editor_focus_selection() { call(29); }
void cmd_render_s3d_navpoints() { call(30); }
bool gr_draw_sphere(const vector3 *pos, float radius, gr::Mode mode) { call(31); lv(pos); lf(radius); lg(*(unsigned *)&mode); return true; }
bool gr_draw_arrow_3d(const vector3 *pos, const matrix *orient, const vector3 *size, gr::Mode mode)
{
    call(32); lv(pos); lm(orient); lv(size); lg(*(unsigned *)&mode);
    return true;
}
bool ix_ray_box_oriented(ix_ray *ray, const vector3 *centre, const matrix *orient, const vector3 *size, vector3 *hit)
{
    call(33); lg(bh(ray, sizeof *ray)); lv(centre); lm(orient); lv(size);
    fill_vec(hit, 1);
    return ans_bool(5, 2, 3);
}
bool ix_ray_boundingbox(const vector3 *min, const vector3 *max, const vector3 *origin, const vector3 *dir, vector3 *hit)
{
    call(34); lv(min); lv(max); lv(origin); lv(dir);
    fill_vec(hit, 1);
    return ans_bool(5, 2, 3);
}
bool ix_ray_sphere(vector3 *hit, float *t, ix_ray *ray, float length, const vector3 *centre, float radius)
{
    call(35); lg(bh(ray, sizeof *ray)); lf(length); lv(centre); lf(radius);
    fill_vec(hit, 1);
    *t = ans_f(4);
    return ans_bool(5, 2, 3);
}
int sound_emitter_get_sound(int emitter) { call(36); lg(emitter); return ans_int(1, 9) - 1; }
int sound_emitter_get_repeat_delay(int emitter) { call(37); lg(emitter); return ans_int(1, 5000); }
void ui_button::set_latched(bool latched) { call(38); lp(this); lg(latched); }
void ui_button::toggle_latched() { call(39); lp(this); }
bool ui_button::is_latched() { call(40); lp(this); return ans_bool(1, 1, 2); }
ui_window *ui_get_top_modal_window() { call(41); return ans_bool(1, 1, 4) ? windows[ans_int(2, NWIN)] : NULL; }
ui_gadget *ui_window::find_gadget_by_id(int id)
{
    call(42); lp(this); lg(id);
    int k = ans_int(1, 6);
    return k < 4 ? (ui_gadget *)buttons[1 + k] : NULL;   // pos, ori, y, new or NULL
}
bool ui_window::is_shown() { call(43); lp(this); return ans_bool(1, 1, 2); }

// ---- The stand-ins: the other lanes ------------------------------------------------------------------------------------------
void script_editor_close() { call(50); }
void script_editor_create_ui() { call(51); }
void script_editor_store_string(script_action *a, const char *s) { call(52); lp(a); lg(sh(s)); }
void script_action_format(char *name, char *args, script_action *a, Character *c)
{
    call(53); lp(a); lp(c);
    sprintf(name, "act%d", ans_int(1, 100));
    sprintf(args, "arg%d", ans_int(2, 100));
}
void script_editor_fill_action_list() { call(54); }
void script_editor_fill_action_lists() { call(55); }
void script_editor_show_creature_info(Character *c) { call(56); lp(c); }
void script_editor_show_level_item(navpoint *np) { call(57); lp(np); }
void script_editor_list_ambient_sounds(navpoint *np) { call(58); lp(np); }
void script_editor_list_door_sounds(lobj *l) { call(59); lp(l); }
void script_editor_show_door_lock(lobj *l) { call(60); lp(l); }
void ui_listbox::clear() { call(61); lp(this); }
ui_listbox_entry *ui_listbox::get_selected() { call(62); lp(this); int k = ans_int(1, 5); return k < 3 ? (ui_listbox_entry *)entrymem[k] : NULL; }
bool ui_listbox::select_by_data(int data, bool scroll) { call(63); lp(this); lg(data); lg(scroll); return true; }

// ---- The stand-ins: the game and the engine ----------------------------------------------------------------------------------
bool ui_window::is_disabled() { call(100); lp(this); return ans_bool(1, 1, 2); }
int ui_window::get_flags() { call(101); lp(this); return ans_int(1, 0x80); }
bool ui_element::is_shown() { call(102); lp(this); return ans_bool(1, 1, 2); }
void ui_element::set_hidden(bool hide) { call(103); lp(this); lg(hide); }
void ui_element::set_visible(bool show) { call(104); lp(this); lg(show); }
void ui_element::set_enabled(bool enabled) { call(105); lp(this); lg(enabled); }
bool ui_gadget::is_disabled() { call(106); lp(this); return ans_bool(1, 1, 2); }
void ui_gadget::set_focus() { call(107); lp(this); }
void ui_gadget::clear_focus() { call(108); lp(this); }
int ui_inputbox::set_text(const char *text) { call(109); lp(this); lg(sh(text)); return 1; }
char *ui_inputbox::get_text() { call(110); lp(this); return names[ans_int(1, 8)]; }
void RealtimeTimer::SetTimeout(int ms) { call(111); lp(this); lg(ms); }
bool RealtimeTimer::elapsed() { call(112); lp(this); return ans_bool(1, 1, 2); }
void ui_draw(void (*cb)()) { call(113); lp((void *)cb); }
void gr_screen_to_world_ray(ix_ray *out, float sx, float sy)
{
    call(114); lf(sx); lf(sy);
    fill_vec(&out->origin, 1);
    fill_vec(&out->dir, 4);
}
void gr_set_color(int r, int g, int b, int a) { call(115); lg(r); lg(g); lg(b); lg(a); }
void gr_string(int x, int y, const char *s, int font, gr::Mode mode) { call(116); lg(x); lg(y); lg(sh(s)); lg(font); lg(*(unsigned *)&mode); }
void gr_rect(int x, int y, int w, int h, gr::Mode mode, float z) { call(117); lg(x); lg(y); lg(w); lg(h); lg(*(unsigned *)&mode); lf(z); }
void gr_get_string_size(int *w, int *h, const char *s, int len, int font)
{
    call(118); lg(sh(s)); lg(len); lg(font);
    *w = ans_int(1, 200);
    *h = ans_int(2, 20);
}
ubyte gr_rotate_vertex(gr_vertex *out, const vector3 *p)
{
    call(119); lv(p);
    fill_bytes(out, sizeof *out, 1);
    out->sx = ans_f(60);
    out->sy = ans_f(61);
    return out->flags;
}
ubyte gr_project_vertex(gr_vertex *v)
{
    call(120); lg(bh(v, sizeof *v));
    v->sx = ans_f(1) * 5.0f;
    v->sy = ans_f(2) * 5.0f;
    v->flags = (ubyte)ans_int(3, 8);
    return v->flags;
}
bool gr_line_3d(gr_vertex *a, gr_vertex *b, gr::Mode mode) { call(121); lg(bh(a, sizeof *a)); lg(bh(b, sizeof *b)); lg(*(unsigned *)&mode); return true; }
void gr_line_3d_world(const vector3 *a, const vector3 *b, gr::Mode mode) { call(122); lv(a); lv(b); lg(*(unsigned *)&mode); }
float gr_project_size(const gr_vertex *v, const float *size) { call(123); lg(bh(v, sizeof *v)); lf(*size); return ans_f(1) * 0.5f; }
void clamp_int(int *v, int lo, int hi)
{
    call(124); lg(*v); lg(lo); lg(hi);
    if (*v < lo) *v = lo;
    if (*v > hi) *v = hi;
}
void matrix::set_from_unit_forward(const vector3 &fwd)
{
    call(125); lv(&fwd);
    fill_vec(&rvec, 1); fill_vec(&uvec, 4); fill_vec(&fvec, 7);
}
void matrix::set_from_angles(float p, float b, float h)
{
    call(126); lf(p); lf(b); lf(h);
    fill_vec(&rvec, 1); fill_vec(&uvec, 4); fill_vec(&fvec, 7);
}
matrix matrix::operator*(const matrix &m) const
{
    call(127); lm(this); lm(&m);
    matrix r;
    fill_vec(&r.rvec, 1); fill_vec(&r.uvec, 4); fill_vec(&r.fvec, 7);
    return r;
}
vector3 vector3::rotated(const matrix &m) const { call(128); lv(this); lm(&m); vector3 r; fill_vec(&r, 1); return r; }
void vector3::rotate(const matrix &m) { call(129); lv(this); lm(&m); fill_vec(this, 1); }
void vector3::unrotate(const matrix &m) { call(130); lv(this); lm(&m); fill_vec(this, 1); }
int vector3::is_zero() const { call(131); lv(this); return ans_int(1, 4) == 0 ? (int)ans(2) | 1 : 0; }
float distance(const vector3 *a, const vector3 *b) { call(132); lv(a); lv(b); return ans_f(1); }
bool ix_ray_plane(ix_ray *ray, plane *pl, vector3 *out) { call(133); lg(bh(ray, sizeof *ray)); lg(bh(pl, sizeof *pl)); fill_vec(out, 1); return ans_bool(4, 1, 2); }
void camera::set_target(Character *c) { call(134); lp(this); lp(c); }
void camera::pop_state() { call(135); lp(this); }
void camera::push_state() { call(136); lp(this); }
void camera::set_follow_flags(bool a, bool b) { call(137); lp(this); lg(a); lg(b); }
bool mouse_is_down(int b) { call(138); lg(b); return ans_bool(1, 1, 3); }
bool mouse_was_pressed(int b) { call(139); lg(b); return ans_bool(1, 1, 2); }
void mouse_get_delta(int *dx, int *dy, int *dz)
{
    call(140);
    int k = ans_int(4, 8);
    *dx = k == 0 ? (int)ans(1) : ans_int(1, 401) - 200;
    *dy = k == 1 ? (int)ans(2) : ans_int(2, 401) - 200;
    *dz = ans_int(3, 5) - 2;
}
bool key_is_down(int k) { call(141); lg(k); return ans_bool(1, 1, 3); }
void game_pause(int a, int b) { call(142); lg(a); lg(b); }
void game_unpause() { call(143); }
bool game_is_paused() { call(144); return ans_bool(1, 1, 2); }
bool character_is_serpent_part(Character *c) { call(145); lp(c); return ans_bool(1, 1, 3); }
float Character::size_radius() { call(146); lp(this); return ans_f(1); }
float Character::size_height() { call(147); lp(this); return ans_f(1); }
char *Character::get_name() { call(148); lp(this); return names[ans_int(1, 8)]; }
void Character::set_name(const char *name) { call(149); lp(this); lg(sh(name)); }
void Character::set_team(int t) { call(150); lp(this); lg(t); }
void Character::deinit() { call(151); lp(this); }
void Character::resurrect() { call(152); lp(this); }
bool obj::is_living() { call(153); lp(this); return ans_bool(1, 3, 4); }
void ai_state::reset() { call(154); lp(this); }
int world_pick_lobj(vector3 *origin, vector3 *dir, vector3 *hit, int *face)
{
    call(155); lv(origin); lv(dir);
    fill_vec(hit, 1);
    *face = ans_int(4, 8);
    return ans_int(5, 6) - 2;
}
lobj *lobj_from_index(int index) { call(156); lg(index); return LO(index & 3); }
void lobj_raycast_all(lobj_ray *ray, lobj_hit *hit)
{
    call(157); lg(bh(ray, 0x28));
    fill_bytes(hit, sizeof *hit, 1);
    hit->num_hits = ans_int(50, 3);
    hit->t = ans_f(51);
    hit->face = ans_int(52, 6);
}
int lobj::get_layer_n(int n) { call(158); lp(this); lg(n); return ans_int(1, 25) - 2; }
int lobj::pick_layer(const vector3 *pos, int r) { call(159); lp(this); lv(pos); lg(r); return ans_int(1, 25) - 2; }
void trim_whitespace(char *dest, const char *src, int max_length)
{
    call(160); lg(sh(src)); lg(max_length);
    while (*src == ' ')
        src++;
    size_t n = strlen(src);
    while (n && src[n - 1] == ' ')
        n--;
    if (n > 255)
        n = 255;
    memcpy(dest, src, n);
    dest[n] = 0;
}
navpoint *navpoint_find(const char *name) { call(161); lg(sh(name)); return ans_bool(1, 1, 3) ? any_navpoint(ans_int(2, 3)) : NULL; }
int level_ambient_find_at(const vector3 *pos) { call(162); lv(pos); return ans_int(1, 5) - 1; }
void level_ambient_remove(int index) { call(163); lg(index); }
void sound_emitter_update_position(int e, const vector3 *pos, const vector3 *vel, float f) { call(164); lg(e); lv(pos); lv(vel); lf(f); }
bool lc_entry_exists(lobj *l) { call(165); lp(l); return ans_bool(1, 1, 2); }
void lc_entry_add(lobj *l) { call(166); lp(l); }
bool species_is_boss(int s) { call(167); lg(s); return ans_bool(1, 1, 4); }
Character *living_entity_create(int type, int ci, const vector3 *pos, const matrix *orient, bool a, int layer, int level, int unused, bool placed)
{
    call(168); lg(type); lg(ci); lv(pos); lm(orient); lg(a); lg(layer); lg(level); lg(unused); lg(placed);
    return CH(NCH - 1);
}
bool pf_point_is_navigable(const vector3 *pos, int size, int layer) { call(169); lv(pos); lg(size); lg(layer); return ans_bool(1, 2, 3); }
int script_object_find(const char *name) { call(170); lg(sh(name)); return ans_int(1, 5) - 1; }
Character *living_from_handle(int h) { call(171); lg(h); return ans_bool(1, 1, 3) ? NULL : CH(ans_int(2, NCH - 1)); }
void level_script_restart() { call(172); }
void character_equip_item(item_info **o1, item_info **o2, Character *c, int slot, item_info *item)
{
    call(173); lp(c); lg(slot); lp(item);
    *o1 = ans_bool(1, 1, 2) ? (item_info *)itemmem[ans_int(2, 4)] : NULL;
    *o2 = ans_bool(3, 1, 2) ? (item_info *)itemmem[ans_int(4, 4)] : NULL;
}
item_info *character_unequip_slot(Character *c, int slot, bool upd) { call(174); lp(c); lg(slot); lg(upd); return ans_bool(1, 1, 2) ? (item_info *)itemmem[ans_int(2, 4)] : NULL; }
void item_free(item_info *i) { call(175); lp(i); }
void process_command(int t) { call(176); lg(t); arg_type = (unsigned)ans(1) & 0xc1; }
void print_to_console(const char *text, int flags) { call(177); lg(sh(text)); lg(flags); }

// ---- The world ----------------------------------------------------------------------------------------------------------
struct range {
    void *p;
    size_t n;
};
static range world[256];
static int n_world;
static size_t world_bytes;
static void add(void *p, size_t n)
{
    world[n_world].p = p;
    world[n_world].n = n;
    n_world++;
    world_bytes += n;
}
#define ADDV(v) add((void *)&(v), sizeof(v))
static void world_init()
{
    ADDV(script_editor_hover); ADDV(script_editor_sel); ADDV(script_editor_mouse_ray); ADDV(script_editor_saved_pos);
    ADDV(script_editor_saved_orient); ADDV(script_editor_camera_held); ADDV(script_editor_pick_distance);
    ADDV(script_editor_pick_filter); ADDV(script_editor_mode); ADDV(script_editor_char_sizes);
    ADDV(script_editor_char_size_radii); ADDV(script_editor_ui_created); ADDV(script_editor_cur_script);
    ADDV(script_editor_cur_action); ADDV(script_editor_lists_dirty); ADDV(script_editor_new_selection);
    ADDV(script_editor_status_text); ADDV(Render_s3d_navpoints);
    for (int i = 0; i < NBUT; i++)
        add(buttons[i], sizeof(ui_button));
    for (int i = 0; i < NWIN; i++)
        add(windows[i], sizeof(ui_window));
    add(&script_editor_name_inputbox, sizeof script_editor_name_inputbox);
    add(&script_editor_selection_panel, sizeof script_editor_selection_panel);
    add(&script_editor_action_listbox, sizeof script_editor_action_listbox);
    add(&script_editor_new_listbox, sizeof script_editor_new_listbox);
    add(&script_editor_action_type_listbox, sizeof script_editor_action_type_listbox);
    add(&ui_window_sentinel, sizeof ui_window_sentinel);
    ADDV(charmem); ADDV(lobjmem); ADDV(meshmem); ADDV(entrymem); ADDV(gadmem); ADDV(itemmem); ADDV(s3dnav); ADDV(argbuf);
    ADDV(names);
    add(&living_list, sizeof(Character)); add(&living_list_inactive, sizeof(Character));
    add(navpoints, sizeof(navpoint) * 752); ADDV(navpoint_count);
    add(cutscene_navpoints, sizeof(navpoint) * MAX_CUTSCENE_NAVPOINTS); ADDV(cutscene_navpoint_count);
    add(script_objects, sizeof(script_object) * 8); ADDV(script_object_count);
    add(level_triggers, sizeof(level_trigger) * 8); ADDV(level_trigger_count);
    add(level_ambients, sizeof(level_ambient) * 8);
    add(lc_entries, sizeof(lc_entry) * 6); ADDV(lc_entry_count);
    add(cutscene_saved_equipment, sizeof(cutscene_saved_item) * MAX_CUTSCENE_SAVED_ITEMS); ADDV(cutscene_saved_equipment_count);
    add(cutscene_script_objects, sizeof(script_object) * 6); ADDV(cutscene_time);
    add(char_infos, sizeof(char_info) * 8);
    add(sound_emitters, sizeof(sound_emitter) * SOUND_MAX_EMITTERS);
    add(sounds, sizeof(snd_sound) * 10);
    add(&game_camera, sizeof game_camera); add(&level_info, sizeof level_info); add(&level_s3d, sizeof level_s3d);
    ADDV(cur_character); add(string_buffer, 0x200);
    ADDV(game_flags); ADDV(exp_mouse_raw_x); ADDV(exp_mouse_raw_y); ADDV(game_mouse_z); ADDV(ui_key);
    ADDV(calling_a_command_function); ADDV(doing_help_for_comand); ADDV(checking_status_for_command); ADDV(arg_type);
}
static void world_get(unsigned char *b)
{
    for (int i = 0; i < n_world; i++) {
        memcpy(b, world[i].p, world[i].n);
        b += world[i].n;
    }
}
static void world_set(const unsigned char *b)
{
    for (int i = 0; i < n_world; i++) {
        memcpy(world[i].p, b, world[i].n);
        b += world[i].n;
    }
}
// The first range that differs (for the report).
static int world_diff(const unsigned char *a, const unsigned char *b, size_t *off)
{
    for (int i = 0; i < n_world; i++) {
        if (memcmp(a, b, world[i].n)) {
            size_t o = 0;
            while (a[o] == b[o])
                o++;
            *off = o;
            return i;
        }
        a += world[i].n;
        b += world[i].n;
    }
    return -1;
}

// ---- Random input ---------------------------------------------------------------------------------------------------------
static uint64_t rs_state;
static uint64_t rnd()
{
    rs_state ^= rs_state << 13; rs_state ^= rs_state >> 7; rs_state ^= rs_state << 17;
    return rs_state;
}
static int ri(int n) { return (int)(rnd() % (uint64_t)n); }
static float rf() { return float_of(rnd()); }
static void rvec(vector3 *v) { v->x = rf(); v->y = rf(); v->z = rf(); }
static void rmat(matrix *m) { rvec(&m->rvec); rvec(&m->uvec); rvec(&m->fvec); }
static void rbytes(void *p, size_t n)
{
    for (size_t i = 0; i < n; i++)
        ((unsigned char *)p)[i] = (unsigned char)rnd();
}
static void *any_object(int kind)
{
    switch (kind) {
    case SE_PICK_CHARACTER: return CH(ri(NCH - 1));
    case SE_PICK_NAVPOINT: return any_navpoint(ri(3));
    case SE_PICK_DOOR: case SE_PICK_OBJECT: return LO(ri(NLO));
    default: return ri(2) ? (void *)CH(ri(NCH - 1)) : (void *)LO(ri(NLO));
    }
}
static void rpick(script_editor_pick *p)
{
    p->kind = ri(6);
    rvec(&p->size); rvec(&p->pos); rmat(&p->orient);
    p->object = any_object(p->kind);
    if (p->kind == SE_PICK_NAVPOINT && !p->object)
        p->object = &navpoints[0];
}
static void rnav(navpoint *np, bool cutscene)
{
    strcpy(np->name, name_pool[ri(6)]);
    np->heading = rf() * 0.05f;
    rvec(&np->pos);
    np->layer = ri(22) - 1;
    np->ground_height = ri(3) ? 0.0f : rf();
    static const int level_types[] = { 0, 0, 2, 3, 3, 0, 2, 4 };
    np->type = cutscene ? (ri(8) ? 1 : 4) : level_types[ri(8)];
    np->level_item = ri(4) - 1;

}
// One linked list of characters through the sentinel: `which` picks the members.
static void link_list(Character *head, const int *idx, int n)
{
    Character *prev = head;
    for (int i = 0; i < n; i++) {
        Character *c = CH(idx[i]);
        prev->live_next = c;
        c->live_prev = prev;
        prev = c;
    }
    prev->live_next = head;
    head->live_prev = prev;
}

static void make_world()
{
    // the characters
    for (int i = 0; i < NCH; i++) {
        Character *c = CH(i);
        static const int types[] = { 4, 5, 7, 9, 9, 4, 5, 3 };
        c->type = types[ri(8)];
        rvec(&c->pos);
        rmat(&c->orient);
        c->info = &char_infos[ri(6)];
        c->start_navpoint = (navpoint *)(ri(3) ? any_navpoint(ri(4)) : NULL);
        c->layer = ri(22) - 1;
        c->cutscene_object = ri(6) - 2;
        c->flags = (unsigned)rnd();
        strcpy(c->name, name_pool[ri(8)]);
    }
    // a pos match for place_creature
    if (ri(4) == 0) {
        navpoint *np = &navpoints[ri(4)];
        CH(ri(NCH - 1))->pos = np->pos;
    }
    {
        int idx[NCH], n = 0, idx2[NCH], m = 0;
        for (int i = 0; i < NCH - 1; i++) {
            if (ri(5))
                idx[n++] = i;
            else
                idx2[m++] = i;
        }
        link_list(&living_list, idx, n);
        link_list(&living_list_inactive, idx2, m);
        living_list.info = &char_infos[7];
        living_list_inactive.info = &char_infos[7];
    }
    for (int i = 0; i < 6; i++) {
        char_info *ci = &char_infos[i];
        ci->name = name_pool[ri(7)];
        ci->species = ri(3) ? 0x59 : ri(0x100);
        ci->team = ri(5);
        ci->size = ri(4);
    }
    // the navpoint tables
    navpoint_count = ri(8) ? ri(10) : (ri(2) ? MAX_NAVPOINTS : MAX_NAVPOINTS - 1);
    for (int i = 0; i < 12; i++)
        rnav(&navpoints[i], false);
    rnav(&navpoints[navpoint_count], false);
    if (navpoint_count > 0)
        rnav(&navpoints[navpoint_count - 1], false);
    cutscene_navpoint_count = ri(8) ? ri(8) : 0x200;
    for (int i = 0; i < 8; i++)
        rnav(&cutscene_navpoints[i], true);
    if (cutscene_navpoint_count > 0)
        rnav(&cutscene_navpoints[cutscene_navpoint_count - 1], true);
    // re-point after the counts (any_navpoint reads navpoint_count)
    for (int i = 0; i < NCH; i++)
        if (ri(3) == 0)
            CH(i)->start_navpoint = any_navpoint(ri(4));
    // script objects and triggers
    script_object_count = ri(6);
    for (int i = 0; i < 8; i++) {
        script_object *so = &script_objects[i];
        so->num_actions = ri(5);
        so->handle = ri(100);
        for (int j = 0; j < 6; j++) {
            so->actions[j].type = ri(36);
            so->actions[j].nav = ri(3) ? any_navpoint(ri(4)) : NULL;
        }
    }
    level_trigger_count = ri(5);
    for (int i = 0; i < 8; i++) {
        level_triggers[i].type = ri(3);
        level_triggers[i].nav = ri(2) ? any_navpoint(ri(4)) : NULL;
        strcpy(level_triggers[i].name, name_pool[ri(6)]);
    }
    for (int i = 0; i < 8; i++) {
        level_ambients[i].emitter = ri(140) - 4;
        rvec(&level_ambients[i].pos);
    }
    lc_entry_count = ri(5);
    for (int i = 0; i < 6; i++)
        lc_entries[i].object = ri(4) ? LO(ri(NLO)) : NULL;
    cutscene_saved_equipment_count = ri(5);
    for (int i = 0; i < MAX_CUTSCENE_SAVED_ITEMS; i++) {
        cutscene_saved_equipment[i].c = CH(ri(NCH));
        cutscene_saved_equipment[i].item = ri(2) ? (item_info *)itemmem[ri(4)] : NULL;
        cutscene_saved_equipment[i].slot = ri(10);
    }
    for (int i = 0; i < 6; i++)
        cutscene_script_objects[i].cur_action = ri(5);
    cutscene_time = rf();
    // level objects, sounds, emitters
    rbytes(lobjmem, sizeof lobjmem);
    rbytes(meshmem, sizeof meshmem);
    for (int i = 0; i < NLO; i++) {
        lobj *l = LO(i);
        l->name = (decltype(l->name))name_pool[ri(6)];
        l->mesh = (decltype(l->mesh))meshmem[i];
        ((s3d_geometry *)meshmem[i])->_unk30 = rf();
        l->flags = (unsigned)rnd();
        rvec(&l->pos); rmat(&l->orient); rvec(&l->bbox_min); rvec(&l->bbox_max);
    }
    for (int i = 0; i < 10; i++) {
        sounds[i].min_range = rf();
        sounds[i].max_range = rf();
    }
    for (int i = 0; i < SOUND_MAX_EMITTERS; i++) {
        sound_emitters[i].sound = ri(20) - 1;
        sound_emitters[i].repeat_delay = (int)rnd();
    }
    for (int i = 0; i < 4; i++)
        rbytes(s3dnav[i], sizeof s3dnav[i]);
    level_s3d.num_navpoints = ri(5);
    level_s3d.navpoints = (s3d_navpoint *)s3dnav[0];
    // the list box entries and gadgets
    for (int i = 0; i < 4; i++) {
        rbytes(entrymem[i], sizeof entrymem[i]);
        *(void **)entrymem[i] = entry_vt;
        ((ui_listbox_entry *)entrymem[i])->data = ri(8) ? ri(6) : -1;
    }
    for (int i = 0; i < NBUT; i++) {
        ui_button *b = buttons[i];
        b->flags = (int)rnd();
        b->hidden = ri(4) == 0;
        b->id = ri(8);
    }
    script_editor_name_inputbox.id = ri(8);
    script_editor_name_inputbox.max_length = ri(300);
    // the windows: vtables, flags, the list through the sentinel
    {
        ui_window *prev = &ui_window_sentinel;
        *(void **)&ui_window_sentinel = win_vt;
        for (int i = 0; i < NWIN; i++)
            windows[i]->next = &ui_window_sentinel;
        for (int i = 0; i < NWIN; i++) {
            ui_window *w = windows[i];
            *(void **)w = win_vt;
            w->flags = (int)rnd() & 0xff;
            if (ri(3)) {
                prev->next = w;
                prev = w;
            }
        }
        prev->next = &ui_window_sentinel;
    }
    // one window's gadget list (find_gadget_by_id)
    {
        ui_window *w = windows[ri(NWIN)];
        ui_gadget *sent = &w->gadgets, *prev = sent;
        for (int i = 0; i < NWIN; i++)
            windows[i]->gadgets.window_next = &windows[i]->gadgets;
        int n = ri(7);
        for (int i = 0; i < n; i++) {
            ui_gadget *g = (ui_gadget *)gadmem[i];
            g->id = ri(10) - 2;
            prev->window_next = g;
            prev = g;
        }
        prev->window_next = sent;
    }
    // the editor's globals
    rpick(&script_editor_hover);
    rpick(&script_editor_sel);
    if (ri(3) == 0)
        script_editor_sel = script_editor_hover;
    rvec(&script_editor_mouse_ray.origin); rvec(&script_editor_mouse_ray.dir);
    rvec(&script_editor_saved_pos); rmat(&script_editor_saved_orient);
    script_editor_camera_held = ri(2);
    script_editor_pick_distance = ri(4) ? rf() : 9.9e10f;
    script_editor_pick_filter = ri(6);
    script_editor_mode = ri(7);
    for (int i = 0; i < 4; i++) {
        for (int j = 0; j < 3; j++)
            script_editor_char_sizes[i][j] = rf();
        script_editor_char_size_radii[i] = rf();
    }
    script_editor_ui_created = ri(2);
    script_editor_cur_script = &script_objects[1 + ri(5)];
    script_editor_cur_action = ri(6) ? (ui_listbox_entry *)entrymem[ri(4)] : (ui_listbox_entry *)entrymem[0];
    script_editor_lists_dirty = ri(2);
    script_editor_new_selection = ri(6);
    strcpy(script_editor_status_text, name_pool[ri(8)]);
    Render_s3d_navpoints = ri(2);
    for (int i = 0; i < 8; i++)
        strcpy(names[i], name_pool[(i + ri(8)) % 8]);
    // the game's state
    rvec(&game_camera.view_pos); rmat(&game_camera.view_orient);
    if (ri(4) == 0)
        game_camera.view_orient.fvec.x = game_camera.view_orient.fvec.z = 0.0f;
    game_camera.target = ri(2) ? (obj *)CH(ri(NCH)) : NULL;
    if (ri(3) == 0 && script_editor_sel.kind == SE_PICK_CHARACTER)
        game_camera.target = (obj *)script_editor_sel.object;
    level_info.session_time = rf();
    cur_character = CH(0);
    rbytes(string_buffer, 0x200);
    string_buffer[0x1ff] = 0;
    game_flags = (int)rnd();
    exp_mouse_raw_x = ri(4) ? ri(1280) : (int)rnd();
    exp_mouse_raw_y = ri(960);
    game_mouse_z = ri(5);
    ui_key = ri(3) == 0 ? 1 : (ri(2) ? 28 : ri(200));
    calling_a_command_function = ri(2);
    doing_help_for_comand = ri(2);
    checking_status_for_command = ri(2);
    arg_type = (unsigned)rnd();
    for (int i = 0; i < 96; i++)
        argbuf[i] = rf();
}

// ---- The functions under test ------------------------------------------------------------------------------------------
// The arguments of one case, chosen before the sides run.
static int a_event, a_value, a_int;
static bool a_bool;
static float a_f1, a_f2;
static unsigned a_mode;
static const char *a_text;
static void *a_p[6];
static long long result;

#define V(i) ((vector3 *)&argbuf[(i) * 3])
#define MT(i) ((matrix *)&argbuf[(i) * 3])
static gr::Mode mode_of(unsigned u) { gr::Mode m; memcpy(&m, &u, 4); return m; }

struct fn_t {
    const char *name;
    void (*rs)();
    void (*cpp)();
    void (*args)();
};
static void args_none() {}
static void args_cb()
{
    static const int events[] = { UI_EVENT_PRESSED, UI_EVENT_PRESSED, 0x14, 0x14, 0, 13 };
    a_event = events[ri(6)];
    // Two in three: the id of a button a callback tests (ids are 0..7 at random, so others match too).
    static ui_gadget *const tested[] = { &script_editor_delete_button, &script_editor_new_button, &script_editor_pause_button,
                                         &script_editor_time_back_button, &script_editor_prev_button, &script_editor_next_button,
                                         &script_editor_name_inputbox };
    a_value = ri(3) ? tested[ri(7)]->id : ri(9) - 1;
}
static void args_status() { a_text = name_pool[ri(8)]; }
static void args_ray_hit()
{
    a_p[0] = ri(2) ? (void *)&CH(ri(NCH))->pos : (void *)V(0);
    a_p[1] = ri(2) ? (void *)&CH(ri(NCH))->orient : (void *)MT(2);
    a_p[2] = V(6);
    a_f1 = rf();
}
static void args_marker() { a_p[0] = V(0); a_f1 = ri(2) ? 0.0f : rf(); a_p[1] = MT(2); a_f2 = rf(); a_mode = (unsigned)rnd(); }
static void args_type() { a_int = ri(6) - 1; }
static void args_refs() { a_p[0] = any_navpoint(ri(4)); a_p[1] = any_navpoint(ri(4)); }
static void args_sphere() { a_p[0] = V(0); a_f1 = rf(); a_mode = (unsigned)rnd(); }
static void args_arrow() { a_p[0] = V(0); a_p[1] = MT(2); a_p[2] = V(6); a_mode = (unsigned)rnd(); }
static void args_box()
{
    a_p[0] = V(0);    // the ray (origin, dir)
    a_p[1] = V(2); a_p[2] = MT(3); a_p[3] = V(6); a_p[4] = V(7);
}
static void args_bbox()
{
    a_p[0] = V(0); a_p[1] = V(1); a_p[2] = V(2); a_p[3] = V(3); a_p[4] = V(4);
    // a box that contains its min .. max, and rays that often hit it
    for (int i = 0; i < 3; i++) {
        float lo = argbuf[i], hi = argbuf[3 + i];
        if (lo > hi) { argbuf[i] = hi; argbuf[3 + i] = lo; }
        if (ri(3) == 0)
            argbuf[6 + i] = (argbuf[i] + argbuf[3 + i]) * 0.5f;
        if (ri(4) == 0)
            argbuf[9 + i] = 0.0f;
    }
}
static void args_sphere_ray()
{
    a_p[0] = V(0); a_p[1] = &argbuf[3]; a_p[2] = V(2); a_f1 = rf(); a_p[3] = V(4); a_f2 = rf();
    if (ri(3) == 0) {   // a ray towards the centre
        for (int i = 0; i < 3; i++)
            argbuf[9 + i] = argbuf[12 + i] - argbuf[6 + i];
    }
}
static void args_emitter() { a_int = ri(8) ? ri(SOUND_MAX_EMITTERS) : ri(400) - 200; }
static void args_button() { a_p[0] = buttons[ri(NBUT)]; a_bool = ri(2); }
static void args_window() { a_p[0] = windows[ri(NWIN)]; a_int = ri(10) - 2; }
static void args_window_g()
{
    for (int i = 0; i < NWIN; i++)
        if (windows[i]->gadgets.window_next != &windows[i]->gadgets) {
            a_p[0] = windows[i];
            break;
        }
    if (ri(3) == 0)
        a_p[0] = windows[ri(NWIN)];
    a_int = ri(10) - 2;
}

#define VOID0(n) static void rs_##n() { rs_editor_world_##n(); } static void cpp_w_##n() { cpp_script_editor_##n(); }
#define BOOL0(n) static void rs_##n() { result = rs_editor_world_##n(); } static void cpp_w_##n() { result = cpp_script_editor_##n(); }
#define CB(n) static void rs_##n() { result = rs_editor_world_##n(a_event, a_value); } static void cpp_w_##n() { result = cpp_script_editor_##n(a_event, a_value); }
static void rs_rewind() { rs_editor_world_cutscene_script_rewind_actors(); }
static void cpp_w_rewind() { cpp_cutscene_script_rewind_actors(); }
VOID0(handle_input) VOID0(draw_navpoints) VOID0(frame) VOID0(pick_hover) VOID0(update_buttons) VOID0(place_creature)
VOID0(select_prev) VOID0(select_next) VOID0(select_first) VOID0(focus_selection) VOID0(show_selection_panel)
VOID0(add_camera_navpoint) VOID0(clear_selection)
BOOL0(navpoint_in_use) BOOL0(no_window_open)
CB(on_delete) CB(on_new) CB(on_pos_ori) CB(on_prev_next) CB(on_time_back) CB(name_inputbox_cb) CB(on_pause)
static void rs_add_navpoint() { rs_editor_world_add_navpoint(a_int); }
static void cpp_w_add_navpoint() { cpp_script_editor_add_navpoint(a_int); }
static void rs_marker() { rs_editor_world_draw_marker((vector3 *)a_p[0], a_f1, (matrix *)a_p[1], a_f2, mode_of(a_mode)); }
static void cpp_w_marker() { cpp_script_editor_draw_marker((vector3 *)a_p[0], a_f1, (matrix *)a_p[1], a_f2, mode_of(a_mode)); }
static void rs_ray_hit() { result = rs_editor_world_ray_hit_object((vector3 *)a_p[0], (matrix *)a_p[1], (vector3 *)a_p[2], a_f1); }
static void cpp_w_ray_hit() { result = cpp_script_editor_ray_hit_object((vector3 *)a_p[0], (matrix *)a_p[1], (vector3 *)a_p[2], a_f1); }
static void rs_refs() { rs_editor_world_replace_navpoint_references((navpoint *)a_p[0], (navpoint *)a_p[1]); }
static void cpp_w_refs() { cpp_script_replace_navpoint_references((navpoint *)a_p[0], (navpoint *)a_p[1]); }
static void rs_set_name() { rs_editor_world_navpoint_set_name(); }
static void cpp_w_set_name() { cpp_navpoint_set_name(); }
static void rs_cmd() { rs_editor_world_cmd_render_s3d_navpoints(); }
static void cpp_w_cmd() { cpp_cmd_render_s3d_navpoints(); }
static void rs_status() { rs_editor_world_set_status(a_text); }
static void cpp_w_status() { cpp_script_editor_set_status(a_text); }
static void rs_sphere() { result = rs_editor_world_gr_draw_sphere((vector3 *)a_p[0], a_f1, mode_of(a_mode)); }
static void cpp_w_sphere() { result = cpp_gr_draw_sphere((vector3 *)a_p[0], a_f1, mode_of(a_mode)); }
static void rs_arrow() { result = rs_editor_world_gr_draw_arrow_3d((vector3 *)a_p[0], (matrix *)a_p[1], (vector3 *)a_p[2], mode_of(a_mode)); }
static void cpp_w_arrow() { result = cpp_gr_draw_arrow_3d((vector3 *)a_p[0], (matrix *)a_p[1], (vector3 *)a_p[2], mode_of(a_mode)); }
static void rs_bbox() { result = rs_editor_world_ix_ray_boundingbox(V(0), V(1), V(2), V(3), V(4)); }
static void cpp_w_bbox() { result = cpp_ix_ray_boundingbox(V(0), V(1), V(2), V(3), V(4)); }
static void rs_sray() { result = rs_editor_world_ix_ray_sphere(V(0), &argbuf[3], (ix_ray *)V(2), a_f1, V(4), a_f2); }
static void cpp_w_sray() { result = cpp_ix_ray_sphere(V(0), &argbuf[3], (ix_ray *)V(2), a_f1, V(4), a_f2); }
static void rs_box() { result = rs_editor_world_ix_ray_box_oriented((ix_ray *)V(0), V(2), MT(3), V(6), V(7)); }
static void cpp_w_box() { result = cpp_ix_ray_box_oriented((ix_ray *)V(0), V(2), MT(3), V(6), V(7)); }
static void rs_gsnd() { result = rs_editor_world_sound_emitter_get_sound(a_int); }
static void cpp_w_gsnd() { result = cpp_sound_emitter_get_sound(a_int); }
static void rs_grep() { result = rs_editor_world_sound_emitter_get_repeat_delay(a_int); }
static void cpp_w_grep() { result = cpp_sound_emitter_get_repeat_delay(a_int); }
static void rs_setl() { rs_editor_world_set_latched((ui_button *)a_p[0], a_bool); }
static void cpp_w_setl() { RG_CPP_REF_EW(ui_button_eo_cpp, a_p[0])->cpp_set_latched(a_bool); }
static void rs_isl() { result = rs_editor_world_is_latched((ui_button *)a_p[0]); }
static void cpp_w_isl() { result = RG_CPP_REF_EW(ui_button_eo_cpp, a_p[0])->cpp_is_latched(); }
static void rs_togl() { rs_editor_world_toggle_latched((ui_button *)a_p[0]); }
static void cpp_w_togl() { RG_CPP_REF_EW(ui_button_eo_cpp, a_p[0])->cpp_toggle_latched(); }
static void rs_top() { result = (long long)(uintptr_t)rs_editor_world_ui_get_top_modal_window(); }
static void cpp_w_top() { result = (long long)(uintptr_t)cpp_ui_get_top_modal_window(); }
static void rs_shown() { result = rs_editor_world_is_shown((ui_window *)a_p[0]); }
static void cpp_w_shown() { result = RG_CPP_REF_EW(ui_window_eo_cpp, a_p[0])->cpp_is_shown(); }
static void rs_find() { result = (long long)(uintptr_t)rs_editor_world_find_gadget_by_id((ui_window *)a_p[0], a_int); }
static void cpp_w_find() { result = (long long)(uintptr_t)RG_CPP_REF_EW(ui_window_eo_cpp, a_p[0])->cpp_find_gadget_by_id(a_int); }

#define F(name, n, args) { name, rs_##n, cpp_w_##n, args }
static const fn_t fns[] = {
    F("cutscene_script_rewind_actors", rewind, args_none),
    F("script_editor_handle_input", handle_input, args_none),
    F("script_editor_draw_navpoints", draw_navpoints, args_none),
    F("script_editor_on_delete", on_delete, args_cb),
    F("script_editor_frame", frame, args_none),
    F("script_editor_add_navpoint", add_navpoint, args_type),
    F("script_editor_pick_hover", pick_hover, args_none),
    F("script_editor_draw_marker", marker, args_marker),
    F("script_editor_update_buttons", update_buttons, args_none),
    F("script_editor_place_creature", place_creature, args_none),
    F("script_editor_navpoint_in_use", navpoint_in_use, args_none),
    F("script_replace_navpoint_references", refs, args_refs),
    F("script_editor_select_prev", select_prev, args_none),
    F("script_editor_ray_hit_object", ray_hit, args_ray_hit),
    F("script_editor_on_new", on_new, args_cb),
    F("script_editor_show_selection_panel", show_selection_panel, args_none),
    F("script_editor_select_next", select_next, args_none),
    F("script_editor_focus_selection", focus_selection, args_none),
    F("navpoint_set_name", set_name, args_none),
    F("cmd_render_s3d_navpoints", cmd, args_none),
    F("script_editor_select_first", select_first, args_none),
    F("script_editor_add_camera_navpoint", add_camera_navpoint, args_none),
    F("script_editor_on_pos_ori", on_pos_ori, args_cb),
    F("script_editor_clear_selection", clear_selection, args_none),
    F("script_editor_on_prev_next", on_prev_next, args_cb),
    F("script_editor_no_window_open", no_window_open, args_none),
    F("script_editor_on_time_back", on_time_back, args_cb),
    F("script_editor_name_inputbox_cb", name_inputbox_cb, args_cb),
    F("script_editor_on_pause", on_pause, args_cb),
    F("script_editor_set_status", status, args_status),
    F("gr_draw_sphere", sphere, args_sphere),
    F("gr_draw_arrow_3d", arrow, args_arrow),
    F("ix_ray_boundingbox", bbox, args_bbox),
    F("ix_ray_sphere", sray, args_sphere_ray),
    F("ix_ray_box_oriented", box, args_box),
    F("sound_emitter_get_sound", gsnd, args_emitter),
    F("sound_emitter_get_repeat_delay", grep, args_emitter),
    F("ui_button::set_latched", setl, args_button),
    F("ui_button::is_latched", isl, args_button),
    F("ui_button::toggle_latched", togl, args_button),
    F("ui_get_top_modal_window", top, args_none),
    F("ui_window::is_shown", shown, args_window),
    F("ui_window::find_gadget_by_id", find, args_window_g),
};
static const int N_FNS = (int)(sizeof fns / sizeof fns[0]);

int main(int argc, char **argv)
{
    long long cases = argc > 1 ? atoll(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    world_init();
    AddVectoredExceptionHandler(1, crash_handler);
    long long crashes_both = 0;
    unsigned char *w0 = (unsigned char *)malloc(world_bytes), *w1 = (unsigned char *)malloc(world_bytes),
                  *w2 = (unsigned char *)malloc(world_bytes);
    static log_t log_rs, log_cpp;
    long long calls[64] = { 0 }, diffs[64] = { 0 };
    int printed = 0;
    for (long long k = 0; k < cases; k++) {
        rs_state = mix(seed * 7919 + (uint64_t)k * 104729 + 1) | 1;
        int f = (int)(k % N_FNS);
        make_world();
        fns[f].args();
        world_get(w0);
        case_seed = mix(seed + (uint64_t)k);
        long long r_rs, r_cpp;
        // the Rust
        cur_log = &log_rs; log_rs.n = 0; call_no = 0; result = 0;
        bool crash_rs = run_side(fns[f].rs);
        r_rs = result;
        world_get(w1);
        // the C++, on the same start
        world_set(w0);
        cur_log = &log_cpp; log_cpp.n = 0; call_no = 0; result = 0;
        bool crash_cpp = run_side(fns[f].cpp);
        r_cpp = result;
        world_get(w2);
        calls[f]++;
        bool same_log = log_rs.n == log_cpp.n && !memcmp(log_rs.v, log_cpp.v, sizeof(uint64_t) * log_rs.n);
        size_t off = 0;
        int wd = world_diff(w1, w2, &off);
        if (crash_rs && crash_cpp)
            crashes_both++;
        if (crash_rs != crash_cpp || !same_log || r_rs != r_cpp || wd >= 0) {
            diffs[f]++;
            if (printed < 40) {
                printed++;
                int at = 0;
                while (at < log_rs.n && at < log_cpp.n && log_rs.v[at] == log_cpp.v[at])
                    at++;
                printf("case %lld %s:%s%s result rs %llx cpp %llx; log %s (rs %d cpp %d entries, first difference at %d: rs %llx cpp %llx); world %s",
                       k, fns[f].name, crash_rs ? " RUST CRASHED;" : "", crash_cpp ? " C++ CRASHED;" : "", r_rs, r_cpp, same_log ? "same" : "differs", log_rs.n, log_cpp.n, at,
                       at < log_rs.n ? (unsigned long long)log_rs.v[at] : 0ull, at < log_cpp.n ? (unsigned long long)log_cpp.v[at] : 0ull,
                       wd < 0 ? "same\n" : "differs");
                if (wd >= 0)
                    printf(" in range %d (%p, %zu bytes) at +0x%zx\n", wd, world[wd].p, world[wd].n, off);
            }
        }
    }
    long long total = 0, tdiff = 0;
    printf("editor_world difftest: %lld cases, seed %llu, %d functions\n", cases, (unsigned long long)seed, N_FNS);
    for (int f = 0; f < N_FNS; f++) {
        printf("  %-40s %lld calls %lld differences\n", fns[f].name, calls[f], diffs[f]);
        total += calls[f];
        tdiff += diffs[f];
    }
    printf("editor_world difftest: %lld cases crashed on both sides (counted as the same)\n", crashes_both);
    printf("editor_world difftest total: %lld calls %lld differences\n", total, tdiff);
    return tdiff ? 1 : 0;
}
