# Round 15 stage 2: the engine, sound, host and instrument modules without C++ (s2_system, 2026-12-23)

Modules: input_os, engine_misc, files, vfile, file_objects, mem_time, allocators, sound_lib, game_sound, sndstream, ds_layer, host_ds,
ds_trace, host_keys, host_display, host_movies, harness, repro_host, traces_a, traces_b, table_image. In `link-build --retire all` their
glue files (`src/decomp/modern/rust_<module>.cpp`) are empty; the `--rust` and `--rust-check` builds keep them as they were.

## What replaces a glue file
A glue function is one of five things. The first two need no code of their own in the retired build.

| Kind | In the retired build |
|---|---|
| a callback of the Rust that is one call of Windows, of the C runtime or of another module's Rust, arguments unchanged | the Rust declaration is bound to that target: `#[cfg_attr(feature = "retired_<m>", link_name = "target")]` |
| a public C++ name that is one call of the module's Rust | an alias row (below) |
| a callback that does more (a structure's field, a COM call, a type that differs, two calls) | a Rust function of the same symbol in `src/rust/pathfinding/src/rewire/<m>.rs`, the C++ line in the comment above it |
| a table the C++ compiler computed (`offsetof`, `sizeof`, addresses of globals) | a Rust static of the same symbol in `rewire/tables_<m>.rs`, written by `tools/retired-tables.mjs` |
| check mode's recorder and replayer, the choice of a side | nothing: a retired build has one side |

- The alias rows of these modules are in `tools/retire-aliases-system.mjs` (`module: [[name in the address table, symbol, target], ..]`), which
  `link-build.mjs` adds to the module's row of `RETIRE`. lld's `/alternatename` takes only a name nobody defines, so the operators `new` and
  `delete`, which libc++ also defines, are real functions in `rewire/allocators.rs`.
- `tools/retired-tables.mjs OBJDIR` reads the tables out of the objects of a `--rust` build and writes the Rust files; `--check` compares only.
  A table's Rust copy is stale when a structure it describes changes: run `--check` against a `--rust` build after such a change.
- Glue that hooks an instrument is bound to the instrument's public name (`_Z8snd_playiffii`), never to the export behind it: else
  SoundTrace and FileTrace would miss the call.
- input_os was mostly check mode: 72 wrappers of Windows calls record and replay there. Outside check mode each is the call.

## What the retired build no longer has
- `[Debug] RustHarness`, `RustTraces` and `RustHost` choose nothing: `modern_rust_traces()` and `modern_rust_host()` answer 1. Before this,
  `RustTraces=2` made the retired exe write only the `.rs` twin of PixTrace, and no plain file.
- The exe does not export `ExpControllerSetSynthetic` and `ExpControllerSyntheticDone`. They were for SummonerFix's agent, a 32-bit DLL a
  64-bit exe cannot load; the harness calls the Rust.
- The report line "rust harness: at exit: .." and the other modules' counter lines in the log (they belonged to the glue).
- EAX's `EAXDirectSoundCreate` (a stand-in that calls `DirectSoundCreate`, `src/link/x64_stubs.c`): the Rust calls `DirectSoundCreate`.

## A trap for later
The linker folds identical functions to one address in this exe. input_os compared function pointers only in check mode's recorder, which is gone.
`harness_script_cutscene_done` compares the level's frame function with `rs_ls_common_script_cutscene_done`; its body is unique (Inferred, by reading).
