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
