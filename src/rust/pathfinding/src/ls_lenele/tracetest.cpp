// The trace test of tools/rust-ls_lenele-difftest.mjs (Rust port round 6, 2026-12-16): every one of the 72 ported
// functions of the Masad, Lenele, Eleh and test level scripts, C++ (cpp_*, the 13 units under RUST_LS_LENELE) against
// Rust (rs_ls_lenele_*, module ls_lenele), on mocks of every game function they and the glue's shims call. Each mock
// logs its call with its arguments (floats in hex) and answers from a seeded generator, so both sides see the same
// world as long as they make the same calls. Per case: a random start state (the units' globals, the level names,
// game_flags, the party, the cheats, the lobjs, the inventory), then one function on the C++, the cutscene
// continuations it handed to script_play_cutscene run in order, the state put back, the same on the Rust with the
// same seed; the call logs and the end states must be equal. Not original code; no game files.
//
//   tracetest.exe CASES SEED
// Prints one line per function ("<name> <cases> cases <differences> differences") and the total; exit code 1 when
// anything differs.
#include <stdio.h>
#include <stdlib.h>
#include <stdarg.h>
#include <string.h>
#include <string>
#include <algorithm>
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/localize/localize.h"
#include "vsdk/gr/gr.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/camera/camera.h"
#include "engine/rendering/levelrender.h"
#include "engine/rendering/unnamed_snow_0x4946a0.h"
#include "engine/s3d/s3d.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/player/player.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "levelscripts/script_internal.h"
#include "engine/rust/ls_lenele_rust.h"

// The units' globals.
extern bool ls_masad_barb_done, ls_masad_barb_music_done;
extern int ls_lenele3d_unused_9dc;
extern bool ls_eleh_go_top, ls_eleh_go_ground, ls_eleh_go_bottom, ls_eleh_join_joseph;
extern int ls_eleh_cutscene_state;
extern bool ls_test_saved_max_skills, ls_test_saved_all_summons;
extern "C" void rs_ls_lenele_check_totals(unsigned long long *checks, unsigned long long *diffs);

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
    char buf[512];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(buf, sizeof buf, fmt, ap);
    va_end(ap);
    trace += buf;
    trace += '\n';
}
static const char *s(const char *p) { return p ? p : "(null)"; }

// Fake objects: raw storage (their constructors are not linked), identified in the log by index.
#define NCHARS 4
alignas(16) static unsigned char char_store[NCHARS][sizeof(Character)];
static Character *chars(int i) { return (Character *)char_store[i]; }
static int char_id(const void *p)
{
    for (int i = 0; i < NCHARS; i++)
        if (p == char_store[i])
            return i;
    return p == &living_list ? 9 : p ? 99 : -1;
}
static item_info fake_items[4];
static int item_id(const void *p)
{
    for (int i = 0; i < 4; i++)
        if (p == &fake_items[i])
            return i;
    return p ? 99 : -1;
}
static item_info *some_item() { int k = rnd() % 5; return k == 4 ? NULL : &fake_items[k]; }
alignas(16) static unsigned char player_store[3][sizeof(Player)];
static navpoint *fake_navs[2] = { (navpoint *)0x1000, (navpoint *)0x2000 };
#define NLOBJS 4
alignas(16) static unsigned char lobj_raw[(NLOBJS + 1) * sizeof(lobj)];   // raw: lobj() is not linked
#define lobj_store ((lobj *)lobj_raw)   // lobjs = lobj_store + 1, so masad's lobjs[-1] is lobj_store[0]
alignas(16) static unsigned char door_store[NLOBJS][sizeof(door_info)];
static int lobj_id(const void *p) { return (int)((const lobj *)p - lobj_store) - 1; }

// The pending continuations of script_play_cutscene, run after the case's function.
static void (*pending[8])();
static int npending;

// ---- The mocks (every game function the units and the glue call) -----------------------------------------------------

int savegame::get_flag(int level, const char *name) { int v = rnd() % 3 == 0; logf("get_flag %d %s -> %d", level, name, v); return v; }
void savegame::set_flag(int level, const char *name, bool value) { logf("set_flag %d %s %d", level, name, value); }
void savegame::two_stage_get(bool *open, bool *locked, lobj *obj)
{
    *open = coin();
    *locked = coin();
    logf("two_stage_get lobj %d -> %d %d", lobj_id(obj), *open, *locked);
}
void savegame::two_stage_set(bool open, bool locked, lobj *obj) { logf("two_stage_set %d %d lobj %d", open, locked, lobj_id(obj)); }
int music_find_by_name(const char *name) { int v = rnd() % 9; logf("music_find %s -> %d", name, v); return v; }
void music_play(int index, bool loop) { logf("music_play %d %d", index, loop); }
void game_stage_set(int stage) { logf("game_stage_set %d", stage); }
int game_stage_get() { int v = rnd() % 24; logf("game_stage_get -> %d", v); return v; }
void fx_disable_by_effect_name(const char *name) { logf("fx_disable %s", name); }
void door_apply_saved_state(const char *name, bool open) { logf("door_apply %s %d", name, open); }
int lobj_find_by_name(const char *name) { int v = (int)(rnd() % (NLOBJS + 1)) - 1; logf("lobj_find %s -> %d", name, v); return v; }
door_info *door_from_lobj(lobj *l)
{
    int k = rnd() % NLOBJS;
    logf("door_from_lobj %d -> %d", lobj_id(l), k);
    return (door_info *)door_store[k];
}
void quaternion::to_matrix_b(matrix *out) const
{
    logf("to_matrix_b %a %a %a %a", x, y, z, w);
    memset(out, 0, sizeof *out);
    memcpy(out, this, sizeof *this < sizeof *out ? sizeof *this : sizeof *out);
}
void level_trigger_set_script_use(const char *name, const char *script) { logf("trig_use %s %s", s(name), s(script)); }
void level_trigger_set_exit(const char *name, const char *script) { logf("trig_exit %s %s", s(name), s(script)); }
void level_trigger_set_script_use_by_refname(const char *ref_name) { logf("trig_use_ref %s", ref_name); }
void level_trigger_set_exit_by_refname(const char *ref_name) { logf("trig_exit_ref %s", ref_name); }
void gameseq_set_state(int state) { logf("gameseq_set_state %d", state); }
bool script_npc_near_player(const char *name, float dist) { bool v = coin(); logf("npc_near_player %s %a -> %d", name, dist, v); return v; }
void script_npc_goto_label(const char *name, int label) { logf("npc_goto_label %s %d", name, label); }
void script_npc_talk(const char *name) { logf("npc_talk %s", name); }
bool script_npc_is_dead(const char *name) { bool v = rnd() % 4 != 0; logf("npc_is_dead %s -> %d", name, v); return v; }
void script_npc_send_go(const char *name) { logf("npc_send_go %s", name); }
void script_npc_set_disabled(const char *name, bool disabled) { logf("npc_set_disabled %s %d", name, disabled); }
bool conversation_controller::is_idle() { bool v = coin(); logf("conversation_idle -> %d", v); return v; }
bool script_player_near_navpoint(const char *navpoint, float dist) { bool v = coin(); logf("near %s %a -> %d", navpoint, dist, v); return v; }
item_info *item_create_by_name(const char *name) { item_info *v = some_item(); logf("item_create %s -> %d", name, item_id(v)); return v; }
void character_equip_item(item_info **out_old1, item_info **out_old2, Character *c, int slot, item_info *item)
{
    *out_old1 = some_item();
    *out_old2 = some_item();
    logf("equip char %d slot %d item %d -> %d %d", char_id(c), slot, item_id(item), item_id(*out_old1), item_id(*out_old2));
}
void party_inventory_add_item(item_info *item, int count, int sort) { logf("inventory_add %d %d %d", item_id(item), count, sort); }
void script_play_cutscene(const char *name, void (*done)())
{
    logf("play_cutscene %s %d", name, done != NULL);
    if (done && npending < 8)
        pending[npending++] = done;
}
void Character::set_ai_active(int on) { logf("set_ai_active char %d %d", char_id(this), on); }
void script_party_member_say(const char *name, const char *text, float time) { logf("member_say %s [%s] %a", name, s(text), time); }
bool navpoint_get_position(const char *name, vector3 *pos, matrix *orient)
{
    bool v = rnd() % 4 != 0;
    if (v) {
        pos->x = 1.5f, pos->y = 2.5f, pos->z = -3.0f;
        memset(orient, 0, sizeof *orient);
    }
    logf("navpoint_get_position %s -> %d", name, v);
    return v;
}
void camera::cut_to_view_stub(vector3 *pos, matrix3 *orient, float distance, float a, float b)
{
    logf("cut_to_view_stub %a %a %a", distance, a, b);   // the stub reads neither pos nor orient
}
int party_count_item_by_name(const char *name) { int v = rnd() % 4 == 0 ? 0 : rnd() % 8; logf("count_item %s -> %d", name, v); return v; }
int conversation::set_topic_available(const char *speaker_name, const char *topic_name, bool available)
{
    logf("set_topic %s %s %d", speaker_name, topic_name, available);
    return 0;
}
bool party_remove_member(const char *name) { logf("party_remove %s", name); return coin(); }
Player *party_add_member(const char *name)
{
    int k = rnd() % 3;
    Player *p = (Player *)player_store[k];
    p->handle = 100 + k;
    logf("party_add %s -> %d", name, k);
    return p;
}
Character *living_from_handle(int handle) { int k = rnd() % NCHARS; logf("living_from_handle %d -> %d", handle, k); return chars(k); }
int script_object_find(const char *name) { int v = (int)(rnd() % 5) - 1; logf("object_find %s -> %d", name, v); return v; }
bool script_check_navpoint(int index, const char *navpoint, float dist) { bool v = coin(); logf("check_navpoint %d %s %a -> %d", index, navpoint, dist, v); return v; }
void snow_start() { logf("snow_start"); }
void snow_stop() { logf("snow_stop"); }
static int timer_id(const GameTimer *t) { return t == &ls_lenele3d_timer ? 0 : t == &ls_eleh_cutscene_timer ? 1 : 2; }
GameTimer::GameTimer() { value = -1; }
void GameTimer::SetTimeout(int ms) { logf("timer_set %d %d", timer_id(this), ms); }
void GameTimer::invalidate() { logf("timer_invalidate %d", timer_id(this)); }
bool GameTimer::valid() { bool v = coin(); logf("timer_valid %d -> %d", timer_id(this), v); return v; }
bool GameTimer::elapsed() { bool v = coin(); logf("timer_elapsed %d -> %d", timer_id(this), v); return v; }
int quest_find_by_name(const char *name) { int v = (int)(rnd() % 5) - 1; logf("quest_find %s -> %d", name, v); return v; }
void quest_journal_set_entry(int quest, int value) { logf("quest_set_entry %d %d", quest, value); }
void script_party_acquire_item(const char *name, int count) { logf("acquire_item %s %d", name, count); }
Character *party_member_join(const char *name, int level, bool leader, bool place_at_start, int char_index)
{
    int k = (int)(rnd() % (NCHARS + 1)) - 1;
    Character *c = k < 0 ? NULL : chars(k);
    logf("member_join %s %d %d %d %d -> %d", name, level, leader, place_at_start, char_index, char_id(c));
    return c;
}
void script_topic_toggle_by_item(const char *item, const char *speaker, const char *topic) { logf("toggle %s %s %s", item, speaker, topic); }
void script_topic_toggle_by_item_inv(const char *item, const char *speaker, const char *topic) { logf("toggle_inv %s %s %s", item, speaker, topic); }
int item_type_find(const char *name) { int v = rnd() % 3 == 0 ? -1 : (int)(rnd() % 40); logf("item_type_find %s -> %d", name, v); return v; }
int party_inventory_find_type(ItemType *type)
{
    int v = rnd() % 3 == 0 ? -1 : (int)(rnd() % 16);
    logf("inventory_find_type %lld -> %d", (long long)(type - item_types), v);
    return v;
}
void party_inventory_remove(int slot, bool free_item, int sort) { logf("inventory_remove %d %d %d", slot, free_item, sort); }
void dialogue_show_line(const char *text, int kind, conversation_slot *talker) { logf("show_line [%s] %d %d", s(text), kind, talker != NULL); }
void party_set_level(int level) { logf("party_set_level %d", level); }
void script_eleh_strip_party_gear(bool strip) { logf("strip_party_gear %d", strip); }
navpoint *navpoint_find(const char *name) { int k = rnd() % 3; navpoint *v = k == 2 ? NULL : fake_navs[k]; logf("navpoint_find %s -> %d", name, k); return v; }
void Character::place_at_marker(navpoint *marker)
{
    logf("place_at_marker char %d nav %d", char_id(this), marker == fake_navs[0] ? 0 : marker == fake_navs[1] ? 1 : -1);
}
void script_disable_player_input() { logf("disable_input"); }
void script_enable_player_input() { logf("enable_input"); }
void gr_fade_out(int ms) { logf("fade_out %d", ms); }
void gr_fade_in(int ms) { logf("fade_in %d", ms); }
float gr_get_fade_level()
{
    static const float v[4] = { 1.0f, 0.0f, 0.5f, 1.0f };
    int k = rnd() % 5;
    float r = k == 4 ? __builtin_nanf("") : v[k];
    logf("fade_level -> %a", r);
    return r;
}
void script_place_party_at_starts() { logf("place_party_at_starts entry %d", level_entry_point); }
void camera::set_target(Character *c) { logf("camera_set_target char %d", char_id(c)); }
void camera::snap_to_target(bool update_target, bool full) { logf("camera_snap %d %d", update_target, full); }
bool script_player_has_equipped(const char *item) { bool v = coin(); logf("has_equipped %s -> %d", item, v); return v; }

// ---- The inputs drawn ------------------------------------------------------------------------------------------------

static const char *const script_names[] = {
    "masad", "masad_v2", "MASAD_V2", "lenele1aa", "lenele1aa_v2", "lenele1aa_v3", "Lenele1AA", "lenele1ab",
    "lenele1ab_v2", "lenele1ab_v3", "lenele1b", "lenele1b_v2", "lenele1b_v3", "lenele1d", "lenele1d_v2", "lenele1d_v3",
    "tancredhouse", "tancredhouse_v3", "sewer", "worldmap1", "eleh", "lenele2aa", "",
};
static const char *const use_names[] = {
    "worldmap1", "WorldMap1", "worldmap", "sewer", "SEWER", "lenele1b", "lenele2d", "lenele2aa", "Lenele2AA", "templeint",
    "templeint2", "lenele3a", "SewerGrateBarHor17", "sewergratebarhor17", "lpalaceint", "lenele1e", "FISH-trout02",
    "fish-trout02", "door01", "", "x",
};
static const char *const action_names[] = {
    "TalkNath", "talknath", "LaekhoCall", "KillAesik", "CheckBlood", "CHECKBLOOD", "psycho_chat_done", "payoff", "Payoff",
    "attack", "agree", "PedrogLead", "SpokeYago", "DieTancred", "CheckEyes", "CheckTongue", "CheckReleaseOrder",
    "CheckGold", "CheckGold2", "CheckShards", "CheckCrate", "CheckSalt", "CheckDoll", "SalamankaActive", "TradeBacite",
    "tradebacite", "JoinJoseph", "TopFloor", "GroundFloor", "BottomFloor", "bottomfloor", "Nothing", "",
};
static const char *const char_names[] = { "CS#Nath", "cs#guard", "Joseph", "CS", "CSX", "Cs#" };
#define COUNT(a) (int)(sizeof(a) / sizeof(a[0]))

// ---- The state compared and restored --------------------------------------------------------------------------------

struct world_state {
    bool barb_done, barb_music_done, go_top, go_ground, go_bottom, join_joseph, saved_max, saved_all;
    int unused_9dc, cutscene_state;
    level_info_block level;
    int music, gold, flags, cur_level;
    bool flece, max_skills, all_summons, give_all, demo, by_load;
    unsigned char skills[NCHARS][0x5c];
    unsigned char lobj_bytes[sizeof lobj_raw];
    int inv_counts[16];
};
static void state_get(world_state *w)
{
    memset(w, 0, sizeof *w);   // the padding too: the states compare with memcmp
    w->barb_done = ls_masad_barb_done;
    w->barb_music_done = ls_masad_barb_music_done;
    w->go_top = ls_eleh_go_top;
    w->go_ground = ls_eleh_go_ground;
    w->go_bottom = ls_eleh_go_bottom;
    w->join_joseph = ls_eleh_join_joseph;
    w->saved_max = ls_test_saved_max_skills;
    w->saved_all = ls_test_saved_all_summons;
    w->unused_9dc = ls_lenele3d_unused_9dc;
    w->cutscene_state = ls_eleh_cutscene_state;
    w->level = level_info;
    w->music = level_music;
    w->gold = party_gold;
    w->flags = game_flags;
    w->cur_level = cur_level_index;
    w->flece = flece_joined;
    w->max_skills = Max_skills;
    w->all_summons = All_summons;
    w->give_all = Give_all_items;
    w->demo = US_open_demo;
    w->by_load = level_entered_by_load;
    for (int i = 0; i < NCHARS; i++)
        memcpy(w->skills[i], chars(i)->skill, 0x5c);
    memcpy(w->lobj_bytes, lobj_raw, sizeof lobj_raw);
    for (int i = 0; i < 16; i++)
        w->inv_counts[i] = party_inventory[i].count;
}
static void state_set(const world_state *w)
{
    ls_masad_barb_done = w->barb_done;
    ls_masad_barb_music_done = w->barb_music_done;
    ls_eleh_go_top = w->go_top;
    ls_eleh_go_ground = w->go_ground;
    ls_eleh_go_bottom = w->go_bottom;
    ls_eleh_join_joseph = w->join_joseph;
    ls_test_saved_max_skills = w->saved_max;
    ls_test_saved_all_summons = w->saved_all;
    ls_lenele3d_unused_9dc = w->unused_9dc;
    ls_eleh_cutscene_state = w->cutscene_state;
    level_info = w->level;
    level_music = w->music;
    party_gold = w->gold;
    game_flags = w->flags;
    cur_level_index = w->cur_level;
    flece_joined = w->flece;
    Max_skills = w->max_skills;
    All_summons = w->all_summons;
    Give_all_items = w->give_all;
    US_open_demo = w->demo;
    level_entered_by_load = w->by_load;
    for (int i = 0; i < NCHARS; i++)
        memcpy(chars(i)->skill, w->skills[i], 0x5c);
    memcpy(lobj_raw, w->lobj_bytes, sizeof lobj_raw);
    for (int i = 0; i < 16; i++)
        party_inventory[i].count = w->inv_counts[i];
}
static void pick_name(char *dst, size_t n, const char *const *list, int count)
{
    strncpy(dst, list[rnd() % count], n - 1);
    dst[n - 1] = 0;
}
static void random_state()
{
    ls_masad_barb_done = coin();
    ls_masad_barb_music_done = coin();
    ls_eleh_go_top = rnd() % 3 == 0;
    ls_eleh_go_ground = rnd() % 3 == 0;
    ls_eleh_go_bottom = rnd() % 3 == 0;
    ls_eleh_join_joseph = coin();
    ls_test_saved_max_skills = coin();
    ls_test_saved_all_summons = coin();
    ls_lenele3d_unused_9dc = (int)rnd();
    ls_eleh_cutscene_state = rnd() % 4;
    memset(&level_info, 0, sizeof level_info);
    pick_name(level_info.filename, 32, script_names, COUNT(script_names));
    pick_name(level_info.script_name, 32, script_names, COUNT(script_names));
    pick_name(level_info.prev_filename, 32, script_names, COUNT(script_names));
    level_info.entry_point = rnd() % 6;
    level_music = rnd() % 9;
    party_gold = rnd() % 4 == 0 ? (int)(rnd() % 30) : (int)(rnd() % 1000) - 100;
    game_flags = (int)(rnd() & 0x1ff);
    cur_level_index = rnd() % 0x40;
    flece_joined = coin();
    Max_skills = coin();
    All_summons = coin();
    Give_all_items = coin();
    US_open_demo = coin();
    level_entered_by_load = coin();
    for (int i = 0; i < NCHARS; i++)
        for (int k = 0; k < 0x5c; k++)
            chars(i)->skill[k] = (unsigned char)rnd();
    for (int i = 0; i < NLOBJS + 1; i++) {
        lobj_store[i].pos.x = (float)(rnd() % 100), lobj_store[i].pos.y = 1.0f, lobj_store[i].pos.z = -(float)i;
        memset(&lobj_store[i].orient, (int)(rnd() & 0xff), sizeof lobj_store[i].orient);
    }
    for (int i = 0; i < NLOBJS; i++) {
        door_info *d = (door_info *)door_store[i];
        d->open_pos.x = (float)(rnd() % 50) * 0.25f, d->open_pos.y = -1.0f, d->open_pos.z = (float)i;
        d->open_orient.x = 0.5f, d->open_orient.y = (float)(rnd() % 7), d->open_orient.z = 0.0f, d->open_orient.w = 1.0f;
    }
    for (int i = 0; i < 16; i++)
        party_inventory[i].count = rnd() % 4 == 0 ? (int)rnd() : (int)(rnd() % 20);
    // The living list: up to NCHARS characters with names that do and do not start "CS#".
    int n = rnd() % (NCHARS + 1);
    Character *prev = &living_list;
    for (int i = 0; i < n; i++) {
        strcpy(chars(i)->name, char_names[rnd() % COUNT(char_names)]);
        prev->live_next = chars(i);
        prev = chars(i);
    }
    prev->live_next = &living_list;
    cur_character = rnd() % 5 == 0 ? NULL : chars(rnd() % NCHARS);
    // Eleh's init writes cur_character->skill unchecked under US_open_demo (the original would crash on NULL too).
    if (US_open_demo && !cur_character)
        cur_character = chars(0);
}

// ---- The functions -----------------------------------------------------------------------------------------------

struct fn_entry {
    const char *name;
    char kind;
    void (*cpp_v)();
    char (*cpp_u)(const char *);
    void (*cpp_a)(dialogue_action *);
    void (*rs_v)();
    char (*rs_u)(const char *);
    void (*rs_a)(dialogue_action *);
};
#define LSL_ENTRY_V(n) { #n, 'V', cpp_##n, NULL, NULL, rs_ls_lenele_##n, NULL, NULL },
#define LSL_ENTRY_U(n) { #n, 'U', NULL, cpp_##n, NULL, NULL, rs_ls_lenele_##n, NULL },
#define LSL_ENTRY_A(n) { #n, 'A', NULL, NULL, cpp_##n, NULL, NULL, rs_ls_lenele_##n },
#define LSL_ENTRY(k, n, p, c) LSL_ENTRY_##k(n)
static const fn_entry fns[] = { LS_LENELE_FUNCS(LSL_ENTRY) };
#define NFNS COUNT(fns)

// One run of function f on one side: the log, the end state, the return value.
static void run_side(int f, bool rust, unsigned long long seed, const char *name, dialogue_action *action, std::string *log,
                     world_state *end, int *ret)
{
    trace.clear();
    rng = seed;
    npending = 0;
    const fn_entry &e = fns[f];
    *ret = -1;
    if (e.kind == 'V')
        (rust ? e.rs_v : e.cpp_v)();
    else if (e.kind == 'U')
        *ret = (rust ? e.rs_u : e.cpp_u)(name);
    else
        (rust ? e.rs_a : e.cpp_a)(action);
    // The continuations it handed to script_play_cutscene (each may hand on another), in order.
    for (int i = 0; i < npending && i < 8; i++) {
        logf("-- continuation %d", i);
        pending[i]();
    }
    *log = trace;
    state_get(end);
}

int main(int argc, char **argv)
{
    long long cases = argc > 1 ? atoll(argv[1]) : 20000;
    unsigned long long seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    level_s3d.meshes = lobj_store + 1;
    for (int i = 0; i < 1000; i++)
        localize_strings[i] = (char *)"(xstr)";
    localize_strings[472] = (char *)"<party received %d gold>";
    localize_strings[481] = (char *)"These guards won't let me pass.";
    localize_strings[482] = (char *)"I must find Joseph. I won't leave Eleh without him.";
    localize_strings[500] = (char *)"This grate is locked. I can't get in.";
    localize_strings[501] = (char *)"Too many soldiers guard the bridge. We can't cross here.";
    localize_strings[502] = (char *)"Too many soldiers guard the gate. We can't go that way.";
    localize_strings[503] = (char *)"We're not ready to confront Machival yet.";
    localize_strings[504] = (char *)"A powerful magic holds me back. I can't go any farther.";
    localize_strings[557] = (char *)"<lost items: \"Bacite Tails\">";

    static unsigned long long ncases[NFNS], ndiffs[NFNS];
    unsigned long long total_diffs = 0, calls_logged = 0;
    rng = seed * 0x9e3779b97f4a7c15ull + 1;
    for (long long c = 0; c < cases; c++) {
        int f = rnd() % NFNS;
        random_state();
        char name[64];
        pick_name(name, sizeof name, use_names, COUNT(use_names));
        dialogue_action action;
        memset(&action, 0, sizeof action);
        action.name = action_names[rnd() % COUNT(action_names)];   // PTR32: the exe is linked below 4 GB
        unsigned long long case_seed = ((unsigned long long)rnd() << 21) ^ rnd() ^ 1;
        world_state start, end_cpp, end_rs;
        state_get(&start);
        std::string log_cpp, log_rs;
        int ret_cpp, ret_rs;
        run_side(f, false, case_seed, name, &action, &log_cpp, &end_cpp, &ret_cpp);
        state_set(&start);
        run_side(f, true, case_seed, name, &action, &log_rs, &end_rs, &ret_rs);
        state_set(&start);
        ncases[f]++;
        calls_logged += std::count(log_cpp.begin(), log_cpp.end(), '\n');
        bool differs = log_cpp != log_rs || ret_cpp != ret_rs || memcmp(&end_cpp, &end_rs, sizeof end_cpp);
        if (differs) {
            ndiffs[f]++;
            if (++total_diffs <= 5) {
                printf("DIFF case %lld %s (name \"%s\", action \"%s\"): ret %d/%d, state %s\n", c, fns[f].name, name,
                       (const char *)action.name, ret_cpp, ret_rs, memcmp(&end_cpp, &end_rs, sizeof end_cpp) ? "differs" : "same");
                if (log_cpp != log_rs) {
                    size_t i = 0;
                    while (i < log_cpp.size() && i < log_rs.size() && log_cpp[i] == log_rs[i])
                        i++;
                    size_t from = log_cpp.rfind('\n', i ? i - 1 : 0);
                    from = from == std::string::npos ? 0 : from + 1;
                    printf("  C++ : %.200s\n  Rust: %.200s\n", log_cpp.c_str() + from, log_rs.c_str() + from);
                }
            }
        }
    }
    // The three compared public names through the check wrappers (glue, RUST_LS_LENELE_CHECK).
    unsigned long long wrapped = 0;
    for (long long c = 0; c < cases / 10; c++) {
        random_state();
        dialogue_action action;
        memset(&action, 0, sizeof action);
        action.name = action_names[rnd() % COUNT(action_names)];
        ls_eleh_action(&action);
        ls_test_leave();
        ls_test_use(use_names[rnd() % COUNT(use_names)]);
        wrapped += 3;
    }
    unsigned long long checks, cdiffs;
    rs_ls_lenele_check_totals(&checks, &cdiffs);

    for (int f = 0; f < NFNS; f++)
        printf("%-40s %8llu cases %6llu differences\n", fns[f].name, ncases[f], ndiffs[f]);
    printf("total: %lld cases, %llu differences, %llu logged calls (C++ side); check wrappers: %llu compared calls, %llu "
           "differences\n", cases, total_diffs, calls_logged, checks, cdiffs);
    return total_diffs || cdiffs ? 1 : 0;
}
