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

## Proof (2026-12-24)
- **Observed:** `--rust` is byte for byte the reference build in every section; `--retire all` links with 0 unresolved and 0 multiply defined,
  `align-check` finds 0 misaligned operands, and the linker map holds no object of these 21 modules' glue.
- **Observed:** 12 scenarios on the retired exe equal the golden runs (state, pictures, OpenGL calls, screens, sound, files, tables, globals, host).
- **Observed:** 193 of the bodies were run against the C++ glue objects on random memory, with every game function replaced by a recorder
  (COM calls on made-up objects). All equal but those that differ by construction: function addresses, `rdtsc`, a `bool` with a value no
  `bool` has. Seven were only read: the four `fprintf` / `fscanf` ones (they need a real file) and three whose C++ side the stand-ins
  could not run (two TextBuffer address getters, the mouse button). Four of four planted faults were found.
- `glue-rewire.mjs --verify` counts a callback bound straight to Windows or the C runtime as WRONG ("the crate defines no ..."): it knows only
  targets inside the crate. That wording is not a fault; the link proves the name, and the C++ glue's jump the target.
- 26 rows of the `.addr` table are gone: functions nobody calls (the memory report's open and close, the unused `CmdLineParam`, `StringPool` and
  `LineFile` helpers, two pool functions, the `return 0` stubs). An agent `callt` of one of these addresses fails in the retired exe.
- Not run (needs the owner's screen or speakers): exclusive full screen, the gamma ramp, a movie with sound, a real controller.
