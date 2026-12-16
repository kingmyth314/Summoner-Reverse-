// The trace test of tools/rust-ls_iona-difftest.mjs (Rust port round 6, 2026-12-16; src/rust/notes/ls_iona.md): the
// level scripts of the module ls_iona (game/level_script_ionaext.cpp, _iona_ext2, _ikaemosu, _ikaemosl2, _ikaemosext,
// _ikaemosext2, _ikaemosbottomint, _catacombs, _sewers), C++ (cpp_* and the units' own names) against Rust
// (rs_ls_iona_*), on mocks of every game function they call. Not original code; no game files.
//
// The world: every mock logs its call with its arguments (strings by content, floats in hex) and answers from the
// case's world:
// - answers that depend only on the arguments and the case seed (npc dead, near a navpoint, item counts, music
//   indexes, level object indexes and their saved open state), each with a per-case bias, so the long conjunctions
//   (the four dagger slots, the ten closed king tombs) are reached;
// - state that the calls change: the save flags (a map; a flag never set reads its seeded initial value), the game
//   stage, the four timers;
// - a seeded stream for the rest (timers elapsed, the fade level, effect handles, whether a cutscene's continuation
//   runs at once, as with No_cutscenes).
// Per case: a random start state, one function on the C++, the state put back, the same function on the Rust from
// the same state and seed. The call logs, the returned values and the end states must be equal.
//
// Two builds of this file:
// - tracetest (RUST_LS_IONA): the hooks and cutscene ends as above. The two readers ls_catacombs_lobj_state and
//   ls_sewerboss_golems_dead are called by both sides through their public names, which forward to the Rust here;
// - checktest (RUST_LS_IONA_CHECK): the two readers through the real check wrapper of modern/rust_ls_iona.cpp
//   (Rust, then C++, compared), on random worlds; its differences are the wrapper's.
// Both take --mutant K (the Rust function with counter index K returns at once; the difftest's mutant build).
//
//   tracetest.exe CASES SEED [MUTANT]
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdarg.h>
#include <string.h>
#include <string>
#include <map>
#include <algorithm>
#include "vsdk/os/timestamp.h"
#include "vsdk/gr/gr.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/localize/localize.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/item_paging.h"
#include "engine/objects/living_entity.h"
#include "engine/ai/ai.h"
#include "engine/ai/boss_ai.h"
#include "engine/camera/camera.h"
#include "engine/effects/fx.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "levelscripts/script_internal.h"
#include "engine/rust/ls_iona_rust.h"

// The units' globals.
extern int ls_ionaext_cutscene_state;
extern bool ls_ionaext_go_up, ls_ionaext_go_down, ls_ionaext_go_home;
extern GameTimer ls_ionaext_elevator_timer;
extern GameTimer ls_ionaext02_timer;
extern bool ls_ionaext02_trapped_luminar_done, ls_ionaext02_luminar_intro_done;
extern bool ls_ikaemostopint_found_boss_done, ls_ikaemostopint_boss_killed_done, ls_ikaemostopint_joseph_spoke;
extern bool ls_ikaemosbottomint2_trapped_titus_done, ls_ikaemosbottomint2_titus_intro_done;
extern GameTimer ls_ikaemosbottomint2_timer;
extern bool ls_catacombs_carados_cutscene_done, ls_catacombs_boss_dead_done;
extern int ls_catacombs_ball1_fx, ls_catacombs_ball2_fx;
extern lobj *ls_catacombs_ball1_lobj, *ls_catacombs_ball2_lobj;
extern bool ls_sewerboss_golems_done;
extern GameTimer ls_sewerboss_music_timer;
extern int ls_sewerboss_avoid_spline, ls_sewer_arrival;

// The cutscene ends (the units' own names; not renamed).
void ls_ionaext_nar_iona_cs_end();
void ls_ionaext_rosl_intro_cs_end();
void ls_ionaext02_luminar_intro_cs_end();
void ls_ionaext02_luminar_death_cs_end();
void ls_ikaemos_pking_intro_cs_end();
void ls_ikaemosbottomint2_titus_intro_cs_end();
void ls_ikaemosbottomint2_titus_death_cs_end();
void ls_carados_intro_cs_end();
void ls_sewer_tb_intro_cs_end();

extern "C" {
void rs_ls_iona_check_totals(unsigned long long *checks, unsigned long long *diffs);
extern int rs_ls_iona_mutant;
}

static unsigned long long exp_lines;
void exp_log(const char *fmt, ...)
{
    if (++exp_lines > 20)
        return;
    va_list ap;
    va_start(ap, fmt);
    vprintf(fmt, ap);
    va_end(ap);
    printf("\n");
}

// ---- The world --------------------------------------------------------------------------------------------------------

static std::string trace;
static unsigned long long rng, seed_case;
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
    char buf[512];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(buf, sizeof buf, fmt, ap);
    va_end(ap);
    trace += buf;
    trace += '\n';
}
static const char *s(const char *p) { return p ? p : "(null)"; }
// A hash of the case seed, a tag and a string: the argument-only answers.
static unsigned hash(const char *tag, const char *str, unsigned extra = 0)
{
    unsigned long long h = 1469598103934665603ull ^ seed_case;
    for (const char *p = tag; *p; p++)
        h = (h ^ (unsigned char)*p) * 1099511628211ull;
    for (const char *p = str ? str : ""; *p; p++)
        h = (h ^ (unsigned char)*p) * 1099511628211ull;
    h = (h ^ extra) * 1099511628211ull;
    h ^= h >> 29;
    return (unsigned)(h % 1000);
}
// The per-case biases (per mille).
static unsigned p_flag, p_dead, p_near, p_item, p_open;
static bool crypt_mode;   // the king tombs E and F open, the other ten closed (the 2000 XP case of ls_catacombs_use)

static std::map<std::string, int> flags;   // "level/name" -> 0/1, set by set_flag
static int stage;
// The real game_stage_get (0x4d47b0) derives the stage from story flags, not from the last game_stage_set, so in half
// the cases the mock answers from the seeded stream (ls_sewer_init's stage 4, 6 and 8 branches follow a set).
static bool stage_stream;
static const char *timer_name(const GameTimer *t)
{
    return t == &ls_ionaext_elevator_timer ? "elevator" : t == &ls_ionaext02_timer ? "ionaext02"
         : t == &ls_ikaemosbottomint2_timer ? "ikbot2" : t == &ls_sewerboss_music_timer ? "sewerboss" : "other";
}

// The fakes: characters, players, level objects, effect objects, an item.
alignas(16) static unsigned char char_store[8][sizeof(Character)];
static Character *chars(int i) { return (Character *)char_store[i]; }
static int char_id(const void *c)
{
    for (int i = 0; i < 8; i++)
        if (c == char_store[i])
            return i;
    return -1;
}
alignas(16) static unsigned char player_store[3][sizeof(Player)];
static Player *players(int i) { return (Player *)player_store[i]; }
alignas(16) static unsigned char lobj_store[18][sizeof(lobj)];   // lobjs = &lobj_store[1]: index -1 is a slot too
static lobj *lobjs_at(int i) { return (lobj *)lobj_store[i + 1]; }
static int lobj_id(const void *l) { return (int)(((const unsigned char *)l - lobj_store[1]) / (long)sizeof(lobj)); }
static item_info rosalind_weapon;

// ---- The mocks (every game function the units and the glue call) -----------------------------------------------------

static std::string fkey(int level, const char *name) { return std::to_string(level) + "/" + s(name); }
int savegame::get_flag(int level, const char *name)
{
    std::string k = fkey(level, name);
    auto it = flags.find(k);
    int v = it != flags.end() ? it->second : hash("flag", k.c_str()) < p_flag;
    logf("get_flag %d %s -> %d", level, s(name), v);
    return v;
}
void savegame::set_flag(int level, const char *name, bool value)
{
    flags[fkey(level, name)] = value;
    logf("set_flag %d %s %d", level, s(name), value);
}
void savegame::two_stage_get(bool *open, bool *locked, lobj *obj)
{
    int id = lobj_id(obj);
    *open = crypt_mode && id >= 0 && id < 12 ? (id == 4 || id == 5) : hash("open", "", id) < p_open;
    *locked = hash("locked", "", lobj_id(obj)) < 500;
    logf("two_stage_get lobj %d -> %d %d", lobj_id(obj), *open, *locked);
}
int music_find_by_name(const char *name) { int v = hash("music", name) % 9; logf("music_find_by_name %s -> %d", s(name), v); return v; }
void music_play(int index, bool loop) { logf("music_play %d %d", index, loop); }
void music_stop(int fade_ms) { logf("music_stop %d", fade_ms); }
void game_stage_set(int st) { stage = st; logf("game_stage_set %d", st); }
int game_stage_get() { int v = stage_stream ? (int)(rnd() % 18) : stage; logf("game_stage_get -> %d", v); return v; }
void snow_start() { logf("snow_start"); }
void script_npc_set_disabled(const char *name, bool disabled) { logf("npc_set_disabled %s %d", s(name), disabled); }
void script_npc_goto_label(const char *name, int label) { logf("npc_goto_label %s %d", s(name), label); }
bool script_npc_near_player(const char *name, float dist) { bool v = hash("npcnear", name, (unsigned)dist) < p_near; logf("npc_near_player %s %a -> %d", s(name), dist, v); return v; }
bool script_npc_is_dead(const char *name) { bool v = hash("dead", name) < p_dead; logf("npc_is_dead %s -> %d", s(name), v); return v; }
void script_npc_drop_loot(const char *name) { logf("npc_drop_loot %s", s(name)); }
void script_npc_send_go(const char *name) { logf("npc_send_go %s", s(name)); }
void script_npc_talk(const char *name) { logf("npc_talk %s", s(name)); }
bool script_player_near_navpoint(const char *navpoint, float dist) { bool v = hash("near", navpoint, (unsigned)dist) < p_near; logf("near %s %a -> %d", s(navpoint), dist, v); return v; }
// The position the last navpoint_get_position wrote, NULL when it found nothing. A navpoint not found leaves the
// caller's pos unwritten (the real function too); the real cut_to_view_stub (0x479430) is empty and reads nothing, so
// the mock logs pos only when it was written.
static vector3 *last_nav_pos;
bool navpoint_get_position(const char *name, vector3 *pos, matrix *orient)
{
    bool v = rnd() % 4 != 0;
    last_nav_pos = NULL;
    if (v) {
        pos->x = (float)(rnd() % 100);
        pos->y = 1.5f;
        pos->z = -(float)(rnd() % 100);
        last_nav_pos = pos;
    }
    logf("navpoint_get_position %s -> %d", s(name), v);
    return v;
}
void camera::cut_to_view_stub(vector3 *pos, matrix3 *orient, float distance, float a, float b)
{
    if (pos == last_nav_pos)
        logf("cut_to_view %a %a %a %a %a", pos->x, pos->z, distance, a, b);
    else
        logf("cut_to_view (pos unwritten) %a %a %a", distance, a, b);
}
void camera::set_target(Character *c) { logf("camera_set_target char %d", char_id(c)); }
void camera::snap_to_target(bool update_target, bool full) { logf("camera_snap %d %d", update_target, full); }
void camera::set_mode(int mode) { logf("camera_set_mode %d", mode); }
void script_play_cutscene(const char *name, void (*done)())
{
    bool now = done && coin();
    logf("play_cutscene %s %d %d", s(name), done != NULL, now);
    if (now)
        done();   // as with No_cutscenes: the continuation at once
}
Character *party_member_join(const char *name, int level, bool leader, bool place_at_start, int char_index)
{
    logf("party_member_join %s %d %d %d %d", s(name), level, leader, place_at_start, char_index);
    return chars(3);
}
int item_page_in(int type, int slot, int unused) { logf("item_page_in %d %d %d", type, slot, unused); return 0; }
int conversation::set_topic_available(const char *speaker_name, const char *topic_name, bool available)
{
    logf("set_topic_available %s %s %d", s(speaker_name), s(topic_name), available);
    return 1;
}
void script_disable_player_input() { logf("disable_player_input"); }
void script_enable_player_input() { logf("enable_player_input"); }
GameTimer::GameTimer() { value = -1; }
void GameTimer::invalidate() { value = -1; logf("timer_invalidate %s", timer_name(this)); }
bool GameTimer::valid() { bool v = value != -1; logf("timer_valid %s -> %d", timer_name(this), v); return v; }
bool GameTimer::elapsed() { bool v = coin(); logf("timer_elapsed %s -> %d", timer_name(this), v); return v; }
void GameTimer::SetTimeout(int ms) { value = ms; logf("timer_set %s %d", timer_name(this), ms); }
void gr_fade_out(int ms) { logf("gr_fade_out %d", ms); }
void gr_fade_in(int ms) { logf("gr_fade_in %d", ms); }
float gr_get_fade_level() { float v = coin() ? 1.0f : 0.5f; logf("gr_get_fade_level -> %a", v); return v; }
void script_place_party_at_starts() { logf("place_party_at_starts entry %d", level_entry_point); }
int party_count_item_by_name(const char *name) { int v = hash("item", name) < p_item ? 0 : 1 + rnd() % 2; logf("count_item %s -> %d", s(name), v); return v; }
void script_party_member_say(const char *name, const char *text, float time) { logf("say %s %s %a", s(name), s(text), time); }
void script_party_gain_xp(int xp) { logf("gain_xp %d", xp); }
void door_apply_saved_state(const char *name, bool open) { logf("door %s %d", s(name), open); }
void level_trigger_set_script_use(const char *name, const char *script) { logf("trigger_script_use %s %s", s(name), s(script)); }
void level_trigger_set_exit(const char *name, const char *script) { logf("trigger_exit %s %s", s(name), s(script)); }
void level_trigger_set_script_use_by_refname(const char *ref_name) { logf("trigger_script_use_ref %s", s(ref_name)); }
void level_trigger_set_exit_by_refname(const char *ref_name) { logf("trigger_exit_ref %s", s(ref_name)); }
void level_trigger_trip(obj *o, int *out_id, int *out_index) { logf("trigger_trip char %d", char_id(o)); *out_id = 1; *out_index = 2; }
void hud_show_message(const char *text) { logf("hud_show_message %s", s(text)); }
int lobj_find_by_name(const char *name)
{
    // the twelve king tombs cry_kinga .. cry_kingm (no j) at 0 .. 11, the rest anywhere (-1 too)
    static const char tombs[] = "abcdefghiklm";
    const char *t = name && !strncmp(name, "cry_king", 8) && name[8] && !name[9] ? strchr(tombs, name[8]) : NULL;
    int v = t ? (int)(t - tombs) : (int)(hash("lobj", name) % 17) - 1;
    logf("lobj_find_by_name %s -> %d", s(name), v); return v; }
lobj *lobj_from_index(int index) { logf("lobj_from_index %d", index); return lobjs_at(index); }
int fx_create_world(const char *effect, bool flag) { int v = rnd() % 5 - 1; logf("fx_create_world %s %d -> %d", s(effect), flag, v); return v; }
obj *obj_from_handle(int handle) { logf("obj_from_handle %d", handle); return (obj *)chars(4 + (handle & 3)); }
Character *living_from_handle(int handle) { logf("living_from_handle %d", handle); return chars(handle & 7); }
int avoid_spline_create(avoid_spline_def *def)
{
    std::string pts;
    char b[96];
    for (int i = 0; i < def->count && i < 8; i++) {
        snprintf(b, sizeof b, " %a,%a-%a,%a/%d,%d", def->p0[i].x, def->p0[i].y, def->p1[i].x, def->p1[i].y, def->cell_x[i], def->cell_y[i]);
        pts += b;
    }
    int v = rnd() % 22 - 1;
    logf("avoid_spline_create %d%s -> %d", def->count, pts.c_str(), v);
    return v;
}
void avoid_spline_free(int index) { logf("avoid_spline_free %d", index); }
void empty_frame_hook_40acc0() { logf("empty_frame_hook"); }
void tentacle_beast_battle_update() { logf("tentacle_beast_battle_update"); }
void tentacle_begin_sink(tentacle_info *t, int ms) { logf("tentacle_begin_sink %d %d", (int)(t - tentacle_beast_tentacles), ms); }
void ai_state::go_idle() { logf("go_idle char %d", char_id((unsigned char *)this - offsetof(Character, ai))); }

// ---- The state compared and restored ----------------------------------------------------------------------------------

struct world_state {
    int cutscene_state;
    bool go_up, go_down, go_home;
    int t_elev, t_io2, t_ikb2, t_sb;
    bool io2_trapped, io2_intro, ikt_found, ikt_killed, ikt_spoke, ikb2_trapped, ikb2_intro;
    bool cat_carados, cat_boss, sb_golems;
    int fx1, fx2, l1, l2, spline, arrival;
    int music, entry, tentacles_up;
    bool event_active, rosalind, battle_started, titus_combat;
    unsigned cflags[8];
    int prop_tag[8];
    float opos[4][3];
    int stage;
};
static void state_get(world_state *w)
{
    memset(w, 0, sizeof *w);
    w->cutscene_state = ls_ionaext_cutscene_state;
    w->go_up = ls_ionaext_go_up;
    w->go_down = ls_ionaext_go_down;
    w->go_home = ls_ionaext_go_home;
    w->t_elev = ls_ionaext_elevator_timer.value;
    w->t_io2 = ls_ionaext02_timer.value;
    w->t_ikb2 = ls_ikaemosbottomint2_timer.value;
    w->t_sb = ls_sewerboss_music_timer.value;
    w->io2_trapped = ls_ionaext02_trapped_luminar_done;
    w->io2_intro = ls_ionaext02_luminar_intro_done;
    w->ikt_found = ls_ikaemostopint_found_boss_done;
    w->ikt_killed = ls_ikaemostopint_boss_killed_done;
    w->ikt_spoke = ls_ikaemostopint_joseph_spoke;
    w->ikb2_trapped = ls_ikaemosbottomint2_trapped_titus_done;
    w->ikb2_intro = ls_ikaemosbottomint2_titus_intro_done;
    w->cat_carados = ls_catacombs_carados_cutscene_done;
    w->cat_boss = ls_catacombs_boss_dead_done;
    w->sb_golems = ls_sewerboss_golems_done;
    w->fx1 = ls_catacombs_ball1_fx;
    w->fx2 = ls_catacombs_ball2_fx;
    w->l1 = lobj_id(ls_catacombs_ball1_lobj);
    w->l2 = lobj_id(ls_catacombs_ball2_lobj);
    w->spline = ls_sewerboss_avoid_spline;
    w->arrival = ls_sewer_arrival;
    w->music = level_music;
    w->entry = level_entry_point;
    w->tentacles_up = tentacle_beast_tentacles_up;
    w->event_active = level_script_event_active;
    w->rosalind = rosalind_joined;
    w->battle_started = tentacle_beast_battle_started;
    w->titus_combat = titus_combat_enabled;
    for (int i = 0; i < 8; i++) {
        w->cflags[i] = chars(i)->flags;
        w->prop_tag[i] = chars(i)->prop_tag;
    }
    for (int i = 0; i < 4; i++) {
        w->opos[i][0] = chars(4 + i)->pos.x;
        w->opos[i][1] = chars(4 + i)->pos.y;
        w->opos[i][2] = chars(4 + i)->pos.z;
    }
    w->stage = stage;
}
static void state_set(const world_state *w)
{
    ls_ionaext_cutscene_state = w->cutscene_state;
    ls_ionaext_go_up = w->go_up;
    ls_ionaext_go_down = w->go_down;
    ls_ionaext_go_home = w->go_home;
    ls_ionaext_elevator_timer.value = w->t_elev;
    ls_ionaext02_timer.value = w->t_io2;
    ls_ikaemosbottomint2_timer.value = w->t_ikb2;
    ls_sewerboss_music_timer.value = w->t_sb;
    ls_ionaext02_trapped_luminar_done = w->io2_trapped;
    ls_ionaext02_luminar_intro_done = w->io2_intro;
    ls_ikaemostopint_found_boss_done = w->ikt_found;
    ls_ikaemostopint_boss_killed_done = w->ikt_killed;
    ls_ikaemostopint_joseph_spoke = w->ikt_spoke;
    ls_ikaemosbottomint2_trapped_titus_done = w->ikb2_trapped;
    ls_ikaemosbottomint2_titus_intro_done = w->ikb2_intro;
    ls_catacombs_carados_cutscene_done = w->cat_carados;
    ls_catacombs_boss_dead_done = w->cat_boss;
    ls_sewerboss_golems_done = w->sb_golems;
    ls_catacombs_ball1_fx = w->fx1;
    ls_catacombs_ball2_fx = w->fx2;
    ls_catacombs_ball1_lobj = lobjs_at(w->l1);
    ls_catacombs_ball2_lobj = lobjs_at(w->l2);
    ls_sewerboss_avoid_spline = w->spline;
    ls_sewer_arrival = w->arrival;
    level_music = w->music;
    level_entry_point = w->entry;
    tentacle_beast_tentacles_up = w->tentacles_up;
    level_script_event_active = w->event_active;
    rosalind_joined = w->rosalind;
    tentacle_beast_battle_started = w->battle_started;
    titus_combat_enabled = w->titus_combat;
    for (int i = 0; i < 8; i++) {
        chars(i)->flags = w->cflags[i];
        chars(i)->prop_tag = w->prop_tag[i];
    }
    for (int i = 0; i < 4; i++) {
        chars(4 + i)->pos.x = w->opos[i][0];
        chars(4 + i)->pos.y = w->opos[i][1];
        chars(4 + i)->pos.z = w->opos[i][2];
    }
    stage = w->stage;
}

// ---- The functions drawn ----------------------------------------------------------------------------------------------

enum Kind { K_VOID, K_USE, K_ACTION };
struct entry {
    const char *name;
    Kind kind;
    void (*cpp)();
    void (*rs)();
    char (*cpp_use)(const char *);
    char (*rs_use)(const char *);
    void (*cpp_act)(dialogue_action *);
    void (*rs_act)(dialogue_action *);
    int weight;
};
#define V(n, w) { #n, K_VOID, cpp_##n, rs_ls_iona_##n, NULL, NULL, NULL, NULL, w }
#define VE(n, w) { #n, K_VOID, n, rs_ls_iona_##n, NULL, NULL, NULL, NULL, w }   // a cutscene end: the unit's own name
#define U(n, w) { #n, K_USE, NULL, NULL, cpp_##n, rs_ls_iona_##n, NULL, NULL, w }
#define A(n, w) { #n, K_ACTION, NULL, NULL, NULL, NULL, cpp_##n, rs_ls_iona_##n, w }
static const entry entries[] = {
    V(ls_ionaext_init, 2), V(ls_ionaext_frame, 12), A(ls_ionaext_action, 4), VE(ls_ionaext_nar_iona_cs_end, 1),
    VE(ls_ionaext_rosl_intro_cs_end, 1),
    V(ls_ionaext02_init, 3), V(ls_ionaext02_frame, 10), VE(ls_ionaext02_luminar_intro_cs_end, 1),
    VE(ls_ionaext02_luminar_death_cs_end, 1),
    V(ls_ikaemostopint_init, 2), V(ls_ikaemostopint_frame, 10), U(ls_ikaemostopint_use, 6), VE(ls_ikaemos_pking_intro_cs_end, 1),
    V(ls_ikaemosbottomint2_init, 2), V(ls_ikaemosbottomint2_frame, 8), VE(ls_ikaemosbottomint2_titus_intro_cs_end, 1),
    VE(ls_ikaemosbottomint2_titus_death_cs_end, 1),
    V(ls_ikaemosext_init, 1), V(ls_ikaemosext_frame, 2), V(ls_ikaemosext2_init, 1), V(ls_ikaemosext2_frame, 2),
    V(ls_ikaemosbottomint_init, 1),
    V(ls_catacombs_init, 3), V(ls_catacombs_frame, 12), U(ls_catacombs_use, 8), VE(ls_carados_intro_cs_end, 1),
    V(ls_sewer_init, 5), V(ls_sewerboss_init, 3), V(ls_sewerboss_leave, 1), V(ls_sewer_frame, 8), V(ls_sewerboss_frame, 10),
    VE(ls_sewer_tb_intro_cs_end, 2), U(ls_sewer_use, 3), A(ls_sewer_action, 4),
};
static const int n_entries = sizeof entries / sizeof entries[0];

static const char *const use_names[] = {
    "Puzzle-Slot01", "Puzzle-Slot02", "Puzzle-Slot03", "Puzzle-Slot04", "puzzle-slot04", "Puzzle-Slot05", "Bellias02",
    "Box01", "BOX01", "ikaemosext", "Puzzle-Ball01", "Puzzle-Ball02", "Puzzle-Pedestal01", "Puzzle-Pedestal02",
    "PUZZLE-PEDESTAL01", "cry_tombcen", "cry_kinge", "cry_kingf", "CRY_KINGF", "cry_kinga", "S1-CRmB-LevB02", "lpalaceint",
    "lenele3d", "sewer", "", "Puzzle-Slot0",
};
static const char *const action_names[] = {
    "GoUp", "GoDown", "GoHome", "goup", "GODOWN", "Go", "OpenGateA1", "OpenGateB1", "OpenGateA2", "OpenGateA3",
    "OpenGateC1", "OpenGateC3", "OpenAllGates", "CervalHostile", "opengatea1", "OpenGate", "",
};
static const char *const script_names[] = {
    "sewer", "sewer_v2", "sewer_v3", "SEWER_V3", "Sewer_V2", "Ionaext02_v2", "IONAEXT02_V2", "IonaExt02", "IonaExt",
    "sewer_v4",
};
static const char *const prev_names[] = { "lenele1d", "LENELE1D", "lenele1b", "sewerboss", "" };

static const char *low_string(const char *str)
{
    // dialogue_action::name is a 32-bit pointer in the 64-bit build: the names live in memory below 4 GB.
    static char *low;
    static size_t used;
    if (!low)
        low = (char *)VirtualAlloc((void *)0x30000000, 1 << 16, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    if (!low) {
        printf("VirtualAlloc below 4 GB failed\n");
        exit(2);
    }
    char *p = low + used;
    strcpy(p, str);
    used += strlen(str) + 1;
    return p;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 20000;
    unsigned long long seed = argc > 2 ? atol(argv[2]) : 1;
    rs_ls_iona_mutant = argc > 3 ? atoi(argv[3]) : -1;
    static char strings[1000][8];
    for (int i = 0; i < 1000; i++) {
        snprintf(strings[i], sizeof strings[i], "L%d", i);
        localize_strings[i] = strings[i];
    }
    lobjs = lobjs_at(0);
    for (int i = 0; i < NUM_TENTACLES; i++)
        tentacle_beast_tentacles[i].character = chars(i);
    // the party: party_list -> player 0 -> 1 -> 2 -> party_list
    party_list.next = players(0);
    players(0)->next = players(1);
    players(1)->next = players(2);
    players(2)->next = &party_list;
    for (int i = 0; i < 3; i++)
        players(i)->handle = 5 + i;   // characters 5, 6, 7
    cur_character = chars(1);
    rosalind_weapon.type = &item_types[37];
    chars(3)->equipment[5] = &rosalind_weapon;
    static const char *low_actions[sizeof action_names / sizeof action_names[0]];
    for (size_t i = 0; i < sizeof action_names / sizeof action_names[0]; i++)
        low_actions[i] = low_string(action_names[i]);
    dialogue_action act;
    memset(&act, 0, sizeof act);

    unsigned long long diffs = 0, calls = 0, by[64] = {0};
    for (long n = 0; n < cases; n++) {
        rng = 0x9e3779b97f4a7c15ull * (seed * 1000003 + n) + 1;
        rnd();
        seed_case = rng;
        static const unsigned biases[] = { 50, 300, 500, 700, 950 };
        p_flag = biases[rnd() % 5];
        p_dead = biases[rnd() % 5];
        p_near = biases[rnd() % 5];
        p_item = biases[rnd() % 5];
        p_open = biases[rnd() % 5];
        crypt_mode = rnd() % 3 == 0;
        flags.clear();
        // a random start state
        ls_ionaext_cutscene_state = rnd() % 4;
        ls_ionaext_go_up = coin();
        ls_ionaext_go_down = coin();
        ls_ionaext_go_home = coin();
        GameTimer *timers[] = { &ls_ionaext_elevator_timer, &ls_ionaext02_timer, &ls_ikaemosbottomint2_timer, &ls_sewerboss_music_timer };
        for (GameTimer *t : timers)
            t->value = coin() ? -1 : (int)(rnd() % 30000);
        ls_ionaext02_trapped_luminar_done = coin();
        ls_ionaext02_luminar_intro_done = coin();
        ls_ikaemostopint_found_boss_done = coin();
        ls_ikaemostopint_boss_killed_done = coin();
        ls_ikaemostopint_joseph_spoke = coin();
        ls_ikaemosbottomint2_trapped_titus_done = coin();
        ls_ikaemosbottomint2_titus_intro_done = coin();
        ls_catacombs_carados_cutscene_done = coin();
        ls_catacombs_boss_dead_done = coin();
        ls_sewerboss_golems_done = coin();
        ls_catacombs_ball1_fx = rnd() % 5 - 1;
        ls_catacombs_ball2_fx = rnd() % 5 - 1;
        ls_catacombs_ball1_lobj = lobjs_at((int)(rnd() % 17) - 1);
        ls_catacombs_ball2_lobj = lobjs_at((int)(rnd() % 17) - 1);
        ls_sewerboss_avoid_spline = rnd() % 4 ? (int)(rnd() % 20) : -1;
        ls_sewer_arrival = rnd() % 4;
        level_music = rnd() % 9;
        level_entry_point = rnd() % 5;
        tentacle_beast_tentacles_up = rnd() % 5;
        level_script_event_active = coin();
        rosalind_joined = coin();
        tentacle_beast_battle_started = coin();
        titus_combat_enabled = coin();
        game_flags = (coin() ? GF_CUTSCENE : 0) | (coin() ? GF_CONVERSATION : 0);
        cheat_gold_5fbf19 = rnd() % 8 == 0;
        game_debug_5fc014 = rnd() % 4 == 0;
        cur_level_index = rnd() % 51;
        stage = rnd() % 18;
        stage_stream = coin();
        strcpy(level_script_name, script_names[rnd() % (sizeof script_names / sizeof script_names[0])]);
        strcpy(level_prev_filename, prev_names[rnd() % (sizeof prev_names / sizeof prev_names[0])]);
        for (int i = 0; i < 8; i++) {
            chars(i)->flags = rnd() & 0xff;
            chars(i)->prop_tag = rnd() % 5;
            chars(i)->pos.x = (float)(rnd() % 2000) / 100.0f;
            chars(i)->pos.y = (float)(rnd() % 400) / 100.0f;
            chars(i)->pos.z = (float)(rnd() % 2000) / 100.0f;
        }
        for (int i = -1; i < 17; i++) {
            lobjs_at(i)->pos.x = (float)(rnd() % 3000) / 10.0f;
            lobjs_at(i)->pos.y = (float)(rnd() % 50) / 10.0f;
            lobjs_at(i)->pos.z = -(float)(rnd() % 3000) / 10.0f;
        }

#ifndef RUST_LS_IONA_CHECK
        int e = 0;
        {
            int total = 0;
            for (int i = 0; i < n_entries; i++)
                total += entries[i].weight;
            int pick = (int)(rnd() % total);
            while (pick >= entries[e].weight)
                pick -= entries[e++].weight;
        }
        const entry &en = entries[e];
        const char *arg = NULL;
        if (en.kind == K_USE)
            arg = use_names[rnd() % (sizeof use_names / sizeof use_names[0])];
        if (en.kind == K_ACTION) {
            act.name = low_actions[rnd() % (sizeof action_names / sizeof action_names[0])];
            act.kind = rnd() % 3 ? 0 : (int)(rnd() % 13);
        }
        unsigned long long world_seed = rng;
        world_state s0, s_cpp, s_rs;
        state_get(&s0);
        std::map<std::string, int> flags0 = flags;
        // the C++
        trace.clear();
        rng = world_seed;
        char r_cpp = 0, r_rs = 0;
        if (en.kind == K_VOID) en.cpp();
        else if (en.kind == K_USE) r_cpp = en.cpp_use(arg);
        else en.cpp_act(&act);
        std::string t_cpp = trace;
        state_get(&s_cpp);
        std::map<std::string, int> flags_cpp = flags;
        // the Rust, from the same state and seed
        state_set(&s0);
        flags = flags0;
        trace.clear();
        rng = world_seed;
        if (en.kind == K_VOID) en.rs();
        else if (en.kind == K_USE) r_rs = en.rs_use(arg);
        else en.rs_act(&act);
        std::string t_rs = trace;
        state_get(&s_rs);
        by[e]++;
        calls += std::count(t_cpp.begin(), t_cpp.end(), '\n');
        bool same_state = !memcmp(&s_cpp, &s_rs, sizeof s_cpp) && flags == flags_cpp;
        if (t_cpp != t_rs || !same_state || r_cpp != r_rs) {
            diffs++;
            if (diffs <= 5 && rs_ls_iona_mutant < 0) {
                printf("case %ld (%s %s) differs:%s%s%s\n", n, en.name, arg ? arg : en.kind == K_ACTION ? act.name : "",
                       t_cpp != t_rs ? " calls" : "", same_state ? "" : " state", r_cpp != r_rs ? " result" : "");
                size_t a = 0, b = 0;
                for (;;) {   // the first differing call
                    size_t ea = t_cpp.find('\n', a), eb = t_rs.find('\n', b);
                    std::string la = ea == std::string::npos ? "(end)" : t_cpp.substr(a, ea - a);
                    std::string lb = eb == std::string::npos ? "(end)" : t_rs.substr(b, eb - b);
                    if (la != lb) {
                        printf("  C++:  %s\n  Rust: %s\n", la.c_str(), lb.c_str());
                        break;
                    }
                    if (ea == std::string::npos || eb == std::string::npos)
                        break;
                    a = ea + 1;
                    b = eb + 1;
                }
            }
        }
        state_set(&s_cpp);
        flags = flags_cpp;
#else
        // the two readers through the check wrapper (Rust, then C++); half the calls each
        trace.clear();
        if (coin()) {
            const char *names[] = { "cry_kinga", "cry_kinge", "cry_kingf", "cry_kingm", "Puzzle-Ball01", "x" };
            ls_catacombs_lobj_state(names[rnd() % 6]);
            by[0]++;
        } else {
            ls_sewerboss_golems_dead();
            by[1]++;
        }
        calls += std::count(trace.begin(), trace.end(), '\n');
#endif
    }
#ifndef RUST_LS_IONA_CHECK
    printf("ls_iona trace test (%ld cases, seed %llu%s): %llu differences; %llu world calls logged (C++ side); cases per "
           "function:", cases, seed, rs_ls_iona_mutant >= 0 ? ", mutant" : "", diffs, calls);
    for (int e = 0; e < n_entries; e++)
        printf(" %s %llu", entries[e].name + 3, by[e]);
    printf("\n");
    // the Rust calls per function (the counters: a function the cases never reached shows 0)
    printf("Rust calls per counter:");
    int unreached = 0;
    for (int f = 0; f < RS_LS_IONA_FUNCTIONS; f++) {
        printf(" %d:%llu", f, rs_ls_iona_counters[f]);
        unreached += rs_ls_iona_counters[f] == 0;
    }
    printf("\nunreached Rust functions: %d\n", unreached);
    return diffs ? 1 : 0;
#else
    unsigned long long checks, cdiffs;
    rs_ls_iona_check_totals(&checks, &cdiffs);
    printf("ls_iona check test (%ld cases, seed %llu%s): %llu compared calls, %llu differences (lobj_state %llu, "
           "golems_dead %llu cases); %llu world calls\n", cases, seed, rs_ls_iona_mutant >= 0 ? ", mutant" : "", checks,
           cdiffs, by[0], by[1], calls);
    return cdiffs ? 1 : 0;
#endif
}
