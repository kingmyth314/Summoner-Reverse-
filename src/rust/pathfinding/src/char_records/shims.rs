//! What char_records reaches outside itself: the game's C++ data by its plain names, and the `char_records_*` shims of
//! src/decomp/modern/rust_char_records.cpp (one per call the C++ bodies make into other code).

use super::layout::*;
use core::ffi::c_char;

pub type Str = *const c_char;

/// summoner/player/player.h
#[repr(C)]
pub struct skill_progression {
    pub skill: i32,
    pub level: i32,
    pub value: i32,
}

extern "C" {
    pub static mut living_list: Character;
    pub static mut living_list_inactive: Character;
    pub static mut cur_character: *mut Character;
    pub static mut cur_summon: *mut Character;
    pub static mut item_types: [ItemType; 0];
    pub static mut script_objects: [script_object; 0];
    pub static mut character_speech: [character_speech_record; 16];
    pub static mut spell_cooldowns: [spell_cooldown; 100];
    pub static mut spell_global_timers: [GameTimer; 108];
    pub static mut move_fades: [move_fade; 5];
    pub static team_enemy_masks: [u32; 4];
    pub static mut character_speech_times: [i32; 3];
    pub static mut hero_model_prefix_table: [i32; 4];
    pub static mut game_flags: i32;
    pub static mut resolution_index: i32;
    pub static mut cur_level_index: i32;
    pub static mut Chance_to_drop_gold: f32;
    pub static mut Max_skills: u8;
    pub static mut calling_a_command_function: i32;
    pub static mut doing_help_for_comand: i32;
    pub static mut checking_status_for_command: i32;
    pub static mut command_argument_float: f32;

    pub fn _stricmp(a: Str, b: Str) -> i32;

    // The character's own functions and sub-objects.
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_obj_link_new")] pub fn char_records_link_new(c: *mut Character, type_: i32);
    pub fn char_records_ai_init(c: *mut Character);
    pub fn char_records_ai_shutdown(c: *mut Character);
    pub fn char_records_ai_set_18(c: *mut Character, style: i32);
    pub fn char_records_ai_save(c: *mut Character, out: *mut u8) -> i32;
    pub fn char_records_ai_load(c: *mut Character, in_: *const u8) -> i32;
    pub fn char_records_combat_set_owner(c: *mut Character);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_object_life_fill_locomotion_anims")] pub fn char_records_fill_locomotion_anims(c: *mut Character);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_motion_update_locomotion_anim")] pub fn char_records_update_locomotion_anim(c: *mut Character);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_motion_find_foot_bones")] pub fn char_records_find_foot_bones(c: *mut Character);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_harm_clear_all_effects")] pub fn char_records_clear_all_effects(c: *mut Character);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_harm_status_set_8")] pub fn char_records_status_set_8(c: *mut Character, status: i32, fx: i32);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_harm_has_status")] pub fn char_records_has_status(c: *mut Character, status: i32) -> bool;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_obj_is_dead_type")] pub fn char_records_is_dead_type(c: *mut Character) -> bool;
    pub fn char_records_summon_level(c: *mut Character) -> f32;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_harm_get_max_stat")] pub fn char_records_get_max_stat(c: *mut Character, stat: i32) -> i32;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_motion_find_move")] pub fn char_records_find_move(c: *mut Character, category: i32, id: i32) -> *mut move_info;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_object_life_obj_deinit")] pub fn char_records_obj_deinit(c: *mut Character);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_goals_doors_character_is_locally_controlled")] pub fn char_records_locally_controlled(c: *mut Character) -> bool;
    // The module's own public names (so that check mode and the counters see the nested calls).
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_records_scale_stats")] pub fn char_records_scale_stats(c: *mut Character);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_records_set_team")] pub fn char_records_set_team(c: *mut Character, team: i32);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_records_set_team_mask")] pub fn char_records_set_team_mask(c: *mut Character, team: i32, mask: u32);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_records_apply_hero_model")] pub fn char_records_apply_model(c: *mut Character, heavy: i32);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_records_set_underwear")] pub fn char_records_underwear(c: *mut Character, part: i32, texture: Str);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_records_set_alt_texture")] pub fn char_records_alt_texture(c: *mut Character, on: bool, force: bool);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_records_set_floating_text")] pub fn char_records_floating_text(c: *mut Character, text: Str, seconds: f32, r: u8, g: u8, b: u8);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_records_ring_add_xp")] pub fn char_records_ring_add_xp(ring: Str, xp: i32, cap: i32);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_records_rings_add_xp_all")] pub fn char_records_rings_add_xp_all(xp: i32, cap: i32);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_char_records_ring_check")] pub fn char_records_ring_check(ring: Str, old_xp: i32, new_xp: i32);
    // The animation instance and the model.
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_object_life_charinfo_create_character_instance")] pub fn char_records_create_instance(info: *mut char_info, summon: i32) -> *mut u8;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_ci_get_bounding_sphere")] pub fn char_records_bounding_sphere(inst: *mut u8, centre: *mut vector3, radius: *mut f32);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_ci_process")] pub fn char_records_instance_process(inst: *mut u8, t: f32, culled: bool, lod: i32);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_ci_get_anim_length")] pub fn char_records_anim_length(inst: *mut u8, anim: i32) -> f32;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_ci_start_anim")] pub fn char_records_start_anim(inst: *mut u8, anim: i32, weight: f32, held: bool, speed: f32);
    pub fn char_records_mesh_tag(inst: *mut u8, name: Str) -> i32;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_ci_get_bone_transform")] pub fn char_records_bone_transform(inst: *mut u8, pos: *mut vector3, orient: *mut matrix, bone: i32);
    /// get_bone_world_transform with the character's own orientation and position.
    pub fn char_records_bone_world(c: *mut Character, bone: i32, orient: *mut matrix, pos: *mut vector3);
    pub fn char_records_model(inst: *mut u8) -> *mut u8;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_skeleton_character_release")] pub fn char_records_model_release(model: *mut u8);
    pub fn char_records_reload_mesh(c: *mut Character, heavy: i32);
    pub fn char_records_replace_texture(c: *mut Character, slot: i32, texture: Str);
    pub fn char_records_replace_bitmap(bm: i32, texture: Str);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_characterinfo_charinfo_get_multi_appearance")] pub fn char_records_multi_appearance(info: *mut char_info) -> *mut i32;
    pub fn char_records_bm_load(name: Str) -> i32;
    pub fn char_records_hero_model_index(name: Str) -> i32;
    // The character tables.
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_characterinfo_summon_skill_from_creature_name")] pub fn char_records_summon_skill(name: Str) -> i32;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_characterinfo_characterinfo_find_multi_slot")] pub fn char_records_find_info(index: i32) -> *mut char_info;
    pub fn char_records_load_party_anims(info: *mut char_info, weapon_type: i32, summon: i32);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_characterinfo_living_entity_setup_head")] pub fn char_records_setup_head(info: *mut char_info, inst: *mut u8);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_characterinfo_charinfo_unload_anims")] pub fn char_records_unload_anims(info: *mut char_info);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_characterinfo_multi_charinfo_slot_release")] pub fn char_records_multi_slot_release(info: *mut char_info);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_characterinfo_species_is_hero")] pub fn char_records_species_is_hero(species: i32) -> i32;
    // Items.
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_equipment_clear")] pub fn char_records_equipment_clear(e: *mut *mut item_info);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_equipment_free")] pub fn char_records_equipment_free(e: *mut *mut item_info);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_item_create")] pub fn char_records_item_create(t: i32) -> *mut item_info;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_item_create_by_name")] pub fn char_records_item_create_by_name(name: Str) -> *mut item_info;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_item_create_misc_by_name")] pub fn char_records_item_create_misc(name: Str) -> *mut item_info;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_item_type_find")] pub fn char_records_item_type_find(name: Str) -> i32;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_item_free")] pub fn char_records_item_free(item: *mut item_info);
    pub fn char_records_item_page_in(t: i32, slot: i32);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_character_equip_item")] pub fn char_records_equip(a: *mut *mut item_info, b: *mut *mut item_info, c: *mut Character, slot: i32, item: *mut item_info);
    pub fn char_records_unequip(c: *mut Character, slot: i32) -> *mut item_info;
    pub fn char_records_item_spawn(item: *mut item_info, pos: *const vector3, orient: *const matrix, n: i32) -> *mut item_obj;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_item_obj_is_gold")] pub fn char_records_item_is_gold(it: *mut item_obj) -> i32;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_game_misc_container_obj_create")] pub fn char_records_container_create(pos: *const vector3, lock: f32) -> *mut container;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_container_add_item")] pub fn char_records_container_add(b: *mut container, it: *mut item_obj);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_container_get_item")] pub fn char_records_container_get(b: *mut container, i: i32) -> *mut item_obj;
    pub fn char_records_container_spawn_loot(n: i32, items: *mut *mut item_obj, handle: i32, lock: f32, pos: *const vector3);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_ls_common_party_count_item_by_name")] pub fn char_records_party_count_item(name: Str) -> i32;
    // Lights, effects, sound, the HUD, the network.
    pub fn char_records_light_create(pos: *const vector3, atten: f32, r: f32, g: f32, b: f32) -> i32;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_lights_attached_free")] pub fn char_records_light_free(light: i32);
    pub fn char_records_attach_vfx(name: Str, handle: i32, summon: i32);
    pub fn char_records_attach_coffin(handle: i32) -> i32;
    pub fn char_records_sound_at(sound: i32, pos: *const vector3);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_game_sound_feedback_play")] pub fn char_records_feedback(species: i32, event: i32, pos: *const vector3);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_hud_set_timed_highlight")] pub fn char_records_highlight(handle: i32);
    pub fn char_records_hud_string(id: i32);
    pub fn char_records_hud_level_message(name: Str, level: i32);
    pub fn char_records_string(id: i32) -> Str;
    pub fn char_records_mp_broadcast_xp(c: *mut Character, xp: i32);
    /// -1 without mp_local_player, else bit 0 of its flags (1: this machine is the host).
    pub fn char_records_mp_local() -> i32;
    pub fn char_records_mp_num_players() -> i32;
    pub fn char_records_mp_difficulty() -> i32;
    // The party.
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_player_from_handle")] pub fn char_records_player(handle: i32) -> *mut Player;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_player_clear_handle_of")] pub fn char_records_player_clear_handle(handle: i32);
    pub fn char_records_party_remove(p: *mut Player);
    // Experience, the save's integers, the level.
    #[cfg_attr(feature = "retired_char_records", link_name = "_Z18exp_cheat_scale_xpi")] pub fn char_records_cheat_xp(xp: i32) -> i32;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_gameplay_xp_for_level")] pub fn char_records_xp_for_level(level: i32) -> i32;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_gameplay_xp_max_level")] pub fn char_records_xp_max_level() -> i32;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_gameplay_xp_level_reached")] pub fn char_records_xp_reached(level: i32, xp: i32) -> bool;
    pub fn char_records_xp_gains(species: i32, level: *mut i16, hp: *mut f32, ap: *mut i16, points: *mut i32, cap: *mut i32);
    pub fn char_records_save_get(name: Str) -> i32;
    pub fn char_records_save_set(name: Str, value: i32);
    pub fn char_records_level_script_name() -> Str;
    // Text, timers, vectors, the random numbers.
    pub fn char_records_split(lens: *mut i32, offsets: *mut i32, text: Str, width: i32) -> i32;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_localize_script_name")] pub fn char_records_localize_name(name: Str) -> Str;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_mem_time_gt_SetTimeout")] pub fn char_records_timer_set(t: *mut GameTimer, ms: i32);
    pub fn char_records_timer_remaining(t: *mut GameTimer) -> i32;
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_vq_v3_unrotate")] pub fn char_records_unrotate(v: *mut vector3, m: *const matrix);
    pub fn char_records_heading(m: *const matrix) -> f32;
    pub fn char_records_set_heading(m: *mut matrix, h: f32);
    #[cfg_attr(feature = "retired_char_records", link_name = "rs_engine_misc_frand")] pub fn char_records_frand() -> f32;
    // The game's own debug output and the console command's.
    pub fn char_records_print_medevan();
    pub fn char_records_print_roll(roll: i32, chance: i32);
    pub fn char_records_print_dropping();
    pub fn char_records_print_container(b: *mut container, first: *mut item_obj, c: *mut Character);
    pub fn char_records_print_slot(slot: i32, name: Str);
    pub fn char_records_command_float();
    pub fn char_records_command_help();
    pub fn char_records_command_status(value: f32);
}
