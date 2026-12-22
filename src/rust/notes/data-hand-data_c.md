# The data move by hand: the groups party, scene, gr, anim and engine (round 13, stage 2, data_c, 2026-12-21)

The `_HAND` objects of five unit groups ([data-move.md](data-move.md), [startup.md](startup.md)): 132 objects in 40 units. Not original code.

## Summary

- **All 132 done** (Observed in the source, 2026-12-21): no `// BY HAND` placeholder is left in `src/rust/pathfinding/src/data/{party,scene,gr,anim,engine}/hand_*.rs`.
- **Three kinds of object:**
  - **Console commands and command-line parameters (80: 69 commands, 10 parameters, the list head):** registered in the unit's definition order by the unit's
    `rs_startup_<unit>` (`src/rust/pathfinding/src/startup/<unit>.rs`), through the C++ constructors of the device
    (`startup_c_console_command`, `startup_c_cmdline_param`).
  - **Objects with a virtual table (7):** `gameplay_help_window` (ui_window), `living_list` and `living_list_inactive` (Character),
    `obj_active_list` (obj(0)), `the_cutscene` (its 50 camera sequences have one), `fx_active_list` and the 48 `fx_pool` records
    (effect_object): built by their C++ constructor from the slot (`startup_c_character`, `startup_c_obj`, `startup_c_cutscene`,
    `startup_c_effect_object`, added to `modern/rust_startup.cpp` on this branch: helper_b's file, R13 helper_b/requests.md).
  - **Everything else (40):** a constructor that only stores constants (GameTimer, RealtimeTimer, File, Player, the pools, the matrices,
    lights, timers inside records): the value is the Rust static's start value, and needs no code. 12 of them are all zeros. Also `Summoner_options`, whose defaults helper_b's `rs_startup_summoner` stores (kept).
  - **Computed (3):** `loading_bar_corners` (from `gr_screen_width()` / `gr_screen_height()`, 0 before WinMain) and the two
    `shadow_exp_*` floats (`exp(shadow_float_59cd98)`): computed in the slot, as the C++ did.
- **`resolution_table`** (game/summoner.cpp): its guard written by hand (the statement holds `#ifdef FIXED_BUILD`); the Rust value was the
  tool's.
- **The C++ side:** one `STARTUP_SLOT(<unit>)` per unit with code to run (25 new, after the unit's last start-up object, under
  `#ifdef RUST_DATA_<GROUP>_HAND`); `summoner.cpp` and `combat.cpp` had theirs (helper_b). Units whose objects are all constant start
  values (gametarget, items, effectstream, cutscene_camera, cutscene_script, decals, character, matrix, attached_lights, packfile, ds,
  sound_emitter, vfile) have no initialiser left: their `_GLOBAL__sub_I_` leaves the start-up order.
- My `startup/<unit>.rs` modules are compiled only with their group's HAND feature (`#[cfg(feature = "data_<group>_hand")]` in
  `startup.rs`): three of them name file statics that exist only with the group on.

## How the values were found

The constructors were read in the C++, and the settled build's globals image at WinMain (`repro-run --globalsimage`, the Undead Rider
load) was read object by object as an oracle before writing (a dump script of the lane, not committed). Examples (Observed, 2026-12-21):
`game_camera` +0x134 1.0, +0x138 0.8, +0x19c 73.74, +0x1e4 -1; each `decal_record` -1 at +0 and +4; each `blob_shadow` 0x20 at +0x78 (its
shadow_record's shadow bit); `attached_light` reset: orient w 1.0, intensity 1.0, range_far 40.0, type 0.

## Checks (Observed, 2026-12-21)

One build with all five groups on: `--config experimental --compiler clang --arch x64 --rust --data
party_auto,party_hand,scene_auto,scene_hand,gr_auto,gr_hand,anim_auto,anim_hand,engine_auto,engine_hand` (exe suffix
`-data-10groups-ed138a`): unresolved 0, multiply defined 0. Reference: the settled build (`--define SETTLE_UNINIT`) of the same commit.

| Check | Result |
|---|---|
| `data-check.mjs --build` (helper_a's c6fe1e15 rules) | 1,042 of 1,042 the same, 0 not compared; 131 start-up objects (size, alignment, kind only), 70 padded |
| `init-order.mjs` settled against the build | the 107 initialisers both have in the same order; only in settled: the 12 units of this lane left without an initialiser (gametarget, items, effectstream, decals, cutscene_script, cutscene_camera, character, file_packfile, attached_lights, ds, sound_emitter, vfile) and localize (`--rust` itself, also against main's `--rust`); `matrix.cpp`'s, present in `--rust`, is gone too; only in the build: the glue units and two level scripts, as in `--rust` |
| `startup-lists-diff.mjs` at WinMain (Undead Rider load, 120 frames, one folder) | 13 command-line parameters, 149 console commands (callbacks by name), 0 windows: identical element by element |
| `globals-image-diff.mjs`, winmain and init | 3,379 of 3,385 identical, 0 differ at both points; all 132 HAND objects are among the 1,064 objects compared C++ against Rust; the one "other size" (`item_obj_pool`) and the localize objects only in settled are `--rust`'s, not the data's |
| the state trace of the same 120 frames | identical |
| strict sweep of the 26 C++ units changed (25 slots, summoner.cpp) | 912 matched, 0 lost |
| the callbacks | the 69 `_Z...` callbacks the Rust registers are exactly the ones the `--rust` reference objects' initialisers referenced (relocations of `_GLOBAL__sub_I_*` in the `--data-ref` build) |

**Planted faults** (two fault builds in their own folder and cargo target, never committed; sources restored before anything else
was built):

| Group | Wrong start value | Caught by | Registration fault | Caught by |
|---|---|---|---|---|
| party | `chain_attack_timer` -1 to -2 | globals image (`ffffffff / feffffff`) | `-eax` and `-pack` swapped in `rs_startup_summoner` | start-up lists ("element 6 ... the same elements in another order"), globals image (four parameters' links) |
| scene | `levelrender_lights` range_far 40 to 41 | globals image (16 words) | `ccmd_snow`'s help text | start-up lists, globals image |
| gr | `bm_name_string_pool` max_length 0x10000 to 0x10001 | globals image | `ccmd_zmax`'s name "zmaxx" | start-up lists, globals image |
| anim | `effects_mempool` name "Effectz" | globals image | `ccmd_dump_mesh_frames`'s callback a wrapper | start-up lists (callback name), globals image |
| engine | `ds_channels[5].fade_timer` -1 to 0 | globals image | `-nosound` registered as "-nosounds" | start-up lists, globals image |

- **data-check does not see a start-up object's value** (Observed: 1,042 the same on the fault build too): for these objects the globals
  image is the check, as data-move.md says.
- **A swap of two console commands of one unit is invisible, and harmless** (Observed: `flece`/`jekhar` in gameplay, `lod_dist`/`main_lod_dist`
  in render_scene, `far_min`/`far_max` in gr_3d, all three swapped in the first fault build: start-up lists and globals image
  identical). The console keeps its list sorted by name, so the order of registration leaves no trace (Inferred: nothing else depends on it).
  Command-line parameters are appended in order, so a swap there is caught (above). Only game/summoner.cpp (party) registers more than one
  parameter in a unit; the scene, gr, anim and engine units register at most one parameter, so their registration fault was a wrong
  registration instead.

## What is left

- **Acceptance** by the game agent on the set of 30 (`R13\game\requests.md`).
- **The merge with helper_b's 91e210a8:** the same four `startup_c_*` (same names and signatures) are on helper_b's branch: take
  helper_b's `rust_startup.cpp` and `startup.rs`, keep this lane's `#[cfg]`-gated `pub mod` lines.
- **engine_hand needs engine_auto** (Inferred from the code): `file_string_pool` and `cmdline_param_nosound` point at file statics
  that are exported only by the AUTO half (`vsdk_unnamed_vfile_0x5128b0$...`, `vsdk_unnamed_snd_0x5204c0$...`); `cmdline_params` is
  exported by the HAND half itself. Built only with both halves on.
- Not built: `--rust-check` and `--retire` with these groups (the brief asks for `--rust --data` only).
