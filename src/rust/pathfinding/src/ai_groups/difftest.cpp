// The differential test of the Rust port's ai_groups module (2026-12-14, round 3: src/rust/notes/ai_groups.md;
// tools/rust-ai_groups-difftest.mjs builds and runs it). Not original code, no game files.
//
// One instance of the data, as in the game's check build (objects-design.md): the Rust library compiled alone
// (ai_groups/difftest_root.rs) owns ai_groups and the three think arrays; the unit, compiled with RUST_AI_GROUPS,
// gives the C++ reference bodies (cpp_<name>); the glue (modern/rust_ai_groups.cpp, its public names renamed away)
// gives the shims. This file's public names call the C++ bodies.
//
// Each case: twelve fake characters (handles, types, positions, forward vectors, flags, AI flags / target / group /
// first goal flags, HP, AP as a short, char_info ranges; some on the living list, the rest not), random groups
// (members, enemy handles, leader, flags, timers), random think arrays, and per-character answers for every query the
// unit makes (statuses, combat style, max HP / AP, line of sight, is_enemy, modes, engaged and attacking counts,
// cast permissions, attack ratings, the support spell choice), then one of the 18 functions with random arguments,
// first the C++ body, then (from the same saved state, the mocks' sequences reset) the Rust export. Compared: the
// result, every byte of the groups, the think arrays, the characters, Party_controller_check, the console globals,
// and the ordered log of every call into other C++ (floats by bits; the support spell mock logs the candidate list).
// Exit code 0 when nothing differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "engine/rust/ai_groups_rust.h"
#include "engine/objects/objects.h"
#include "engine/combat/combat.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/multi/multi.h"

// ---- a small generator (xorshift) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static float rnd_f(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / 16777216.0f; }

// ---- the call log ----
static char call_log[1 << 16];
static size_t log_len;
static bool log_full;
static void logf(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int n = vsnprintf(call_log + log_len, sizeof call_log - log_len, fmt, ap);
    va_end(ap);
    if (n > 0 && log_len + n < sizeof call_log)
        log_len += n;
    else
        log_full = true;
}
static unsigned fb(float f) { unsigned u; memcpy(&u, &f, 4); return u; }

// ---- the fake world ----
enum { NCH = 12 };
struct alignas(16) char_block { unsigned char b[sizeof(Character)]; };
struct alignas(16) info_block { unsigned char b[sizeof(char_info)]; };
struct answers {
    unsigned status;            // bit per status id (0..31)
    int style, max_hp, max_ap, engaged, engaged_ign, attackers, mode_disabled, casting, can_cast13, can_cast15, enemy_mask;
    unsigned los_mask;          // line of sight to character k
    float rating;
    int support_spell, support_pick;
    int player_flags;           // -1: no player
};
struct world {
    char_block chars[NCH];
    info_block infos[NCH];
    answers ans[NCH];
    int rand_calls, frand_calls, timer_now;
};
static world W;
static Character *wch(int i) { return (Character *)W.chars[i].b; }
static int ci(const void *p)
{
    for (int i = 0; i < NCH; i++)
        if (p == wch(i)) return i;
    return p ? -2 : -1;
}
static int ai_ci(const void *p) { return ci((const unsigned char *)p - offsetof(Character, ai)); }
static int gi(const void *p) { return p ? (int)(((const unsigned char *)p - (const unsigned char *)ai_groups) / (long)sizeof(ai_group)) : -1; }
static Player fake_players[NCH];
static mp_player fake_mp;

// ---- the mocks ----
Character *living_from_handle(int h)
{
    for (int i = 0; i < NCH; i++)
        if (wch(i)->handle == h && h != -1)
            return wch(i);
    return NULL;
}
void GameTimer::invalidate() { logf("invalidate(%d) ", value); value = -1; }
void GameTimer::SetTimeout(int ms) { logf("set(%d %d) ", value, ms); value = W.timer_now + ms; }
void GameTimer::SetRandomTimeout(int a, int b) { logf("set_random(%d %d %d) ", value, a, b); value = W.timer_now + a + (b - a) / 3; }
bool GameTimer::elapsed() { logf("elapsed(%d) ", value); return value >= 0 && value <= W.timer_now; }
bool Character::has_status(int id) { logf("has_status(%d %d) ", ci(this), id); return (W.ans[ci(this)].status >> (id & 31)) & 1; }
int ai_state::get_combat_style() { logf("style(%d) ", ai_ci(this)); return W.ans[ai_ci(this)].style; }
int Character::get_max_stat(int s) { logf("max_stat(%d %d) ", ci(this), s); return s ? W.ans[ci(this)].max_ap : W.ans[ci(this)].max_hp; }
bool Character::has_line_of_sight_to(Character *t) { logf("los(%d %d) ", ci(this), ci(t)); return (W.ans[ci(this)].los_mask >> (ci(t) & 31)) & 1; }
void ai_state::goals_remove_type1() { logf("goals_remove_type1(%d) ", ai_ci(this)); }
bool ai_state::is_mode(int mode, int sub) { logf("is_mode(%d %d %d) ", ai_ci(this), mode, sub); return mode == AI_STATE_DISABLED && W.ans[ai_ci(this)].mode_disabled; }
float distance(const vector3 *a, const vector3 *b)
{
    float dx = a->x - b->x, dy = a->y - b->y, dz = a->z - b->z;
    float d = sqrtf(dx * dx + dy * dy + dz * dz);
    logf("distance(%08x) ", fb(d));
    return d;
}
void combat_mode_set(bool on) { logf("combat_mode_set(%d) ", (int)on); }
int ai_state::add_attack(Character *t, int pr) { logf("add_attack(%d %d %d) ", ai_ci(this), ci(t), pr); return 0; }
void ai_state::process_goals() { logf("process_goals(%d) ", ai_ci(this)); }
int ai_state::count_engaged_attackers(bool ign) { logf("engaged(%d %d) ", ai_ci(this), (int)ign); return ign ? W.ans[ai_ci(this)].engaged_ign : W.ans[ai_ci(this)].engaged; }
bool ai_state::is_casting() { logf("is_casting(%d) ", ai_ci(this)); return W.ans[ai_ci(this)].casting; }
int ai_state::count_attackers() { logf("attackers(%d) ", ai_ci(this)); return W.ans[ai_ci(this)].attackers; }
bool Character::can_cast_spell(int s) { logf("can_cast(%d %d) ", ci(this), s); return s == 0x13 ? W.ans[ci(this)].can_cast13 : W.ans[ci(this)].can_cast15; }
int ai_state::choose_support_spell(boss_target *list, int n, boss_target **out)
{
    int me = ai_ci(this);
    logf("support(%d %d:", me, n);
    for (int i = 0; i < n && i < 6; i++)
        logf(" %d/%08x/%u", ci(list[i].character), fb(list[i].score), list[i].flags);
    logf(") ");
    if (W.ans[me].support_pick >= 0 && W.ans[me].support_pick < n)
        *out = &list[W.ans[me].support_pick];
    return W.ans[me].support_spell;
}
int ai_state::add_cast_spell(int s, int pr) { logf("add_cast(%d %d %d) ", ai_ci(this), s, pr); return 0; }
int ai_state::add_cast_at_target(int s, Character *t, int pr) { logf("add_cast_at(%d %d %d %d) ", ai_ci(this), s, ci(t), pr); return 0; }
float living_combat::attack_rating()
{
    int i = ci((const unsigned char *)this - offsetof(Character, combat));
    logf("rating(%d) ", i);
    return W.ans[i].rating;
}
float frand()
{
    uint32_t s = (uint32_t)W.frand_calls++ * 2654435761u + 12345u;
    float r = (float)(s >> 9) / 8388608.0f;
    logf("frand(%08x) ", fb(r));
    return r;
}
Player *player_from_handle(int h)
{
    logf("player(%d) ", h);
    for (int i = 0; i < NCH; i++)
        if (wch(i)->handle == h && h != -1 && W.ans[i].player_flags >= 0) {
            fake_players[i].flags = W.ans[i].player_flags;
            return &fake_players[i];
        }
    return NULL;
}
bool Character::is_enemy(Character *o) { logf("is_enemy(%d %d) ", ci(this), ci(o)); return (W.ans[ci(this)].enemy_mask >> (ci(o) & 31)) & 1; }
void vector3::normalize()
{
    float l = sqrtf(x * x + y * y + z * z);
    logf("normalize(%08x %08x %08x) ", fb(x), fb(y), fb(z));
    if (l > 0.0f) { x /= l; y /= l; z /= l; }
}
int rand()
{
    uint32_t s = (uint32_t)W.rand_calls++ * 1103515245u + 12345u;
    int r = (int)((s >> 16) & 0x7fff);
    logf("rand(%d) ", r);
    return r;
}
void process_command(int mask) { logf("process_command(%d) ", mask); arg_type = (unsigned)(rnd() & 0xc1); }
void print_to_console(const char *text, int flags) { logf("print(%s %d) ", text, flags); }

// ---- the public names: the C++ bodies (the reference) ----
void ai_groups_reset() { cpp_ai_groups_reset(); }
void ai_groups_restart_timers() { cpp_ai_groups_restart_timers(); }
ai_group *ai_group_create(Character *c) { return cpp_ai_group_create(c); }
void ai_group_add_member(ai_group *g, Character *c) { cpp_ai_group_add_member(g, c); }
void ai_group_remove_member(Character *c) { cpp_ai_group_remove_member(c); }
void ai_groups_frame() { cpp_ai_groups_frame(); }
void ai_group_combat_think(ai_group *g) { cpp_ai_group_combat_think(g); }
int ai_group_count_helpless(ai_group *g) { return cpp_ai_group_count_helpless(g); }
int character_is_helpless(Character *c) { return cpp_character_is_helpless(c); }
bool ai_member_skips_group_orders(Character *c) { return cpp_ai_member_skips_group_orders(c); }
void ai_group_think_style0(Character *c, ai_group *g) { cpp_ai_group_think_style0(c, g); }
void ai_group_order_attack(Character *c, Character *t, ai_group *g, bool m) { cpp_ai_group_order_attack(c, t, g, m); }
void ai_group_think_style1(Character *c, ai_group *g) { cpp_ai_group_think_style1(c, g); }
void ai_group_think_style2(Character *c, ai_group *g) { cpp_ai_group_think_style2(c, g); }
void ai_group_think_caster(Character *c, ai_group *g, int f) { cpp_ai_group_think_caster(c, g, f); }
void ai_group_collect_enemies(ai_group *g) { cpp_ai_group_collect_enemies(g); }
void ai_group_shuffle_enemies(ai_group *g) { cpp_ai_group_shuffle_enemies(g); }
void cmd_party_controller_check() { cpp_cmd_party_controller_check(); }

// ---- the state compared ----
struct region { const char *name; void *p; size_t n; };
static region regions[] = {
    { "ai_groups", (void *)ai_groups, sizeof(ai_group) * 10 },
    { "ai_think_enemies", (void *)ai_think_enemies, sizeof(Character *) * 10 },
    { "ai_think_members", (void *)ai_think_members, sizeof(Character *) * 6 },
    { "ai_think_num_members", (void *)&ai_think_num_members, sizeof(int) },
    { "world", (void *)&W, sizeof(W) },
    { "Party_controller_check", (void *)&Party_controller_check, sizeof(bool) },
    { "arg_type", (void *)&arg_type, sizeof(arg_type) },
    { "game_flags", (void *)&game_flags, sizeof(int) },
    { "cur_character", (void *)&cur_character, sizeof(cur_character) },
    { "living_list", (void *)&living_list, sizeof(Character) },
};
enum { NREG = sizeof(regions) / sizeof(regions[0]) };
static size_t state_size() { size_t n = 0; for (int i = 0; i < NREG; i++) n += regions[i].n; return n; }
static void save(unsigned char *b) { for (int i = 0; i < NREG; i++) { memcpy(b, regions[i].p, regions[i].n); b += regions[i].n; } }
static void load(const unsigned char *b) { for (int i = 0; i < NREG; i++) { memcpy(regions[i].p, b, regions[i].n); b += regions[i].n; } }
static const char *diff_state(const unsigned char *a, const unsigned char *b, size_t *off)
{
    for (int i = 0; i < NREG; i++) {
        if (memcmp(a, b, regions[i].n)) {
            size_t o = 0;
            while (a[o] == b[o]) o++;
            *off = o;
            return regions[i].name;
        }
        a += regions[i].n;
        b += regions[i].n;
    }
    return NULL;
}

// ---- the world generator ----
static int rnd_handle_or_junk()
{
    int r = rnd_in(10);
    if (r == 0) return -1;
    if (r == 1) return 99999;
    return wch(rnd_in(NCH))->handle;
}
static void make_world()
{
    memset(&W, 0, sizeof W);
    W.timer_now = 1000 + rnd_in(5000);
    living_list.live_next = living_list.live_prev = &living_list;
    for (int i = 0; i < NCH; i++) {
        Character *c = wch(i);
        char_info *info = (char_info *)W.infos[i].b;
        c->handle = 1000 * (1 + rnd_in(50)) + i;
        c->type = rnd_in(4) == 0 ? 4 : rnd_in(2) ? 7 : 5;
        c->pos = vector3(rnd_f(-20, 20), rnd_f(-4, 4), rnd_f(-20, 20));
        c->orient.fvec = vector3(rnd_f(-1, 1), rnd_f(-0.3f, 0.3f), rnd_f(-1, 1));
        c->flags = rnd_in(6) == 0 ? (rnd() & 0x20003) : 0;
        c->obj_flags = rnd_in(6) ? 1 : 0;
        c->ai.flags = rnd() & 0xd1;
        c->ai.target = rnd_in(3) ? -1 : rnd_handle_or_junk();
        c->ai.goals[0].flags = rnd_in(6) == 0 ? 0x100 : 0;
        c->hp = rnd_f(0, 120);
        c->ap = (short)(rnd_in(120) - 5);
        c->info = info;
        info->fov_range = rnd_f(5, 40);
        info->detection_range = rnd_f(0, 15);
        answers &a = W.ans[i];
        a.status = rnd_in(3) ? 0 : (rnd() & ((1u << 0) | (1u << 1) | (1u << 4) | (1u << 8) | (1u << 9) | (1u << 10) | (1u << 16)));
        a.style = rnd_in(6);
        a.max_hp = rnd_in(10) ? 50 + rnd_in(100) : 0;
        a.max_ap = rnd_in(10) ? 20 + rnd_in(100) : 0;
        a.engaged = rnd_in(3) ? 0 : rnd_in(12);
        a.engaged_ign = rnd_in(4);
        a.attackers = rnd_in(4) ? 0 : 1;
        a.mode_disabled = rnd_in(8) == 0;
        a.casting = rnd_in(8) == 0;
        a.can_cast13 = rnd_in(3) != 0;
        a.can_cast15 = rnd_in(2);
        a.enemy_mask = (int)(rnd() & 0xfff);
        a.los_mask = rnd() & 0xfff;
        a.rating = rnd_f(0, 50) * (rnd_in(10) ? 1.0f : 0.0f);
        a.support_spell = rnd_in(3) ? -1 : rnd_in(30);
        a.support_pick = rnd_in(8) - 1;
        a.player_flags = rnd_in(3) ? -1 : rnd_in(8);
        if (rnd_in(4)) {
            c->live_prev = living_list.live_prev;
            c->live_next = &living_list;
            living_list.live_prev->live_next = c;
            living_list.live_prev = c;
        }
    }
    // groups
    for (int k = 0; k < 10; k++) {
        ai_group *g = &ai_groups[k];
        memset(g, 0, sizeof *g);
        g->count = rnd_in(3) == 0 ? 0 : 1 + rnd_in(6);
        for (int m = 0; m < 6; m++)
            g->members[m] = m < g->count ? rnd_handle_or_junk() : (rnd_in(2) ? -1 : 0);
        g->num_enemies = rnd_in(4) ? rnd_in(11) : rnd_in(3);
        for (int e = 0; e < 10; e++)
            g->enemies[e] = rnd_handle_or_junk();
        g->leader = g->count ? (rnd_in(5) ? g->members[0] : rnd_handle_or_junk()) : -1;
        g->flags = rnd() & 0x1d;
        g->timer.value = rnd_in(4) == 0 ? -1 : W.timer_now - 500 + rnd_in(1000);
    }
    for (int i = 0; i < NCH; i++)
        wch(i)->ai.group = rnd_in(3) ? &ai_groups[rnd_in(10)] : NULL;
    // think arrays
    ai_think_num_members = rnd_in(7);
    for (int i = 0; i < 6; i++)
        ai_think_members[i] = i < ai_think_num_members ? wch(rnd_in(NCH)) : (rnd_in(2) ? wch(rnd_in(NCH)) : NULL);
    for (int i = 0; i < 10; i++)
        ai_think_enemies[i] = rnd_in(8) ? wch(rnd_in(NCH)) : NULL;
    game_flags = rnd_in(4) == 0 ? 2 : 1;
    fake_mp.flags = rnd_in(2);
    mp_local_player = rnd_in(3) ? &fake_mp : NULL;
    cur_character = rnd_in(5) ? wch(rnd_in(NCH)) : wch(0);
    Party_controller_check = rnd_in(2);
    calling_a_command_function = rnd_in(2);
    doing_help_for_comand = rnd_in(2);
    checking_status_for_command = rnd_in(2);
}

// ---- one function on both sides ----
enum {
    F_RESET, F_RESTART, F_CREATE, F_ADD, F_REMOVE, F_FRAME, F_THINK, F_COUNT_HELPLESS, F_HELPLESS, F_SKIPS, F_STYLE0,
    F_ORDER, F_STYLE1, F_STYLE2, F_CASTER, F_COLLECT, F_SHUFFLE, F_CMD, F_N
};
static const char *const fname[F_N] = {
    "ai_groups_reset", "ai_groups_restart_timers", "ai_group_create", "ai_group_add_member", "ai_group_remove_member",
    "ai_groups_frame", "ai_group_combat_think", "ai_group_count_helpless", "character_is_helpless",
    "ai_member_skips_group_orders", "ai_group_think_style0", "ai_group_order_attack", "ai_group_think_style1",
    "ai_group_think_style2", "ai_group_think_caster", "ai_group_collect_enemies", "ai_group_shuffle_enemies",
    "cmd_party_controller_check",
};
struct args { Character *c, *t; ai_group *g; int flag; };
static long long run(int f, const args &a, bool rust)
{
    switch (f) {
    case F_RESET: rust ? rs_ai_groups_reset() : cpp_ai_groups_reset(); return 0;
    case F_RESTART: rust ? rs_ai_groups_restart_timers() : cpp_ai_groups_restart_timers(); return 0;
    case F_CREATE: return gi(rust ? rs_ai_group_create(a.c) : cpp_ai_group_create(a.c));
    case F_ADD: rust ? rs_ai_group_add_member(a.g, a.c) : cpp_ai_group_add_member(a.g, a.c); return 0;
    case F_REMOVE: rust ? rs_ai_group_remove_member(a.c) : cpp_ai_group_remove_member(a.c); return 0;
    case F_FRAME: rust ? rs_ai_groups_frame() : cpp_ai_groups_frame(); return 0;
    case F_THINK: rust ? rs_ai_group_combat_think(a.g) : cpp_ai_group_combat_think(a.g); return 0;
    case F_COUNT_HELPLESS: return rust ? rs_ai_group_count_helpless(a.g) : cpp_ai_group_count_helpless(a.g);
    case F_HELPLESS: return rust ? rs_character_is_helpless(a.c) : cpp_character_is_helpless(a.c);
    case F_SKIPS: return rust ? rs_ai_member_skips_group_orders(a.c) : cpp_ai_member_skips_group_orders(a.c);
    case F_STYLE0: rust ? rs_ai_group_think_style0(a.c, a.g) : cpp_ai_group_think_style0(a.c, a.g); return 0;
    case F_ORDER: rust ? rs_ai_group_order_attack(a.c, a.t, a.g, a.flag & 1) : cpp_ai_group_order_attack(a.c, a.t, a.g, a.flag & 1); return 0;
    case F_STYLE1: rust ? rs_ai_group_think_style1(a.c, a.g) : cpp_ai_group_think_style1(a.c, a.g); return 0;
    case F_STYLE2: rust ? rs_ai_group_think_style2(a.c, a.g) : cpp_ai_group_think_style2(a.c, a.g); return 0;
    case F_CASTER: rust ? rs_ai_group_think_caster(a.c, a.g, a.flag) : cpp_ai_group_think_caster(a.c, a.g, a.flag); return 0;
    case F_COLLECT: rust ? rs_ai_group_collect_enemies(a.g) : cpp_ai_group_collect_enemies(a.g); return 0;
    case F_SHUFFLE: rust ? rs_ai_group_shuffle_enemies(a.g) : cpp_ai_group_shuffle_enemies(a.g); return 0;
    case F_CMD: rust ? rs_cmd_party_controller_check() : cpp_cmd_party_controller_check(); return 0;
    }
    return 0;
}

int main(int argc, char **argv)
{
    int cases = argc > 1 ? atoi(argv[1]) : 100000;
    rng_state = 0x9e3779b97f4a7c15ull ^ (uint64_t)(argc > 2 ? atoll(argv[2]) : 1);
    size_t n = state_size();
    unsigned char *s0 = (unsigned char *)malloc(n), *s1 = (unsigned char *)malloc(n), *s2 = (unsigned char *)malloc(n);
    static char log1[sizeof call_log];
    long long calls[F_N] = {}, diffs[F_N] = {}, total = 0;
    int shown = 0;
    for (int c = 0; c < cases; c++) {
        int f = c % F_N;
        make_world();
        args a;
        a.c = wch(rnd_in(NCH));
        a.t = rnd_in(8) ? wch(rnd_in(NCH)) : NULL;
        a.g = &ai_groups[rnd_in(10)];
        a.flag = rnd_in(2);
        if (f == F_CREATE && rnd_in(6) == 0)   // all groups used
            for (int k = 0; k < 10; k++) if (!ai_groups[k].count) ai_groups[k].count = 1;
        if (f == F_ADD && rnd_in(3) == 0) a.g->count = 6;
        if ((f == F_CASTER || f == F_THINK) && rnd_in(2)) {
            // the caster's second stage: weak members (0-5), strong enemies (6-11), AP to spare, no support spell
            ai_think_num_members = 2 + rnd_in(5);
            for (int i = 0; i < 6; i++) {
                ai_think_members[i] = wch(i);
                W.ans[i].rating = rnd_f(0.1f, 3.0f);
            }
            a.g->num_enemies = 1 + rnd_in(10);
            for (int i = 0; i < 10; i++) {
                ai_think_enemies[i] = wch(6 + rnd_in(6));
                W.ans[6 + i % 6].rating = rnd_f(10.0f, 50.0f);
            }
            a.c = wch(rnd_in(6));
            W.ans[ci(a.c)].support_spell = -1;
            W.ans[ci(a.c)].status = 0;
            a.c->ai.flags &= ~1u;
            a.c->ai.goals[0].flags = 0;
            a.c->flags = 0;
            a.c->ap = (short)(50 + rnd_in(50));
            a.flag = 0;
        }
        if (f == F_REMOVE && rnd_in(4)) {      // the character in its group, sometimes as the leader
            ai_group *g = &ai_groups[rnd_in(10)];
            if (g->count == 0) g->count = 1 + rnd_in(6);
            a.c->ai.group = g;
            int slot = rnd_in(g->count);
            if (rnd_in(5)) g->members[slot] = a.c->handle;
            if (rnd_in(2)) g->leader = a.c->handle;
        }
        save(s0);
        // the C++ side; the per-side sequences (rand, frand, process_command's arg_type) start equal
        uint64_t keep = rng_state;
        log_len = 0; log_full = false; call_log[0] = 0;
        long long r1 = run(f, a, false);
        size_t l1 = log_len;
        memcpy(log1, call_log, l1);
        save(s1);
        load(s0);
        rng_state = keep;
        log_len = 0; call_log[0] = 0;
        long long r2 = run(f, a, true);
        save(s2);
        calls[f]++;
        size_t off = 0;
        const char *where = diff_state(s1, s2, &off);
        bool d = r1 != r2 || where || l1 != log_len || memcmp(log1, call_log, l1) || log_full;
        if (d) {
            diffs[f]++;
            total++;
            if (shown++ < 10) {
                printf("case %d %s: result cpp %lld rs %lld", c, fname[f], r1, r2);
                if (where) printf("; state %s +0x%zx", where, off);
                if (l1 != log_len || memcmp(log1, call_log, l1))
                    printf("\n  log cpp: %.*s\n  log rs:  %.*s", (int)(l1 > 700 ? 700 : l1), log1, (int)(log_len > 700 ? 700 : log_len), call_log);
                printf("\n");
            }
        }
    }
    printf("ai_groups difftest: %d cases\n", cases);
    for (int f = 0; f < F_N; f++)
        printf("  %-30s %8lld calls %6lld differences\n", fname[f], calls[f], diffs[f]);
    printf("ai_groups difftest: %lld differences\n", total);
    return total ? 1 : 0;
}
