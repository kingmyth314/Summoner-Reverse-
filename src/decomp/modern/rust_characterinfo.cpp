// The Rust port, round 5 (docs/future/rust-port.md, src/rust/notes/characterinfo.md, 2026-12-15): the glue of the module
// characterinfo (game/characterinfo.cpp, the round's shared-data module) for tools/link-build.mjs --rust / --rust-check.
// Empty without RUST_CHARACTERINFO. Not original code.
//
// Rust owns char_infos, num_char_infos, move_infos, move_info_free_list, multi_charinfo_slots, charinfo_cast_spells and
// charinfo_cast_spells_used (src/rust/notes/characterinfo-design.md): one instance, the Rust statics, which every C++
// unit and both sides of a comparison use. The first frame logs the layout check (`rust characterinfo: layout ...`).
//
// --rust (RUST_CHARACTERINFO): each of the 65 ported public names forwards to the Rust export
// rs_characterinfo_<name> (src/rust/pathfinding/src/characterinfo.rs); the C++ bodies, renamed cpp_<name> in the unit,
// are linked but not called. characterinfo_parse_table keeps its frame here (the File and TextFile locals, whose
// destructors close the file) around the Rust body. The Rust's call counters are logged every 5 s and at exit
// ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_CHARACTERINFO_CHECK as well):
//   - the 27 trace-only functions run the C++ only: the parse helpers (they advance the TextFile and add to the
//     string pool), the load of the party (pools, the parse of every table), the anim loaders and unloaders
//     (skeletons, sounds, pools, the character instances, the level buffers, the stat screen anim), the level unload, the chain functions that write savegame values
//     or show messages (chain_config_get may reset the defaults), and the two console toggles.
//   - the 38 compared functions run both sides, the Rust first; only the outermost entry compares (the depth guard
//     sends nested calls straight to the C++ body, counted as C++ calls). Snapshots: the move record for
//     move_skip_on_level and move_info_free, the free list head for characterinfo_add_move, all of move_infos for the
//     town remap, char_infos and the multiplayer slots for the anim-class markers, the slots for the slot functions,
//     summon_mempool.offset for charinfo_select_mempool, default_chain for character_cycle_default_chain. The rest
//     only read (callees included: savegame get_int / get_flag, party_count_item_by_name, localize_string_or_invalid).
//     charinfo_collect_moves writes the Rust's list into a scratch array and compares it entry by entry.
//   - characterinfo_parse_table runs the C++ first (the real parse), then the Rust on a second TextFile over the
//     restored tables (char_infos, num_char_infos, move_infos, the free list); the string pool, the sound table and
//     the path table give the same answers on the second parse (AddUnique, snd_get_handle, file_add_path return the
//     existing entry), so the Rust's tables must equal the C++'s byte for byte. The C++'s state stays.
#if defined(RUST_CHARACTERINFO) && !defined(RUST_CHARACTERINFO_RETIRED)   // --retire: the whole file is empty (round 15; src/rust/pathfinding/src/rewire/characterinfo.rs)

#include <string.h>
#include <stdio.h>
#include <stdint.h>
#include <new>
#include "engine/characterinfo/characterinfo.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/items.h"
#include "engine/ai/boss_ai.h"
#include "engine/gamesound/gamesound.h"
#include "engine/spells/spells.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/os/console.h"
#include "vsdk/parse/parse.h"
#include "vsdk/vfile/file.h"
#include "vsdk/localize/localize.h"
#include "vsdk/snd/snd.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/geom/effect_mem.h"
#include "summoner/summoner.h"
#include "summoner/level_info.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "engine/rust/characterinfo_rust.h"
#define RG_SNAP_BYTES (700 * 1024)   // char_infos 296,960 + move_infos 338,000 + the slots 4,768 (the parse's snapshot)
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// The original __FILE__ of the unit (literal 0x5987bc), for the Rust's error reports.
#define CHARACTERINFO_CPP "D:\\projects\\Summoner\\pccode\\Engine\\characterinfo\\characterinfo.cpp"

enum {
    F_MOVE_SKIP_ON_LEVEL = 0,
    F_LOAD_PARTY = 1,
    F_PARSE_TABLE = 2,
    F_ADD_MOVE = 3,
    F_MOVE_INFO_FREE = 4,
    F_SOUND_REF_PARSE = 5,
    F_PARSE_NAME = 6,
    F_PARSE_RESISTANCES = 7,
    F_SETUP_HEAD = 8,
    F_FIND_BY_NAME = 9,
    F_FIND_BY_SPECIES = 10,
    F_SUMMON_FIND_CHARINFO = 11,
    F_SUMMON_CREATURE_NAME = 12,
    F_FIND_MOVE_ANY = 13,
    F_FIND_MOVE = 14,
    F_FIND_MOVE_ALT = 15,
    F_COLLECT_MOVES = 16,
    F_MULTI_SLOT = 17,
    F_TRIGGER_TIME = 18,
    F_SKILL_IS_SUMMON = 19,
    F_CAN_USE_SUMMON = 20,
    F_SKILL_HAS_FLAG8 = 21,
    F_COMBAT_SPECIAL = 22,
    F_LOAD_MOVE_ANIM = 23,
    F_REMAP_TOWN_MOVES = 24,
    F_STR_HASH = 25,
    F_MARK_LOADED = 26,
    F_REINIT_ANIMS = 27,
    F_FREE_MOVES = 28,
    F_MARK_UNLOADED = 29,
    F_UNLOAD_ANIMS = 30,
    F_PAGE_IN_SOUNDS = 31,
    F_OFFENSE_POINT_NAME = 32,
    F_LEVEL_UNLOAD = 33,
    F_RESIST_MULT = 34,
    F_SKILL_FROM_CREATURE = 35,
    F_SKILL_BY_DISPLAY_NAME = 36,
    F_FIND_ANIM = 37,
    F_SELECT_MEMPOOL = 38,
    F_CHAIN_CONFIG_SET = 39,
    F_CHAIN_CONFIG_GET = 40,
    F_CHAIN_POINTS_SET = 41,
    F_CHAIN_POINTS_GET = 42,
    F_CHAIN_RESET_DEFAULTS = 43,
    F_SET_CHAIN_SKILL = 44,
    F_GET_CHAIN_SKILL = 45,
    F_CYCLE_DEFAULT_CHAIN = 46,
    F_LEARN_CHAIN_SKILL = 47,
    F_COUNT_UNLOCKED = 48,
    F_GET_UNLOCKED = 49,
    F_CONFIG_FIND_SKILL = 50,
    F_SKILL_GET_POINTS = 51,
    F_SKILL_SET_POINTS = 52,
    F_SPECIES_IS_HERO = 53,
    F_FIND_MULTI_SLOT = 54,
    F_SLOT_RELEASE = 55,
    F_SLOTS_CLEAR = 56,
    F_MULTI_APPEARANCE = 57,
    F_CMD_ALL_SUMMONS = 58,
    F_CMD_QUICK_COMBO = 59,
    F_LOAD_PARTY_ANIMS = 60,
    F_LEVEL_LOAD_PRELOAD = 61,
    F_ALLOC_LEVEL_BUFFERS = 62,
    F_STATSCREEN_LOAD = 63,
    F_STATSCREEN_UNLOAD = 64,
    F_FUNCS = 65
};
static_assert(F_FUNCS == RS_CHARACTERINFO_FUNCS, "rust_characterinfo: the Rust counters follow this order");
static const char *const fn_names[F_FUNCS] = {
    "move_skip_on_level",
    "characterinfo_load_party",
    "characterinfo_parse_table",
    "characterinfo_add_move",
    "move_info_free",
    "sound_ref_parse",
    "characterinfo_parse_name",
    "characterinfo_parse_resistances",
    "living_entity_setup_head",
    "charinfo_find_by_name",
    "charinfo_find_by_species",
    "summon_find_charinfo",
    "summon_skill_creature_name",
    "charinfo_find_move_any",
    "charinfo_find_move",
    "charinfo_find_move_alt",
    "charinfo_collect_moves",
    "multi_charinfo_slot",
    "move_get_trigger_time",
    "skill_is_summon",
    "character_can_use_summon",
    "skill_has_flag8",
    "skill_is_combat_special",
    "charinfo_load_move_anim",
    "charinfo_remap_town_moves",
    "str_hash_nocase_rol6",
    "charinfo_mark_anims_loaded",
    "character_reinit_anims",
    "charinfo_free_moves",
    "charinfo_mark_anims_unloaded",
    "charinfo_unload_anims",
    "charinfo_page_in_sounds",
    "offense_point_name",
    "characterinfo_level_unload",
    "resistance_level_damage_mult",
    "summon_skill_from_creature_name",
    "skill_find_by_display_name",
    "charinfo_find_anim",
    "charinfo_select_mempool",
    "chain_config_set",
    "chain_config_get",
    "chain_points_set",
    "chain_points_get",
    "chain_config_reset_defaults",
    "character_set_chain_skill",
    "character_get_chain_skill",
    "character_cycle_default_chain",
    "character_learn_chain_skill",
    "chain_count_unlocked_skills",
    "chain_get_unlocked_skill",
    "chain_config_find_skill",
    "chain_skill_get_points",
    "chain_skill_set_points",
    "species_is_hero",
    "characterinfo_find_multi_slot",
    "multi_charinfo_slot_release",
    "multi_charinfo_slots_clear",
    "charinfo_get_multi_appearance",
    "cmd_All_summons",
    "cmd_Quick_combo",
    "characterinfo_load_party_anims",
    "level_load_preload",
    "characterinfo_alloc_level_buffers",
    "statscreen_load_anim",
    "statscreen_unload_anim",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_FUNCS] = {
    1, 0, 1, 1, 1, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 0, 0, 1, 0, 0, 1, 0, 1, 1, 1, 1, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 1, 0, 1, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0,
};

// ---- The data the shims and the layout check name ---------------------------------------------------------------------

// The unit's pool buffers (characterinfo.cpp .bss; not in the header).
extern char joseph_char_buffer[POOL64(0x2a800)], jekhar_char_buffer[POOL64(0x2a800)];
extern char flece_char_buffer[POOL64(0x2f800)], rosalind_char_buffer[POOL64(0x2f800)];
extern char joseph_model_buffer[POOL64(0x38400)], jekhar_model_buffer[POOL64(0x49c00)];
extern char flece_model_buffer[POOL64(0x4d800)], rosalind_model_buffer[POOL64(0x37000)];
extern char player_instance_buffer[POOL64(0xa000)];
extern bool charinfo_party_loaded;

// The nine pools characterinfo_load_party copies onto their buffers, in its order (the Rust walks it; [8] is the
// player instance pool, which characterinfo_level_unload copies too).
struct rs_characterinfo_party_pool {
    Mempool *pool;
    char *buffer;
    int size;
    const char *name;
};
extern "C" const rs_characterinfo_party_pool rs_characterinfo_party_pools[9] = {
    { &joseph_char_mempool, joseph_char_buffer, sizeof(joseph_char_buffer), "Joseph char" },
    { &jekhar_char_mempool, jekhar_char_buffer, sizeof(jekhar_char_buffer), "Jekhar char" },
    { &flece_char_mempool, flece_char_buffer, sizeof(flece_char_buffer), "Flece char" },
    { &rosalind_char_mempool, rosalind_char_buffer, sizeof(rosalind_char_buffer), "Rosalind char" },
    { &joseph_model_mempool, joseph_model_buffer, sizeof(joseph_model_buffer), "Joseph model" },
    { &jekhar_model_mempool, jekhar_model_buffer, sizeof(jekhar_model_buffer), "Jekhar model" },
    { &flece_model_mempool, flece_model_buffer, sizeof(flece_model_buffer), "Flece model" },
    { &rosalind_model_mempool, rosalind_model_buffer, sizeof(rosalind_model_buffer), "Rosalind model" },
    { &player_instance_mempool, player_instance_buffer, sizeof(player_instance_buffer), "Player instance" },
};

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
void rs_characterinfo_cb_error(int line, const char *msg)
{
    for (;;)
        DebugError(CHARACTERINFO_CPP, line, msg);
}
const char *rs_characterinfo_cb_level_filename() { return level_filename; }
const char *rs_characterinfo_cb_level_script_name() { return level_script_name; }
#ifndef RUST_CHARACTERINFO_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_characterinfo_cb_species_is_boss(int species) { return species_is_boss(species); }
float rs_characterinfo_cb_frand() { return frand(); }
const char *rs_characterinfo_cb_localize_or_invalid(char **slot) { return localize_string_or_invalid(slot); }
int rs_characterinfo_cb_party_count_item(const char *name) { return party_count_item_by_name(name); }
int rs_characterinfo_cb_savegame_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }
int rs_characterinfo_cb_savegame_get_int(int level, const char *name) { return savegame_state.get_int(level, name); }
void rs_characterinfo_cb_savegame_set_int(int level, const char *name, int value) { savegame_state.set_int(level, name, value); }
Character *rs_characterinfo_cb_living_from_handle(int handle) { return living_from_handle(handle); }
void rs_characterinfo_cb_hud_show_message(const char *text) { hud_show_message(text); }
void rs_characterinfo_cb_add_ap(Character *c, float ap) { c->add_ap(ap); }
void rs_characterinfo_cb_get_display_name(Character *c, char *out) { c->get_display_name(out); }
#endif
void rs_characterinfo_cb_message_box(const char *title, const char *text, char **buttons)
{
    ui_message_box_show(title, text, -1, -1, 1, buttons, NULL, 1);
}
#ifndef RUST_CHARACTERINFO_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_characterinfo_cb_tf_open(TextFile *tf, const char *name) { return tf->Open(name, PATH_ANY); }
void rs_characterinfo_cb_tf_close(TextFile *tf) { tf->Close(); }
void rs_characterinfo_cb_tf_expect(TextFile *tf, const char *s) { tf->Expect(s); }
bool rs_characterinfo_cb_tf_accept(TextFile *tf, const char *s) { return tf->Accept(s); }
bool rs_characterinfo_cb_tf_peek(TextFile *tf, const char *s) { return tf->Peek(s); }
unsigned int rs_characterinfo_cb_tf_checksum(TextFile *tf) { return tf->Checksum(); }
int rs_characterinfo_cb_tf_parse_type_string(TextFile *tf, const char **names, int n) { return tf->ParseTypeString(names, n); }
int rs_characterinfo_cb_tf_parse_int(TextFile *tf) { return tf->ParseInt(); }
float rs_characterinfo_cb_tf_parse_float(TextFile *tf) { return tf->ParseFloat(); }
#endif
void rs_characterinfo_cb_tf_parse_string(TextFile *tf, char *buf, int size) { tf->ParseString(buf, size, '"', '"'); }
void rs_characterinfo_cb_tf_read_line(TextFile *tf, char *buf, int size) { tf->ReadLine(buf, size); }
void rs_characterinfo_cb_tf_parse_float_list(TextFile *tf, float *out, int n) { tf->ParseFloatList(out, n); }
#ifndef RUST_CHARACTERINFO_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *rs_characterinfo_cb_pool_add_unique_quoted(TextFile *tf) { return charinfo_string_pool.AddUniqueQuoted(tf); }
const char *rs_characterinfo_cb_pool_add_unique(const char *s) { return charinfo_string_pool.AddUnique(s); }
bool rs_characterinfo_cb_is_blank(const char *s) { return is_blank(s); }
int rs_characterinfo_cb_item_type_find(const char *name) { return item_type_find(name); }
int rs_characterinfo_cb_spell_find_by_name(const char *name) { return spell_find_by_name(name); }
int rs_characterinfo_cb_spell_find_by_cast_id(int id) { return spell_find_by_cast_id(id); }
#endif
int rs_characterinfo_cb_snd_get_handle(const char *name, float a, float b, float c) { return snd_get_handle(name, a, b, c, 0, false); }
#ifndef RUST_CHARACTERINFO_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_characterinfo_cb_file_add_path(const char *path, const char *ext) { return file_add_path(path, ext); }
void *rs_characterinfo_cb_alt_textures_find(const char *name, int *count) { return alt_textures_find(name, count); }
void *rs_characterinfo_cb_alt_textures_find_entry(const char *base, const char *name) { return alt_textures_find_entry(base, name); }
void rs_characterinfo_cb_mempool_copy(Mempool *pool, char *buf, int size, const char *name) { pool->Copy(buf, size, name); }
ca_character *rs_characterinfo_cb_ca_find_character(const char *name) { return ca_find_character(name); }
#endif
int rs_characterinfo_cb_ca_add_skeleton(ca_character *ca, const char *file, const char *name, bool is_state, int folder)
{
    return ca->add_skeleton(file, name, is_state, folder, true, false);
}
#ifndef RUST_CHARACTERINFO_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_characterinfo_cb_ca_add_skeleton_trigger(ca_character *ca, int anim, const char *name, float frame)
{
    ca->add_skeleton_trigger(anim, name, frame);
}
void rs_characterinfo_cb_ca_free_skeletons(ca_character *ca) { ca->free_skeletons(); }
void rs_characterinfo_cb_ca_unlock_skeleton_count(ca_character *ca) { ca->unlock_skeleton_count(); }
int rs_characterinfo_cb_ca_find_mesh_tag(ca_character *ca, const char *name) { return ca->find_mesh_tag(name); }
#endif
// living_entity_setup_head's transform: the bone's world position for an instance at the origin with the identity
// orientation, and its length (the unit's own statements, kept in C++: vector3 / matrix constructors).
float rs_characterinfo_cb_head_height(character_instance *ci, int tag)
{
    vector3 pos(0.0f, 0.0f, 0.0f);
    matrix orient(vector3(1.0f, 0.0f, 0.0f), vector3(0.0f, 1.0f, 0.0f), vector3(0.0f, 0.0f, 1.0f));
    matrix out_orient;
    vector3 out_pos;
    ci->get_bone_world_transform(tag, &orient, &pos, &out_orient, &out_pos);
    return out_pos.len();
}
#ifndef RUST_CHARACTERINFO_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_characterinfo_cb_sound_ref_load(sound_ref *r) { sound_ref_load(r, false); }
void rs_characterinfo_cb_snd_load(int handle) { snd_load(handle, 0); }
void rs_characterinfo_cb_character_release_all() { character_release_all(); }
#endif
void rs_characterinfo_cb_reinit_instance(Character *c)
{
    c->instance->reset_anims(true);
    c->fill_locomotion_anims();
    c->instance->clear_state_anims();
    c->instance->clear_action_anims();
}
#ifndef RUST_CHARACTERINFO_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_characterinfo_cb_process_command(int types) { process_command(types); }
void rs_characterinfo_cb_print_to_console(const char *text) { print_to_console(text, 0); }
#endif
char_info *rs_characterinfo_cb_parse_table(const char *filename) { return characterinfo_parse_table(filename); }
#ifndef RUST_CHARACTERINFO_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_characterinfo_cb_set_current_mempool(Mempool *pool) { set_current_mempool(pool); }
void rs_characterinfo_cb_ca_load_preload_index(const char *name) { ca_load_preload_index(name); }
void rs_characterinfo_cb_vfx_preload(const char *name) { vfx_preload(name, NULL); }
void rs_characterinfo_cb_reset_anims(Character *c) { c->instance->reset_anims(true); }
void *rs_characterinfo_cb_operator_new(unsigned long long size) { return operator new(size); }
character_instance *rs_characterinfo_cb_create_character_instance(char_info *info, int summon)
{
    return charinfo_create_character_instance(info, summon);
}
void rs_characterinfo_cb_apply_hero_model(Character *c, int heavy) { c->apply_hero_model(heavy); }
#endif
bool rs_characterinfo_cb_heavy_armour(Character *c) { return c->equipment[7] && c->equipment[7]->type->slot == 8; }
int rs_characterinfo_cb_weapon_class(Character *c) { return c->equipment[5] ? c->equipment[5]->type->weapon_class : 0; }
#ifndef RUST_CHARACTERINFO_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_characterinfo_cb_rewind_anim(Character *c, int anim) { c->instance->rewind_anim(anim); }
void rs_characterinfo_cb_ca_free_skeleton(ca_character *ca, int anim) { ca->free_skeleton(anim); }
#endif
}

// ---- The counters and the report ------------------------------------------------------------------------------------

RG_COUNTERS(F_FUNCS);
RG_MODULE(M, "characterinfo", F_FUNCS, fn_names, rs_characterinfo_counters, fn_checked);
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_CHARACTERINFO_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif

// The event counters after the functions (characterinfo.rs E_*): the original's unchecked indexes.
static void report_extra(char *buf, size_t n)
{
    const unsigned long long *e = rs_characterinfo_counters + F_FUNCS;
    snprintf(buf, n, "; events: char_infos full %llu, no hero record %llu, default weapons past 2 %llu, triggers past 3 "
             "%llu, unknown $Skill %llu, cast spells past 250 %llu, short preload hash %llu", e[0], e[1], e[2], e[3], e[4], e[5],
             e[6]);
}
static void report_at_exit()
{
    char extra[256];
    report_extra(extra, sizeof extra);
    rg_report(&M, &report_fmt, check_build, "at exit", extra);
}
// The layout of the Rust-owned data against the C++ declarations (characterinfo-design.md, section 4).
static void layout_check()
{
    const long long *r = rs_characterinfo_layout;
    bool ok = r[0] == (long long)sizeof(char_infos) && r[1] == (long long)sizeof(move_infos)
              && r[2] == (long long)sizeof(multi_charinfo_slots) && r[3] == (long long)sizeof(charinfo_cast_spells)
              && r[4] == (long long)sizeof(char_info) && r[5] == (long long)sizeof(move_info)
              && r[6] == (long long)sizeof(multi_charinfo_slot_t) && r[7] == (long long)offsetof(char_info, flags)
              && r[8] == (long long)offsetof(move_info, next) && r[9] == (long long)offsetof(multi_charinfo_slot_t, info)
              && ((uintptr_t)char_infos & 15) == 0 && ((uintptr_t)move_infos & 15) == 0
              && ((uintptr_t)multi_charinfo_slots & 15) == 0 && ((uintptr_t)charinfo_cast_spells & 15) == 0;
    exp_log("rust characterinfo: layout %s: Rust char_infos %lld move_infos %lld slots %lld cast spells %lld (records %lld "
            "/ %lld / %lld); C++ %zu / %zu / %zu / %zu (%zu / %zu / %zu); char_infos at %p, move_infos at %p, %d records",
            ok ? "same" : "differs", r[0], r[1], r[2], r[3], r[4], r[5], r[6], sizeof(char_infos), sizeof(move_infos),
            sizeof(multi_charinfo_slots), sizeof(charinfo_cast_spells), sizeof(char_info), sizeof(move_info),
            sizeof(multi_charinfo_slot_t), (void *)char_infos, (void *)move_infos, num_char_infos);
}
void rust_characterinfo_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1: {
        int k = 0;
        for (int f = 0; f < F_FUNCS; f++)
            k += fn_checked[f];
        if (check_build)
            exp_log("rust characterinfo: check mode (--rust-check): one instance of the Rust-owned tables; %d functions "
                    "compared (characterinfo_parse_table C++ first, the others Rust first; the C++ result is used), %d "
                    "trace-only", k, F_FUNCS - k);
        else
            exp_log("rust characterinfo: --rust: the %d ported functions of characterinfo.cpp run in Rust; Rust owns "
                    "char_infos, the moves, the multiplayer slots and the cast-spell list", F_FUNCS);
        layout_check();
        break;
    }
    case 2: {
        char extra[256];
        report_extra(extra, sizeof extra);
        rg_report(&M, &report_fmt, check_build, "5 s", extra);
        break;
    }
    }
}
void rust_characterinfo_level_loaded() {}

// ---- The public names ---------------------------------------------------------------------------------------------------

#ifndef RUST_CHARACTERINFO_CHECK
#define CI_PURE(F, T, CK, RS, CPP) return RS
#define CI_SNAP(F, T, CK, ADD, RS, CPP) return RS
#define CI_SNAPV(F, ADD, RS, CPP) RS
#define CI_TRACE(F, RS, CPP) return RS

char_info *characterinfo_parse_table(const char *filename)
{
    File f;
    TextFile tf;
    return rs_characterinfo_characterinfo_parse_table(&tf, filename);
}
int charinfo_collect_moves(move_info **out, int max, char_info *info, int category, int exclude, int anim_class)
{
    return rs_characterinfo_charinfo_collect_moves(out, max, info, category, exclude, anim_class);
}

#else // RUST_CHARACTERINFO_CHECK

static rg_snapshot snap;
#define SNAP_RECORDS                                                                                                   \
    rg_snap_add(&snap, "char_infos", char_infos, sizeof(char_infos));                                                 \
    rg_snap_add(&snap, "multi_charinfo_slots", multi_charinfo_slots, sizeof(multi_charinfo_slots))
#define LOG_DIFF(k)                                                                                                    \
    if (rg_end(&k))                                                                                                    \
    rg_log_diff(&k, "compared calls):%s", k.why)
// Rust first; the result compared; no state written.
#define CI_PURE(F, T, CK, RS, CPP)                                                                                        \
    do {                                                                                                               \
        RG_NESTED(&M, F, CPP);                                                                                         \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        T r = RS;                                                                                                      \
        M.cpp[F]++;                                                                                                    \
        T v = CPP;                                                                                                     \
        CK(&k, "result", r, v);                                                                                        \
        LOG_DIFF(k);                                                                                                   \
        return v;                                                                                                      \
    } while (0)
// Rust first over a snapshot of what the call writes; the C++'s state stays.
#define CI_SNAP(F, T, CK, ADD, RS, CPP)                                                                                   \
    do {                                                                                                               \
        RG_NESTED(&M, F, CPP);                                                                                         \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        rg_snap_clear(&snap);                                                                                          \
        ADD;                                                                                                           \
        rg_snap_save(&snap);                                                                                           \
        T r = RS;                                                                                                      \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[F]++;                                                                                                    \
        T v = CPP;                                                                                                     \
        CK(&k, "result", r, v);                                                                                        \
        rg_snap_compare(&snap, &k, true);                                                                              \
        LOG_DIFF(k);                                                                                                   \
        return v;                                                                                                      \
    } while (0)
#define CI_SNAPV(F, ADD, RS, CPP)                                                                                         \
    do {                                                                                                               \
        RG_NESTED(&M, F, CPP);                                                                                         \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        rg_snap_clear(&snap);                                                                                          \
        ADD;                                                                                                           \
        rg_snap_save(&snap);                                                                                           \
        RS;                                                                                                            \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[F]++;                                                                                                    \
        CPP;                                                                                                           \
        rg_snap_compare(&snap, &k, true);                                                                              \
        LOG_DIFF(k);                                                                                                   \
    } while (0)
#define CI_TRACE(F, RS, CPP) RG_TRACE_ONLY(&M, F, CPP)

// The creature name: the Rust's "" is its own literal, so the strings are compared.
static inline void ck_str(rg_check *c, const char *what, const char *r, const char *k)
{
    if (strcmp(r, k))
        rg_note(c, " %s rs \"%.40s\" cpp \"%.40s\";", what, r, k);
}

// The C++ first (the real parse), then the Rust on a second TextFile over the restored tables; the C++'s state stays.
char_info *characterinfo_parse_table(const char *filename)
{
    RG_NESTED(&M, F_PARSE_TABLE, cpp_characterinfo_parse_table(filename));
    rg_check k;
    rg_begin(&k, &M, F_PARSE_TABLE);
    rg_snap_clear(&snap);
    rg_snap_add(&snap, "char_infos", char_infos, sizeof(char_infos));
    RG_SNAP_VAR(&snap, num_char_infos);
    rg_snap_add(&snap, "move_infos", move_infos, sizeof(move_infos));
    RG_SNAP_VAR(&snap, move_info_free_list);
    rg_snap_save(&snap);
    M.cpp[F_PARSE_TABLE]++;
    char_info *v = cpp_characterinfo_parse_table(filename);
    rg_snap_mid(&snap);
    char_info *r;
    {
        File f;
        TextFile tf;
        r = rs_characterinfo_characterinfo_parse_table(&tf, filename);
    }
    rg_ck_p(&k, "result", r, v);
    rg_snap_compare(&snap, &k, false);
    rg_snap_copy_in(&snap, snap.first);   // the C++'s tables stay
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls) %s:%s", filename, k.why);
    return v;
}
// The Rust's list goes to a scratch array (the C++ does not bound `out`).
static move_info *collect_scratch[MAX_TOTAL_MOVES];
int charinfo_collect_moves(move_info **out, int max, char_info *info, int category, int exclude, int anim_class)
{
    RG_NESTED(&M, F_COLLECT_MOVES, cpp_charinfo_collect_moves(out, max, info, category, exclude, anim_class));
    rg_check k;
    rg_begin(&k, &M, F_COLLECT_MOVES);
    int r = rs_characterinfo_charinfo_collect_moves(collect_scratch, max, info, category, exclude, anim_class);
    M.cpp[F_COLLECT_MOVES]++;
    int v = cpp_charinfo_collect_moves(out, max, info, category, exclude, anim_class);
    rg_ck_i(&k, "count", r, v);
    for (int i = 0; i < r && i < v; i++)
        if (collect_scratch[i] != out[i]) {
            rg_note(&k, " out[%d] rs %p cpp %p;", i, (void *)collect_scratch[i], (void *)out[i]);
            break;
        }
    LOG_DIFF(k);
    return v;
}

#endif // RUST_CHARACTERINFO_CHECK

int move_skip_on_level(char_info *info, move_info *m, bool full_set) { CI_SNAP(F_MOVE_SKIP_ON_LEVEL, int, rg_ck_i, rg_snap_add(&snap, "move", m, sizeof(move_info)), rs_characterinfo_move_skip_on_level(info, m, full_set), cpp_move_skip_on_level(info, m, full_set)); }
void characterinfo_load_party(int path_id) { CI_TRACE(F_LOAD_PARTY, rs_characterinfo_characterinfo_load_party(path_id), cpp_characterinfo_load_party(path_id)); }
move_info *characterinfo_add_move() { CI_SNAP(F_ADD_MOVE, move_info *, rg_ck_p, RG_SNAP_VAR(&snap, move_info_free_list), rs_characterinfo_characterinfo_add_move(), cpp_characterinfo_add_move()); }
void move_info_free(move_info *m) { CI_SNAPV(F_MOVE_INFO_FREE, RG_SNAP_VAR(&snap, move_info_free_list); rg_snap_add(&snap, "move", m, sizeof(move_info)), rs_characterinfo_move_info_free(m), cpp_move_info_free(m)); }
void sound_ref_parse(TextFile *tf, char_info *info, sound_ref *ref, const char *folder) { CI_TRACE(F_SOUND_REF_PARSE, rs_characterinfo_sound_ref_parse(tf, info, ref, folder), cpp_sound_ref_parse(tf, info, ref, folder)); }
void characterinfo_parse_name(TextFile *tf, char_info *info) { CI_TRACE(F_PARSE_NAME, rs_characterinfo_characterinfo_parse_name(tf, info), cpp_characterinfo_parse_name(tf, info)); }
void characterinfo_parse_resistances(TextFile *tf, char_info *info) { CI_TRACE(F_PARSE_RESISTANCES, rs_characterinfo_characterinfo_parse_resistances(tf, info), cpp_characterinfo_parse_resistances(tf, info)); }
void living_entity_setup_head(char_info *info, character_instance *ci) { CI_TRACE(F_SETUP_HEAD, rs_characterinfo_living_entity_setup_head(info, ci), cpp_living_entity_setup_head(info, ci)); }
int charinfo_find_by_name(const char *name) { CI_PURE(F_FIND_BY_NAME, int, rg_ck_i, rs_characterinfo_charinfo_find_by_name(name), cpp_charinfo_find_by_name(name)); }
int charinfo_find_by_species(int species) { CI_PURE(F_FIND_BY_SPECIES, int, rg_ck_i, rs_characterinfo_charinfo_find_by_species(species), cpp_charinfo_find_by_species(species)); }
int summon_find_charinfo(int spell) { CI_PURE(F_SUMMON_FIND_CHARINFO, int, rg_ck_i, rs_characterinfo_summon_find_charinfo(spell), cpp_summon_find_charinfo(spell)); }
const char *summon_skill_creature_name(int skill) { CI_PURE(F_SUMMON_CREATURE_NAME, const char *, ck_str, rs_characterinfo_summon_skill_creature_name(skill), cpp_summon_skill_creature_name(skill)); }
move_info *charinfo_find_move_any(char_info *info, int anim, bool loaded_only) { CI_PURE(F_FIND_MOVE_ANY, move_info *, rg_ck_p, rs_characterinfo_charinfo_find_move_any(info, anim, loaded_only), cpp_charinfo_find_move_any(info, anim, loaded_only)); }
move_info *charinfo_find_move(char_info *info, int category, int id, bool loaded_only) { CI_PURE(F_FIND_MOVE, move_info *, rg_ck_p, rs_characterinfo_charinfo_find_move(info, category, id, loaded_only), cpp_charinfo_find_move(info, category, id, loaded_only)); }
move_info *charinfo_find_move_alt(char_info *info, int category, int variant, bool loaded_only) { CI_PURE(F_FIND_MOVE_ALT, move_info *, rg_ck_p, rs_characterinfo_charinfo_find_move_alt(info, category, variant, loaded_only), cpp_charinfo_find_move_alt(info, category, variant, loaded_only)); }
multi_charinfo_slot_t *multi_charinfo_slot(char_info *info) { CI_PURE(F_MULTI_SLOT, multi_charinfo_slot_t *, rg_ck_p, rs_characterinfo_multi_charinfo_slot(info), cpp_multi_charinfo_slot(info)); }
float move_get_trigger_time(move_info *m, int trigger) { CI_PURE(F_TRIGGER_TIME, float, rg_ck_f, rs_characterinfo_move_get_trigger_time(m, trigger), cpp_move_get_trigger_time(m, trigger)); }
bool skill_is_summon(int skill) { CI_PURE(F_SKILL_IS_SUMMON, bool, rg_ck_i, rs_characterinfo_skill_is_summon(skill), cpp_skill_is_summon(skill)); }
bool character_can_use_summon(int skill, Character *c) { CI_PURE(F_CAN_USE_SUMMON, bool, rg_ck_i, rs_characterinfo_character_can_use_summon(skill, c), cpp_character_can_use_summon(skill, c)); }
bool skill_has_flag8(int skill) { CI_PURE(F_SKILL_HAS_FLAG8, bool, rg_ck_i, rs_characterinfo_skill_has_flag8(skill), cpp_skill_has_flag8(skill)); }
bool skill_is_combat_special(int skill) { CI_PURE(F_COMBAT_SPECIAL, bool, rg_ck_i, rs_characterinfo_skill_is_combat_special(skill), cpp_skill_is_combat_special(skill)); }
void charinfo_load_move_anim(char_info *info, ca_character *ca, move_info *m, bool load_sounds, int anim_folder, bool full_set) { CI_TRACE(F_LOAD_MOVE_ANIM, rs_characterinfo_charinfo_load_move_anim(info, ca, m, load_sounds, anim_folder, full_set), cpp_charinfo_load_move_anim(info, ca, m, load_sounds, anim_folder, full_set)); }
void charinfo_remap_town_moves(char_info *info, bool full_set) { CI_SNAPV(F_REMAP_TOWN_MOVES, rg_snap_add(&snap, "move_infos", move_infos, sizeof(move_infos)), rs_characterinfo_charinfo_remap_town_moves(info, full_set), cpp_charinfo_remap_town_moves(info, full_set)); }
unsigned int str_hash_nocase_rol6(const char *s) { CI_PURE(F_STR_HASH, unsigned int, rg_ck_i, rs_characterinfo_str_hash_nocase_rol6(s), cpp_str_hash_nocase_rol6(s)); }
void charinfo_mark_anims_loaded(char_info *info) { CI_SNAPV(F_MARK_LOADED, SNAP_RECORDS, rs_characterinfo_charinfo_mark_anims_loaded(info), cpp_charinfo_mark_anims_loaded(info)); }
void character_reinit_anims(Character *c, int anim_class) { CI_TRACE(F_REINIT_ANIMS, rs_characterinfo_character_reinit_anims(c, anim_class), cpp_character_reinit_anims(c, anim_class)); }
void charinfo_free_moves(char_info *info) { CI_TRACE(F_FREE_MOVES, rs_characterinfo_charinfo_free_moves(info), cpp_charinfo_free_moves(info)); }
void charinfo_mark_anims_unloaded(char_info *info) { CI_SNAPV(F_MARK_UNLOADED, SNAP_RECORDS, rs_characterinfo_charinfo_mark_anims_unloaded(info), cpp_charinfo_mark_anims_unloaded(info)); }
void charinfo_unload_anims(char_info *info) { CI_TRACE(F_UNLOAD_ANIMS, rs_characterinfo_charinfo_unload_anims(info), cpp_charinfo_unload_anims(info)); }
void charinfo_page_in_sounds(char_info *info) { CI_TRACE(F_PAGE_IN_SOUNDS, rs_characterinfo_charinfo_page_in_sounds(info), cpp_charinfo_page_in_sounds(info)); }
const char *offense_point_name(int i) { CI_PURE(F_OFFENSE_POINT_NAME, const char *, rg_ck_p, rs_characterinfo_offense_point_name(i), cpp_offense_point_name(i)); }
void characterinfo_level_unload(bool reset_player_pool) { CI_TRACE(F_LEVEL_UNLOAD, rs_characterinfo_characterinfo_level_unload(reset_player_pool), cpp_characterinfo_level_unload(reset_player_pool)); }
float resistance_level_damage_mult(int level) { CI_PURE(F_RESIST_MULT, float, rg_ck_f, rs_characterinfo_resistance_level_damage_mult(level), cpp_resistance_level_damage_mult(level)); }
int summon_skill_from_creature_name(const char *name) { CI_PURE(F_SKILL_FROM_CREATURE, int, rg_ck_i, rs_characterinfo_summon_skill_from_creature_name(name), cpp_summon_skill_from_creature_name(name)); }
int skill_find_by_display_name(const char *name) { CI_PURE(F_SKILL_BY_DISPLAY_NAME, int, rg_ck_i, rs_characterinfo_skill_find_by_display_name(name), cpp_skill_find_by_display_name(name)); }
int charinfo_find_anim(char_info *info, const char *name) { CI_PURE(F_FIND_ANIM, int, rg_ck_i, rs_characterinfo_charinfo_find_anim(info, name), cpp_charinfo_find_anim(info, name)); }
Mempool *charinfo_select_mempool(int species, int summon) { CI_SNAP(F_SELECT_MEMPOOL, Mempool *, rg_ck_p, rg_snap_add(&snap, "summon_mempool.offset", &summon_mempool.offset, sizeof(summon_mempool.offset)), rs_characterinfo_charinfo_select_mempool(species, summon), cpp_charinfo_select_mempool(species, summon)); }
void chain_config_set(int species, int slot, int skill) { CI_TRACE(F_CHAIN_CONFIG_SET, rs_characterinfo_chain_config_set(species, slot, skill), cpp_chain_config_set(species, slot, skill)); }
int chain_config_get(int species, int slot) { CI_TRACE(F_CHAIN_CONFIG_GET, rs_characterinfo_chain_config_get(species, slot), cpp_chain_config_get(species, slot)); }
void chain_points_set(int species, int slot, int points) { CI_TRACE(F_CHAIN_POINTS_SET, rs_characterinfo_chain_points_set(species, slot, points), cpp_chain_points_set(species, slot, points)); }
int chain_points_get(int species, int slot) { CI_PURE(F_CHAIN_POINTS_GET, int, rg_ck_i, rs_characterinfo_chain_points_get(species, slot), cpp_chain_points_get(species, slot)); }
void chain_config_reset_defaults() { CI_TRACE(F_CHAIN_RESET_DEFAULTS, rs_characterinfo_chain_config_reset_defaults(), cpp_chain_config_reset_defaults()); }
void character_set_chain_skill(Player *p, int slot, int skill) { CI_TRACE(F_SET_CHAIN_SKILL, rs_characterinfo_character_set_chain_skill(p, slot, skill), cpp_character_set_chain_skill(p, slot, skill)); }
int character_get_chain_skill(Player *p, int slot) { CI_TRACE(F_GET_CHAIN_SKILL, rs_characterinfo_character_get_chain_skill(p, slot), cpp_character_get_chain_skill(p, slot)); }
void character_cycle_default_chain(Player *p) { CI_SNAPV(F_CYCLE_DEFAULT_CHAIN, rg_snap_add(&snap, "default_chain", &p->default_chain, sizeof(p->default_chain)), rs_characterinfo_character_cycle_default_chain(p), cpp_character_cycle_default_chain(p)); }
void character_learn_chain_skill(Player *p, int skill, int count) { CI_TRACE(F_LEARN_CHAIN_SKILL, rs_characterinfo_character_learn_chain_skill(p, skill, count), cpp_character_learn_chain_skill(p, skill, count)); }
int chain_count_unlocked_skills(Player *p) { CI_PURE(F_COUNT_UNLOCKED, int, rg_ck_i, rs_characterinfo_chain_count_unlocked_skills(p), cpp_chain_count_unlocked_skills(p)); }
int chain_get_unlocked_skill(Player *p, int n) { CI_PURE(F_GET_UNLOCKED, int, rg_ck_i, rs_characterinfo_chain_get_unlocked_skill(p, n), cpp_chain_get_unlocked_skill(p, n)); }
int chain_config_find_skill(Player *p, int skill) { CI_TRACE(F_CONFIG_FIND_SKILL, rs_characterinfo_chain_config_find_skill(p, skill), cpp_chain_config_find_skill(p, skill)); }
int chain_skill_get_points(Player *p, int skill) { CI_PURE(F_SKILL_GET_POINTS, int, rg_ck_i, rs_characterinfo_chain_skill_get_points(p, skill), cpp_chain_skill_get_points(p, skill)); }
void chain_skill_set_points(Player *p, int skill, int points) { CI_TRACE(F_SKILL_SET_POINTS, rs_characterinfo_chain_skill_set_points(p, skill, points), cpp_chain_skill_set_points(p, skill, points)); }
int species_is_hero(int species) { CI_PURE(F_SPECIES_IS_HERO, int, rg_ck_i, rs_characterinfo_species_is_hero(species), cpp_species_is_hero(species)); }
char_info *characterinfo_find_multi_slot(int index) { CI_SNAP(F_FIND_MULTI_SLOT, char_info *, rg_ck_p, rg_snap_add(&snap, "multi_charinfo_slots", multi_charinfo_slots, sizeof(multi_charinfo_slots)), rs_characterinfo_characterinfo_find_multi_slot(index), cpp_characterinfo_find_multi_slot(index)); }
void multi_charinfo_slot_release(char_info *info) { CI_SNAPV(F_SLOT_RELEASE, rg_snap_add(&snap, "multi_charinfo_slots", multi_charinfo_slots, sizeof(multi_charinfo_slots)), rs_characterinfo_multi_charinfo_slot_release(info), cpp_multi_charinfo_slot_release(info)); }
void multi_charinfo_slots_clear() { CI_SNAPV(F_SLOTS_CLEAR, rg_snap_add(&snap, "multi_charinfo_slots", multi_charinfo_slots, sizeof(multi_charinfo_slots)), rs_characterinfo_multi_charinfo_slots_clear(), cpp_multi_charinfo_slots_clear()); }
void *charinfo_get_multi_appearance(char_info *info) { CI_PURE(F_MULTI_APPEARANCE, void *, rg_ck_p, rs_characterinfo_charinfo_get_multi_appearance(info), cpp_charinfo_get_multi_appearance(info)); }
void cmd_All_summons() { CI_TRACE(F_CMD_ALL_SUMMONS, rs_characterinfo_cmd_All_summons(), cpp_cmd_All_summons()); }
void cmd_Quick_combo() { CI_TRACE(F_CMD_QUICK_COMBO, rs_characterinfo_cmd_Quick_combo(), cpp_cmd_Quick_combo()); }
void characterinfo_load_party_anims(char_info *info, int anim_class, bool load_sounds, int summon) { CI_TRACE(F_LOAD_PARTY_ANIMS, rs_characterinfo_characterinfo_load_party_anims(info, anim_class, load_sounds, summon), cpp_characterinfo_load_party_anims(info, anim_class, load_sounds, summon)); }
void level_load_preload(char_info *info, bool load_sounds, int summon, Mempool *pool) { CI_TRACE(F_LEVEL_LOAD_PRELOAD, rs_characterinfo_level_load_preload(info, load_sounds, summon, pool), cpp_level_load_preload(info, load_sounds, summon, pool)); }
void characterinfo_alloc_level_buffers() { CI_TRACE(F_ALLOC_LEVEL_BUFFERS, rs_characterinfo_characterinfo_alloc_level_buffers(), cpp_characterinfo_alloc_level_buffers()); }
void statscreen_load_anim(Character *c, int heavy) { CI_TRACE(F_STATSCREEN_LOAD, rs_characterinfo_statscreen_load_anim(c, heavy), cpp_statscreen_load_anim(c, heavy)); }
void statscreen_unload_anim(Character *c) { CI_TRACE(F_STATSCREEN_UNLOAD, rs_characterinfo_statscreen_unload_anim(c), cpp_statscreen_unload_anim(c)); }

#endif // RUST_CHARACTERINFO
