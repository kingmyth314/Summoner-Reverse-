// The Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/ai_groups.md and objects-design.md, 2026-12-14):
// the glue of the module ai_groups (game/unnamed_ai_groups_0x492b00.cpp; Rust owns ai_groups and the think arrays)
// for tools/link-build.mjs --rust / --rust-check. Empty without RUST_AI_GROUPS. Not original code.
//
// The data: ai_groups.rs defines ai_groups[10], ai_think_enemies, ai_think_num_members and ai_think_members under
// their C names (the unit does not, in either Rust build); every Character's ai.group points into ai_groups, and the
// C++ that writes through it (player.cpp, level_scripts.cpp) writes the Rust's memory.
//
// --rust (RUST_AI_GROUPS): each of the 18 public names forwards to the Rust export rs_<name>; the C++ bodies, renamed
// cpp_<name> in the unit, are linked but not called.
//
// --rust-check (RUST_AI_GROUPS_CHECK as well): one instance of the data (objects-design.md, section 1). The 10
// compared functions run the Rust, then the C++ over the state restored from a snapshot, and return the C++ result:
//   - character_is_helpless, ai_group_count_helpless, ai_member_skips_group_orders write nothing (has_status,
//     player_from_handle: read only): results compared;
//   - ai_groups_reset / restart_timers / create: all ten groups (the timers' SetTimeout reads the frame's ticker, the
//     same for both sides) and, for create, the character's ai.group;
//   - add_member / remove_member: the group (84 bytes: remove_member's -1 past members[] lands inside it) and the
//     character's ai.group;
//   - collect_enemies / shuffle_enemies: the group, the three think arrays and the rand state (the shuffle draws).
//     Their callees read only (Observed 2026-12-14; round 2's ai_think notes for has_line_of_sight_to: the caller's ray
//     and hit only): living_from_handle, is_enemy, distance, has_line_of_sight_to, has_status, vector3::normalize on a
//     local.
// The 8 trace-only functions run the C++ alone: ai_groups_frame and the think passes give orders (add_attack,
// process_goals, combat_mode_set, the casts: goals, modes, paths, network messages), and the console command prints.
// Only the outermost call compares (the depth guard). The other modules that call into this unit (ai, ai_think,
// spells, ...) reach it from outside; a nested call of a compared function here sees only what the snapshot holds.
#ifdef RUST_AI_GROUPS
#ifndef RUST_AI_GROUPS_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/ai_groups.rs, the public names tools/retire-aliases/ai_groups.txt

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include "engine/rust/ai_groups_rust.h"
#include "engine/objects/objects.h"
#include "engine/combat/combat.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/multi/multi.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_RESET, F_RESTART_TIMERS, F_CREATE, F_ADD_MEMBER, F_REMOVE_MEMBER, F_FRAME, F_COMBAT_THINK, F_COUNT_HELPLESS,
    F_IS_HELPLESS, F_SKIPS_ORDERS, F_STYLE0, F_ORDER_ATTACK, F_STYLE1, F_STYLE2, F_CASTER, F_COLLECT_ENEMIES, F_SHUFFLE,
    F_CMD, F_COUNT
};
static_assert(F_COUNT == RS_AG_FUNCS, "rust_ai_groups: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "ai_groups_reset", "ai_groups_restart_timers", "ai_group_create", "ai_group_add_member", "ai_group_remove_member",
    "ai_groups_frame", "ai_group_combat_think", "ai_group_count_helpless", "character_is_helpless",
    "ai_member_skips_group_orders", "ai_group_think_style0", "ai_group_order_attack", "ai_group_think_style1",
    "ai_group_think_style2", "ai_group_think_caster", "ai_group_collect_enemies", "ai_group_shuffle_enemies",
    "cmd_party_controller_check",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = { 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 1, 1, 0 };

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_AI_GROUPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *rs_cb_ag_living_from_handle(int h) { return living_from_handle(h); }
void rs_cb_ag_timer_invalidate(GameTimer *t) { t->invalidate(); }
void rs_cb_ag_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
void rs_cb_ag_timer_set_random(GameTimer *t, int min_ms, int max_ms) { t->SetRandomTimeout(min_ms, max_ms); }
bool rs_cb_ag_timer_elapsed(GameTimer *t) { return t->elapsed(); }
#endif
bool rs_cb_ag_mp_local_flag1() { return mp_local_player && (mp_local_player->flags & 1); }
#ifndef RUST_AI_GROUPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_cb_ag_has_status(Character *c, int id) { return c->has_status(id); }
int rs_cb_ag_get_combat_style(ai_state *s) { return s->get_combat_style(); }
int rs_cb_ag_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
bool rs_cb_ag_has_line_of_sight_to(Character *c, Character *t) { return c->has_line_of_sight_to(t); }
void rs_cb_ag_goals_remove_type1(ai_state *s) { s->goals_remove_type1(); }
bool rs_cb_ag_is_mode(ai_state *s, int mode, int sub) { return s->is_mode(mode, sub); }
float rs_cb_ag_distance(const vector3 *a, const vector3 *b) { return distance(a, b); }
void rs_cb_ag_combat_mode_set(bool on) { combat_mode_set(on); }
int rs_cb_ag_add_attack(ai_state *s, Character *t, int priority) { return s->add_attack(t, priority); }
void rs_cb_ag_process_goals(ai_state *s) { s->process_goals(); }
int rs_cb_ag_count_engaged_attackers(ai_state *s, bool ignore_goals) { return s->count_engaged_attackers(ignore_goals); }
bool rs_cb_ag_is_casting(ai_state *s) { return s->is_casting(); }
int rs_cb_ag_count_attackers(ai_state *s) { return s->count_attackers(); }
bool rs_cb_ag_can_cast_spell(Character *c, int spell) { return c->can_cast_spell(spell); }
int rs_cb_ag_choose_support_spell(ai_state *s, boss_target *list, int n, boss_target **chosen)
{
    return s->choose_support_spell(list, n, chosen);
}
int rs_cb_ag_add_cast_spell(ai_state *s, int spell, int priority) { return s->add_cast_spell(spell, priority); }
int rs_cb_ag_add_cast_at_target(ai_state *s, int spell, Character *t, int priority) { return s->add_cast_at_target(spell, t, priority); }
#endif
float rs_cb_ag_attack_rating(living_combat *c) { return c->attack_rating(); }
#ifndef RUST_AI_GROUPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float rs_cb_ag_frand() { return frand(); }
#endif
bool rs_cb_ag_player_flag4(int h)
{
    Player *p = player_from_handle(h);
    return p && (p->flags & 4);
}
#ifndef RUST_AI_GROUPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_cb_ag_is_enemy(Character *c, Character *o) { return c->is_enemy(o); }
void rs_cb_ag_normalize(vector3 *v) { v->normalize(); }
#endif
#ifndef RUST_AI_GROUPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_cb_ag_rand() { return rand(); }
#endif
#ifndef RUST_AI_GROUPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ag_process_command(unsigned int mask) { process_command(mask); }
#endif
// The console macro's help and status texts, as the C++ prints them.
void rs_cb_ag_cmd_help()
{
    sprintf(string_buffer, "Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n",
            "party_controller_check", "Party_controller_check");
    print_to_console(string_buffer, 0);
}
void rs_cb_ag_cmd_status()
{
    sprintf(string_buffer, "%s is %s\n", "party_controller_check", Party_controller_check ? "TRUE" : "FALSE");
    print_to_console(string_buffer, 0);
}
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "ai_groups", F_COUNT, fn_names, rs_ai_groups_counters, fn_checked);
#ifdef RUST_AI_GROUPS_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif

#ifdef FIXED_BUILD
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_extra(char *buf, size_t cap)
{
    snprintf(buf, cap, "; events: remove_member writes past members[] %llu", rs_ai_groups_counters[RS_AG_FUNCS]);
}
static void rust_ai_groups_atexit()
{
    char extra[120];
    report_extra(extra, sizeof extra);
    rg_report(&M, &fmt, check_build, "at exit", extra);
}
// The layout of the Rust-owned data against the C++ declarations (objects-design.md, section 4).
static void layout_check()
{
    const long long *r = rs_ai_groups_layout;
    bool ok = r[0] == (long long)sizeof(ai_groups) && r[1] == (long long)sizeof(ai_think_enemies)
              && r[2] == (long long)sizeof(ai_think_members) && r[3] == (long long)sizeof(ai_group)
              && ((uintptr_t)ai_groups & 15) == 0 && ((uintptr_t)ai_think_enemies & 15) == 0
              && ((uintptr_t)ai_think_members & 15) == 0;
    exp_log("rust ai_groups: layout %s: Rust ai_groups %lld ai_think_enemies %lld ai_think_members %lld ai_group %lld; "
            "C++ %zu / %zu / %zu / %zu; ai_groups at %p", ok ? "same" : "differs", r[0], r[1], r[2], r[3], sizeof(ai_groups),
            sizeof(ai_think_enemies), sizeof(ai_think_members), sizeof(ai_group), (void *)ai_groups);
}
void rust_ai_groups_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, rust_ai_groups_atexit)) {
    case 1: {
        int n = 0;
        for (int f = 0; f < F_COUNT; f++)
            n += fn_checked[f];
        if (check_build)
            exp_log("rust ai_groups: check mode (--rust-check): one instance of the Rust-owned groups; %d functions "
                    "compared (Rust, then the C++ over the restored state; the C++ result is used), %d trace-only", n,
                    F_COUNT - n);
        else
            exp_log("rust ai_groups: --rust: the %d functions of the AI groups unit run in Rust; Rust owns ai_groups and "
                    "the think arrays", F_COUNT);
        layout_check();
        break;
    }
    case 2: {
        char extra[120];
        report_extra(extra, sizeof extra);
        rg_report(&M, &fmt, check_build, "5 s", extra);
        break;
    }
    }
}
#else
void rust_ai_groups_frame() {}
#endif // FIXED_BUILD

void rust_ai_groups_level_loaded() {}

// ---- The public names -------------------------------------------------------------------------------------------------

#ifdef RUST_AI_GROUPS_CHECK
static rg_snapshot snap;
#define PURE(F, T, RS, CPP)                                                                                              \
    do {                                                                                                                \
        RG_NESTED(&M, F, CPP);                                                                                          \
        rg_check k;                                                                                                     \
        rg_begin(&k, &M, F);                                                                                            \
        T r_ = RS;                                                                                                      \
        M.cpp[F]++;                                                                                                     \
        T v_ = CPP;                                                                                                     \
        rg_ck_i(&k, "result", r_, v_);                                                                                  \
        if (rg_end(&k))                                                                                                 \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                               \
        return v_;                                                                                                      \
    } while (0)
#define TRACE(F, RS, CPP) RG_TRACE_ONLY(&M, F, CPP)
// A void function with a snapshot: SNAPPED(F, <the ranges>, rs call, cpp call).
#define SNAPPED(F, RANGES, RS, CPP)                                                                                      \
    do {                                                                                                                \
        RG_NESTED(&M, F, CPP);                                                                                          \
        rg_check k;                                                                                                     \
        rg_begin(&k, &M, F);                                                                                            \
        rg_snap_clear(&snap);                                                                                           \
        RANGES;                                                                                                         \
        rg_snap_save(&snap);                                                                                            \
        RS;                                                                                                             \
        rg_snap_mid(&snap);                                                                                             \
        M.cpp[F]++;                                                                                                     \
        CPP;                                                                                                            \
        rg_snap_compare(&snap, &k, true);                                                                               \
        if (rg_end(&k))                                                                                                 \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                               \
    } while (0)
static void snap_groups() { rg_snap_add(&snap, "ai_groups", (void *)ai_groups, sizeof(ai_groups)); }
static void snap_group(ai_group *g)
{
    if (g)
        rg_snap_add(&snap, "group", (void *)g, sizeof(ai_group));
}
static void snap_think()
{
    rg_snap_add(&snap, "ai_think_enemies", (void *)ai_think_enemies, sizeof(ai_think_enemies));
    rg_snap_add(&snap, "ai_think_members", (void *)ai_think_members, sizeof(ai_think_members));
    RG_SNAP_VAR(&snap, ai_think_num_members);
}
#define CH_GROUP(c) rg_snap_add(&snap, "c->ai.group", (void *)&(c)->ai.group, sizeof(ai_group *))
#else
#define PURE(F, T, RS, CPP) return RS
#define TRACE(F, RS, CPP) return RS
#define SNAPPED(F, RANGES, RS, CPP) RS
#endif

void ai_groups_reset() { SNAPPED(F_RESET, snap_groups(), rs_ai_groups_reset(), cpp_ai_groups_reset()); }
void ai_groups_restart_timers()
{
    SNAPPED(F_RESTART_TIMERS, snap_groups(), rs_ai_groups_restart_timers(), cpp_ai_groups_restart_timers());
}

ai_group *ai_group_create(Character *c)
{
#ifdef RUST_AI_GROUPS_CHECK
    RG_NESTED(&M, F_CREATE, cpp_ai_group_create(c));
    rg_check k;
    rg_begin(&k, &M, F_CREATE);
    rg_snap_clear(&snap);
    snap_groups();
    CH_GROUP(c);
    rg_snap_save(&snap);
    ai_group *r = rs_ai_group_create(c);
    rg_snap_mid(&snap);
    M.cpp[F_CREATE]++;
    ai_group *v = cpp_ai_group_create(c);
    rg_ck_p(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
#else
    return rs_ai_group_create(c);
#endif
}

void ai_group_add_member(ai_group *g, Character *c)
{
    SNAPPED(F_ADD_MEMBER, (snap_group(g), CH_GROUP(c)), rs_ai_group_add_member(g, c), cpp_ai_group_add_member(g, c));
}
void ai_group_remove_member(Character *c)
{
    SNAPPED(F_REMOVE_MEMBER, (snap_group(c->ai.group), CH_GROUP(c)), rs_ai_group_remove_member(c), cpp_ai_group_remove_member(c));
}
void ai_groups_frame() { TRACE(F_FRAME, rs_ai_groups_frame(), cpp_ai_groups_frame()); }
void ai_group_combat_think(ai_group *g) { TRACE(F_COMBAT_THINK, rs_ai_group_combat_think(g), cpp_ai_group_combat_think(g)); }
int ai_group_count_helpless(ai_group *g) { PURE(F_COUNT_HELPLESS, int, rs_ai_group_count_helpless(g), cpp_ai_group_count_helpless(g)); }
int character_is_helpless(Character *c) { PURE(F_IS_HELPLESS, int, rs_character_is_helpless(c), cpp_character_is_helpless(c)); }
bool ai_member_skips_group_orders(Character *c)
{
    PURE(F_SKIPS_ORDERS, bool, rs_ai_member_skips_group_orders(c), cpp_ai_member_skips_group_orders(c));
}
void ai_group_think_style0(Character *c, ai_group *g) { TRACE(F_STYLE0, rs_ai_group_think_style0(c, g), cpp_ai_group_think_style0(c, g)); }
void ai_group_order_attack(Character *c, Character *target, ai_group *g, bool mark)
{
    TRACE(F_ORDER_ATTACK, rs_ai_group_order_attack(c, target, g, mark), cpp_ai_group_order_attack(c, target, g, mark));
}
void ai_group_think_style1(Character *c, ai_group *g) { TRACE(F_STYLE1, rs_ai_group_think_style1(c, g), cpp_ai_group_think_style1(c, g)); }
void ai_group_think_style2(Character *c, ai_group *g) { TRACE(F_STYLE2, rs_ai_group_think_style2(c, g), cpp_ai_group_think_style2(c, g)); }
void ai_group_think_caster(Character *c, ai_group *g, int first_pass)
{
    TRACE(F_CASTER, rs_ai_group_think_caster(c, g, first_pass), cpp_ai_group_think_caster(c, g, first_pass));
}
void ai_group_collect_enemies(ai_group *g)
{
    SNAPPED(F_COLLECT_ENEMIES, (snap_group(g), snap_think(), rg_snap_rand(&snap)), rs_ai_group_collect_enemies(g),
            cpp_ai_group_collect_enemies(g));
}
void ai_group_shuffle_enemies(ai_group *g)
{
    SNAPPED(F_SHUFFLE, (snap_group(g), snap_think(), rg_snap_rand(&snap)), rs_ai_group_shuffle_enemies(g),
            cpp_ai_group_shuffle_enemies(g));
}
void cmd_party_controller_check() { TRACE(F_CMD, rs_cmd_party_controller_check(), cpp_cmd_party_controller_check()); }

#endif // RUST_AI_GROUPS_RETIRED
#endif // RUST_AI_GROUPS
