// The camera module's differential test (Rust port round 1, 2026-12-13; tools/rust-camera-difftest.mjs). Not original
// code. Links game/unnamed_camera_0x4778b0.cpp and modern/rust_camera.cpp built with RUST_CAMERA (the C++ bodies as
// cpp_camera_*, the Rust as rs_camera_*) with stand-ins for everything else the camera calls (below), then runs each
// of the 41 ported functions on random camera states, once per side, and compares the camera object, the occluder
// list, game_flags, the fog distances, the out-values and the cutscene shot word by word (two NaNs equal).
//
// Both sides call the same stand-ins, so the test checks the camera's own code, not the matrix, vector, timer or ray
// code it calls. camera::frame keeps its statics between calls (the C++ ones are function-local), so frame runs on
// both sides in every case, in the same order, and the two sets of statics stay in step as long as the sides agree.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <stdint.h>
#include <math.h>
#include "engine/rust/camera_rust.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/rendering/unnamed_render_scene_0x481680.h"
#include "summoner/summoner.h"
#include "summoner/player/player.h"
#include "summoner/unnamed_input_0x4343a0.h"
#include "levelscripts/level_scripts.h"
#include "engine/ai/ai.h"
#include "vsdk/os/console.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/key.h"
#include "vsdk/os/mouse.h"
#include "experimental/experimental.h"

// ---- Stand-ins for the game ------------------------------------------------------------------------------------------

float reported_frametime = 0.025f;
int cur_level_index = 1;
int game_flags;
bool Ai_paused;
Character *cur_character;
float fog_near_distance = 20.0f, fog_far_distance = 30.0f;
int Timestamp_ticker = 1000;
char string_buffer[1024];
float command_argument_float;
int calling_a_command_function, doing_help_for_comand, checking_status_for_command;
unsigned int arg_type;
camera game_camera;
// Characters as raw storage (no Character constructor here); living_list is the list's sentinel.
enum { NCH = 6, CH_SIZE = 0x4000 };
alignas(16) static unsigned char ch_store[NCH][CH_SIZE];
extern "C" { alignas(16) unsigned char living_list_storage[CH_SIZE] __asm__("living_list"); }
#define CH(i) ((Character *)ch_store[i])
#define SENTINEL ((Character *)living_list_storage)
static int g_key_down, g_mouse_dx, g_mouse_dy, g_hits_left;

void process_command(int) {}
void print_to_console(const char *, int) {}
console_command::console_command(const char *, const char *, void (*)()) {}
#ifdef CHECK_WRAPPER
// The check-mode test (--check-wrapper): the glue's report and difference lines are printed and counted.
static unsigned long long g_differs, g_logged;
void exp_log(const char *fmt, ...)
{
    char line[1024];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(line, sizeof line, fmt, ap);
    va_end(ap);
    if (strstr(line, " differs "))
        g_differs++;
    if (g_logged++ < 40 || strstr(line, "at exit"))
        printf("%s\n", line);
}
#else
void exp_log(const char *, ...) {}
#endif
bool obj::is_living() { return type == 4 || type == 5 || type == 7 || type == 9; }
// By the character's index in ch_store, not its address (2026-12-13, src/rust/notes/camera.md): the first version took
// bit 14 of the address, so the answer changed whenever the exe's data layout moved ch_store (a static added anywhere,
// e.g. in the glue), and the check-wrapper test's counters with it. Index parity keeps the old answers of the build in
// which ch_store's address had bit 14 clear (the outputs recorded before); anything outside ch_store counts as odd.
static int ch_index(const Character *c)
{
    uintptr_t d = (uintptr_t)c - (uintptr_t)ch_store;
    return d < sizeof ch_store ? (int)(d / CH_SIZE) : -1;
}
bool Character::is_enemy(Character *c)
{
    int i = ch_index(c);
    return (i >= 0 ? i & 1 : 1) ^ (c->type == 5);
}
Character *living_from_handle(int h) { return h >= 0 && h < NCH ? CH(h) : NULL; }
float distance(const vector3 *a, const vector3 *b) { vector3 d = *a - *b; return d.len(); }
float distance_squared(const vector3 *a, const vector3 *b) { vector3 d = *a - *b; return d.len_sq(); }
int vector3::is_zero() const { return x == 0.0f && y == 0.0f && z == 0.0f; }
void vector3::zero() { x = y = z = 0.0f; }
void vector3::unrotate(const matrix &m)
{
    float vx = x, vy = y, vz = z;
    x = vx * m.rvec.x + vy * m.uvec.x + vz * m.fvec.x;
    y = vx * m.rvec.y + vy * m.uvec.y + vz * m.fvec.y;
    z = vx * m.rvec.z + vy * m.uvec.z + vz * m.fvec.z;
}
matrix::matrix(const matrix &m) { rvec = m.rvec; uvec = m.uvec; fvec = m.fvec; }
matrix::matrix(float p, float b, float h) { rvec.set(p, b, h); uvec.set(h, p, b); fvec.set(b, h, p); }
matrix matrix::operator*(const matrix &m) const
{
    matrix r;
    const vector3 *a[3] = { &rvec, &uvec, &fvec };
    vector3 *o[3] = { &r.rvec, &r.uvec, &r.fvec };
    for (int i = 0; i < 3; i++)
        o[i]->set(a[i]->x * m.rvec.x + a[i]->y * m.uvec.x + a[i]->z * m.fvec.x,
                  a[i]->x * m.rvec.y + a[i]->y * m.uvec.y + a[i]->z * m.fvec.y,
                  a[i]->x * m.rvec.z + a[i]->y * m.uvec.z + a[i]->z * m.fvec.z);
    return r;
}
void matrix::set_from_forward(const vector3 &f) { fvec = f; rvec.set(f.z, 0.0f, -f.x); uvec.set(0.0f, 1.0f, 0.0f); }
void matrix::set_from_forward_up(const vector3 &f, const vector3 &u) { fvec = f; uvec = u; rvec = u.cross(f); }
void matrix::orthogonalize() { rvec *= 0.5f; uvec *= 0.25f; }
void matrix::extract_angles(float *p, float *b, float *h) const { *p = rvec.x; *b = uvec.y; *h = fvec.z * 3.0f; }
GameTimer::GameTimer() { value = -1; }
void GameTimer::SetTimeout(int ms) { value = Timestamp_ticker + ms; }
bool GameTimer::elapsed() { return value >= 0 && value <= Timestamp_ticker; }
void fog_set_high_camera_default() { fog_near_distance = 35.0f; fog_far_distance = 50.0f; }
void fog_set_low_camera_default() { fog_near_distance = 20.0f; fog_far_distance = 30.0f; }
int lobj_raycast_draw_lists(lobj_ray *ray, lobj_hit *hit, int *index, bool *blocked, bool)
{
    // Stateless, as the real ray test: up to g_hits_left hits along one ray (the index counts them).
    hit->num_hits = 0;
    if (*index < g_hits_left + ((int)fabsf(ray->start.y * 3.0f)) % 3) {
        hit->num_hits = 1;
        hit->face = (int)(fabsf(ray->start.x * 7.0f + ray->dir.z)) % 40 + *index;
        (*index)++;
        *(char *)blocked = (char)(1 + (*index & 1));   // the stage byte: 1 or 2, as the real one writes
    }
    return hit->num_hits;
}
bool key_is_down(int key) { return g_key_down && key == 0x1d; }
void mouse_get_delta(int *dx, int *dy, int *dz) { *dx = g_mouse_dx; *dy = g_mouse_dy; *dz = 0; }
void movement_read_controls(vector3 *pos, matrix *orient, float dt) { pos->x += dt * orient->fvec.x; pos->z -= dt; }
camera_sequence::camera_sequence(int s) { state = s; }
camera_sequence::~camera_sequence() {}
int camera_sequence::get_state() { return state; }
cutscene_camera_sequence::cutscene_camera_sequence() : camera_sequence(0) {}
cutscene_camera_sequence::~cutscene_camera_sequence() {}
vector3 *cutscene_camera_sequence::get_pos() { return &pos; }
matrix3 *cutscene_camera_sequence::get_orient() { return &orient; }
void cutscene_camera_sequence::sample() { pos.set(start, end, fov); orient = matrix(start, end * 0.5f, fov); }
float camera_blend_sequence::time_left() { return 0.0f; }
void camera_blend_sequence::advance(float) {}

// ---- Random states -----------------------------------------------------------------------------------------------------

static uint64_t rng = 1;
static uint32_t rnd() { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; return (uint32_t)(rng >> 16); }
static float frange(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / 16777216.0f; }
// Mostly ordinary values, sometimes a value at a threshold the code tests.
static float fpick(float lo, float hi, const float *edges, int n)
{
    if (n && rnd() % 8 == 0)
        return edges[rnd() % n];
    return frange(lo, hi);
}
static const float E_ELEV[] = { 4.0f, 3.9999998f, 12.0f, -2.0f, 9.0f, 0.0f };
static const float E_ZOOM[] = { 0.3f, 0.8f, 1.0f, 0.79999995f, 0.0f };
static const float E_YAW[] = { 6.28318531f, -6.28318531f, 3.14159265f, 0.0f, 6.2831855f };
static vector3 vrand(float r) { return vector3(frange(-r, r), frange(-r, r), frange(-r, r)); }
static matrix mrand() { return matrix(frange(-1, 1), frange(-1, 1), frange(-1, 1)); }

static cutscene_camera_sequence shot;

// A saved camera state (camera::get_state's 9 words) with plausible values: random float bits could put an infinite
// or huge yaw on the stack, and the auto-turn loops never end on those, in the original as in the port.
static void state_rand(uint *s)
{
    static const float lo[7] = { 0, 0, -8, 0, -3, 30, 0 }, hi[7] = { 0, 10, 8, 2, 13, 90, 4 };
    s[0] = rnd() & 0x3ff;
    for (int j = 1; j < 7; j++) {
        float f = frange(lo[j], hi[j]);
        memcpy(&s[j], &f, 4);
    }
    s[7] = rnd() % 6;
    s[8] = rnd() % 6;
}

static void make_case(camera *c)
{
    memset((void *)c, 0, sizeof *c);
    c->mode = (int)(rnd() % 7) - 1;
    c->prev_mode = (int)(rnd() % 6);
    c->high_view_suppressed = rnd() % 4 == 0;
    c->high_view_requested = rnd() % 2;
    c->flags = rnd() & 0x3ff;
    c->num_saved_states = rnd() % 10;
    if (c->num_saved_states > 8)
        c->num_saved_states = 8;
    for (int i = 0; i < 8; i++)
        state_rand(c->saved_states[i]);
    c->zoom_high = frange(0.3f, 1.2f);
    c->zoom_low = frange(0.3f, 1.2f);
    c->sequence = NULL;
    if (rnd() % 4 == 0) {
        c->sequence = &shot;
        shot.state = 0;
        shot.start = frange(-5, 5);
        shot.end = frange(-5, 5);
        shot.fov = frange(1, 3);
        shot.pos = vrand(10);
        shot.orient = mrand();
    }
    if (!c->sequence)
        c->flags &= ~CAMF_SEQUENCE;   // a sequence flag without a sequence faults in the original too (frame)
    c->look_at = vrand(50);
    c->target = rnd() % 10 ? (obj *)CH(rnd() % NCH) : NULL;
    c->fixed_eye = vrand(50);
    c->wanted_dir = rnd() % 3 ? vrand(1) : vector3(0, 0, 0);
    if (rnd() % 6 == 0)
        c->wanted_dir.z = 0.0f;
    c->orient_mode = rnd() % 3;
    c->yaw = fpick(-8, 8, E_YAW, 5);
    c->zoom = fpick(0, 2, E_ZOOM, 5);
    c->elevation = fpick(-3, 13, E_ELEV, 6);
    c->fov = frange(30, 90);
    c->distance = frange(0, 10);
    c->look_height = frange(0, 4);
    c->eye_offset = frange(-2, 2);
    c->eye_offset_wanted = rnd() % 4 ? frange(-2, 2) : c->eye_offset;
    c->saved_zoom = frange(0.3f, 1);
    c->eye_pos = rnd() % 8 ? vrand(50) : c->look_at;
    c->eye_orient = mrand();
    c->auto_view_timer.value = rnd() % 4 ? Timestamp_ticker + (int)(rnd() % 4000) - 2000 : -1;
    c->enemy_near = rnd() % 3;
    for (int i = 0; i < 4; i++) {
        c->dir_history[i] = vrand(10);
        c->dt_history[i] = frange(0, 0.1f);
    }
    c->history_index = rnd() % 4;
    c->history_count = rnd() % 5;
    c->eye_velocity = vrand(5);
    c->height[0] = frange(-5, 5);
    c->height[1] = rnd() % 3 ? frange(-5, 5) : c->height[0];
    c->input_yaw = rnd() % 2 ? frange(-1, 1) : 0.0f;
    c->input_zoom = rnd() % 2 ? frange(-1, 1) : 0.0f;
    c->input_elevation = rnd() % 4 ? 0.0f : frange(-1, 1);
    c->seq_origin = vrand(20);
    c->seq_orient = mrand();
    c->view_pos = vrand(50);
    c->view_orient = mrand();
}

static void make_world()
{
    reported_frametime = rnd() % 10 ? frange(0, 0.05f) : frange(0, 0.3f);
    cur_level_index = rnd() % 5 == 0 ? 4 : 1;
    game_flags = rnd() & (0x4 | 0x20 | 0x100 | 0x800 | 0x1000);
    Ai_paused = rnd() % 8 == 0;
    Timestamp_ticker = 1000 + (int)(rnd() % 100000);
    fog_near_distance = 20.0f;
    fog_far_distance = 30.0f;
    for (int i = 0; i < NCH; i++) {
        Character *ch = CH(i);
        ch->type = (int[]){ 4, 5, 7, 7, 9, 2 }[rnd() % 6];
        ch->pos = vrand(50);
        ch->centre_offset = vrand(1);
        ch->bound_radius = frange(0, 3);
        ch->orient = mrand();
        ch->forward_speed = rnd() % 2 ? 0.0f : frange(0, 0.05f);
        ch->ai.target = (int)(rnd() % (NCH + 2)) - 2;
        ch->live_next = i + 1 < NCH ? CH(i + 1) : SENTINEL;
    }
    SENTINEL->live_next = rnd() % 4 ? CH(rnd() % NCH) : SENTINEL;
    cur_character = rnd() % 6 ? CH(rnd() % NCH) : NULL;
    g_key_down = rnd() % 2;
    g_mouse_dx = (int)(rnd() % 21) - 10;
    g_mouse_dy = (int)(rnd() % 21) - 10;
}

// ---- The comparison ----------------------------------------------------------------------------------------------------

struct world {
    unsigned char cam[sizeof(camera)];
    int occ[MAX_CAMERA_OCCLUDERS], num, unk, flags;
    float fog_near, fog_far;
    unsigned char shot_b[sizeof(cutscene_camera_sequence)];
    unsigned char out[64];
    int hits_left;
};
static void w_save(world *w, camera *c)
{
    memcpy(w->cam, (void *)c, sizeof(camera));
    memcpy(w->occ, camera_occluders, sizeof w->occ);
    w->num = camera_num_occluders;
    w->unk = camera_occluders_unk;
    w->flags = game_flags;
    w->fog_near = fog_near_distance;
    w->fog_far = fog_far_distance;
    memcpy(w->shot_b, (void *)&shot, sizeof shot);
    w->hits_left = g_hits_left;
}
static void w_load(const world *w, camera *c)
{
    memcpy((void *)c, w->cam, sizeof(camera));
    memcpy(camera_occluders, w->occ, sizeof w->occ);
    camera_num_occluders = w->num;
    camera_occluders_unk = w->unk;
    game_flags = w->flags;
    fog_near_distance = w->fog_near;
    fog_far_distance = w->fog_far;
    memcpy((void *)&shot, w->shot_b, sizeof shot);
    g_hits_left = w->hits_left;
}
static bool nan_bits(uint32_t x) { return (x & 0x7f800000u) == 0x7f800000u && (x & 0x7fffffu); }
static long w_diff(const world *a, const world *b)
{
    const unsigned char *pa = (const unsigned char *)a, *pb = (const unsigned char *)b;
    // the shot's vtable pointer is the same object's; compare everything word by word
    for (size_t o = 0; o + 4 <= offsetof(world, hits_left); o += 4) {
        uint32_t x, y;
        memcpy(&x, pa + o, 4);
        memcpy(&y, pb + o, 4);
        if (x != y && !(nan_bits(x) && nan_bits(y)))
            return (long)o;
    }
    return -1;
}

struct args_t {
    float h, f[5];
    int m, idx, start;
    bool b1, b2;
    vector3 va, vb;
    matrix mo;
    uint st[9];
    Character *ch;
    float val, vel, acc, dt, tgt;
};
static args_t A;

typedef void (*fn_t)(camera *c, unsigned char *out);
struct test_t { const char *name; fn_t cpp, rs; };
#define T0(n) { #n, [](camera *c, unsigned char *) { cpp_camera_##n(c); }, [](camera *c, unsigned char *) { rs_camera_##n(c); } }
static const test_t tests[] = {
    T0(apply_input_deltas),
    T0(auto_rotate_update),
    { "compute_eye_pos", [](camera *c, unsigned char *o) { cpp_camera_compute_eye_pos(c, (vector3 *)o); },
      [](camera *c, unsigned char *o) { rs_camera_compute_eye_pos(c, (vector3 *)o); } },
    { "get_target_offset", [](camera *c, unsigned char *o) { cpp_camera_get_target_offset(c, (vector3 *)o); },
      [](camera *c, unsigned char *o) { rs_camera_get_target_offset(c, (vector3 *)o); } },
    T0(update_orientation),
    T0(update_eye_position),
    { "camera_approach_value",
      [](camera *, unsigned char *o) { float v[2] = { A.val, A.vel }; cpp_camera_approach_value_c(&v[0], &v[1], A.acc, A.dt, A.tgt); memcpy(o, v, 8); },
      [](camera *, unsigned char *o) { float v[2] = { A.val, A.vel }; rs_camera_approach_value(&v[0], &v[1], A.acc, A.dt, A.tgt); memcpy(o, v, 8); } },
    { "add_occluder", [](camera *c, unsigned char *) { cpp_camera_add_occluder(c, &A.va, A.idx, A.start, A.h); },
      [](camera *c, unsigned char *) { rs_camera_add_occluder(c, &A.va, A.idx, A.start, A.h); } },
    { "find_occluders", [](camera *c, unsigned char *o) { vector3 a = A.va, b = A.vb; o[0] = cpp_camera_find_occluders(c, &a, &b, A.h); },
      [](camera *c, unsigned char *o) { vector3 a = A.va, b = A.vb; o[0] = rs_camera_find_occluders(c, &a, &b, A.h); } },
    { "smooth_height", [](camera *c, unsigned char *) { cpp_camera_smooth_height(c, A.h); },
      [](camera *c, unsigned char *) { rs_camera_smooth_height(c, A.h); } },
    T0(auto_view_update),
    { "get_state", [](camera *c, unsigned char *o) { cpp_camera_get_state(c, (uint *)o); },
      [](camera *c, unsigned char *o) { rs_camera_get_state(c, (uint *)o); } },
    { "set_state", [](camera *c, unsigned char *) { cpp_camera_set_state(c, A.st); },
      [](camera *c, unsigned char *) { rs_camera_set_state(c, A.st); } },
    T0(view_high),
    T0(view_low),
    { "level_reset", [](camera *, unsigned char *) { cpp_camera_level_reset_c(); }, [](camera *, unsigned char *) { rs_camera_level_reset(); } },
    { "leave_level", [](camera *, unsigned char *) { cpp_camera_leave_level_c(); }, [](camera *, unsigned char *) { rs_camera_leave_level(); } },
    T0(update_target_pos),
    { "snap_to_target", [](camera *c, unsigned char *) { cpp_camera_snap_to_target(c, A.b1, A.b2); },
      [](camera *c, unsigned char *) { rs_camera_snap_to_target(c, A.b1, A.b2); } },
    T0(reset_default),
    { "set_height", [](camera *c, unsigned char *) { cpp_camera_set_height(c, A.h); }, [](camera *c, unsigned char *) { rs_camera_set_height(c, A.h); } },
    { "set_target", [](camera *c, unsigned char *) { cpp_camera_set_target(c, A.ch); }, [](camera *c, unsigned char *) { rs_camera_set_target(c, A.ch); } },
    T0(copy_follow_view),
    { "set_input", [](camera *c, unsigned char *) { cpp_camera_set_input(c, A.f[0], A.f[1], A.f[2]); },
      [](camera *c, unsigned char *) { rs_camera_set_input(c, A.f[0], A.f[1], A.f[2]); } },
    T0(free_look_update),
    { "start_sequence", [](camera *c, unsigned char *) { cpp_camera_start_sequence(c, A.b1 ? &shot : NULL); },
      [](camera *c, unsigned char *) { rs_camera_start_sequence(c, A.b1 ? &shot : NULL); } },
    { "cut_to_view_stub", [](camera *c, unsigned char *) { cpp_camera_cut_to_view_stub(c, &A.va, &A.mo, 1, 2, 3); },
      [](camera *c, unsigned char *) { rs_camera_cut_to_view_stub(c, &A.va, &A.mo, 1, 2, 3); } },
    T0(update_sequence),
    { "enemy_near_leader", [](camera *c, unsigned char *o) { o[0] = cpp_camera_enemy_near_leader(c); },
      [](camera *c, unsigned char *o) { o[0] = rs_camera_enemy_near_leader(c); } },
    { "set_follow_flags", [](camera *c, unsigned char *) { cpp_camera_set_follow_flags(c, A.b1, A.b2); },
      [](camera *c, unsigned char *) { rs_camera_set_follow_flags(c, A.b1, A.b2); } },
    T0(resume_follow),
    T0(push_state),
    T0(pop_state),
    { "end_sequence", [](camera *c, unsigned char *) { cpp_camera_end_sequence(c, A.b1); },
      [](camera *c, unsigned char *) { rs_camera_end_sequence(c, A.b1); } },
    { "set_view_params", [](camera *c, unsigned char *) { cpp_camera_set_view_params(c, A.f[0], A.f[1], A.f[2], A.f[3], A.f[4]); },
      [](camera *c, unsigned char *) { rs_camera_set_view_params(c, A.f[0], A.f[1], A.f[2], A.f[3], A.f[4]); } },
    { "set_default_view_params", [](camera *c, unsigned char *) { cpp_camera_set_default_view_params(c, A.f[0], A.f[1], A.f[2], A.f[3], A.f[4]); },
      [](camera *c, unsigned char *) { rs_camera_set_default_view_params(c, A.f[0], A.f[1], A.f[2], A.f[3], A.f[4]); } },
    T0(sync_yaw_to_target),
    { "set_mode", [](camera *c, unsigned char *) { cpp_camera_set_mode(c, A.m); }, [](camera *c, unsigned char *) { rs_camera_set_mode(c, A.m); } },
    { "cycle_mode", [](camera *c, unsigned char *o) { o[0] = cpp_camera_cycle_mode(c); },
      [](camera *c, unsigned char *o) { o[0] = rs_camera_cycle_mode(c); } },
    { "set_sequence_transform", [](camera *c, unsigned char *) { cpp_camera_set_sequence_transform(c, A.b1 ? &A.va : NULL, &A.mo); },
      [](camera *c, unsigned char *) { rs_camera_set_sequence_transform(c, A.b1 ? &A.va : NULL, &A.mo); } },
};
enum { NT = sizeof tests / sizeof tests[0] };

#ifdef CHECK_WRAPPER
// The public names through the check wrapper (modern/rust_camera.cpp with RUST_CAMERA_CHECK): a random sequence of
// calls per case on game_camera; every outermost call runs both sides, and any difference is logged by the glue.
int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 20000;
    rng = argc > 2 ? strtoull(argv[2], NULL, 10) * 0x9e3779b97f4a7c15ull + 1 : 1;
    camera *c = &game_camera;
    rust_camera_frame();   // starts the counters (the first call only logs the mode line)
    for (long k = 0; k < cases; k++) {
        make_world();
        make_case(c);
        g_hits_left = (int)(rnd() % 6);
        for (int n = 0; n < 6; n++) {
            vector3 a = vrand(20), b = vrand(20);
            uint st[9];
            float v = frange(-10, 10), vel = frange(-5, 5);
            switch (rnd() % 16) {
            case 0: case 1: case 2: if (c->target) c->frame(); break;
            case 3: c->set_mode((int)(rnd() % 7) - 1); break;
            case 4: c->set_target(CH(rnd() % NCH)); break;
            case 5: c->snap_to_target(rnd() % 2, rnd() % 2); break;
            case 6: if (!(c->flags & CAMF_SEQUENCE)) { shot.state = 0; c->start_sequence(&shot); } break;
            case 7: c->update_sequence(); break;
            case 8: c->end_sequence(rnd() % 2); break;
            case 9: c->cycle_mode(); break;
            case 10: c->get_state(st); c->compute_eye_pos(); break;
            case 11: camera_approach_value(&v, &vel, frange(-50, 50), frange(0, 0.3f), frange(-10, 10)); break;
            case 12: c->find_occluders(&a, &b, 0.0f); break;
            case 13: c->free_look_update(); break;
            case 14: if (rnd() % 2) camera_level_reset(); else camera_leave_level(); break;
            case 15: c->set_follow_flags(rnd() % 2, rnd() % 2); c->resume_follow(); break;
            }
        }
    }
    printf("camera check-wrapper test: %llu difference lines (%ld cases, seed %s)\n", g_differs, cases, argc > 2 ? argv[2] : "1");
    return g_differs ? 1 : 0;
}
#else
int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    rng = argc > 2 ? strtoull(argv[2], NULL, 10) * 0x9e3779b97f4a7c15ull + 1 : 1;
    static unsigned long long diffs[NT + 1], calls[NT + 1];
    static world w0, wc, wr;
    unsigned long long total = 0, ndiff = 0, frame_diffs = 0;
    camera *c = &game_camera;
    for (long k = 0; k < cases; k++) {
        make_world();
        make_case(c);
        A.h = frange(-5, 5);
        for (int i = 0; i < 5; i++)
            A.f[i] = frange(-3, 10);
        A.m = (int)(rnd() % 7) - 1;
        A.idx = (int)(rnd() % 40);
        A.start = (int)(rnd() % 5);
        A.b1 = rnd() % 2;
        A.b2 = rnd() % 2;
        A.va = vrand(20);
        A.vb = vrand(20);
        A.mo = mrand();
        state_rand(A.st);
        A.ch = rnd() % 8 ? CH(rnd() % NCH) : (Character *)c->target;
        A.val = frange(-10, 10);
        A.vel = frange(-5, 5);
        A.acc = frange(-50, 50);
        A.dt = frange(0, 0.3f);
        A.tgt = rnd() % 8 ? frange(-10, 10) : A.val;
        camera_num_occluders = (int)(rnd() % 34);
        if (camera_num_occluders > 32)
            camera_num_occluders = 32;
        for (int i = 0; i < 32; i++)
            camera_occluders[i] = (int)(rnd() % 40);
        camera_occluders_unk = rnd() % 8 == 0;
        g_hits_left = (int)(rnd() % 6);
        w_save(&w0, c);
        for (int t = 0; t <= NT; t++) {
            // t == NT: camera::frame, which needs a target (it reads it without a test, as the original)
            if (t == NT && !c->target)
                continue;
            w_load(&w0, c);
            memset(wc.out, 0, sizeof wc.out);
            if (t < NT)
                tests[t].cpp(c, wc.out);
            else
                cpp_camera_frame(c);
            unsigned char o[64];
            memcpy(o, wc.out, 64);
            w_save(&wc, c);
            memcpy(wc.out, o, 64);
            w_load(&w0, c);
            memset(wr.out, 0, sizeof wr.out);
            if (t < NT)
                tests[t].rs(c, wr.out);
            else
                rs_camera_frame(c);
            memcpy(o, wr.out, 64);
            w_save(&wr, c);
            memcpy(wr.out, o, 64);
            calls[t]++;
            total++;
            long d = w_diff(&wr, &wc);
            if (d >= 0) {
                diffs[t]++;
                ndiff++;
                if (diffs[t] <= 5) {
                    uint32_t x, y;
                    memcpy(&x, (unsigned char *)&wr + d, 4);
                    memcpy(&y, (unsigned char *)&wc + d, 4);
                    printf("DIFF %s case %ld: world +0x%lx (camera +0x%lx): Rust %08x C++ %08x\n", t < NT ? tests[t].name : "frame", k,
                           d, d, x, y);
                }
                if (t == NT)
                    frame_diffs++;
            }
        }
    }
    printf("camera difftest: %llu differences in %llu compared calls (%ld cases, seed %s)\n", ndiff, total, cases, argc > 2 ? argv[2] : "1");
    for (int t = 0; t <= NT; t++)
        if (diffs[t] || !calls[t])
            printf("  %s: %llu / %llu\n", t < NT ? tests[t].name : "frame", diffs[t], calls[t]);
    return ndiff ? 1 : 0;
}
#endif
