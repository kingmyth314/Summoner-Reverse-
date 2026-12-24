# Round 15 stage 1: the rewiring (2026-12-23)

The lane `rewire`: the Rust of one module calls the Rust of another directly, no longer through a C++ callback that only passes the call on.
Design: [round15-rewire-design.md](round15-rewire-design.md). Tool: `tools/glue-rewire.mjs` ([docs/tools.md](../../../docs/tools.md)).

**Summary (2026-12-23).** Five modules (options, ai_groups, hud, render_scene, ls_common) are rewired: 399 callbacks are right by the machine code
(108 of them round 12's, six of those corrected), class D of the census fell from 5,697 to 5,446, exactly the 251 rows applied, 15 scenarios are identical in
every trace, and the normal `--rust` library did not change by one byte. For all 121 callers the tool can bind or write about 5,000 of the
7,565 declarations; 1,262 need a hand-written body (about 10,900 instructions), 379 wait for the instruments and switches to be Rust.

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
- **`--verify`** derives every rewire in the sources again, the functions in `src/rewire/` included; **`--abi-check`** compares every direct call in an IR made with the retired features,
  so it also covers bodies written by hand.

## 3. What the ABI guard found (Observed)

- 100 callbacks lead to Rust by single jumps but disagree in the ABI: the callback drops the result (59), a bool is declared as a byte (35), a
  pointer is passed as an int (2, `play_move`), more arguments than the target takes (2), others 2. None is a wrong value today: the C++ between
  them converts or ignores. 78 carry a converting body.
- **Six of round 12's 108 `ls_common` rewires were of this kind** (`file_make_path`, `ai_group_create`, `play_move`, `kill`, `conversation_begin`,
  `localize_remap_charset`: result dropped, `play_move` also a pointer for an int). They are now converting functions in `rewire/ls_common.rs`.
- `bitmaps/port.rs:1371` declares `jpeg_CreateCompress`'s size as `u32`, the definition takes 64 bits. In the normal build too; reported to the lead.

## 4. The proof: options, ai_groups, hud, render_scene (and ls_common)

The unrewired `--retire all` exe ("base") against the rewired one ("rew"), both 82 rows, built from the same tree but for the rewires. All **Observed 2026-12-23**.

| Module | Rows applied | Bound by `link_name` | Rust function written | Class D before - after | Class G (reads) gone |
|---|---|---|---|---|---|
| options | 23 | 22 | 1 | 23 | |
| ai_groups | 26 | 26 | | 26 | |
| render_scene | 92 | 81 | 11 | 92 | |
| hud (with `field` and `abi`) | 126 | 75 | 51 | 86 | 40 |
| ls_common | 30 | 5 | 25 | 24 (the other 6 were bound already, wrongly) | |

- **Normal build unchanged:** the `--rust` library's md5 is the same before the lane, after the features and after the rewires.
- **Links:** unresolved 0, multiply defined 0. **Census:** D 5,697 to 5,446 (251), G 887 to 847 (40), and 50 class B forwarders and 1 of class A fell away by
  themselves, because nothing calls them any more. No function changed class, none was added.
- **ABI:** in the IR with the retired features, 6,910 direct calls are compared; the one mismatch is `jpeg_CreateCompress` (section 3).
- **Play, 15 scenarios** (three or more per module): writer-options-mainmenu, ui_core-options, options-ingame-nogamma (new: `writer-options-playmenu` without
  the gamma knob); ai_groups-console, tiger-fight, combat-golems; hud-hotbutton, writer-hud-keys, writer-hud-buttons; writer-lights-fire,
  walk-masad, writer-fxs-shadows-fire-v2; writer-ls-lenele1aa, writer-ls-sewer, writer-ls-eleh. State, picture, OpenGL, gr, tables, files, globals
  image, start-up lists, screen, sound, DirectSound and game log: 15 of 15 identical; the captures too. HostTrace is identical once the
  focus events are left out (`HWND_BOTTOM`, `HWND_TOP ... SWP_NOACTIVATE`: other game windows opening; the base runs have them too, spike.md).
- **Reach:** the rewired callbacks that stand in a function which ran: options 23 of 23, ai_groups 26 of 26, render_scene 91 of 92, hud 115 of 126.
  That the function ran does not prove that the call in it was reached. The other 12 rest on `--verify` and `--abi-check` only. For ls_common no such count was made.
- **Planted faults:** `mouse_is_down` bound to `mouse_was_pressed` (same ABI, links cleanly) is reported by `--verify` (1 wrong, exit 1) and differs in the
  game in both option scenarios (state, screen, OpenGL, gr, sound and files or pictures). An offset changed in a generated function
  (0x348 to 0x344 in `rewire/hud.rs`) is reported by `--verify` too (not played).
- **After the merge of main b612cf92** (same day): both links unresolved 0, `--verify` 399 right, census class D 5,446 again. Five scenarios
  (writer-options-mainmenu, tiger-fight, writer-hud-buttons, writer-lights-fire, writer-ls-lenele1aa) played with this link-build exe and with the
  cargo-built exe (`spike-build --from` the same folder, which passes the 82 features): both identical to "base" in every trace.

## 5. The plan for all modules and stage 2's lanes

Plan files are made anew by each lane from the current `--rust` build (30 seconds; do not reuse an older plan after a merge):
`node tools/glue-rewire.mjs build/r --plan OUT --glue GLUE.tsv --ir build/rewire.ll`. Below: rows by kind, the five modules done. "bind" is `jmp` and `name`.

**Proposed split into six lanes** by the instructions of the hand-written rows (1,590 to 2,080 each):

<!-- lanes -->
| Lane | Modules | bind | adjust | abi | field | table | cpp-also | hook | work | work instructions | done |
|---|---|---|---|---|---|---|---|---|---|---|---|
| scripts | 17 | 662 | 118 | 9 | 157 | 0 | 0 | 20 | 211 | 1791 | 132 |
| render | 18 | 252 | 18 | 13 | 6 | 0 | 0 | 34 | 156 | 2077 | 92 |
| screens | 23 | 1005 | 53 | 18 | 170 | 71 | 0 | 29 | 217 | 1943 | 149 |
| characters | 17 | 655 | 112 | 25 | 37 | 0 | 59 | 20 | 190 | 1587 | 0 |
| world | 23 | 1203 | 97 | 21 | 42 | 0 | 0 | 50 | 210 | 1665 | 26 |
| system | 23 | 346 | 22 | 11 | 23 | 318 | 0 | 228 | 278 | 1800 | 0 |
| all | 121 | 4123 | 420 | 97 | 435 | 389 | 59 | 381 | 1262 | 10863 | 399 |
<!-- /lanes -->

- The rows of `bind`, `adjust` and `abi` cost a lane almost nothing: apply, link, `--verify`, `--abi-check`, play. `field` rows must be read against the C++ line above
  each body. `table` rows only after a look at who compares the address (318 of them are the data tables of `data` and `startup`).
- **What `work` is** (**Inferred** from the shape of the machine code): about 270 are one straight call into game code, 230 are tail jumps to C++ that is not Rust yet
  (multiplayer, Glide, C runtime stubs), 200 call the C runtime, 220 are leaves that branch or store, 100 make several calls. The 230 become `jmp` or disappear once
  the lane mp_shared's stubs are in `main`: merge that first and plan again.
- **`hook` rows wait for the lane harness** (SoundTrace, `RustTraces`, `RustHost`), and 58 are input_os's record-and-replay shims (`wl_pre`), which need the
  `retired_input_os` form without replay. This is why the lane "system" should start last or after harness is merged.
- 46 class D functions have no declaration the tool can read: the OpenGL dispatch tables in `host_vk_draw/dispatch.rs` (macro `entry!`). By hand, lane render.
- Two lanes must not take modules that share one glue file or whose rows say "also declared by"; the split above keeps the editor's three together.

**Per module:**

<!-- modules -->
| Lane | Module | bind | adjust | abi | field | table | cpp-also | hook | work | work instructions | done |
|---|---|---|---|---|---|---|---|---|---|---|---|
| scripts | ls_core | 36 | 17 | 2 | 41 | 0 | 0 | 0 | 70 | 604 | 0 |
| scripts | ls_temples | 60 | 11 | 1 | 20 | 0 | 0 | 1 | 12 | 154 | 0 |
| scripts | ls_common | 0 | 0 | 0 | 13 | 0 | 0 | 3 | 19 | 143 | 132 |
| scripts | path_assets | 47 | 9 | 1 | 4 | 0 | 0 | 0 | 14 | 129 | 0 |
| scripts | ls_world | 31 | 10 | 0 | 21 | 0 | 0 | 0 | 8 | 119 | 0 |
| scripts | conversation | 49 | 17 | 1 | 2 | 0 | 0 | 0 | 14 | 112 | 0 |
| scripts | ls_lenele | 54 | 10 | 1 | 15 | 0 | 0 | 0 | 18 | 106 | 0 |
| scripts | tables_game | 62 | 1 | 0 | 2 | 0 | 0 | 1 | 8 | 83 | 0 |
| scripts | localize | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 79 | 0 |
| scripts | khosani_lab | 22 | 5 | 0 | 3 | 0 | 0 | 0 | 6 | 66 | 0 |
| scripts | ls_wolong | 58 | 8 | 0 | 16 | 0 | 0 | 1 | 10 | 58 | 0 |
| scripts | ls_iona | 45 | 10 | 0 | 12 | 0 | 0 | 0 | 10 | 38 | 0 |
| scripts | tables_levels | 58 | 4 | 2 | 5 | 0 | 0 | 2 | 4 | 34 | 0 |
| scripts | cutscene | 57 | 9 | 1 | 0 | 0 | 0 | 9 | 4 | 30 | 0 |
| scripts | evil_joseph | 44 | 4 | 0 | 3 | 0 | 0 | 3 | 3 | 30 | 0 |
| scripts | parse_strings | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 5 | 0 |
| scripts | dialogue | 30 | 3 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 0 |
| render | gr2d | 22 | 1 | 2 | 0 | 0 | 0 | 0 | 40 | 358 | 0 |
| render | host_gl | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 5 | 351 | 0 |
| render | vfx | 84 | 0 | 3 | 0 | 0 | 0 | 0 | 22 | 341 | 0 |
| render | bitmaps | 14 | 9 | 0 | 1 | 0 | 0 | 0 | 13 | 292 | 0 |
| render | levelrender | 5 | 4 | 1 | 1 | 0 | 0 | 0 | 10 | 150 | 0 |
| render | render_scene | 0 | 0 | 6 | 3 | 0 | 0 | 0 | 14 | 127 | 92 |
| render | gl_backend | 11 | 0 | 0 | 0 | 0 | 0 | 1 | 9 | 122 | 0 |
| render | vfx_lines | 22 | 1 | 0 | 0 | 0 | 0 | 0 | 10 | 93 | 0 |
| render | ca_mesh | 14 | 2 | 0 | 0 | 0 | 0 | 0 | 10 | 70 | 0 |
| render | host_vk_device | 3 | 1 | 0 | 1 | 0 | 0 | 7 | 9 | 59 | 0 |
| render | matrix | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 36 | 0 |
| render | host_vk_draw | 33 | 0 | 0 | 0 | 0 | 0 | 8 | 2 | 32 | 0 |
| render | lights | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 23 | 0 |
| render | gl_trace | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 2 | 11 | 0 |
| render | gr3d | 2 | 0 | 1 | 0 | 0 | 0 | 0 | 1 | 5 | 0 |
| render | effect_mem | 16 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 5 | 0 |
| render | vecquat | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 0 |
| render | host_jpeg | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 1 | 1 | 0 |
| screens | ui_core | 78 | 0 | 0 | 34 | 0 | 0 | 0 | 24 | 418 | 0 |
| screens | host_features | 23 | 1 | 0 | 23 | 0 | 0 | 10 | 20 | 309 | 0 |
| screens | hud | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 16 | 159 | 126 |
| screens | registry | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 3 | 156 | 0 |
| screens | console_saves | 43 | 2 | 0 | 8 | 0 | 0 | 0 | 12 | 153 | 0 |
| screens | ui_window | 25 | 6 | 10 | 2 | 0 | 0 | 0 | 17 | 133 | 0 |
| screens | side_screens | 56 | 5 | 0 | 25 | 0 | 0 | 2 | 16 | 105 | 0 |
| screens | ui_widgets | 54 | 4 | 0 | 0 | 0 | 0 | 0 | 15 | 85 | 0 |
| screens | saveload | 41 | 2 | 0 | 3 | 0 | 0 | 2 | 16 | 82 | 0 |
| screens | listbox | 30 | 1 | 0 | 0 | 0 | 0 | 0 | 10 | 75 | 0 |
| screens | editor_files | 69 | 0 | 1 | 0 | 0 | 0 | 0 | 11 | 59 | 0 |
| screens | skill_spell | 47 | 12 | 2 | 17 | 0 | 0 | 1 | 9 | 54 | 0 |
| screens | ui_gadget | 25 | 3 | 0 | 0 | 0 | 0 | 0 | 9 | 34 | 0 |
| screens | shops | 57 | 0 | 0 | 10 | 0 | 0 | 0 | 7 | 25 | 0 |
| screens | status | 62 | 6 | 1 | 24 | 0 | 0 | 1 | 9 | 25 | 0 |
| screens | editor_world | 74 | 0 | 1 | 0 | 0 | 0 | 1 | 2 | 23 | 0 |
| screens | automap | 58 | 10 | 0 | 19 | 0 | 0 | 0 | 7 | 20 | 0 |
| screens | ui_screens | 29 | 0 | 0 | 3 | 0 | 0 | 0 | 6 | 12 | 0 |
| screens | inventory | 87 | 1 | 0 | 0 | 0 | 0 | 0 | 7 | 12 | 0 |
| screens | editor_windows | 52 | 0 | 3 | 0 | 0 | 0 | 1 | 0 | 3 | 0 |
| screens | mainmenu | 18 | 0 | 0 | 1 | 0 | 0 | 2 | 1 | 1 | 0 |
| screens | options | 0 | 0 | 0 | 1 | 0 | 0 | 4 | 0 | 0 | 23 |
| screens | editor_* (shared) | 77 | 0 | 0 | 0 | 71 | 0 | 0 | 0 | 0 | 0 |
| characters | char_records | 62 | 16 | 1 | 5 | 0 | 0 | 1 | 25 | 252 | 0 |
| characters | combat | 63 | 15 | 1 | 2 | 0 | 0 | 1 | 12 | 235 | 0 |
| characters | skeleton | 31 | 4 | 0 | 1 | 0 | 0 | 0 | 24 | 173 | 0 |
| characters | object_life | 69 | 7 | 0 | 3 | 0 | 0 | 2 | 23 | 160 | 0 |
| characters | char_motion | 53 | 9 | 2 | 0 | 0 | 0 | 5 | 14 | 154 | 0 |
| characters | characterinfo | 37 | 11 | 2 | 2 | 0 | 0 | 1 | 10 | 154 | 0 |
| characters | character_instance | 10 | 2 | 0 | 0 | 0 | 0 | 0 | 21 | 145 | 0 |
| characters | spells | 53 | 11 | 0 | 2 | 0 | 0 | 0 | 15 | 112 | 0 |
| characters | gameplay | 106 | 25 | 1 | 2 | 0 | 0 | 3 | 15 | 53 | 0 |
| characters | char_harm | 14 | 2 | 17 | 7 | 0 | 59 | 1 | 9 | 44 | 0 |
| characters | fx | 52 | 2 | 0 | 0 | 0 | 0 | 5 | 7 | 40 | 0 |
| characters | objects | 15 | 0 | 0 | 2 | 0 | 0 | 0 | 4 | 30 | 0 |
| characters | camera | 23 | 0 | 0 | 10 | 0 | 0 | 1 | 5 | 20 | 0 |
| characters | characters | 3 | 1 | 1 | 0 | 0 | 0 | 0 | 2 | 6 | 0 |
| characters | party_inventory | 20 | 1 | 0 | 0 | 0 | 0 | 0 | 2 | 6 | 0 |
| characters | player | 29 | 2 | 0 | 1 | 0 | 0 | 0 | 2 | 3 | 0 |
| characters | items | 15 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| world | level_load | 27 | 18 | 1 | 1 | 0 | 0 | 0 | 73 | 696 | 0 |
| world | scene_effects | 33 | 5 | 4 | 4 | 0 | 0 | 0 | 20 | 183 | 0 |
| world | game_misc | 46 | 17 | 0 | 20 | 0 | 0 | 2 | 20 | 151 | 0 |
| world | gametarget | 83 | 10 | 0 | 2 | 0 | 0 | 1 | 14 | 76 | 0 |
| world | visibility_states | 46 | 2 | 1 | 3 | 0 | 0 | 0 | 11 | 72 | 0 |
| world | ai_think | 66 | 2 | 0 | 1 | 0 | 0 | 4 | 10 | 61 | 0 |
| world | ai_combat | 70 | 0 | 1 | 1 | 0 | 0 | 3 | 8 | 56 | 0 |
| world | ai_groups | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 4 | 52 | 26 |
| world | ai_move | 78 | 5 | 0 | 0 | 0 | 0 | 0 | 8 | 52 | 0 |
| world | boss_ai | 187 | 1 | 0 | 0 | 0 | 0 | 3 | 5 | 43 | 0 |
| world | late_bosses | 80 | 4 | 0 | 0 | 0 | 0 | 7 | 5 | 42 | 0 |
| world | tentacle | 45 | 2 | 0 | 0 | 0 | 0 | 5 | 4 | 38 | 0 |
| world | pyrul_machival | 56 | 2 | 0 | 0 | 0 | 0 | 5 | 3 | 32 | 0 |
| world | goals_doors | 36 | 2 | 12 | 1 | 0 | 0 | 0 | 9 | 27 | 0 |
| world | pathfinding | 9 | 0 | 1 | 1 | 0 | 0 | 0 | 3 | 23 | 0 |
| world | ai | 70 | 3 | 1 | 0 | 0 | 0 | 1 | 8 | 21 | 0 |
| world | phoenix | 52 | 6 | 0 | 1 | 0 | 0 | 1 | 2 | 16 | 0 |
| world | tiger | 56 | 5 | 0 | 1 | 0 | 0 | 3 | 1 | 10 | 0 |
| world | avoidance | 15 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 8 | 0 |
| world | ghost_rider | 51 | 5 | 0 | 5 | 0 | 0 | 3 | 1 | 6 | 0 |
| world | serpent | 52 | 6 | 0 | 1 | 0 | 0 | 5 | 0 | 0 | 0 |
| world | small_bosses | 44 | 2 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 |
| world | pfgeom | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| system | data | 0 | 3 | 0 | 0 | 174 | 0 | 0 | 11 | 289 | 0 |
| system | harness | 13 | 4 | 0 | 1 | 0 | 0 | 13 | 22 | 250 | 0 |
| system | engine_misc | 21 | 0 | 0 | 1 | 0 | 0 | 1 | 18 | 194 | 0 |
| system | host_ds | 0 | 0 | 0 | 0 | 0 | 0 | 66 | 8 | 172 | 0 |
| system | main_loop | 129 | 4 | 10 | 1 | 0 | 0 | 19 | 29 | 139 | 0 |
| system | sound_lib | 31 | 1 | 0 | 0 | 0 | 0 | 1 | 15 | 126 | 0 |
| system | host_movies | 12 | 2 | 0 | 3 | 0 | 0 | 11 | 14 | 101 | 0 |
| system | files | 18 | 0 | 0 | 4 | 1 | 0 | 0 | 28 | 83 | 0 |
| system | input_os | 14 | 4 | 0 | 3 | 0 | 0 | 62 | 13 | 60 | 0 |
| system | sndstream | 26 | 0 | 0 | 0 | 0 | 0 | 0 | 12 | 58 | 0 |
| system | vfile | 14 | 3 | 1 | 0 | 0 | 0 | 3 | 25 | 51 | 0 |
| system | host_keys | 8 | 0 | 0 | 1 | 0 | 0 | 4 | 9 | 44 | 0 |
| system | host_display | 0 | 0 | 0 | 6 | 0 | 0 | 6 | 6 | 40 | 0 |
| system | mem_time | 4 | 1 | 0 | 0 | 0 | 0 | 4 | 11 | 38 | 0 |
| system | startup | 2 | 0 | 0 | 0 | 143 | 0 | 0 | 28 | 37 | 0 |
| system | traces_a | 2 | 0 | 0 | 0 | 0 | 0 | 3 | 5 | 32 | 0 |
| system | game_sound | 9 | 0 | 0 | 3 | 0 | 0 | 21 | 6 | 30 | 0 |
| system | traces_b | 5 | 0 | 0 | 0 | 0 | 0 | 6 | 3 | 17 | 0 |
| system | table_image | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 2 | 11 | 0 |
| system | ds_layer | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 9 | 0 |
| system | file_objects | 17 | 0 | 0 | 0 | 0 | 0 | 1 | 5 | 7 | 0 |
| system | allocators | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 6 | 0 |
| system | ds_trace | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 1 | 6 | 0 |
<!-- /modules -->
