// The Rust port, round 11 (docs/future/rust-port.md, src/rust/notes/char_harm.md, 2026-12-19): the glue of the module
// char_harm (the damage, spell, status effect, stat and death functions of game/living_entity.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_CHAR_HARM. Not original code.
//
// --rust: the public names forward to rs_char_harm_<name>; the shims char_harm_w_* call the game.
//
// --rust-check (RUST_CHAR_HARM_CHECK as well): every function is compared, in one of two ways.
//   - The 15 that only read ("pure"): the C++ body, then the Rust, on the same state; the results must be equal. They
//     run millions of times, so after the first 2,000 calls of each only one call in 64 is compared.
//   - The other 26, which change the world: the C++ runs first, for real, and is recorded; then the Rust replays it.
//     Both sides make every call out of the module through the shims char_harm_w_* (char_harm_rust.h). While the C++ runs
//     (RECORD) a shim logs its number, its arguments (the text or the vector behind a pointer), the bytes of the watched
//     memory before the call, makes the call, and logs the result and the watched bytes after it. Then the watched
//     memory is put back to the start and the Rust runs (REPLAY): at every shim the number, the arguments and the watched
//     bytes must be those of the record; the shim makes no call, writes the bytes the world left and gives the recorded
//     result. At the end the result and the watched bytes are compared and the C++'s are put back. So the world changes
//     once, random numbers are drawn once, and the order of stores against calls is checked as well.
//     Watched: the characters a call is given or finds by handle, the effect objects found by handle, the globals the
//     module reads (a world call can change them), and by function the player records, the living lists' links, the spell
//     cooldowns and the console's variables.
// Calls of the module made while a comparison runs (from its own C++ bodies, or from inside a world call) run the C++.
//
// [Debug] RustCharHarmFault=1|2 (the Rust side only, both builds) plants a fault for the acceptance: 1 a status lasts twice
// as long, 2 the elemental resistance is a little (1/1024) too high.
#if defined(RUST_CHAR_HARM) && !defined(RUST_CHAR_HARM_RETIRED)   // --retire: the whole file is empty (round 15; src/rust/pathfinding/src/rewire/char_harm.rs)

#include "engine/rust/char_harm_rust.h"

#include <stdio.h>
#include <stdarg.h>
#include <string.h>
#include <stdint.h>
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

static const char *const fn_names[CHH_COUNT] = {
    "spell_cooldown_start", "start_spell_recovery", "spell_on_cooldown", "add_hp", "add_ap", "kill",
    "summon_return_lent_max_hp", "on_death", "resurrect", "status_effect_add", "status_effect_add_from_item",
    "status_effect_cure", "has_status", "status_active", "status_time_left", "status_value", "status_set_1c",
    "status_set_8", "clear_all_effects", "refresh_item_status_effects", "update_status_effects",
    "update_regen_and_status", "can_cast_spell", "perform_spell_cast", "play_flinch", "get_hit_by_spell",
    "spell_apply_hit_effects", "is_badly_hurt", "skill_allowed", "get_skill", "skill_equip_mod", "resist_equip_bonus",
    "get_resistance", "equip_bonus", "ap_regen_mult", "get_max_stat", "cmd_immortal", "cmd_health", "cmd_kill_summon",
    "cmd_no_resist", "cmd_Spell_ap",
};
RG_COUNTERS(CHH_COUNT);
RG_MODULE(M, "char_harm", CHH_COUNT, fn_names, rs_char_harm_counters, NULL);

static int fault;   // [Debug] RustCharHarmFault

// The shims' numbers (the replay compares them; the names are for the log).
#define CHH_WORLD(X) \
    X(set_floating_text) X(play_move) X(update_locomotion_anim) X(set_speed_scale) X(monster_drop_loot) X(add_xp) \
    X(set_team) X(clear_flag_2_4) X(set_flag_2_4) X(scale_stats_to_level) X(process_anim) X(find_move) X(get_mount) \
    X(move_has_trigger) X(move_trigger_time_left) X(move_playing) X(ai_go_idle) X(ai_go_inactive) X(ai_is_mode) \
    X(ai_add_sneak) X(ai_disable_2f) X(ai_knock_down) X(ai_retaliate_on_hit) X(flinch_if_idle) \
    X(inst_clear_action_anims) X(inst_clear_state_anims) X(inst_process) X(inst_set_tint) X(inst_set_b4) \
    X(living_from_handle) X(player_from_handle) X(obj_from_handle) X(obj_from_handle_b) X(fx_active_list) \
    X(boss_threat_add) X(mp_broadcast_hp) X(mp_broadcast_ap) X(mp_broadcast_status_add) X(mp_broadcast_status_cure) \
    X(hot_buttons_clear_member) X(fx_remove_missiles_from) X(fx_end_owned) X(ai_group_remove_member) \
    X(ai_group_create) X(ai_group_add_member) X(party_remove_player) X(feedback_play) X(interface_get_screen) \
    X(hud_show_message) X(hud_mode_reset) X(player_start_skill_cooldown) X(mp_summon_claim_release) \
    X(fx_create_status_effect) X(status_effect_update_fx) X(fx_stop_status_effects) X(fx_stop_status_aura) \
    X(fx_attach_to_character) X(fx_add_effect) X(fx_stop) X(fx_is_finished) X(status_stone_fx) X(fx_get_status_holder) \
    X(fx_create_spell_effect_facing) X(spell_cast_execute) X(spell_play_cast_sound) X(spell_play_hit_sound) \
    X(spell_launch_missile) X(spell_effect_obj_set_timer) X(spell_target_value) X(spell_roll_amount) X(effect_get_base) \
    X(cast_effect_track_add) X(start_move_fade) X(serpent_part_on_hit) X(combat_mode_set) X(frand) X(rand_int_range) \
    X(random_stun_duration) X(character_unequip_slot) X(item_free) X(lighting_sample) X(process_command) \
    X(print_to_console) X(print)
enum {
#define X(n) W_##n,
    CHH_WORLD(X)
#undef X
    W_COUNT
};

#ifndef RUST_CHAR_HARM_CHECK

// ---- --rust: the shims call the game -----------------------------------------------------------------------------------
template <class F, class... A> static inline auto world(int, F fn, A...) -> decltype(fn()) { return fn(); }

#else

// ---- --rust-check: the recorder ----------------------------------------------------------------------------------------
enum { PASS, RECORD, REPLAY };
static int mode;
static bool active() { return mode != PASS && rg_owned(&M); }   // a call from another thread passes

static const char *const world_names[W_COUNT] = {
#define X(n) #n,
    CHH_WORLD(X)
#undef X
};

// The watched memory: ranges, each with its bytes at the moment it was first watched (the start, or the call that found
// the object; nothing read it before that).
enum { MAX_RANGES = 900, START_BYTES = 1 << 18, IMAGE_BYTES = 1 << 24, ARG_BYTES = 1 << 20, MAX_ENTRIES = 8192, MAX_IMAGES = 8192 };
static struct { const char *name; unsigned char *p; size_t n, off; } range[MAX_RANGES];
static int num_ranges;
static size_t range_bytes;
static unsigned char start_bytes[START_BYTES];
// Images of the first `nr` ranges, one after the other; an unchanged memory gives the last image again.
static struct { int nr; size_t off, len; } image[MAX_IMAGES];
static int num_images;
static size_t image_used;
static unsigned char image_bytes[IMAGE_BYTES];
static struct { int id, before, after; size_t arg, arg_len; unsigned long long ret; } entry[MAX_ENTRIES];
static int num_entries, cursor;
static size_t arg_used;
static unsigned char arg_bytes[ARG_BYTES];
static bool overflow, diverged;
static unsigned long long overflows, replayed_calls;
static rg_check *cur_check;

static void touch(const char *name, void *p, size_t n)
{
    if (!p || mode != RECORD || !rg_owned(&M))
        return;
    for (int i = 0; i < num_ranges; i++)
        if (range[i].p == p && range[i].n >= n)
            return;
    if (num_ranges == MAX_RANGES || range_bytes + n > START_BYTES) {
        overflow = true;
        return;
    }
    range[num_ranges].name = name;
    range[num_ranges].p = (unsigned char *)p;
    range[num_ranges].n = n;
    range[num_ranges].off = range_bytes;
    memcpy(start_bytes + range_bytes, p, n);
    range_bytes += n;
    num_ranges++;
}
#define TOUCH(v) touch(#v, (void *)&(v), sizeof(v))

static int take_image()
{
    if (num_images == MAX_IMAGES || image_used + range_bytes > IMAGE_BYTES) {
        overflow = true;
        return 0;
    }
    unsigned char *d = image_bytes + image_used;
    for (int i = 0; i < num_ranges; i++)
        memcpy(d + range[i].off, range[i].p, range[i].n);
    if (num_images && image[num_images - 1].nr == num_ranges && !memcmp(image_bytes + image[num_images - 1].off, d, range_bytes))
        return num_images - 1;
    image[num_images].nr = num_ranges;
    image[num_images].off = image_used;
    image[num_images].len = range_bytes;
    image_used += range_bytes;
    return num_images++;
}
static void put_image(int im)
{
    const unsigned char *s = image_bytes + image[im].off;
    for (int i = 0; i < image[im].nr; i++)
        memcpy(range[i].p, s + range[i].off, range[i].n);
}
static void put_start()
{
    for (int i = num_ranges - 1; i >= 0; i--)   // the first watch of a byte wins where ranges overlap
        memcpy(range[i].p, start_bytes + range[i].off, range[i].n);
}
// The live memory (the Rust's) against an image of the C++'s.
static bool compare_image(int im, const char *where, int k)
{
    const unsigned char *s = image_bytes + image[im].off;
    for (int i = 0; i < image[im].nr; i++) {
        const unsigned char *a = range[i].p, *b = s + range[i].off;
        if (!memcmp(a, b, range[i].n))
            continue;
        size_t o = 0;
        while (a[o] == b[o])
            o++;
        o &= ~(size_t)3;
        unsigned x = 0, y = 0;
        size_t n = range[i].n - o < 4 ? range[i].n - o : 4;
        memcpy(&x, a + o, n);
        memcpy(&y, b + o, n);
        rg_note(cur_check, " %s %d (%s): %s +0x%x rs %08x cpp %08x;", where, k, k < num_entries ? world_names[entry[k].id] : "end",
                range[i].name, (unsigned)o, x, y);
        return false;
    }
    return true;
}

// The arguments as bytes: what a pointer to a text, a vector or a matrix points at, else the value.
struct arg_buf {
    unsigned char b[512];
    size_t n;
    void raw(const void *p, size_t k)
    {
        if (n + k <= sizeof b) {
            memcpy(b + n, p, k);
            n += k;
        }
    }
};
template <class T> static void put_arg(arg_buf &a, T v) { unsigned long long w = 0; memcpy(&w, &v, sizeof v); a.raw(&w, 8); }
static void put_arg(arg_buf &a, const char *s)
{
    unsigned char has = s != NULL;
    a.raw(&has, 1);
    if (s)
        a.raw(s, strnlen(s, 200));
}
static void put_arg(arg_buf &a, const vector3 *v) { unsigned char has = v != NULL; a.raw(&has, 1); if (v) a.raw(v, sizeof *v); }
static void put_arg(arg_buf &a, vector3 *v) { put_arg(a, (const vector3 *)v); }
static void put_arg(arg_buf &a, const matrix *m) { unsigned char has = m != NULL; a.raw(&has, 1); if (m) a.raw(m, sizeof *m); }
static void put_args(arg_buf &) {}
template <class T, class... R> static void put_args(arg_buf &a, T v, R... r) { put_arg(a, v); put_args(a, r...); }

static void record_begin(int id, const arg_buf &a)
{
    if (num_entries == MAX_ENTRIES || arg_used + a.n > ARG_BYTES) {
        overflow = true;
        mode = PASS;
        return;
    }
    entry[num_entries].id = id;
    entry[num_entries].before = take_image();
    entry[num_entries].arg = arg_used;
    entry[num_entries].arg_len = a.n;
    entry[num_entries].ret = 0;
    memcpy(arg_bytes + arg_used, a.b, a.n);
    arg_used += a.n;
    mode = PASS;                  // the world runs unrecorded, with what it calls of this module
}
// What a call found is watched from here on (its bytes are in the image taken after the call).
static void touch_fx_list();
static void watch_result(int id, unsigned long long ret)
{
    void *p = (void *)(uintptr_t)ret;
    if (id == W_living_from_handle)
        touch("a character by handle", p, sizeof(Character));
    else if (id == W_obj_from_handle || id == W_obj_from_handle_b)
        touch("an effect by handle", p, sizeof(effect_object));
    else if (id == W_fx_active_list)
        touch_fx_list();
}
static void record_end(unsigned long long ret)
{
    if (overflow)
        return;                   // the rest of the call is not recorded
    mode = RECORD;
    entry[num_entries].ret = ret;
    watch_result(entry[num_entries].id, ret);
    entry[num_entries].after = take_image();
    num_entries++;
}
static unsigned long long replay(int id, const arg_buf &a)
{
    if (diverged) {               // no longer in step: the next record of the same call, else 0
        for (int i = cursor; i < num_entries; i++)
            if (entry[i].id == id) {
                cursor = i + 1;
                put_image(entry[i].after);
                return entry[i].ret;
            }
        return 0;
    }
    if (cursor >= num_entries || entry[cursor].id != id) {
        rg_note(cur_check, " call %d: rs %s cpp %s;", cursor, world_names[id],
                cursor < num_entries ? world_names[entry[cursor].id] : "(no more)");
        diverged = true;
        exp_log("rust char_harm: %s: the Rust left the C++'s calls:%s", fn_names[cur_check->f], cur_check->why);   // now: what follows may crash
        return replay(id, a);
    }
    int k = cursor++;
    replayed_calls++;
    if (a.n != entry[k].arg_len || memcmp(a.b, arg_bytes + entry[k].arg, a.n)) {
        size_t o = 0;
        const unsigned char *c = arg_bytes + entry[k].arg;
        while (o < a.n && o < entry[k].arg_len && a.b[o] == c[o])
            o++;
        rg_note(cur_check, " call %d %s: arguments differ at byte %u;", k, world_names[id], (unsigned)o);
    }
    compare_image(entry[k].before, "before call", k);
    put_image(entry[k].after);
    return entry[k].ret;
}

template <class T> struct ret_bits {
    static unsigned long long to(T v) { unsigned long long w = 0; memcpy(&w, &v, sizeof v); return w; }
    static T from(unsigned long long w) { T v; memcpy(&v, &w, sizeof v); return v; }
};
template <class R> struct runner {
    template <class F> static R run(int id, F fn, const arg_buf &a)
    {
        if (mode == REPLAY)
            return ret_bits<R>::from(replay(id, a));
        record_begin(id, a);
        R r = fn();
        record_end(ret_bits<R>::to(r));
        return r;
    }
};
template <> struct runner<void> {
    template <class F> static void run(int id, F fn, const arg_buf &a)
    {
        if (mode == REPLAY) {
            replay(id, a);
            return;
        }
        record_begin(id, a);
        fn();
        record_end(0);
    }
};
template <class F, class... A> static inline auto world(int id, F fn, A... args) -> decltype(fn())
{
    if (!active() || overflow)
        return fn();
    arg_buf a;
    a.n = 0;
    put_args(a, args...);
    return runner<decltype(fn())>::run(id, fn, a);
}

// The effect list as update_status_effects walks it: the head's and every node's link, kind and owner.
static void touch_fx_list()
{
    if (mode != RECORD)
        return;
    effect_object *f = &fx_active_list;
    for (int i = 0; i <= MAX_FX_OBJECTS && f; i++) {
        touch("fx link", &f->fx_next, sizeof f->fx_next);
        touch("fx kind", &f->kind, sizeof f->kind);
        touch("fx owner", &f->owner, sizeof f->owner);
        f = f->fx_next;
        if (f == &fx_active_list)
            break;
    }
}

#endif // RUST_CHAR_HARM_CHECK

// ---- The shims ---------------------------------------------------------------------------------------------------------------
#define W0(n, call) { return world(W_##n, [&] { return call; }); }
#define W(n, call, ...) { return world(W_##n, [&] { return call; }, __VA_ARGS__); }
extern "C" {
void  char_harm_w_set_floating_text(Character *c, const char *text, float s, ubyte r, ubyte g, ubyte b)
    W(set_floating_text, c->set_floating_text(text, s, r, g, b), c, text, s, r, g, b)
int   char_harm_w_play_move(Character *c, int m, float speed, bool keep, bool clear, bool held)
    W(play_move, c->play_move(m, speed, keep, clear, held), c, m, speed, keep, clear, held)
void  char_harm_w_update_locomotion_anim(Character *c) W(update_locomotion_anim, c->update_locomotion_anim(), c)
void  char_harm_w_set_speed_scale(Character *c, float s, bool now) W(set_speed_scale, c->set_speed_scale(s, now), c, s, now)
void  char_harm_w_monster_drop_loot(Character *c) W(monster_drop_loot, c->monster_drop_loot(), c)
void  char_harm_w_add_xp(Character *c, int xp, bool quiet, bool net) W(add_xp, c->add_xp(xp, quiet, net), c, xp, quiet, net)
void  char_harm_w_set_team(Character *c, int team) W(set_team, c->set_team(team), c, team)
void  char_harm_w_clear_flag_2_4(Character *c) W(clear_flag_2_4, c->clear_flag_2_4(), c)
void  char_harm_w_set_flag_2_4(Character *c, int arg) W(set_flag_2_4, c->set_flag_2_4(arg), c, arg)
void  char_harm_w_scale_stats_to_level(Character *c) W(scale_stats_to_level, c->scale_stats_to_level(), c)
void  char_harm_w_process_anim(Character *c, float ft) W(process_anim, c->process_anim(ft), c, ft)
move_info *char_harm_w_find_move(Character *c, int category, int id) W(find_move, c->find_move(category, id), c, category, id)
Character *char_harm_w_get_mount(Character *c) W(get_mount, c->get_mount(), c)
bool  char_harm_w_move_has_trigger(Character *c, int t) W(move_has_trigger, c->move_has_trigger(t), c, t)
float char_harm_w_move_trigger_time_left(Character *c, int t) W(move_trigger_time_left, c->move_trigger_time_left(t), c, t)
#ifndef RUST_CHAR_HARM_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool  char_harm_w_move_playing(Character *c, int anim) W(move_playing, c->move_playing(anim, NULL), c, anim)
#endif
void  char_harm_w_ai_go_idle(ai_state *a) W(ai_go_idle, a->go_idle(), a)
void  char_harm_w_ai_go_inactive(ai_state *a) W(ai_go_inactive, a->go_inactive(), a)
bool  char_harm_w_ai_is_mode(ai_state *a, int m, int sub) W(ai_is_mode, a->is_mode(m, sub), a, m, sub)
int   char_harm_w_ai_add_sneak(ai_state *a) W(ai_add_sneak, a->add_sneak(), a)
void  char_harm_w_ai_disable_2f(ai_state *a) W(ai_disable_2f, a->disable_2f(), a)
void  char_harm_w_ai_knock_down(ai_state *a, int ms) W(ai_knock_down, a->knock_down(ms), a, ms)
void  char_harm_w_ai_retaliate_on_hit(ai_state *a, int attacker) W(ai_retaliate_on_hit, a->retaliate_on_hit(attacker), a, attacker)
void  char_harm_w_flinch_if_idle(living_combat *lc, int variant) W(flinch_if_idle, lc->flinch_if_idle(variant), lc, variant)
void  char_harm_w_inst_clear_action_anims(character_instance *ci) W(inst_clear_action_anims, ci->clear_action_anims(), ci)
void  char_harm_w_inst_clear_state_anims(character_instance *ci) W(inst_clear_state_anims, ci->clear_state_anims(), ci)
void  char_harm_w_inst_process(character_instance *ci, float ft, bool culled, int lod)
    W(inst_process, ci->process(ft, culled, lod), ci, ft, culled, lod)
void  char_harm_w_inst_set_tint(character_instance *ci, ubyte r, ubyte g, ubyte b) W(inst_set_tint, ci->set_tint(r, g, b), ci, r, g, b)
void  char_harm_w_inst_set_b4(character_instance *ci, ubyte v) W(inst_set_b4, (void)(ci->_unkb4 = v), ci, v)
Character *char_harm_w_living_from_handle(int handle) W(living_from_handle, living_from_handle(handle), handle)
Player *char_harm_w_player_from_handle(int handle) W(player_from_handle, player_from_handle(handle), handle)
obj  *char_harm_w_obj_from_handle(int handle) W(obj_from_handle, obj_from_handle(handle), handle)
obj  *char_harm_w_obj_from_handle_b(int handle) W(obj_from_handle_b, obj_from_handle_b(handle), handle)
effect_object *char_harm_w_fx_active_list() W0(fx_active_list, &fx_active_list)
void  char_harm_w_boss_threat_add(Character *b, float amount, int attacker, int flag)
    W(boss_threat_add, boss_threat_add(b, amount, attacker, flag), b, amount, attacker, flag)
void  char_harm_w_mp_broadcast_hp(Character *c, int source) W(mp_broadcast_hp, mp_broadcast_hp(c, source), c, source)
void  char_harm_w_mp_broadcast_ap(Character *c, short ap) W(mp_broadcast_ap, mp_broadcast_ap(c, ap), c, ap)
void  char_harm_w_mp_broadcast_status_add(Character *c, int status, int ms, int spell, float value, int source)
    W(mp_broadcast_status_add, mp_broadcast_status_add(c, status, ms, spell, value, source), c, status, ms, spell, value, source)
void  char_harm_w_mp_broadcast_status_cure(Character *c, int status, bool restore_fx)
    W(mp_broadcast_status_cure, mp_broadcast_status_cure(c, status, restore_fx), c, status, restore_fx)
#ifndef RUST_CHAR_HARM_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void  char_harm_w_hot_buttons_clear_member(int member) W(hot_buttons_clear_member, savegame_state.hot_buttons_clear_member(member), member)
#endif
bool  char_harm_w_fx_remove_missiles_from(int h) W(fx_remove_missiles_from, fx_remove_missiles_from(h), h)
void  char_harm_w_fx_end_owned(int h, int destroy) W(fx_end_owned, fx_end_owned(h, destroy), h, destroy)
void  char_harm_w_ai_group_remove_member(Character *c) W(ai_group_remove_member, ai_group_remove_member(c), c)
ai_group *char_harm_w_ai_group_create(Character *c) W(ai_group_create, ai_group_create(c), c)
void  char_harm_w_ai_group_add_member(ai_group *g, Character *c) W(ai_group_add_member, ai_group_add_member(g, c), g, c)
void  char_harm_w_party_remove_player(Player *p, bool del) W(party_remove_player, party_remove_player(p, del), p, del)
void  char_harm_w_feedback_play(int species, int event, const vector3 *pos) W(feedback_play, feedback_play(species, event, pos), species, event, pos)
int   char_harm_w_interface_get_screen() W0(interface_get_screen, interface_get_screen())
void  char_harm_w_hud_show_message(const char *text) W(hud_show_message, hud_show_message(text), text)
void  char_harm_w_hud_mode_reset() W0(hud_mode_reset, hud_mode_reset())
void  char_harm_w_player_start_skill_cooldown(Character *c, int skill) W(player_start_skill_cooldown, player_start_skill_cooldown(c, skill), c, skill)
void  char_harm_w_mp_summon_claim_release() W0(mp_summon_claim_release, mp_summon_claim_release())
int   char_harm_w_fx_create_status_effect(int h) W(fx_create_status_effect, fx_create_status_effect(h), h)
int   char_harm_w_status_effect_update_fx(int h, int status) W(status_effect_update_fx, status_effect_update_fx(h, status), h, status)
void  char_harm_w_fx_stop_status_effects(int h) W(fx_stop_status_effects, fx_stop_status_effects(h), h)
void  char_harm_w_fx_stop_status_aura(int h) W(fx_stop_status_aura, fx_stop_status_aura(h), h)
int   char_harm_w_fx_attach_to_character(const char *effect, int h, int tag, int source, bool a, bool b)
    W(fx_attach_to_character, fx_attach_to_character(effect, h, tag, source, a, b), effect, h, tag, source, a, b)
int   char_harm_w_fx_add_effect(const char *effect, const vector3 *pos, const matrix *orient, bool flag)
    W(fx_add_effect, fx_add_effect(effect, pos, orient, flag), effect, pos, orient, flag)
void  char_harm_w_fx_stop(int fx) W(fx_stop, fx_stop(fx), fx)
bool  char_harm_w_fx_is_finished(int fx, float *progress) W(fx_is_finished, fx_is_finished(fx, progress), fx)
int   char_harm_w_status_stone_fx(int h) W(status_stone_fx, status_stone_fx(h), h)
int   char_harm_w_fx_get_status_holder(int h) W(fx_get_status_holder, fx_get_status_holder(h), h)
int   char_harm_w_fx_create_spell_effect_facing(int spell, int caster, int target)
    W(fx_create_spell_effect_facing, fx_create_spell_effect_facing(spell, caster, target), spell, caster, target)
void  char_harm_w_spell_cast_execute(Character *c, int spell, int target, vector3 *pos, int layer, int a, int st, int b)
    W(spell_cast_execute, spell_cast_execute(c, spell, target, pos, layer, a, st, b), c, spell, target, pos, layer, a, st, b)
void  char_harm_w_spell_play_cast_sound(int spell, Character *c) W(spell_play_cast_sound, spell_play_cast_sound(spell, c), spell, c)
void  char_harm_w_spell_play_hit_sound(int spell, const vector3 *pos) W(spell_play_hit_sound, spell_play_hit_sound(spell, pos), spell, pos)
void  char_harm_w_spell_launch_missile(Character *c, int fx) W(spell_launch_missile, spell_launch_missile(c, fx), c, fx)
void  char_harm_w_spell_effect_obj_set_timer(int caster, int h, const vector3 *pos, int owner, const matrix *orient)
    W(spell_effect_obj_set_timer, spell_effect_obj_set_timer(caster, h, pos, owner, orient), caster, h, pos, owner, orient)
float char_harm_w_spell_target_value(Character *c, int spell) W(spell_target_value, spell_target_value(c, spell), c, spell)
float char_harm_w_spell_roll_amount(Character *c, int spell, int count, int die, float resist)
    W(spell_roll_amount, spell_roll_amount(c, spell, count, die, resist), c, spell, count, die, resist)
vfx_base *char_harm_w_effect_get_base(int id) W(effect_get_base, effect_get_base(id), id)
void  char_harm_w_cast_effect_track_add(int spell, int fx) W(cast_effect_track_add, cast_effect_track_add(spell, fx), spell, fx)
void  char_harm_w_start_move_fade(Character *c, int m) W(start_move_fade, character_start_move_fade(c, m), c, m)
bool  char_harm_w_serpent_part_on_hit(Character *c) W(serpent_part_on_hit, serpent_part_on_hit(c), c)
void  char_harm_w_combat_mode_set(bool on) W(combat_mode_set, combat_mode_set(on), on)
float char_harm_w_frand() W0(frand, frand())
int   char_harm_w_rand_int_range(int lo, int hi) W(rand_int_range, rand_int_range(lo, hi), lo, hi)
int   char_harm_w_random_stun_duration() W0(random_stun_duration, random_stun_duration())
item_info *char_harm_w_character_unequip_slot(Character *c, int slot, bool update)
    W(character_unequip_slot, character_unequip_slot(c, slot, update), c, slot, update)
void  char_harm_w_item_free(item_info *it) W(item_free, item_free(it), it)
void  char_harm_w_lighting_sample(int lobj, int face, const float *point, ubyte *r, ubyte *g, ubyte *b)
{
    // The three outputs travel as the recorded result.
    unsigned v = world(W_lighting_sample, [&] {
        lighting_sample_stub(lobj, face, point, r, g, b);
        return (unsigned)*r | (unsigned)*g << 8 | (unsigned)*b << 16;
    }, lobj, face, (const vector3 *)point);
    *r = (ubyte)v;
    *g = (ubyte)(v >> 8);
    *b = (ubyte)(v >> 16);
}
void  char_harm_w_process_command(int types) W(process_command, process_command(types), types)
void  char_harm_w_print_to_console(const char *text, int flags) W(print_to_console, print_to_console(text, flags), text, flags)
void  char_harm_w_print(const char *text) W(print, (void)printf("%s", text), text)

// ---- The pure calls of the Rust --------------------------------------------------------------------------------------------
#ifndef RUST_CHAR_HARM_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void  char_harm_p_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
#endif
bool  char_harm_p_timer_elapsed(GameTimer *t) { return t->elapsed(); }
#ifndef RUST_CHAR_HARM_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int   char_harm_p_timer_remaining(GameTimer *t) { return t->GetRemainingTime(); }
#endif
bool  char_harm_p_skill_unlocked(Player *p, int skill) { return p->skill_unlocked(skill); }
#ifndef RUST_CHAR_HARM_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int   char_harm_p_skill_unlocked_at_level(Player *p, int skill) { return p->skill_unlocked_at_level(skill); }
#endif
bool  char_harm_p_skill_is_summon(int skill) { return skill_is_summon(skill); }
float char_harm_p_resistance_level_damage_mult(int level)
{
    float r = resistance_level_damage_mult(level);
    return fault == 2 ? r + 1.0f / 1024.0f : r;
}
#ifndef RUST_CHAR_HARM_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int   char_harm_p_species_is_hero(int species) { return species_is_hero(species); }
int   char_harm_p_get_team(Character *c) { return c->get_team(); }
int   char_harm_p_damage_type_to_status(int spell) { return damage_type_to_status(spell); }
float char_harm_p_status_effect_modifier(int status, int level) { return status_effect_modifier(status, level); }
int   char_harm_p_status_effect_duration(int status) { return status_effect_duration(status); }
#endif
int   char_harm_p_spell_get_duration_ms(int spell, int level)
{
    int ms = spell_get_duration_ms(spell, level);
    return fault == 1 ? ms * 2 : ms;
}
#ifndef RUST_CHAR_HARM_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int   char_harm_p_spell_get_group(int spell) { return spell_get_group(spell); }
const char *char_harm_p_spell_get_cast_effect(int spell) { return spell_get_cast_effect(spell); }
const char *char_harm_p_spell_get_hit_effect(int spell) { return spell_get_hit_effect(spell); }
float char_harm_p_distance(const vector3 *a, const vector3 *b) { return distance(a, b); }
void  char_harm_p_normalize(vector3 *v) { v->normalize(); }
void  char_harm_p_set_from_forward(matrix *m, const vector3 *f) { m->set_from_forward(*f); }
#endif
int   char_harm_p_num_players() { return mp_netgame_num_players; }
int   char_harm_p_ghost_stage() { return ghost_stage; }
int   char_harm_p_num_lobjs() { return num_lobjs; }
int   char_harm_p_pyrul_missile_bone() { return pyrul_missile_bone; }
int   char_harm_p_base_num_frames(vfx_base *b) { return b->num_frames; }
unsigned int char_harm_p_vfx_id_bits(vfx_instance *v) { return v->id_bits; }
}

// The C++ bodies' printf (in the windows): the text is formatted here, so both sides record the same line.
void char_harm_printf(const char *fmt, ...)
{
    char buf[256];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(buf, sizeof buf, fmt, ap);
    va_end(ap);
    char_harm_w_print(buf);
}

// ---- The counters' report ----------------------------------------------------------------------------------------------------
#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, true, false, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, false, NULL, NULL, false };
static void report(const char *when)
{
#ifdef RUST_CHAR_HARM_CHECK
    char extra[160];
    snprintf(extra, sizeof extra, "; %llu world calls replayed, %llu calls not compared (the record was full)", replayed_calls, overflows);
    rg_report(&M, &report_fmt, true, when, extra);
#else
    rg_report(&M, &report_fmt, false, when, NULL);
#endif
}
static void report_at_exit() { report("at exit"); }
void rust_char_harm_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        fault = exp_ini_int("Debug", "RustCharHarmFault", 0);
#ifdef RUST_CHAR_HARM_CHECK
        exp_log("rust char_harm: check mode (--rust-check): 26 functions recorded and replayed, 15 pure ones compared (sampled)");
#else
        exp_log("rust char_harm: --rust: 41 functions run in Rust");
#endif
        if (fault)
            exp_log("rust char_harm: PLANTED FAULT %d ([Debug] RustCharHarmFault): a test run, not a game", fault);
    }
    if (r == 2)
        report("5 s");
}
#else
void rust_char_harm_frame() {}
#endif
void rust_char_harm_level_loaded() {}

#define REF(c) RG_CPP_REF(Character_ch_cpp, c)

#ifdef RUST_CHAR_HARM_CHECK

// ---- The comparisons -----------------------------------------------------------------------------------------------------------
static void touch_links(Character *c) { touch("live links", &c->live_next, sizeof c->live_next + sizeof c->live_prev); }
static void touch_list(Character *head)
{
    touch_links(head);
    int n = 0;
    for (Character *c = head->live_next; c && c != head && n < 2 * MAX_LIVING_ENTITIES; c = c->live_next, n++)
        touch_links(c);
}
static void touch_players()
{
    touch("Players", Players, sizeof(Player) * MAX_PLAYERS);
    touch("party_list", &party_list.next, sizeof party_list.next + sizeof party_list.prev);
    touch("player_list_other", &player_list_other.next, sizeof party_list.next + sizeof party_list.prev);
}
// What function f on character c can write (or read behind a world call), beside what the shims find.
static void watch(int f, Character *c)
{
    touch("this", c, c ? sizeof(Character) : 0);
    switch (f) {
    case CHH_ON_DEATH:
    case CHH_RESURRECT:
        touch_list(&living_list);
        touch_list(&living_list_inactive);
        if (cur_summon)
            touch("cur_summon's character", cur_summon, sizeof(Character));
        touch_players();
        break;
    case CHH_SUMMON_RETURN_LENT_MAX_HP:
    case CHH_CMD_KILL_SUMMON:
    case CHH_GET_HIT_BY_SPELL:
        touch_players();
        break;
    case CHH_SPELL_COOLDOWN_START:
        touch("spell_cooldowns", spell_cooldowns, sizeof spell_cooldowns);
        touch("spell_global_timers", spell_global_timers, sizeof spell_global_timers);
        break;
    case CHH_CMD_IMMORTAL:
    case CHH_CMD_HEALTH:
    case CHH_CMD_NO_RESIST:
    case CHH_CMD_SPELL_AP:
        TOUCH(calling_a_command_function);
        TOUCH(doing_help_for_comand);
        TOUCH(checking_status_for_command);
        TOUCH(arg_type);
        TOUCH(command_argument_float);
        touch("string_buffer", string_buffer, 0x200);
        break;
    }
}
static void begin_record(rg_check *k, int f, Character *c)
{
    rg_begin(k, &M, f);
    cur_check = k;
    num_ranges = num_images = num_entries = cursor = 0;
    range_bytes = image_used = arg_used = 0;
    overflow = diverged = false;
    mode = RECORD;
    TOUCH(game_flags);
    TOUCH(cur_level_index);
    TOUCH(mp_local_player);
    TOUCH(Debug_death);
    TOUCH(Players_immortal);
    TOUCH(No_resist);
    TOUCH(Use_spell_ap);
    TOUCH(party_leader);
    TOUCH(summon_player);
    TOUCH(cur_summon);
    TOUCH(cur_character);
    watch(f, c);
    M.cpp[f]++;
}
// After the C++: true when the Rust is to replay it.
static int end_image;
static bool begin_replay()
{
    end_image = take_image();
    mode = PASS;
    if (overflow) {
        overflows++;
        return false;
    }
    put_start();
    mode = REPLAY;
    return true;
}
static void end_replay()
{
    mode = PASS;
    if (!diverged && cursor != num_entries)
        rg_note(cur_check, " the Rust made %d calls, the C++ %d (next: %s);", cursor, num_entries, world_names[entry[cursor].id]);
    compare_image(end_image, "end", num_entries);
    put_image(end_image);
}
static void finish(rg_check *k)
{
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}

// A function that changes the world: nested, the C++ alone (its objects watched when it is being recorded).
#define WORLD_V(F, c, cpp, rs)                                                                                        \
    if (rg_nested(&M, F)) {                                                                                           \
        watch(F, c);                                                                                                  \
        cpp;                                                                                                          \
        return;                                                                                                       \
    }                                                                                                                 \
    rg_check k;                                                                                                       \
    begin_record(&k, F, c);                                                                                           \
    cpp;                                                                                                              \
    if (begin_replay()) {                                                                                             \
        rs;                                                                                                           \
        end_replay();                                                                                                 \
    }                                                                                                                 \
    finish(&k)
#define WORLD_R(F, c, cpp, rs)                                                                                        \
    if (rg_nested(&M, F)) {                                                                                           \
        watch(F, c);                                                                                                  \
        return cpp;                                                                                                   \
    }                                                                                                                 \
    rg_check k;                                                                                                       \
    begin_record(&k, F, c);                                                                                           \
    int v = cpp;                                                                                                      \
    if (begin_replay()) {                                                                                             \
        int r = rs;                                                                                                   \
        end_replay();                                                                                                 \
        rg_ck_i(&k, "result", r, v);                                                                                  \
    }                                                                                                                 \
    finish(&k);                                                                                                       \
    return v
// A function that only reads: both sides on the same state; after 2,000 calls one in 64.
static unsigned pure_calls[CHH_COUNT];
static bool skip_pure(int f)
{
#ifdef CHAR_HARM_DIFFTEST
    return false;
#endif
    unsigned n = __atomic_fetch_add(&pure_calls[f], 1, __ATOMIC_RELAXED);
    return n >= 2000 && (n & 63) != 0;
}
// Two world functions are called millions of times with nothing to do (a status that is not there is cured, a living
// character does not die): those calls are sampled the same way.
static bool idle_cure(Character *c, int id)
{
    if (id < 0 || id >= NUM_STATUS_EFFECTS)
        return false;
    const status_effect &s = c->status[id];
    return s.kind == -1 && s.timer.value == -1 && s.fx == -1 && s.tick_timer.value == -1 && s.tick_ms == 0 && s.value == 0.0f;
}
static bool idle_death(Character *c) { return (c->flags & CF_DEAD) || c->hp > 0.0f; }
#define IDLE(F, cond, CP)                                                                                             \
    if (!M.depth && (cond) && skip_pure(F)) {                                                                         \
        __atomic_fetch_add(&M.cpp[F], 1, __ATOMIC_RELAXED);                                                           \
        CP;                                                                                                           \
        return;                                                                                                       \
    }
#define PURE(F, T, ck, CP, RS)                                                                                       \
    if (skip_pure(F)) {                                                                                               \
        __atomic_fetch_add(&M.cpp[F], 1, __ATOMIC_RELAXED);                                                           \
        return CP;                                                                                                    \
    }                                                                                                                 \
    RG_NESTED(&M, F, CP);                                                                                             \
    rg_check k;                                                                                                       \
    rg_begin(&k, &M, F);                                                                                              \
    M.cpp[F]++;                                                                                                       \
    T v = CP;                                                                                                         \
    T r = RS;                                                                                                         \
    ck(&k, "result", r, v);                                                                                           \
    finish(&k);                                                                                                       \
    return v

#else

#define IDLE(F, cond, CP)
#define WORLD_V(F, c, cpp, rs) rs
#define WORLD_R(F, c, cpp, rs) return rs
#define PURE(F, T, ck, cpp, rs) return rs

#endif // RUST_CHAR_HARM_CHECK

#ifdef CHAR_HARM_DIFFTEST   // tools/rust-char_harm-difftest.mjs: the counts of one function
unsigned long long char_harm_test_diffs(int f) { return fn_diffs[f]; }
unsigned long long char_harm_test_checks(int f) { return fn_checks[f]; }
const char *char_harm_test_name(int f) { return fn_names[f]; }
unsigned long long char_harm_test_overflows() { return overflows; }
#endif

// ---- The public names ------------------------------------------------------------------------------------------------------------
void spell_cooldown_start(int spell, Character *c, int ms)
{
    WORLD_V(CHH_SPELL_COOLDOWN_START, c, cpp_spell_cooldown_start(spell, REF(c), ms), rs_char_harm_spell_cooldown_start(spell, c, ms));
}
void Character::start_spell_recovery(int spell, int extra, int ms)
{
    WORLD_V(CHH_START_SPELL_RECOVERY, this, REF(this)->cpp_start_spell_recovery(spell, extra, ms),
            rs_char_harm_start_spell_recovery(this, spell, extra, ms));
}
int Character::spell_on_cooldown(int spell)
{
    PURE(CHH_SPELL_ON_COOLDOWN, int, rg_ck_i, REF(this)->cpp_spell_on_cooldown(spell), rs_char_harm_spell_on_cooldown(this, spell));
}
bool Character::add_hp(float delta, int source, int a, bool from_net)
{
    WORLD_R(CHH_ADD_HP, this, REF(this)->cpp_add_hp(delta, source, a, from_net), rs_char_harm_add_hp(this, delta, source, a, from_net));
}
void Character::add_ap(float delta)
{
    WORLD_V(CHH_ADD_AP, this, REF(this)->cpp_add_ap(delta), rs_char_harm_add_ap(this, delta));
}
bool Character::kill(int death_sub)
{
    WORLD_R(CHH_KILL, this, REF(this)->cpp_kill(death_sub), rs_char_harm_kill(this, death_sub));
}
void Character::summon_return_lent_max_hp()
{
    WORLD_V(CHH_SUMMON_RETURN_LENT_MAX_HP, this, REF(this)->cpp_summon_return_lent_max_hp(), rs_char_harm_summon_return_lent_max_hp(this));
}
void Character::on_death()
{
    IDLE(CHH_ON_DEATH, idle_death(this), REF(this)->cpp_on_death());
    WORLD_V(CHH_ON_DEATH, this, REF(this)->cpp_on_death(), rs_char_harm_on_death(this));
}
void Character::resurrect()
{
    WORLD_V(CHH_RESURRECT, this, REF(this)->cpp_resurrect(), rs_char_harm_resurrect(this));
}
void Character::status_effect_add(int id, int ms, int spell, float value, int source, bool permanent)
{
    WORLD_V(CHH_STATUS_EFFECT_ADD, this, REF(this)->cpp_status_effect_add(id, ms, spell, value, source, permanent),
            rs_char_harm_status_effect_add(this, id, ms, spell, value, source, permanent));
}
void Character::status_effect_add_from_item(int id, item_info *item, float value)
{
    WORLD_V(CHH_STATUS_EFFECT_ADD_FROM_ITEM, this, REF(this)->cpp_status_effect_add_from_item(id, item, value),
            rs_char_harm_status_effect_add_from_item(this, id, item, value));
}
void Character::status_effect_cure(int id, bool force, bool restore_fx)
{
    IDLE(CHH_STATUS_EFFECT_CURE, idle_cure(this, id), REF(this)->cpp_status_effect_cure(id, force, restore_fx));
    WORLD_V(CHH_STATUS_EFFECT_CURE, this, REF(this)->cpp_status_effect_cure(id, force, restore_fx),
            rs_char_harm_status_effect_cure(this, id, force, restore_fx));
}
bool Character::has_status(int id)
{
    PURE(CHH_HAS_STATUS, int, rg_ck_i, REF(this)->cpp_has_status(id), rs_char_harm_has_status(this, id));
}
bool Character::status_active(int id)
{
    PURE(CHH_STATUS_ACTIVE, int, rg_ck_i, REF(this)->cpp_status_active(id), rs_char_harm_status_active(this, id));
}
int Character::status_time_left(int id)
{
    PURE(CHH_STATUS_TIME_LEFT, int, rg_ck_i, REF(this)->cpp_status_time_left(id), rs_char_harm_status_time_left(this, id));
}
float Character::status_value(int id)
{
    PURE(CHH_STATUS_VALUE, float, rg_ck_f, REF(this)->cpp_status_value(id), rs_char_harm_status_value(this, id));
}
void Character::status_set_1c(int id, float value)
{
    WORLD_V(CHH_STATUS_SET_1C, this, REF(this)->cpp_status_set_1c(id, value), rs_char_harm_status_set_1c(this, id, value));
}
void Character::status_set_8(int id, int fx)
{
    WORLD_V(CHH_STATUS_SET_8, this, REF(this)->cpp_status_set_8(id, fx), rs_char_harm_status_set_8(this, id, fx));
}
void Character::clear_all_effects()
{
    WORLD_V(CHH_CLEAR_ALL_EFFECTS, this, REF(this)->cpp_clear_all_effects(), rs_char_harm_clear_all_effects(this));
}
void Character::refresh_item_status_effects()
{
    WORLD_V(CHH_REFRESH_ITEM_STATUS_EFFECTS, this, REF(this)->cpp_refresh_item_status_effects(), rs_char_harm_refresh_item_status_effects(this));
}
void Character::update_status_effects()
{
    WORLD_V(CHH_UPDATE_STATUS_EFFECTS, this, REF(this)->cpp_update_status_effects(), rs_char_harm_update_status_effects(this));
}
void Character::update_regen_and_status()
{
    WORLD_V(CHH_UPDATE_REGEN_AND_STATUS, this, REF(this)->cpp_update_regen_and_status(), rs_char_harm_update_regen_and_status(this));
}
bool Character::can_cast_spell(int spell)
{
    PURE(CHH_CAN_CAST_SPELL, int, rg_ck_i, REF(this)->cpp_can_cast_spell(spell), rs_char_harm_can_cast_spell(this, spell));
}
int Character::perform_spell_cast(int spell, bool arg)
{
    WORLD_R(CHH_PERFORM_SPELL_CAST, this, REF(this)->cpp_perform_spell_cast(spell, arg), rs_char_harm_perform_spell_cast(this, spell, arg));
}
void Character::play_flinch(int variant)
{
    WORLD_V(CHH_PLAY_FLINCH, this, REF(this)->cpp_play_flinch(variant), rs_char_harm_play_flinch(this, variant));
}
void Character::get_hit_by_spell(int spell, int source, vector3 *pos, matrix *orient, int source_type, ItemType *item, float power,
                                 int preloaded)
{
    WORLD_V(CHH_GET_HIT_BY_SPELL, this, REF(this)->cpp_get_hit_by_spell(spell, source, pos, orient, source_type, item, power, preloaded),
            rs_char_harm_get_hit_by_spell(this, spell, source, pos, orient, source_type, item, power, preloaded));
}
void Character::spell_apply_hit_effects(spell_hit *h)
{
    WORLD_V(CHH_SPELL_APPLY_HIT_EFFECTS, this, REF(this)->cpp_spell_apply_hit_effects(h), rs_char_harm_spell_apply_hit_effects(this, h));
}
bool Character::is_badly_hurt()
{
    PURE(CHH_IS_BADLY_HURT, int, rg_ck_i, REF(this)->cpp_is_badly_hurt(), rs_char_harm_is_badly_hurt(this));
}
bool Character::skill_allowed(int skill)
{
    PURE(CHH_SKILL_ALLOWED, int, rg_ck_i, REF(this)->cpp_skill_allowed(skill), rs_char_harm_skill_allowed(this, skill));
}
float Character::get_skill(int skill)
{
    PURE(CHH_GET_SKILL, float, rg_ck_f, REF(this)->cpp_get_skill(skill), rs_char_harm_get_skill(this, skill));
}
float Character::skill_equip_mod(int skill)
{
    PURE(CHH_SKILL_EQUIP_MOD, float, rg_ck_f, REF(this)->cpp_skill_equip_mod(skill), rs_char_harm_skill_equip_mod(this, skill));
}
float Character::resist_equip_bonus(int type)
{
    PURE(CHH_RESIST_EQUIP_BONUS, float, rg_ck_f, REF(this)->cpp_resist_equip_bonus(type), rs_char_harm_resist_equip_bonus(this, type));
}
float Character::get_resistance(int type)
{
    PURE(CHH_GET_RESISTANCE, float, rg_ck_f, REF(this)->cpp_get_resistance(type), rs_char_harm_get_resistance(this, type));
}
int Character::equip_bonus(int stat)
{
    PURE(CHH_EQUIP_BONUS, int, rg_ck_i, REF(this)->cpp_equip_bonus(stat), rs_char_harm_equip_bonus(this, stat));
}
float Character::ap_regen_mult()
{
    PURE(CHH_AP_REGEN_MULT, float, rg_ck_f, REF(this)->cpp_ap_regen_mult(), rs_char_harm_ap_regen_mult(this));
}
int Character::get_max_stat(int stat)
{
    PURE(CHH_GET_MAX_STAT, int, rg_ck_i, REF(this)->cpp_get_max_stat(stat), rs_char_harm_get_max_stat(this, stat));
}
void cmd_immortal() { WORLD_V(CHH_CMD_IMMORTAL, (Character *)NULL, cpp_cmd_immortal(), rs_char_harm_cmd_immortal()); }
void cmd_health() { WORLD_V(CHH_CMD_HEALTH, (Character *)NULL, cpp_cmd_health(), rs_char_harm_cmd_health()); }
void cmd_kill_summon() { WORLD_V(CHH_CMD_KILL_SUMMON, (Character *)NULL, cpp_cmd_kill_summon(), rs_char_harm_cmd_kill_summon()); }
void cmd_no_resist() { WORLD_V(CHH_CMD_NO_RESIST, (Character *)NULL, cpp_cmd_no_resist(), rs_char_harm_cmd_no_resist()); }
void cmd_Spell_ap() { WORLD_V(CHH_CMD_SPELL_AP, (Character *)NULL, cpp_cmd_Spell_ap(), rs_char_harm_cmd_Spell_ap()); }

#endif // RUST_CHAR_HARM
