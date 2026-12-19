// engine/rust/char_harm_rust.h - the Rust port, round 11, module char_harm (src/rust/notes/char_harm.md, 2026-12-19):
// the damage, spell, status effect, stat and death functions of game/living_entity.cpp, also written in Rust
// (src/rust/pathfinding/src/char_harm.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_CHAR_HARM (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// Include this header FIRST in living_entity.cpp and the glue: Character is MODERN_FINAL and the reference class below
// derives from it, so MODERN_FINAL is emptied before the class is declared (as ui_gadget_rust.h does; the layout and
// the vtable are the same).
//
// The windows. Each ported function of living_entity.cpp sits between
//     #ifdef RUST_CHAR_HARM / #define <name> cpp_<name> / #include "engine/rust/char_harm_win.h" / #endif
// and the matching #include "engine/rust/char_harm_unwin.h". Inside a window `Character` is Character_ch_cpp, a class
// derived from Character with no data of its own, so the body becomes Character_ch_cpp::cpp_<name>, and everything it
// calls that changes the world (or reads what the world can change meanwhile) goes to the extern "C" shims
// char_harm_w_* of modern/rust_char_harm.cpp: the free functions by macros, the members of Character by the shadowing
// members below, those of ai_state, living_combat and character_instance through ai_rec(), combat_rec() and inst_rec().
// The Rust calls the same shims. The check build records them while the C++ runs and replays them to the Rust.
// Pure functions (table look-ups, vector maths) are called directly by the C++, and through char_harm_p_* by the Rust.
#ifndef ENGINE_RUST_CHAR_HARM_RUST_H
#define ENGINE_RUST_CHAR_HARM_RUST_H

#include "vsdk/vsdk.h"
#undef MODERN_FINAL
#define MODERN_FINAL

#include <stddef.h>
#include "engine/rust/char_layout_rust.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/ai/ai.h"
#include "engine/ai/boss_ai.h"
#include "engine/combat/combat.h"
#include "engine/spells/spells.h"
#include "engine/effects/fx.h"
#include "engine/gamesound/gamesound.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/os/console.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/profile.h"
#include "vsdk/localize/localize.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/multispell.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_hud.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
// What char_harm.rs reads beside the characters' own records (char_layout_rust.h).
static_assert(sizeof(spell_info) == 0xa8 && offsetof(spell_info, hit_effect) == 0x28 && offsetof(spell_info, variation) == 0x78
              && offsetof(spell_info, cost) == 0x7c && offsetof(spell_info, skill) == 0x80 && offsetof(spell_info, hit_chance) == 0x84
              && offsetof(spell_info, die) == 0x88 && offsetof(spell_info, recovery_time) == 0x8e
              && offsetof(spell_info, ai_recovery_time) == 0x90 && offsetof(spell_info, distance) == 0x98
              && offsetof(spell_info, flags) == 0x9c && offsetof(spell_info, damage_type) == 0xa0, "char_harm_rust: spell_info");
static_assert(sizeof(spell_hit) == 0x60 && offsetof(spell_hit, source) == 4 && offsetof(spell_hit, pos) == 8
              && offsetof(spell_hit, orient) == 0x10 && offsetof(spell_hit, power) == 0x28 && offsetof(spell_hit, amount) == 0x30
              && offsetof(spell_hit, duration) == 0x34 && offsetof(spell_hit, curse_ms) == 0x48
              && offsetof(spell_hit, curse_value) == 0x4c && offsetof(spell_hit, amounts) == 0x48
              && offsetof(spell_hit, values) == 0x44, "char_harm_rust: spell_hit");
static_assert(offsetof(effect_object, fx_next) == 0xa8 && offsetof(effect_object, instance) == 0xb8
              && offsetof(effect_object, kind) == 0xc0 && offsetof(effect_object, spell) == 0xc4
              && offsetof(effect_object, owner) == 0xd0 && offsetof(effect_object, bits) == 0xd8
              && offsetof(effect_object, orient) == 0x48, "char_harm_rust: effect_object");
static_assert(offsetof(mp_player, flags) == 0x18 && sizeof(skill_info) == 0x48 && offsetof(skill_info, ap_cost) == 8
              && sizeof(item_mod) == 8 && offsetof(item_mod, value) == 4 && sizeof(item_stat_mod) == 8
              && offsetof(item_stat_mod, value) == 4 && offsetof(item_triggered_effect, value) == 8
              && offsetof(item_charge_effect, _unk0c) == 0xc, "char_harm_rust: tables");
#pragma clang diagnostic pop
#endif

// ---- The shims: calls out into the world (recorded and replayed by the check build) ------------------------------------
extern "C" {
void  char_harm_w_set_floating_text(Character *c, const char *text, float seconds, ubyte r, ubyte g, ubyte b);
int   char_harm_w_play_move(Character *c, int move, float speed, bool keep, bool clear, bool held);
void  char_harm_w_update_locomotion_anim(Character *c);
void  char_harm_w_set_speed_scale(Character *c, float speed, bool now);
void  char_harm_w_monster_drop_loot(Character *c);
void  char_harm_w_add_xp(Character *c, int xp, bool quiet, bool from_net);
void  char_harm_w_set_team(Character *c, int team);
void  char_harm_w_clear_flag_2_4(Character *c);
void  char_harm_w_set_flag_2_4(Character *c, int arg);
void  char_harm_w_scale_stats_to_level(Character *c);
void  char_harm_w_process_anim(Character *c, float ft);
move_info *char_harm_w_find_move(Character *c, int category, int id);
Character *char_harm_w_get_mount(Character *c);
bool  char_harm_w_move_has_trigger(Character *c, int trigger);
float char_harm_w_move_trigger_time_left(Character *c, int trigger);
bool  char_harm_w_move_playing(Character *c, int anim);
void  char_harm_w_ai_go_idle(ai_state *a);
void  char_harm_w_ai_go_inactive(ai_state *a);
bool  char_harm_w_ai_is_mode(ai_state *a, int mode, int sub);
int   char_harm_w_ai_add_sneak(ai_state *a);
void  char_harm_w_ai_disable_2f(ai_state *a);
void  char_harm_w_ai_knock_down(ai_state *a, int ms);
void  char_harm_w_ai_retaliate_on_hit(ai_state *a, int attacker);
void  char_harm_w_flinch_if_idle(living_combat *lc, int variant);
void  char_harm_w_inst_clear_action_anims(character_instance *ci);
void  char_harm_w_inst_clear_state_anims(character_instance *ci);
void  char_harm_w_inst_process(character_instance *ci, float ft, bool culled, int lod);
void  char_harm_w_inst_set_tint(character_instance *ci, ubyte r, ubyte g, ubyte b);
void  char_harm_w_inst_set_b4(character_instance *ci, ubyte v);
Character *char_harm_w_living_from_handle(int handle);
Player *char_harm_w_player_from_handle(int handle);
obj  *char_harm_w_obj_from_handle(int handle);
obj  *char_harm_w_obj_from_handle_b(int handle);
effect_object *char_harm_w_fx_active_list();
void  char_harm_w_boss_threat_add(Character *boss, float amount, int attacker, int flag);
void  char_harm_w_mp_broadcast_hp(Character *c, int source);
void  char_harm_w_mp_broadcast_ap(Character *c, short ap);
void  char_harm_w_mp_broadcast_status_add(Character *c, int status, int ms, int spell, float value, int source);
void  char_harm_w_mp_broadcast_status_cure(Character *c, int status, bool restore_fx);
void  char_harm_w_hot_buttons_clear_member(int member);
bool  char_harm_w_fx_remove_missiles_from(int handle);
void  char_harm_w_fx_end_owned(int handle, int destroy);
void  char_harm_w_ai_group_remove_member(Character *c);
ai_group *char_harm_w_ai_group_create(Character *c);
void  char_harm_w_ai_group_add_member(ai_group *g, Character *c);
void  char_harm_w_party_remove_player(Player *p, bool delete_obj);
void  char_harm_w_feedback_play(int species, int event, const vector3 *pos);
int   char_harm_w_interface_get_screen();
void  char_harm_w_hud_show_message(const char *text);
void  char_harm_w_hud_mode_reset();
void  char_harm_w_player_start_skill_cooldown(Character *c, int skill);
void  char_harm_w_mp_summon_claim_release();
int   char_harm_w_fx_create_status_effect(int handle);
int   char_harm_w_status_effect_update_fx(int handle, int status);
void  char_harm_w_fx_stop_status_effects(int handle);
void  char_harm_w_fx_stop_status_aura(int handle);
int   char_harm_w_fx_attach_to_character(const char *effect, int handle, int tag, int source, bool a, bool b);
int   char_harm_w_fx_add_effect(const char *effect, const vector3 *pos, const matrix *orient, bool flag);
void  char_harm_w_fx_stop(int fx);
bool  char_harm_w_fx_is_finished(int fx, float *progress);   // the unit passes NULL
int   char_harm_w_status_stone_fx(int handle);
int   char_harm_w_fx_get_status_holder(int handle);
int   char_harm_w_fx_create_spell_effect_facing(int spell, int caster, int target);
void  char_harm_w_spell_cast_execute(Character *caster, int spell, int target, vector3 *pos, int layer, int a,
                                     int source_type, int b);
void  char_harm_w_spell_play_cast_sound(int spell, Character *c);
void  char_harm_w_spell_play_hit_sound(int spell, const vector3 *pos);
void  char_harm_w_spell_launch_missile(Character *c, int fx);
void  char_harm_w_spell_effect_obj_set_timer(int caster, int handle, const vector3 *pos, int owner, const matrix *orient);
float char_harm_w_spell_target_value(Character *target, int spell);
float char_harm_w_spell_roll_amount(Character *target, int spell, int count, int die, float resist);
vfx_base *char_harm_w_effect_get_base(int id);
void  char_harm_w_cast_effect_track_add(int spell, int fx);
void  char_harm_w_start_move_fade(Character *c, int move);
bool  char_harm_w_serpent_part_on_hit(Character *c);
void  char_harm_w_combat_mode_set(bool on);
float char_harm_w_frand();
int   char_harm_w_rand_int_range(int lo, int hi);
int   char_harm_w_random_stun_duration();
item_info *char_harm_w_character_unequip_slot(Character *c, int slot, bool update_model);
void  char_harm_w_item_free(item_info *it);
void  char_harm_w_lighting_sample(int lobj, int face, const float *point, ubyte *r, ubyte *g, ubyte *b);
void  char_harm_w_process_command(int arg_types);
void  char_harm_w_print_to_console(const char *text, int flags);
void  char_harm_w_print(const char *text);          // printf("%s", text)

// The pure calls of the Rust (the C++ makes them directly).
void  char_harm_p_timer_set(GameTimer *t, int ms);
bool  char_harm_p_timer_elapsed(GameTimer *t);
int   char_harm_p_timer_remaining(GameTimer *t);
bool  char_harm_p_skill_unlocked(Player *p, int skill);
int   char_harm_p_skill_unlocked_at_level(Player *p, int skill);
bool  char_harm_p_skill_is_summon(int skill);
float char_harm_p_resistance_level_damage_mult(int level);
int   char_harm_p_species_is_hero(int species);
int   char_harm_p_get_team(Character *c);
int   char_harm_p_damage_type_to_status(int spell);
float char_harm_p_status_effect_modifier(int status, int level);
int   char_harm_p_status_effect_duration(int status);
int   char_harm_p_spell_get_duration_ms(int spell, int level);
int   char_harm_p_spell_get_group(int spell);
const char *char_harm_p_spell_get_cast_effect(int spell);
const char *char_harm_p_spell_get_hit_effect(int spell);
float char_harm_p_distance(const vector3 *a, const vector3 *b);
void  char_harm_p_normalize(vector3 *v);
void  char_harm_p_set_from_forward(matrix *m, const vector3 *f);
int   char_harm_p_num_players();
int   char_harm_p_ghost_stage();
int   char_harm_p_num_lobjs();
int   char_harm_p_pyrul_missile_bone();
int   char_harm_p_base_num_frames(vfx_base *b);
unsigned int char_harm_p_vfx_id_bits(vfx_instance *v);
}
// The C++ bodies' printf: formatted, then char_harm_w_print.
void char_harm_printf(const char *fmt, ...);

// ---- The reference classes -----------------------------------------------------------------------------------------------
struct ai_state_ch : ai_state {
    void go_idle() { char_harm_w_ai_go_idle(this); }
    void go_inactive() { char_harm_w_ai_go_inactive(this); }
    bool is_mode(int mode, int sub) { return char_harm_w_ai_is_mode(this, mode, sub); }
    int  add_sneak() { return char_harm_w_ai_add_sneak(this); }
    void disable_2f() { char_harm_w_ai_disable_2f(this); }
    void knock_down(int ms) { char_harm_w_ai_knock_down(this, ms); }
    void retaliate_on_hit(int attacker) { char_harm_w_ai_retaliate_on_hit(this, attacker); }
};
struct living_combat_ch : living_combat {
    void flinch_if_idle(int variant) { char_harm_w_flinch_if_idle(this, variant); }
};
// instance->_unkb4 = v: the instance is not watched by the check, so the store is a call too.
struct char_harm_b4 {
    character_instance *ci;
    void operator=(int v) { char_harm_w_inst_set_b4(ci, (ubyte)v); }
};
struct character_instance_ch {
    character_instance *ci;
    char_harm_b4 _unkb4;
    void clear_action_anims() { char_harm_w_inst_clear_action_anims(ci); }
    void clear_state_anims() { char_harm_w_inst_clear_state_anims(ci); }
    void process(float ft, bool culled, int lod) { char_harm_w_inst_process(ci, ft, culled, lod); }
    void set_tint(ubyte r, ubyte g, ubyte b) { char_harm_w_inst_set_tint(ci, r, g, b); }
    character_instance_ch *operator->() { return this; }
};
struct char_harm_savegame {
    void hot_buttons_clear_member(int member) { char_harm_w_hot_buttons_clear_member(member); }
};

struct Character_ch_cpp : Character {
    ai_state_ch &ai_rec() { return *(ai_state_ch *)&ai; }
    living_combat_ch &combat_rec() { return *(living_combat_ch *)&combat; }
    character_instance_ch inst_rec() { character_instance_ch r = { instance, { instance } }; return r; }

    // The members of the other two lanes and of objects.cpp, shadowed.
    void set_floating_text(const char *text, float s, ubyte r, ubyte g, ubyte b) { char_harm_w_set_floating_text(this, text, s, r, g, b); }
    int  play_move(int m, float speed, bool keep, bool clear, bool held) { return char_harm_w_play_move(this, m, speed, keep, clear, held); }
    void update_locomotion_anim() { char_harm_w_update_locomotion_anim(this); }
    void set_speed_scale(float speed, bool now) { char_harm_w_set_speed_scale(this, speed, now); }
    void monster_drop_loot() { char_harm_w_monster_drop_loot(this); }
    void add_xp(int xp, bool quiet, bool from_net) { char_harm_w_add_xp(this, xp, quiet, from_net); }
    void set_team(int t) { char_harm_w_set_team(this, t); }
    void clear_flag_2_4() { char_harm_w_clear_flag_2_4(this); }
    void set_flag_2_4(int arg) { char_harm_w_set_flag_2_4(this, arg); }
    void scale_stats_to_level() { char_harm_w_scale_stats_to_level(this); }
    void process_anim(float ft) { char_harm_w_process_anim(this, ft); }
    move_info *find_move(int category, int id) { return char_harm_w_find_move(this, category, id); }
    Character *get_mount() { return char_harm_w_get_mount(this); }
    bool move_has_trigger(int t) { return char_harm_w_move_has_trigger(this, t); }
    float move_trigger_time_left(int t) { return char_harm_w_move_trigger_time_left(this, t); }
    bool move_playing(int anim, float *) { return char_harm_w_move_playing(this, anim); }

    // The C++ bodies of living_entity.cpp.
    void  cpp_start_spell_recovery(int spell, int extra, int ms);
    int   cpp_spell_on_cooldown(int spell);
    bool  cpp_add_hp(float delta, int source, int a, bool from_net);
    void  cpp_add_ap(float delta);
    bool  cpp_kill(int death_sub);
    void  cpp_summon_return_lent_max_hp();
    void  cpp_on_death();
    void  cpp_resurrect();
    void  cpp_status_effect_add(int id, int ms, int spell, float value, int source, bool permanent);
    void  cpp_status_effect_add_from_item(int id, item_info *item, float value);
    void  cpp_status_effect_cure(int id, bool force, bool restore_fx);
    bool  cpp_has_status(int id);
    bool  cpp_status_active(int id);
    int   cpp_status_time_left(int id);
    float cpp_status_value(int id);
    void  cpp_status_set_1c(int id, float value);
    void  cpp_status_set_8(int id, int fx);
    void  cpp_clear_all_effects();
    void  cpp_refresh_item_status_effects();
    void  cpp_update_status_effects();
    void  cpp_update_regen_and_status();
    bool  cpp_can_cast_spell(int spell);
    int   cpp_perform_spell_cast(int spell, bool arg);
    void  cpp_play_flinch(int variant);
    void  cpp_get_hit_by_spell(int spell, int source, vector3 *pos, matrix *orient, int source_type, ItemType *item,
                               float power, int preloaded);
    void  cpp_spell_apply_hit_effects(spell_hit *h);
    bool  cpp_is_badly_hurt();
    bool  cpp_skill_allowed(int skill);
    float cpp_get_skill(int skill);
    float cpp_skill_equip_mod(int skill);
    float cpp_resist_equip_bonus(int type);
    float cpp_get_resistance(int type);
    int   cpp_equip_bonus(int stat);
    float cpp_ap_regen_mult();
    int   cpp_get_max_stat(int stat);
};
static_assert(sizeof(Character_ch_cpp) == sizeof(Character), "char_harm_rust: Character_ch_cpp has no data");
void cpp_spell_cooldown_start(int spell, Character_ch_cpp *c, int ms);
void cpp_cmd_immortal();
void cpp_cmd_health();
void cpp_cmd_kill_summon();
void cpp_cmd_no_resist();
void cpp_cmd_Spell_ap();

// ---- The Rust exports ------------------------------------------------------------------------------------------------------
enum {
    CHH_SPELL_COOLDOWN_START, CHH_START_SPELL_RECOVERY, CHH_SPELL_ON_COOLDOWN, CHH_ADD_HP, CHH_ADD_AP, CHH_KILL,
    CHH_SUMMON_RETURN_LENT_MAX_HP, CHH_ON_DEATH, CHH_RESURRECT, CHH_STATUS_EFFECT_ADD, CHH_STATUS_EFFECT_ADD_FROM_ITEM,
    CHH_STATUS_EFFECT_CURE, CHH_HAS_STATUS, CHH_STATUS_ACTIVE, CHH_STATUS_TIME_LEFT, CHH_STATUS_VALUE, CHH_STATUS_SET_1C,
    CHH_STATUS_SET_8, CHH_CLEAR_ALL_EFFECTS, CHH_REFRESH_ITEM_STATUS_EFFECTS, CHH_UPDATE_STATUS_EFFECTS,
    CHH_UPDATE_REGEN_AND_STATUS, CHH_CAN_CAST_SPELL, CHH_PERFORM_SPELL_CAST, CHH_PLAY_FLINCH, CHH_GET_HIT_BY_SPELL,
    CHH_SPELL_APPLY_HIT_EFFECTS, CHH_IS_BADLY_HURT, CHH_SKILL_ALLOWED, CHH_GET_SKILL, CHH_SKILL_EQUIP_MOD,
    CHH_RESIST_EQUIP_BONUS, CHH_GET_RESISTANCE, CHH_EQUIP_BONUS, CHH_AP_REGEN_MULT, CHH_GET_MAX_STAT, CHH_CMD_IMMORTAL,
    CHH_CMD_HEALTH, CHH_CMD_KILL_SUMMON, CHH_CMD_NO_RESIST, CHH_CMD_SPELL_AP, CHH_COUNT
};
extern "C" {
extern unsigned long long rs_char_harm_counters[CHH_COUNT];
void  rs_char_harm_spell_cooldown_start(int spell, Character *c, int ms);
void  rs_char_harm_start_spell_recovery(Character *c, int spell, int extra, int ms);
int   rs_char_harm_spell_on_cooldown(Character *c, int spell);
bool  rs_char_harm_add_hp(Character *c, float delta, int source, int a, bool from_net);
void  rs_char_harm_add_ap(Character *c, float delta);
bool  rs_char_harm_kill(Character *c, int death_sub);
void  rs_char_harm_summon_return_lent_max_hp(Character *c);
void  rs_char_harm_on_death(Character *c);
void  rs_char_harm_resurrect(Character *c);
void  rs_char_harm_status_effect_add(Character *c, int id, int ms, int spell, float value, int source, bool permanent);
void  rs_char_harm_status_effect_add_from_item(Character *c, int id, item_info *item, float value);
void  rs_char_harm_status_effect_cure(Character *c, int id, bool force, bool restore_fx);
bool  rs_char_harm_has_status(Character *c, int id);
bool  rs_char_harm_status_active(Character *c, int id);
int   rs_char_harm_status_time_left(Character *c, int id);
float rs_char_harm_status_value(Character *c, int id);
void  rs_char_harm_status_set_1c(Character *c, int id, float value);
void  rs_char_harm_status_set_8(Character *c, int id, int fx);
void  rs_char_harm_clear_all_effects(Character *c);
void  rs_char_harm_refresh_item_status_effects(Character *c);
void  rs_char_harm_update_status_effects(Character *c);
void  rs_char_harm_update_regen_and_status(Character *c);
bool  rs_char_harm_can_cast_spell(Character *c, int spell);
int   rs_char_harm_perform_spell_cast(Character *c, int spell, bool arg);
void  rs_char_harm_play_flinch(Character *c, int variant);
void  rs_char_harm_get_hit_by_spell(Character *c, int spell, int source, vector3 *pos, matrix *orient, int source_type,
                                    ItemType *item, float power, int preloaded);
void  rs_char_harm_spell_apply_hit_effects(Character *c, spell_hit *h);
bool  rs_char_harm_is_badly_hurt(Character *c);
bool  rs_char_harm_skill_allowed(Character *c, int skill);
float rs_char_harm_get_skill(Character *c, int skill);
float rs_char_harm_skill_equip_mod(Character *c, int skill);
float rs_char_harm_resist_equip_bonus(Character *c, int type);
float rs_char_harm_get_resistance(Character *c, int type);
int   rs_char_harm_equip_bonus(Character *c, int stat);
float rs_char_harm_ap_regen_mult(Character *c);
int   rs_char_harm_get_max_stat(Character *c, int stat);
void  rs_char_harm_cmd_immortal();
void  rs_char_harm_cmd_health();
void  rs_char_harm_cmd_kill_summon();
void  rs_char_harm_cmd_no_resist();
void  rs_char_harm_cmd_Spell_ap();
}

#endif
