//! Written by tools/retired-tables.mjs from the objects of a --rust build; do not edit (--check compares). The tables the C++ glue of
//! this module fills with the compiler's offsetof, sizeof and addresses, for the --retire build, which has no glue.
#![allow(non_upper_case_globals, dead_code)]

/// Words of 8 bytes: an address, a string or a number.
#[repr(C, align(16))]
pub struct Table<const N: usize>([*const u8; N]);
unsafe impl<const N: usize> Sync for Table<N> {}
const fn n(v: usize) -> *const u8 {
    core::ptr::without_provenance(v)
}
const fn s(v: &'static core::ffi::CStr) -> *const u8 {
    v.as_ptr().cast()
}
const fn a(v: *const u8, off: isize) -> *const u8 {
    v.wrapping_offset(off)
}

extern "C" {
    #[link_name = "materials"] static d0: u8;
    #[link_name = "item_types"] static d1: u8;
    #[link_name = "num_item_types"] static d2: u8;
    #[link_name = "items_alloc_pool"] static d3: u8;
    #[link_name = "spells"] static d4: u8;
    #[link_name = "spell_groups"] static d5: u8;
    #[link_name = "spell_string_pool"] static d6: u8;
    #[link_name = "xp_level_table"] static d7: u8;
    #[link_name = "credits_lines"] static d8: u8;
    #[link_name = "credits_line_count"] static d9: u8;
    #[link_name = "surface_sound_table"] static d10: u8;
    #[link_name = "music_tracks"] static d11: u8;
    #[link_name = "num_music_tracks"] static d12: u8;
    #[link_name = "feedback_string_pool"] static d13: u8;
    #[link_name = "sounds"] static d14: u8;
    #[link_name = "evil_joseph"] static d15: u8;
    #[link_name = "ghost"] static d16: u8;
    #[link_name = "gsal"] static d17: u8;
    #[link_name = "machival"] static d18: u8;
    #[link_name = "murod_oni"] static d19: u8;
    #[link_name = "phoenix"] static d20: u8;
    #[link_name = "pyrul"] static d21: u8;
    #[link_name = "serpent"] static d22: u8;
    #[link_name = "titus"] static d23: u8;
    #[link_name = "conversation_db"] static d24: u8;
    #[link_name = "level_script_table"] static d25: u8;
    #[link_name = "events_int_pool"] static d26: u8;
    #[link_name = "events_int_pool_offset"] static d27: u8;
    #[link_name = "quest_table"] static d28: u8;
    #[link_name = "quest_count"] static d29: u8;
    #[link_name = "events_string_pool"] static d30: u8;
    #[link_name = "conversation_save_table"] static d31: u8;
    #[link_name = "script_filenames_string_pool"] static d32: u8;
    #[link_name = "level_effects"] static d33: u8;
    #[link_name = "level_effect_count"] static d34: u8;
    #[link_name = "level_ambients"] static d35: u8;
    #[link_name = "level_ambient_count"] static d36: u8;
    #[link_name = "level_triggers"] static d37: u8;
    #[link_name = "level_trigger_count"] static d38: u8;
    #[link_name = "level_shopkeepers"] static d39: u8;
    #[link_name = "level_shopkeeper_count"] static d40: u8;
    #[link_name = "level_shop_items"] static d41: u8;
    #[link_name = "level_shop_item_count"] static d42: u8;
    #[link_name = "level_info"] static d43: u8;
    #[link_name = "level_fog_near"] static d44: u8;
    #[link_name = "level_fog_far"] static d45: u8;
    #[link_name = "level_is_town"] static d46: u8;
    #[link_name = "level_script_stringpool"] static d47: u8;
    #[link_name = "navpoints"] static d48: u8;
    #[link_name = "navpoint_count"] static d49: u8;
    #[link_name = "script_objects"] static d50: u8;
    #[link_name = "script_object_count"] static d51: u8;
    #[link_name = "lc_entries"] static d52: u8;
    #[link_name = "lc_entry_count"] static d53: u8;
    #[link_name = "level_s3d"] static d54: u8;
    #[link_name = "level_items"] static d55: u8;
    #[link_name = "level_item_count"] static d56: u8;
    #[link_name = "cutscene_num_entries"] static d57: u8;
    #[link_name = "cutscene_entries"] static d58: u8;
    #[link_name = "automap_labels"] static d59: u8;
    #[link_name = "automap_num_labels"] static d60: u8;
    #[link_name = "pf_nodes"] static d61: u8;
    #[link_name = "pf_node_count"] static d62: u8;
    #[link_name = "pf_edges"] static d63: u8;
    #[link_name = "pf_edge_count"] static d64: u8;
    #[link_name = "pf_walls"] static d65: u8;
    #[link_name = "pf_wall_count"] static d66: u8;
    #[link_name = "pf_layer_lists"] static d67: u8;
    #[link_name = "pf_graphs"] static d68: u8;
    #[link_name = "pf_bsp_pool"] static d69: u8;
    #[link_name = "pf_bounds"] static d70: u8;
    #[link_name = "pf_layer_links"] static d71: u8;
    #[link_name = "pf_mem_size"] static d72: u8;
    #[link_name = "pf_border_edge_count"] static d73: u8;
    #[link_name = "gr_fonts"] static d74: u8;
    #[link_name = "inventory_cameras"] static d75: u8;
    #[link_name = "status_cameras"] static d76: u8;
    #[link_name = "buysell_cameras"] static d77: u8;
    #[link_name = "effect_bases"] static d78: u8;
    #[link_name = "effects_num_bases"] static d79: u8;
    #[link_name = "effects_num_names"] static d80: u8;
    #[link_name = "effect_base_names"] static d81: u8;
    #[link_name = "effect_base_record_index"] static d82: u8;
    #[link_name = "effects_string_pool"] static d83: u8;
    #[link_name = "ca_preload_tbl"] static d84: u8;
    #[link_name = "ca_preload_count"] static d85: u8;
    #[link_name = "ca_preload_size"] static d86: u8;
    #[link_name = "ca_preload_data"] static d87: u8;
    #[link_name = "ca_characters"] static d88: u8;
    #[link_name = "ca_string_pool"] static d89: u8;
    #[link_name = "cutscene_script_objects"] static d90: u8;
    #[link_name = "cutscene_script_object_count"] static d91: u8;
    #[link_name = "cutscene_navpoints"] static d92: u8;
    #[link_name = "cutscene_navpoint_count"] static d93: u8;
    #[link_name = "cutscene_script_stringpool"] static d94: u8;
    #[link_name = "charinfo_script_anim_pool"] static d95: u8;
    #[link_name = "char_infos"] static d96: u8;
    #[link_name = "move_infos"] static d97: u8;
    #[link_name = "events_string_buffer"] static d98: u8;
    #[link_name = "pf_cell_pool"] static d99: u8;
    #[link_name = "pf_vis_node_pool"] static d100: u8;
    #[link_name = "pf_link_pool"] static d101: u8;
    #[link_name = "pf_grid_row_pool"] static d102: u8;
    #[link_name = "pf_grid_cell_pool"] static d103: u8;
    #[link_name = "pf_edge_ref_pool"] static d104: u8;
    #[link_name = "pf_dword_pool"] static d105: u8;
    #[link_name = "charinfo_string_pool"] static d106: u8;
    #[link_name = "cutscene_alloc_pool"] static d107: u8;
    #[link_name = "level_mempool"] static d108: u8;
    #[link_name = "summon_mempool"] static d109: u8;
    #[link_name = "effects_mempool"] static d110: u8;
    #[link_name = "joseph_char_mempool"] static d111: u8;
    #[link_name = "joseph_model_mempool"] static d112: u8;
    #[link_name = "jekhar_char_mempool"] static d113: u8;
    #[link_name = "jekhar_model_mempool"] static d114: u8;
    #[link_name = "flece_char_mempool"] static d115: u8;
    #[link_name = "flece_model_mempool"] static d116: u8;
    #[link_name = "rosalind_char_mempool"] static d117: u8;
    #[link_name = "rosalind_model_mempool"] static d118: u8;
    #[link_name = "exp_repro_epochs"] static d119: u8;
    #[link_name = "exp_repro_frame"] static d120: u8;
}

/// `rs_ti_globals[]` (TI_GLOBALS): the addresses (modern_rust_table_image.obj).
#[no_mangle]
pub static rs_ti_globals: Table<121> = Table([
    a(&raw const d0, 0),
    a(&raw const d1, 0),
    a(&raw const d2, 0),
    a(&raw const d3, 0),
    a(&raw const d4, 0),
    a(&raw const d5, 0),
    a(&raw const d6, 0),
    a(&raw const d7, 0),
    a(&raw const d8, 0),
    a(&raw const d9, 0),
    a(&raw const d10, 0),
    a(&raw const d11, 0),
    a(&raw const d12, 0),
    a(&raw const d13, 0),
    a(&raw const d14, 0),
    a(&raw const d15, 0),
    a(&raw const d16, 0),
    a(&raw const d17, 0),
    a(&raw const d18, 0),
    a(&raw const d19, 0),
    a(&raw const d20, 0),
    a(&raw const d21, 0),
    a(&raw const d22, 0),
    a(&raw const d23, 0),
    a(&raw const d24, 0),
    a(&raw const d25, 0),
    a(&raw const d26, 0),
    a(&raw const d27, 0),
    a(&raw const d28, 0),
    a(&raw const d29, 0),
    a(&raw const d30, 0),
    a(&raw const d31, 0),
    a(&raw const d32, 0),
    a(&raw const d33, 0),
    a(&raw const d34, 0),
    a(&raw const d35, 0),
    a(&raw const d36, 0),
    a(&raw const d37, 0),
    a(&raw const d38, 0),
    a(&raw const d39, 0),
    a(&raw const d40, 0),
    a(&raw const d41, 0),
    a(&raw const d42, 0),
    a(&raw const d43, 0),
    a(&raw const d44, 0),
    a(&raw const d45, 0),
    a(&raw const d46, 0),
    a(&raw const d47, 0),
    a(&raw const d48, 0),
    a(&raw const d49, 0),
    a(&raw const d50, 0),
    a(&raw const d51, 0),
    a(&raw const d52, 0),
    a(&raw const d53, 0),
    a(&raw const d54, 0),
    a(&raw const d55, 0),
    a(&raw const d56, 0),
    a(&raw const d57, 0),
    a(&raw const d58, 0),
    a(&raw const d59, 0),
    a(&raw const d60, 0),
    a(&raw const d61, 0),
    a(&raw const d62, 0),
    a(&raw const d63, 0),
    a(&raw const d64, 0),
    a(&raw const d65, 0),
    a(&raw const d66, 0),
    a(&raw const d67, 0),
    a(&raw const d68, 0),
    a(&raw const d69, 0),
    a(&raw const d70, 0),
    a(&raw const d71, 0),
    a(&raw const d72, 0),
    a(&raw const d73, 0),
    a(&raw const d74, 0),
    a(&raw const d75, 0),
    a(&raw const d76, 0),
    a(&raw const d77, 0),
    a(&raw const d78, 0),
    a(&raw const d79, 0),
    a(&raw const d80, 0),
    a(&raw const d81, 0),
    a(&raw const d82, 0),
    a(&raw const d83, 0),
    a(&raw const d84, 0),
    a(&raw const d85, 0),
    a(&raw const d86, 0),
    a(&raw const d87, 0),
    a(&raw const d88, 0),
    a(&raw const d89, 0),
    a(&raw const d90, 0),
    a(&raw const d91, 0),
    a(&raw const d92, 0),
    a(&raw const d93, 0),
    a(&raw const d94, 0),
    a(&raw const d95, 0),
    a(&raw const d96, 0),
    a(&raw const d97, 0),
    a(&raw const d98, 0),
    a(&raw const d99, 0),
    a(&raw const d100, 0),
    a(&raw const d101, 0),
    a(&raw const d102, 0),
    a(&raw const d103, 0),
    a(&raw const d104, 0),
    a(&raw const d105, 0),
    a(&raw const d106, 0),
    a(&raw const d107, 0),
    a(&raw const d108, 0),
    a(&raw const d109, 0),
    a(&raw const d110, 0),
    a(&raw const d111, 0),
    a(&raw const d112, 0),
    a(&raw const d113, 0),
    a(&raw const d114, 0),
    a(&raw const d115, 0),
    a(&raw const d116, 0),
    a(&raw const d117, 0),
    a(&raw const d118, 0),
    a(&raw const d119, 0),
    a(&raw const d120, 0),
]);

/// `rs_ti_global_sizes[]` (modern_rust_table_image.obj).
#[no_mangle]
pub static rs_ti_global_sizes: Table<121> = Table([
    n(0x154),
    n(0x29b88),
    n(0x4),
    n(0x30),
    n(0x46e0),
    n(0x80),
    n(0x18),
    n(0x1f8),
    n(0x8),
    n(0x4),
    n(0x484),
    n(0x400),
    n(0x4),
    n(0x18),
    n(0xa000),
    n(0x358),
    n(0x608),
    n(0x620),
    n(0x370),
    n(0x310),
    n(0x5f8),
    n(0x5b0),
    n(0x668),
    n(0x5c0),
    n(0x610),
    n(0x17e8),
    n(0x4000),
    n(0x4),
    n(0xa8c0),
    n(0x4),
    n(0x18),
    n(0x2ca0),
    n(0x18),
    n(0x190),
    n(0x4),
    n(0x800),
    n(0x4),
    n(0xe00),
    n(0x4),
    n(0x258),
    n(0x4),
    n(0x1f40),
    n(0x4),
    n(0x158),
    n(0x4),
    n(0x4),
    n(0x1),
    n(0x18),
    n(0x8ca0),
    n(0x4),
    n(0x57e40),
    n(0x4),
    n(0x3520),
    n(0x4),
    n(0x170),
    n(0x1000),
    n(0x4),
    n(0x4),
    n(0xd480),
    n(0x600),
    n(0x4),
    n(0x8),
    n(0x4),
    n(0x8),
    n(0x4),
    n(0x8),
    n(0x4),
    n(0x140),
    n(0x1e00),
    n(0x8),
    n(0x10),
    n(0x50),
    n(0x4),
    n(0x4),
    n(0x360),
    n(0x3628),
    n(0x3628),
    n(0x3628),
    n(0xf00),
    n(0x4),
    n(0x4),
    n(0xdc0),
    n(0x1b8),
    n(0x18),
    n(0x230),
    n(0x4),
    n(0x4),
    n(0x100000),
    n(0x2d500),
    n(0x18),
    n(0xe100),
    n(0x4),
    n(0x6000),
    n(0x4),
    n(0x18),
    n(0x18),
    n(0x48800),
    n(0x52850),
    n(0x8400),
    n(0x8),
    n(0x8),
    n(0x8),
    n(0x8),
    n(0x8),
    n(0x8),
    n(0x8),
    n(0x18),
    n(0x30),
    n(0x20),
    n(0x20),
    n(0x20),
    n(0x20),
    n(0x20),
    n(0x20),
    n(0x20),
    n(0x20),
    n(0x20),
    n(0x20),
    n(0x20),
    n(0x4),
    n(0x4),
]);

/// their length (modern_rust_table_image.obj).
#[no_mangle]
pub static rs_ti_global_count: i32 = 121;
