// engine/rust/char_records_world.h - the Rust port, round 11 (module char_records, 2026-12-19). Not original source.
// Included twice around a recorded function's window in game/living_entity.cpp, only under RUST_CHAR_RECORDS_CHECK: the
// first include sends the C++ body's world calls to the recorder (crw_*, char_records_rust.h), the second ends that.
// No include guard.
#ifndef CHAR_RECORDS_WORLD_ON
#define CHAR_RECORDS_WORLD_ON
#define mp_broadcast_xp crw_mp_broadcast_xp
#define hud_show_message crw_hud_show_message
#define feedback_play crw_feedback_play
#define item_obj_spawn crw_item_obj_spawn
#define item_create crw_item_create
#define item_create_by_name crw_item_create_by_name
#define item_create_misc_by_name crw_item_create_misc_by_name
#define character_unequip_slot crw_character_unequip_slot
#define sound_play_3d_at crw_sound_play_3d_at
#define container_obj_create crw_container_obj_create
#define hud_set_timed_highlight crw_hud_set_timed_highlight
#define container_spawn_loot crw_container_spawn_loot
#define bm_replace_file crw_bm_replace_file
#define savegame_state crw_save
#else
#undef CHAR_RECORDS_WORLD_ON
#undef mp_broadcast_xp
#undef hud_show_message
#undef feedback_play
#undef item_obj_spawn
#undef item_create
#undef item_create_by_name
#undef item_create_misc_by_name
#undef character_unequip_slot
#undef sound_play_3d_at
#undef container_obj_create
#undef hud_set_timed_highlight
#undef container_spawn_loot
#undef bm_replace_file
#undef savegame_state
#endif
