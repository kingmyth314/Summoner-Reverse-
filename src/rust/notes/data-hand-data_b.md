# The hand objects of the groups bosses, levels and ai (round 13, stage 2, data_b, 2026-12-21)

The `_HAND` objects of three groups of the data move ([data-move.md](data-move.md)), through the start-up device
([startup.md](startup.md)). Not original code.

## Summary

- **94 objects, all done** (bosses 52, levels 34, ai 8): every one was a start-up object (no split or unreadable statement in
  these groups).
- **47 console commands and `containers[40]`** are filled at start-up by `rs_startup_<unit>` (`src/rust/pathfinding/src/startup/<unit>.rs`),
  called from one `STARTUP_SLOT(<unit>)` in each of their **21 units**, under `#ifdef RUST_DATA_<GROUP>_HAND`, after the unit's last start-up
  object. The commands in each unit's definition order; the containers in index order through `startup_c_container` (placement `new container`,
  `modern/rust_startup.cpp`, helper_b 91e210a8).
- **46 objects have their constructor's result as their Rust start value** (no code at start-up): 27 `GameTimer`s (-1), 10 boss structs and
  three arrays of records with timers inside (each timer -1, the rest zero; written by a script from the hand files' types), `handle_slots`
  (also `handle = -1`), `script_objects[200]`, the three level-script `StringPool`s (`{buffer, false, size, 0, 0}`, the buffer by address)
  and `savegame_state` (its constructor stores only zeros).
- **13 units lose their static initialiser** (all their start-up objects are constant now): boss_ai, handleslots, murod, murod_oni and nine
  level scripts (ikaemosl2, iona_ext2, ionaext, jadetemple, khosani_lab, lenele3d, lpalaceint, sewers, wolong_caverns).

## Checks (Observed, 2026-12-21)

Build `--rust --data bosses_auto,bosses_hand,levels_auto,levels_hand,ai_auto,ai_hand` (code d1): unresolved 0, multiply defined 0.
References: settled = the game agent's `Sum-r13w2set.exe` (3ef9368b; no source change of the settled build up to 9c0bf91c: only notes,
`tools/` and five `modern/rust_*.cpp` the settled build does not compile, Inferred), `--rust` = `Sum-r13w2rust.exe` (same commit).

| Check | Result |
|---|---|
| `data-check.mjs --build` (with helper_a's c6fe1e15) | 558 objects: 557 the same (94 start-up: size, alignment, kind), 1 different: `ls_wolongcaverns_ptrap_pos`, an AUTO object (alignment C++ 8, Rust 16; helper_a's, reported). Before c6fe1e15 the 47 commands, the three buffers and `level_script_stringpool` were false "the reference code uses it" (the only user was the reference's own initialiser) |
| `init-order.mjs` `--rust` against d1 | the same order of the 114 initialisers both have; only in `--rust`: the 13 units above; each of the 21 slot units' `_GLOBAL__sub_I_` calls only its `rs_startup_<unit>` (disassembly of the objects) |
| exit destructors | none left for the 94 objects (the map: `--rust` has 4, the containers and three string pools) |
| `startup-lists-diff.mjs` settled / `--rust` against d1 | identical: 13 command-line parameters, 149 console commands with their callbacks, 0 windows |
| globals image, settled against d1 | `winmain`: 3,385 objects in both, 3,379 identical, 0 differ (2 other size and 6 narrowed are not ours, the same against `--rust`); `init`: 3 differ, the usual settled/`--rust` ones (`localize_strings`, `os_msg_handlers`, `install_path`) |
| globals image, `--rust` against d1 | `winmain` and `init`: only the Rust modules' call counters differ (`GameTimer` and `tentacle_slot` constructors and `savegame()` no longer called: they are start values now) and a Rust switch table's relative words; the 21 slots are new statics of d1 |
| state trace, 120 frames of `04-undead-rider.sav` | identical, settled and `--rust` against d1 |
| strict sweep of the 21 units | 693 matched, 0 lost |

Rechecked after merging helper_a c6fe1e15 / 40d96ca4 (data-check rules) and helper_b 91e210a8 (`startup_c_container`), build d2: data-check
558 of 558 the same (1 with a larger alignment in Rust, accepted by 40d96ca4), init order as above, start-up lists identical, globals image
`winmain` 3,379 identical and 0 differ against settled, state trace identical.

The ccmd texts were also compared with the C++ definitions by a script: 53 calls (with combat's and summoner's), 0 differ.

## Planted faults

Six faults, one wrong start value and one swapped registration per group, in one gate exe (`--out build/db-gate`, its own cargo
folder; never committed; no other build of this feature set queued meanwhile), run beside the clean exe in one folder (Observed, 2026-12-21):

| Group | Fault | globals image at `winmain` | start-up lists | data-check | state trace |
|---|---|---|---|---|---|
| bosses | `tiger.reposition_timer` 0 instead of -1 | `tiger: +208 ffffffff / 0` | same | same | same |
| bosses | `ccmd_tiger_stage` and `ccmd_tiger_unlink` registered with each other's name, help and callback | both objects differ (3 words each), and `Console_commands` points to the other object | same | same | same |
| levels | `level_script_stringpool` max_length 0x5001 | `+8 0x5000 / 0x5001` | same | same | same |
| levels | `ccmd_savegame` / `ccmd_loadgame` swapped the same way | both objects and `Console_commands` | same | same | same |
| ai | `handle_slots[i].handle` 0 instead of -1 | 8 words, one per slot | same | same | same |
| ai | `ccmd_Turn_anims` / `ccmd_turn_scaler` swapped the same way | both objects (and `Console_commands`) | same | same | same |

All six are caught, all by the globals image only. The start-up lists list each command by name and callback in the sorted list, so an
object swap is invisible there (the game itself would not notice it either: each name still runs its own callback; Inferred). A swap of two
calls' order alone changes nothing at all: the command list is sorted by name and the objects hold no link (Inferred from the 24-byte
`console_command` and the identical lists of the clean build). data-check compares start-up objects by size, alignment and kind only.

## What is left

- The StringPool start values name the buffers as `extern` statics, so `levels_hand` needs the buffers' external names: they have them in C++
  and, with `levels_auto`, in the generated Rust. A build with `levels_hand` and not `levels_auto` was not made (Inferred: links).
- The acceptance on the set of 30 (game agent).
