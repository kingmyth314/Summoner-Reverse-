# The data move by hand: the groups party, scene, gr, anim and engine (round 13, stage 2, data_c, 2026-12-21)

The `_HAND` objects of five unit groups ([data-move.md](data-move.md), [startup.md](startup.md)): 132 objects in 40 units. Not original code.

## Summary

- **All 132 done** (Observed in the source, 2026-12-21): no `// BY HAND` placeholder is left in `src/rust/pathfinding/src/data/{party,scene,gr,anim,engine}/hand_*.rs`.
- **Three kinds of object:**
  - **Console commands and command-line parameters (82):** registered in the unit's definition order by the unit's
    `rs_startup_<unit>` (`src/rust/pathfinding/src/startup/<unit>.rs`), through the C++ constructors of the device
    (`startup_c_console_command`, `startup_c_cmdline_param`).
  - **Objects with a virtual table (7):** `gameplay_help_window` (ui_window), `living_list` and `living_list_inactive` (Character),
    `obj_active_list` (obj(0)), `the_cutscene` (its 50 camera sequences have one), `fx_active_list` and the 48 `fx_pool` records
    (effect_object): built by their C++ constructor from the slot (`startup_c_character`, `startup_c_obj`, `startup_c_cutscene`,
    `startup_c_effect_object`, added to `modern/rust_startup.cpp` on this branch: helper_b's file, R13 helper_b/requests.md).
  - **Everything else (40):** a constructor that only stores constants (GameTimer, RealtimeTimer, File, Player, the pools, the matrices,
    lights, timers inside records): the value is the Rust static's start value, and needs no code. 16 of them are all zeros.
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

## Checks

(filled in below as they ran)
