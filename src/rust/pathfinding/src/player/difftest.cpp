// The differential test of the Rust port's player module (2026-12-14, round 3: src/rust/notes/player.md;
// tools/rust-player-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 23 ported functions run on random fake worlds: the five Player records spread over the three lists (party,
// free, other) in random order, with random handles (a character's, -1, stale, or a plain object's), flags,
// multiplayer owners, progression tables (the unit's own four, with their counts, or none), cooldowns and the other
// fields; party_leader, summon_player, cur_character, cur_summon; eight fake characters (handles, flags, AI flags,
// AI group, level, skills, char_info record, linked into fake object and living lists with the unit's sentinels
// obj_active_list / living_list, and a planted vtable whose deinit is a logging mock); two plain objects; three AI
// groups; three multiplayer records on mp_player_list; char_infos (species -1..5) and skill_table (recovery values
// that overflow the * 1000); Max_skills, All_summons, game_flags (single, multi, solo mode, leader sound),
// cur_level_index and the console globals. Each case calls one function on the C++ reference body (cpp_<name>, the
// unit compiled with RUST_PLAYER) and, from the same start, on the Rust export (rs_<name>). Compared: the return
// value, every byte of the records, the unit's globals and tables, the characters, objects, groups, multiplayer
// records, sentinels, char_infos, skill_table, hud_target_mode and the console buffer, and the ordered log of the
// calls into other C++ (the mocks below, each logging its arguments). Exit code 0 when nothing differs.
//
// The unit and the glue are compiled with -Datexit=difftest_atexit, so party_lists_init's registration is logged
// here and the C++ party_lists_atexit_cleanup (static in the unit) can be called through the pointer it registers.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "engine/rust/player_rust.h"
#include "summoner/summoner.h"
#include "summoner/multi/multi.h"
#include "summoner/interface/interface.h"
#include "summoner/gametarget.h"
#include "engine/camera/camera.h"
#include "engine/rendering/levelrender.h"
#include "engine/gamesound/gamesound.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "vsdk/os/console.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/localize/localize.h"

// ---- The game data the unit reads that is defined here (the rest are the link's zeroed stand-ins) ----
char *localize_strings[1000];

// ---- a small generator (xorshift) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }

// ---- the call log ----
static char call_log[1 << 17];
static size_t log_len;
static void logf(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int n = vsnprintf(call_log + log_len, sizeof call_log - log_len, fmt, ap);
    va_end(ap);
    if (n > 0 && log_len + n < sizeof call_log)
        log_len += n;
}
static unsigned fbits(float f) { unsigned u; memcpy(&u, &f, 4); return u; }

// ---- the fake world ----
enum { NCHAR = 8, NOBJ = 2, NGRP = 3, NMP = 3, NINFO = 8, NFLAGS = 64 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
static char_slot chars[NCHAR];
struct alignas(16) fobj_slot { unsigned char bytes[sizeof(obj)]; };
static fobj_slot objs[NOBJ];
struct alignas(16) grp_slot { unsigned char bytes[sizeof(ai_group)]; };
static grp_slot groups[NGRP];
struct alignas(16) mp_slot { unsigned char bytes[sizeof(mp_player)]; };
static mp_slot mps[NMP];
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static obj *ob(int i) { return (obj *)objs[i].bytes; }
static ai_group *grp(int i) { return (ai_group *)groups[i].bytes; }
static mp_player *mpr(int i) { return (mp_player *)mps[i].bytes; }
static const int STALE = 999;
static int char_handle(int i) { return 100 + 3 * i; }
static int obj_handle(int i) { return 500 + i; }
static int char_index(const void *p)
{
    for (int i = 0; i < NCHAR; i++)
        if (p == ch(i))
            return i;
    if (p == (void *)&living_list)
        return 90;
    return p ? -2 : -1;
}
static int obj_index(const void *p)
{
    int i = char_index(p);
    if (i >= 0)
        return i;
    for (int k = 0; k < NOBJ; k++)
        if (p == ob(k))
            return 50 + k;
    return p ? -2 : -1;
}
static int group_index(const void *p)
{
    for (int i = 0; i < NGRP; i++)
        if (p == grp(i))
            return i;
    return p ? -2 : -1;
}
static int player_index(const void *p)
{
    for (int i = 0; i < MAX_PLAYERS; i++)
        if (p == &Players[i])
            return i;
    if (p == &party_list) return 10;
    if (p == &player_free_list) return 11;
    if (p == &player_list_other) return 12;
    return p ? -2 : -1;
}
static const char *const names[] = { "Joseph", "Jekhar", "Flece", "Rosalind", "Golem", "joseph", "FLECE", "Ogre" };
static int char_names[NCHAR];
static int max_stat[NCHAR][2];
static float skill_caps[4];
static bool summon_skill[0x60];
static int flag_bits[NFLAGS];
static int next_arg_type;
static int create_pick;                 // living_entity_create's answer: a character index, or -1 for NULL
static void (*cpp_cleanup)();           // the C++ party_lists_atexit_cleanup, as party_lists_init registers it
static bool capturing;

// The obj vtable (Itanium ABI: the vptr points at slot 0; obj has one virtual function, deinit).
static void fake_deinit(obj *self) { logf("deinit(%d) ", obj_index(self)); }
static void *fake_vtbl[1] = { (void *)&fake_deinit };

// ---- the mocks: every game function the unit (and the glue's shims) call; each logs and answers from the state ----
extern "C" int difftest_atexit(void (*f)())
{
    if (capturing) {
        cpp_cleanup = f;
        return 0;
    }
    logf("atexit(%s) ", f == cpp_cleanup || f == (void (*)())rs_party_lists_atexit_cleanup ? "cleanup" : "other");
    return 0;
}
void process_command(int types)
{
    logf("process_command(%x) ", types);
    arg_type = (unsigned)next_arg_type;
}
void print_to_console(const char *text, int flags) { logf("print(%s,%d) ", text, flags); }
void DebugError(const char *file, int line, const char *msg)
{
    printf("DebugError(%s, %d, %s): the test never empties the free list\n", file, line, msg);
    exit(3);
}
Character *living_from_handle(int handle)
{
    logf("lfh(%d) ", handle);
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == handle && handle != -1)
            return ch(i);
    return NULL;
}
obj *obj_from_handle(int handle)
{
    logf("ofh(%d) ", handle);
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == handle && handle != -1)
            return ch(i);
    for (int i = 0; i < NOBJ; i++)
        if (handle == obj_handle(i))
            return ob(i);
    return NULL;
}
void ai_group_remove_member(Character *c) { logf("group_remove(%d) ", char_index(c)); }
void ai_group_add_member(ai_group *group, Character *c) { logf("group_add(%d,%d) ", group_index(group), char_index(c)); }
ai_group *ai_group_create(Character *c)
{
    logf("group_create(%d) ", char_index(c));
    return grp(char_index(c) % NGRP);
}
Character *living_entity_create(int type, int char_info, const vector3 *pos, const matrix *orient, bool a, int layer,
                                int level, int unused, bool placed)
{
    logf("create(%d,%d,%p,%p,%d,%d,%d,%d,%d) ", type, char_info, (const void *)pos, (const void *)orient, a, layer, level,
         unused, placed);
    return create_pick < 0 ? NULL : ch(create_pick);
}
void GameTimer::SetTimeout(int ms)
{
    logf("timeout(%d,%lld) ", ms, (long long)((char *)this - (char *)&Players[0]));
    value = ms * 3 + 1;
}
void Character::set_name(const char *name) { logf("set_name(%d,%s) ", char_index(this), name ? name : "(null)"); }
char *Character::get_name()
{
    int i = char_index(this);
    logf("get_name(%d) ", i);
    return (char *)names[char_names[i]];
}
void Character::set_team(int team) { logf("set_team(%d,%d) ", char_index(this), team); }
void Character::resurrect()
{
    logf("resurrect(%d) ", char_index(this));
    flags &= ~CF_DEAD;
}
int Character::get_max_stat(int stat)
{
    int i = char_index(this);
    logf("max_stat(%d,%d) ", i, stat);
    return max_stat[i][stat & 1];
}
void Character::clear_all_effects() { logf("clear_effects(%d) ", char_index(this)); }
static int ai_index(ai_state *ai) { return char_index((char *)ai - offsetof(Character, ai)); }
void ai_state::reset() { logf("ai_reset(%d) ", ai_index(this)); }
void ai_state::goals_remove_type1() { logf("goals_remove(%d) ", ai_index(this)); }
bool ai_state::is_disabled_any()
{
    int i = ai_index(this);
    logf("disabled(%d) ", i);
    return i >= 0 && (ch(i)->flags & 0x10000) != 0;
}
bool ai_state::is_casting()
{
    int i = ai_index(this);
    logf("casting(%d) ", i);
    return i >= 0 && (ch(i)->flags & 0x20000) != 0;
}
void ai_state::go_idle() { logf("go_idle(%d) ", ai_index(this)); }
bool skill_is_summon(int skill)
{
    logf("is_summon(%d) ", skill);
    return skill >= 0 && skill < 0x60 && summon_skill[skill];
}
int savegame::get_flag(int level, const char *name)
{
    logf("get_flag(%d,%s) ", level, name);
    unsigned h = (unsigned)level * 31u;
    for (const char *s = name; *s; s++)
        h = h * 131u + (unsigned char)*s;
    return flag_bits[h % NFLAGS];
}
float xp_level_skill_cap(int level)
{
    logf("skill_cap(%d) ", level);
    return skill_caps[(unsigned)level % 4];
}
void interface_refresh_cur_screen() { logf("refresh_screen "); }
void ui_clear_pick_overrides() { logf("clear_pick_overrides "); }
void world_pick_clear_filter() { logf("clear_filter "); }
void camera::set_target(Character *c) { logf("camera_target(%d) ", char_index(c)); }
void levelrender_clear_draw_lists() { logf("clear_draw_lists "); }
int game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    logf("sound(%d,%08x,%08x,%d,%d) ", handle, fbits(volume), fbits(pan), unused, group);
    return 3;
}
void hud_show_message(const char *text) { logf("hud(%s) ", text); }

// ---- The public names the C++ bodies call: the C++ bodies (in --check-glue the glue defines them) ----
#ifndef PL_CHECK_GLUE
#define CPPM(p) static_cast<Player_pl_cpp *>(p)
void cmd_max_skills() { cpp_cmd_max_skills(); }
Player *player_alloc_slot() { return cpp_player_alloc_slot(); }
void player_clear_handle_of(int handle) { cpp_player_clear_handle_of(handle); }
void party_remove_player(Player *p, bool delete_obj) { cpp_party_remove_player(p, delete_obj); }
void party_remove_all() { cpp_party_remove_all(); }
void Player::input_reset() { CPPM(this)->cpp_input_reset(); }
void Player::set_ai_control(bool on) { CPPM(this)->cpp_set_ai_control(on); }
Character *Player::create(const vector3 *pos, const matrix *orient, const char *name, bool leader)
{
    return CPPM(this)->cpp_create(pos, orient, name, leader);
}
bool Player::make_leader() { return CPPM(this)->cpp_make_leader(); }
bool Player::drop_leader() { return CPPM(this)->cpp_drop_leader(); }
bool Player::is_leader() { return CPPM(this)->cpp_is_leader(); }
bool Player::skill_unlocked(int skill) { return CPPM(this)->cpp_skill_unlocked(skill); }
int Player::skill_unlocked_at_level(int skill) { return CPPM(this)->cpp_skill_unlocked_at_level(skill); }
void Player::init_from_character(Character *c) { CPPM(this)->cpp_init_from_character(c); }
void party_lists_init() { cpp_party_lists_init(); }
void party_set_leader(Player *p) { cpp_party_set_leader(p); }
Player *player_from_handle(int handle) { return cpp_player_from_handle(handle); }
void player_start_skill_cooldown(Character *c, int skill) { cpp_player_start_skill_cooldown(c, skill); }
bool party_remove_member(const char *name) { return cpp_party_remove_member(name); }
Player *party_add_member(const char *name) { return cpp_party_add_member(name); }
void party_sort_by_species() { cpp_party_sort_by_species(); }
int party_count_active() { return cpp_party_count_active(); }
#endif

// ---- the function table ----
enum {
    F_CMD_MAX_SKILLS, F_ALLOC_SLOT, F_CLEAR_HANDLE_OF, F_REMOVE_PLAYER, F_REMOVE_ALL, F_INPUT_RESET, F_SET_AI_CONTROL,
    F_CREATE, F_MAKE_LEADER, F_DROP_LEADER, F_IS_LEADER, F_SKILL_UNLOCKED, F_SKILL_UNLOCKED_AT_LEVEL,
    F_INIT_FROM_CHARACTER, F_LISTS_INIT, F_LISTS_ATEXIT_CLEANUP, F_SET_LEADER, F_FROM_HANDLE, F_START_SKILL_COOLDOWN,
    F_REMOVE_MEMBER, F_ADD_MEMBER, F_SORT_BY_SPECIES, F_COUNT_ACTIVE, F_COUNT
};
static_assert(F_COUNT == RS_PL_COUNT, "difftest: one entry per ported function");
static const char *const fn_names[F_COUNT] = {
    "cmd_max_skills", "player_alloc_slot", "player_clear_handle_of", "party_remove_player", "party_remove_all",
    "Player::input_reset", "Player::set_ai_control", "Player::create", "Player::make_leader", "Player::drop_leader",
    "Player::is_leader", "Player::skill_unlocked", "Player::skill_unlocked_at_level", "Player::init_from_character",
    "party_lists_init", "party_lists_atexit_cleanup", "party_set_leader", "player_from_handle",
    "player_start_skill_cooldown", "party_remove_member", "party_add_member", "party_sort_by_species",
    "party_count_active",
};
// Functions that dereference every party member's character without a test: their worlds have only living members
// in the party and other lists.
static bool strict_fn(int f)
{
    return f == F_REMOVE_PLAYER || f == F_REMOVE_ALL || f == F_LISTS_ATEXIT_CLEANUP || f == F_SET_LEADER
        || f == F_REMOVE_MEMBER || f == F_ADD_MEMBER;
}

static void list_init_p(Player *h) { h->next = h; h->prev = h; }
static void list_append_p(Player *h, Player *e) { e->prev = h->prev; e->next = h; h->prev->next = e; h->prev = e; }

static void random_world(int f)
{
    const bool strict = strict_fn(f);
    // game globals
    static const int gfs[] = { GF_SINGLE_PLAYER, GF_SINGLE_PLAYER, GF_MULTIPLAYER, 0, GF_SINGLE_PLAYER | GF_MULTIPLAYER };
    game_flags = gfs[rnd_in(5)] | (rnd_in(2) ? GF_LEADER_SOUND : 0) | (rnd_in(2) ? GF_SOLO_MODE : 0) | (int)(rnd() & 0x40000);
    Max_skills = rnd_in(4) == 0;
    All_summons = rnd_in(3) == 0;
    static const int levels[] = { 4, 0, 7, 12 };
    cur_level_index = levels[rnd_in(4)];
    hud_target_mode = rnd_in(3) - 1;
    party_lists_initialized = rnd_in(2);
    for (int i = 0; i < 0x60; i++)
        summon_skill[i] = rnd_in(5) == 0;
    for (int i = 0; i < NFLAGS; i++)
        flag_bits[i] = rnd_in(2);
    static const float caps[] = { 10.0f, 12.75f, -3.5f, 3e9f, NAN, 0.999f };
    for (int i = 0; i < 4; i++)
        skill_caps[i] = caps[rnd_in(6)];
    // char_infos and skill_table
    for (int i = 0; i < NINFO; i++)
        char_infos[i].species = rnd_in(7) - 1;
    for (int i = 0; i < MAX_SKILLS; i++) {
        static const int rec[] = { 0, 1, 5, 30, 2147484, -7, 4000000 };
        skill_table[i].recovery = rec[rnd_in(7)];
    }
    // the four progression tables: levels may have been rewritten by an earlier Max_skills create; randomise some
    skill_progression *tabs[4] = { joseph_skill_progression, jekhar_skill_progression, flece_skill_progression,
                                   rosalind_skill_progression };
    static const int lens[4] = { 17, 13, 16, 14 };
    for (int t = 0; t < 4; t++)
        for (int k = 0; k < lens[t]; k++)
            if (rnd_in(8) == 0)
                tabs[t][k].level = rnd_in(20);
    joseph_skill_progression_count = rnd_in(4) ? 17 : rnd_in(18);
    jekhar_skill_progression_count = rnd_in(4) ? 13 : rnd_in(14);
    flece_skill_progression_count = rnd_in(4) ? 16 : rnd_in(17);
    rosalind_skill_progression_count = rnd_in(4) ? 14 : rnd_in(15);
    // sentinels and characters: one object ring through obj_active_list, one living ring through living_list
    memset(&obj_active_list, 0, sizeof obj_active_list);
    memset(&living_list, 0, sizeof living_list);
    obj *oprev = &obj_active_list;
    Character *lprev = &living_list;
    for (int i = 0; i < NCHAR; i++) {
        memset(chars[i].bytes, 0, sizeof chars[i].bytes);
        void *vp = fake_vtbl;
        memcpy(chars[i].bytes, &vp, sizeof vp);
        Character *c = ch(i);
        c->handle = char_handle(i);
        c->flags = (rnd_in(4) == 0 ? CF_DEAD : 0) | (rnd_in(4) == 0 ? CF_HIDDEN : 0) | (rnd_in(5) == 0 ? CF_LEFT_PARTY : 0)
                   | (rnd_in(4) == 0 ? CF_SUMMONLIKE : 0) | (rnd() & 0x30000);
        c->ai.flags = rnd() & 0x13;
        // a NULL group only where nothing writes through it (party_set_leader writes the leader's group)
        bool null_ok = f == F_INIT_FROM_CHARACTER || f == F_CREATE || f == F_ADD_MEMBER;
        c->ai.group = !null_ok || rnd_in(6) ? grp(rnd_in(NGRP)) : NULL;
        c->level = (short)(rnd_in(4) == 0 ? rnd_in(40) - 5 : rnd_in(20));
        for (int k = 0; k < (int)sizeof c->skill; k++)
            c->skill[k] = (ubyte)rnd();
        c->info = &char_infos[rnd_in(NINFO)];
        c->hp = 5.0f;
        c->ap = 7;
        char_names[i] = rnd_in(8);
        static const int ms[] = { 100, 16777217, 70000, -3, 0, 2147483647 };
        max_stat[i][0] = ms[rnd_in(6)];
        max_stat[i][1] = ms[rnd_in(6)];
        // links
        c->prev = oprev;
        oprev->next = c;
        oprev = c;
        c->live_prev = lprev;
        lprev->live_next = c;
        lprev = c;
    }
    oprev->next = &obj_active_list;
    obj_active_list.prev = oprev;
    lprev->live_next = &living_list;
    living_list.live_prev = lprev;
    for (int i = 0; i < NOBJ; i++) {
        memset(objs[i].bytes, 0, sizeof objs[i].bytes);
        void *vp = fake_vtbl;
        memcpy(objs[i].bytes, &vp, sizeof vp);
    }
    for (int i = 0; i < NGRP; i++) {
        memset(groups[i].bytes, 0, sizeof groups[i].bytes);
        grp(i)->leader = (int)rnd();
    }
    // multiplayer records
    memset(&mp_player_list, 0, sizeof mp_player_list);
    mp_player *mprev = &mp_player_list;
    int nmp = rnd_in(NMP + 1);
    for (int i = 0; i < NMP; i++) {
        memset(mps[i].bytes, 0, sizeof mps[i].bytes);
        mpr(i)->object = &Players[rnd_in(MAX_PLAYERS)];
        if (i < nmp) {
            mpr(i)->prev = mprev;
            mprev->next = mpr(i);
            mprev = mpr(i);
        }
    }
    mprev->next = &mp_player_list;
    mp_player_list.prev = mprev;
    mp_local_player = rnd_in(4) ? mpr(rnd_in(NMP)) : NULL;
    // the records
    list_init_p(&party_list);
    list_init_p(&player_free_list);
    list_init_p(&player_list_other);
    int order[MAX_PLAYERS] = { 0, 1, 2, 3, 4 };
    for (int i = MAX_PLAYERS - 1; i > 0; i--) {
        int j = rnd_in(i + 1), t = order[i];
        order[i] = order[j];
        order[j] = t;
    }
    int cperm[NCHAR] = { 0, 1, 2, 3, 4, 5, 6, 7 };
    for (int i = NCHAR - 1; i > 0; i--) {
        int j = rnd_in(i + 1), t = cperm[i];
        cperm[i] = cperm[j];
        cperm[j] = t;
    }
    bool have_free = false;
    for (int n = 0; n < MAX_PLAYERS; n++) {
        Player *p = &Players[order[n]];
        int which = rnd_in(4);
        if (f == F_ALLOC_SLOT && n == MAX_PLAYERS - 1 && !have_free)
            which = 3;
        Player *head = which <= 1 ? &party_list : which == 2 ? &player_list_other : &player_free_list;
        have_free |= head == &player_free_list;
        list_append_p(head, p);
        p->char_info = rnd_in(NINFO);
        int k = rnd_in(20);
        if (strict)
            p->handle = char_handle(cperm[n]);
        else
            p->handle = k < 14 ? char_handle(cperm[n]) : k < 16 ? -1 : k < 18 ? char_handle(rnd_in(NCHAR)) : STALE;
        p->flags = rnd() & 0x1e;
        p->mp_owner = rnd_in(3) == 0 ? mp_local_player : rnd_in(2) ? mpr(rnd_in(NMP)) : NULL;
        p->_unk18 = (int)rnd();
        p->_unk1c = (int)rnd();
        int t = rnd_in(5);
        if (t < 4) {
            p->progression = tabs[t];
            p->num_progression = rnd_in(4) ? lens[t] : rnd_in(lens[t] + 1);
        } else {
            p->progression = NULL;
            p->num_progression = 0;
        }
        for (int s = 0; s < MAX_SKILLS; s++)
            p->skill_cooldown[s].value = (int)rnd();
        p->lent_max_hp = (float)rnd_in(100) + 0.25f;
        p->skill_points = rnd_in(10);
        p->skill_cap = rnd_in(10);
        p->default_chain = rnd_in(4);
    }
    party_leader = rnd_in(4) ? &Players[rnd_in(MAX_PLAYERS)] : NULL;
    summon_player = rnd_in(2) ? &Players[rnd_in(MAX_PLAYERS)] : NULL;
    cur_character = ch(rnd_in(NCHAR));
    if (f == F_INIT_FROM_CHARACTER && rnd_in(4) == 0)
        cur_character = NULL;
    cur_summon = rnd_in(2) ? ch(rnd_in(NCHAR)) : NULL;
    player_input[0] = rnd();
    player_input[1] = rnd();
    player_input[2] = rnd();
    // console
    calling_a_command_function = rnd_in(2);
    doing_help_for_comand = rnd_in(2);
    checking_status_for_command = rnd_in(2);
    static const int ats[] = { 0x40, 0x80, 0x01, 0, 0xc1, 0x81, 0x41, 0x10 };
    next_arg_type = ats[rnd_in(8)];
    arg_type = rnd();
    memset(string_buffer, 0x55, 256);
    create_pick = rnd_in(8) ? rnd_in(NCHAR) : -1;
}

// ---- the state image ----
struct image {
    Player heads[3], recs[MAX_PLAYERS];
    Player *leader, *summon;
    Character *cur, *cur_sum;
    bool inited, max_skills;
    unsigned input[3];
    skill_progression tabs[17 + 13 + 16 + 14];
    int counts[4];
    char_slot c[NCHAR];
    fobj_slot o[NOBJ];
    grp_slot g[NGRP];
    mp_slot m[NMP];
    unsigned char mphead[sizeof(mp_player)], oal[sizeof(obj)], ll[sizeof(Character)];
    unsigned char infos[NINFO * sizeof(char_info)];
    unsigned char skills[MAX_SKILLS * sizeof(skill_info)];
    int hud_mode, gflags;
    unsigned argt;
    char strbuf[256];
};
static void take(image *s)
{
    s->heads[0] = party_list;
    s->heads[1] = player_free_list;
    s->heads[2] = player_list_other;
    memcpy(s->recs, Players, sizeof s->recs);
    s->leader = party_leader;
    s->summon = summon_player;
    s->cur = cur_character;
    s->cur_sum = cur_summon;
    s->inited = party_lists_initialized;
    s->max_skills = Max_skills;
    memcpy(s->input, player_input, sizeof s->input);
    memcpy(s->tabs, joseph_skill_progression, sizeof joseph_skill_progression);
    memcpy(s->tabs + 17, jekhar_skill_progression, sizeof jekhar_skill_progression);
    memcpy(s->tabs + 30, flece_skill_progression, sizeof flece_skill_progression);
    memcpy(s->tabs + 46, rosalind_skill_progression, sizeof rosalind_skill_progression);
    s->counts[0] = joseph_skill_progression_count;
    s->counts[1] = jekhar_skill_progression_count;
    s->counts[2] = flece_skill_progression_count;
    s->counts[3] = rosalind_skill_progression_count;
    memcpy(s->c, chars, sizeof chars);
    memcpy(s->o, objs, sizeof objs);
    memcpy(s->g, groups, sizeof groups);
    memcpy(s->m, mps, sizeof mps);
    memcpy(s->mphead, &mp_player_list, sizeof s->mphead);
    memcpy(s->oal, &obj_active_list, sizeof s->oal);
    memcpy(s->ll, &living_list, sizeof s->ll);
    memcpy(s->infos, char_infos, sizeof s->infos);
    memcpy(s->skills, skill_table, sizeof s->skills);
    s->hud_mode = hud_target_mode;
    s->gflags = game_flags;
    s->argt = arg_type;
    memcpy(s->strbuf, string_buffer, sizeof s->strbuf);
}
static void put(const image *s)
{
    party_list = s->heads[0];
    player_free_list = s->heads[1];
    player_list_other = s->heads[2];
    memcpy(Players, s->recs, sizeof s->recs);
    party_leader = s->leader;
    summon_player = s->summon;
    cur_character = s->cur;
    cur_summon = s->cur_sum;
    party_lists_initialized = s->inited;
    Max_skills = s->max_skills;
    memcpy(player_input, s->input, sizeof s->input);
    memcpy(joseph_skill_progression, s->tabs, sizeof joseph_skill_progression);
    memcpy(jekhar_skill_progression, s->tabs + 17, sizeof jekhar_skill_progression);
    memcpy(flece_skill_progression, s->tabs + 30, sizeof flece_skill_progression);
    memcpy(rosalind_skill_progression, s->tabs + 46, sizeof rosalind_skill_progression);
    joseph_skill_progression_count = s->counts[0];
    jekhar_skill_progression_count = s->counts[1];
    flece_skill_progression_count = s->counts[2];
    rosalind_skill_progression_count = s->counts[3];
    memcpy(chars, s->c, sizeof chars);
    memcpy(objs, s->o, sizeof objs);
    memcpy(groups, s->g, sizeof groups);
    memcpy(mps, s->m, sizeof mps);
    memcpy(&mp_player_list, s->mphead, sizeof s->mphead);
    memcpy(&obj_active_list, s->oal, sizeof s->oal);
    memcpy(&living_list, s->ll, sizeof s->ll);
    memcpy(char_infos, s->infos, sizeof s->infos);
    memcpy(skill_table, s->skills, sizeof s->skills);
    hud_target_mode = s->hud_mode;
    game_flags = s->gflags;
    arg_type = s->argt;
    memcpy(string_buffer, s->strbuf, sizeof s->strbuf);
}
static bool same(const image *a, const image *b, const char **what)
{
#define CMP(field, name) if (memcmp(&a->field, &b->field, sizeof a->field)) { *what = name; return false; }
    CMP(heads, "list heads");
    CMP(recs, "Players");
    CMP(leader, "party_leader");
    CMP(summon, "summon_player");
    CMP(cur, "cur_character");
    CMP(cur_sum, "cur_summon");
    CMP(inited, "party_lists_initialized");
    CMP(max_skills, "Max_skills");
    CMP(input, "player_input");
    CMP(tabs, "progression tables");
    CMP(counts, "progression counts");
    CMP(c, "characters");
    CMP(o, "objects");
    CMP(g, "AI groups");
    CMP(m, "multiplayer records");
    CMP(mphead, "mp_player_list");
    CMP(oal, "obj_active_list");
    CMP(ll, "living_list");
    CMP(infos, "char_infos");
    CMP(skills, "skill_table");
    CMP(hud_mode, "hud_target_mode");
    CMP(gflags, "game_flags");
    CMP(argt, "arg_type");
    CMP(strbuf, "string_buffer");
#undef CMP
    return true;
}

// One case's arguments, drawn before either side runs.
struct args {
    Player *self, *p;
    Character *c;
    int a;
    bool flag;
    const char *name;
};
static vector3 pos_store;
static matrix orient_store;

// --check-glue (PL_CHECK_GLUE): the glue is compiled with RUST_PLAYER_CHECK and keeps its public names, and the "Rust
// side" of a case calls them: the check wrapper runs the Rust and the C++ (or the C++ alone for a trace-only function)
// and must leave the C++'s result and state, with no difference counted. The C++ bodies' own calls of the unit's
// functions go through the wrappers too, so the call log is not compared in this mode.
#ifdef PL_CHECK_GLUE
unsigned long long rust_player_differences();
#define RS_M(p, member, cpp_member, ...) (p)->member(__VA_ARGS__)
#define RS_F(rs, pub, ...) pub(__VA_ARGS__)
#else
#define RS_M(p, member, cpp_member, ...) rs_player_##member((p), ##__VA_ARGS__)
#define RS_F(rs, pub, ...) rs(__VA_ARGS__)
#endif
#define CPP_M(p, member, ...) static_cast<Player_pl_cpp *>(p)->cpp_##member(__VA_ARGS__)

static long long call(int f, bool rust, const args &x)
{
    switch (f) {
    case F_CMD_MAX_SKILLS: rust ? RS_F(rs_cmd_max_skills, cmd_max_skills) : cpp_cmd_max_skills(); return 0;
    case F_ALLOC_SLOT: return player_index(rust ? RS_F(rs_player_alloc_slot, player_alloc_slot) : cpp_player_alloc_slot());
    case F_CLEAR_HANDLE_OF: rust ? RS_F(rs_player_clear_handle_of, player_clear_handle_of, x.a) : cpp_player_clear_handle_of(x.a); return 0;
    case F_REMOVE_PLAYER:
        rust ? RS_F(rs_party_remove_player, party_remove_player, x.p, x.flag) : cpp_party_remove_player(x.p, x.flag);
        return 0;
    case F_REMOVE_ALL: rust ? RS_F(rs_party_remove_all, party_remove_all) : cpp_party_remove_all(); return 0;
    case F_INPUT_RESET: rust ? RS_M(x.self, input_reset, cpp_input_reset) : CPP_M(x.self, input_reset); return 0;
    case F_SET_AI_CONTROL: rust ? RS_M(x.self, set_ai_control, cpp_set_ai_control, x.flag) : CPP_M(x.self, set_ai_control, x.flag); return 0;
    case F_CREATE: {
        const vector3 *pos = &pos_store;
        const matrix *orient = &orient_store;
        Character *c = rust ? RS_M(x.self, create, cpp_create, pos, orient, x.name, x.flag)
                            : CPP_M(x.self, create, pos, orient, x.name, x.flag);
        return char_index(c);
    }
    case F_MAKE_LEADER: return rust ? RS_M(x.self, make_leader, cpp_make_leader) : CPP_M(x.self, make_leader);
    case F_DROP_LEADER: return rust ? RS_M(x.self, drop_leader, cpp_drop_leader) : CPP_M(x.self, drop_leader);
    case F_IS_LEADER: return rust ? RS_M(x.self, is_leader, cpp_is_leader) : CPP_M(x.self, is_leader);
    case F_SKILL_UNLOCKED: return rust ? RS_M(x.self, skill_unlocked, cpp_skill_unlocked, x.a) : CPP_M(x.self, skill_unlocked, x.a);
    case F_SKILL_UNLOCKED_AT_LEVEL:
        return rust ? RS_M(x.self, skill_unlocked_at_level, cpp_skill_unlocked_at_level, x.a) : CPP_M(x.self, skill_unlocked_at_level, x.a);
    case F_INIT_FROM_CHARACTER:
        rust ? RS_M(x.self, init_from_character, cpp_init_from_character, x.c) : CPP_M(x.self, init_from_character, x.c);
        return 0;
    case F_LISTS_INIT: rust ? RS_F(rs_party_lists_init, party_lists_init) : cpp_party_lists_init(); return 0;
    case F_LISTS_ATEXIT_CLEANUP:
#ifdef PL_CHECK_GLUE
        cpp_cleanup();   // static in the unit: the check build has no wrapper for it
#else
        rust ? rs_party_lists_atexit_cleanup() : cpp_cleanup();
#endif
        return 0;
    case F_SET_LEADER: rust ? RS_F(rs_party_set_leader, party_set_leader, x.p) : cpp_party_set_leader(x.p); return 0;
    case F_FROM_HANDLE: return player_index(rust ? RS_F(rs_player_from_handle, player_from_handle, x.a) : cpp_player_from_handle(x.a));
    case F_START_SKILL_COOLDOWN:
        rust ? RS_F(rs_player_start_skill_cooldown, player_start_skill_cooldown, x.c, x.a) : cpp_player_start_skill_cooldown(x.c, x.a);
        return 0;
    case F_REMOVE_MEMBER: return rust ? RS_F(rs_party_remove_member, party_remove_member, x.name) : cpp_party_remove_member(x.name);
    case F_ADD_MEMBER: return player_index(rust ? RS_F(rs_party_add_member, party_add_member, x.name) : cpp_party_add_member(x.name));
    case F_SORT_BY_SPECIES: rust ? RS_F(rs_party_sort_by_species, party_sort_by_species) : cpp_party_sort_by_species(); return 0;
    case F_COUNT_ACTIVE: return rust ? RS_F(rs_party_count_active, party_count_active) : cpp_party_count_active();
    }
    return 0;
}

// A record for a member call: a random one whose handle a set_ai_control can take (a character's or -1).
static Player *pick_self(int f)
{
    Player *p = &Players[rnd_in(MAX_PLAYERS)];
    bool needs_living = f == F_SET_AI_CONTROL || f == F_DROP_LEADER || f == F_INIT_FROM_CHARACTER;
    if (needs_living && p->handle != -1 && !living_from_handle(p->handle))
        p->handle = -1;
    if (f == F_MAKE_LEADER && p->handle != -1 && p->handle != STALE && !living_from_handle(p->handle))
        p->handle = STALE;
    return p;
}

static image start, after_cpp, after_rs;
static char log_cpp[sizeof call_log];

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    unsigned seed = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    rng_state = 0x9e3779b97f4a7c15ull ^ ((uint64_t)seed << 20) ^ seed;
    long runs[F_COUNT] = { 0 }, diffs[F_COUNT] = { 0 }, total = 0;
    const bool trace = getenv("PL_DIFFTEST_TRACE") != NULL;   // names each case on stderr before it runs (a crash)
    localize_strings[934] = (char *)"%s has left the party!\n";
    localize_strings[622] = (char *)"%s has joined the party!\n";
    // The C++ cleanup's address: what the C++ party_lists_init registers.
    capturing = true;
    cpp_party_lists_init();
    capturing = false;
    if (!cpp_cleanup) {
        printf("party_lists_init registered nothing: the atexit rename did not apply\n");
        return 2;
    }

    for (long n = 0; n < cases; n++) {
        int f = rnd_in(F_COUNT);
        random_world(f);
        args x;
        memset(&x, 0, sizeof x);
        x.flag = rnd_in(2) != 0;
        x.c = ch(rnd_in(NCHAR));
        x.name = names[rnd_in(8)];
        if (rnd_in(8) == 0)
            x.name = "Nobody";
        if (rnd_in(10) == 0)
            x.name = NULL;   // Player::create's set_name only
        if (f == F_REMOVE_MEMBER || f == F_ADD_MEMBER)
            if (!x.name)
                x.name = "Nobody";
        int k = rnd_in(6);
        x.a = k < 3 ? char_handle(rnd_in(NCHAR)) : k == 3 ? -1 : k == 4 ? STALE : (int)(rnd() & 0xff);
        x.p = &Players[rnd_in(MAX_PLAYERS)];
        if (f == F_REMOVE_PLAYER) {
            // its own record may hold a character, -1, or a plain object (the obj_from_handle path)
            int h = rnd_in(4);
            x.p->handle = h == 0 ? -1 : h == 1 ? obj_handle(rnd_in(NOBJ)) : x.p->handle;
            if (x.p->handle == STALE || (!living_from_handle(x.p->handle) && !obj_from_handle(x.p->handle)))
                x.p->handle = -1;
            // a leading record is dropped through set_ai_control, which needs a character (or -1)
            if (x.p->handle != -1 && !living_from_handle(x.p->handle))
                x.p->flags &= ~PF_LEADER;
        }
        if (f == F_SET_LEADER && !living_from_handle(x.p->handle) && obj_from_handle(x.p->handle))
            x.p->handle = -1;
        if (f == F_SKILL_UNLOCKED || f == F_SKILL_UNLOCKED_AT_LEVEL) {
            static const int special[] = { -1, 0, 1, 2, 3, 0x1b, 0x16, 0x17, 0x34, 0x23, 0xb };
            x.a = rnd_in(3) ? special[rnd_in(11)] : rnd_in(0x40) - 2;
        }
        if (f == F_START_SKILL_COOLDOWN) {
            // in range, or past the array inside the record (lent_max_hp .. default_chain)
            x.a = rnd_in(8) ? rnd_in(MAX_SKILLS) : MAX_SKILLS + rnd_in(4);
            if (rnd_in(2))
                x.c = ch(rnd_in(NCHAR));
        }
        if (f >= F_INPUT_RESET && f <= F_INIT_FROM_CHARACTER)
            x.self = pick_self(f);
        if (f == F_INIT_FROM_CHARACTER && x.self->handle == -1)
            x.self->handle = x.c->handle;
        log_len = 0;
        call_log[0] = 0;
        if (trace)
            fprintf(stderr, "case %ld: %s\n", n, fn_names[f]);
        take(&start);

        long long r_cpp = call(f, false, x);
        take(&after_cpp);
        memcpy(log_cpp, call_log, log_len + 1);

        put(&start);
        log_len = 0;
        call_log[0] = 0;
        long long r_rs = call(f, true, x);
        take(&after_rs);

        runs[f]++;
        const char *what = NULL;
        if (r_cpp != r_rs)
            what = "return value";
        else if (!same(&after_cpp, &after_rs, &what))
            ;
#ifndef PL_CHECK_GLUE
        else if (strcmp(log_cpp, call_log))
#else
        else if (false)
#endif
            what = "call log";
        if (what) {
            diffs[f]++;
            total++;
            if (total <= 10) {
                printf("case %ld: %s differs: %s (cpp %lld rs %lld)\n", n, fn_names[f], what, r_cpp, r_rs);
                if (!strcmp(what, "call log"))
                    printf("  C++:  %.600s\n  Rust: %.600s\n", log_cpp, call_log);
            }
        }
        put(&start);
    }
    printf("player difftest: seed %u, %ld cases, %ld differences\n", seed, cases, total);
#ifdef PL_CHECK_GLUE
    unsigned long long glue_diffs = rust_player_differences();
    printf("check-glue mode: the glue's check wrappers counted %llu differences\n", glue_diffs);
    if (glue_diffs)
        total++;
#endif
    for (int f = 0; f < F_COUNT; f++)
        printf("  %-40s %7ld calls %7ld differences\n", fn_names[f], runs[f], diffs[f]);
    return total ? 1 : 0;
}
