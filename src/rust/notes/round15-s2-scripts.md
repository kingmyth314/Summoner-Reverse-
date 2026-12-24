# Round 15, stage 2: the script modules' glue leaves the retired build (s2_scripts, 2026-12-23)

Modules: `ls_core`, `ls_common`, `ls_temples`, `ls_world`, `ls_lenele`, `ls_wolong`, `ls_iona`, `khosani_lab`, `conversation`, `cutscene`,
`evil_joseph`, `tables_game`, `tables_levels`, `path_assets`, `localize`, `parse_strings`. In `link-build --retire all` their 16 files
`src/decomp/modern/rust_<m>.cpp` compile to nothing; every other build is unchanged.

## What stands where now

| Was C++ | Now |
|---|---|
| the callbacks (Rust into the C++ game) that adjust arguments, read a field or do a little work | `src/rust/pathfinding/src/rewire/<m>.rs`, one function of the same symbol each, the C++ line above it. Kinds `field` and `abi` written by `tools/glue-rewire.mjs --apply`, the rest by hand |
| the public C++ names (C++ into the Rust), one jump each | linker aliases, `tools/retire-aliases.tsv` (623 rows: module, name as lld's map has it, symbol, Rust export), read by `tools/link-build.mjs`. The address table gets its rows from the same list, so agent commands such as `callt` keep their addresses. The aliases go to the linker in a response file (`retire-args.rsp`) |
| `localize_init`, `localize_level_init` and the `SUMMONER_LOCALIZE_DUMP` writer | `rewire/localize.rs`, the same text |
| `tables_game_gs_d` (gamesound.cpp) | a static of `tables_game.rs`, as `game_sound_gs_d` |
| `path_assets_effects_*` (effect_mem.cpp) | `rewire/path_assets.rs`. `effects_name_map` and `effects_name_order` have no reader, so nothing sets them |
| `rs_ls_wolong_wc_demilich_timer` | a static of `rewire/ls_wolong.rs`, -1 at start |
| reports, counters, check code | gone, nothing replaces them |

Dropped in the retired build only: the ini key `[Debug] RustPathAssetsFault` (a planted fault for the check build).

The hook lines of `include/experimental/exp_module_hooks.h` (`rust_<m>_frame`, `rust_<m>_level_loaded`) ask for `!defined(RUST_<M>_RETIRED)`.

## Left out, on purpose

- `savegame::read_party_state` (0x4cf680) has no alias, so the retired `.addr` has no row for it: the C++ returned the structure through a hidden
  pointer, the Rust export takes the arguments in another order, and no C++ calls it any more. No scenario or tool names the address.
- `String`'s constructors and destructor (`vsdk/unnamed_string_0x5566e0.cpp`) are still compiled: the census finds nothing live that reaches them;
  the dead `gr_fit_string_String` (`gr_font.cpp`) names them. They go when that function goes.

## Proofs (all Observed, 2026-12-23)

- `link-build --retire all`: unresolved 0, multiply defined 0. The 16 glue objects define no symbol. `cpp-census --rest`: 0 live glue functions of
  the 16 modules, 708 before. `align-check`: 0 misaligned.
- `--rust` against the build before: 0 bytes differ in every section. A first build differed in one byte, the line number of a panic message: 41 lines
  had been added above it in `tables_game.rs`. New code in a shared Rust file goes below everything that can panic.
- **Each callback against its C++.** A stub harness (not in the repository) linked the C++ glue objects of the build before beside the Rust bodies,
  gave both the same random arguments and memory, logged every call out and compared the logs, the results and the memory: 359 functions, 352 equal
  in 20,886 calls. The other seven were read: three return a `bool` whose byte the harness had filled with a letter; the two `track_get_*` differ
  only in the C++'s stack temporary; one returns a function's address; `vsdk_error` never returns, on either side. Three faults planted in a copy
  (a wrong offset, a swapped call, a wrong switch arm) were all reported. `rewire/localize.rs` was not in the harness.
- **localize:** the `SUMMONER_LOCALIZE_DUMP` file of `localize-levels` (8,626 lines) is byte-identical between the `--rust` and the retired exe.
- **In game**, against the golden traces, 13 of 13 OK (`tools/golden-diff.mjs`): `khosani-lab`, `khosani-rooms`, `ls_world-worldmap-stage9`,
  `ls_temples-palace-sneak`, `ls_wolong-liangshan-after`, `conversation-merden`, `ls_core-save-load`, `evil_joseph-fight`,
  `writer-ls-lenele2aa-2ab`, `writer-ls-ionaext-lift`, `writer-cutscenes-wolong`, `localize-levels`, `writer-ls-jadetemple-v2`.
- **Two faults planted in play**, by patching the exe: `save_prepare` without its thumbnail (caught by `ls_core-save-load`, the drawing calls of frame
  1200), and the level flag reader answering 0 for every level but the first. `khosani-lab` did **not** see the second one; `khosani-rooms` did, from
  frame 1801. Inferred: `khosani-lab` reads only flags that are still 0. A change to flags wants a scenario that sets and reads them back.
- `glue-rewire --verify`: 0 wrong (5,172 as the machine code says, 202 it cannot decide). `--abi-check` on the retired IR: one disagreement in 22,724
  calls, not of these modules (`editor_windows.rs` declares `rs_ui_widgets_cb_is_checked` with `u8`, its Rust returns `bool`: the same byte).
- `tables_game`, `path_assets` and `localize` difftests: 0 differences (without mutants). VC6 sweep: 5,618 match, 0 lost. `docs-check`: 0 problems.
- Not done: the other 13 modules' difftests, `--rust-check`, a cargo-built exe (`spike-build`) with these aliases, runs on Vulkan or of the editor.
