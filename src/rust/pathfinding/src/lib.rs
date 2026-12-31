//! The 64-bit game in Rust: every module of it (docs/future/rust-port.md). The exe is `src/rust/game`, built by `tools/rust-game.mjs`.
//! The crate is called pathfinding after its first two modules.
//!
//! **Reading the comments (2026-12-24, round 16).** The game is Rust alone. Until then each module ran beside its C++, and many comments
//! describe that time: `--rust`, `--rust-check`, `--retire`, `[Debug] RustHost`, `RustTraces`, `cpp_*` names, the glue `modern/rust_*.cpp` and the
//! difftests. None of these exists any more; the tag `rust-beside-cpp-2026-12-24` has them. The C++ itself (`src/decomp/`) stays and builds.
//!
//! The first two modules, December 2026:
//! - `pfgeom`: the pathfinding geometry unit (game/unnamed_pfgeom_0x4a4ee0.cpp), the pilot (2026-12-12);
//! - `search`: the runtime part of the pathfinding unit (game/pathfinding.cpp: the sweeps and the slide, the
//!   visibility marking, the A* search, the path smoothing and the path-node pool), the second module (2026-12-12).
//!

#![cfg_attr(not(test), no_std)]

// The shared helpers of every module (2026-12-13): the aligned counters (rs_counters!) and the rounding helpers.
// First, so its macro is visible in the modules below.
#[macro_use]
pub mod glue;
// Round 15 stage 1 (2026-12-23, notes/harness_r15.md): the host's settings and log for the instruments; rand, the clock, the alloc
// note, the planted crash and the host trace.
pub mod host_api;
pub mod repro_host;
pub mod pfgeom;
pub mod search;
// Round 1 of the parallel port (2026-12-13): one module per slot, each in its own file (see src/rust/notes/).
pub mod combat;
pub mod ghost_rider;
pub mod camera;
pub mod matrix;
pub mod khosani_lab;
// Round 2 of the parallel port (2026-12-13).
pub mod localize;
pub mod party_inventory;
pub mod ai_think;
pub mod gametarget;
pub mod phoenix;
// Round 3 of the parallel port (2026-12-14).
pub mod ai;
pub mod ai_combat;
pub mod ai_move;
pub mod boss_ai;
pub mod serpent;
pub mod tiger;
pub mod small_bosses;
pub mod player;
pub mod items;
pub mod vecquat;
pub mod character_instance;
pub mod objects;
pub mod ai_groups;
pub mod characters;
// Round 4 of the parallel port (2026-12-15).
pub mod avoidance;
pub mod goals_doors;
pub mod spells;
pub mod gameplay;
pub mod pyrul_machival;
pub mod late_bosses;
pub mod tentacle;
pub mod evil_joseph;
pub mod skeleton;
pub mod cutscene;
// Round 5 of the parallel port (2026-12-15).
pub mod characterinfo;
pub mod visibility_states;
pub mod conversation;
pub mod fx;
pub mod effect_mem;
pub mod vfx;
pub mod parse_strings;
pub mod ca_mesh;
pub mod mainmenu;
pub mod registry;
// Round 6 of the parallel port (2026-12-16).
pub mod ls_core;
pub mod ls_common;
pub mod ls_lenele;
pub mod ls_world;
pub mod ls_iona;
pub mod ls_wolong;
pub mod ls_temples;
pub mod harness;
// Round 14 stage 1 (2026-12-22, notes/traces_a.md): the screen trace, GrTrace and PixTrace writers.
pub mod traces_a;
pub mod ui_screens;
// Round 7 of the parallel port (2026-12-16).
pub mod game_misc;
pub mod engine_misc;
pub mod vfile;
pub mod files;
pub mod mem_time;
pub mod input_os;
pub mod ui_gadget;
pub mod ui_widgets;
// Round 8 of the parallel port (2026-12-17).
pub mod ui_window;
pub mod ui_core;
pub mod hud;
pub mod dialogue;
pub mod inventory;
pub mod shops;
pub mod status;
pub mod skill_spell;
// Round 9 of the parallel port (2026-12-17, evening).
pub mod saveload;
pub mod options;
pub mod automap;
pub mod side_screens;
pub mod sound_lib;
pub mod ds_layer;
pub mod sndstream;
pub mod game_sound;
// Round 10 of the parallel port (2026-12-18).
pub mod render_scene;
pub mod scene_effects;
pub mod level_load;
pub mod lights;
pub mod gr3d;
pub mod gr2d;
pub mod vfx_lines;
// Round 11 of the parallel port (2026-12-19).
pub mod gl_backend;
pub mod bitmaps;
pub mod levelrender;
pub mod char_harm;
pub mod char_motion;
pub mod char_records;
// Round 12 of the parallel port (2026-12-20).
pub mod allocators;
pub mod file_objects;
pub mod tables_game;
pub mod tables_levels;
pub mod path_assets;
pub mod object_life;
pub mod main_loop;
pub mod console_saves;
pub mod data_pilot;
#[cfg(not(test))]
pub mod startup;
// Round 13 of the parallel port (2026-12-21): the list box and the script editor; editor_shared declares what the lanes call of each other.
pub mod editor_shared;
pub mod listbox;
pub mod editor_logic;
pub mod editor_files;
pub mod editor_keep;
pub mod editor_tables;
// Round 17 (2026-12-25): a Save a player can use (backups, packed files, undo); not in the original.
pub mod editor_backup;
pub mod editor_place;
pub mod editor_values;
// Round 20 (2026-12-26, notes/r20-editor.md): the editor's undo and redo, its questions before unsaved changes go; not in the original.
pub mod editor_history;
pub mod editor_undo;
pub mod editor_levels;
pub mod editor_windows;
pub mod editor_world;
// Round 15 (2026-12-23, notes/mp_shared.md): what the multiplayer units do in a single-player game; and, only with --retire mp_stub /
// gr_stub, the placeholders of multiplayer and of Direct3D and Glide.
pub mod mp_shared;
#[cfg(not(test))]
pub mod mp_stub;
#[cfg(not(test))]
pub mod gr_stub;
// Round 14 stage 1 (2026-12-22): the instruments. gl_trace: the Rust GlTrace writer (notes/gl_trace.md).
pub mod gl_trace;
// Round 14 stage 2 (2026-12-22, notes/keys_host.md): the keys host (modern/keys.cpp, experimental/controller.cpp).
pub mod host_keys;
// traces_b: the sound and file traces, the globals image, the start-up lists, the repeatable runs' clock (notes/traces_b.md).
pub mod traces_b;
// Round 14 stage 2: the host lane display (modern/display.cpp, gamma.cpp, host.cpp; notes/display_host.md).
pub mod host_display;
// Round 14 stage 1 (2026-12-22): the instruments in Rust. The table image writer (modern/table_image.cpp; notes/table_image.md).
pub mod table_image;

// Not with std_host: a std exe (the spike, src/rust/game --features std) brings its own panic handler.
#[cfg(not(test))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    // Nothing in this crate panics on its own (no bounds-checked indexing, no unwrap); an integer division by zero
    // or i32::MIN % -1 in grid_hash_bucket would, where the C++ raises the CPU's divide fault. Both end the game.
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

/// The precompiled core of the stable toolchain is built for unwinding and its unwind tables name this personality
/// routine. (A no_std staticlib on stable Rust needs it to link; the alternative, -Zbuild-std, needs nightly.)
/// Corrected 2026-12-23: "never called" was wrong. Windows calls it for every frame that names it when it looks for the
/// handler of a crash and when a longjmp unwinds (the console's error jump), and the compiler gives it to some of our own
/// functions. It returned nothing, so Windows read a leftover register as its answer and the process died without a crash report
/// (round 15 fault F1: `gamestage` without an argument in the --retire build). 1 = ExceptionContinueSearch: nothing to do here.
#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_eh_personality() -> i32 {
    1
}

// Round 13 (2026-12-21, notes/data-move.md): the game's data objects, per unit group (link-build --data). At the end of the file, so
// that the lines above, and with them the library without features, stay as they were.
pub mod data;

// Round 14 (2026-12-22, notes/host-crates.md): the host's foreign interfaces (stage 2) and their checks. At the end of the file, as above.
pub mod host_ffi;
// Round 14 stage 2 (2026-12-22, vk_b; notes/vk_host.md): the Vulkan back end's drawing half (vk_dispatch, vk_draw, vk_tcache,
// vk_scene_level, vk_scene_mesh). ash's Vecs and the texture cache's need alloc (host_ffi/c_alloc.rs is the allocator).
extern crate alloc;
pub mod host_vk_draw;

// Round 14 stage 1 (2026-12-22, notes/ds_trace.md): the DirectSound shims' device log writer (link-build's RUST_DS_TRACE).
pub mod ds_trace;

// Round 14 stage 2 (2026-12-22, notes/gl_host.md): the OpenGL shims' forwarding and gr_opengl_set_pixel_format (link-build's
// RUST_HOST_GL); its pure parts alone for cargo test.
pub mod host_gl;

// Round 14 stage 2 (2026-12-22, notes/vk_host.md): the Vulkan back end's shared state (vk_a with vk_b), and vk_a's device and post passes.
pub mod host_vk_shared;
pub mod host_vk_device;

// Round 21 (2026-12-29, notes/r21-filter.md): [Display] AnisotropicFilter, for both renderers.
pub mod texture_filter;
// Round 22 (2026-12-30, notes/r22-picture.md): [Display] Mipmaps, for both renderers.
pub mod mipmaps;

// Round 14 stage 2 (2026-12-22, notes/movies_host.md): the movie host (modern/bink.cpp's Bink calls, movie_play, movie_blit_frame).
pub mod movies;

// Round 14 stage 2 (2026-12-22, notes/ds_host.md): the DirectSound, ACM, mmio and timer shims' forwarding (link-build's RUST_HOST_DS).
pub mod host_ds;

// Round 14 stage 2 (2026-12-22, notes/jpeg.md): libjpeg 6b's compression path (link-build's RUST_HOST_JPEG).
pub mod host_jpeg;

// Round 14 stage 2 (2026-12-22, notes/features_host.md): the features of experimental/ (except the controller and repro) in Rust.
pub mod features;

// Round 17 (2026-12-25, notes/r17-setwin.md): the settings window (`-settings`, F10), summonerfix-config/config.c in Rust.
pub mod settings;

// Round 19 (2026-12-25, notes/r19-skirmish.md): the battle mode, hero version, and the friendly fire rule of the story and the battles.
pub mod skirmish;
pub mod friendly_fire;

// Round 21 (2026-12-29, notes/r21-shadows.md): [Display] Shadows.
pub mod real_shadows;
// ... and [Display] AmbientShade.
pub mod ambient_shade;
// Round 22 (2026-12-30, notes/r22-glow.md): [Display] Glow.
pub mod glow;

// Round 22 (2026-12-30, notes/r22-look.md): the graphics styles, and the key that shows the original look while it is held.
pub mod look;

// Round 20 (2026-12-26, notes/r20-savecore.md): the save editor's engine (src/saveeditor in Rust), for a screen of the game.
pub mod save_edit;
// ... and that screen (notes/r20-saveedit.md).
pub mod save_screen;
// Round 20 (2026-12-26, notes/r20-mods.md): mods in folders of their own.
pub mod mods;
// Round 20 (2026-12-26, notes/r20-items.md): an item beside what the party member wears; the names of loot nearby.
pub mod item_compare;
pub mod loot_names;
// Round 22 (2026-12-30, notes/r22-photo.md): [Game] PhotoKey, the photo mode.
pub mod photo;

// Round 22 (2026-12-30, notes/r22-map.md): [Game] MapNotes.
pub mod map_notes;
// Round 22 (2026-12-30, notes/r22-story.md): "Continue" in the main menu; what was said, to read again.
pub mod continue_button;
pub mod history;
// Round 23 (2026-12-31, notes/round23-plan.md): [Game] Encyclopedia.
pub mod encyclopedia;

// Round 21 (2026-12-29, notes/r21-text.md): larger text.
pub mod text_size;

// Round 22 (2026-12-30, notes/r22-report.md): [Display] GraphicsCard; -report, -speedtest and the look at the game's files before it starts.
pub mod graphics_cards;
pub mod report;
// Round 22 (2026-12-30, notes/r22-fight.md): health bars over more than the character under the mouse, and a box about the enemy.
pub mod fight_info;

// Round 15 (2026-12-23, notes/round15-rewire.md): C++ callbacks that only adjust their arguments, as Rust; empty without a retired_<m> feature.
#[cfg(not(test))]
pub mod rewire;

// Round 15 stage 2 (2026-12-23, notes/data-move.md): the data objects the retired build no longer takes from C++.
#[cfg(not(test))]
pub mod retired_data;
