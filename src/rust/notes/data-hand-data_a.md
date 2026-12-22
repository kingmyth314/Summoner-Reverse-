# The data move by hand: the groups first, screens and ui (round 13 stage 2, data_a, 2026-12-21)

The `_HAND` objects of three groups of [data-move.md](data-move.md): **first** (wave 1's start-up objects, 51), **screens** (76) and
**ui** (4): 131 objects in 28 units. Start-up device: [startup.md](startup.md). Not original code.

## Summary

- **All 131 done** (Observed, 2026-12-21). 92 get a **constant start value** in their `hand_<unit>.rs`, because their constructor only
  stores constants; 39 are filled before `WinMain` by **12 start-up slots** (`rs_startup_<unit>`, `src/rust/pathfinding/src/startup/`).
- Build `--rust --data first_auto,first_hand,screens_auto,screens_hand,ui_auto,ui_hand`: unresolved 0, multiply defined 0.
- **data-check:** 955 of 955 the same, none NOT COMPARED (after a fix of the tool, below).
- **init-order**, settled against the build: the 106 initialisers both have run in the same order; 14 units have none left (all their
  objects are constants now); the 13 units with a slot hold nothing else in their `_GLOBAL__sub_I_`.
- **start-up lists** at `WinMain`: 13 command-line parameters, 149 console commands, 0 windows, identical element by element.
- **Strict VC6 sweep** of the 12 units with a slot: 405 matched, 0 lost.
- **globals image:** at `WinMain` 0 objects differ; after `GameInit` only the three every `--rust` build has (below). The state trace of
  the 120 frames is identical.
- **Planted faults** (a wrong start value per group, a swapped registration for first and screens): 5 of 5 caught by the globals image; the start-up lists and data-check do not see them (below).

## What each object became

| Kind | Objects | How |
|---|---|---|
| `RealtimeTimer`, `GameTimer` (alone or in `ai_profile`, `hud_portrait_slot`, `mouse_button`) | 23 | start value -1 (their constructor stores -1) |
| `Color` (one of them an array of two) | 26 | start value r, g, b, a (`Color::Color` stores the four bytes) |
| `gr::Mode` (vsdk/gr.cpp) | 30 | start value: the six 5-bit fields, `texture_source` lowest, `fog_type` highest (the inline constructor) |
| `Mempool ip_general_mempool[19]` | 1 | start value: `Mempool::Copy` = name, the buffer's address (the AUTO statics `ip_general_buffers`, `ip_level_buffer`, `ip_info_popup_buffer` by their exported names), size, offset 0 |
| `StringPool feedback_string_pool(buffer, 0x1400, false)` | 1 | start value (`Init`: buffer, size, `allocated` 0; `count` stays 0) |
| `tutorial_entries[5]` | 1 | start value: the C++ initialiser reads `tutorial_box_pos` and `tutorial_box_width` at `resolution_index`, which is 0 before `WinMain` (`game/summoner.cpp`): x, y, w of the 640 layout |
| `tutorial_*_pages`, `tutorial_box_width`, `tutorial_box_pos` | 7 | the tool's values were already right (a page is the address of its `localize_strings` slot); comments only |
| `character_instance ui_character_instance` | 1 | zero (its constructor is a `memset` 0) |
| two clang-split function statics of `vsdk/unnamed_ix_0x53ac20.cpp` | 2 | zero (`vector3`'s constructor is empty); unchanged |
| `ui_tooltip_timer`, `ui_window_sentinel` | 2 | helper_b's `startup/ui_manager.rs` (stage 1), unchanged |
| console commands | 25 | `rs_startup_<unit>` through `startup_c_console_command`, callbacks by their public names |
| `StringPool spell_string_pool(0x3000)` | 1 | `startup_c_string_pool_size` (it allocates) |
| `conversation_db`, `conversation_active`, the two dialogue boxes, the load screen's window, spare window, two list boxes, static and two buttons | 11 | `startup_c_<class>` (helper_b, 7db00bf0): the C++ constructor in place, so the virtual tables stay the C++'s |

The slots (C++, `#ifdef RUST_DATA_<GROUP>_HAND`, after the unit's last object that code fills): `ai`, `spells`, `console`, `gr` (first);
`conversation`, `conversationctl`, `automap`, `tutorial`, `dialogue_box`, `game_input`, `interface`, `loadgame_states` (screens); ui uses
helper_b's `ui_manager` slot. Each fills its objects in the unit's definition order. The guards were right; no guard was changed.

**A constant start value is there before any initialiser runs**, where the C++ object was zero until its own initialiser. An
initialiser of another unit that read one of these objects at start-up would see the value earlier (Inferred: none does; the lists and
the globals image at `WinMain` are identical).

## The checks (Observed, 2026-12-21)

- **data-check** first reported all 76 start-up objects of these groups that code used DIFFERENT: "the reference code uses it, the build's
  C++ does not refer to the Rust name". The only use was the unit's static initialiser (or its `__dtor_` exit destructor), which the hand
  object replaces. The rule now skips uses inside `_GLOBAL__sub_I_*`, `__cxx_global_var_init*` and `__dtor_*` of the reference (23c792e6;
  helper_a took it into its own version, c6fe1e15, merged here). Then 955 of 955 the same; 129 start-up objects are compared for size,
  alignment and kind only (their values are the globals image's). The reference objects were data_b's `--data-ref` build (20:49), whose
  sources of these 28 units equal 9c0bf91c's (compared file by file).
- **init-order.mjs** settled (`--define SETTLE_UNINIT`, build/da-set) against the build (build/da-d1): "same order of the 106 initialisers both
  have (A 120, B 113)". Only in the settled build: the 13 units whose objects are all constants (mouse, gamesound, item_paging, assess,
  buysell, credits, hud, inventory, journal, pickup, saveload, status, item_info_popup) and the localize unit (a `--rust` difference). Only in
  the build: 5 Rust glue units, `vsdk/matrix.cpp` and `level_script_ionaext.cpp` (`--rust` differences). `level_script_eleh.cpp`'s timer is
  not in the plain build.
- **The game** (slot 0, `testsaves/04-undead-rider.sav`, `tools/repro/undead-rider.txt`, 120 frames, `--globalsimage --startuplists`; R13\data_a\run1):
  - `startup-lists-diff.mjs`: cmdline 13, command 149, window 0, "the same in the same order";
  - `trace-diff.mjs`: identical, 120 frames;
  - `globals-image-diff.mjs`: point 0 (`winmain`) 3,385 objects in both, 3,378 identical, **0 differ** (one other size, `item_obj_pool`, and
    the "only in" lists: Rust-build objects); point 1 (`init`) 3 differ: `localize_strings`, `os_msg_handlers`, `install_path` (the exe's
    name), all `--rust` against C++, none of these groups'.
</content>
</invoke>

## Planted faults (Observed, 2026-12-21; never committed)

One fault exe for the three groups (`--out build/da-fault`, its own cargo target; nothing else of this feature set was queued; the edits
were reverted right after the link, the patch is R13\data_a\faults.patch). Run as above against the settled build, slot 0, R13\data_a\runf.

| Group | Fault | globals image (`winmain` and `init`) | start-up lists | state trace | data-check |
|---|---|---|---|---|---|
| first | wrong start value: `gr_mode_shadow` 0x118c41 to 0x118c42 | `gr_mode_shadow: +0 418c1100 / 428c1100` | same | identical | same |
| first | swapped registration: `ccmd_level_fog` built as `alpha_fog` and the reverse (startup/gr.rs) | both objects (name, help, callback) and `Console_commands` (+56, +440: the list's links) | **same** | identical | same |
| screens | wrong start value: `ui_color_gold` r 212 to 213 | `ui_color_gold: +0 d4a533ff / d5a533ff` | same | identical | same |
| screens | swapped registration: `ccmd_map_grid` / `ccmd_map_mask` (startup/automap.rs) | both objects and `Console_commands` +528 | **same** | identical | same |
| ui | wrong start value: `mouse_buttons_live` timers -1 to 0 | `mouse_buttons_live: +8, +24, +40` | same | identical | same |

All five caught, by the globals image only. Three limits seen:
- **The start-up lists do not see a swap of console commands:** the console keeps its list sorted by name and the lists file names each
  element by name and callback, so two objects that swap their commands give the same list. Only the globals image sees which object holds
  which command (unlike the command-line parameters, whose list keeps the order of registration: helper_b's swap was seen there).
- **data-check does not compare the bytes of a start-up object**, even when its hand value is now a constant (129 such here): a wrong
  constant passes it. The globals image is the check for them.
- ui has no registration of its own (its two objects with code are helper_b's `ui_manager` slot, checked in stage 1), so it had no swap.
