// The trace test of tools/rust-ls_wolong-difftest.mjs (Rust port round 6, 2026-12-16; src/rust/notes/ls_wolong.md):
// the Wolong, Liangshan and Jade Temple level scripts, C++ (cpp_*, the five units under RUST_LS_WOLONG) against Rust
// (rs_ls_wolong_*, module ls_wolong), on mocks of every game function they call. Each mock logs its call with its
// arguments (floats in hex, pointers as the test's own object names, callbacks by name) and answers from a seeded
// generator, so both sides see the same world as long as they make the same calls. Per case: a random start state
// (the units' globals, level_info, game_flags, the living list, the party, the inventory), then one hook or cutscene
// end on the C++, the state put back, the same on the Rust with the same seed; the call logs, the return values and
// the end states must be equal. Not original code; no game files.
//
//   tracetest.exe CASES SEED
#include <stdio.h>
#include <stdlib.h>
#include <stdarg.h>
#include <string.h>
#include <string>
#include <algorithm>
#include <windows.h>
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/localize/localize.h"
#include "vsdk/snd/snd.h"
#include "vsdk/gr/gr.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/ai/boss_ai.h"
#include "engine/camera/camera.h"
#include "engine/effects/fx.h"
#include "engine/rendering/levelrender.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "levelscripts/script_internal.h"
#include "engine/rust/ls_wolong_rust.h"

// The units' globals.
extern bool ls_wolong_place_pending;
extern bool ls_wolong2_alert_pending;
extern GameTimer ls_wolongcaverns_trap1_timer, ls_wolongcaverns_trap2_timer, ls_wolongcaverns_ptrap_timer;
extern vector3 ls_wolongcaverns_ptrap_pos;
extern vector3 ls_wolongcaverns_spike_pos[6];
extern int ls_wolongcaverns_poisonmist_sound, ls_wolongcaverns_speartrap_sound, ls_wolongcaverns_ptrap_fx,
    ls_wolongcaverns_trap2_fx, ls_wolongcaverns_trap1_fx, ls_wolongcaverns_demilich_step, ls_wolongcaverns_demilich_state;
extern bool ls_liangshan_phoenix_serpent_done, ls_liangshan_phoenix_dead_done;
extern bool ls_jadetemple_murod_intro_done, ls_jadetemple_tiger_dead_done, ls_jadetemple_murod_dead_done,
    ls_jadetemple_tg_intro_done, ls_jadetemple_place_pending;
extern GameTimer ls_jadetemple_fade_timer, ls_jadetemple_tiger2_timer;
extern GameTimer rs_ls_wolong_wc_demilich_timer;

void exp_log(const char *fmt, ...)
{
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
static bool log_echo;   // LSW_VERBOSE: every logged call also on stderr, as it happens
static void logf(const char *fmt, ...)
{
    char buf[512];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(buf, sizeof buf, fmt, ap);
    va_end(ap);
    trace += buf;
    trace += '\n';
    if (log_echo)
        fprintf(stderr, "    %s\n", buf);
}
static const char *s(const char *p) { return p ? p : "(null)"; }

// Fake characters and players in raw storage (their constructors are not linked).
#define NCHARS 4
#define NPLAYERS 3
alignas(16) static unsigned char char_store[NCHARS][sizeof(Character)];
alignas(16) static unsigned char player_store[NPLAYERS][sizeof(Player)];
static Character *chars(int i) { return (Character *)char_store[i]; }
static Player *players(int i) { return (Player *)player_store[i]; }
static std::string cname(const void *c)
{
    if (!c)
        return "null";
    if (c == &living_list)
        return "living_list";
    for (int i = 0; i < NCHARS; i++)
        if (c == chars(i))
            return "char" + std::to_string(i);
    return "char?";
}
static std::string pname(const void *p)
{
    if (!p)
        return "null";
    if (p == &party_list)
        return "party_list";
    for (int i = 0; i < NPLAYERS; i++)
        if (p == players(i))
            return "player" + std::to_string(i);
    return "player?";
}
static const char *tname(const GameTimer *t)
{
    if (t == &ls_wolongcaverns_trap1_timer) return "trap1";
    if (t == &ls_wolongcaverns_trap2_timer) return "trap2";
    if (t == &ls_wolongcaverns_ptrap_timer) return "ptrap";
    if (t == &ls_jadetemple_fade_timer) return "jt_fade";
    if (t == &ls_jadetemple_tiger2_timer) return "jt_tiger2";
    return "demilich";   // the C++'s function-local static, or the glue's for the Rust
}
// The cutscene ends, by name (the C++'s and the Rust's are different functions doing the same thing).
struct cb_name { void (*f)(); const char *name; };
static const cb_name cb_names[] = {
    { cpp_ls_wolong2_pijian_death_cs_end, "pijian_death" }, { rs_ls_wolong_ls_wolong2_pijian_death_cs_end, "pijian_death" },
    { cpp_ls_wolong2_pijian_intro_cs_end, "pijian_intro" }, { rs_ls_wolong_ls_wolong2_pijian_intro_cs_end, "pijian_intro" },
    { cpp_ls_liangshan_serp_phnx_intro_cs_end, "serp_phnx" }, { rs_ls_wolong_ls_liangshan_serp_phnx_intro_cs_end, "serp_phnx" },
    { cpp_ls_jadetemple_tiger_ghost_intro_cs_end, "tiger_ghost" }, { rs_ls_wolong_ls_jadetemple_tiger_ghost_intro_cs_end, "tiger_ghost" },
    { cpp_ls_jadetemple_murod_intro_cs_end, "murod_intro" }, { rs_ls_wolong_ls_jadetemple_murod_intro_cs_end, "murod_intro" },
    { cpp_ls_jadetemple_murod_trans_cs_end, "murod_trans" }, { rs_ls_wolong_ls_jadetemple_murod_trans_cs_end, "murod_trans" },
    { cpp_ls_jadetemple_murod_death_cs_end, "murod_death" }, { rs_ls_wolong_ls_jadetemple_murod_death_cs_end, "murod_death" },
};
static const char *cbname(void (*f)())
{
    if (!f)
        return "none";
    for (const cb_name &c : cb_names)
        if (c.f == f)
            return c.name;
    return "unknown";
}
static navpoint *fake_nav(int k) { return (navpoint *)(0x1000 + 0x10 * k); }

// ---- The mocks (every game function the units and the glue call) ----------------------------------------------------

static int flag_bias = 50;   // per case: how often a flag reads as set (percent)
int savegame::get_flag(int level, const char *name) { int v = (int)(rnd() % 100) < flag_bias; logf("get_flag %d %s -> %d", level, name, v); return v; }
void savegame::set_flag(int level, const char *name, bool value) { logf("set_flag %d %s %d", level, name, value); }
int music_find_by_name(const char *name) { int v = rnd() % 9; logf("music_find_by_name %s -> %d", name, v); return v; }
void music_play(int index, bool loop) { logf("music_play %d %d", index, loop); }
void game_stage_set(int stage) { logf("game_stage_set %d", stage); }
int game_stage_get() { int v = 10 + rnd() % 5; logf("game_stage_get -> %d", v); return v; }
bool party_remove_member(const char *name) { bool v = coin(); logf("party_remove_member %s -> %d", name, v); return v; }
Player *party_add_member(const char *name) { Player *p = players(rnd() % NPLAYERS); logf("party_add_member %s -> %s", name, pname(p).c_str()); return p; }
Character *living_from_handle(int handle)
{
    Character *c = rnd() % 5 ? chars((unsigned)handle % NCHARS) : NULL;
    logf("living_from_handle %d -> %s", handle, cname(c).c_str());
    return c;
}
void script_npc_set_disabled(const char *name, bool disabled) { logf("npc_set_disabled %s %d", name, disabled); }
void script_npc_goto_label(const char *name, int label) { logf("npc_goto_label %s %d", name, label); }
void script_npc_talk(const char *name) { logf("npc_talk %s", name); }
bool script_npc_is_dead(const char *name) { bool v = rnd() % 4 != 0; logf("npc_is_dead %s -> %d", name, v); return v; }
bool script_npc_near_player(const char *name, float dist) { bool v = coin(); logf("npc_near_player %s %a -> %d", name, dist, v); return v; }
void script_npc_send_go(const char *name) { logf("npc_send_go %s", name); }
void script_npc_drop_loot(const char *name) { logf("npc_drop_loot %s", name); }
bool script_player_near_navpoint(const char *navpoint, float dist) { bool v = coin(); logf("near %s %a -> %d", navpoint, dist, v); return v; }
bool script_check_navpoint(int index, const char *navpoint, float dist) { bool v = coin(); logf("check_navpoint %d %s %a -> %d", index, navpoint, dist, v); return v; }
int script_object_find(const char *name) { int v = (int)(rnd() % 5) - 1; logf("object_find %s -> %d", name, v); return v; }
Character *script_object_find_character(const char *name)
{
    Character *c = rnd() % 4 ? chars(rnd() % NCHARS) : NULL;
    logf("object_find_character %s -> %s", name, cname(c).c_str());
    return c;
}
void script_party_member_say(const char *name, const char *text, float time) { logf("party_member_say %s %s %a", name, s(text), time); }
void script_play_cutscene(const char *name, void (*done)()) { logf("play_cutscene %s %s", name, cbname(done)); }
void level_trigger_set_exit(const char *name, const char *script) { logf("trigger_set_exit %s %s", name, s(script)); }
void level_trigger_set_script_use(const char *name, const char *script) { logf("trigger_set_script_use %s %s", name, s(script)); }
navpoint *navpoint_find(const char *name) { int k = rnd() % 4; logf("navpoint_find %s -> nav%d", name, k); return fake_nav(k); }
void Character::place_at_marker(navpoint *marker) { logf("place_at_marker %s %p", cname(this).c_str(), (void *)marker); }
int party_count_item_by_name(const char *name) { int v = rnd() % 3; logf("count_item %s -> %d", name, v); return v; }
int conversation::set_topic_available(const char *speaker_name, const char *topic_name, bool available)
{
    int v = rnd() % 3;
    logf("set_topic_available %s %s %d -> %d", speaker_name, topic_name, available, v);
    return v;
}
bool conversation_controller::is_idle() { bool v = coin(); logf("conversation_is_idle -> %d", v); return v; }
void hud_show_message(const char *text) { logf("hud_show_message %s", s(text)); }
void Character::resurrect() { logf("resurrect %s", cname(this).c_str()); }
bool Character::add_hp(float delta, int source, int a, bool from_net)
{
    bool v = coin();
    logf("add_hp %s %a %d %d %d -> %d", cname(this).c_str(), delta, source, a, from_net, v);
    return v;
}
void Character::play_flinch(int variant) { logf("play_flinch %s %d", cname(this).c_str(), variant); }
void Character::status_effect_add(int status, int ms, int spell, float value, int source, bool permanent)
{
    logf("status_effect_add %s %d %d %d %a %d %d", cname(this).c_str(), status, ms, spell, value, source, permanent);
}
bool Character::has_status(int status) { bool v = coin(); logf("has_status %s %d -> %d", cname(this).c_str(), status, v); return v; }
void Character::get_hit_by_spell(int spell, int source, vector3 *pos, matrix *orient, int source_type, ItemType *item,
                                 float power, int preloaded)
{
    logf("get_hit_by_spell %s %d %d %p %p %d %p %a %d", cname(this).c_str(), spell, source, (void *)pos, (void *)orient,
         source_type, (void *)item, power, preloaded);
}
GameTimer::GameTimer() { value = -1; }
void GameTimer::invalidate() { logf("timer_invalidate %s", tname(this)); }
bool GameTimer::elapsed() { bool v = coin(); logf("timer_elapsed %s -> %d", tname(this), v); return v; }
bool GameTimer::valid() { bool v = coin(); logf("timer_valid %s -> %d", tname(this), v); return v; }
void GameTimer::SetTimeout(int ms) { logf("timer_set %s %d", tname(this), ms); }
static vector3 nav_pos[8];
bool navpoint_get_position(const char *name, vector3 *pos, matrix *orient)
{
    bool v = rnd() % 8 != 0;
    if (v)
        *pos = nav_pos[rnd() % 8];
    logf("navpoint_get_position %s -> %d", name, v);
    return v;
}
void fx_disable_by_effect_name(const char *name) { logf("fx_disable_by_effect_name %s", name); }
int fx_create_world(const char *effect, bool flag) { int v = (int)(rnd() % 50) - 1; logf("fx_create_world %s %d -> %d", effect, flag, v); return v; }
int snd_get_handle(const char *name, float min_range, float volume, float rolloff, int group, bool from_start)
{
    int v = (int)(rnd() % 40) - 1;
    logf("snd_get_handle %s %a %a %a %d %d -> %d", name, min_range, volume, rolloff, group, from_start, v);
    return v;
}
int snd_load(int handle, bool streamed) { logf("snd_load %d %d", handle, streamed); return 0; }
int snd_play(int handle, float volume, float pan, int a, int unused) { logf("snd_play %d %a %a %d %d", handle, volume, pan, a, unused); return 0; }
void empty_frame_hook_40acc0() { logf("empty_frame_hook"); }
void script_disable_player_input() { logf("disable_player_input"); }
void script_enable_player_input() { logf("enable_player_input"); }
void gr_fade_out(int ms) { logf("gr_fade_out %d", ms); }
void gr_fade_in(int ms) { logf("gr_fade_in %d", ms); }
float gr_get_fade_level()
{
    unsigned k = rnd() % 4;
    float v = k == 0 ? 0.5f : k == 3 ? 0.99999994f : 1.0f;
    logf("gr_get_fade_level -> %a", v);
    return v;
}
void script_place_party_at_starts() { logf("place_party_at_starts entry %d", level_entry_point); }
void camera::set_target(Character *c) { logf("camera_set_target %s", cname(c).c_str()); }
void camera::snap_to_target(bool update_target, bool full) { logf("camera_snap %d %d", update_target, full); }
void script_eleh_strip_party_gear(bool strip) { logf("eleh_strip_party_gear %d", strip); }
void lobjs_hide_by_prefix(const char *prefix) { logf("lobjs_hide %s", prefix); }
void door_apply_saved_state(const char *name, bool open) { logf("door_apply_saved_state %s %d", name, open); }
void serpent_set_solo(Character *rider) { logf("serpent_set_solo %s", cname(rider).c_str()); }
void phoenix_set_solo(Character *rider) { logf("phoenix_set_solo %s", cname(rider).c_str()); }
void tiger_set_solo(Character *rider) { logf("tiger_set_solo %s", cname(rider).c_str()); }
void ghost_set_solo(Character *rider) { logf("ghost_set_solo %s", cname(rider).c_str()); }
void ghost_minions_deactivate() { logf("ghost_minions_deactivate"); }
int interface_get_screen() { int v = rnd() % 6; logf("interface_get_screen -> %d", v); return v; }
void interface_set_screen(int id, void *arg) { logf("interface_set_screen %d %p", id, arg); }
void gameseq_set_state(int state)
{
    logf("gameseq_set_state %d (%s / %s / %s / %d)", state, level_filename, level_script_name, level_prev_filename, level_entry_point);
}
void script_party_acquire_item(const char *name, int count) { logf("acquire_item %s %d", name, count); }
int item_type_find(const char *name) { int v = (int)(rnd() % 6) - 1; logf("item_type_find %s -> %d", name, v); return v; }
int party_inventory_find_type(ItemType *type)
{
    long long k = (long long)(((char *)type - (char *)item_types) / (long long)sizeof(ItemType));
    int v = (int)(rnd() % 6) - 1;
    logf("party_inventory_find_type type%lld -> %d", k, v);
    return v;
}
void party_inventory_remove(int slot, bool free_item, int sort) { logf("party_inventory_remove %d %d %d", slot, free_item, sort); }
void item_get_display_name(char *buf, ItemType *type)
{
    long long k = (long long)(((char *)type - (char *)item_types) / (long long)sizeof(ItemType));
    snprintf(buf, 256, "Item%lld-%u", k, rnd() % 100);
    logf("item_get_display_name type%lld -> %s", k, buf);
}
void dialogue_show_line(const char *text, int kind, conversation_slot *talker) { logf("dialogue_show_line %s %d %p", s(text), kind, (void *)talker); }

// ---- The state compared and restored --------------------------------------------------------------------------------

struct world_state {
    bool b[11];
    int timers[6];
    vector3 ptrap, spikes[6];
    int ints[7];
    int music, entry;
    char names[3][32];
    bool event_active;
    int inv[8];
};
static void state_get(world_state *w)
{
    memset(w, 0, sizeof *w);
    w->b[0] = ls_wolong_place_pending;
    w->b[1] = ls_wolong2_alert_pending;
    w->b[2] = ls_liangshan_phoenix_serpent_done;
    w->b[3] = ls_liangshan_phoenix_dead_done;
    w->b[4] = ls_jadetemple_murod_intro_done;
    w->b[5] = ls_jadetemple_tiger_dead_done;
    w->b[6] = ls_jadetemple_murod_dead_done;
    w->b[7] = ls_jadetemple_tg_intro_done;
    w->b[8] = ls_jadetemple_place_pending;
    w->timers[0] = ls_wolongcaverns_trap1_timer.value;
    w->timers[1] = ls_wolongcaverns_trap2_timer.value;
    w->timers[2] = ls_wolongcaverns_ptrap_timer.value;
    w->timers[3] = ls_jadetemple_fade_timer.value;
    w->timers[4] = ls_jadetemple_tiger2_timer.value;
    w->ptrap = ls_wolongcaverns_ptrap_pos;
    memcpy(w->spikes, ls_wolongcaverns_spike_pos, sizeof w->spikes);
    w->ints[0] = ls_wolongcaverns_poisonmist_sound;
    w->ints[1] = ls_wolongcaverns_speartrap_sound;
    w->ints[2] = ls_wolongcaverns_ptrap_fx;
    w->ints[3] = ls_wolongcaverns_trap2_fx;
    w->ints[4] = ls_wolongcaverns_trap1_fx;
    w->ints[5] = ls_wolongcaverns_demilich_step;
    w->ints[6] = ls_wolongcaverns_demilich_state;
    w->music = level_music;
    w->entry = level_entry_point;
    memcpy(w->names[0], level_filename, 32);
    memcpy(w->names[1], level_script_name, 32);
    memcpy(w->names[2], level_prev_filename, 32);
    w->event_active = level_script_event_active;
    for (int i = 0; i < 8; i++)
        w->inv[i] = party_inventory[i].count;
}
static void state_set(const world_state *w)
{
    ls_wolong_place_pending = w->b[0];
    ls_wolong2_alert_pending = w->b[1];
    ls_liangshan_phoenix_serpent_done = w->b[2];
    ls_liangshan_phoenix_dead_done = w->b[3];
    ls_jadetemple_murod_intro_done = w->b[4];
    ls_jadetemple_tiger_dead_done = w->b[5];
    ls_jadetemple_murod_dead_done = w->b[6];
    ls_jadetemple_tg_intro_done = w->b[7];
    ls_jadetemple_place_pending = w->b[8];
    ls_wolongcaverns_trap1_timer.value = w->timers[0];
    ls_wolongcaverns_trap2_timer.value = w->timers[1];
    ls_wolongcaverns_ptrap_timer.value = w->timers[2];
    ls_jadetemple_fade_timer.value = w->timers[3];
    ls_jadetemple_tiger2_timer.value = w->timers[4];
    ls_wolongcaverns_ptrap_pos = w->ptrap;
    memcpy(ls_wolongcaverns_spike_pos, w->spikes, sizeof w->spikes);
    ls_wolongcaverns_poisonmist_sound = w->ints[0];
    ls_wolongcaverns_speartrap_sound = w->ints[1];
    ls_wolongcaverns_ptrap_fx = w->ints[2];
    ls_wolongcaverns_trap2_fx = w->ints[3];
    ls_wolongcaverns_trap1_fx = w->ints[4];
    ls_wolongcaverns_demilich_step = w->ints[5];
    ls_wolongcaverns_demilich_state = w->ints[6];
    level_music = w->music;
    level_entry_point = w->entry;
    memcpy(level_filename, w->names[0], 32);
    memcpy(level_script_name, w->names[1], 32);
    memcpy(level_prev_filename, w->names[2], 32);
    level_script_event_active = w->event_active;
    for (int i = 0; i < 8; i++)
        party_inventory[i].count = w->inv[i];
}

// ---- The hooks ------------------------------------------------------------------------------------------------------

// dialogue_action::name is a 32-bit pointer in the 64-bit build (PTR32, the game's conversation pool is low memory), so the
// action names are copied to a buffer below 4 GiB.
static char *low_names[64];
static void low_names_init();
static const char *const use_names[] = {
    "wolongcaverns", "WolongCaverns", "worldmap1", "WORLDMAP1", "Plant01-", "Plant01-07", "plant01-x", "Plant01",
    "Plant02-01", "SkeletonSummoner", "skeletonsummoner", "Switch-01", "Switch-02", "Switch-03", "Switch-04",
    "switch-03", "Switch-05", "wolong", "", "x",
};
static const char *const action_names[] = {
    "AddRosalind", "addrosalind", "CheckItems", "GotDraught", "FollowMe", "Charge", "JekharJoin", "CheckStatue",
    "MazeEnd", "MazeStart", "mazeend", "LichHostile", "EnemyAttack", "CurePoison", "GotRing", "OniHostile",
    "EndCutscene", "CheckScales", "LoseScales", "losescales", "Nothing", "",
};
static const char *const script_names[] = {
    "wolong2", "WOLONG2", "wolong2_v2", "jadetemple", "jadetemple_v2", "JadeTemple_V2", "wolong", "x",
};

enum { H_INIT, H_FRAME, H_USE, H_ACTION, H_COUNT };
static const char *const level_names[5] = { "wolong", "wolong2", "caverns", "liangshan", "jadetemple" };
static const char *const hook_names[H_COUNT] = { "init", "frame", "use", "action" };

// Runs hook h of level l (or cutscene end e >= 0) on one side; returns use's result.
static char run(bool rust, int l, int h, int e, const char *name, dialogue_action *a)
{
    if (e >= 0) {
        switch (e) {
        case 0: rust ? rs_ls_wolong_ls_wolong2_pijian_death_cs_end() : cpp_ls_wolong2_pijian_death_cs_end(); break;
        case 1: rust ? rs_ls_wolong_ls_wolong2_pijian_intro_cs_end() : cpp_ls_wolong2_pijian_intro_cs_end(); break;
        case 2: rust ? rs_ls_wolong_ls_liangshan_serp_phnx_intro_cs_end() : cpp_ls_liangshan_serp_phnx_intro_cs_end(); break;
        case 3: rust ? rs_ls_wolong_ls_jadetemple_tiger_ghost_intro_cs_end() : cpp_ls_jadetemple_tiger_ghost_intro_cs_end(); break;
        case 4: rust ? rs_ls_wolong_ls_jadetemple_murod_intro_cs_end() : cpp_ls_jadetemple_murod_intro_cs_end(); break;
        case 5: rust ? rs_ls_wolong_ls_jadetemple_murod_trans_cs_end() : cpp_ls_jadetemple_murod_trans_cs_end(); break;
        case 6: rust ? rs_ls_wolong_ls_jadetemple_murod_death_cs_end() : cpp_ls_jadetemple_murod_death_cs_end(); break;
        }
        return 0;
    }
#define SIDE(c, r) (rust ? (r) : (c))
    switch (l * 4 + h) {
    case 0 * 4 + H_INIT: SIDE(cpp_ls_wolong_init(), rs_ls_wolong_ls_wolong_init()); break;
    case 0 * 4 + H_FRAME: SIDE(cpp_ls_wolong_frame(), rs_ls_wolong_ls_wolong_frame()); break;
    case 0 * 4 + H_USE: return SIDE(cpp_ls_wolong_use(name), rs_ls_wolong_ls_wolong_use(name));
    case 0 * 4 + H_ACTION: SIDE(cpp_ls_wolong_action(a), rs_ls_wolong_ls_wolong_action(a)); break;
    case 1 * 4 + H_INIT: SIDE(cpp_ls_wolong2_init(), rs_ls_wolong_ls_wolong2_init()); break;
    case 1 * 4 + H_FRAME: SIDE(cpp_ls_wolong2_frame(), rs_ls_wolong_ls_wolong2_frame()); break;
    case 1 * 4 + H_USE: return SIDE(cpp_ls_wolong2_use(name), rs_ls_wolong_ls_wolong2_use(name));
    case 1 * 4 + H_ACTION: SIDE(cpp_ls_wolong2_action(a), rs_ls_wolong_ls_wolong2_action(a)); break;
    case 2 * 4 + H_INIT: SIDE(cpp_ls_wolongcaverns_init(), rs_ls_wolong_ls_wolongcaverns_init()); break;
    case 2 * 4 + H_FRAME: SIDE(cpp_ls_wolongcaverns_frame(), rs_ls_wolong_ls_wolongcaverns_frame()); break;
    case 2 * 4 + H_USE: return SIDE(cpp_ls_wolongcaverns_use(name), rs_ls_wolong_ls_wolongcaverns_use(name));
    case 2 * 4 + H_ACTION: SIDE(cpp_ls_wolongcaverns_action(a), rs_ls_wolong_ls_wolongcaverns_action(a)); break;
    case 3 * 4 + H_INIT: SIDE(cpp_ls_liangshan_init(), rs_ls_wolong_ls_liangshan_init()); break;
    case 3 * 4 + H_FRAME: SIDE(cpp_ls_liangshan_frame(), rs_ls_wolong_ls_liangshan_frame()); break;
    case 3 * 4 + H_USE: return SIDE(cpp_ls_liangshan_use(name), rs_ls_wolong_ls_liangshan_use(name));
    case 3 * 4 + H_ACTION: SIDE(cpp_ls_liangshan_action(a), rs_ls_wolong_ls_liangshan_action(a)); break;
    case 4 * 4 + H_INIT: SIDE(cpp_ls_jadetemple_init(), rs_ls_wolong_ls_jadetemple_init()); break;
    case 4 * 4 + H_FRAME: SIDE(cpp_ls_jadetemple_frame(), rs_ls_wolong_ls_jadetemple_frame()); break;
    case 4 * 4 + H_USE: break;   // jadetemple's use hook is ls_test_use (not this module)
    case 4 * 4 + H_ACTION: SIDE(cpp_ls_jadetemple_action(a), rs_ls_wolong_ls_jadetemple_action(a)); break;
    }
#undef SIDE
    return 0;
}

// A position near p: about r away, a few float steps either side of the radius (the double sum against the float
// rounding of the sum), or anywhere within 2r.
static vector3 near_point(const vector3 &p, float r)
{
    vector3 v;
    float ang = (float)(rnd() % 6283) / 1000.0f;
    float d;
    if (rnd() % 3) {
        d = r;
        unsigned bits;
        memcpy(&bits, &d, 4);
        bits += (int)(rnd() % 9) - 4;
        memcpy(&d, &bits, 4);
    } else {
        d = (float)(rnd() % 2000) / 1000.0f * r;
    }
    v.x = p.x + d * __builtin_cosf(ang);
    v.y = p.y + (rnd() % 4 ? 0.0f : (float)(rnd() % 100) / 1000.0f);
    v.z = p.z + d * __builtin_sinf(ang);
    return v;
}

static void low_names_init()
{
    char *low = NULL;
    for (unsigned long long at = 0x10000000; !low && at < 0x80000000ull; at += 0x1000000)
        low = (char *)VirtualAlloc((void *)at, 0x10000, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    if (!low || (unsigned long long)low >= 0x100000000ull) {
        printf("no memory below 4 GiB for the action names\n");
        exit(2);
    }
    char *q = low;
    for (size_t i = 0; i < sizeof action_names / sizeof action_names[0]; i++) {
        strcpy(q, action_names[i]);
        low_names[i] = q;
        q += strlen(q) + 1;
    }
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 20000;
    unsigned long long seed = argc > 2 ? atol(argv[2]) : 1;
    bool verbose = getenv("LSW_VERBOSE") != NULL;   // one line per case on stderr (to find a crashing case)
    log_echo = verbose;
    if (verbose)
        fprintf(stderr, "sizeof(Character) %zu, sizeof(Player) %zu\n", sizeof(Character), sizeof(Player));
    static char strings[1000][8];
    for (int i = 0; i < 1000; i++) {
        snprintf(strings[i], sizeof strings[i], "L%d", i);
        localize_strings[i] = strings[i];
    }
    strcpy(strings[475], "<%s>");
    low_names_init();
    // the living list: sentinel -> char 0 -> ... -> char N-1 -> sentinel
    living_list.live_next = chars(0);
    for (int i = 0; i < NCHARS; i++)
        chars(i)->live_next = i + 1 < NCHARS ? chars(i + 1) : &living_list;
    // the party list: sentinel -> player 0 -> ... -> sentinel
    party_list.next = players(0);
    for (int i = 0; i < NPLAYERS; i++)
        players(i)->next = i + 1 < NPLAYERS ? players(i + 1) : &party_list;
    unsigned long long diffs = 0, calls = 0, by_hook[5][H_COUNT] = {{0}}, by_end[7] = {0};
    for (long n = 0; n < cases; n++) {
        rng = 0x9e3779b97f4a7c15ull * (seed * 1000003 + n) + 1;
        rnd();
        // a random start state
        flag_bias = rnd() % 3 == 0 ? 50 : rnd() % 2 ? 15 : 85;
        cur_level_index = rnd() % 40;
        game_flags = (coin() ? GF_CUTSCENE : 0) | (coin() ? GF_CONVERSATION : 0);
        level_music = rnd() % 9;
        level_entry_point = rnd() % 6;
        level_script_event_active = coin();
        snprintf(level_filename, 32, "file%u", rnd() % 10);
        snprintf(level_prev_filename, 32, "prev%u", rnd() % 10);
        snprintf(level_script_name, 32, "%s", script_names[rnd() % (sizeof script_names / sizeof script_names[0])]);
        ls_wolong_place_pending = coin();
        ls_wolong2_alert_pending = coin();
        ls_liangshan_phoenix_serpent_done = coin();
        ls_liangshan_phoenix_dead_done = coin();
        ls_jadetemple_murod_intro_done = coin();
        ls_jadetemple_tiger_dead_done = coin();
        ls_jadetemple_murod_dead_done = coin();
        ls_jadetemple_tg_intro_done = coin();
        ls_jadetemple_place_pending = coin();
        ls_wolongcaverns_demilich_step = rnd() % 4 ? (int)(rnd() % 4) : 0;
        ls_wolongcaverns_demilich_state = (int)(rnd() % 4);
        ls_wolongcaverns_speartrap_sound = rnd() % 30;
        ls_wolongcaverns_poisonmist_sound = rnd() % 30;
        for (int i = 0; i < 8; i++) {
            nav_pos[i].x = (float)(rnd() % 4000) / 100.0f - 20.0f;
            nav_pos[i].y = (float)(rnd() % 400) / 100.0f;
            nav_pos[i].z = (float)(rnd() % 4000) / 100.0f - 20.0f;
        }
        for (int i = 0; i < 6; i++)
            ls_wolongcaverns_spike_pos[i] = nav_pos[rnd() % 8];
        ls_wolongcaverns_ptrap_pos = nav_pos[rnd() % 8];
        for (int i = 0; i < NCHARS; i++) {
            Character *c = chars(i);
            c->type = rnd() % 3 ? 7 : 3;
            c->flags = rnd() % 4 ? 0 : 0x400;
            c->handle = (int)(rnd() % 8);
            unsigned k = rnd() % 4;
            if (k == 0)
                c->pos = near_point(ls_wolongcaverns_ptrap_pos, 2.0f);
            else if (k == 1)
                c->pos = near_point(ls_wolongcaverns_spike_pos[rnd() % 3], 3.0f);
            else if (k == 2)
                c->pos = near_point(ls_wolongcaverns_spike_pos[3 + rnd() % 3], 4.0f);
            else
                c->pos = nav_pos[rnd() % 8];
        }
        for (int i = 0; i < NPLAYERS; i++)
            players(i)->handle = (int)(rnd() % 8) - 1;
        cur_character = chars(rnd() % NCHARS);
        for (int i = 0; i < 8; i++)
            party_inventory[i].count = (int)(rnd() % 4);
        int l = rnd() % 5, h = rnd() % H_COUNT, e = rnd() % 12 == 0 ? (int)(rnd() % 7) : -1;
        if (h != H_FRAME && rnd() % 3 == 0)   // frames are most of the game: more of them
            h = H_FRAME;
        char name[40];
        snprintf(name, sizeof name, "%s", use_names[rnd() % (sizeof use_names / sizeof use_names[0])]);
        dialogue_action act;
        memset(&act, 0, sizeof act);
        act.name = low_names[rnd() % (sizeof action_names / sizeof action_names[0])];
        dialogue_action *a = &act;
        unsigned long long world_seed = rng;
        if (verbose)
            fprintf(stderr, "case %ld: level %d hook %d end %d use %s action %s script %s\n", n, l, h, e, name, (const char *)act.name,
                    level_script_name);
        world_state s0, s_cpp, s_rs;
        state_get(&s0);
        // the C++
        trace.clear();
        rng = world_seed;
        char r_cpp = run(false, l, h, e, name, a);
        if (verbose)
            fprintf(stderr, "  C++ done; its log:\n%s", trace.c_str());
        if (verbose)
            for (int i = 0; i < NCHARS; i++)
                for (int k = 0; k < 6; k++) {
                    const vector3 &p = chars(i)->pos, &q = s0.spikes[k];
                    float dx = p.x - q.x, dy = p.y - q.y, dz = p.z - q.z;
                    double sum = (double)dx * dx + (double)dy * dy + (double)dz * dz;
                    fprintf(stderr, "  char%d spike%d sum %.17g\n", i, k, sum);
                }
        std::string t_cpp = trace;
        state_get(&s_cpp);
        // the Rust, from the same state and seed
        state_set(&s0);
        trace.clear();
        rng = world_seed;
        char r_rs = run(true, l, h, e, name, a);
        if (verbose)
            fprintf(stderr, "  Rust done\n");
        std::string t_rs = trace;
        state_get(&s_rs);
        if (e >= 0)
            by_end[e]++;
        else
            by_hook[l][h]++;
        calls += std::count(t_cpp.begin(), t_cpp.end(), '\n');
        bool same_state = !memcmp(&s_cpp, &s_rs, sizeof s_cpp);
        if (t_cpp != t_rs || !same_state || r_cpp != r_rs) {
            diffs++;
            if (diffs <= 5) {
                printf("case %ld (%s %s%s%s%s) differs:%s%s%s\n", n, e >= 0 ? "cs_end" : level_names[l],
                       e >= 0 ? "" : hook_names[h], h == H_USE ? " " : "", h == H_USE ? name : "",
                       h == H_ACTION ? (const char *)act.name : "", t_cpp != t_rs ? " calls" : "", same_state ? "" : " state",
                       r_cpp != r_rs ? " result" : "");
                size_t x = 0, y = 0;
                while (x < t_cpp.size() || y < t_rs.size()) {   // the first differing call
                    size_t ex = t_cpp.find('\n', x), ey = t_rs.find('\n', y);
                    std::string lx = x < t_cpp.size() ? t_cpp.substr(x, ex - x) : "(end)";
                    std::string ly = y < t_rs.size() ? t_rs.substr(y, ey - y) : "(end)";
                    if (lx != ly) {
                        printf("  C++:  %s\n  Rust: %s\n", lx.c_str(), ly.c_str());
                        break;
                    }
                    x = ex == std::string::npos ? t_cpp.size() : ex + 1;
                    y = ey == std::string::npos ? t_rs.size() : ey + 1;
                }
            }
        }
        state_set(&s_cpp);
    }
    printf("ls_wolong trace test (%ld cases, seed %llu): %llu differences; %llu world calls logged (C++ side)\n", cases, seed,
           diffs, calls);
    printf("cases per level and hook:");
    for (int l = 0; l < 5; l++)
        for (int h = 0; h < H_COUNT; h++)
            printf(" %s.%s %llu", level_names[l], hook_names[h], by_hook[l][h]);
    printf("; cutscene ends:");
    for (int e = 0; e < 7; e++)
        printf(" %llu", by_end[e]);
    printf("\n");
    // which Rust functions ran (the counters; every one must have)
    int never = 0;
    printf("Rust functions never run:");
    for (int f = 0; f < RS_LSW_FUNCTIONS; f++)
        if (!rs_ls_wolong_counters[f]) {
            printf(" %d", f);
            never++;
        }
    printf(never ? "\n" : " none\n");
    printf("events: scales lost %llu, traps fired %llu\n", rs_ls_wolong_counters[RS_LSW_FUNCTIONS],
           rs_ls_wolong_counters[RS_LSW_FUNCTIONS + 1]);
    return diffs ? 1 : 0;
}
