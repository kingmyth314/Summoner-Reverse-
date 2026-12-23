// The Rust port, round 14 stage 1 (2026-12-22): the table image writer in Rust (src/rust/pathfinding/src/table_image.rs,
// notes src/rust/notes/table_image.md). Not original code.
//
// TI_GLOBALS is the list of the globals the table image reads. The glue (modern/rust_table_image.cpp) builds the address
// table rs_ti_globals[] from it, in this order, so the Rust reads each one by its link symbol whichever side defines it;
// the schema generator (src/rust/pathfinding/src/table_image/schema-gen.cpp) writes the Rust indices, sizes and array
// counts from the same list. Add a global at the end of a line or anywhere: both sides are generated from this list.
#pragma once

#include "vsdk/os/stringpool.h"
#include "vsdk/os/norlsallocpool.h"
#include "vsdk/os/memory.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/snd/snd.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/skeleton.h"
#include "engine/objects/items.h"
#include "engine/spells/spells.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/gamesound/gamesound.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/unnamed_phoenix_0x497ac0.h"
#include "engine/ai/unnamed_serpent_0x495290.h"
#include "engine/ai/unnamed_giant_salamanka_0x4c8030.h"
#include "engine/ai/pathfinding.h"
#include "engine/camera/camera_sequence.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/conversation.h"
#include "summoner/automap.h"
#include "summoner/level_info.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "summoner/interface/interface.h"
#include "experimental/experimental.h"

// ---- the globals that no header declares (as modern/table_image.cpp declares them) ----
extern char *credits_lines;
extern int credits_line_count;
extern StringPool feedback_string_pool;
extern char events_string_buffer[0x8400];
extern StringPool events_string_pool;
extern StringPool script_filenames_string_pool;
extern StringPool level_script_stringpool;
extern int events_int_pool_offset;
extern int quest_count;
extern int navpoint_count;
extern int script_object_count;
extern int level_item_count;
extern NoRlsAllocPool cutscene_alloc_pool;
extern new_icam_table inventory_cameras;
extern new_icam_table status_cameras;
extern unsigned char buysell_cameras[0x3628];
extern int pf_mem_size;
extern short *pf_word_pool;
extern pf_cell *pf_cell_pool;
extern pf_vis_node *pf_vis_node_pool;
extern pf_vis_node **pf_link_pool;
extern pf_bsp *pf_bsp_pool;
extern pf_grid_row *pf_grid_row_pool;
extern pf_grid_cell *pf_grid_cell_pool;
extern pf_edge **pf_edge_ref_pool;
extern int *pf_dword_pool;
extern StringPool cutscene_script_stringpool;
extern StringPool charinfo_script_anim_pool;
extern StringPool ca_string_pool;
extern level_effect level_effects[];
extern int level_effect_count;
extern level_ambient level_ambients[0x80];
extern int level_ambient_count;
extern level_trigger level_triggers[];
extern int level_trigger_count;
extern shopkeeper level_shopkeepers[];
extern int level_shopkeeper_count;
extern shop_item level_shop_items[];
extern int level_shop_item_count;
extern lc_entry lc_entries[50];
extern int lc_entry_count;
extern float level_fog_near, level_fog_far;
extern bool level_is_town;

// clang-format off
#define TI_GLOBALS(X) \
    X(materials) X(item_types) X(num_item_types) X(items_alloc_pool) X(spells) X(spell_groups) X(spell_string_pool) \
    X(xp_level_table) X(credits_lines) X(credits_line_count) X(surface_sound_table) X(music_tracks) X(num_music_tracks) \
    X(feedback_string_pool) X(sounds) X(evil_joseph) X(ghost) X(gsal) X(machival) X(murod_oni) X(phoenix) X(pyrul) \
    X(serpent) X(titus) X(conversation_db) X(level_script_table) X(events_int_pool) X(events_int_pool_offset) \
    X(quest_table) X(quest_count) X(events_string_pool) X(conversation_save_table) X(script_filenames_string_pool) \
    X(level_effects) X(level_effect_count) X(level_ambients) X(level_ambient_count) X(level_triggers) \
    X(level_trigger_count) X(level_shopkeepers) X(level_shopkeeper_count) X(level_shop_items) X(level_shop_item_count) \
    X(level_info) X(level_fog_near) X(level_fog_far) X(level_is_town) X(level_script_stringpool) X(navpoints) \
    X(navpoint_count) X(script_objects) X(script_object_count) X(lc_entries) X(lc_entry_count) X(level_s3d) \
    X(level_items) X(level_item_count) X(cutscene_num_entries) X(cutscene_entries) X(automap_labels) \
    X(automap_num_labels) X(pf_nodes) X(pf_node_count) X(pf_edges) X(pf_edge_count) X(pf_walls) X(pf_wall_count) \
    X(pf_layer_lists) X(pf_graphs) X(pf_bsp_pool) X(pf_bounds) X(pf_layer_links) X(pf_mem_size) \
    X(pf_border_edge_count) X(gr_fonts) X(inventory_cameras) X(status_cameras) X(buysell_cameras) X(effect_bases) \
    X(effects_num_bases) X(effects_num_names) X(effect_base_names) X(effect_base_record_index) X(effects_string_pool) \
    X(ca_preload_tbl) X(ca_preload_count) X(ca_preload_size) X(ca_preload_data) X(ca_characters) X(ca_string_pool) \
    X(cutscene_script_objects) X(cutscene_script_object_count) X(cutscene_navpoints) X(cutscene_navpoint_count) \
    X(cutscene_script_stringpool) X(charinfo_script_anim_pool) X(char_infos) X(move_infos) X(events_string_buffer) \
    X(pf_cell_pool) X(pf_vis_node_pool) X(pf_link_pool) X(pf_grid_row_pool) X(pf_grid_cell_pool) X(pf_edge_ref_pool) \
    X(pf_dword_pool) X(charinfo_string_pool) X(cutscene_alloc_pool) X(level_mempool) X(summon_mempool) \
    X(effects_mempool) X(joseph_char_mempool) X(joseph_model_mempool) X(jekhar_char_mempool) X(jekhar_model_mempool) \
    X(flece_char_mempool) X(flece_model_mempool) X(rosalind_char_mempool) X(rosalind_model_mempool) \
    X(exp_repro_epochs) X(exp_repro_frame)
// clang-format on
