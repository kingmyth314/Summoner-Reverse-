//! Round 15 stage 2 (2026-12-23): the start-up list of the retired build (link-build --retire startup, src/rust/notes/startup.md, "The
//! retired build"). Not original code. In every other build each unit's C++ initialiser slot (STARTUP_SLOT) calls its function here
//! before `main`; retired, no slot exists and WinMain's Rust calls `run` before anything else.
//!
//! The order is the one tools/init-trace.mjs observed on the retired exe of 2026-12-23 before this change (71 initialisers, 67 of them
//! slots): the reverse of the link order, so the last unit of the list runs first. A new start-up unit gets its row here by hand; the
//! list decides the order of the command-line parameters, of the console commands of one name and of the object lists, nothing else.
//! tools/init-order.mjs reads this table from an exe and compares it with another exe's initialisers.
#![allow(non_upper_case_globals)]
use core::ffi::c_void;

type Start = unsafe extern "C" fn();

#[rustfmt::skip]
const LIST: &[Start] = &[
    #[cfg(feature = "retired_objects")] super::objects::rs_startup_item_obj_pool,
    #[cfg(feature = "retired_mp_stub")] super::mp_stub::rs_startup_mp_stub,
    super::vfx_mesh::rs_startup_vfx_mesh,
    super::ui_manager::rs_startup_ui_manager,
    super::snd::rs_startup_snd,
    super::os::rs_startup_os,
    super::movement::rs_startup_movement,
    super::gr_line::rs_startup_gr_line,
    super::gr_3d::rs_startup_gr_3d,
    #[cfg(feature = "retired_gr_stub")] super::gr_stub::rs_startup_gr_glide,
    #[cfg(feature = "retired_gr_stub")] super::gr_stub::rs_startup_gr_direct3d,
    super::gr::rs_startup_gr,
    super::effect_mem::rs_startup_effect_mem,
    super::console::rs_startup_console,
    super::cmdline::rs_startup_cmdline,
    super::character_instance::rs_startup_character_instance,
    super::bmpman::rs_startup_bmpman,
    super::worldmap_automap::rs_startup_worldmap_automap,
    super::titus::rs_startup_titus,
    super::tiger::rs_startup_tiger,
    super::tentacle_beast::rs_startup_tentacle_beast,
    super::loadgame_states::rs_startup_loadgame_states,
    super::snow::rs_startup_snow,
    super::shadows::rs_startup_shadows,
    super::serpent::rs_startup_serpent,
    super::script_editor::rs_startup_script_editor,
    super::render_scene::rs_startup_render_scene,
    super::pyrul::rs_startup_pyrul,
    super::phoenix::rs_startup_phoenix,
    super::party_inventory::rs_startup_party_inventory,
    super::machival::rs_startup_machival,
    super::luminar::rs_startup_luminar,
    super::interface::rs_startup_interface,
    super::game_input::rs_startup_game_input,
    super::giant_salamanka::rs_startup_giant_salamanka,
    super::ghost_rider::rs_startup_ghost_rider,
    super::fx::rs_startup_fx,
    super::frame::rs_startup_frame,
    super::evil_urath::rs_startup_evil_urath,
    super::evil_joseph::rs_startup_evil_joseph,
    super::dialogue_box::rs_startup_dialogue_box,
    super::cutscene::rs_startup_cutscene,
    super::containers::rs_startup_containers,
    super::camera::rs_startup_camera,
    super::avoidance::rs_startup_avoidance,
    super::ai_move::rs_startup_ai_move,
    super::ai_groups::rs_startup_ai_groups,
    super::summoner::rs_startup_summoner,
    super::spells::rs_startup_spells,
    super::s3d::rs_startup_s3d,
    super::player::rs_startup_player,
    super::pathfinding::rs_startup_pathfinding,
    super::objects::rs_startup_objects,
    super::tutorial::rs_startup_tutorial,
    super::automap::rs_startup_automap,
    #[cfg(feature = "retired_characters")] super::living_entity::rs_startup_living_entity_pool,
    super::living_entity::rs_startup_living_entity,
    super::levelrender::rs_startup_levelrender,
    super::level_scripts_common::rs_startup_level_scripts_common,
    super::level_scripts::rs_startup_level_scripts,
    super::ls_worldmap::rs_startup_ls_worldmap,
    super::gameplay::rs_startup_gameplay,
    super::conversationctl::rs_startup_conversationctl,
    super::conversation::rs_startup_conversation,
    super::combat::rs_startup_combat,
    super::characterinfo::rs_startup_characterinfo,
    super::ai::rs_startup_ai,
];
const N: usize = LIST.len();

/// The table under a fixed symbol, for tools/init-order.mjs and tools/init-trace.mjs; `rs_startup_order_count` is its length. Calls through
/// it keep every function a function of its own (nothing is inlined into `run`).
#[no_mangle]
pub static rs_startup_order: [Start; N] = unsafe { *(LIST.as_ptr() as *const [Start; N]) };
#[no_mangle]
pub static rs_startup_order_count: u32 = N as u32;

/// What the C++ initialisers did before `main`. Once, first thing in WinMain: nothing of the game may run before it.
pub unsafe fn run() {
    let table = &raw const rs_startup_order as *const Start;
    for i in 0..N {
        (table.add(i).read_volatile())();
    }
}

/// `void startup_c_ui_radio_button(void *p) { new (p) ui_radio_button; }`: the class has no constructor of its own, so the implicit one:
/// the check box's, then its own virtual table (the object's word points 16 bytes into the table: behind the offset and the type).
#[no_mangle]
pub unsafe extern "C" fn startup_c_ui_radio_button(p: *mut c_void) {
    extern "C" {
        static _ZTV15ui_radio_button: u8;
    }
    super::startup_c_ui_checkbox(p);
    *(p as *mut *const u8) = (&raw const _ZTV15ui_radio_button).add(16);
}
