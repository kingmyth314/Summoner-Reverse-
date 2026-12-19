// engine/rust/char_records_rust.h - the Rust port, round 11 (docs/future/rust-port.md, src/rust/notes/char_records.md,
// 2026-12-19): the record functions of game/living_entity.cpp (creation, names, experience, loot, models, save and
// load) also written in Rust (src/rust/pathfinding/src/char_records/), for the 64-bit player build only. Not original
// source. Used only with RUST_CHAR_RECORDS (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// Include this header FIRST in living_entity.cpp and in the glue (any order among the three character modules'):
// Character is MODERN_FINAL and the reference class below derives from it, so MODERN_FINAL is emptied before the class
// is declared (as ui_gadget_rust.h does).
//
// The windows (char_motion's device): `#define Character cr_cls` and `#define <name> cpp_<name>`. At namespace scope
// cr_cls is the reference class, so a definition `void Character::foo(Character *c)` defines
// Character_cr_cpp::cpp_foo; inside the class cr_cls is the real Character, so parameters and locals keep their type.
// `init` and `deinit` drop their rename at the opening brace: the bodies call ai.init() and obj::deinit().
#ifndef ENGINE_RUST_CHAR_RECORDS_RUST_H
#define ENGINE_RUST_CHAR_RECORDS_RUST_H

#include "vsdk/vsdk.h"
#undef MODERN_FINAL
#define MODERN_FINAL
#include "engine/objects/living_entity.h"
#include "engine/rust/char_layout_rust.h"
#include "engine/spells/spells.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"

static_assert(sizeof(skill_progression) == 12 && offsetof(skill_progression, level) == 4 && offsetof(skill_progression, value) == 8,
              "char_records_rust: skill_progression");
static_assert(sizeof(bool) == 1 && SKILL_SUMMON == 0x1b && SKILL_PROTECTION == 1 && SKILL_SPEED == 2 && MAX_SKILLS == 84
              && MAX_SPELLS == 108 && MAX_TIME == 0x3ff1a100 && STATUS_ICE_COFFIN == 16 && NUM_STATUS_EFFECTS == 18,
              "char_records_rust: the constants of game.rs");
static_assert(CF_COMBAT_READY == 0x1 && CF_SUMMONLIKE == 0x2 && CF_DEAD == 0x80 && CF_SUMMON == 0x100,
              "char_records_rust: the Character flags of game.rs");

// The C++ bodies.
struct Character_cr_cpp : Character {
    typedef ::Character cr_cls;
    void  cpp_scale_stats_to_level();
    void  cpp_init(int type, int info_index, const vector3 *pos, const matrix *orient, bool unused, int level);
    char *cpp_get_name();
    void  cpp_set_name(const char *name);
    void  cpp_deinit();
    void  cpp_add_xp(int xp, bool quiet, bool from_net);
    void  cpp_monster_drop_loot();
    void  cpp_set_team(int team);
    void  cpp_set_team_mask(int team, unsigned int mask);
    void  cpp_set_flag_2_4(int arg);
    void  cpp_clear_flag_2_4();
    int   cpp_save_state(ubyte *out);
    int   cpp_load_state(const ubyte *in);
    bool  cpp_is_enemy(::Character *c);
    int   cpp_get_team();
    void  cpp_say(const char *text, float seconds);
    void  cpp_set_floating_text(const char *text, float seconds, ubyte r, ubyte g, ubyte b);
    void  cpp_get_display_name(char *buf);
    int   cpp_is_main_hero();
    void  cpp_apply_hero_model(int heavy);
    void  cpp_set_underwear_textures(int part, const char *texture);
    void  cpp_set_armour_alt_texture(bool on, bool force);
    const char *cpp_hero_model_prefix();
};
typedef Character_cr_cpp cr_cls;
static_assert(sizeof(Character_cr_cpp) == sizeof(Character), "char_records_rust: the reference class adds nothing");
void cpp_ring_add_xp(const char *ring, int xp, int cap);
void cpp_ring_check_summon_unlock(const char *ring, int old_xp, int new_xp);
void cpp_rings_add_xp_all(int xp, int cap);
int  cpp_character_save_state_size();
void cpp_living_entity_reset_tables();
void cpp_cmd_chance_gold();

// The functions in the order of rs_char_records_counters (game.rs C_*), then two events.
enum cr_fn {
    CR_SCALE_STATS, CR_INIT, CR_GET_NAME, CR_SET_NAME, CR_DEINIT, CR_ADD_XP, CR_RING_ADD_XP, CR_RING_CHECK, CR_RINGS_ALL,
    CR_DROP_LOOT, CR_SET_TEAM, CR_SET_TEAM_MASK, CR_SET_FLAG, CR_CLEAR_FLAG, CR_SAVE_STATE, CR_STATE_SIZE, CR_LOAD_STATE,
    CR_IS_ENEMY, CR_GET_TEAM, CR_SAY, CR_FLOATING_TEXT, CR_DISPLAY_NAME, CR_IS_MAIN_HERO, CR_APPLY_MODEL, CR_UNDERWEAR,
    CR_ALT_TEXTURE, CR_RESET_TABLES, CR_MODEL_PREFIX, CR_CMD_CHANCE_GOLD, CR_COUNT,
    CR_EV_DROPS = CR_COUNT, CR_EV_SAY_LONG, CR_SLOTS
};

// The Rust exports.
extern "C" {
extern unsigned long long rs_char_records_counters[CR_SLOTS];
void rs_char_records_scale_stats(Character *c);
void rs_char_records_init(Character *c, int type, int info_index, const vector3 *pos, const matrix *orient, int level);
char *rs_char_records_get_name(Character *c);
void rs_char_records_set_name(Character *c, const char *name);
void rs_char_records_deinit(Character *c);
void rs_char_records_add_xp(Character *c, int xp, bool quiet, bool from_net);
void rs_char_records_ring_add_xp(const char *ring, int xp, int cap);
void rs_char_records_ring_check(const char *ring, int old_xp, int new_xp);
void rs_char_records_rings_add_xp_all(int xp, int cap);
void rs_char_records_monster_drop_loot(Character *c);
void rs_char_records_set_team(Character *c, int team);
void rs_char_records_set_team_mask(Character *c, int team, unsigned int mask);
void rs_char_records_set_flag(Character *c, int arg);
void rs_char_records_clear_flag(Character *c);
int  rs_char_records_save_state(Character *c, ubyte *out);
int  rs_char_records_state_size();
int  rs_char_records_load_state(Character *c, const ubyte *in);
bool rs_char_records_is_enemy(Character *c, Character *o);
int  rs_char_records_get_team(Character *c);
void rs_char_records_say(Character *c, const char *text, float seconds);
void rs_char_records_set_floating_text(Character *c, const char *text, float seconds, ubyte r, ubyte g, ubyte b);
void rs_char_records_display_name(Character *c, char *buf);
int  rs_char_records_is_main_hero(Character *c);
void rs_char_records_apply_hero_model(Character *c, int heavy);
void rs_char_records_set_underwear(Character *c, int part, const char *texture);
void rs_char_records_set_alt_texture(Character *c, bool on, bool force);
void rs_char_records_reset_tables();
int  rs_char_records_model_prefix(Character *c);
void rs_char_records_cmd_chance_gold();
}

// ---- The world calls of the recorded functions ----------------------------------------------------------------------
// Check mode runs the C++ of add_xp, the rings, the loot and the model functions first, for real, and records their
// world calls through these; the Rust's calls (the glue's shims use the same functions) are then compared with the
// record and answered from it. Outside a comparison, and in the --rust build, each is the plain call.
class item_obj;
void crw_mp_broadcast_xp(Character *c, int xp);
void crw_hud_show_message(const char *text);
void crw_feedback_play(int species, int event, const vector3 *pos);
item_obj *crw_item_obj_spawn(item_info *item, const vector3 *pos, const matrix *orient, int count, int level_item, int layer);
item_info *crw_item_create(int type);
item_info *crw_item_create_by_name(const char *name);
item_info *crw_item_create_misc_by_name(const char *name);
item_info *crw_character_unequip_slot(Character *c, int slot, bool update_model);
int crw_sound_play_3d_at(int sound, const vector3 *pos);
container *crw_container_obj_create(const vector3 *pos, float lock);
void crw_hud_set_timed_highlight(int handle);
void crw_container_spawn_loot(int count, item_obj **items, int handle, float lock, const vector3 *pos);
int crw_bm_replace_file(int bm, const char *name, int path_id);
struct crw_savegame {
    int get_int(int level, const char *name);
    void set_int(int level, const char *name, int value);
};
extern crw_savegame crw_save;
// Stands for the character_instance in apply_hero_model and set_underwear_textures, whose world calls are members of
// instance->character.
struct crw_model {
    ca_character *real;
    void reload_mesh(int lod);
    void replace_texture(int index, const char *file);
};
struct crw_instance {
    crw_model model, *character;
    crw_instance(character_instance *ci) : character(&model) { model.real = ci->character; }
    crw_instance *operator->() { return this; }
};

#endif
