// The trace test of tools/rust-khosani_lab-difftest.mjs --trace (Rust port round 1, 2026-12-13): the trace-only
// functions of the Khosani laboratory's script (the hooks init / frame / leave / use and the four cutscene ends), C++
// (cpp_*, game/level_script_khosani_lab.cpp) against Rust (rs_*, module khosani_lab), on mocks of every game function
// they call. Each mock logs its call with its arguments and answers from a seeded generator, so both sides see the
// same world as long as they make the same calls. Per case: a random start state (the unit's globals, the boss
// fields, game_flags, the party), then one hook on the C++, the state put back, the same hook on the Rust with the
// same seed; the call logs and the end states must be equal. Not original code; no game files.
//
//   tracetest.exe CASES SEED
#include <stdio.h>
#include <stdlib.h>
#include <stdarg.h>
#include <string.h>
#include <string>
#include <algorithm>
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

// The unit's globals.
extern int ls_khosanilab_flipper_ids[10][7];
extern bool ls_khosanilab_ring_of_fire_done;
extern int ls_khosanilab_puzzle_grid[8][5];
extern GameTimer ls_khosanilab_timer;
extern int ls_khosanilab_path_len;
extern avoid_spline_def ls_khosanilab_path;
extern int ls_khosanilab_path_splines[10];
extern int ls_khosanilab_path_spline_count;
extern bool ls_khosanilab_salstart_done;
extern bool ls_khosanilab_flippers[10][7];

void cpp_ls_khosanilab_salamanka_intro_cs_end();
void cpp_ls_khosanilab_salamanka_death_cs_end();
void cpp_ls_khosanilab_salamanka_trans1_cs_end();
void cpp_ls_khosanilab_salamanka_trans2_cs_end();
extern "C" {
void rs_ls_khosanilab_salamanka_intro_cs_end();
void rs_ls_khosanilab_salamanka_death_cs_end();
void rs_ls_khosanilab_salamanka_trans1_cs_end();
void rs_ls_khosanilab_salamanka_trans2_cs_end();
void rs_kl_check_totals(unsigned long long *checks, unsigned long long *diffs);
}

static unsigned long long check_diff_lines;
void exp_log(const char *fmt, ...)
{
    if (++check_diff_lines > 20)
        return;
    va_list ap;
    va_start(ap, fmt);
    vprintf(fmt, ap);
    va_end(ap);
    printf("\n");
}

// ---- The world: a log and a seeded generator ------------------------------------------------------------------------

static std::string trace;
static unsigned long long rng;
static unsigned rnd()
{
    rng ^= rng << 13;
    rng ^= rng >> 7;
    rng ^= rng << 17;
    return (unsigned)(rng >> 11);
}
static bool coin() { return rnd() & 1; }
static void logf(const char *fmt, ...)
{
    char buf[256];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(buf, sizeof buf, fmt, ap);
    va_end(ap);
    trace += buf;
    trace += '\n';
}
static const char *s(const char *p) { return p ? p : "(null)"; }
static int spline_next;

// ---- The mocks (every game function the unit and the glue call) -----------------------------------------------------

int savegame::get_flag(int level, const char *name) { int v = coin(); logf("get_flag %d %s -> %d", level, name, v); return v; }
void savegame::set_flag(int level, const char *name, bool value) { logf("set_flag %d %s %d", level, name, value); }
int music_find_by_name(const char *name) { int v = rnd() % 9; logf("music_find_by_name %s -> %d", name, v); return v; }
void music_play(int index, bool loop) { logf("music_play %d %d", index, loop); }
void game_stage_set(int stage) { logf("game_stage_set %d", stage); }
void door_apply_saved_state(const char *name, bool open) { logf("door_apply_saved_state %s %d", name, open); }
bool door_is_open_by_name(const char *name, float fraction) { bool v = coin(); logf("door_is_open_by_name %s %a -> %d", name, fraction, v); return v; }
void lobjs_hide_by_prefix(const char *prefix) { logf("lobjs_hide %s", prefix); }
void lobjs_show_by_prefix(const char *prefix) { logf("lobjs_show %s", prefix); }
GameTimer::GameTimer() { value = 0; }
void GameTimer::invalidate() { logf("timer_invalidate %d", this == &ls_khosanilab_timer); }
bool GameTimer::elapsed() { bool v = coin(); logf("timer_elapsed %d -> %d", this == &ls_khosanilab_timer, v); return v; }
void GameTimer::SetTimeout(int ms) { logf("timer_set %d %d", this == &ls_khosanilab_timer, ms); }
void script_npc_set_disabled(const char *name, bool disabled) { logf("npc_set_disabled %s %d", name, disabled); }
bool script_npc_is_dead(const char *name) { bool v = rnd() % 4 != 0; logf("npc_is_dead %s -> %d", name, v); return v; }
void script_npc_send_go(const char *name) { logf("npc_send_go %s", name); }
int script_object_find(const char *name) { int v = rnd() % 4; logf("object_find %s -> %d", name, v); return v; }
void script_object_say(int index, const char *text, float time) { logf("object_say %d %s %a", index, s(text), time); }
bool script_player_near_navpoint(const char *navpoint, float dist) { bool v = coin(); logf("near %s %a -> %d", navpoint, dist, v); return v; }
void script_party_gain_xp(int xp) { logf("gain_xp %d", xp); }
void script_party_acquire_item(const char *name, int count) { logf("acquire_item %s %d", name, count); }
int party_count_item_by_name(const char *name) { int v = rnd() % 3; logf("count_item %s -> %d", name, v); return v; }
void script_play_cutscene(const char *name, void (*done)()) { logf("play_cutscene %s %d", name, done != NULL); }
void hud_show_message(const char *text) { logf("hud_show_message %s", s(text)); }
int avoid_spline_create(avoid_spline_def *def)
{
    std::string pts;
    char b[64];
    for (int i = 0; i < def->count && i < 8; i++) {
        snprintf(b, sizeof b, " %a,%a-%a,%a/%d,%d", def->p0[i].x, def->p0[i].y, def->p1[i].x, def->p1[i].y, def->cell_x[i], def->cell_y[i]);
        pts += b;
    }
    int v = spline_next++ % 22 - 1;   // -1 now and then: a full pool
    logf("avoid_spline_create %d%s -> %d", def->count, pts.c_str(), v);
    return v;
}
void avoid_spline_free(int index) { logf("avoid_spline_free %d", index); }
static vector3 badplace;
bool navpoint_get_position(const char *name, vector3 *pos, matrix *orient)
{
    bool v = rnd() % 8 != 0;
    if (v)
        *pos = badplace;
    logf("navpoint_get_position %s -> %d", name, v);
    return v;
}
void level_find_player_starts() { logf("level_find_player_starts entry %d", level_entry_point); }
// The party: three fake characters in raw storage (their constructors are not linked).
alignas(16) static unsigned char char_store[3][sizeof(Character)];
static Character *chars(int i) { return (Character *)char_store[i]; }
void Character::place_at_party_start(int slot) { logf("place_at_party_start char %d slot %d", (int)(((unsigned char *)this - char_store[0]) / sizeof(Character)), slot); }

// ---- The state compared and restored --------------------------------------------------------------------------------

struct world_state {
    bool flippers[10][7], ring, salstart;
    int grid[8][5], path_len, splines[10], spline_count;
    avoid_spline_def path;
    int music, entry, end_mode[4];
    bool event_active, sal[5];
};
static void state_get(world_state *w)
{
    memset(w, 0, sizeof *w);   // the padding too: the states compare with memcmp
    memcpy(w->flippers, ls_khosanilab_flippers, sizeof w->flippers);
    w->ring = ls_khosanilab_ring_of_fire_done;
    w->salstart = ls_khosanilab_salstart_done;
    memcpy(w->grid, ls_khosanilab_puzzle_grid, sizeof w->grid);
    w->path_len = ls_khosanilab_path_len;
    memcpy(w->splines, ls_khosanilab_path_splines, sizeof w->splines);
    w->spline_count = ls_khosanilab_path_spline_count;
    w->path = ls_khosanilab_path;
    w->music = level_music;
    w->entry = level_entry_point;
    for (int i = 0; i < 4; i++)
        w->end_mode[i] = script_objects[i].end_mode;
    w->event_active = level_script_event_active;
    w->sal[0] = giant_salamanka_combat_enabled;
    w->sal[1] = giant_salamanka_stage2_reached;
    w->sal[2] = giant_salamanka_stage2_ack;
    w->sal[3] = giant_salamanka_stage3_reached;
    w->sal[4] = giant_salamanka_stage3_ack;
}
static void state_set(const world_state *w)
{
    memcpy(ls_khosanilab_flippers, w->flippers, sizeof w->flippers);
    ls_khosanilab_ring_of_fire_done = w->ring;
    ls_khosanilab_salstart_done = w->salstart;
    memcpy(ls_khosanilab_puzzle_grid, w->grid, sizeof w->grid);
    ls_khosanilab_path_len = w->path_len;
    memcpy(ls_khosanilab_path_splines, w->splines, sizeof w->splines);
    ls_khosanilab_path_spline_count = w->spline_count;
    ls_khosanilab_path = w->path;
    level_music = w->music;
    level_entry_point = w->entry;
    for (int i = 0; i < 4; i++)
        script_objects[i].end_mode = w->end_mode[i];
    level_script_event_active = w->event_active;
    giant_salamanka_combat_enabled = w->sal[0];
    giant_salamanka_stage2_reached = w->sal[1];
    giant_salamanka_stage2_ack = w->sal[2];
    giant_salamanka_stage3_reached = w->sal[3];
    giant_salamanka_stage3_ack = w->sal[4];
}

static const char *const use_names[] = {
    "LeftPylonTrigger-01", "LeftPylonTrigger-02", "LeftPylonTrigger-03", "LeftPylonTrigger-04", "LeftPylonTrigger-05",
    "LeftPylonTrigger-06", "RightPylonTrigger-01", "RightPylonTrigger-02", "RightPylonTrigger-03",
    "RightPylonTrigger-04", "RightPylonTrigger-05", "RightPylonTrigger-06", "rightpylontrigger-06",
    "Lab-Rm7-Runenumber01", "Lab-Rm7-Runenumber02", "Lab-Rm7-Runenumber03", "Lab-Rm7-Runenumber04",
    "Lab-Rm7-Runenumber05", "Lab-Rm7-Runenumber06", "LAB-RM7-RUNENUMBER06", "Lab-Rm7-Runenumber0",
    "puzzle-flippers00", "PUZZLE-FLIPPERS07", "puzzle-flipperX", "puzzle-flippers", "puzzle-flippers 5",
    "puzzle-flippers-3", "puzzle-flippers123", "puzzle-flippersAB", "Puzzle-flippers09", "Gate-Room2", "",
};

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 20000;
    unsigned long long seed = argc > 2 ? atol(argv[2]) : 1;
    static char strings[1000][8];
    for (int i = 0; i < 1000; i++) {
        snprintf(strings[i], sizeof strings[i], "L%d", i);
        localize_strings[i] = strings[i];
    }
    cur_level_index = 14;
    // the living list: sentinel -> char 0 -> 1 -> 2 -> sentinel
    living_list.live_next = chars(0);
    chars(0)->live_next = chars(1);
    chars(1)->live_next = chars(2);
    chars(2)->live_next = &living_list;
    unsigned long long diffs = 0, by_hook[12] = {0}, calls = 0;
    const char *hook_names[12] = {"frame", "use", "init", "leave", "intro_cs_end", "death_cs_end", "trans1_cs_end",
                                  "trans2_cs_end", "use flipper", "", "", ""};
    for (long n = 0; n < cases; n++) {
        rng = 0x9e3779b97f4a7c15ull * (seed * 1000003 + n) + 1;
        rnd();
        // a random start state
        for (int i = 0; i < 10; i++)
            for (int j = 0; j < 7; j++)
                ls_khosanilab_flippers[i][j] = ls_khosanilab_flipper_ids[i][j] > 0 && coin();   // boards the game can make (others can loop for ever, notes)
        ls_khosanilab_ring_of_fire_done = coin();
        ls_khosanilab_salstart_done = coin();
        ls_khosanilab_path_len = rnd() % 8;
        ls_khosanilab_path_spline_count = rnd() % 4;
        for (int i = 0; i < 10; i++)
            ls_khosanilab_path_splines[i] = rnd() % 20;
        game_flags = coin() ? GF_CUTSCENE : 0;
        level_music = rnd() % 9;
        level_script_event_active = coin();
        giant_salamanka_combat_enabled = coin();
        giant_salamanka_stage2_reached = coin();
        giant_salamanka_stage2_ack = coin();
        giant_salamanka_stage3_reached = coin();
        giant_salamanka_stage3_ack = coin();
        badplace.x = (float)(rnd() % 20) - 10.0f;
        badplace.y = (float)(rnd() % 4);
        badplace.z = (float)(rnd() % 20) - 10.0f;
        for (int i = 0; i < 3; i++) {
            chars(i)->type = rnd() % 3 ? 7 : 3;
            chars(i)->pos.x = (float)(rnd() % 2000) / 100.0f - 10.0f;
            chars(i)->pos.y = (float)(rnd() % 400) / 100.0f;
            chars(i)->pos.z = (float)(rnd() % 2000) / 100.0f - 10.0f;
        }
        unsigned pick = rnd() % 100;
        int hook = pick < 45 ? 0 : pick < 65 ? 1 : pick < 80 ? 8 : pick < 86 ? 2 : pick < 92 ? 3 : 4 + (int)(pick % 4);
        char name[32];
        if (hook == 1)
            snprintf(name, sizeof name, "%s", use_names[rnd() % (sizeof use_names / sizeof use_names[0])]);
        else if (hook == 8)
            snprintf(name, sizeof name, "puzzle-flippers%02d", 1 + rnd() % 32);
        unsigned long long world_seed = rng;
        world_state s0, s_cpp, s_rs;
        state_get(&s0);
        // the C++
        trace.clear();
        spline_next = 0;
        rng = world_seed;
        char r_cpp = 0, r_rs = 0;
        switch (hook) {
        case 0: cpp_ls_khosanilab_frame(); break;
        case 1: case 8: r_cpp = cpp_ls_khosanilab_use(name); break;
        case 2: cpp_ls_khosanilab_init(); break;
        case 3: cpp_ls_khosanilab_leave(); break;
        case 4: cpp_ls_khosanilab_salamanka_intro_cs_end(); break;
        case 5: cpp_ls_khosanilab_salamanka_death_cs_end(); break;
        case 6: cpp_ls_khosanilab_salamanka_trans1_cs_end(); break;
        case 7: cpp_ls_khosanilab_salamanka_trans2_cs_end(); break;
        }
        std::string t_cpp = trace;
        state_get(&s_cpp);
        // the Rust, from the same state and seed
        state_set(&s0);
        trace.clear();
        spline_next = 0;
        rng = world_seed;
        switch (hook) {
        case 0: rs_ls_khosanilab_frame(); break;
        case 1: case 8: r_rs = rs_ls_khosanilab_use(name); break;
        case 2: rs_ls_khosanilab_init(); break;
        case 3: rs_ls_khosanilab_leave(); break;
        case 4: rs_ls_khosanilab_salamanka_intro_cs_end(); break;
        case 5: rs_ls_khosanilab_salamanka_death_cs_end(); break;
        case 6: rs_ls_khosanilab_salamanka_trans1_cs_end(); break;
        case 7: rs_ls_khosanilab_salamanka_trans2_cs_end(); break;
        }
        std::string t_rs = trace;
        state_get(&s_rs);
        by_hook[hook]++;
        calls += std::count(t_cpp.begin(), t_cpp.end(), '\n');
        bool same_state = !memcmp(&s_cpp, &s_rs, sizeof s_cpp);
        if (t_cpp != t_rs || !same_state || r_cpp != r_rs) {
            diffs++;
            if (diffs <= 5) {
                printf("case %ld (%s%s%s) differs:%s%s\n", n, hook_names[hook], hook == 1 || hook == 8 ? " " : "",
                       hook == 1 || hook == 8 ? name : "", t_cpp != t_rs ? " calls" : "", same_state ? "" : " state");
                size_t a = 0, b = 0;
                while (a < t_cpp.size() && b < t_rs.size()) {   // the first differing call
                    size_t ea = t_cpp.find('\n', a), eb = t_rs.find('\n', b);
                    std::string la = t_cpp.substr(a, ea - a), lb = t_rs.substr(b, eb - b);
                    if (la != lb) {
                        printf("  C++:  %s\n  Rust: %s\n", la.c_str(), lb.c_str());
                        break;
                    }
                    a = ea + 1;
                    b = eb + 1;
                }
            }
        }
        state_set(&s_cpp);
    }
    unsigned long long checks, cdiffs;
    rs_kl_check_totals(&checks, &cdiffs);
    printf("khosani_lab trace test (%ld cases, seed %llu): %llu differences; %llu world calls logged (C++ side); cases per hook:",
           cases, seed, diffs, calls);
    for (int h = 0; h < 9; h++)
        printf(" %s %llu", hook_names[h], by_hook[h]);
    printf("; puzzle entries compared on the way: %llu (%llu differences)\n", checks, cdiffs);
    return diffs || cdiffs ? 1 : 0;
}
