// The trace test of tools/rust-ls_world-difftest.mjs (Rust port round 6, 2026-12-16; src/rust/notes/ls_world.md): every
// one of the module's 51 functions, C++ (cpp_*, the seven units under RUST_LS_WORLD) against Rust (rs_ls_world_*), on
// mocks of every game function they call. Each mock logs its call with its arguments (floats in hex) and answers from a
// seeded generator, so both sides see the same world as long as they make the same calls. Per case: a random start
// state (the units' globals, the level names, the boss fields, the party, the navpoint table, the console flags, the
// rand state), then one function on the C++, the state put back, the same function on the Rust with the same seed;
// the call logs, the return values and the end states must be equal. A tenth of the cases instead call one of the nine
// compared entries by its public name, through the glue's check wrapper (compiled with RUST_LS_WORLD_CHECK), whose
// own comparison totals are reported. The C++ bodies reach the compared entries through the same wrapper, so they are
// compared there on the way; the mocks neither log nor draw while the Rust side of such a comparison runs, and the
// world generator is put back before its C++ side (the glue's phase hook).
//
// Not compared: printf output (the "Korel active." / "loading ..." lines; both sides print to stdout).
// Not original code; no game files.
//
//   tracetest.exe CASES SEED
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdarg.h>
#include <string.h>
#include <string>
#include <algorithm>
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/localize/localize.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/ai/ai.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/unnamed_serpent_0x495290.h"
#include "engine/ai/unnamed_phoenix_0x497ac0.h"
#include "engine/rendering/levelrender.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/level_info.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "engine/rust/ls_world_rust.h"

// The units' globals.
extern bool Random_encounters_enabled;
extern navpoint ls_worldmap1_start;
extern GameTimer ls_worldmap1_encounter_timer;
extern bool ls_rand_forest01_serpent_intro_done, ls_rand_forest01_serpent_killed_done, ls_rand_forest01_exit_pending;
extern bool ls_rand_hills01_phoenix_intro_done, ls_rand_hills01_phoenix_killed_done, ls_rand_hills01_found_khosani;
extern bool ls_rand_forestnite1_ghost_intro_done, ls_rand_forestnite1_ghost_killed_done;
extern bool ls_khosanilab2_pyrulstart_done, ls_khosanilab2_trapped_pyrul_done;

extern "C" void rs_ls_world_check_totals(unsigned long long *checks, unsigned long long *diffs);
extern "C" void rs_ls_world_check_function(int f, unsigned long long *checks, unsigned long long *diffs);
extern void (*ls_world_check_phase_hook)(int phase);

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
static unsigned long long rng, rng_saved;
static int phase;   // the glue's comparison phase: 1 = its Rust side runs (no log), 2 = its C++ side
static void phase_hook(int p)
{
    if (p == 1)
        rng_saved = rng;
    else if (p == 2)
        rng = rng_saved;
    phase = p;
}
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
    if (phase == 1)
        return;
    char buf[300];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(buf, sizeof buf, fmt, ap);
    va_end(ap);
    trace += buf;
    trace += '\n';
}
static const char *s(const char *p) { return p ? p : "(null)"; }

// The party: three fake characters in raw storage (their constructors are not linked).
alignas(16) static unsigned char char_store[3][sizeof(Character)];
static Character *chars(int i) { return (Character *)char_store[i]; }
static int char_id(const void *p)
{
    for (int i = 0; i < 3; i++)
        if ((const unsigned char *)p >= char_store[i] && (const unsigned char *)p < char_store[i] + sizeof(Character))
            return i;
    return p == &living_list ? 9 : -1;
}

// ---- The mocks (every game function the units and the glue call) ----------------------------------------------------

int savegame::get_flag(int level, const char *name) { int v = rnd() % 3 == 0; logf("get_flag %d %s -> %d", level, name, v); return v; }
void savegame::set_flag(int level, const char *name, bool value) { logf("set_flag %d %s %d", level, name, value); }
int savegame::get_int(int level, const char *name) { int v = (int)(rnd() % 7) - 1; logf("get_int %d %s -> %d", level, name, v); return v; }
void savegame::set_int(int level, const char *name, int value) { logf("set_int %d %s %d", level, name, value); }
float savegame::get_float(int level, const char *name) { float v = (float)(int)(rnd() % 20001 - 10000) / 7.0f; logf("get_float %d %s -> %a", level, name, v); return v; }
void savegame::set_float(int level, const char *name, float value) { logf("set_float %d %s %a", level, name, value); }
int game_stage_get() { int v = rnd() % 23; logf("game_stage_get -> %d", v); return v; }
void game_stage_set(int stage) { logf("game_stage_set %d", stage); }
void level_trigger_set_exit(const char *name, const char *script) { logf("trigger_exit %s %s", name, s(script)); }
void level_trigger_set_script_use(const char *name, const char *script) { logf("trigger_use %s %s", name, s(script)); }
void lobjs_hide_by_prefix(const char *prefix) { logf("lobjs_hide %s", prefix); }
int music_find_by_name(const char *name) { int v = rnd() % 9; logf("music_find_by_name %s -> %d", name, v); return v; }
void music_play(int index, bool loop) { logf("music_play %d %d", index, loop); }
void GameTimer::SetTimeout(int ms) { logf("timer_set %d %d", this == &ls_worldmap1_encounter_timer, ms); value = ms; }
bool GameTimer::elapsed() { bool v = rnd() % 4 != 0; logf("timer_elapsed %d -> %d", this == &ls_worldmap1_encounter_timer, v); return v; }
void Character::set_speed_scale(float speed, bool now) { logf("set_speed_scale char %d %a %d", char_id(this), speed, now); }
void Character::set_ai_active(int on) { logf("set_ai_active char %d %d", char_id(this), on); }
float Character::get_698() { float v = rnd() % 4 == 0 ? 0.0f : 1.5f; logf("get_698 char %d -> %a", char_id(this), v); return v; }
void matrix::extract_angles(float *p, float *b, float *h) const
{
    *p = (float)(rnd() % 100) / 10.0f;
    *b = (float)(rnd() % 100) / 11.0f;
    *h = (float)(int)(rnd() % 1000 - 500) / 13.0f;
    logf("extract_angles char %d -> %a %a %a", char_id(this), *p, *b, *h);
}
float frand() { float v = rand() * (1.0f / 32768.0f); logf("frand -> %a", v); return v; }
bool Ai_paused;
void hud_show_message(const char *text) { logf("hud_show_message %s", s(text)); }
void gameseq_set_state(int state) { logf("gameseq_set_state %d", state); }
int party_count_item_by_name(const char *name) { int v = rnd() % 4 ? 1 : 0; logf("count_item %s -> %d", name, v); return v; }
void script_npc_set_disabled(const char *name, bool disabled) { logf("npc_set_disabled %s %d", name, disabled); }
void script_play_cutscene(const char *name, void (*done)()) { logf("play_cutscene %s %d", name, done != NULL); }
void door_apply_saved_state(const char *name, bool open) { logf("door %s %d", name, open); }
void script_npc_talk(const char *name) { logf("npc_talk %s", name); }
bool script_npc_near_player(const char *name, float dist) { bool v = coin(); logf("npc_near_player %s %a -> %d", name, dist, v); return v; }
bool script_check_navpoint(int index, const char *nav, float dist) { bool v = coin(); logf("check_navpoint %d %s %a -> %d", index, nav, dist, v); return v; }
int script_object_find(const char *name) { int v = (int)(rnd() % 5) - 1; logf("object_find %s -> %d", name, v); return v; }
bool script_player_near_navpoint(const char *nav, float dist) { bool v = coin(); logf("near %s %a -> %d", nav, dist, v); return v; }
bool script_npc_is_dead(const char *name) { bool v = coin(); logf("npc_is_dead %s -> %d", name, v); return v; }
void script_npc_drop_loot(const char *name) { logf("npc_drop_loot %s", name); }
void script_npc_goto_label(const char *name, int label) { logf("npc_goto_label %s %d", name, label); }
bool conversation_controller::is_idle() { bool v = coin(); logf("conv_is_idle -> %d", v); return v; }
int conversation::set_topic_available(const char *speaker, const char *topic, bool available)
{
    logf("topic %s %s %d", speaker, topic, available);
    return 0;
}
static Character *serpent_rider_now;
Character *serpent_get_rider() { Character *v = serpent_rider_now; logf("serpent_get_rider -> %d", char_id(v)); return v; }
Character *phoenix_find_rider() { Character *v = chars(rnd() % 3); logf("phoenix_find_rider -> %d", char_id(v)); return v; }
Character *ghost_find_rider() { Character *v = chars(rnd() % 3); logf("ghost_find_rider -> %d", char_id(v)); return v; }
void ghost_minions_deactivate() { logf("ghost_minions_deactivate"); }
void process_command(int arg_types) { logf("process_command %d", arg_types); }
void print_to_console(const char *text, int flags) { logf("print_to_console [%s] %d", text, flags); }

// ---- The state compared and restored --------------------------------------------------------------------------------

struct world_state {
    bool b[11];
    navpoint start;
    int timer;
    char names[3][32];
    navpoint *starts[4];
    int entry, music, gflags;
    bool event_active;
    int boss[11];
    unsigned flags[3];
    char strbuf[200];
    repro_rand_state rnd;
};
static bool *const unit_bools[11] = {
    &Random_encounters_enabled, &ls_rand_forest01_serpent_intro_done, &ls_rand_forest01_serpent_killed_done,
    &ls_rand_forest01_exit_pending, &ls_rand_hills01_phoenix_intro_done, &ls_rand_hills01_phoenix_killed_done,
    &ls_rand_hills01_found_khosani, &ls_rand_forestnite1_ghost_intro_done, &ls_rand_forestnite1_ghost_killed_done,
    &ls_khosanilab2_pyrulstart_done, &ls_khosanilab2_trapped_pyrul_done,
};
static int boss_get(int f)
{
    switch (f) {
    case 0: return serpent_combat;
    case 1: return serpent_stage_trigger;
    case 2: return serpent_dismount_stage_reached;
    case 3: return phoenix_combat;
    case 4: return phoenix_stage_trigger;
    case 5: return phoenix_dismount_stage_reached;
    case 6: return (int)phoenix_flags;
    case 7: return ghost_combat_enabled;
    case 8: return ghost_dismount_done;
    case 9: return ghost_dismount_requested;
    case 10: return pyrul_combat_enabled;
    }
    return 0;
}
static void boss_set(int f, int v)
{
    switch (f) {
    case 0: serpent_combat = v; break;
    case 1: serpent_stage_trigger = v; break;
    case 2: serpent_dismount_stage_reached = v; break;
    case 3: phoenix_combat = v; break;
    case 4: phoenix_stage_trigger = v; break;
    case 5: phoenix_dismount_stage_reached = v; break;
    case 6: phoenix_flags = (unsigned)v; break;
    case 7: ghost_combat_enabled = v; break;
    case 8: ghost_dismount_done = v; break;
    case 9: ghost_dismount_requested = v; break;
    case 10: pyrul_combat_enabled = v; break;
    }
}
static void state_get(world_state *w)
{
    memset(w, 0, sizeof *w);
    for (int i = 0; i < 11; i++)
        w->b[i] = *unit_bools[i];
    w->start = ls_worldmap1_start;
    w->timer = ls_worldmap1_encounter_timer.value;
    memcpy(w->names[0], level_filename, 32);
    memcpy(w->names[1], level_script_name, 32);
    memcpy(w->names[2], level_prev_filename, 32);
    for (int i = 0; i < 4; i++)
        w->starts[i] = level_player_starts[i];
    w->entry = level_entry_point;
    w->music = level_music;
    w->gflags = game_flags;
    w->event_active = level_script_event_active;
    for (int i = 0; i < 11; i++)
        w->boss[i] = boss_get(i);
    for (int i = 0; i < 3; i++)
        w->flags[i] = chars(i)->flags;
    memcpy(w->strbuf, string_buffer, sizeof w->strbuf);
    repro_rand_get(&w->rnd);
}
static void state_set(const world_state *w)
{
    for (int i = 0; i < 11; i++)
        *unit_bools[i] = w->b[i];
    ls_worldmap1_start = w->start;
    ls_worldmap1_encounter_timer.value = w->timer;
    memcpy(level_filename, w->names[0], 32);
    memcpy(level_script_name, w->names[1], 32);
    memcpy(level_prev_filename, w->names[2], 32);
    for (int i = 0; i < 4; i++)
        level_player_starts[i] = w->starts[i];
    level_entry_point = w->entry;
    level_music = w->music;
    game_flags = w->gflags;
    level_script_event_active = w->event_active;
    for (int i = 0; i < 11; i++)
        boss_set(i, w->boss[i]);
    for (int i = 0; i < 3; i++)
        chars(i)->flags = w->flags[i];
    memcpy(string_buffer, w->strbuf, sizeof w->strbuf);
    repro_rand_set(&w->rnd);
}

// ---- The inputs ------------------------------------------------------------------------------------------------------

static const char *const level_names[] = {
    "worldmap1", "Rand-Forest01", "rand-hills01", "RAND-DESERT", "Rand-OreniaNite01", "rand-forest01_v2", "rand-forest01_v6",
    "rand-hills01_v2", "rand-forestnite1_v2", "rand-forestnite1", "khosanistrng", "khosanistrng_v2", "KHOSANISTRNG_V3",
    "khosanistrng_v4", "khosanistrng_v5", "khosanistrng_v6", "khosanistrng_v7", "Rand-IcelandNite01", "lenele1d", "",
};
static const char *const nav_names[] = {
    "$hills001", "$HILLS002", "$hills9", "$hilltop", "$forest01", "$Forest7", "$fores", "$grass3", "$GRASS", "$desert1",
    "$desertX", "$orenian2", "$ORENIAN", "$orenia", "$npc059", "$salstart",
};
static const char *const action_names[] = {
    "EnterTome", "entertome", "GotoKhosani", "Ulsadana", "LeadPlayer", "LeadPlayer2", "OpenLab2", "CheckItems",
    "checkmaps", "HideSaato", "HideAthodi", "HideElarh", "Hide", "",
};

// The 51 functions, as the counters' order (ls_world.rs C_*): name, C++, Rust, kind (0 void, 1 bool, 2 nearest,
// 3 action).
struct fn_row {
    const char *name;
    void *cpp, *rs;
    int kind;
};
#define V(n, c, r) { n, (void *)c, (void *)r, 0 }
static const fn_row fns[RS_LW_FUNCTIONS] = {
    V("wm_init", cpp_ls_worldmap1_init, rs_ls_world_worldmap1_init),
    V("wm_setup_lenele", cpp_ls_worldmap1_setup_lenele, rs_ls_world_worldmap1_setup_lenele),
    V("wm_setup_masad", cpp_ls_worldmap1_setup_masad, rs_ls_world_worldmap1_setup_masad),
    V("wm_setup_iona", cpp_ls_worldmap1_setup_iona, rs_ls_world_worldmap1_setup_iona),
    V("wm_setup_ikaemos", cpp_ls_worldmap1_setup_ikaemos, rs_ls_world_worldmap1_setup_ikaemos),
    V("wm_setup_khosani", cpp_ls_worldmap1_setup_khosani, rs_ls_world_worldmap1_setup_khosani),
    V("wm_setup_jadetemple", cpp_ls_worldmap1_setup_jadetemple, rs_ls_world_worldmap1_setup_jadetemple),
    V("wm_setup_wolong", cpp_ls_worldmap1_setup_wolong, rs_ls_world_worldmap1_setup_wolong),
    V("wm_setup_liangshan", cpp_ls_worldmap1_setup_liangshan, rs_ls_world_worldmap1_setup_liangshan),
    V("wm_frame", cpp_ls_worldmap1_frame, rs_ls_world_worldmap1_frame),
    { "wm_roll_encounter", (void *)cpp_ls_worldmap1_roll_encounter, (void *)rs_ls_world_worldmap1_roll_encounter, 1 },
    V("wm_pick_early", cpp_ls_worldmap1_pick_encounter_early, rs_ls_world_worldmap1_pick_encounter_early),
    { "wm_nearest_hills", (void *)cpp_ls_worldmap1_nearest_hills_nav, (void *)rs_ls_world_worldmap1_nearest_hills_nav, 2 },
    { "wm_nearest_forest", (void *)cpp_ls_worldmap1_nearest_forest_nav, (void *)rs_ls_world_worldmap1_nearest_forest_nav, 2 },
    { "wm_nearest_grass", (void *)cpp_ls_worldmap1_nearest_grass_nav, (void *)rs_ls_world_worldmap1_nearest_grass_nav, 2 },
    V("wm_pick_stage4", cpp_ls_worldmap1_pick_encounter_stage4, rs_ls_world_worldmap1_pick_encounter_stage4),
    V("wm_pick_stage9", cpp_ls_worldmap1_pick_encounter_stage9, rs_ls_world_worldmap1_pick_encounter_stage9),
    { "wm_nearest_desert", (void *)cpp_ls_worldmap1_nearest_desert_nav, (void *)rs_ls_world_worldmap1_nearest_desert_nav, 2 },
    { "wm_nearest_orenian", (void *)cpp_ls_worldmap1_nearest_orenian_nav, (void *)rs_ls_world_worldmap1_nearest_orenian_nav, 2 },
    V("wm_pick_stage15", cpp_ls_worldmap1_pick_encounter_stage15, rs_ls_world_worldmap1_pick_encounter_stage15),
    V("wm_leave", cpp_ls_worldmap1_leave, rs_ls_world_worldmap1_leave),
    V("cmd_iw", cpp_cmd_iw, rs_ls_world_cmd_iw),
    V("cmd_random_encounters", cpp_cmd_random_encounters, rs_ls_world_cmd_random_encounters),
    V("f01_init", cpp_ls_rand_forest01_init, rs_ls_world_rand_forest01_init),
    V("f01_frame", cpp_ls_rand_forest01_frame, rs_ls_world_rand_forest01_frame),
    V("f01_intro_cs_end", cpp_ls_rand_forest01_serpent_intro_cs_end, rs_ls_world_rand_forest01_serpent_intro_cs_end),
    V("f01_dismount_cs_end", cpp_ls_rand_forest01_serpent_dismount_cs_end, rs_ls_world_rand_forest01_serpent_dismount_cs_end),
    V("f01_escape_cs_end", cpp_ls_rand_forest01_serpent_escape_cs_end, rs_ls_world_rand_forest01_serpent_escape_cs_end),
    { "f01_action", (void *)cpp_ls_rand_forest01_action, (void *)rs_ls_world_rand_forest01_action, 3 },
    V("h01_init", cpp_ls_rand_hills01_init, rs_ls_world_rand_hills01_init),
    V("h01_frame", cpp_ls_rand_hills01_frame, rs_ls_world_rand_hills01_frame),
    V("h01_intro_cs_end", cpp_ls_rand_hills01_phoenix_intro_cs_end, rs_ls_world_rand_hills01_phoenix_intro_cs_end),
    V("h01_dismount_cs_end", cpp_ls_rand_hills01_phoenix_dismount_cs_end, rs_ls_world_rand_hills01_phoenix_dismount_cs_end),
    V("h01_escape_cs_end", cpp_ls_rand_hills01_phoenix_escape_cs_end, rs_ls_world_rand_hills01_phoenix_escape_cs_end),
    V("h01_goto_khosani", cpp_ls_rand_hills01_goto_khosanistrng, rs_ls_world_rand_hills01_goto_khosanistrng),
    { "h01_action", (void *)cpp_ls_rand_hills01_action, (void *)rs_ls_world_rand_hills01_action, 3 },
    V("fn1_init", cpp_ls_rand_forestnite1_init, rs_ls_world_rand_forestnite1_init),
    V("fn1_frame", cpp_ls_rand_forestnite1_frame, rs_ls_world_rand_forestnite1_frame),
    V("fn1_intro_cs_end", cpp_ls_rand_forestnite1_ghost_intro_cs_end, rs_ls_world_rand_forestnite1_ghost_intro_cs_end),
    V("fn1_dismount_cs_end", cpp_ls_rand_forestnite1_ghost_dismount_cs_end, rs_ls_world_rand_forestnite1_ghost_dismount_cs_end),
    V("fn1_escape_cs_end", cpp_ls_rand_forestnite1_ghost_escape_cs_end, rs_ls_world_rand_forestnite1_ghost_escape_cs_end),
    V("desert_init", cpp_ls_rand_desert_init, rs_ls_world_rand_desert_init),
    V("ks_init", cpp_ls_khosanistrng_init, rs_ls_world_khosanistrng_init),
    V("ks_frame", cpp_ls_khosanistrng_frame, rs_ls_world_khosanistrng_frame),
    V("ks_talked_to_portal", cpp_lsf_khosani_strng_talked_to_portal, rs_ls_world_khosanistrng_talked_to_portal),
    { "ks_action", (void *)cpp_ls_khosanistrng_action, (void *)rs_ls_world_khosanistrng_action, 3 },
    V("kl2_init", cpp_ls_khosanilab2_init, rs_ls_world_khosanilab2_init),
    V("kl2_frame", cpp_ls_khosanilab2_frame, rs_ls_world_khosanilab2_frame),
    V("kl2_pyrulstart", cpp_lsf_khosanilab2_flag_pyrulstart, rs_ls_world_khosanilab2_flag_pyrulstart),
    V("kl2_intro_cs_end", cpp_ls_khosanilab2_pyrul_intro_cs_end, rs_ls_world_khosanilab2_pyrul_intro_cs_end),
    V("kl2_death_cs_end", cpp_ls_khosanilab2_pyrul_death_cs_end, rs_ls_world_khosanilab2_pyrul_death_cs_end),
};
// The nine compared entries' public names (the glue's check wrapper), with their row.
struct pub_row {
    int row;
    void *fn;
    int kind;
};
static const pub_row pubs[9] = {
    { 10, (void *)(bool (*)())ls_worldmap1_roll_encounter, 1 },
    { 11, (void *)(void (*)())ls_worldmap1_pick_encounter_early, 0 },
    { 12, (void *)(navpoint * (*)(float *)) ls_worldmap1_nearest_hills_nav, 2 },
    { 13, (void *)(navpoint * (*)(float *)) ls_worldmap1_nearest_forest_nav, 2 },
    { 14, (void *)(navpoint * (*)(float *)) ls_worldmap1_nearest_grass_nav, 2 },
    { 15, (void *)(void (*)())ls_worldmap1_pick_encounter_stage4, 0 },
    { 16, (void *)(void (*)())ls_worldmap1_pick_encounter_stage9, 0 },
    { 17, (void *)(navpoint * (*)(float *)) ls_worldmap1_nearest_desert_nav, 2 },
    { 18, (void *)(navpoint * (*)(float *)) ls_worldmap1_nearest_orenian_nav, 2 },
};

struct result {
    long long r;
    float dist;
};
static result call(void *fn, int kind, dialogue_action *act)
{
    result out = { 0, -1.0f };
    switch (kind) {
    case 0: ((void (*)())fn)(); break;
    case 1: out.r = ((bool (*)())fn)(); break;
    case 2: out.r = (long long)((navpoint * (*)(float *)) fn)(&out.dist); break;
    case 3: ((void (*)(dialogue_action *))fn)(act); break;
    }
    return out;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 20000;
    unsigned long long seed = argc > 2 ? atol(argv[2]) : 1;
    ls_world_check_phase_hook = phase_hook;
    bool verbose = getenv("LS_WORLD_VERBOSE") != NULL;
    // dialogue_action.name is a 32-bit pointer in the 64-bit build (PTR32): the action names live below 4 GiB.
    char *low = (char *)VirtualAlloc((void *)0x20000000, 0x10000, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    if (!low) {
        printf("VirtualAlloc of the low page failed\n");
        return 2;
    }
    static char strings[1000][8];
    for (int i = 0; i < 1000; i++) {
        snprintf(strings[i], sizeof strings[i], "L%d", i);
        localize_strings[i] = strings[i];
    }
    living_list.live_next = chars(0);
    chars(0)->live_next = chars(1);
    chars(1)->live_next = chars(2);
    chars(2)->live_next = &living_list;
    unsigned long long diffs = 0, by_fn[RS_LW_FUNCTIONS] = { 0 }, cases_fn[RS_LW_FUNCTIONS] = { 0 }, calls = 0, pub_cases = 0;
    for (long n = 0; n < cases; n++) {
        rng = 0x9e3779b97f4a7c15ull * (seed * 1000003 + n) + 1;
        rnd();
        // a random start state
        for (int i = 0; i < 11; i++)
            *unit_bools[i] = coin();
        memset(&ls_worldmap1_start, 0, sizeof ls_worldmap1_start);
        ls_worldmap1_encounter_timer.value = (int)(rnd() % 1000);
        strcpy(level_filename, level_names[rnd() % (sizeof level_names / sizeof level_names[0])]);
        strcpy(level_script_name, level_names[rnd() % (sizeof level_names / sizeof level_names[0])]);
        strcpy(level_prev_filename, level_names[rnd() % (sizeof level_names / sizeof level_names[0])]);
        for (int i = 0; i < 4; i++)
            level_player_starts[i] = NULL;
        level_entry_point = (int)(rnd() % 4);
        cur_level_index = (int)(rnd() % 5) == 0 ? 4 : (int)(rnd() % 45);
        game_flags = (coin() ? GF_CUTSCENE : 0) | (coin() ? GF_CONVERSATION : 0);
        level_music = (int)(rnd() % 9);
        level_script_event_active = coin();
        for (int i = 0; i < 11; i++)
            boss_set(i, i == 6 ? (int)(rnd() & 0x1f) : (i == 2 || i == 5 || i == 9) ? (rnd() % 3 == 0) : coin());
        Ai_paused = rnd() % 5 == 0;
        for (int i = 0; i < 3; i++) {
            chars(i)->type = rnd() % 3 ? 7 : 3;
            chars(i)->flags = rnd() & 0xff;
            chars(i)->pos.x = (float)(int)(rnd() % 20000 - 10000) / 17.0f;
            chars(i)->pos.y = (float)(int)(rnd() % 400) / 13.0f;
            chars(i)->pos.z = (float)(int)(rnd() % 20000 - 10000) / 17.0f;
            chars(i)->layer = (int)(rnd() % 3);
            chars(i)->hp = rnd() % 3 ? 0.0f : 25.5f;
            chars(i)->walk_speed = (float)(rnd() % 100) / 9.0f;
            chars(i)->run_speed = (float)(rnd() % 100) / 7.0f;
        }
        cur_character = chars(rnd() % 3);
        serpent_rider_now = rnd() % 4 ? chars(rnd() % 3) : NULL;   // the same for every call of a case
        // the navpoint table: up to 14 random names, at least one of hills / forest / grass (else the stage 4
        // picker reads the name of a NULL navpoint, the original's fault)
        navpoint_count = 1 + (int)(rnd() % 14);
        for (int i = 0; i < navpoint_count; i++) {
            memset(&navpoints[i], 0, sizeof(navpoint));
            const char *nm = i == 0 ? nav_names[rnd() % 9] : nav_names[rnd() % (sizeof nav_names / sizeof nav_names[0])];
            if (i == 0 && !_strnicmp(nm, "$hilltop", 8))
                nm = "$hills001";
            if (i == 0 && !_strnicmp(nm, "$fores", 7) && strlen(nm) == 6)
                nm = "$forest01";
            strcpy(navpoints[i].name, nm);
            navpoints[i].pos.x = (float)(int)(rnd() % 20000 - 10000) / 19.0f;
            navpoints[i].pos.y = (float)(int)(rnd() % 400) / 11.0f;
            navpoints[i].pos.z = (float)(int)(rnd() % 20000 - 10000) / 19.0f;
        }
        calling_a_command_function = coin();
        doing_help_for_comand = rnd() % 3 == 0;
        checking_status_for_command = rnd() % 3 == 0;
        static const unsigned arg_types[] = { ARG_TRUE, ARG_FALSE, ARG_NONE, 0, ARG_TRUE | ARG_NONE, ARG_FALSE | ARG_NONE, 0x10 };
        arg_type = arg_types[rnd() % 7];
        repro_rand_state rs0 = { (unsigned)rnd(), 0, 0 };
        repro_rand_set(&rs0);
        // the action
        const char *an = action_names[rnd() % (sizeof action_names / sizeof action_names[0])];
        strcpy(low, an);
        alignas(8) unsigned char act_store[sizeof(dialogue_action)];
        memset(act_store, 0, sizeof act_store);
        dialogue_action *act = (dialogue_action *)act_store;
        act->name = low;
        // the function
        bool pub = rnd() % 10 == 0;
        int f = pub ? -1 : (int)(rnd() % RS_LW_FUNCTIONS);
        const pub_row *pr = pub ? &pubs[rnd() % 9] : NULL;
        if (verbose) {
            fprintf(stderr, "case %ld: %s%s\n", n, pub ? "wrapper " : "", pub ? fns[pr->row].name : fns[f].name);
            fflush(stderr);
        }
        unsigned long long world_seed = rng;
        world_state s0, s_cpp, s_rs;
        state_get(&s0);
        if (pub) {   // the check wrapper alone: it compares inside; it must return the C++ result
            trace.clear();
            phase = 0;
            call(pr->fn, pr->kind, act);
            pub_cases++;
            state_set(&s0);
            continue;
        }
        // the C++
        trace.clear();
        phase = 0;
        rng = world_seed;
        result r_cpp = call(fns[f].cpp, fns[f].kind, act);
        std::string t_cpp = trace;
        state_get(&s_cpp);
        // the Rust, from the same state and seed
        state_set(&s0);
        trace.clear();
        phase = 0;
        rng = world_seed;
        result r_rs = call(fns[f].rs, fns[f].kind, act);
        std::string t_rs = trace;
        state_get(&s_rs);
        cases_fn[f]++;
        calls += std::count(t_cpp.begin(), t_cpp.end(), '\n');
        bool same_state = !memcmp(&s_cpp, &s_rs, sizeof s_cpp);
        bool same_r = r_cpp.r == r_rs.r && !memcmp(&r_cpp.dist, &r_rs.dist, 4);
        if (t_cpp != t_rs || !same_state || !same_r) {
            diffs++;
            by_fn[f]++;
            if (diffs <= 5) {
                printf("case %ld (%s) differs:%s%s%s\n", n, fns[f].name, t_cpp != t_rs ? " calls" : "", same_state ? "" : " state",
                       same_r ? "" : " result");
                size_t a = 0, b = 0;
                while (a < t_cpp.size() || b < t_rs.size()) {   // the first differing call
                    size_t ea = t_cpp.find('\n', a), eb = t_rs.find('\n', b);
                    std::string la = a < t_cpp.size() ? t_cpp.substr(a, ea - a) : "(end)";
                    std::string lb = b < t_rs.size() ? t_rs.substr(b, eb - b) : "(end)";
                    if (la != lb) {
                        printf("  C++:  %s\n  Rust: %s\n", la.c_str(), lb.c_str());
                        break;
                    }
                    a = ea == std::string::npos ? t_cpp.size() : ea + 1;
                    b = eb == std::string::npos ? t_rs.size() : eb + 1;
                }
            }
        }
        state_set(&s_cpp);
    }
    unsigned long long checks, cdiffs;
    rs_ls_world_check_totals(&checks, &cdiffs);
    printf("ls_world trace test (%ld cases, seed %llu): %llu differences; %llu world calls logged (C++ side); %llu cases "
           "through the check wrapper; comparisons in the wrapper: %llu (%llu differences)\n",
           cases, seed, diffs, calls, pub_cases, checks, cdiffs);
    for (int i = 0; i < RS_LW_FUNCTIONS; i++) {
        unsigned long long c, d;
        rs_ls_world_check_function(i, &c, &d);
        printf("  %-22s %6llu cases %6llu differences", fns[i].name, cases_fn[i], by_fn[i]);
        if (c)
            printf("   (wrapper: %llu compared, %llu differences)", c, d);
        printf("\n");
    }
    return diffs || cdiffs ? 1 : 0;
}
