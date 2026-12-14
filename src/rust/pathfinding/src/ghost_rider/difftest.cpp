// The differential test of the Rust port's ghost_rider module (2026-12-13, the round-1 coverage work:
// src/rust/notes/coverage.md; tools/rust-ghost_rider-difftest.mjs builds and runs it). Not original code, no game files.
//
// The module is AI glue over C++ objects (src/rust/notes/ghost_rider.md), so this test covers the part that can run on
// stand-ins: the 21 functions that draw no random number and need no AI state, navigation mesh or level geometry (the
// console commands, the animation-set and mount functions, the move pointers, the remap, the target flags, the minion
// handling, ghost_set_solo). Each case builds a random world of six fake characters (zeroed Character records with
// random animation indices, flags, mount links, handles, species and HP, linked into living_list) and a random fight
// state `ghost`, then calls one function on the C++ reference body (cpp_<name>, game/unnamed_ghost_rider_0x4b9e70.cpp
// compiled with RUST_GHOST_RIDER) and, from the same start, on the Rust export (rs_<name>). Compared: the return value,
// every byte of the six characters and their char_info records, `ghost`, the nine move pointers, ghost_mount,
// ghost_loaded, the console argument globals, and the ordered log of the calls into other C++ (the mocks below, each
// logging its arguments). Exit code 0 when nothing differs.
//
// The functions left to the repeatable runs (they draw random numbers, walk the navigation mesh or the level objects,
// or need a live AI state): ghost_find_floor_below, ghost_rider_boss_load, the two timer helpers, ghost_seat_rider,
// ghost_ai_idle, the wander pair, ghost_choose_attack, ghost_update_attack_points, ghost_choose_move_target,
// ghost_ai_frame, ghost_update_stage, ghost_cast_special, ghost_fire_attack, ghost_attack_test,
// ghost_point_in_attack_cone, ghost_resolve_hit.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include "engine/rust/ghost_rider_rust.h"
#include "engine/objects/objects.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"

extern "C" {
void rs_cmd_ghost_stage();
void rs_cmd_ghost_unlink();
void rs_cmd_ghost_combat();
Character *rs_ghost_find_rider();
void rs_cmd_ghost_solo();
void rs_ghost_set_stage1_anims(Character *c);
void rs_ghost_setup_anims_unmounted(Character *c);
void rs_ghost_setup_anims(Character *c);
void rs_ghost_init_move_ptrs();
void rs_ghost_unload();
void rs_ghost_script_hook(Character *c);
void rs_ghost_anim_remap_in(Character *c, int *anims);
void rs_ghost_anim_remap_out(Character *c, int *anims);
void rs_ghost_set_foot_anims(Character *c);
void rs_ghost_dismount(Character *c);
void rs_ghost_set_ride_anims(Character *c);
void rs_ghost_target_flags(Character *boss, boss_target *t);
int rs_ghost_is_own_move(Character *c);
void rs_ghost_revive_minions();
void rs_ghost_set_solo(Character *rider);
void rs_ghost_minions_deactivate();
}
void cpp_ghost_init_move_ptrs();
void cpp_ghost_unload();
void cpp_ghost_script_hook(Character *c);
void cpp_ghost_anim_remap_in(Character *c, int *anims);
void cpp_ghost_anim_remap_out(Character *c, int *anims);
void cpp_ghost_set_foot_anims(Character *c);
void cpp_ghost_dismount(Character *c);
void cpp_ghost_set_ride_anims(Character *c);
void cpp_ghost_target_flags(Character *boss, boss_target *t);
int cpp_ghost_is_own_move(Character *c);
void cpp_ghost_revive_minions();
void cpp_ghost_set_solo(Character *rider);
void cpp_ghost_minions_deactivate();

extern Character living_list;

// ---- a small generator (xorshift) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }

// ---- the call log ----
static char call_log[1 << 16];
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

// ---- the fake world ----
enum { NCHAR = 6 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
static char_slot chars[NCHAR];
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
static info_slot infos[NCHAR];
static unsigned char instances[NCHAR][256];
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static int char_index(const void *p)
{
    for (int i = 0; i < NCHAR; i++)
        if (p == ch(i))
            return i;
    if (p == &living_list)
        return 100;
    return p ? -2 : -1;
}
static int inst_index(const void *p)
{
    for (int i = 0; i < NCHAR; i++)
        if (p == instances[i])
            return i;
    return -2;
}

// The mocks: every game function the 21 functions (and the glue's shims for them) call. Each logs its arguments and
// answers from the world's state only, so both sides get the same answers for the same call sequence.
Character *living_from_handle(int h)
{
    logf("living_from_handle(%d) ", h);
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == h)
            return ch(i);
    return NULL;
}
obj *obj_from_handle(int h)
{
    logf("obj_from_handle(%d) ", h);
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == h)
            return ch(i);
    return NULL;
}
Character *Character::get_mount()
{
    logf("get_mount(%d) ", char_index(this));
    if (!(mount_flags & 2))
        return NULL;
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == mount_link)
            return ch(i);
    return NULL;
}
Character *Character::get_rider()
{
    logf("get_rider(%d) ", char_index(this));
    if (!(mount_flags & 1))
        return NULL;
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == mount_link)
            return ch(i);
    return NULL;
}
bool Character::has_status(int status)
{
    logf("has_status(%d,%d) ", char_index(this), status);
    return ((handle * 7 + status * 13) & 3) == 0;
}
void Character::update_locomotion_anim() { logf("update_locomotion_anim(%d) ", char_index(this)); }
void Character::process_anim(float t) { logf("process_anim(%d,%08x) ", char_index(this), *(unsigned *)&t); }
void Character::find_ground() { logf("find_ground(%d) ", char_index(this)); }
void character_instance::clear_state_anims() { logf("clear_state_anims(%d) ", inst_index(this)); }
void character_instance::clear_action_anims() { logf("clear_action_anims(%d) ", inst_index(this)); }
int charinfo_find_anim(char_info *info, const char *name)
{
    unsigned h = 2166136261u;
    for (const char *p = name; *p; p++)
        h = (h ^ (unsigned char)*p) * 16777619u;
    h ^= (unsigned)(((info_slot *)info) - infos) * 2654435761u;
    int r = (h % 7 == 0) ? -1 : (int)(h % 60);
    logf("charinfo_find_anim(%s)=%d ", name, r);
    return r;
}
bool boss_ensure_mount(Character *c) { logf("boss_ensure_mount(%d) ", char_index(c)); return true; }
void boss_release_mount(Character *c) { logf("boss_release_mount(%d) ", char_index(c)); }
void boss_resurrect_full(Character *c) { logf("boss_resurrect_full(%d) ", char_index(c)); }
void rider_unlink_mount(Character *c) { logf("rider_unlink_mount(%d) ", char_index(c)); }
void print_to_console(const char *text, int flags) { logf("print_to_console(%s,%d) ", text, flags); }
static int next_arg_type, next_arg_int;
void process_command(int types)
{
    logf("process_command(%d) ", types);
    arg_type = next_arg_type;
    command_argument_int = next_arg_int;
}
void GameTimer::SetTimeout(int ms) { logf("SetTimeout(%d,%d) ", (int)((char *)this - (char *)&ghost), ms); }

// The public names. The C++ bodies call each other by their public names (ghost_setup_anims_unmounted calls
// ghost_setup_anims ...), which the glue forwards to the Rust. Here they go to the C++ bodies, so the C++ side of a
// case is the C++ alone (tools/rust-ghost_rider-difftest.mjs renames the glue object's other functions, so these win;
// the glue still provides the Rust's shims rs_cb_gr_*).
void cmd_ghost_stage() { cpp_cmd_ghost_stage(); }
void cmd_ghost_unlink() { cpp_cmd_ghost_unlink(); }
void cmd_ghost_combat() { cpp_cmd_ghost_combat(); }
Character *ghost_find_rider() { return cpp_ghost_find_rider(); }
void cmd_ghost_solo() { cpp_cmd_ghost_solo(); }
void ghost_set_stage1_anims(Character *c) { cpp_ghost_set_stage1_anims(c); }
void ghost_setup_anims_unmounted(Character *c) { cpp_ghost_setup_anims_unmounted(c); }
void ghost_setup_anims(Character *c) { cpp_ghost_setup_anims(c); }
void ghost_init_move_ptrs() { cpp_ghost_init_move_ptrs(); }
void ghost_unload() { cpp_ghost_unload(); }
void ghost_script_hook(Character *c) { cpp_ghost_script_hook(c); }
void ghost_anim_remap_in(Character *c, int *anims) { cpp_ghost_anim_remap_in(c, anims); }
void ghost_anim_remap_out(Character *c, int *anims) { cpp_ghost_anim_remap_out(c, anims); }
void ghost_set_foot_anims(Character *c) { cpp_ghost_set_foot_anims(c); }
void ghost_dismount(Character *c) { cpp_ghost_dismount(c); }
void ghost_set_ride_anims(Character *c) { cpp_ghost_set_ride_anims(c); }
void ghost_target_flags(Character *boss, boss_target *t) { cpp_ghost_target_flags(boss, t); }
int ghost_is_own_move(Character *c) { return cpp_ghost_is_own_move(c); }
void ghost_revive_minions() { cpp_ghost_revive_minions(); }
void ghost_set_solo(Character *rider) { cpp_ghost_set_solo(rider); }
void ghost_minions_deactivate() { cpp_ghost_minions_deactivate(); }

// ---- one case ----
struct snapshot {
    char_slot c[NCHAR];
    info_slot i[NCHAR];
    unsigned char g[sizeof(ghost_boss)];
    boss_attack *moves[9];
    Character *mount;
    bool loaded;
    int arg_type, arg_int;
    Character *list_next;
};
static boss_attack **move_ptrs[9] = { &ghost_move_1_0, &ghost_move_1_1, &ghost_move_1_2, &ghost_move_2_0, &ghost_move_2_1,
                                      &ghost_move_2_2, &ghost_move_3_0, &ghost_move_3_1, &ghost_move_3_2 };
static void take(snapshot *s)
{
    memcpy(s->c, chars, sizeof chars);
    memcpy(s->i, infos, sizeof infos);
    memcpy(s->g, &ghost, sizeof ghost);
    for (int k = 0; k < 9; k++)
        s->moves[k] = *move_ptrs[k];
    s->mount = ghost_mount;
    s->loaded = ghost_loaded;
    s->arg_type = arg_type;
    s->arg_int = command_argument_int;
    s->list_next = living_list.live_next;
}
static void put(const snapshot *s)
{
    memcpy(chars, s->c, sizeof chars);
    memcpy(infos, s->i, sizeof infos);
    memcpy(&ghost, s->g, sizeof ghost);
    for (int k = 0; k < 9; k++)
        *move_ptrs[k] = s->moves[k];
    ghost_mount = s->mount;
    ghost_loaded = s->loaded;
    arg_type = s->arg_type;
    command_argument_int = s->arg_int;
    living_list.live_next = s->list_next;
}

static int random_handle()
{
    int k = rnd_in(10);
    if (k < 7)
        return ch(rnd_in(NCHAR))->handle;
    if (k < 9)
        return -1;
    return 900 + rnd_in(10);
}

static void random_world()
{
    memset(chars, 0, sizeof chars);
    memset(infos, 0, sizeof infos);
    memset(instances, 0, sizeof instances);
    for (int i = 0; i < NCHAR; i++) {
        char_info *info = (char_info *)infos[i].bytes;
        info->species = rnd_in(3) == 0 ? SPECIES_GHOST_RIDER : (rnd_in(2) ? SPECIES_BOSS_MOUNT : 0x43 + rnd_in(3));
        Character *c = ch(i);
        c->info = info;
        c->instance = (character_instance *)instances[i];
        c->handle = 100 + i * 3 + rnd_in(3);
    }
    for (int i = 0; i < NCHAR; i++) {
        Character *c = ch(i);
        int *anims[] = { &c->anim_stand, &c->anim_ready, &c->anim_stand_hurt, &c->anim_ready_hurt, &c->anim_norm_walk,
                         &c->anim_walk, &c->anim_norm_walk_hurt, &c->anim_walk_hurt, &c->anim_norm_run, &c->anim_run,
                         &c->anim_norm_run_hurt, &c->anim_run_hurt, &c->anim_tripped_liedown };
        for (int *a : anims)
            *a = rnd_in(8) == 0 ? -1 : rnd_in(60);
        for (int k = 0; k < (int)(sizeof c->loco_anims / sizeof c->loco_anims[0]); k++)
            c->loco_anims[k] = rnd_in(60);
        c->flags = rnd() & (CF_HIDDEN | CF_DEAD | CF_COMBAT_READY | 0x20 | 0x400 | 0x1000);
        c->obj_flags = rnd() & 3;
        c->mount_flags = rnd_in(4);
        c->mount_link = random_handle();
        c->ai.target = random_handle();
        c->attachments[0].slot = rnd_in(3) ? 0x11 : rnd_in(20);
        c->attachments[0].item_type = rnd_in(500);
        c->num_attachments = rnd_in(3);
        c->hp = (float)(rnd_in(5) == 0 ? 0 : rnd_in(1000));
    }
    // living_list: a ring through a random subset (sometimes empty), as the game keeps it circular
    Character *prev = &living_list;
    for (int i = 0; i < NCHAR; i++) {
        if (rnd_in(5) == 0)
            continue;
        prev->live_next = ch(i);
        prev = ch(i);
    }
    prev->live_next = &living_list;

    unsigned char *g = (unsigned char *)&ghost;
    for (size_t k = 0; k < sizeof ghost; k++)
        g[k] = (unsigned char)rnd();
    ghost.stage = rnd_in(5);
    ghost.target_stage = rnd_in(5);
    ghost.dismount_requested = rnd() & 1;
    ghost.dismount_done = rnd() & 1;
    ghost.combat_enabled = rnd() & 1;
    ghost.mounted = rnd() & 1;
    ghost.remap_count = rnd_in(3);
    for (int k = 0; k < 2; k++) {
        ghost.remap_kind[k] = rnd_in(6);
        ghost.bone_servants[k] = random_handle();
        ghost.bone_mages[k] = random_handle();
        ghost.undead[k] = random_handle();
    }
    ghost.minions_raised = rnd_in(5) - 1;
    cpp_ghost_init_move_ptrs();
    for (int k = 0; k < 9; k++)
        if (rnd_in(10) == 0)
            *move_ptrs[k] = rnd_in(2) ? NULL : &ghost.attacks[rnd_in(3)][rnd_in(BOSS_MAX_OFFENSE_POINTS)];
    int m = rnd_in(12);
    ghost.cur_move = m < 9 ? *move_ptrs[m] : m == 9 ? NULL : &ghost.attacks[rnd_in(3)][rnd_in(BOSS_MAX_OFFENSE_POINTS)];
    ghost_mount = rnd_in(2) ? ch(rnd_in(NCHAR)) : NULL;
    ghost_loaded = rnd() & 1;
    arg_type = rnd();
    command_argument_int = rnd();
    next_arg_type = rnd_in(3) ? ARG_INT : (rnd_in(2) ? 0 : ARG_INT | 2);
    next_arg_int = rnd_in(7) - 2;
}

static const char *const fn_names[] = {
    "cmd_ghost_stage", "cmd_ghost_unlink", "cmd_ghost_combat", "ghost_find_rider", "cmd_ghost_solo",
    "ghost_set_stage1_anims", "ghost_setup_anims_unmounted", "ghost_setup_anims", "ghost_init_move_ptrs", "ghost_unload",
    "ghost_script_hook", "ghost_anim_remap_in", "ghost_anim_remap_out", "ghost_set_foot_anims", "ghost_dismount",
    "ghost_set_ride_anims", "ghost_target_flags", "ghost_is_own_move", "ghost_revive_minions", "ghost_set_solo",
    "ghost_minions_deactivate",
};
enum { NFN = sizeof fn_names / sizeof fn_names[0] };

static long long call(int f, bool rust, Character *c, loco_blend_set *set, boss_target *t)
{
    switch (f) {
    case 0: rust ? rs_cmd_ghost_stage() : cpp_cmd_ghost_stage(); return 0;
    case 1: rust ? rs_cmd_ghost_unlink() : cpp_cmd_ghost_unlink(); return 0;
    case 2: rust ? rs_cmd_ghost_combat() : cpp_cmd_ghost_combat(); return 0;
    case 3: return char_index(rust ? rs_ghost_find_rider() : cpp_ghost_find_rider());
    case 4: rust ? rs_cmd_ghost_solo() : cpp_cmd_ghost_solo(); return 0;
    case 5: rust ? rs_ghost_set_stage1_anims(c) : cpp_ghost_set_stage1_anims(c); return 0;
    case 6: rust ? rs_ghost_setup_anims_unmounted(c) : cpp_ghost_setup_anims_unmounted(c); return 0;
    case 7: rust ? rs_ghost_setup_anims(c) : cpp_ghost_setup_anims(c); return 0;
    case 8: rust ? rs_ghost_init_move_ptrs() : cpp_ghost_init_move_ptrs(); return 0;
    case 9: rust ? rs_ghost_unload() : cpp_ghost_unload(); return 0;
    case 10: rust ? rs_ghost_script_hook(c) : cpp_ghost_script_hook(c); return 0;
    case 11: rust ? rs_ghost_anim_remap_in(c, (int *)set) : cpp_ghost_anim_remap_in(c, (int *)set); return 0;
    case 12: rust ? rs_ghost_anim_remap_out(c, (int *)set) : cpp_ghost_anim_remap_out(c, (int *)set); return 0;
    case 13: rust ? rs_ghost_set_foot_anims(c) : cpp_ghost_set_foot_anims(c); return 0;
    case 14: rust ? rs_ghost_dismount(c) : cpp_ghost_dismount(c); return 0;
    case 15: rust ? rs_ghost_set_ride_anims(c) : cpp_ghost_set_ride_anims(c); return 0;
    case 16: rust ? rs_ghost_target_flags(c, t) : cpp_ghost_target_flags(c, t); return 0;
    case 17: return rust ? rs_ghost_is_own_move(c) : cpp_ghost_is_own_move(c);
    case 18: rust ? rs_ghost_revive_minions() : cpp_ghost_revive_minions(); return 0;
    case 19: rust ? rs_ghost_set_solo(c) : cpp_ghost_set_solo(c); return 0;
    case 20: rust ? rs_ghost_minions_deactivate() : cpp_ghost_minions_deactivate(); return 0;
    }
    return 0;
}

static snapshot start, after_cpp, after_rs;
static char log_cpp[sizeof call_log];

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    unsigned seed = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    rng_state = 0x9e3779b97f4a7c15ull ^ ((uint64_t)seed << 20) ^ seed;
    long runs[NFN] = { 0 }, diffs[NFN] = { 0 }, total = 0;
    for (long n = 0; n < cases; n++) {
        random_world();
        int f = rnd_in(NFN);
        Character *c = ch(rnd_in(NCHAR));
        loco_blend_set set0;
        set0.count = rnd_in(3);
        for (int k = 0; k < 2; k++) {
            int pick = rnd_in(4);
            Character *m = ch(rnd_in(NCHAR));
            set0.anim[k] = pick == 0 ? m->anim_stand : pick == 1 ? m->anim_walk : pick == 2 ? m->anim_run : rnd_in(60);
            unsigned w = rnd();
            memcpy(&set0.weight[k], &w, 4);
        }
        boss_target t0 = { ch(rnd_in(NCHAR)), 1.0f, 2.0f, rnd() & 7 };
        take(&start);

        loco_blend_set set = set0;
        boss_target t = t0;
        log_len = 0;
        call_log[0] = 0;
        long long r_cpp = call(f, false, c, &set, &t);
        take(&after_cpp);
        loco_blend_set set_cpp = set;
        boss_target t_cpp = t;
        memcpy(log_cpp, call_log, log_len + 1);

        put(&start);
        set = set0;
        t = t0;
        log_len = 0;
        call_log[0] = 0;
        long long r_rs = call(f, true, c, &set, &t);
        take(&after_rs);

        runs[f]++;
        const char *what = NULL;
        if (r_cpp != r_rs)
            what = "return value";
        else if (memcmp(after_cpp.c, after_rs.c, sizeof after_cpp.c))
            what = "characters";
        else if (memcmp(after_cpp.i, after_rs.i, sizeof after_cpp.i))
            what = "char_info";
        else if (memcmp(after_cpp.g, after_rs.g, sizeof after_cpp.g))
            what = "ghost";
        else if (memcmp(after_cpp.moves, after_rs.moves, sizeof after_cpp.moves) || after_cpp.mount != after_rs.mount
                 || after_cpp.loaded != after_rs.loaded || after_cpp.list_next != after_rs.list_next)
            what = "globals";
        else if (after_cpp.arg_type != after_rs.arg_type || after_cpp.arg_int != after_rs.arg_int)
            what = "console arguments";
        else if (memcmp(&set_cpp, &set, sizeof set) || memcmp(&t_cpp, &t, sizeof t))
            what = "out-parameter";
        else if (strcmp(log_cpp, call_log))
            what = "call log";
        if (what) {
            diffs[f]++;
            total++;
            if (total <= 10) {
                printf("case %ld: %s differs: %s\n", n, fn_names[f], what);
                if (!strcmp(what, "call log"))
                    printf("  C++:  %.300s\n  Rust: %.300s\n", log_cpp, call_log);
            }
        }
        put(&start);
    }
    printf("ghost_rider difftest: seed %u, %ld cases, %ld differences\n", seed, cases, total);
    for (int f = 0; f < NFN; f++)
        printf("  %-28s %7ld calls %7ld differences\n", fn_names[f], runs[f], diffs[f]);
    return total ? 1 : 0;
}
