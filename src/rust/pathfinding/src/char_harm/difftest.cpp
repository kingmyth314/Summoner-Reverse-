// The differential test of the Rust port's module char_harm (2026-12-19, round 11: src/rust/notes/char_harm.md;
// tools/rust-char_harm-difftest.mjs builds and runs it). Not original code, no game files.
//
// The real unit game/living_entity.cpp and the real glue in check mode (modern/rust_char_harm.cpp, RUST_CHAR_HARM_CHECK)
// over a made-up world: eight characters, their tables, items, spells, players, effect objects and globals, all random
// per case; and mocks of every function the module calls out to. Each case calls one public function: the glue runs the
// C++, records its calls, replays the Rust against the record and counts the differences (arguments, order, the bytes of
// the characters at every call and at the end, the result). The mocks answer at random and change characters at random,
// as the game does behind a call. The mocks of the read-only functions answer from their arguments. Exit code 0: no
// difference.
#include "engine/rust/char_harm_rust.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "experimental/experimental.h"
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"

unsigned long long char_harm_test_diffs(int f);
unsigned long long char_harm_test_checks(int f);
const char *char_harm_test_name(int f);
unsigned long long char_harm_test_overflows();

static int log_lines;
void exp_log(const char *fmt, ...)
{
    if (log_lines++ >= 12)
        return;
    va_list ap;
    va_start(ap, fmt);
    vprintf(fmt, ap);
    va_end(ap);
    printf("\n");
    fflush(stdout);
}

// ---- The generator -----------------------------------------------------------------------------------------------------
static uint64_t rng_state;
static uint32_t rnd()
{
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return (uint32_t)(rng_state >> 16);
}
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static bool one_in(int n) { return rnd_in(n) == 0; }
static float rnd_float(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / 16777216.0f; }
template <int N> static int pick(const int (&a)[N]) { return a[rnd_in(N)]; }

// ---- The world -----------------------------------------------------------------------------------------------------------
enum { NCH = 8, NFX = 4, NITEM = 12, NTYPE = 8 };
char_info char_infos[256];
struct alignas(16) blob { unsigned char bytes[4096]; };
static blob chars[NCH], insts[NCH], fxs[NFX], vfxs[NFX], groups[2], mp_player_blob, base_blob;
static ItemType types[NTYPE];
static item_info items[NITEM];
static item_mod mods[16];
static item_stat_mod stat_mods[8];
static item_triggered_effect triggered[2];
static item_charge_effect charge;
static move_info moves[4];
static char names[6][24] = { "hit1.vfx", "hit2.vfx", "hit3.vfx", "cast1.vfx", "cast2.vfx", "stone.vfx" };
static char texts[40][24];
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static effect_object *fx(int i) { return (effect_object *)fxs[i].bytes; }

static const int SPELLS[] = { 0, 1, 2, 3, 4, 5, 6, 7, 8, 0xb, 0xc, 0xd, 0xe, 0xf, 0x10, 0x11, 0x13, 0x15, 0x16, 0x17, 0x18, 0x19,
    0x1a, 0x1c, 0x1e, 0x20, 0x21, 0x22, 0x24, 0x25, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x40, 0x41, 0x42, 0x43, 0x44, 0x48,
    0x49, 0x4c, 0x4d, 0x4e, 0x4f, 0x50, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x5b, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x6b };
static int pick_spell() { return one_in(8) ? rnd_in(MAX_SPELLS) : pick(SPELLS); }
static int pick_handle() { return one_in(8) ? pick({ -1, 99, 100 + NCH }) : 100 + rnd_in(NCH); }
static int pick_time() { return one_in(3) ? -1 : Timestamp_ticker + rnd_in(20000) - 6000; }
static float pick_value() { return one_in(3) ? 0.0f : rnd_float(-30.0f, 30.0f); }
static vector3 pick_pos() { return vector3(rnd_float(-15, 15), rnd_float(-2, 2), rnd_float(-15, 15)); }

static void random_status(Character *c, int id)
{
    status_effect *s = &c->status[id];
    s->kind = one_in(2) ? -1 : rnd_in(3);
    if (id >= 9 && s->kind == 1)                               // items hold the statuses 0-8 only
        s->kind = 2;
    s->timer.value = s->kind == -1 ? (one_in(6) ? pick_time() : -1) : pick_time();
    s->fx = one_in(2) ? -1 : 500 + rnd_in(NFX);
    s->source = pick_handle();
    s->spell = one_in(4) && id != STATUS_FIREWALL && id != STATUS_BLIZZARD ? -1 : pick_spell();
    if (s->kind == 1) {
        item_info *worn = c->equipment[rnd_in(9)];
        s->item = worn && one_in(2) ? worn : &items[rnd_in(NITEM)];
    }
    s->tick_timer.value = pick_time();
    s->tick_ms = one_in(3) ? 0 : 1000 * rnd_in(20);
    s->value = pick_value();
}

static void random_character(int i)
{
    Character *c = ch(i);
    static const int kinds[] = { 7, 7, 7, 5, 5, 9, 4, 8, 6, 10 };
    for (size_t k = 0x18; k < sizeof(Character); k += 4)      // noise everywhere first
        *(unsigned *)(chars[i].bytes + k) = one_in(4) ? rnd() : 0;
    c->type = pick(kinds);
    c->handle = 100 + i;
    c->pos = pick_pos();
    c->info = &char_infos[i];
    c->instance = (character_instance *)insts[i].bytes;
    c->flags = 0;
    static const unsigned bits[] = { 0x2, 0x4, 0x8, 0x40, 0x80, 0x100, 0x400, 0x800, 0x80000 };
    for (unsigned b : bits)
        if (one_in(6))
            c->flags |= b;
    c->hp = one_in(6) ? rnd_float(-5, 0) : one_in(8) ? 0.0f : rnd_float(0, 400);
    c->base_max_hp = rnd_float(0, 400);
    c->base_max_ap = (short)(rnd_in(300) - 20);
    c->ap = (short)rnd_in(300);
    c->level = (short)rnd_in(60);
    c->hp_text_timer = one_in(2) ? 0.0f : rnd_float(0, 2);
    c->pos_mod_text_timer = rnd_float(0, 2);
    c->float_text_scale = rnd_float(0, 2);
    c->hp_overflow = rnd_float(-50, 50);
    c->frametime = one_in(3) ? 0.0f : rnd_float(0, 0.1f);
    c->cur_anim = one_in(3) ? -1 : rnd_in(1000);
    c->hit_by_party = (ubyte)one_in(2);
    c->walk_speed = rnd_float(0, 3);
    c->run_speed = rnd_float(0, 6);
    c->ground_lobj = (short)(rnd_in(14) - 2);
    c->ground_face = (short)(rnd_in(10) - 1);
    c->timer2ec.value = pick_time();
    c->death_move_sub = rnd_in(50);
    c->ai.group = one_in(2) ? NULL : (ai_group *)groups[rnd_in(2)].bytes;
    c->ai.mode_target = one_in(2) ? pick_spell() : -1;
    c->combat.chain_count = rnd_in(6);
    for (int k = 0; k < MAX_SKILLS; k++)
        c->skill[k] = (ubyte)rnd_in(101);
    for (int k = 0; k < 10; k++)
        c->equipment[k] = one_in(3) ? &items[rnd_in(NITEM)] : NULL;
    for (int k = 0; k < NUM_STATUS_EFFECTS; k++)
        random_status(c, k);
    c->live_next = c->live_prev = NULL;
}

static void link_list(Character *head, int from, int to)
{
    head->live_next = head->live_prev = head;
    for (int i = from; i < to; i++)
        live_list_append(head, ch(i));
}

static void random_items()
{
    for (int i = 0; i < 16; i++) {
        mods[i].id = one_in(2) ? rnd_in(8) : pick({ 0x14, 0x15, 0x11, 0x1b, 0x1d, 0x1e, 0x20, 0x21, 0x23, 2 });
        mods[i].value = rnd_float(-0.3f, 0.5f);
    }
    for (int i = 0; i < 8; i++) {
        stat_mods[i].stat = rnd_in(3);
        stat_mods[i].value = rnd_in(80) - 20;
    }
    for (int i = 0; i < 2; i++)
        triggered[i].value = one_in(3) ? 0 : rnd_in(60);
    charge._unk0c = rnd_in(60) - 10;
    for (int i = 0; i < NTYPE; i++) {
        ItemType *t = &types[i];
        memset((void *)t, 0, sizeof *t);
        t->kind = rnd_in(3);
        for (int k = 0; k < 4; k++) {
            t->skill_mods[k] = one_in(2) ? &mods[rnd_in(16)] : NULL;
            t->resist_mods[k] = one_in(2) ? &mods[rnd_in(16)] : NULL;
        }
        for (int k = 0; k < 2; k++)
            t->stat_mods[k] = one_in(2) ? &stat_mods[rnd_in(8)] : NULL;
        for (int k = 0; k < 9; k++)
            t->status_effects[k] = (signed char)(one_in(5) ? rnd_in(60) : one_in(5) ? 0 : -1);
        t->ap_regen = rnd_float(0.5f, 2.0f);
        t->speed = rnd_float(0.5f, 2.0f);
        t->armour_speed = rnd_float(0.5f, 2.0f);
        t->charge_effect = one_in(2) ? &charge : NULL;
        t->armour_triggered_effect = one_in(2) ? &triggered[1] : NULL;
        t->weapon_triggered_effect = one_in(2) ? &triggered[0] : NULL;
    }
    for (int i = 0; i < NITEM; i++)
        items[i].type = &types[rnd_in(NTYPE)];
}

static void random_spells()
{
    for (int i = 0; i < MAX_SPELLS; i++) {
        spell_info *s = &spells[i];
        s->cast_effect = one_in(4) ? NULL : names[3 + rnd_in(2)];
        s->hit_effect = one_in(4) ? NULL : names[rnd_in(3)];
        s->variation = rnd_in(40);
        s->cost = (float)rnd_in(200);
        s->skill = rnd_float(0, 1);
        s->hit_chance = one_in(2) ? 1.0f : rnd_float(0, 1);
        s->die = rnd_in(20);
        s->recovery_time = (short)(rnd_in(20) - 2);
        s->ai_recovery_time = (short)(rnd_in(20) - 2);
        s->distance = one_in(4) ? rnd_float(0, 30) : 0.0f;
        s->flags = (one_in(2) ? 1 : 0) | (one_in(3) ? 0x10 : 0);
        s->damage_type = rnd_in(5) - 1;
    }
    for (int i = 0; i < MAX_SKILLS; i++)
        skill_table[i].ap_cost = rnd_in(100);
    for (int i = 0; i < MAX_SPELL_COOLDOWNS; i++) {
        spell_cooldowns[i].handle = one_in(3) ? -1 : 100 + rnd_in(NCH);
        spell_cooldowns[i].spell = pick_spell();
        spell_cooldowns[i].timer.value = pick_time();
    }
    if (one_in(8))                                             // a full table
        for (int i = 0; i < MAX_SPELL_COOLDOWNS; i++)
            spell_cooldowns[i].handle = 120;
}

static void random_world()
{
    static const int species[] = { 0, 0, 1, 0x57, 0x58, 0x59, 0xb6, 0xc3, 0xc4, 0x30 };
    static const int modes[] = { 1, 1, 1, 2, 2, 2, 1 | 0x20, 2 | 0x20 };
    Timestamp_ticker = 10000 + rnd_in(100000);
    game_flags = pick(modes);
    cur_level_index = one_in(8) ? pick({ -1, 4 }) : 7;
    mp_local_player = one_in(8) ? NULL : (mp_player *)mp_player_blob.bytes;
    ((mp_player *)mp_player_blob.bytes)->flags = rnd_in(2);
    Debug_death = !one_in(8);
    Players_immortal = one_in(5);
    No_resist = one_in(5);
    Use_spell_ap = !one_in(5);
    Max_skills = one_in(5);
    reported_frametime = rnd_float(0, 0.1f);
    mp_netgame.num_players = rnd_in(6);
    level_s3d.num_meshes = 10;
    ghost.stage = one_in(3) ? 3 : rnd_in(3);
    pyrul.missile_bone = rnd_in(30);
    world_mouse_target_handle = pick_handle();
    calling_a_command_function = one_in(2);
    doing_help_for_comand = one_in(3);
    checking_status_for_command = one_in(2);
    random_items();
    for (int i = 0; i < NCH; i++) {
        char_info *ci = &char_infos[i];
        ci->species = pick(species);
        ci->level = 1 + rnd_in(40);
        ci->xp_gained = rnd_in(5000);
        ci->max_hp = (short)rnd_in(500);
        ci->special_arg = (short)(rnd_in(40) - 10);
        ci->reflex_arg = (short)(rnd_in(40) - 10);
        ci->flags = (one_in(5) ? 0x80 : 0) | (one_in(5) ? 0x100 : 0);
        for (int k = 0; k < 7; k++)
            ci->resistance.level[k] = rnd_in(6);
    }
    for (int i = 0; i < NCH; i++)
        random_character(i);
    ch(4)->flags |= CF_SUMMON;                                 // a party is four and the summon: on_death's killers[4]
    link_list(&living_list, 0, 6);
    link_list(&living_list_inactive, 6, NCH);
    random_spells();
    party_list.next = party_list.prev = &party_list;
    player_list_other.next = player_list_other.prev = &player_list_other;
    for (int i = 0; i < MAX_PLAYERS; i++) {
        Player *p = &Players[i];
        Player *head = one_in(4) ? &player_list_other : &party_list;
        p->handle = 100 + i;
        p->char_info = i;
        p->flags = rnd_in(4);
        p->mp_owner = one_in(2) ? (mp_player *)mp_player_blob.bytes : NULL;
        p->lent_max_hp = rnd_float(0, 50);
        p->prev = head->prev;
        p->next = head;
        head->prev->next = p;
        head->prev = p;
    }
    party_leader = &Players[rnd_in(MAX_PLAYERS)];
    summon_player = &Players[rnd_in(MAX_PLAYERS)];
    cur_character = ch(rnd_in(NCH));
    cur_summon = one_in(3) ? NULL : ch(rnd_in(NCH));
    effect_object *prev = &fx_active_list;
    for (int i = 0; i < NFX; i++) {
        effect_object *f = fx(i);
        f->handle = 500 + i;
        f->kind = rnd_in(8);
        f->owner = 100 + rnd_in(NCH);
        f->spell = rnd_in(50);
        f->bits = rnd();
        f->instance = (vfx_instance *)vfxs[i].bytes;
        f->instance->id_bits = rnd();
        prev->fx_next = f;
        prev = f;
    }
    prev->fx_next = &fx_active_list;
}

// What the world may do behind a call: change some character or global.
static void stir()
{
    if (!one_in(6))
        return;
    Character *c = ch(rnd_in(NCH));
    switch (rnd_in(8)) {
    case 0: c->hp = rnd_float(-10, 300); break;
    case 1: c->flags ^= 0x400; break;
    case 2: c->ap = (short)rnd_in(300); break;
    case 3: c->level = (short)(1 + rnd_in(60)); break;
    case 4: c->pos = pick_pos(); break;
    case 5: c->status[rnd_in(NUM_STATUS_EFFECTS)].value = pick_value(); break;
    case 6: No_resist ^= 1; break;
    case 7: c->combat.chain_count++; break;
    }
}

// ---- The mocks: what changes the world answers at random ------------------------------------------------------------------
void Character::set_floating_text(const char *, float, ubyte, ubyte, ubyte) { float_text_scale = rnd_float(0, 2); stir(); }
int  Character::play_move(int, float, bool, bool, bool) { stir(); cur_anim = one_in(4) ? -1 : rnd_in(1000); return cur_anim; }
void Character::update_locomotion_anim() { stir(); }
void Character::set_speed_scale(float s, bool) { speed_scale = s; stir(); }
void Character::monster_drop_loot() { stir(); }
void Character::add_xp(int n, bool, bool) { xp += n; stir(); }
void Character::set_team(int t) { team = t; stir(); }
void Character::clear_flag_2_4() { flags &= ~6u; stir(); }
void Character::set_flag_2_4(int) { flags |= 2; stir(); }
void Character::scale_stats_to_level() { base_max_hp = rnd_float(1, 300); hp = base_max_hp; stir(); }
void Character::process_anim(float) { stir(); }
move_info *Character::find_move(int category, int id) { return (category * 7 + id) % 5 == 0 ? NULL : &moves[(unsigned)id % 4]; }
Character *Character::get_mount() { return one_in(3) ? ch(rnd_in(NCH)) : NULL; }
bool Character::move_has_trigger(int) { return one_in(2); }
float Character::move_trigger_time_left(int) { return one_in(4) ? 0.00005f : one_in(4) ? 0.0001f : rnd_float(0, 1); }
bool Character::move_playing(int, float *) { return one_in(2); }
void ai_state::go_idle() { mode = 0; stir(); }
void ai_state::go_inactive() { mode = 1; stir(); }
bool ai_state::is_mode(int, int) { return one_in(2); }
int  ai_state::add_sneak() { stir(); return 0; }
void ai_state::disable_2f() { stir(); }
void ai_state::knock_down(int ms) { disable_ms = ms; stir(); }
void ai_state::retaliate_on_hit(int a) { target = a; stir(); }
void living_combat::flinch_if_idle(int v) { flinch_anim = v; stir(); }
void character_instance::clear_action_anims() { stir(); }
void character_instance::clear_state_anims() { stir(); }
void character_instance::process(float, bool, int) { stir(); }
void character_instance::set_tint(ubyte, ubyte, ubyte) { stir(); }
Character *living_from_handle(int h) { return h >= 100 && h < 100 + NCH ? ch(h - 100) : NULL; }
Player *player_from_handle(int h) { return h >= 100 && h < 100 + MAX_PLAYERS ? &Players[h - 100] : NULL; }
obj *obj_from_handle(int h) { return h >= 500 && h < 500 + NFX ? fx(h - 500) : NULL; }
obj *obj_from_handle_b(int h) { return obj_from_handle(h); }
static int pick_fx() { return one_in(4) ? -1 : 500 + rnd_in(NFX + 1); }
void boss_threat_add(Character *, float, int, int) { stir(); }
void mp_broadcast_hp(Character *, int) { stir(); }
void mp_broadcast_ap(Character *, short) { stir(); }
void mp_broadcast_status_add(Character *, int, int, int, float, int) { stir(); }
void mp_broadcast_status_cure(Character *, int, bool) { stir(); }
void savegame::hot_buttons_clear_member(int) { stir(); }
bool fx_remove_missiles_from(int) { stir(); return one_in(2); }
void fx_end_owned(int, int) { stir(); }
void ai_group_remove_member(Character *c) { c->ai.group = NULL; stir(); }
ai_group *ai_group_create(Character *c) { c->ai.group = (ai_group *)groups[0].bytes; stir(); return c->ai.group; }
void ai_group_add_member(ai_group *g, Character *c) { c->ai.group = g; stir(); }
void party_remove_player(Player *p, bool)
{
    if (p->next) {              // off its list (the caller has read the next link)
        p->prev->next = p->next;
        p->next->prev = p->prev;
        p->next = p->prev = p;
    }
    stir();
}
void feedback_play(int, int, const vector3 *) { stir(); }
int  interface_get_screen() { return rnd_in(2); }
void hud_show_message(const char *) { stir(); }
void hud_mode_reset() { stir(); }
void player_start_skill_cooldown(Character *, int) { stir(); }
void mp_summon_claim_release() { stir(); }
int  fx_create_status_effect(int) { stir(); return pick_fx(); }
int  status_effect_update_fx(int, int) { stir(); return pick_fx(); }
void fx_stop_status_effects(int) { stir(); }
void fx_stop_status_aura(int) { stir(); }
int  fx_attach_to_character(const char *, int, int, int, bool, bool) { stir(); return pick_fx(); }
int  fx_add_effect(const char *, const vector3 *, const matrix *, bool) { stir(); return pick_fx(); }
void fx_stop(int) { stir(); }
bool fx_is_finished(int, float *) { return one_in(2); }
int  status_stone_fx(int) { stir(); return pick_fx(); }
int  fx_get_status_holder(int) { stir(); return pick_fx(); }
int  fx_create_spell_effect_facing(int, int, int) { stir(); return pick_fx(); }
void spell_cast_execute(Character *, int, int, vector3 *, int, int, int, int) { stir(); }
void spell_play_cast_sound(int, Character *) { stir(); }
void spell_play_hit_sound(int, const vector3 *) { stir(); }
void spell_launch_missile(Character *, int) { stir(); }
void spell_effect_obj_set_timer(int, int, const vector3 *, int, const matrix *) { stir(); }
float spell_target_value(Character *, int) { return one_in(4) ? 0.0f : rnd_float(0, 1); }
float spell_roll_amount(Character *, int, int count, int die, float resist)
{
    return (float)(die < 0 ? -1 : 1) * (count + rnd_in(20)) * (1.0f - resist);
}
vfx_base *effect_get_base(int)
{
    ((vfx_base *)base_blob.bytes)->num_frames = (short)rnd_in(200);
    return one_in(6) ? NULL : (vfx_base *)base_blob.bytes;
}
void cast_effect_track_add(int, int) { stir(); }
void character_start_move_fade(Character *, int) { stir(); }
bool serpent_part_on_hit(Character *) { return one_in(20); }
void combat_mode_set(bool) { stir(); }
float frand() { return one_in(6) ? rnd_float(0, 0.06f) : rnd_float(0, 1); }
int  rand_int_range(int lo, int hi) { return lo + rnd_in(hi - lo); }
int  random_stun_duration() { return 3000 + rnd_in(4000); }
item_info *character_unequip_slot(Character *c, int slot, bool)
{
    item_info *i = c->equipment[slot];
    c->equipment[slot] = NULL;
    stir();
    return i;
}
void item_free(item_info *) { stir(); }
void lighting_sample_stub(int, int, const float *, ubyte *r, ubyte *g, ubyte *b)
{
    *r = (ubyte)rnd();
    *g = (ubyte)rnd();
    *b = (ubyte)rnd();
}
void process_command(int)
{
    arg_type = pick({ 0x40, 0x80, 1, 0, 0xc0 });
    command_argument_float = one_in(4) ? 0.0f : rnd_float(-0.2f, 1.2f);
}
void print_to_console(const char *, int) {}
int  game_printf_sink;

// ---- The mocks: what only reads answers from its arguments ---------------------------------------------------------------
bool Player::skill_unlocked(int skill) { return (skill + char_info) % 4 != 0; }
int  Player::skill_unlocked_at_level(int skill) { return (skill + char_info) % 3 != 0; }
bool skill_is_summon(int skill) { return skill >= 0x24 && skill <= 0x33; }
float resistance_level_damage_mult(int level)
{
    static const float v[] = { 0.0f, 0.1f, 0.33f, 0.5f, -0.5f, 1.0f };
    return v[(unsigned)level % 6];
}
int  species_is_hero(int s) { return s < 4; }
int  damage_type_to_status(int s)
{
    static const int v[] = { 0, 1, 3, 9, 10, 11, 12, 13, 16, 2, 4, 5, 6, 7, 8 };
    return v[(unsigned)s % 15];
}
float status_effect_modifier(int status, int level) { return status * 0.1f + level * 0.04f - 1.0f; }
int  status_effect_duration(int s) { return s % 3 ? s * 1000 : 0; }
int  spell_get_duration_ms(int s, int level) { return s * 1000 + level; }
int  spell_get_group(int s) { return s % 8 == 7 ? -1 : s % 7; }
const char *spell_get_cast_effect(int s) { return spells[s].cast_effect; }
const char *spell_get_hit_effect(int s) { return s % 3 ? names[5] : spells[s].hit_effect; }
float distance(const vector3 *a, const vector3 *b) { return (float)sqrt((*a - *b).len_sq()); }
void vector3::normalize() { float l = (float)sqrt(len_sq()); x /= l; y /= l; z /= l; }
void matrix::set_from_forward(const vector3 &f) { fvec = f; uvec = vector3(0, 1, 0); rvec = vector3(f.z, 0, -f.x); }

// ---- The cases --------------------------------------------------------------------------------------------------------------
static void random_hit(spell_hit &h, int spell, vector3 *pos, matrix *orient)
{
    h.spell = spell;
    h.source = 100 + rnd_in(NCH);
    h.pos = pos;
    h.orient = orient;
    h._bit0 = 0;
    h.kind = rnd_in(11);
    h.hit_mask = one_in(2) ? 0x3fffff : rnd();
    h.flinch = rnd_in(4);
    memset((void *)&h.amount, 0, 12 * sizeof(int));
    h.amount = rnd_float(-60, 60);
    h.value = one_in(3) ? 0.0f : rnd_float(-60, 60);
    if (spell == 0x17 || h.kind == 4) {
        for (int k = 0; k < 6; k++)
            h.handles[k] = 100 + rnd_in(NCH);
        for (int k = 0; k < 6; k++)
            h.amounts[k] = rnd_float(-40, 40);
        if (spell == 0x17)
            h.curse_ms = rnd_in(9000);
    } else if (spell == 0x67) {
        for (int k = 0; k < 5; k++) {
            h.durations[k] = one_in(3) ? 0 : rnd_in(9000);
            h.values[k] = rnd_float(0, 5);
        }
    } else if (h.kind == 9) {
        h.iamount = rnd_in(40);
    } else if (h.kind == 6 || spell == 0x21) {
        h.duration = rnd_in(3) * 2000;
    } else if (one_in(2)) {
        h.ms = rnd_in(9000);
    }
}

static void call(int f)
{
    Character *c = ch(rnd_in(NCH));
    int spell = pick_spell(), status = rnd_in(NUM_STATUS_EFFECTS + 1) - 1, skill = rnd_in(MAX_SKILLS), source = pick_handle();
    int st = status < 0 ? 0 : status;
    bool b1 = one_in(2), b2 = one_in(2);
    vector3 pos = pick_pos();
    matrix orient;
    orient.set_from_forward(pos);
    if (f == CHH_ON_DEATH && !one_in(6)) {                     // a character that really dies
        c->hp = 0.0f;
        c->flags &= ~CF_DEAD;
    }
    if (f == CHH_RESURRECT && one_in(2) && c->live_next)       // in no list
        live_list_remove(c);
    switch (f) {
    case CHH_SPELL_COOLDOWN_START: spell_cooldown_start(spell, c, rnd_in(100)); break;
    case CHH_START_SPELL_RECOVERY: c->start_spell_recovery(spell, rnd_in(10), rnd_in(40) - 8); break;
    case CHH_SPELL_ON_COOLDOWN: {
        int k = rnd_in(MAX_SPELL_COOLDOWNS), h = spell_cooldowns[k].handle;
        if (one_in(3) || h < 100 || h >= 100 + NCH)
            c->spell_on_cooldown(spell);
        else
            ch(h - 100)->spell_on_cooldown(spell_cooldowns[k].spell);
        break;
    }
    case CHH_ADD_HP: c->add_hp(one_in(6) ? 0.0f : rnd_float(-200, 120), source, rnd_in(2), one_in(4)); break;
    case CHH_ADD_AP: c->add_ap(one_in(8) ? 0.0f : rnd_float(-200, 120)); break;
    case CHH_KILL: c->kill(rnd_in(60)); break;
    case CHH_SUMMON_RETURN_LENT_MAX_HP: c->summon_return_lent_max_hp(); break;
    case CHH_ON_DEATH: c->on_death(); break;
    case CHH_RESURRECT: c->resurrect(); break;
    case CHH_STATUS_EFFECT_ADD:
        c->status_effect_add(status, rnd_in(20000), one_in(5) ? 0x49 : one_in(5) ? -1 : spell, pick_value(), source, b1);
        break;
    case CHH_STATUS_EFFECT_ADD_FROM_ITEM:
        c->status_effect_add_from_item(status, one_in(8) ? NULL : &items[rnd_in(NITEM)], pick_value());
        break;
    case CHH_STATUS_EFFECT_CURE:
        if (c->status[st].kind == 1)                           // an item's address is no spell
            b2 = false;
        c->status_effect_cure(status, b1, b2);
        break;
    case CHH_HAS_STATUS: c->has_status(st); break;
    case CHH_STATUS_ACTIVE: c->status_active(st); break;
    case CHH_STATUS_TIME_LEFT: c->status_time_left(st); break;
    case CHH_STATUS_VALUE: c->status_value(st); break;
    case CHH_STATUS_SET_1C: c->status_set_1c(st, pick_value()); break;
    case CHH_STATUS_SET_8: c->status_set_8(st, pick_fx()); break;
    case CHH_CLEAR_ALL_EFFECTS: c->clear_all_effects(); break;
    case CHH_REFRESH_ITEM_STATUS_EFFECTS: c->refresh_item_status_effects(); break;
    case CHH_UPDATE_STATUS_EFFECTS: c->update_status_effects(); break;
    case CHH_UPDATE_REGEN_AND_STATUS: c->update_regen_and_status(); break;
    case CHH_CAN_CAST_SPELL:
        if (one_in(2)) {                                       // let more calls get to the last tests
            c->status[STATUS_SILENCE].timer.value = -1;
            spells[spell].cost = 0.0f;
        }
        c->can_cast_spell(spell);
        break;
    case CHH_PERFORM_SPELL_CAST: c->perform_spell_cast(one_in(4) ? 0x26 + rnd_in(16) : spell, b1); break;
    case CHH_PLAY_FLINCH: c->play_flinch(rnd_in(200)); break;
    case CHH_GET_HIT_BY_SPELL:
        c->get_hit_by_spell(spell, one_in(10) ? source : 100 + rnd_in(NCH), b1 ? &pos : NULL, b1 ? &orient : NULL,
                            one_in(2) ? 0 : rnd_in(10), one_in(4) ? NULL : &types[rnd_in(NTYPE)], rnd_float(-5, 60), b2);
        break;
    case CHH_SPELL_APPLY_HIT_EFFECTS: {
        spell_hit h;
        random_hit(h, spell, b1 ? &pos : NULL, b2 ? &orient : NULL);
        c->spell_apply_hit_effects(&h);
        break;
    }
    case CHH_IS_BADLY_HURT: c->is_badly_hurt(); break;
    case CHH_SKILL_ALLOWED: c->skill_allowed(skill); break;
    case CHH_GET_SKILL: c->get_skill(one_in(3) ? mods[rnd_in(16)].id : skill); break;
    case CHH_SKILL_EQUIP_MOD: c->skill_equip_mod(one_in(4) ? 2 : mods[rnd_in(16)].id); break;
    case CHH_RESIST_EQUIP_BONUS: c->resist_equip_bonus(rnd_in(7)); break;
    case CHH_GET_RESISTANCE: c->get_resistance(one_in(2) ? 3 : rnd_in(8) - 1); break;
    case CHH_EQUIP_BONUS: c->equip_bonus(rnd_in(3)); break;
    case CHH_AP_REGEN_MULT: c->ap_regen_mult(); break;
    case CHH_GET_MAX_STAT: c->get_max_stat(rnd_in(3)); break;
    case CHH_CMD_IMMORTAL: cmd_immortal(); break;
    case CHH_CMD_HEALTH: cmd_health(); break;
    case CHH_CMD_KILL_SUMMON: cmd_kill_summon(); break;
    case CHH_CMD_NO_RESIST: cmd_no_resist(); break;
    case CHH_CMD_SPELL_AP: cmd_Spell_ap(); break;
    }
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 200000;
    unsigned seed = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    int only = -1;                                             // the third argument: one function's name
    for (int f = 0; f < CHH_COUNT; f++)
        if (argc > 3 && !strcmp(argv[3], char_harm_test_name(f)))
            only = f;
    const bool trace = getenv("CH_DIFFTEST_TRACE") != NULL;    // names each case on stderr before it runs (a crash)
    rng_state = 0x9e3779b97f4a7c15ull ^ ((uint64_t)seed << 20) ^ seed;
    for (int i = 0; i < 40; i++)
        snprintf(texts[i], sizeof texts[i], "text %d", i);
    strcpy(texts[323 % 40], "%d AP");
    strcpy(texts[324 % 40], "+%.f xp");
    for (int i = 0; i < 1000; i++)
        localize_strings[i] = texts[i % 40];
    if ((uintptr_t)&items[0] >> 32) {
        printf("the test's data is above 4 GB: the 32-bit item pointers would not hold\n");
        return 2;
    }
    for (long n = 0; n < cases; n++) {
        random_world();
        int f = only >= 0 ? only : rnd_in(CHH_COUNT + 16);
        if (f >= CHH_COUNT)                                    // the large ones more often
            f = f & 1 ? CHH_GET_HIT_BY_SPELL : f & 2 ? CHH_SPELL_APPLY_HIT_EFFECTS : CHH_UPDATE_STATUS_EFFECTS;
        if (trace) {
            fprintf(stderr, "case %ld: %s\n", n, char_harm_test_name(f));
            fflush(stderr);
        }
        call(f);
    }
    unsigned long long total = 0;
    for (int f = 0; f < CHH_COUNT; f++)
        total += char_harm_test_diffs(f);
    printf("char_harm difftest: seed %u, %ld cases, %llu overflows, %llu differences\n", seed, cases, char_harm_test_overflows(), total);
    for (int f = 0; f < CHH_COUNT; f++)
        printf("  %-32s %8llu compared %8llu differences\n", char_harm_test_name(f), char_harm_test_checks(f), char_harm_test_diffs(f));
    return total || char_harm_test_overflows() ? 1 : 0;
}
