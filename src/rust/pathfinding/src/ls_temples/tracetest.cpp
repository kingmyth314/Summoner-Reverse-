// The trace test of tools/rust-ls_temples-difftest.mjs (Rust port round 6, 2026-12-16): every ported function of the
// palace and temple interior level scripts, C++ (cpp_*, the four units under RUST_LS_TEMPLES) against Rust
// (rs_ls_temples_*), on mocks of every game function they call. Each mock logs its call with its arguments (floats in
// hex) and answers from a seeded generator, so both sides see the same world as long as they make the same calls.
// Per case: a random start state (the units' globals, the timers, the bosses' flags, the level names, a fake living
// list, inactive list and party), then one hook on the C++, then every cutscene continuation the hook passed to
// script_play_cutscene, in order (they may pass more); the state put back; the same on the Rust with the same seed.
// The call logs, the return values and the end states (the units' globals, the fake characters and players byte for
// byte, the rand state) must be equal. Not original code; no game files.
//
//   tracetest.exe CASES SEED
#include <stdio.h>
#include <stdlib.h>
#include <stdarg.h>
#include <string.h>
#include <string>
#include <vector>
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/localize/localize.h"
#include "vsdk/gr/gr.h"
#include "vsdk/ca/character_instance.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/unnamed_tiger_0x499e50.h"
#include "engine/camera/camera.h"
#include "engine/effects/fx.h"
#include "engine/rendering/levelrender.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/level_info.h"
#include "summoner/gameplay.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "levelscripts/script_internal.h"
#include "engine/rust/ls_temples_rust.h"
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"

// The units' globals.
extern bool ls_templeint2_mach_killed_done, ls_templeint2_unused_9b5, ls_templeint2_forge_entered,
    ls_templeint2_act4_played, ls_templeint2_end2_ready;
extern bool ls_lpalaceint02_sgintro_done, ls_lpalaceint02_bothdead_done;
extern GameTimer ls_lpalaceint_sneak_timer, ls_lpalaceint_sneak_frame_timer;
extern bool ls_lpalaceint_caught_counts, ls_lpalaceint_got_suit_done, ls_lpalaceint_yago_meeting_pending,
    ls_lpalaceint_caught_remark_pending, ls_lpalaceint_king_audience_pending, ls_lpalaceint_talked_to_joe;
extern int ls_lpalaceint_sneak_state, ls_lpalaceint_remark_stage;
extern const char *ls_lpalaceint_upper_guards[4];
extern const char *ls_lpalaceint_lower_guards[7];
extern bool ls_templeint_tiger_intro_done, ls_templeint_tiger_killed_done, ls_templeint_play_urathmyth1a,
    ls_templeint_play_urathmyth1b, ls_templeint_play_urathmyth1c, ls_templeint_play_urathmyth1d,
    ls_templeint_play_urathmyth2a, ls_templeint_play_urathmyth2b, ls_templeint_play_urathmyth2c,
    ls_templeint_play_urathmyth2d, ls_templeint_eavesdrop_pending;

extern "C" {
void rs_lt_check_totals(unsigned long long *checks, unsigned long long *diffs);
}

static unsigned long long check_diff_lines;
void exp_log(const char *fmt, ...)
{
    if (++check_diff_lines > 20)
        return;
    va_list ap;
    va_start(ap, fmt);
    vfprintf(stderr, fmt, ap);
    va_end(ap);
    fprintf(stderr, "\n");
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
    char buf[320];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(buf, sizeof buf, fmt, ap);
    va_end(ap);
    trace += buf;
    trace += '\n';
}
static const char *s(const char *p) { return p ? p : "(null)"; }
static float fbits(float f) { return f; }

// The fake objects: characters (living list 0..5, inactive list 6..9, the tiger rider 10), players, navpoints.
enum { NCHARS = 11, NLIVE = 6, NPLAYERS = 3, NNAV = 3 };
alignas(16) static unsigned char char_store[NCHARS][sizeof(Character)];
alignas(16) static unsigned char player_store[NPLAYERS][sizeof(Player)];
static navpoint navs[NNAV];
static char_info infos[2];
static Character *chars(int i) { return (Character *)char_store[i]; }
static Player *players(int i) { return (Player *)player_store[i]; }
static int cid(const void *c)
{
    for (int i = 0; i < NCHARS; i++)
        if (c == chars(i))
            return i;
    if (c == &living_list)
        return 100;
    if (c == &living_list_inactive)
        return 101;
    return c ? -2 : -1;
}
static int pid(const void *p)
{
    for (int i = 0; i < NPLAYERS; i++)
        if (p == players(i))
            return i;
    return p == &party_list ? 100 : p ? -2 : -1;
}
extern void *char_vtable[] __asm__("_ZTV9Character");

// The continuations passed to script_play_cutscene, run after the hook.
static std::vector<void (*)()> pending;

// ---- The mocks (every game function the units and the glue call) ----------------------------------------------------

int savegame::get_flag(int level, const char *name) { int v = coin(); logf("get_flag %d %s -> %d", level, name, v); return v; }
void savegame::set_flag(int level, const char *name, bool value) { logf("set_flag %d %s %d", level, name, value); }
int savegame::get_int(int level, const char *name) { int v = (int)(rnd() % 7) - 1; logf("get_int %d %s -> %d", level, name, v); return v; }
void savegame::set_int(int level, const char *name, int value) { logf("set_int %d %s %d", level, name, value); }
int music_find_by_name(const char *name) { int v = rnd() % 9; logf("music_find_by_name %s -> %d", name, v); return v; }
void music_play(int index, bool loop) { logf("music_play %d %d", index, loop); }
void game_stage_set(int stage) { logf("game_stage_set %d", stage); }
int game_stage_get() { int v = rnd() % 4 ? (int)(rnd() % 7) : 16 + (int)(rnd() % 7); logf("game_stage_get -> %d", v); return v; }
void script_npc_set_disabled(const char *name, bool disabled) { logf("npc_set_disabled %s %d", name, disabled); }
void script_npc_send_go(const char *name) { logf("npc_send_go %s", name); }
void script_npc_goto_label(const char *name, int label) { logf("npc_goto_label %s %d", name, label); }
void script_npc_talk(const char *name) { logf("npc_talk %s", name); }
bool script_npc_near_player(const char *name, float dist) { bool v = coin(); logf("npc_near %s %a -> %d", name, dist, v); return v; }
bool script_npc_is_dead(const char *name) { bool v = coin(); logf("npc_is_dead %s -> %d", name, v); return v; }
void script_npc_drop_loot(const char *name) { logf("npc_drop_loot %s", name); }
int conversation::set_topic_available(const char *speaker, const char *topic, bool available)
{
    logf("set_topic %s %s %d", speaker, topic, available);
    return 0;
}
bool conversation_controller::is_idle() { bool v = rnd() % 4 != 0; logf("conv_idle -> %d", v); return v; }
void level_trigger_set_exit(const char *name, const char *script) { logf("trigger_set_exit %s %s", name, s(script)); }
void level_trigger_set_script_use(const char *name, const char *script) { logf("trigger_set_script_use %s %s", name, s(script)); }
bool party_remove_member(const char *name) { bool v = coin(); logf("party_remove %s -> %d", name, v); return v; }
Player *party_add_member(const char *name)
{
    Player *v = rnd() % 4 ? players(rnd() % NPLAYERS) : NULL;
    logf("party_add %s -> %d", name, pid(v));
    return v;
}
void party_set_leader(Player *p) { logf("party_set_leader %d", pid(p)); }
Character *party_member_join(const char *name, int level, bool leader, bool place_at_start, int char_index)
{
    logf("party_member_join %s %d %d %d %d", name, level, leader, place_at_start, char_index);
    return NULL;
}
int party_count_item_by_name(const char *name) { int v = rnd() % 3; logf("count_item %s -> %d", name, v); return v; }
void camera::reset_default() { logf("camera_reset_default %d", this == &game_camera); }
void camera::snap_to_target(bool a, bool b) { logf("camera_snap %d %d %d", this == &game_camera, a, b); }
void camera::set_mode(int mode) { logf("camera_set_mode %d %d", this == &game_camera, mode); }
void camera::set_target(Character *c) { logf("camera_set_target %d %d", this == &game_camera, cid(c)); }
void script_play_cutscene(const char *name, void (*done)())
{
    logf("play_cutscene %s %d", name, done != NULL);
    if (done && pending.size() < 16)
        pending.push_back(done);
}
bool script_player_near_navpoint(const char *name, float dist) { bool v = coin(); logf("near %s %a -> %d", name, dist, v); return v; }
void script_party_member_say(const char *name, const char *text, float time) { logf("party_member_say %s %s %a", name, s(text), time); }
int script_object_find(const char *name) { int v = (int)(rnd() % 5) - 1; logf("object_find %s -> %d", name, v); return v; }
void script_object_say(int index, const char *text, float time) { logf("object_say %d %s %a", index, s(text), time); }
void script_object_suspend(int index) { logf("object_suspend %d", index); }
void script_object_resume_index(int index) { logf("object_resume %d", index); }
void script_place_party_at_starts() { logf("place_party_at_starts entry %d", level_entry_point); }
void hud_show_message(const char *text) { logf("hud_show_message %s", s(text)); }
void dialogue_show_line(const char *text, int kind, conversation_slot *talker) { logf("dialogue_show_line %s %d %d", s(text), kind, talker != NULL); }
void door_apply_saved_state(const char *name, bool open) { logf("door_apply_saved_state %s %d", name, open); }
void gameseq_set_state(int state) { logf("gameseq_set_state %d", state); }
void evil_joseph_destroy_effects() { logf("evil_joseph_destroy_effects"); }
void fx_end_owned(int handle, int destroy) { logf("fx_end_owned %d %d", handle, destroy); }
bool character_wearing_servant_disguise(Character *c) { bool v = coin(); logf("disguise %d -> %d", cid(c), v); return v; }
bool script_avoid_spline_in_use(int key) { bool v = coin(); logf("spline_in_use %d -> %d", key, v); return v; }
void script_free_avoid_spline(int handle) { logf("free_spline %d", handle); }
void script_alloc_avoid_spline(int handle, int target) { logf("alloc_spline %d %d", handle, target); }
bool script_guard_sees_player(Character *c, float cone) { bool v = rnd() % 3 == 0; logf("sees %d %a -> %d", cid(c), cone, v); return v; }
void script_disable_player_input() { logf("disable_input"); }
void script_enable_player_input() { logf("enable_input"); }
void gr_fade_out(int ms) { logf("fade_out %d", ms); }
void gr_fade_in(int ms) { logf("fade_in %d", ms); }
float gr_get_fade_level()
{
    static const float levels[] = { 1.0f, 1.0f, 0.5f, 0.99999994f, 0.0f };
    float v = levels[rnd() % 5];
    logf("fade_level -> %a", v);
    return v;
}
navpoint *navpoint_find(const char *name) { navpoint *v = &navs[rnd() % NNAV]; logf("navpoint_find %s -> %d", name, (int)(v - navs)); return v; }
Character *living_from_handle(int handle)
{
    Character *v = rnd() % 4 ? chars(rnd() % NLIVE) : NULL;
    logf("living_from_handle %d -> %d", handle, cid(v));
    return v;
}
void script_eleh_strip_party_gear(bool strip) { logf("strip_gear %d", strip); }
Character *tiger_find_rider() { logf("tiger_find_rider"); return chars(10); }
float frand()
{
    // around reported_frametime * 0.1: the values where a float product and the double product disagree
    float v;
    switch (rnd() % 4) {
    case 0: v = reported_frametime * 0.1f; break;   // the float product (C++ evaluates in double)
    case 1: v = (float)((double)reported_frametime * (double)0.1f); break;
    default: v = (float)(rnd() % 1000) / 1000.0f; break;
    }
    logf("frand -> %a", v);
    return v;
}
GameTimer::GameTimer() { value = -1; }
static int tid(const GameTimer *t) { return t == &ls_lpalaceint_sneak_timer ? 1 : t == &ls_lpalaceint_sneak_frame_timer ? 2 : 0; }
void GameTimer::invalidate() { value = -1; logf("timer_invalidate %d", tid(this)); }
bool GameTimer::valid() { bool v = coin(); logf("timer_valid %d -> %d", tid(this), v); return v; }
void GameTimer::SetTimeout(int ms) { value = ms; logf("timer_set %d %d", tid(this), ms); }
bool GameTimer::elapsed() { bool v = coin(); logf("timer_elapsed %d -> %d", tid(this), v); return v; }
char *localize_string_or_invalid(char **p) { logf("localize_or_invalid %s", s(*p)); return *p; }
char *Character::get_name() { return name; }   // pure (no log): the check wrapper of guard_in_group calls it twice
void Character::say(const char *text, float seconds) { logf("say %d %s %a", cid(this), s(text), seconds); }
void Character::ai_add_goal9(vector3 *pos, int layer, int priority, bool a)
{
    logf("ai_add_goal9 %d %a %a %a %d %d %d", cid(this), pos->x, pos->y, pos->z, layer, priority, a);
}
void Character::place_at_party_start(int slot) { logf("place_at_party_start %d %d", cid(this), slot); }
void Character::add_xp(int xp, bool quiet, bool from_net) { logf("add_xp %d %d %d %d", cid(this), xp, quiet, from_net); }
void Character::resurrect() { logf("resurrect %d", cid(this)); }
int Character::get_max_stat(int stat) { int v = 50 + (int)(rnd() % 20000000); logf("get_max_stat %d %d -> %d", cid(this), stat, v); return v; }
void Character::update_locomotion_anim() { logf("update_locomotion %d", cid(this)); }
bool Character::is_in_view(float radius_scale) { bool v = rnd() % 3 != 0; logf("is_in_view %d %a -> %d", cid(this), radius_scale, v); return v; }
void Character::set_ai_active(int on) { logf("set_ai_active %d %d", cid(this), on); }
void Character::summon_return_lent_max_hp() { logf("summon_return_lent_max_hp %d", cid(this)); }
void Character::deinit() { logf("deinit %d", cid(this)); }
void ai_state::predict_owner_position(vector3 *out, float seconds)
{
    // the ai_state is the character's member
    Character *c = (Character *)((unsigned char *)this - offsetof(Character, ai));
    out->x = (float)(rnd() % 100);
    out->y = 1.5f;
    out->z = -(float)(rnd() % 100);
    logf("predict_owner_position %d %a", cid(c), seconds);
}
void matrix::set_from_angles(float p, float b, float h) { logf("set_from_angles %a %a %a", p, b, h); }
void character_instance::clear_state_anims() { logf("clear_state_anims %p", (void *)this); }
void character_instance::clear_action_anims() { logf("clear_action_anims %p", (void *)this); }
void character_instance::process(float t, bool culled, int lod) { logf("process %p %a %d %d", (void *)this, t, culled, lod); }

// ---- The state compared and restored --------------------------------------------------------------------------------

struct world_state {
    std::vector<unsigned char> b;
    void add(const void *p, size_t n) { b.insert(b.end(), (const unsigned char *)p, (const unsigned char *)p + n); }
};
#define ST(v) add(&(v), sizeof(v))
static void state_get(world_state *w)
{
    w->b.clear();
    w->ST(ls_templeint2_mach_killed_done); w->ST(ls_templeint2_unused_9b5); w->ST(ls_templeint2_forge_entered);
    w->ST(ls_templeint2_act4_played); w->ST(ls_templeint2_end2_ready);
    w->ST(ls_lpalaceint02_sgintro_done); w->ST(ls_lpalaceint02_bothdead_done);
    w->ST(ls_lpalaceint_sneak_timer); w->ST(ls_lpalaceint_sneak_frame_timer); w->ST(ls_lpalaceint_caught_counts);
    w->ST(ls_lpalaceint_got_suit_done); w->ST(ls_lpalaceint_sneak_state); w->ST(ls_lpalaceint_yago_meeting_pending);
    w->ST(ls_lpalaceint_remark_stage); w->ST(ls_lpalaceint_caught_remark_pending);
    w->ST(ls_lpalaceint_king_audience_pending); w->ST(ls_lpalaceint_talked_to_joe);
    w->ST(ls_templeint_tiger_intro_done); w->ST(ls_templeint_tiger_killed_done);
    w->ST(ls_templeint_play_urathmyth1a); w->ST(ls_templeint_play_urathmyth1b); w->ST(ls_templeint_play_urathmyth1c);
    w->ST(ls_templeint_play_urathmyth1d); w->ST(ls_templeint_play_urathmyth2a); w->ST(ls_templeint_play_urathmyth2b);
    w->ST(ls_templeint_play_urathmyth2c); w->ST(ls_templeint_play_urathmyth2d); w->ST(ls_templeint_eavesdrop_pending);
    w->ST(level_music); w->ST(level_info); w->ST(level_script_event_active); w->ST(jekhar_joined);
    w->ST(evil_urath_combat_enabled); w->ST(evil_joseph_combat_enabled); w->ST(machival_combat_enabled);
    w->ST(tiger_combat); w->ST(tiger_stage_trigger); w->ST(tiger_dismount_stage_reached);
    w->add(char_store, sizeof char_store);
    w->add(player_store, sizeof player_store);
    repro_rand_state r;
    repro_rand_get(&r);
    w->ST(r.holdrand);
    w->ST(r.calls);
}
static void state_set(const world_state *w)
{
    const unsigned char *p = w->b.data();
#define LD(v) (memcpy(&(v), p, sizeof(v)), p += sizeof(v))
    LD(ls_templeint2_mach_killed_done); LD(ls_templeint2_unused_9b5); LD(ls_templeint2_forge_entered);
    LD(ls_templeint2_act4_played); LD(ls_templeint2_end2_ready);
    LD(ls_lpalaceint02_sgintro_done); LD(ls_lpalaceint02_bothdead_done);
    LD(ls_lpalaceint_sneak_timer); LD(ls_lpalaceint_sneak_frame_timer); LD(ls_lpalaceint_caught_counts);
    LD(ls_lpalaceint_got_suit_done); LD(ls_lpalaceint_sneak_state); LD(ls_lpalaceint_yago_meeting_pending);
    LD(ls_lpalaceint_remark_stage); LD(ls_lpalaceint_caught_remark_pending);
    LD(ls_lpalaceint_king_audience_pending); LD(ls_lpalaceint_talked_to_joe);
    LD(ls_templeint_tiger_intro_done); LD(ls_templeint_tiger_killed_done);
    LD(ls_templeint_play_urathmyth1a); LD(ls_templeint_play_urathmyth1b); LD(ls_templeint_play_urathmyth1c);
    LD(ls_templeint_play_urathmyth1d); LD(ls_templeint_play_urathmyth2a); LD(ls_templeint_play_urathmyth2b);
    LD(ls_templeint_play_urathmyth2c); LD(ls_templeint_play_urathmyth2d); LD(ls_templeint_eavesdrop_pending);
    LD(level_music); LD(level_info); LD(level_script_event_active); LD(jekhar_joined);
    LD(evil_urath_combat_enabled); LD(evil_joseph_combat_enabled); LD(machival_combat_enabled);
    LD(tiger_combat); LD(tiger_stage_trigger); LD(tiger_dismount_stage_reached);
    memcpy(char_store, p, sizeof char_store);
    p += sizeof char_store;
    memcpy(player_store, p, sizeof player_store);
    p += sizeof player_store;
    repro_rand_state r = {};
    LD(r.holdrand);
    LD(r.calls);
    repro_rand_set(&r);
#undef LD
}

// ---- The cases ------------------------------------------------------------------------------------------------------

static const char *const char_names[] = {
    "Palace Guard#3rdlvldoor2", "Palace Guard#3b", "Palace Guard#3stairs", "Palace Guard#2stairs",
    "Palace Guard#2ndlvldoor2", "Palace Guard#3a", "Palace Guard#3rdlvldoor1", "Palace Guard#2ndlvldoor1",
    "Palace Guard#1a", "PALACE GUARD#1A", "Palace Guard#2a", "Palace Guard#2b", "palace guard#3B", "Palace Guard#9",
    "Black Knight#1", "black knight#5", "Black Knigh", "Black Knightess", "Black Kni", "Joseph", "Flece", "",
};
static const char *const script_names[] = {
    "lpalaceint", "lpalaceint_v2", "LPALACEINT_V2", "lpalaceint_v", "templeint", "templeint_v2", "TempleInt_V2",
    "eleh", "TempleInt2", "LPalaceInt02",
};
static const char *const use_names[] = {
    "lenele1e", "LENELE1E", "lenele1c", "Lenele1C", "lenele3a", "LENELE3A", "worldmap1", "WorldMap1", "lenele1",
    "worldmap", "", "Gate",
};
static const char *const action_names[] = {
    "StartCutscene", "startcutscene", "GotRing", "GOTRING", "YagoGo", "Jekhar", "jekhar", "WindowCutscene1",
    "WindowCutscene2", "windowcutscene3", "WindowCutscene4", "MosaicCutscene1", "MosaicCutscene2", "MOSAICCUTSCENE3",
    "MosaicCutscene4", "MosaicCutscene5", "WindowCutscene", "StartCutscene2", "",
};
enum {
    H_LP_INIT, H_LP_FRAME, H_LP_ACTION, H_LP_USE, H_LP2_INIT, H_LP2_FRAME, H_LP2_LEAVE, H_LP2_USE, H_TI2_INIT,
    H_TI2_FRAME, H_TI2_USE, H_GOTO_CREDITS, H_TI_INIT, H_TI_FRAME, H_TI_ACTION, H_TI_USE, H_COUNT
};
static const char *const hook_names[H_COUNT] = {
    "lp_init", "lp_frame", "lp_action", "lp_use", "lp2_init", "lp2_frame", "lp2_leave", "lp2_use", "ti2_init",
    "ti2_frame", "ti2_use", "goto_credits", "ti_init", "ti_frame", "ti_action", "ti_use",
};

static void random_world()
{
    ls_templeint2_mach_killed_done = coin(); ls_templeint2_unused_9b5 = coin(); ls_templeint2_forge_entered = coin();
    ls_templeint2_act4_played = coin(); ls_templeint2_end2_ready = coin();
    ls_lpalaceint02_sgintro_done = coin(); ls_lpalaceint02_bothdead_done = coin();
    ls_lpalaceint_sneak_timer.value = (int)(rnd() % 3) - 1;
    ls_lpalaceint_sneak_frame_timer.value = (int)(rnd() % 3) - 1;
    ls_lpalaceint_caught_counts = coin(); ls_lpalaceint_got_suit_done = coin();
    ls_lpalaceint_sneak_state = rnd() % 8 ? (int)(rnd() % 3) : 3;
    ls_lpalaceint_yago_meeting_pending = coin(); ls_lpalaceint_remark_stage = rnd() % 4;
    ls_lpalaceint_caught_remark_pending = coin(); ls_lpalaceint_king_audience_pending = coin();
    ls_lpalaceint_talked_to_joe = coin();
    ls_templeint_tiger_intro_done = coin(); ls_templeint_tiger_killed_done = coin();
    ls_templeint_play_urathmyth1a = rnd() % 4 == 0; ls_templeint_play_urathmyth1b = rnd() % 4 == 0;
    ls_templeint_play_urathmyth1c = rnd() % 4 == 0; ls_templeint_play_urathmyth1d = rnd() % 4 == 0;
    ls_templeint_play_urathmyth2a = rnd() % 4 == 0; ls_templeint_play_urathmyth2b = rnd() % 4 == 0;
    ls_templeint_play_urathmyth2c = rnd() % 4 == 0; ls_templeint_play_urathmyth2d = rnd() % 4 == 0;
    ls_templeint_eavesdrop_pending = coin();
    level_music = rnd() % 9;
    memset(&level_info, 0, sizeof level_info);
    snprintf(level_filename, sizeof level_filename, "lvl%u", rnd() % 100);
    snprintf(level_script_name, sizeof level_script_name, "%s", script_names[rnd() % (sizeof script_names / sizeof *script_names)]);
    snprintf(level_prev_filename, sizeof level_prev_filename, "prev%u", rnd() % 100);
    level_entry_point = rnd() % 5;
    level_script_event_active = coin(); jekhar_joined = coin();
    evil_urath_combat_enabled = coin(); evil_joseph_combat_enabled = coin(); machival_combat_enabled = coin();
    tiger_combat = coin(); tiger_stage_trigger = coin(); tiger_dismount_stage_reached = rnd() % 3 == 0;
    game_flags = (coin() ? GF_CUTSCENE : 0) | (rnd() % 3 == 0 ? GF_CONVERSATION : 0) | (coin() ? 0x10000 : 0);
    cur_level_index = rnd() % 30;
    // 0.016f and 0.011f: products with 0.1f that round down to float (the double compare differs from a float one)
    static const float frametimes[] = { 0.033333335f, 0.016666668f, 0.1f, 0.25f, 0.0083333338f, 0.0f, 0.07f, 0.016f, 0.011f };
    reported_frametime = frametimes[rnd() % (sizeof frametimes / sizeof *frametimes)];
    for (int i = 0; i < NCHARS; i++) {
        Character *c = chars(i);
        memset(c, 0, sizeof(Character));
        *(void ***)c = &char_vtable[2];
        c->type = rnd() % 4 ? 4 : (int)(rnd() % 8);
        c->info = &infos[rnd() % 5 ? 0 : 1];
        snprintf(c->name, sizeof c->name, "%s", char_names[rnd() % (sizeof char_names / sizeof *char_names)]);
        c->handle = 100 + i;
        c->script_object = (int)(rnd() % 5) - 1;
        c->layer = rnd() % 4;
        c->flags = (rnd() % 3 == 0 ? CF_SUMMON : 0) | (coin() ? 0x20 : 0) | (coin() ? 0x8 : 0);
        c->ai.flags = rnd() & 0xff;
        c->hp = (float)((int)(rnd() % 5) - 2) * 0.5f;
        c->start_navpoint = &navs[rnd() % NNAV];
        c->instance = (character_instance *)(uintptr_t)(0x1000 + i * 0x10);
        c->pos.x = (float)i;
    }
    // living list: sentinel -> 0..5; inactive: 6..9; 10 is the tiger rider (in no list)
    living_list.live_next = chars(0);
    for (int i = 0; i < NLIVE - 1; i++)
        chars(i)->live_next = chars(i + 1);
    chars(NLIVE - 1)->live_next = &living_list;
    living_list_inactive.live_next = chars(NLIVE);
    for (int i = NLIVE; i < 9; i++)
        chars(i)->live_next = chars(i + 1);
    chars(9)->live_next = &living_list_inactive;
    if (rnd() % 8 == 0)
        living_list.live_next = &living_list;   // an empty list
    for (int i = 0; i < NPLAYERS; i++) {
        memset(players(i), 0, sizeof(Player));
        players(i)->handle = rnd() % 4 ? 100 + (int)(rnd() % NLIVE) : -1;
    }
    party_list.next = rnd() % 6 ? players(0) : &party_list;
    players(0)->next = players(1);
    players(1)->next = players(2);
    players(2)->next = &party_list;
    cur_character = chars(rnd() % NLIVE);
    for (int i = 0; i < NNAV; i++) {
        navs[i].heading = (float)i * 0.75f - 1.0f;
        navs[i].pos.x = (float)(10 * i + 1);
        navs[i].pos.y = 2.0f;
        navs[i].pos.z = (float)(-7 * i);
        navs[i].layer = i + 1;
    }
}

static char run_hook(bool rust, int hook, const char *name, dialogue_action *action, bool via_public)
{
    char r = 0;
    pending.clear();
    switch (hook) {
    case H_LP_INIT: rust ? rs_ls_temples_lpalaceint_init() : cpp_ls_lpalaceint_init(); break;
    case H_LP_FRAME: rust ? rs_ls_temples_lpalaceint_frame() : cpp_ls_lpalaceint_frame(); break;
    case H_LP_ACTION: rust ? rs_ls_temples_lpalaceint_action(action) : cpp_ls_lpalaceint_action(action); break;
    case H_LP_USE: r = rust ? rs_ls_temples_lpalaceint_use(name) : cpp_ls_lpalaceint_use(name); break;
    case H_LP2_INIT: rust ? rs_ls_temples_lpalaceint02_init() : cpp_ls_lpalaceint02_init(); break;
    case H_LP2_FRAME: rust ? rs_ls_temples_lpalaceint02_frame() : cpp_ls_lpalaceint02_frame(); break;
    case H_LP2_LEAVE: rust ? rs_ls_temples_lpalaceint02_leave() : cpp_ls_lpalaceint02_leave(); break;
    case H_LP2_USE: r = rust ? rs_ls_temples_lpalaceint02_use(name) : cpp_ls_lpalaceint02_use(name); break;
    case H_TI2_INIT: rust ? rs_ls_temples_templeint2_init() : cpp_ls_templeint2_init(); break;
    case H_TI2_FRAME: rust ? rs_ls_temples_templeint2_frame() : cpp_ls_templeint2_frame(); break;
    case H_TI2_USE: r = rust ? rs_ls_temples_templeint2_use(name) : cpp_ls_templeint2_use(name); break;
    case H_GOTO_CREDITS: rust ? rs_ls_temples_goto_credits() : cpp_goto_credits(); break;
    case H_TI_INIT: rust ? rs_ls_temples_templeint_init() : cpp_ls_templeint_init(); break;
    case H_TI_FRAME: rust ? rs_ls_temples_templeint_frame() : cpp_ls_templeint_frame(); break;
    case H_TI_ACTION:
        if (rust)
            rs_ls_temples_templeint_action(action);
        else if (via_public)
            ls_templeint_action(action);   // the check wrapper (Rust, then the C++; the C++'s state kept)
        else
            cpp_ls_templeint_action(action);
        break;
    case H_TI_USE: r = rust ? rs_ls_temples_templeint_use(name) : cpp_ls_templeint_use(name); break;
    }
    // the continuations, in the order they were passed (they may pass more)
    for (size_t k = 0; k < pending.size() && k < 16; k++) {
        logf("-- continuation %d", (int)k);
        pending[k]();
    }
    return r;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 20000;
    unsigned long long seed = argc > 2 ? atol(argv[2]) : 1;
    freopen("NUL", "w", stdout);   // the act-2 outro's printf lines; the report goes to stderr
    static char strings[1000][16];
    for (int i = 0; i < 1000; i++) {
        snprintf(strings[i], sizeof strings[i], "L%d", i);
        localize_strings[i] = strings[i];
    }
    snprintf(strings[544], sizeof strings[544], "xp %%d!");   // a format, as "<Flece gained xp %d>"
    infos[0].species = 0x22;
    infos[1].species = 0x10;
    unsigned long long diffs = 0, by_hook[H_COUNT] = {0}, diff_hook[H_COUNT] = {0}, calls = 0;
    static char action_name_store[32];
    dialogue_action action;
    memset(&action, 0, sizeof action);
    for (long n = 0; n < cases; n++) {
        rng = 0x9e3779b97f4a7c15ull * (seed * 1000003 + n) + 1;
        rnd();
        random_world();
        repro_rand_state rs0 = { (unsigned)rnd(), 0, 0 };
        repro_rand_set(&rs0);
        int hook = rnd() % 4 == 0 ? H_LP_FRAME : (int)(rnd() % H_COUNT);   // the sneak frame has the most paths
        char name[32];
        snprintf(name, sizeof name, "%s", use_names[rnd() % (sizeof use_names / sizeof *use_names)]);
        snprintf(action_name_store, sizeof action_name_store, "%s", action_names[rnd() % (sizeof action_names / sizeof *action_names)]);
        action.name = action_name_store;
        bool via_public = coin();
        if (hook == H_LP_ACTION && rnd() % 10 == 0)
            cur_character = NULL;   // the action tests it
        unsigned long long world_seed = rng;
        world_state s0, s_cpp, s_rs;
        state_get(&s0);
        trace.clear();
        rng = world_seed;
        char r_cpp = run_hook(false, hook, name, &action, via_public);
        std::string t_cpp = trace;
        state_get(&s_cpp);
        state_set(&s0);
        trace.clear();
        rng = world_seed;
        char r_rs = run_hook(true, hook, name, &action, via_public);
        std::string t_rs = trace;
        state_get(&s_rs);
        by_hook[hook]++;
        for (char ch : t_cpp)
            calls += ch == '\n';
        bool same_state = s_cpp.b == s_rs.b;
        if (t_cpp != t_rs || !same_state || r_cpp != r_rs) {
            diffs++;
            diff_hook[hook]++;
            if (diffs <= 5) {
                fprintf(stderr, "case %ld (%s %s / %s) differs:%s%s%s\n", n, hook_names[hook], name, action_name_store,
                        t_cpp != t_rs ? " calls" : "", same_state ? "" : " state", r_cpp != r_rs ? " result" : "");
                size_t a = 0, b = 0;
                while (a < t_cpp.size() || b < t_rs.size()) {   // the first differing call
                    size_t ea = t_cpp.find('\n', a), eb = t_rs.find('\n', b);
                    std::string la = a < t_cpp.size() ? t_cpp.substr(a, ea - a) : "(end)";
                    std::string lb = b < t_rs.size() ? t_rs.substr(b, eb - b) : "(end)";
                    if (la != lb) {
                        fprintf(stderr, "  C++:  %s\n  Rust: %s\n", la.c_str(), lb.c_str());
                        break;
                    }
                    if (ea == std::string::npos || eb == std::string::npos)
                        break;
                    a = ea + 1;
                    b = eb + 1;
                }
                if (!same_state)
                    for (size_t i = 0; i < s_cpp.b.size() && i < s_rs.b.size(); i++)
                        if (s_cpp.b[i] != s_rs.b[i]) {
                            fprintf(stderr, "  state byte %zu: C++ %02x Rust %02x\n", i, s_cpp.b[i], s_rs.b[i]);
                            break;
                        }
            }
        }
        state_set(&s_cpp);
    }
    unsigned long long checks, cdiffs;
    rs_lt_check_totals(&checks, &cdiffs);
    fprintf(stderr, "ls_temples trace test (%ld cases, seed %llu): %llu differences; %llu world calls logged (C++ side)\n",
            cases, seed, diffs, calls);
    for (int h = 0; h < H_COUNT; h++)
        fprintf(stderr, "  %-14s %8llu cases %6llu differences\n", hook_names[h], by_hook[h], diff_hook[h]);
    // Coverage: every Rust function ran (the module's counters).
    static const char *const fn_names[RS_LT_FUNCTIONS] = {
        "ti2_init", "ti2_frame", "ti2_act4_cs_end", "ti2_machival_intro_cs_end", "lsf_urath_killed",
        "ti2_machival_trans1_cs_end", "lsf_joseph_killed", "ti2_machival_trans2_cs_end", "lsf_mach_killed",
        "ti2_machival_death_cs_end", "ti2_enter_forge", "ti2_enter_forge_cs_end", "goto_credits",
        "ti2_black_knight_revive", "ti2_use", "ti2_leave_temple_cs_end", "lp2_init", "lp2_frame", "lp2_sg_intro_cs_end",
        "lp2_leave", "lp2_use", "lp_init", "lp_frame", "lp_sneak_frame", "lp_guard_in_group", "lp_sneak_remark",
        "lsf_lpalaceint_talked_to_joe", "lp_king_meeting_aoqi_cs_end", "lp_meeting_with_yago_cs_end",
        "lp_king_audience_b_cs_end", "lp_talk_to_king", "lp_action", "lp_use", "ti_init", "ti_frame",
        "ti_urathmyth_cs_end", "ti_tiger_intro_cs_end", "ti_tiger_dismount_cs_end", "ti_tiger_escape_cs_end",
        "ti_act2_outro_cs_end", "ti_eavesdropping_cs_end", "ti_action", "ti_use",
    };
    int not_called = 0;
    fprintf(stderr, "Rust calls per function:");
    for (int f = 0; f < RS_LT_FUNCTIONS; f++) {
        fprintf(stderr, "%s %s %llu", f % 5 ? "," : "\n ", fn_names[f], rs_ls_temples_counters[f]);
        not_called += rs_ls_temples_counters[f] == 0;
    }
    fprintf(stderr, "\nnot called in Rust: %d; check wrappers compared on the way: %llu calls, %llu differences\n",
            not_called, checks, cdiffs);
    return diffs || cdiffs || not_called ? 1 : 0;
}
