// The Rust port, round 1 (docs/future/rust-port.md, 2026-12-13): the glue of the module khosani_lab
// (game/level_script_khosani_lab.cpp, the level script of the Khosani laboratory) for tools/link-build.mjs --rust /
// --rust-check. Empty without RUST_KHOSANI_LAB. Not original code. Notes: src/rust/notes/khosani_lab.md.
//
// The public names defined here (the unit's own are cpp_<name> under RUST_KHOSANI_LAB, include/engine/rust/
// khosani_lab_rust.h):
// - the four level_script_table hooks ls_khosanilab_init / _frame / _leave / _use. --rust: the Rust export. Check
//   build: the C++ only. They spawn, open doors, start dialogue and cutscenes, so they must not run twice
//   (trace-only; their test is the frame-by-frame comparison of the --rust build against the plain build);
// - the puzzle's three entries, called by the hooks: ls_khosanilab_puzzle_build_grid (rebuilds the grid from the
//   flippers and traces the beam), ls_khosanilab_puzzle_idle_path, ls_khosanilab_puzzle_clear_paths. --rust: the
//   Rust. Check build: compared, the outermost call only (a depth guard):
//     1. the module's puzzle state is saved (S0): the grid, the path buffer and its length, the spline ids and count;
//     2. the C++ runs first, for real: its avoid_spline_create / _free calls (renamed kl_cpp_* in the unit) go to the
//        avoidance unit and are recorded (each create's description and returned id, each freed id); its end state
//        is kept (S_cpp);
//     3. S0 is written back and the Rust runs with its spline shims in replay mode: a create records the description
//        and returns the id the C++'s create of the same rank got (-1 past the C++'s count), a free only records.
//        So the avoidance unit sees each create and free once, and a full spline pool (-1) reaches both sides alike;
//     4. the Rust's creates, frees and end state are compared with the C++'s (byte for byte: the floats by bits;
//        the puzzle makes no NaN), then S_cpp is written back, so the game continues with exactly the C++ state.
//   The order (C++ first) differs from the earlier modules' (Rust first) only so that the spline ids come from the
//   real pool; the game still keeps only the C++'s effects. The puzzle calls no rand, so the CRT rand state needs no
//   saving here. The grid writes off the 8 x 5 grid that the original's choose_turn can make (counted on the Rust
//   side) are |= of the same bits on both sides, into memory outside S0, and the puzzle never reads them back.
// Differences go to experimental.log ("rust khosani_lab: <name> differs ..."; the first 10 per function, then every
// 1000th), with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
#ifdef RUST_KHOSANI_LAB

#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/localize/localize.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/ai/ai.h"
#include "engine/ai/boss_ai.h"
#include "engine/rendering/levelrender.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/script_internal.h"
#include "engine/rust/khosani_lab_rust.h"
#include "experimental/experimental.h"

// The unit's globals the glue touches (game/level_script_khosani_lab.cpp; no header, D1400).
extern int ls_khosanilab_puzzle_grid[8][5];
extern GameTimer ls_khosanilab_timer;
extern int ls_khosanilab_path_len;
extern avoid_spline_def ls_khosanilab_path;
extern int ls_khosanilab_path_splines[10];
extern int ls_khosanilab_path_spline_count;

// The Rust counters' order (src/rust/pathfinding/src/khosani_lab.rs, C_*).
static const char *const fn_names[RS_KL_FUNCTIONS] = {
    "puzzle_update", "flush_path", "clear_paths", "flood_connected", "cell_open", "cell_valid", "trace_beam",
    "turn_dirs", "reflect_dir", "corner_nn", "corner_np", "corner_pp", "choose_turn", "dir_to_side_bit",
    "emit_segment", "cell_to_world", "add_point", "idle_path", "init", "apply_lava_platforms", "frame", "room1_frame",
    "room1_killed", "room4_frame", "room4_check_done", "reset_runes", "room1_intro", "room2_intro", "room4_intro",
    "room5_intro", "room7_intro", "room8", "salamanka_fight", "salamanka_intro_cs_end", "salamanka_death_cs_end",
    "salamanka_trans1_cs_end", "salamanka_trans2_cs_end", "leave", "use", "pylon_use", "room2_doors", "puzzle_use",
    "build_grid", "set_flippers", "room7_doors",
};
enum { K_CLEAR_PATHS = 2, K_IDLE_PATH = 17, K_INIT = 18, K_FRAME = 20, K_LEAVE = 37, K_USE = 38, K_BUILD_GRID = 42 };
static unsigned long long cpp_calls[RS_KL_FUNCTIONS], fn_checks[RS_KL_FUNCTIONS], fn_diffs[RS_KL_FUNCTIONS];

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

#ifdef RUST_KHOSANI_LAB_CHECK
#define KL_REC_MAX 64
struct kl_rec_t {
    int creates, frees;
    avoid_spline_def defs[KL_REC_MAX];
    int ids[KL_REC_MAX];
    int freed[KL_REC_MAX];
};
static kl_rec_t rec_cpp, rec_rs;
static bool rec_cpp_on, replay_on;
static int kl_depth;
static void rec_create(kl_rec_t *r, const avoid_spline_def *def, int id)
{
    if (r->creates < KL_REC_MAX) {
        r->defs[r->creates] = *def;
        r->ids[r->creates] = id;
    }
    r->creates++;
}
static void rec_free(kl_rec_t *r, int index)
{
    if (r->frees < KL_REC_MAX)
        r->freed[r->frees] = index;
    r->frees++;
}
int kl_cpp_avoid_spline_create(avoid_spline_def *def)
{
    int id = avoid_spline_create(def);
    if (rec_cpp_on)
        rec_create(&rec_cpp, def, id);
    return id;
}
void kl_cpp_avoid_spline_free(int index)
{
    avoid_spline_free(index);
    if (rec_cpp_on)
        rec_free(&rec_cpp, index);
}
#endif

extern "C" int rs_cb_kl_avoid_spline_create(avoid_spline_def *def)
{
#ifdef RUST_KHOSANI_LAB_CHECK
    if (replay_on) {
        int k = rec_rs.creates;
        int id = k < rec_cpp.creates && k < KL_REC_MAX ? rec_cpp.ids[k] : -1;
        rec_create(&rec_rs, def, id);
        return id;
    }
#endif
    return avoid_spline_create(def);
}
extern "C" void rs_cb_kl_avoid_spline_free(int index)
{
#ifdef RUST_KHOSANI_LAB_CHECK
    if (replay_on) {
        rec_free(&rec_rs, index);
        return;
    }
#endif
    avoid_spline_free(index);
}

extern "C" int rs_cb_kl_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }
extern "C" void rs_cb_kl_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }
extern "C" int rs_cb_kl_music_find_by_name(const char *name) { return music_find_by_name(name); }
extern "C" void rs_cb_kl_music_play(int index, bool loop) { music_play(index, loop); }
extern "C" void rs_cb_kl_game_stage_set(int stage) { game_stage_set(stage); }
extern "C" void rs_cb_kl_door_apply_saved_state(const char *name, bool open) { door_apply_saved_state(name, open); }
extern "C" bool rs_cb_kl_door_is_open_by_name(const char *name, float fraction) { return door_is_open_by_name(name, fraction); }
extern "C" void rs_cb_kl_lobjs_show_by_prefix(const char *prefix) { lobjs_show_by_prefix(prefix); }
extern "C" void rs_cb_kl_lobjs_hide_by_prefix(const char *prefix) { lobjs_hide_by_prefix(prefix); }
extern "C" void rs_cb_kl_timer_invalidate() { ls_khosanilab_timer.invalidate(); }
extern "C" bool rs_cb_kl_timer_elapsed() { return ls_khosanilab_timer.elapsed(); }
extern "C" void rs_cb_kl_timer_set_timeout(int ms) { ls_khosanilab_timer.SetTimeout(ms); }
extern "C" void rs_cb_kl_npc_set_disabled(const char *name, bool disabled) { script_npc_set_disabled(name, disabled); }
extern "C" bool rs_cb_kl_npc_is_dead(const char *name) { return script_npc_is_dead(name); }
extern "C" void rs_cb_kl_npc_send_go(const char *name) { script_npc_send_go(name); }
extern "C" int rs_cb_kl_object_find(const char *name) { return script_object_find(name); }
extern "C" void rs_cb_kl_object_set_end_mode(int index, int mode) { script_objects[index].end_mode = mode; }
extern "C" void rs_cb_kl_object_say(int index, const char *text, float time) { script_object_say(index, text, time); }
extern "C" bool rs_cb_kl_player_near_navpoint(const char *name, float dist) { return script_player_near_navpoint(name, dist); }
extern "C" void rs_cb_kl_party_gain_xp(int xp) { script_party_gain_xp(xp); }
extern "C" void rs_cb_kl_party_acquire_item(const char *name, int count) { script_party_acquire_item(name, count); }
extern "C" int rs_cb_kl_party_count_item_by_name(const char *name) { return party_count_item_by_name(name); }
extern "C" void rs_cb_kl_play_cutscene(const char *name, void (*done)()) { script_play_cutscene(name, done); }
extern "C" void rs_cb_kl_hud_show_message(const char *text) { hud_show_message(text); }
// The Giant Salamanka's fields (khosani_lab.rs, SAL_*).
extern "C" bool rs_cb_kl_sal_get(int field)
{
    switch (field) {
    case 0: return giant_salamanka_combat_enabled;
    case 1: return giant_salamanka_stage2_reached;
    case 2: return giant_salamanka_stage2_ack;
    case 3: return giant_salamanka_stage3_reached;
    case 4: return giant_salamanka_stage3_ack;
    }
    return false;
}
extern "C" void rs_cb_kl_sal_set(int field, bool value)
{
    switch (field) {
    case 0: giant_salamanka_combat_enabled = value; break;
    case 1: giant_salamanka_stage2_reached = value; break;
    case 2: giant_salamanka_stage2_ack = value; break;
    case 3: giant_salamanka_stage3_reached = value; break;
    case 4: giant_salamanka_stage3_ack = value; break;
    }
}
extern "C" bool rs_cb_kl_navpoint_get_position(const char *name, vector3 *pos)
{
    matrix orient;
    return navpoint_get_position(name, pos, &orient);
}
extern "C" void rs_cb_kl_set_level_entry_point(int entry) { level_entry_point = entry; }
extern "C" void rs_cb_kl_level_find_player_starts() { level_find_player_starts(); }
extern "C" Character *rs_cb_kl_living_sentinel() { return &living_list; }
extern "C" Character *rs_cb_kl_living_next(Character *c) { return c->live_next; }
extern "C" int rs_cb_kl_character_type(Character *c) { return c->type; }
extern "C" void rs_cb_kl_character_pos(Character *c, vector3 *out) { *out = c->pos; }
extern "C" void rs_cb_kl_place_at_party_start(Character *c, int slot) { c->place_at_party_start(slot); }

// ---- The public names ------------------------------------------------------------------------------------------------

#ifndef RUST_KHOSANI_LAB_CHECK

void ls_khosanilab_init() { rs_ls_khosanilab_init(); }
void ls_khosanilab_frame() { rs_ls_khosanilab_frame(); }
void ls_khosanilab_leave() { rs_ls_khosanilab_leave(); }
char ls_khosanilab_use(const char *name) { return rs_ls_khosanilab_use(name); }
void ls_khosanilab_puzzle_idle_path() { rs_ls_khosanilab_puzzle_idle_path(); }
void ls_khosanilab_puzzle_clear_paths() { rs_ls_khosanilab_puzzle_clear_paths(); }
void ls_khosanilab_puzzle_build_grid() { rs_ls_khosanilab_puzzle_build_grid(); }

#else // RUST_KHOSANI_LAB_CHECK

// Trace-only: the C++ alone.
void ls_khosanilab_init() { cpp_calls[K_INIT]++; cpp_ls_khosanilab_init(); }
void ls_khosanilab_frame() { cpp_calls[K_FRAME]++; cpp_ls_khosanilab_frame(); }
void ls_khosanilab_leave() { cpp_calls[K_LEAVE]++; cpp_ls_khosanilab_leave(); }
char ls_khosanilab_use(const char *name) { cpp_calls[K_USE]++; return cpp_ls_khosanilab_use(name); }

struct kl_state {
    int grid[8][5];
    int path_len;
    avoid_spline_def path;
    int splines[10];
    int spline_count;
};
static void state_save(kl_state *s)
{
    memcpy(s->grid, ls_khosanilab_puzzle_grid, sizeof s->grid);
    s->path_len = ls_khosanilab_path_len;
    s->path = ls_khosanilab_path;
    memcpy(s->splines, ls_khosanilab_path_splines, sizeof s->splines);
    s->spline_count = ls_khosanilab_path_spline_count;
}
static void state_load(const kl_state *s)
{
    memcpy(ls_khosanilab_puzzle_grid, s->grid, sizeof s->grid);
    ls_khosanilab_path_len = s->path_len;
    ls_khosanilab_path = s->path;
    memcpy(ls_khosanilab_path_splines, s->splines, sizeof s->splines);
    ls_khosanilab_path_spline_count = s->spline_count;
}

// Appends " what" to the difference text when the two blocks differ.
static void diff_field(char *txt, size_t cap, int *n, const char *what, const void *a, const void *b, size_t size)
{
    if (memcmp(a, b, size) && *n < (int)cap - 40)
        *n += snprintf(txt + *n, cap - *n, " %s", what);
}

static void check_entry(int k, void (*cpp)(), void (*rs)())
{
    if (kl_depth) {   // a call made while a comparison runs: the C++ alone
        cpp_calls[k]++;
        cpp();
        return;
    }
    kl_depth++;
    kl_state s0, s_cpp, s_rs;
    state_save(&s0);
    memset(&rec_cpp, 0, sizeof rec_cpp);
    memset(&rec_rs, 0, sizeof rec_rs);
    // 1. the C++, for real (its spline calls recorded)
    rec_cpp_on = true;
    cpp_calls[k]++;
    cpp();
    rec_cpp_on = false;
    state_save(&s_cpp);
    // 2. the Rust from S0, its spline calls replayed against the C++'s
    state_load(&s0);
    replay_on = true;
    rs();
    replay_on = false;
    state_save(&s_rs);
    // 3. compare, then keep the C++ state
    state_load(&s_cpp);
    kl_depth--;
    fn_checks[k]++;
    char txt[512];
    int n = 0;
    diff_field(txt, sizeof txt, &n, "grid", s_rs.grid, s_cpp.grid, sizeof s_rs.grid);
    diff_field(txt, sizeof txt, &n, "path_len", &s_rs.path_len, &s_cpp.path_len, sizeof(int));
    diff_field(txt, sizeof txt, &n, "path", &s_rs.path, &s_cpp.path, sizeof(avoid_spline_def));
    diff_field(txt, sizeof txt, &n, "spline_count", &s_rs.spline_count, &s_cpp.spline_count, sizeof(int));
    diff_field(txt, sizeof txt, &n, "splines", s_rs.splines, s_cpp.splines, sizeof s_rs.splines);
    if (rec_rs.creates != rec_cpp.creates)
        n += snprintf(txt + n, sizeof txt - n, " creates %d/%d", rec_rs.creates, rec_cpp.creates);
    else
        for (int i = 0; i < rec_cpp.creates && i < KL_REC_MAX; i++)
            if (memcmp(&rec_rs.defs[i], &rec_cpp.defs[i], sizeof(avoid_spline_def))) {
                n += snprintf(txt + n, sizeof txt - n, " spline#%d", i);
                break;
            }
    if (rec_rs.frees != rec_cpp.frees)
        n += snprintf(txt + n, sizeof txt - n, " frees %d/%d", rec_rs.frees, rec_cpp.frees);
    else if (memcmp(rec_rs.freed, rec_cpp.freed, sizeof(int) * (rec_cpp.frees < KL_REC_MAX ? rec_cpp.frees : KL_REC_MAX)))
        n += snprintf(txt + n, sizeof txt - n, " freed ids");
    if (n) {
        fn_diffs[k]++;
        if (fn_diffs[k] <= 10 || fn_diffs[k] % 1000 == 0) {
            // the inputs: the open cells of the grid as the C++ left them (bit 0), row by row
            char cells[48];
            int m = 0;
            for (int x = 0; x < 8; x++) {
                for (int y = 0; y < 5; y++)
                    cells[m++] = (s_cpp.grid[x][y] & 1) ? '1' : '0';
                cells[m++] = x < 7 ? '/' : 0;
            }
            exp_log("rust khosani_lab: %s differs (#%llu of %llu compared calls):%s; open cells %s; S0 splines %d",
                    fn_names[k], fn_diffs[k], fn_checks[k], txt, cells, s0.spline_count);
        }
    }
}

void ls_khosanilab_puzzle_idle_path() { check_entry(K_IDLE_PATH, cpp_ls_khosanilab_puzzle_idle_path, rs_ls_khosanilab_puzzle_idle_path); }
void ls_khosanilab_puzzle_clear_paths() { check_entry(K_CLEAR_PATHS, cpp_ls_khosanilab_puzzle_clear_paths, rs_ls_khosanilab_puzzle_clear_paths); }
void ls_khosanilab_puzzle_build_grid() { check_entry(K_BUILD_GRID, cpp_ls_khosanilab_puzzle_build_grid, rs_ls_khosanilab_puzzle_build_grid); }

// For tools/rust-khosani_lab-difftest.mjs: the totals of the comparisons.
extern "C" void rs_kl_check_totals(unsigned long long *checks, unsigned long long *diffs)
{
    *checks = *diffs = 0;
    for (int f = 0; f < RS_KL_FUNCTIONS; f++) {
        *checks += fn_checks[f];
        *diffs += fn_diffs[f];
    }
}

#endif // RUST_KHOSANI_LAB_CHECK

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

#ifdef FIXED_BUILD
#include <windows.h>
static void rust_khosani_lab_report(const char *when)
{
#ifdef RUST_KHOSANI_LAB_CHECK
    const bool check = true;
#else
    const bool check = false;
#endif
    unsigned long long checks = 0, diffs = 0, rs = 0, cpp = 0;
    for (int f = 0; f < RS_KL_FUNCTIONS; f++) {
        checks += fn_checks[f];
        diffs += fn_diffs[f];
        rs += rs_khosani_lab_counters[f];
        cpp += cpp_calls[f];
    }
    const unsigned long long *ev = rs_khosani_lab_counters + RS_KL_FUNCTIONS;
    if (check)
        exp_log("rust khosani_lab: %s: %llu differences in %llu compared calls (build_grid, idle_path, clear_paths); %llu Rust "
                "calls, %llu C++ entry calls; Rust side events: grid writes off the grid %llu, spline slots past 10 %llu",
                when, diffs, checks, rs, cpp, ev[0], ev[1]);
    else
        exp_log("rust khosani_lab: %s: %llu Rust calls; events: grid writes off the grid %llu, spline slots past 10 %llu, "
                "board reads off the board %llu, flipper names without a number %llu, $badplace missing %llu",
                when, rs, ev[0], ev[1], ev[2], ev[3], ev[4]);
    for (int f0 = 0; f0 < RS_KL_FUNCTIONS; f0 += 8) {
        char line[768];
        int n = 0;
        for (int f = f0; f < RS_KL_FUNCTIONS && f < f0 + 8; f++)
            n += check ? snprintf(line + n, sizeof line - n, " %s %llu/%llu/%llu", fn_names[f], rs_khosani_lab_counters[f],
                                  cpp_calls[f], fn_diffs[f])
                       : snprintf(line + n, sizeof line - n, " %s %llu", fn_names[f], rs_khosani_lab_counters[f]);
        exp_log("rust khosani_lab: %s: per function (%s):%s", when, check ? "Rust calls/C++ entry calls/differences" : "Rust calls",
                line);
    }
    // NOT CALLED: no call on either side (in the check build the trace-only functions below the hooks never run in
    // Rust, and the C++ counts only the hooks and the three entries, so a hook that ran is not listed).
    char line[1024];
    int n = 0, k = 0;
    for (int f = 0; f < RS_KL_FUNCTIONS; f++)
        if (rs_khosani_lab_counters[f] == 0 && cpp_calls[f] == 0) {
            n += snprintf(line + n, sizeof line - n, "%s%s", k ? ", " : " ", fn_names[f]);
            k++;
        }
    if (k)
        exp_log("rust khosani_lab: %s: NOT CALLED (%d functions%s):%s", when, k,
                check ? "; in the check build the Rust runs only under the three compared entries" : "", line);
}
static void rust_khosani_lab_atexit() { rust_khosani_lab_report("at exit"); }

void rust_khosani_lab_frame()
{
    static DWORD last;
    static bool started;
    DWORD now = GetTickCount();
    if (!started) {
        started = true;
        last = now;
        atexit(rust_khosani_lab_atexit);
#ifdef RUST_KHOSANI_LAB_CHECK
        exp_log("rust khosani_lab: check mode (--rust-check): the Khosani laboratory's puzzle entries (build_grid, idle_path, "
                "clear_paths) run the C++ and the Rust and compare; the hooks (init, frame, leave, use) run the C++ only");
#else
        exp_log("rust khosani_lab: --rust: the Khosani laboratory's level script (45 functions) runs in Rust");
#endif
        return;
    }
    if (now - last >= 5000) {
        last = now;
        rust_khosani_lab_report("5 s");
    }
}
#else
void rust_khosani_lab_frame() {}
#endif // FIXED_BUILD

void rust_khosani_lab_level_loaded() {}

#endif // RUST_KHOSANI_LAB
