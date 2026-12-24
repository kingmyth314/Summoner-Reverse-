// The Rust port, round 11 (docs/future/rust-port.md, src/rust/notes/char_records.md, 2026-12-19): the glue of the module
// char_records (the record functions of game/living_entity.cpp: creation, names, experience, loot, models, save and
// load) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_CHAR_RECORDS. Not original code.
//
// --rust: each of the 29 public names forwards to its Rust export (src/rust/pathfinding/src/char_records/game.rs); the
// C++ bodies (cpp_*, char_records_rust.h) are linked but not called. Character::deinit, the class's one virtual, is
// defined here, so Character's vtable is emitted in this unit.
//
// --rust-check, outermost calls only:
//   - 17 functions run the Rust, then the C++, over a snapshot of what they write (the character record, the speech
//     records, the unit's tables); save_state and get_display_name give the Rust a buffer of its own;
//   - 8 functions with world calls (add_xp, the three ring functions, monster_drop_loot, the three model functions) run
//     the C++ first, for real, with every world call recorded: its arguments, its answer, the character record and the
//     rand state before and after. The Rust then runs on the state from before the call; each of its world calls is
//     compared with the record (the character and the rand state at that moment too) and answered from it, and no world
//     call is made twice. Both end states are compared, and the C++'s stays;
//   - 4 are trace-only (the C++ alone): init, deinit and load_state build and take down the object, its instance, its
//     AI, its items, lights and effects through calls no record can answer; cmd_chance_gold reads the console's parser.
#if defined(RUST_CHAR_RECORDS) && !defined(RUST_CHAR_RECORDS_RETIRED)   // --retire: the whole file is empty (round 15; src/rust/pathfinding/src/rewire/char_records.rs)

#include "engine/rust/char_records_rust.h"
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "engine/ai/ai.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/combat/combat.h"
#include "engine/effects/fx.h"
#include "engine/gamesound/gamesound.h"
#include "engine/objects/item_paging.h"
#include "engine/objects/items.h"
#include "engine/objects/objects.h"
#include "engine/spells/spells.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_hud.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/multicontainer.h"
#include "summoner/player/player.h"
#include "summoner/summoner.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/localize/localize.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/vector.h"
#include "vsdk/os/console.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/timestamp.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

static const char *const fn_names[CR_COUNT] = {
    "scale_stats_to_level", "init", "get_name", "set_name", "deinit", "add_xp", "ring_add_xp", "ring_check_summon_unlock",
    "rings_add_xp_all", "monster_drop_loot", "set_team", "set_team_mask", "set_flag_2_4", "clear_flag_2_4", "save_state",
    "save_state_size", "load_state", "is_enemy", "get_team", "say", "set_floating_text", "get_display_name", "is_main_hero",
    "apply_hero_model", "set_underwear_textures", "set_armour_alt_texture", "reset_tables", "hero_model_prefix",
    "cmd_chance_gold",
};
// 1: both sides compared; 0: trace-only (init, deinit, load_state, cmd_chance_gold).
static const unsigned char fn_checked[CR_COUNT] = {
    1, 0, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0,
};
RG_COUNTERS(CR_COUNT);
RG_MODULE(M, "char_records", CR_COUNT, fn_names, rs_char_records_counters, fn_checked);

#ifdef RUST_CHAR_RECORDS_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif

// ---- The recorder of the world calls --------------------------------------------------------------------------------

enum { CRW_OFF, CRW_RECORD, CRW_REPLAY };
static int crw_mode = CRW_OFF;
static unsigned long long crw_skipped;   // calls not compared: more world calls than the record holds

#ifdef RUST_CHAR_RECORDS_CHECK
#define CRW_MAX 256
struct crw_entry {
    const char *what;
    unsigned long long args;
    long long ret;
    repro_rand_state r0, r1;
    unsigned char before[sizeof(Character)], after[sizeof(Character)];
};
static crw_entry crw_log[CRW_MAX];
static int crw_n, crw_i;
static bool crw_full;
static Character *crw_subject;           // the character of the compared call, NULL for the ring functions
static container *crw_box;               // the container monster_drop_loot created
static rg_check *crw_check;

template <class F> static long long crw_call(const char *what, unsigned long long args, F real)
{
    if (crw_mode == CRW_OFF)
        return real();
    if (crw_mode == CRW_RECORD) {
        if (crw_n == CRW_MAX) {
            crw_full = true;
            return real();
        }
        crw_entry *e = &crw_log[crw_n++];
        e->what = what;
        e->args = args;
        if (crw_subject)
            memcpy(e->before, (const void *)crw_subject, sizeof(Character));
        repro_rand_get(&e->r0);
        crw_mode = CRW_OFF;              // what the call itself does is its own affair, and runs once
        e->ret = real();
        crw_mode = CRW_RECORD;
        repro_rand_get(&e->r1);
        if (crw_subject)
            memcpy(e->after, (const void *)crw_subject, sizeof(Character));
        return e->ret;
    }
    if (crw_i == crw_n) {
        rg_note(crw_check, " an extra %s;", what);
        return 0;
    }
    crw_entry *e = &crw_log[crw_i++];
    if (strcmp(e->what, what) || e->args != args) {
        rg_note(crw_check, " world call %d rs %s(%llx) cpp %s(%llx);", crw_i, what, args, e->what, e->args);
        if (strcmp(e->what, what))
            return 0;
    }
    repro_rand_state now;
    repro_rand_get(&now);
    if (now.holdrand != e->r0.holdrand)
        rg_note(crw_check, " rand at world call %d %s rs %08x cpp %08x;", crw_i, what, now.holdrand, e->r0.holdrand);
    if (crw_subject) {
        const unsigned char *p = (const unsigned char *)crw_subject;
        if (memcmp(p, e->before, sizeof(Character))) {
            int o = 0;
            while (p[o] == e->before[o])
                o++;
            rg_note(crw_check, " character +0x%x at world call %d %s;", o, crw_i, what);
        }
        memcpy((void *)crw_subject, e->after, sizeof(Character));
    }
    repro_rand_set(&e->r1);
    return e->ret;
}
#else
template <class F> static inline long long crw_call(const char *, unsigned long long, F real) { return real(); }
#endif

// The arguments of a world call as one number (FNV-1a over their bytes; a string by its text).
struct crw_hash {
    unsigned long long h;
    crw_hash() : h(0xcbf29ce484222325ull) {}
    crw_hash &bytes(const void *p, size_t n)
    {
        if (check_build && crw_mode != CRW_OFF)
            for (size_t i = 0; i < n; i++)
                h = (h ^ ((const unsigned char *)p)[i]) * 0x100000001b3ull;
        return *this;
    }
    crw_hash &s(const char *t) { return t ? bytes(t, strlen(t) + 1) : bytes("null", 4); }
    crw_hash &i(long long v) { return bytes(&v, sizeof v); }
    crw_hash &f(float v) { return bytes(&v, sizeof v); }
    crw_hash &v(const vector3 *p) { return bytes(p, sizeof(vector3)); }
};

void crw_mp_broadcast_xp(Character *c, int xp)
{
    crw_call("mp_broadcast_xp", crw_hash().i(xp).h, [&] { mp_broadcast_xp(c, xp); return 0ll; });
}
void crw_hud_show_message(const char *text)
{
    crw_call("hud_show_message", crw_hash().s(text).h, [&] { hud_show_message(text); return 0ll; });
}
void crw_feedback_play(int species, int event, const vector3 *pos)
{
    crw_call("feedback_play", crw_hash().i(species).i(event).v(pos).h, [&] { feedback_play(species, event, pos); return 0ll; });
}
item_obj *crw_item_obj_spawn(item_info *item, const vector3 *pos, const matrix *orient, int count, int level_item, int layer)
{
    return (item_obj *)crw_call("item_obj_spawn",
        crw_hash().i((intptr_t)item).v(pos).bytes(orient, sizeof(matrix)).i(count).i(level_item).i(layer).h,
        [&] { return (long long)(intptr_t)item_obj_spawn(item, pos, orient, count, level_item, layer); });
}
item_info *crw_item_create(int type)
{
    return (item_info *)crw_call("item_create", crw_hash().i(type).h, [&] { return (long long)(intptr_t)item_create(type); });
}
item_info *crw_item_create_by_name(const char *name)
{
    return (item_info *)crw_call("item_create_by_name", crw_hash().s(name).h,
                                 [&] { return (long long)(intptr_t)item_create_by_name(name); });
}
item_info *crw_item_create_misc_by_name(const char *name)
{
    return (item_info *)crw_call("item_create_misc_by_name", crw_hash().s(name).h,
                                 [&] { return (long long)(intptr_t)item_create_misc_by_name(name); });
}
item_info *crw_character_unequip_slot(Character *c, int slot, bool update_model)
{
    return (item_info *)crw_call("character_unequip_slot", crw_hash().i(slot).i(update_model).h,
                                 [&] { return (long long)(intptr_t)character_unequip_slot(c, slot, update_model); });
}
int crw_sound_play_3d_at(int sound, const vector3 *pos)
{
    return (int)crw_call("sound_play_3d_at", crw_hash().i(sound).v(pos).h, [&] { return (long long)sound_play_3d_at(sound, pos); });
}
container *crw_container_obj_create(const vector3 *pos, float lock)
{
    container *b = (container *)crw_call("container_obj_create", crw_hash().v(pos).f(lock).h,
                                         [&] { return (long long)(intptr_t)container_obj_create(pos, lock); });
#ifdef RUST_CHAR_RECORDS_CHECK
    if (crw_mode != CRW_OFF)
        crw_box = b;
#endif
    return b;
}
void crw_hud_set_timed_highlight(int handle)
{
    crw_call("hud_set_timed_highlight", crw_hash().i(handle).h, [&] { hud_set_timed_highlight(handle); return 0ll; });
}
void crw_container_spawn_loot(int count, item_obj **items, int handle, float lock, const vector3 *pos)
{
    crw_call("container_spawn_loot", crw_hash().bytes(items, sizeof *items * count).i(handle).f(lock).v(pos).h,
             [&] { container_spawn_loot(count, items, handle, lock, pos); return 0ll; });
}
int crw_bm_replace_file(int bm, const char *name, int path_id)
{
    return (int)crw_call("bm_replace_file", crw_hash().i(bm).s(name).i(path_id).h,
                         [&] { return (long long)bm_replace_file(bm, name, path_id); });
}
crw_savegame crw_save;
int crw_savegame::get_int(int level, const char *name)
{
    return (int)crw_call("savegame get_int", crw_hash().i(level).s(name).h,
                         [&] { return (long long)savegame_state.get_int(level, name); });
}
void crw_savegame::set_int(int level, const char *name, int value)
{
    crw_call("savegame set_int", crw_hash().i(level).s(name).i(value).h,
             [&] { savegame_state.set_int(level, name, value); return 0ll; });
}
void crw_model::reload_mesh(int lod)
{
    crw_call("reload_mesh", crw_hash().i(lod).h, [&] { real->reload_mesh(lod); return 0ll; });
}
void crw_model::replace_texture(int index, const char *file)
{
    crw_call("replace_texture", crw_hash().i(index).s(file).h, [&] { real->replace_texture(index, file); return 0ll; });
}

// [Debug] RustCharRecordsFault=N (acceptance only, default 0): a planted fault in one shim, so only the Rust side has it.
// 1: a saved timer is 1,000 ms long (save bytes); 2: a level-up gives one more HP (state trace); 3: a helmet's render mask
// is the next hero model's (pictures only).
static int cr_fault;

// ---- The shims (the Rust's calls out) -------------------------------------------------------------------------------

extern "C" {
// The character's own functions and sub-objects.
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_records_link_new(Character *c, int type) { c->link_new(type); }
void char_records_ai_init(Character *c) { c->ai.init(); }
void char_records_ai_shutdown(Character *c) { c->ai.shutdown(); }
void char_records_ai_set_18(Character *c, int style) { c->ai.set_18(style); }
int char_records_ai_save(Character *c, ubyte *out) { return c->ai.save(out); }
int char_records_ai_load(Character *c, const ubyte *in) { return c->ai.load(in); }
#endif
void char_records_combat_set_owner(Character *c) { c->combat.set_owner(c); }
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_records_fill_locomotion_anims(Character *c) { c->fill_locomotion_anims(); }
void char_records_update_locomotion_anim(Character *c) { c->update_locomotion_anim(); }
void char_records_find_foot_bones(Character *c) { c->find_foot_bones(); }
void char_records_clear_all_effects(Character *c) { c->clear_all_effects(); }
void char_records_status_set_8(Character *c, int status, int fx) { c->status_set_8(status, fx); }
bool char_records_has_status(Character *c, int status) { return c->has_status(status); }
bool char_records_is_dead_type(Character *c) { return c->is_dead_type(); }
float char_records_summon_level(Character *c) { return c->get_skill(SKILL_SUMMON); }
int char_records_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
move_info *char_records_find_move(Character *c, int category, int id) { return c->find_move(category, id); }
void char_records_obj_deinit(Character *c) { c->obj::deinit(); }
bool char_records_locally_controlled(Character *c) { return character_is_locally_controlled(c); }
#endif
// The module's own public names.
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_records_scale_stats(Character *c) { c->scale_stats_to_level(); }
void char_records_set_team(Character *c, int team) { c->set_team(team); }
void char_records_set_team_mask(Character *c, int team, unsigned int mask) { c->set_team_mask(team, mask); }
void char_records_apply_model(Character *c, int heavy) { c->apply_hero_model(heavy); }
void char_records_underwear(Character *c, int part, const char *texture) { c->set_underwear_textures(part, texture); }
void char_records_alt_texture(Character *c, bool on, bool force) { c->set_armour_alt_texture(on, force); }
void char_records_floating_text(Character *c, const char *text, float seconds, ubyte r, ubyte g, ubyte b)
{
    c->set_floating_text(text, seconds, r, g, b);
}
void char_records_ring_add_xp(const char *ring, int xp, int cap) { ring_add_xp(ring, xp, cap); }
void char_records_rings_add_xp_all(int xp, int cap) { rings_add_xp_all(xp, cap); }
void char_records_ring_check(const char *ring, int old_xp, int new_xp) { ring_check_summon_unlock(ring, old_xp, new_xp); }
#endif
// The animation instance and the model.
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
character_instance *char_records_create_instance(char_info *info, int summon) { return charinfo_create_character_instance(info, summon); }
void char_records_bounding_sphere(character_instance *ci, vector3 *centre, float *radius) { ci->get_bounding_sphere(centre, radius); }
void char_records_instance_process(character_instance *ci, float t, bool culled, int lod) { ci->process(t, culled, lod); }
float char_records_anim_length(character_instance *ci, int anim) { return ci->get_anim_length(anim); }
void char_records_start_anim(character_instance *ci, int anim, float weight, bool held, float speed) { ci->start_anim(anim, weight, held, speed); }
int char_records_mesh_tag(character_instance *ci, const char *name) { return ci->character->find_mesh_tag(name); }
void char_records_bone_transform(character_instance *ci, vector3 *pos, matrix *orient, int bone) { ci->get_bone_transform(pos, orient, bone); }
#endif
void char_records_bone_world(Character *c, int bone, matrix *orient, vector3 *pos)
{
    c->instance->get_bone_world_transform(bone, &c->orient, &c->pos, orient, pos);
}
ca_character *char_records_model(character_instance *ci) { return ci->character; }
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_records_model_release(ca_character *model) { character_release(model); }
#endif
void char_records_reload_mesh(Character *c, int heavy) { crw_instance(c->instance)->character->reload_mesh(heavy); }
void char_records_replace_texture(Character *c, int slot, const char *texture)
{
    crw_instance(c->instance)->character->replace_texture(slot, texture);
}
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_records_replace_bitmap(int bm, const char *texture) { crw_bm_replace_file(bm, texture, -1); }
int *char_records_multi_appearance(char_info *info) { return (int *)charinfo_get_multi_appearance(info); }
int char_records_bm_load(const char *name) { return bm_load(name, -1, -1); }
#endif
int char_records_hero_model_index(const char *name) { int i = hero_model_index(name); return cr_fault == 3 && i >= 0 ? (i + 1) % NUM_HERO_MODELS : i; }
// The character tables.
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int char_records_summon_skill(const char *name) { return summon_skill_from_creature_name(name); }
char_info *char_records_find_info(int index) { return characterinfo_find_multi_slot(index); }
void char_records_load_party_anims(char_info *info, int weapon_type, int summon) { characterinfo_load_party_anims(info, weapon_type, 1, summon); }
void char_records_setup_head(char_info *info, character_instance *ci) { living_entity_setup_head(info, ci); }
void char_records_unload_anims(char_info *info) { charinfo_unload_anims(info); }
void char_records_multi_slot_release(char_info *info) { multi_charinfo_slot_release(info); }
int char_records_species_is_hero(int species) { return species_is_hero(species); }
#endif
// Items.
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_records_equipment_clear(item_info **e) { equipment_clear(e); }
void char_records_equipment_free(item_info **e) { equipment_free(e); }
item_info *char_records_item_create(int type) { return crw_item_create(type); }
item_info *char_records_item_create_by_name(const char *name) { return crw_item_create_by_name(name); }
item_info *char_records_item_create_misc(const char *name) { return crw_item_create_misc_by_name(name); }
int char_records_item_type_find(const char *name) { return item_type_find(name); }
void char_records_item_free(item_info *item) { item_free(item); }
void char_records_item_page_in(int type, int slot) { item_page_in(type, slot, 0); }
void char_records_equip(item_info **a, item_info **b, Character *c, int slot, item_info *item) { character_equip_item(a, b, c, slot, item); }
item_info *char_records_unequip(Character *c, int slot) { return crw_character_unequip_slot(c, slot, 1); }
#endif
item_obj *char_records_item_spawn(item_info *item, const vector3 *pos, const matrix *orient, int n)
{
    return crw_item_obj_spawn(item, pos, orient, n, -1, -1);
}
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int char_records_item_is_gold(item_obj *it) { return it->is_gold(); }
container *char_records_container_create(const vector3 *pos, float lock) { return crw_container_obj_create(pos, lock); }
#endif
// add_item is a member call the C++ body makes directly: the C++ side has filled the container when the Rust replays.
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_records_container_add(container *b, item_obj *it)
{
    if (crw_mode != CRW_REPLAY)
        b->add_item(it);
}
item_obj *char_records_container_get(container *b, int i) { return b->get_item(i); }
#endif
void char_records_container_spawn_loot(int n, item_obj **items, int handle, float lock, const vector3 *pos)
{
    crw_container_spawn_loot(n, items, handle, lock, pos);
}
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int char_records_party_count_item(const char *name) { return party_count_item_by_name(name); }
#endif
// Lights, effects, sound, the HUD, the network.
int char_records_light_create(const vector3 *pos, float atten, float r, float g, float b)
{
    return attached_light_create_from_vfx(pos, 1.0f, atten, r, g, b);
}
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_records_light_free(int light) { attached_light_free(light); }
#endif
void char_records_attach_vfx(const char *name, int handle, int summon)
{
    set_current_mempool(summon ? &summon_mempool : &level_mempool);
    fx_attach_to_character(name, handle, -1, -1, 1, 0);
    set_current_mempool(NULL);
}
int char_records_attach_coffin(int handle) { return fx_attach_to_character(spells[0x24].misc_effect, handle, -1, -1, 1, 1); }
void char_records_sound_at(int sound, const vector3 *pos) { crw_sound_play_3d_at(sound, pos); }
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_records_feedback(int species, int event, const vector3 *pos) { crw_feedback_play(species, event, pos); }
void char_records_highlight(int handle) { crw_hud_set_timed_highlight(handle); }
#endif
void char_records_hud_string(int id) { crw_hud_show_message(localize_strings[id]); }
void char_records_hud_level_message(const char *name, int level)
{
    char msg[80];
    sprintf(msg, XSTR("%s gained level %d!", 321), name, level);
    crw_hud_show_message(msg);
}
const char *char_records_string(int id) { return localize_strings[id]; }
void char_records_mp_broadcast_xp(Character *c, int xp) { crw_mp_broadcast_xp(c, xp); }
int char_records_mp_local() { return mp_local_player ? (int)(mp_local_player->flags & 1) : -1; }
int char_records_mp_num_players() { return mp_netgame_num_players; }
int char_records_mp_difficulty() { return mp_game_difficulty; }
// The party.
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Player *char_records_player(int handle) { return player_from_handle(handle); }
void char_records_player_clear_handle(int handle) { player_clear_handle_of(handle); }
void char_records_party_remove(Player *p) { party_remove_player(p, false); }
#endif
// Experience, the save's integers, the level.
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int char_records_cheat_xp(int xp) { return exp_cheat_scale_xp(xp); }
int char_records_xp_for_level(int level) { return xp_for_level(level); }
int char_records_xp_max_level() { return xp_max_level(); }
bool char_records_xp_reached(int level, int xp) { return xp_level_reached(level, xp); }
#endif
void char_records_xp_gains(int species, short *level, float *hp, short *ap, int *points, int *cap)
{
    xp_level_up_gains(species, level, hp, ap, points, cap);
    if (cr_fault == 2)
        *hp += 1.0f;
}
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int char_records_save_get(const char *name) { return crw_save.get_int(4, name); }
void char_records_save_set(const char *name, int value) { crw_save.set_int(4, name, value); }
#endif
const char *char_records_level_script_name() { return level_script_name; }
// Text, timers, vectors, the random numbers.
int char_records_split(int *lens, int *offsets, const char *text, int width) { return gr_split_str(lens, offsets, text, width, 5, 0, -1); }
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *char_records_localize_name(const char *name) { return localize_script_name(name); }
void char_records_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
#endif
int char_records_timer_remaining(GameTimer *t) { return t->GetRemainingTime() + (cr_fault == 1 ? 1000 : 0); }
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_records_unrotate(vector3 *v, const matrix *m) { v->unrotate(*m); }
#endif
float char_records_heading(const matrix *m)
{
    float p, b, h;
    m->extract_angles(&p, &b, &h);
    return h;
}
void char_records_set_heading(matrix *m, float h) { m->set_from_angles(0.0f, 0.0f, h); }
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float char_records_frand() { return frand(); }
#endif
// The game's own debug output (the C++ side has printed when the Rust replays) and the console command's.
void char_records_print_medevan()
{
    if (crw_mode != CRW_REPLAY)
        printf("No drop for Medevan Knights\n");
}
void char_records_print_roll(int roll, int chance)
{
    if (crw_mode != CRW_REPLAY)
        printf("Rolling %d %d\n", roll, chance);
}
void char_records_print_dropping()
{
    if (crw_mode != CRW_REPLAY)
        printf("Dropping\n");
}
void char_records_print_container(container *b, item_obj *first, Character *c)
{
    if (crw_mode != CRW_REPLAY)
        printf("CONTAINER POS : (%f %f %f) (%f %f %f) (%f %f %f)\n", b->pos.x, b->pos.y, b->pos.z, first->pos.x, first->pos.y,
               first->pos.z, c->pos.x, c->pos.y, c->pos.z);
}
void char_records_print_slot(int slot, const char *name) { printf("%d %s\n", slot, name); }
#ifndef RUST_CHAR_RECORDS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void char_records_command_float() { process_command(ARG_FLOAT); }
#endif
void char_records_command_help()
{
    sprintf(string_buffer, "Usage: %s [float]\nSets %s to the specified value.\n", "chance_gold", "Chance_to_drop_gold");
    print_to_console(string_buffer, 0);
}
void char_records_command_status(float value)
{
    sprintf(string_buffer, "%s is %f\n", "chance_gold", value);
    print_to_console(string_buffer, 0);
}
} // extern "C"

// ---- The counters' report -------------------------------------------------------------------------------------------

static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static const char *report_extra()
{
    static char buf[192];
    unsigned long long d = rs_char_records_counters[CR_EV_DROPS], s = rs_char_records_counters[CR_EV_SAY_LONG];
    if (!d && !s && !crw_skipped)
        return NULL;
    snprintf(buf, sizeof buf, "; more than 16 drops %llu, speeches over 253 characters %llu, calls with a full record (not compared) %llu",
             d, s, crw_skipped);
    return buf;
}
static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", report_extra()); }

void rust_char_records_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        cr_fault = exp_ini_int("Debug", "RustCharRecordsFault", 0);
        if (cr_fault)
            exp_log("rust char_records: PLANTED FAULT %d ([Debug] RustCharRecordsFault): a test run, not a game", cr_fault);
        exp_log("rust char_records: %s", check_build
                    ? "check mode (--rust-check): 25 of living_entity.cpp's 29 record functions compared, 4 trace-only"
                    : "--rust: 29 record functions of living_entity.cpp in Rust");
        break;
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", report_extra());
        break;
    }
}
void rust_char_records_level_loaded() {}

// ---- The public names -----------------------------------------------------------------------------------------------

#define CPP(c) RG_CPP_REF(Character_cr_cpp, c)

#ifndef RUST_CHAR_RECORDS_CHECK

void Character::scale_stats_to_level() { rs_char_records_scale_stats(this); }
void Character::init(int type, int info_index, const vector3 *pos, const matrix *orient, bool, int level)
{
    rs_char_records_init(this, type, info_index, pos, orient, level);
}
char *Character::get_name() { return rs_char_records_get_name(this); }
void Character::set_name(const char *name) { rs_char_records_set_name(this, name); }
void Character::deinit() { rs_char_records_deinit(this); }
void Character::add_xp(int xp, bool quiet, bool from_net) { rs_char_records_add_xp(this, xp, quiet, from_net); }
void ring_add_xp(const char *ring, int xp, int cap) { rs_char_records_ring_add_xp(ring, xp, cap); }
void ring_check_summon_unlock(const char *ring, int old_xp, int new_xp) { rs_char_records_ring_check(ring, old_xp, new_xp); }
void rings_add_xp_all(int xp, int cap) { rs_char_records_rings_add_xp_all(xp, cap); }
void Character::monster_drop_loot() { rs_char_records_monster_drop_loot(this); }
void Character::set_team(int team) { rs_char_records_set_team(this, team); }
void Character::set_team_mask(int team, unsigned int mask) { rs_char_records_set_team_mask(this, team, mask); }
void Character::set_flag_2_4(int arg) { rs_char_records_set_flag(this, arg); }
void Character::clear_flag_2_4() { rs_char_records_clear_flag(this); }
int Character::save_state(ubyte *out) { return rs_char_records_save_state(this, out); }
int character_save_state_size() { return rs_char_records_state_size(); }
int Character::load_state(const ubyte *in) { return rs_char_records_load_state(this, in); }
bool Character::is_enemy(Character *c) { return rs_char_records_is_enemy(this, c); }
int Character::get_team() { return rs_char_records_get_team(this); }
void Character::say(const char *text, float seconds) { rs_char_records_say(this, text, seconds); }
void Character::set_floating_text(const char *text, float seconds, ubyte r, ubyte g, ubyte b)
{
    rs_char_records_set_floating_text(this, text, seconds, r, g, b);
}
void Character::get_display_name(char *buf) { rs_char_records_display_name(this, buf); }
int Character::is_main_hero() { return rs_char_records_is_main_hero(this); }
void Character::apply_hero_model(int heavy) { rs_char_records_apply_hero_model(this, heavy); }
void Character::set_underwear_textures(int part, const char *texture) { rs_char_records_set_underwear(this, part, texture); }
void Character::set_armour_alt_texture(bool on, bool force) { rs_char_records_set_alt_texture(this, on, force); }
void living_entity_reset_tables() { rs_char_records_reset_tables(); }
const char *Character::hero_model_prefix() { return (const char *)(intptr_t)rs_char_records_model_prefix(this); }
void cmd_chance_gold() { rs_char_records_cmd_chance_gold(); }

#else // RUST_CHAR_RECORDS_CHECK

static rg_snapshot snap;

static void finish(rg_check *k)
{
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}

// The Rust, then the C++, over the character record (and one more range).
template <class R, class C> static void both(int f, Character *c, void *more, size_t more_n, R rs, C cpp)
{
    rg_check k;
    rg_begin(&k, &M, f);
    rg_snap_clear(&snap);
    if (c)
        rg_snap_add(&snap, "character", c, sizeof(Character));
    if (more)
        rg_snap_add(&snap, "table", more, more_n);
    rg_snap_save(&snap);
    long long r = rs();
    rg_snap_mid(&snap);
    M.cpp[f]++;
    long long v = cpp();
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    finish(&k);
}

// The C++ first, for real and recorded, then the Rust against the record.
template <class R, class C> static void recorded(int f, Character *c, R rs, C cpp)
{
    rg_check k;
    rg_begin(&k, &M, f);
    rg_snap_clear(&snap);
    if (c) {
        rg_snap_add(&snap, "character", c, sizeof(Character));
        if (c->type == 7)
            rg_snap_add(&snap, "player", player_from_handle(c->handle), sizeof(Player));
    }
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    crw_subject = c;
    crw_check = &k;
    crw_box = NULL;
    crw_n = crw_i = 0;
    crw_full = false;
    crw_mode = CRW_RECORD;
    M.cpp[f]++;
    cpp();
    crw_mode = CRW_OFF;
    if (crw_full) {
        crw_skipped++;
        rg_end(&k);
        return;
    }
    container *box = crw_box;
    vector3 box_pos;
    if (box)
        box_pos = box->pos;
    rg_snap_mid(&snap);
    crw_mode = CRW_REPLAY;
    rs();
    crw_mode = CRW_OFF;
    if (crw_i != crw_n)
        rg_note(&k, " %d of the C++'s %d world calls (next %s);", crw_i, crw_n, crw_log[crw_i].what);
    if (box) {
        rg_ck_floats(&k, "container pos", &box->pos.x, &box_pos.x, 3);
        box->pos = box_pos;
    }
    rg_snap_compare(&snap, &k, false);
    if (k.n) {                           // the game goes on with the C++'s state
        rg_snap_copy_in(&snap, snap.first);
        repro_rand_set(&snap.rnd.first);
    }
    finish(&k);
}

void Character::scale_stats_to_level()
{
    RG_NESTED(&M, CR_SCALE_STATS, CPP(this)->cpp_scale_stats_to_level());
    both(CR_SCALE_STATS, this, NULL, 0, [&] { rs_char_records_scale_stats(this); return 0ll; },
         [&] { CPP(this)->cpp_scale_stats_to_level(); return 0ll; });
}
void Character::init(int type, int info_index, const vector3 *pos, const matrix *orient, bool unused, int level)
{
    RG_TRACE_ONLY(&M, CR_INIT, CPP(this)->cpp_init(type, info_index, pos, orient, unused, level));
}
char *Character::get_name()
{
    RG_NESTED(&M, CR_GET_NAME, CPP(this)->cpp_get_name());
    char *v = NULL;
    both(CR_GET_NAME, this, NULL, 0, [&] { return (long long)(intptr_t)rs_char_records_get_name(this); },
         [&] { v = CPP(this)->cpp_get_name(); return (long long)(intptr_t)v; });
    return v;
}
void Character::set_name(const char *name)
{
    RG_NESTED(&M, CR_SET_NAME, CPP(this)->cpp_set_name(name));
    both(CR_SET_NAME, this, NULL, 0, [&] { rs_char_records_set_name(this, name); return 0ll; },
         [&] { CPP(this)->cpp_set_name(name); return 0ll; });
}
void Character::deinit() { RG_TRACE_ONLY(&M, CR_DEINIT, CPP(this)->cpp_deinit()); }
void Character::add_xp(int xp, bool quiet, bool from_net)
{
    RG_NESTED(&M, CR_ADD_XP, CPP(this)->cpp_add_xp(xp, quiet, from_net));
    recorded(CR_ADD_XP, this, [&] { rs_char_records_add_xp(this, xp, quiet, from_net); },
             [&] { CPP(this)->cpp_add_xp(xp, quiet, from_net); });
}
void ring_add_xp(const char *ring, int xp, int cap)
{
    RG_NESTED(&M, CR_RING_ADD_XP, cpp_ring_add_xp(ring, xp, cap));
    recorded(CR_RING_ADD_XP, NULL, [&] { rs_char_records_ring_add_xp(ring, xp, cap); }, [&] { cpp_ring_add_xp(ring, xp, cap); });
}
void ring_check_summon_unlock(const char *ring, int old_xp, int new_xp)
{
    RG_NESTED(&M, CR_RING_CHECK, cpp_ring_check_summon_unlock(ring, old_xp, new_xp));
    recorded(CR_RING_CHECK, NULL, [&] { rs_char_records_ring_check(ring, old_xp, new_xp); },
             [&] { cpp_ring_check_summon_unlock(ring, old_xp, new_xp); });
}
void rings_add_xp_all(int xp, int cap)
{
    RG_NESTED(&M, CR_RINGS_ALL, cpp_rings_add_xp_all(xp, cap));
    recorded(CR_RINGS_ALL, NULL, [&] { rs_char_records_rings_add_xp_all(xp, cap); }, [&] { cpp_rings_add_xp_all(xp, cap); });
}
void Character::monster_drop_loot()
{
    RG_NESTED(&M, CR_DROP_LOOT, CPP(this)->cpp_monster_drop_loot());
    recorded(CR_DROP_LOOT, this, [&] { rs_char_records_monster_drop_loot(this); }, [&] { CPP(this)->cpp_monster_drop_loot(); });
}
void Character::set_team(int team)
{
    RG_NESTED(&M, CR_SET_TEAM, CPP(this)->cpp_set_team(team));
    both(CR_SET_TEAM, this, NULL, 0, [&] { rs_char_records_set_team(this, team); return 0ll; },
         [&] { CPP(this)->cpp_set_team(team); return 0ll; });
}
void Character::set_team_mask(int team, unsigned int mask)
{
    RG_NESTED(&M, CR_SET_TEAM_MASK, CPP(this)->cpp_set_team_mask(team, mask));
    both(CR_SET_TEAM_MASK, this, NULL, 0, [&] { rs_char_records_set_team_mask(this, team, mask); return 0ll; },
         [&] { CPP(this)->cpp_set_team_mask(team, mask); return 0ll; });
}
void Character::set_flag_2_4(int arg)
{
    RG_NESTED(&M, CR_SET_FLAG, CPP(this)->cpp_set_flag_2_4(arg));
    both(CR_SET_FLAG, this, NULL, 0, [&] { rs_char_records_set_flag(this, arg); return 0ll; },
         [&] { CPP(this)->cpp_set_flag_2_4(arg); return 0ll; });
}
void Character::clear_flag_2_4()
{
    RG_NESTED(&M, CR_CLEAR_FLAG, CPP(this)->cpp_clear_flag_2_4());
    both(CR_CLEAR_FLAG, this, NULL, 0, [&] { rs_char_records_clear_flag(this); return 0ll; },
         [&] { CPP(this)->cpp_clear_flag_2_4(); return 0ll; });
}
int Character::save_state(ubyte *out)
{
    RG_NESTED(&M, CR_SAVE_STATE, CPP(this)->cpp_save_state(out));
    static ubyte mine[1024];             // a record is at most 0x17c bytes
    int v = 0, r = 0;
    memset(mine, 0xcd, sizeof mine);
    rg_check k;
    rg_begin(&k, &M, CR_SAVE_STATE);
    rg_snap_clear(&snap);
    rg_snap_add(&snap, "character", this, sizeof(Character));
    rg_snap_save(&snap);
    r = rs_char_records_save_state(this, mine);
    rg_snap_mid(&snap);
    M.cpp[CR_SAVE_STATE]++;
    v = CPP(this)->cpp_save_state(out);
    rg_ck_i(&k, "length", r, v);
    for (int i = 0; i < v && i < r; i++)
        if (mine[i] != out[i]) {
            rg_note(&k, " byte 0x%x rs %02x cpp %02x;", i, mine[i], out[i]);
            break;
        }
    rg_snap_compare(&snap, &k, true);
    finish(&k);
    return v;
}
int character_save_state_size()
{
    RG_NESTED(&M, CR_STATE_SIZE, cpp_character_save_state_size());
    int v = 0;
    both(CR_STATE_SIZE, NULL, NULL, 0, [&] { return (long long)rs_char_records_state_size(); },
         [&] { v = cpp_character_save_state_size(); return (long long)v; });
    return v;
}
int Character::load_state(const ubyte *in) { RG_TRACE_ONLY(&M, CR_LOAD_STATE, CPP(this)->cpp_load_state(in)); }
bool Character::is_enemy(Character *c)
{
    RG_NESTED(&M, CR_IS_ENEMY, CPP(this)->cpp_is_enemy(c));
    bool v = false;
    both(CR_IS_ENEMY, NULL, NULL, 0, [&] { return (long long)rs_char_records_is_enemy(this, c); },
         [&] { v = CPP(this)->cpp_is_enemy(c); return (long long)v; });
    return v;
}
int Character::get_team()
{
    RG_NESTED(&M, CR_GET_TEAM, CPP(this)->cpp_get_team());
    int v = 0;
    both(CR_GET_TEAM, NULL, NULL, 0, [&] { return (long long)rs_char_records_get_team(this); },
         [&] { v = CPP(this)->cpp_get_team(); return (long long)v; });
    return v;
}
void Character::say(const char *text, float seconds)
{
    RG_NESTED(&M, CR_SAY, CPP(this)->cpp_say(text, seconds));
    both(CR_SAY, this, character_speech, sizeof character_speech, [&] { rs_char_records_say(this, text, seconds); return 0ll; },
         [&] { CPP(this)->cpp_say(text, seconds); return 0ll; });
}
void Character::set_floating_text(const char *text, float seconds, ubyte r, ubyte g, ubyte b)
{
    RG_NESTED(&M, CR_FLOATING_TEXT, CPP(this)->cpp_set_floating_text(text, seconds, r, g, b));
    both(CR_FLOATING_TEXT, this, NULL, 0, [&] { rs_char_records_set_floating_text(this, text, seconds, r, g, b); return 0ll; },
         [&] { CPP(this)->cpp_set_floating_text(text, seconds, r, g, b); return 0ll; });
}
void Character::get_display_name(char *buf)
{
    RG_NESTED(&M, CR_DISPLAY_NAME, CPP(this)->cpp_get_display_name(buf));
    static char mine[512];
    mine[0] = 0;
    rg_check k;
    rg_begin(&k, &M, CR_DISPLAY_NAME);
    rs_char_records_display_name(this, mine);
    M.cpp[CR_DISPLAY_NAME]++;
    CPP(this)->cpp_get_display_name(buf);
    if (strcmp(mine, buf))
        rg_note(&k, " rs \"%.60s\" cpp \"%.60s\";", mine, buf);
    finish(&k);
}
int Character::is_main_hero()
{
    RG_NESTED(&M, CR_IS_MAIN_HERO, CPP(this)->cpp_is_main_hero());
    int v = 0;
    both(CR_IS_MAIN_HERO, NULL, NULL, 0, [&] { return (long long)rs_char_records_is_main_hero(this); },
         [&] { v = CPP(this)->cpp_is_main_hero(); return (long long)v; });
    return v;
}
void Character::apply_hero_model(int heavy)
{
    RG_NESTED(&M, CR_APPLY_MODEL, CPP(this)->cpp_apply_hero_model(heavy));
    recorded(CR_APPLY_MODEL, this, [&] { rs_char_records_apply_hero_model(this, heavy); },
             [&] { CPP(this)->cpp_apply_hero_model(heavy); });
}
void Character::set_underwear_textures(int part, const char *texture)
{
    RG_NESTED(&M, CR_UNDERWEAR, CPP(this)->cpp_set_underwear_textures(part, texture));
    recorded(CR_UNDERWEAR, this, [&] { rs_char_records_set_underwear(this, part, texture); },
             [&] { CPP(this)->cpp_set_underwear_textures(part, texture); });
}
void Character::set_armour_alt_texture(bool on, bool force)
{
    RG_NESTED(&M, CR_ALT_TEXTURE, CPP(this)->cpp_set_armour_alt_texture(on, force));
    recorded(CR_ALT_TEXTURE, this, [&] { rs_char_records_set_alt_texture(this, on, force); },
             [&] { CPP(this)->cpp_set_armour_alt_texture(on, force); });
}
void living_entity_reset_tables()
{
    RG_NESTED(&M, CR_RESET_TABLES, cpp_living_entity_reset_tables());
    rg_check k;
    rg_begin(&k, &M, CR_RESET_TABLES);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, move_fades);
    RG_SNAP_VAR(&snap, character_speech);
    RG_SNAP_VAR(&snap, spell_cooldowns);
    RG_SNAP_VAR(&snap, spell_global_timers);
    rg_snap_save(&snap);
    rs_char_records_reset_tables();
    rg_snap_mid(&snap);
    M.cpp[CR_RESET_TABLES]++;
    cpp_living_entity_reset_tables();
    rg_snap_compare(&snap, &k, true);
    finish(&k);
}
const char *Character::hero_model_prefix()
{
    RG_NESTED(&M, CR_MODEL_PREFIX, CPP(this)->cpp_hero_model_prefix());
    const char *v = NULL;
    both(CR_MODEL_PREFIX, NULL, NULL, 0, [&] { return (long long)rs_char_records_model_prefix(this); },
         [&] { v = CPP(this)->cpp_hero_model_prefix(); return (long long)(intptr_t)v; });
    return v;
}
void cmd_chance_gold() { RG_TRACE_ONLY(&M, CR_CMD_CHANCE_GOLD, cpp_cmd_chance_gold()); }

#endif // RUST_CHAR_RECORDS_CHECK
#endif // RUST_CHAR_RECORDS

// Character::deinit is where clang emits Character's virtual table; when object_life is retired too, the table is Rust's (rewire/object_life).
#if defined(RUST_CHAR_RECORDS_RETIRED) && !defined(RUST_OBJECT_LIFE_RETIRED)
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
extern "C" void rs_char_records_deinit(Character *c);
void Character::deinit() { rs_char_records_deinit(this); }
#endif
