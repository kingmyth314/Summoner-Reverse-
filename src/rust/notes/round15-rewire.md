# Round 15 stage 1: the rewiring (2026-12-23)

The lane `rewire`: the Rust of one module calls the Rust of another directly, no longer through a C++ callback that only passes the call on.
Design: [round15-rewire-design.md](round15-rewire-design.md). Tool: `tools/glue-rewire.mjs` ([docs/tools.md](../../../docs/tools.md)).

@@SUMMARY@@

## 1. link-build, the crate and spike-build

- Every `--retire` module now has a cargo feature `retired_<m>` (before: `ls_common` and eight host parts). `src/rust/pathfinding/Cargo.toml`
  declares it for every module of `RUST_MODULES`, `INSTRUMENTS` and `HOST_PARTS`, with or without a RETIRE row, so a retire lane only adds its
  row; link-build ends with a message when a row's feature is not declared.
- `--retire all` takes every module that has a row (without the Vulkan SDK not the two Vulkan rows); `-NAME` takes one out again
  (`--retire all,-hud`), for bisecting. Folder and exe are named `...-retire-all`; lists of more than four `...-retire-<N>modules`, as before.
- The features go into `retire.json`, which `spike-build.mjs` already passes on. They are sorted, so the same modules in another order use the
  same cargo folder (`build/rust-pathfinding-retired<N>-<hash>`). Each other list is a full build of the crate.
- **Observed 2026-12-23:** `--retire all` (82 rows: the 80 of round 14 with `ds_trace` and `gl_trace`) links with unresolved 0, multiply defined 0;
  84 aliases, 82 features. The normal `--rust` library is byte for byte the one of main 075254dd (md5 before and after).

## 2. The tool

One row per declaration (a Rust `fn` in an `extern "C"` block whose C++ the exe defines). The target is read from the machine code of a `--rust`
build; `--against` follows the same chain in a `--retire` build, aliases included, and refuses a row that ends elsewhere there.

What differs from the design:
- **The ABI guard reads the compiler's own answer.** The crate is built once more to unoptimised LLVM IR (`--make-ir`, 2 minutes); the callback's
  `declare` is compared with the target's `define`. Type aliases, macros and by-value structs are already lowered there. This matters more than
  for the machine code alone: when a declaration is bound to a function of the same crate, LLVM sees both, and a call through another
  signature is undefined for the optimiser, although the registers would have fitted.
- **An `adjust` row does not touch the declaration.** The generated function defines the callback's own symbol, in
  `src/rust/pathfinding/src/rewire/<glue module>.rs`, under `retired_<m>`; the C++ definition goes under `RUST_<M>_RETIRED`. Lanes put their
  hand-written bodies (`work`) in the same files. No line moves in the module's own file.
- **Three more kinds**, because the machine code decides them: `field` (a leaf that only reads memory: a Rust body is proposed), `table` (the Rust
  only takes the address, for a function table), `abi` (with a converting body where the difference is a dropped result, a bool declared as a
  byte, or a pointer passed as an int). `--apply` writes these three, and `cpp-also`, only when `--kinds` names them.
- **`--verify`** derives every rewire in the sources again; **`--abi-check`** compares every direct call in an IR made with the retired features,
  so it also covers bodies written by hand.

## 3. What the ABI guard found (Observed)

- 100 callbacks lead to Rust by single jumps but disagree in the ABI: the callback drops the result (59), a bool is declared as a byte (35), a
  pointer is passed as an int (2, `play_move`), more arguments than the target takes (2), others 2. None is a wrong value today: the C++ between
  them converts or ignores. 78 carry a converting body.
- **Six of round 12's 108 `ls_common` rewires were of this kind** (`file_make_path`, `ai_group_create`, `play_move`, `kill`, `conversation_begin`,
  `localize_remap_charset`: result dropped, `play_move` also a pointer for an int). They are now converting functions in `rewire/ls_common.rs`.
- `bitmaps/port.rs:1371` declares `jpeg_CreateCompress`'s size as `u32`, the definition takes 64 bits. In the normal build too; reported to the lead.

## 4. The proof: options, ai_groups, hud, render_scene (and ls_common)

@@PROOF@@

## 5. The plan for all modules and stage 2's lanes

@@PLAN@@
