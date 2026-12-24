//! The Rust port of Summoner's pathfinding (docs/future/rust-port.md), for the 64-bit player build only:
//! - `pfgeom`: the pathfinding geometry unit (game/unnamed_pfgeom_0x4a4ee0.cpp), the pilot (2026-12-12);
//! - `search`: the runtime part of the pathfinding unit (game/pathfinding.cpp: the sweeps and the slide, the
//!   visibility marking, the A* search, the path smoothing and the path-node pool), the second module (2026-12-12).
//!
//! One static library (`libpathfinding.a`), so the game links one copy of `core` and one panic handler, and the
//! search calls the geometry functions as plain Rust calls. The C++ stays the reference for both: `tools/link-build.mjs
//! --rust` links this library and forwards the C++ names to it, `--rust-check` runs both sides and compares. Until
//! 2026-12-12 (the pilot) the crate was src/rust/pfgeom with the geometry unit as its root.
//!
//! The feature `search` (on by default) builds the second module. The pilot's differential test
//! (tools/pfgeom-difftest.mjs) builds without it, because the search refers to C++ globals and shims that test does
//! not link.

#![cfg_attr(not(any(test, feature = "std_host")), no_std)]

// The shared helpers of every module (2026-12-13): the aligned counters (rs_counters!) and the rounding helpers.
// First, so its macro is visible in the modules below.
#[macro_use]
pub mod glue;
// Round 15 stage 1 (2026-12-23, notes/harness_r15.md): the host's settings and log for the instruments; rand, the clock, the alloc
// note, the planted crash and the host trace.
#[cfg(feature = "search")]
pub mod host_api;
#[cfg(feature = "repro_host")]
pub mod repro_host;
pub mod pfgeom;
#[cfg(feature = "search")]
pub mod search;
// Round 1 of the parallel port (2026-12-13): one module per slot, each in its own file (see src/rust/notes/).
#[cfg(feature = "search")]
pub mod combat;
#[cfg(feature = "search")]
pub mod ghost_rider;
#[cfg(feature = "search")]
pub mod camera;
#[cfg(feature = "search")]
pub mod matrix;
#[cfg(feature = "search")]
pub mod khosani_lab;
// Round 2 of the parallel port (2026-12-13).
#[cfg(feature = "search")]
pub mod localize;
#[cfg(feature = "search")]
pub mod party_inventory;
#[cfg(feature = "search")]
pub mod ai_think;
#[cfg(feature = "search")]
pub mod gametarget;
#[cfg(feature = "search")]
pub mod phoenix;
// Round 3 of the parallel port (2026-12-14).
#[cfg(feature = "search")]
pub mod ai;
#[cfg(feature = "search")]
pub mod ai_combat;
#[cfg(feature = "search")]
pub mod ai_move;
#[cfg(feature = "search")]
pub mod boss_ai;
#[cfg(feature = "search")]
pub mod serpent;
#[cfg(feature = "search")]
pub mod tiger;
#[cfg(feature = "search")]
pub mod small_bosses;
#[cfg(feature = "search")]
pub mod player;
#[cfg(feature = "search")]
pub mod items;
#[cfg(feature = "search")]
pub mod vecquat;
#[cfg(feature = "search")]
pub mod character_instance;
#[cfg(feature = "search")]
pub mod objects;
#[cfg(feature = "search")]
pub mod ai_groups;
#[cfg(feature = "search")]
pub mod characters;
// Round 4 of the parallel port (2026-12-15).
#[cfg(feature = "search")]
pub mod avoidance;
#[cfg(feature = "search")]
pub mod goals_doors;
#[cfg(feature = "search")]
pub mod spells;
#[cfg(feature = "search")]
pub mod gameplay;
#[cfg(feature = "search")]
pub mod pyrul_machival;
#[cfg(feature = "search")]
pub mod late_bosses;
#[cfg(feature = "search")]
pub mod tentacle;
#[cfg(feature = "search")]
pub mod evil_joseph;
#[cfg(feature = "search")]
pub mod skeleton;
#[cfg(feature = "search")]
pub mod cutscene;
// Round 5 of the parallel port (2026-12-15).
#[cfg(feature = "search")]
pub mod characterinfo;
#[cfg(feature = "search")]
pub mod visibility_states;
#[cfg(feature = "search")]
pub mod conversation;
#[cfg(feature = "search")]
pub mod fx;
#[cfg(feature = "search")]
pub mod effect_mem;
#[cfg(feature = "search")]
pub mod vfx;
#[cfg(feature = "search")]
pub mod parse_strings;
#[cfg(feature = "search")]
pub mod ca_mesh;
#[cfg(feature = "search")]
pub mod mainmenu;
#[cfg(feature = "search")]
pub mod registry;
// Round 6 of the parallel port (2026-12-16).
#[cfg(feature = "search")]
pub mod ls_core;
#[cfg(feature = "search")]
pub mod ls_common;
#[cfg(feature = "search")]
pub mod ls_lenele;
#[cfg(feature = "search")]
pub mod ls_world;
#[cfg(feature = "search")]
pub mod ls_iona;
#[cfg(feature = "search")]
pub mod ls_wolong;
#[cfg(feature = "search")]
pub mod ls_temples;
#[cfg(feature = "search")]
pub mod harness;
// Round 14 stage 1 (2026-12-22, notes/traces_a.md): the screen trace, GrTrace and PixTrace writers.
#[cfg(feature = "traces_a")]
pub mod traces_a;
#[cfg(feature = "search")]
pub mod ui_screens;
// Round 7 of the parallel port (2026-12-16).
#[cfg(feature = "search")]
pub mod game_misc;
#[cfg(feature = "search")]
pub mod engine_misc;
#[cfg(feature = "search")]
pub mod vfile;
#[cfg(feature = "search")]
pub mod files;
#[cfg(feature = "search")]
pub mod mem_time;
#[cfg(feature = "search")]
pub mod input_os;
#[cfg(feature = "search")]
pub mod ui_gadget;
#[cfg(feature = "search")]
pub mod ui_widgets;
// Round 8 of the parallel port (2026-12-17).
#[cfg(feature = "search")]
pub mod ui_window;
#[cfg(feature = "search")]
pub mod ui_core;
#[cfg(feature = "search")]
pub mod hud;
#[cfg(feature = "search")]
pub mod dialogue;
#[cfg(feature = "search")]
pub mod inventory;
#[cfg(feature = "search")]
pub mod shops;
#[cfg(feature = "search")]
pub mod status;
#[cfg(feature = "search")]
pub mod skill_spell;
// Round 9 of the parallel port (2026-12-17, evening).
#[cfg(feature = "search")]
pub mod saveload;
#[cfg(feature = "search")]
pub mod options;
#[cfg(feature = "search")]
pub mod automap;
#[cfg(feature = "search")]
pub mod side_screens;
#[cfg(feature = "search")]
pub mod sound_lib;
#[cfg(feature = "search")]
pub mod ds_layer;
#[cfg(feature = "search")]
pub mod sndstream;
#[cfg(feature = "search")]
pub mod game_sound;
// Round 10 of the parallel port (2026-12-18).
#[cfg(feature = "search")]
pub mod render_scene;
#[cfg(feature = "search")]
pub mod scene_effects;
#[cfg(feature = "search")]
pub mod level_load;
#[cfg(feature = "search")]
pub mod lights;
#[cfg(feature = "search")]
pub mod gr3d;
#[cfg(feature = "search")]
pub mod gr2d;
#[cfg(feature = "search")]
pub mod vfx_lines;
// Round 11 of the parallel port (2026-12-19).
#[cfg(feature = "search")]
pub mod gl_backend;
#[cfg(feature = "search")]
pub mod bitmaps;
#[cfg(feature = "search")]
pub mod levelrender;
#[cfg(feature = "search")]
pub mod char_harm;
#[cfg(feature = "search")]
pub mod char_motion;
#[cfg(feature = "search")]
pub mod char_records;
// Round 12 of the parallel port (2026-12-20).
#[cfg(feature = "search")]
pub mod allocators;
#[cfg(feature = "search")]
pub mod file_objects;
#[cfg(feature = "search")]
pub mod tables_game;
#[cfg(feature = "search")]
pub mod tables_levels;
#[cfg(feature = "search")]
pub mod path_assets;
#[cfg(feature = "search")]
pub mod object_life;
#[cfg(feature = "search")]
pub mod main_loop;
#[cfg(feature = "search")]
pub mod console_saves;
#[cfg(feature = "search")]
pub mod data_pilot;
#[cfg(all(feature = "search", not(test)))]
pub mod startup;
// Round 13 of the parallel port (2026-12-21): the list box and the script editor; editor_shared declares what the lanes call of each other.
#[cfg(feature = "search")]
pub mod editor_shared;
#[cfg(feature = "search")]
pub mod listbox;
#[cfg(feature = "search")]
pub mod editor_files;
#[cfg(feature = "search")]
pub mod editor_windows;
#[cfg(feature = "search")]
pub mod editor_world;
// Round 15 (2026-12-23, notes/mp_shared.md): what the multiplayer units do in a single-player game; and, only with --retire mp_stub /
// gr_stub, the placeholders of multiplayer and of Direct3D and Glide.
#[cfg(feature = "search")]
pub mod mp_shared;
#[cfg(all(feature = "retired_mp_stub", not(test)))]
pub mod mp_stub;
#[cfg(all(feature = "retired_gr_stub", not(test)))]
pub mod gr_stub;
// Round 14 stage 1 (2026-12-22): the instruments. gl_trace: the Rust GlTrace writer (notes/gl_trace.md).
#[cfg(feature = "gl_trace")]
pub mod gl_trace;
// Round 14 stage 2 (2026-12-22, notes/keys_host.md): the keys host (modern/keys.cpp, experimental/controller.cpp).
#[cfg(feature = "host_keys")]
pub mod host_keys;
// traces_b: the sound and file traces, the globals image, the start-up lists, the repeatable runs' clock (notes/traces_b.md).
#[cfg(feature = "traces_b")]
pub mod traces_b;
// Round 14 stage 2: the host lane display (modern/display.cpp, gamma.cpp, host.cpp; notes/display_host.md).
#[cfg(feature = "host_display")]
pub mod host_display;
// Round 14 stage 1 (2026-12-22): the instruments in Rust. The table image writer (modern/table_image.cpp; notes/table_image.md).
#[cfg(feature = "table_image")]
pub mod table_image;

// Not with std_host: a std exe (the spike, src/rust/game --features std) brings its own panic handler.
#[cfg(not(any(test, feature = "std_host")))]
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
#[cfg(not(any(test, feature = "std_host")))]
#[no_mangle]
pub extern "C" fn rust_eh_personality() -> i32 {
    1
}

// Round 13 (2026-12-21, notes/data-move.md): the game's data objects, per unit group (link-build --data). At the end of the file, so
// that the lines above, and with them the library without features, stay as they were.
#[cfg(feature = "data")]
pub mod data;

// Round 14 (2026-12-22, notes/host-crates.md): the host's foreign interfaces (stage 2) and their checks. At the end of the file, as above.
pub mod host_ffi;
// Round 14 stage 2 (2026-12-22, vk_b; notes/vk_host.md): the Vulkan back end's drawing half (vk_dispatch, vk_draw, vk_tcache,
// vk_scene_level, vk_scene_mesh). ash's Vecs and the texture cache's need alloc (host_ffi/c_alloc.rs is the allocator).
#[cfg(feature = "host_vulkan")]
extern crate alloc;
#[cfg(feature = "host_vk_draw")]
pub mod host_vk_draw;

// Round 14 stage 1 (2026-12-22, notes/ds_trace.md): the DirectSound shims' device log writer (link-build's RUST_DS_TRACE).
#[cfg(feature = "ds_trace")]
pub mod ds_trace;

// Round 14 stage 2 (2026-12-22, notes/gl_host.md): the OpenGL shims' forwarding and gr_opengl_set_pixel_format (link-build's
// RUST_HOST_GL); its pure parts alone for cargo test.
#[cfg(feature = "host_gl")]
pub mod host_gl;
#[cfg(all(test, not(feature = "host_gl")))]
#[path = "host_gl/pure.rs"]
mod host_gl_pure;

// Round 14 stage 2 (2026-12-22, notes/vk_host.md): the Vulkan back end's shared state (vk_a with vk_b), and vk_a's device and post passes.
#[cfg(feature = "host_vulkan")]
pub mod host_vk_shared;
#[cfg(feature = "host_vk_device")]
pub mod host_vk_device;

// Round 14 stage 2 (2026-12-22, notes/movies_host.md): the movie host (modern/bink.cpp's Bink calls, movie_play, movie_blit_frame).
#[cfg(feature = "host_movies")]
pub mod movies;

// Round 14 stage 2 (2026-12-22, notes/ds_host.md): the DirectSound, ACM, mmio and timer shims' forwarding (link-build's RUST_HOST_DS).
#[cfg(feature = "host_ds")]
pub mod host_ds;

// Round 14 stage 2 (2026-12-22, notes/jpeg.md): libjpeg 6b's compression path (link-build's RUST_HOST_JPEG).
#[cfg(feature = "host_jpeg")]
pub mod host_jpeg;

// Round 14 stage 2 (2026-12-22, notes/features_host.md): the features of experimental/ (except the controller and repro) in Rust.
#[cfg(feature = "host_features")]
pub mod features;

// Round 15 (2026-12-23, notes/round15-rewire.md): C++ callbacks that only adjust their arguments, as Rust; empty without a retired_<m> feature.
pub mod rewire;

// Round 15 stage 2 (2026-12-23, notes/data-move.md): the data objects the retired build no longer takes from C++.
#[cfg(all(any(feature = "retired_data", feature = "retired_main_loop"), not(test)))]
pub mod retired_data;
