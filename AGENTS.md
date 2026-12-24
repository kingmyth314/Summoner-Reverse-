# AGENTS.md - working in this repository

For AI agents and anyone who wants the facts without the history. Humans: start at [README.md](README.md) and
[docs/quickstart.md](docs/quickstart.md). Current state: [docs/status.md](docs/status.md) (its Rust row and "Next" updated 2026-12-24; the per-round log is [docs/future/rust-port.md](docs/future/rust-port.md)).

## What this is

A reverse engineering of **Summoner** (Volition, 2000), PC v1.40 `Sum.exe` (32-bit, Visual C++ 6.0 SP5):
- `src/decomp/`: the whole game rewritten in C++, one file per original translation unit. Every function carries
  its Sum.exe address and a confidence comment. 5,618 of 5,926 compiled functions match the original bytes.
- `src/summonerfix/`: `dinput.dll`, a patch DLL that makes the original exe run on Windows 10/11.
- `docs/`: everything found, as a GitHub Pages site (Jekyll, Just the Docs).
- `src/rust/`: the Rust port of the 64-bit game (the owner's goal: all of it in Rust), crate `src/rust/pathfinding` (every ported module), bin crate `src/rust/game`, notes and round plans in `src/rust/notes/`.
- `tools/`: Node.js 26 scripts (24 until 2026-12-22) (`.mjs`) and PowerShell scripts that build, compare and play-test.

No game files, compilers or third-party DLLs are in the repository; the game goes in `Summoner/` (git-ignored). The
third-party source is AMD's FidelityFX Super Resolution 1 shader headers (MIT), in `src/decomp/modern/shaders/fsr/`, and, since 2026-12-23,
`src/rust/pathfinding/src/host_jpeg/`, ported from the Independent JPEG Group's libjpeg 6b (IJG terms; notice in `docs/credits.md`).

## Layout

| Path | Contents |
|---|---|
| `src/decomp/game/`, `src/decomp/vsdk/` | the game and the Volition engine (VSDK), C++ |
| `src/decomp/include/` | headers; `DECISIONS.md` = numbered decisions (`D1234`) referenced from comments |
| `src/decomp/experimental/` | the features of the fixed and experimental builds (`FIXED_BUILD`; autosave and the tentacle grab `EXPERIMENTAL_BUILD`) |
| `src/decomp/modern/` | the in-source host for clang builds (`MODERN_BUILD`): display, keys, brightness, registry, agent mode, Bink via FFmpeg, the Vulkan renderer (`vk_*.cpp`, `shaders/`) |
| `src/decomp/vc6-matches.txt` | the functions that match byte for byte; the sweep checks against it |
| `src/rust/` | the Rust port: `pathfinding/` (the crate, one module per ported unit, glue helpers in `glue.rs`), `game/` (the cargo-built exe), `notes/` (per-module notes, round plans, `cpp-left.md`) |
| `src/link/` | link support for the standalone exes (stubs, no original code) |
| `src/summonerfix/`, `src/summonerfix-config/` | SummonerFix and its config app (C, llvm-mingw) |
| `testsaves/` | purpose-made test saves (README): fights from the boss list, `playthrough/`, the main story in order, and `spots/`, a party placed beside something a test must reach |
| `symbols/sum.symbols` | every Sum.exe name: the source of truth for names (`node tools/symbols.mjs`) |
| `docs/sum-exe/` | one page per game system; `game-bugs.md` = the 357 bugs with ids (C/G/K/V + number) |
| `docs/future/modern-port.md` | the clang / 64-bit port (rungs L1-L4), with a summary at the top |
| `docs/future/vulkan-renderer.md` | L4's first module, the Vulkan renderer (in `main` since 2026-10-27): design, milestones M0-M5 |

## Build configurations

`node tools/link-build.mjs [--config C] [--compiler clang] [--arch x64]`

| Define | Set by | Meaning |
|---|---|---|
| (none) | `--config shipped` | the original code; the byte-match reference |
| `FIXED_BUILD` | `fixed`, `experimental` | bug fixes, each marked `// FIXED_BUILD: <bug id> <[Fixes] key>`, and since 2026-11-01 the features that do not change how the game plays (widescreen, game options, controller, frame cap, vsync, hi-res interface, level reverb, dgVoodoo), and the opt-in `[Cheats]` (2026-11-03) |
| `EXPERIMENTAL_BUILD` | `experimental` | features that change the game: autosave and the Tentacle Beast grab, marked `// EXPERIMENTAL_BUILD: <feature> <Key>` |
| `MODERN_BUILD` | `--compiler clang` | portable forms of VC6-only code, and the host in `src/decomp/modern/` |
| `RUST_PFGEOM` (`_CHECK`) | `--rust` / `--rust-check` (x64 clang only) | the Rust pilot: the pathfinding geometry unit from `src/rust/pathfinding` (cargo; module `pfgeom`), the C++ kept as `cpp_*`; `--rust-check` runs both and logs differences ([Rust port](docs/future/rust-port.md#pilot-2026-12-12)) |
| `RUST_PATHFINDING` (`_CHECK`) | the same flags (they mean all ported modules) | the second Rust module: 24 functions of `game/pathfinding.cpp` (module `search` of the same crate), glue in `modern/rust_pathfinding.cpp`; `[Debug] RustRecord=1` records calls for `tools/pathfinding-replay.mjs` ([Rust port](docs/future/rust-port.md#second-module-pathfindingcpp-2026-12-12)) |
| `RUST_COMBAT`, `RUST_GHOST_RIDER`, `RUST_CAMERA`, `RUST_MATRIX`, `RUST_KHOSANI_LAB` (`_CHECK`) | the same flags | round 1 of the parallel port (2026-12-13): `combat.cpp`, the Undead Rider AI, the camera, `vsdk/matrix.cpp`, the Khosani laboratory script; one Rust file and one glue file `modern/rust_<module>.cpp` each, notes in `src/rust/notes/` ([Rust port](docs/future/rust-port.md#parallel-round-1-2026-12-13)). Rust statics read from C++ as arrays must be `#[repr(C, align(16))]` (clang sums them with `movdqa`) |
| `RUST_LOCALIZE`, `RUST_PARTY_INVENTORY`, `RUST_AI_THINK`, `RUST_GAMETARGET`, `RUST_PHOENIX` (`_CHECK`) | the same flags | round 2 (2026-12-13, night): the text tables (Rust owns their data; `SUMMONER_LOCALIZE_DUMP=<file>` dumps them), the party inventory, the AI's think/goal functions, the world mouse, the Phoenix Rider. New glue uses the shared helpers (`include/engine/rust/rust_glue.h`, `src/rust/pathfinding/src/glue.rs`, rand accessor `include/modern/repro_rand.h`); `link-build --profile-units a,b` builds a source-coverage exe ([Rust port](docs/future/rust-port.md#parallel-round-2-2026-12-13-night)) |
| `RUST_AI`, `RUST_AI_COMBAT`, `RUST_AI_MOVE`, `RUST_BOSS_AI`, `RUST_SERPENT`, `RUST_TIGER`, `RUST_SMALL_BOSSES`, `RUST_PLAYER`, `RUST_ITEMS`, `RUST_VECQUAT`, `RUST_CHARACTER_INSTANCE`, `RUST_OBJECTS`, `RUST_AI_GROUPS`, `RUST_CHARACTERS` (`_CHECK`) | the same flags | round 3 (2026-12-14, 15 agents): the AI, the bosses, player, items, vector/quaternion math, animation instances; Rust owns the object slots, the AI groups and the character pool `living_entity_pool`. Under `RUST_AI_COMBAT` and `RUST_CHARACTER_INSTANCE` the C++ also zeroes two never-initialised values of the original (notes), so their C++ differs from plain there ([Rust port](docs/future/rust-port.md#parallel-round-3-2026-12-14)) |
| `RUST_AVOIDANCE`, `RUST_GOALS_DOORS`, `RUST_SPELLS`, `RUST_GAMEPLAY`, `RUST_PYRUL_MACHIVAL`, `RUST_LATE_BOSSES`, `RUST_TENTACLE`, `RUST_EVIL_JOSEPH`, `RUST_SKELETON`, `RUST_CUTSCENE` (`_CHECK`) | the same flags | round 4 (2026-12-15, 12 agents): obstacle avoidance, AI goals and doors, spell casting, gameplay and experience, the late bosses (Pyrul, Machival, Evil Urath, Luminar, Titus, Evil Joseph, the Tentacle Beast), skeleton loading, the cutscene player. Exports are named `rs_<module>_*`. Under `RUST_SKELETON` the C++ also defines four uninitialised reads of the original (notes), so its C++ differs from plain there ([Rust port](docs/future/rust-port.md#parallel-round-4-2026-12-15)) |
| `RUST_CHARACTERINFO`, `RUST_VISIBILITY_STATES`, `RUST_CONVERSATION`, `RUST_FX`, `RUST_EFFECT_MEM`, `RUST_VFX`, `RUST_PARSE_STRINGS`, `RUST_CA_MESH`, `RUST_MAINMENU`, `RUST_REGISTRY` (`_CHECK`) | the same flags | round 5 (2026-12-15, the first round of the full rewrite, 15 agents): the character tables (Rust owns their mutable records), pathfinding visibility and the game states, conversations, effects, effect memory, the particle systems, the parser and strings, the character mesh renderer; and two pilots: the main menu (the first interface screen) and `modern/registry.cpp` (the first host unit, through the crate's first dependency, `windows-sys`). Under `RUST_CONVERSATION` the C++ also reads an unwritten `side.y` as 0.0 (notes), so its C++ differs from plain there ([Rust port](docs/future/rust-port.md#parallel-round-5-2026-12-15)) |
| `RUST_LS_CORE`, `RUST_LS_COMMON`, `RUST_LS_LENELE`, `RUST_LS_WORLD`, `RUST_LS_IONA`, `RUST_LS_WOLONG`, `RUST_LS_TEMPLES`, `RUST_HARNESS`, `RUST_UI_SCREENS` (`_CHECK`) | the same flags | round 6 (2026-12-16, 15 agents): the level scripts (the machinery and all 38 level files), the test harness (`modern/agent.cpp`, `modern/repro.cpp`; `[Debug] RustHarness` picks the side), two interface screens. Also new: `SETTLE_UNINIT` (`--define`, no configuration: the settled reference build, which sets the original's never-written reads as the Rust builds do), `link-build --retire khosani_lab` (the first module whose C++ leaves the Rust exe), and three checks: `FileTrace`, `GrTrace`, `SoundTrace` ([Rust port](docs/future/rust-port.md#parallel-round-6-2026-12-16); [tools](docs/tools.md#round-6-added-2026-12-16)) |
| `RUST_GAME_MISC`, `RUST_ENGINE_MISC`, `RUST_VFILE`, `RUST_FILES`, `RUST_MEM_TIME`, `RUST_INPUT_OS`, `RUST_UI_GADGET`, `RUST_UI_WIDGETS` (`_CHECK`) | the same flags | round 7 (2026-12-16, 12 agents): the small game and engine units, the virtual file layer, files and line files, the timers and frame time, input and the OS, the widget layer. The stateful lanes' check mode runs the C++ first and the Rust replays its world calls. The allocators (`memory.cpp`, `norlsallocpool.cpp`) stay C++. `--retire` takes a list (`khosani_lab`, `phoenix`, `ghost_rider`); `tools/spike-build.mjs` (the cargo-built exe) is on `main` ([Rust port](docs/future/rust-port.md#parallel-round-7-2026-12-16)) |
| `RUST_UI_WINDOW`, `RUST_UI_CORE`, `RUST_HUD`, `RUST_DIALOGUE`, `RUST_INVENTORY`, `RUST_SHOPS`, `RUST_STATUS`, `RUST_SKILL_SPELL` (`_CHECK`) | the same flags | round 8 (2026-12-17, 10 agents): the in-game interface screens (the VSDK window and pickup, the interface core, the HUD, conversations, inventory and item popup, shops, status, skills and spells). The screen trace is format 3 (each screen's state, the HUD and the interface core every frame; docs/tools.md). Owner, 2026-12-17: no module's C++ leaves the Rust build until the whole port is done (backup tag `cpp-reference-2026-12-17`) ([Rust port](docs/future/rust-port.md#parallel-round-8-2026-12-17)) |
| `RUST_SAVELOAD`, `RUST_OPTIONS`, `RUST_AUTOMAP`, `RUST_SIDE_SCREENS`, `RUST_SOUND_LIB`, `RUST_DS_LAYER`, `RUST_SNDSTREAM`, `RUST_GAME_SOUND` (`_CHECK`) | the same flags | round 9 (2026-12-17/18, 12 agents): the menu and side screens (save and load, options, the automaps, journal, assess, tutorial, credits) and sound. DirectSound, ACM, mmio and the timer go through C++ shims (`modern/ds_shims.cpp`; owner: they move into Rust at the host round); `[Debug] DsTrace=1` logs every call; the check glue is safe across threads; the screen trace is format 4; repeatable runs give the save screen a fixed clock (`modern_repro_time`). The multiplayer screens are not ported (owner) ([Rust port](docs/future/rust-port.md#parallel-round-9-2026-12-17-to-18)) |
| `RUST_RENDER_SCENE`, `RUST_SCENE_EFFECTS`, `RUST_LEVEL_LOAD`, `RUST_LIGHTS`, `RUST_GR3D`, `RUST_GR2D`, `RUST_VFX_LINES` (`_CHECK`) | the same flags | round 10 (2026-12-18, 10 agents): rendering above the back end (the scene, shadows, decals, snow and glows, level loading, lights, 3D and polygons, 2D and fonts, effect materials and lines). Captures of repeatable runs are byte-identical between the settled build and `--rust`; `[Debug] GlTrace=1` logs what reaches OpenGL (C++ shims, `modern/gl_shims.cpp`; they move into Rust at the host round); `GrTrace` alone does not show a wrong pixel ([Rust port](docs/future/rust-port.md#parallel-round-10-2026-12-18)) |
| `RUST_GL_BACKEND`, `RUST_BITMAPS`, `RUST_LEVELRENDER`, `RUST_CHAR_HARM`, `RUST_CHAR_MOTION`, `RUST_CHAR_RECORDS` (`_CHECK`) | the same flags | round 11 (2026-12-19, 10 agents): the rest of rendering (the OpenGL back end, textures and picture files, the level's drawing) and the characters (`game/living_entity.cpp`, three modules in one file). `repro-run --pixtrace 60 --gltrace` compares the picture and the OpenGL calls in any scenario: use both. `--retire` takes 56 modules. What is still C++: `src/rust/notes/cpp-left.md` ([Rust port](docs/future/rust-port.md#parallel-round-11-2026-12-19)) |
| `RUST_ALLOCATORS`, `RUST_FILE_OBJECTS`, `RUST_TABLES_GAME`, `RUST_TABLES_LEVELS`, `RUST_PATH_ASSETS`, `RUST_OBJECT_LIFE`, `RUST_MAIN_LOOP`, `RUST_CONSOLE_SAVES` (`_CHECK`); `RUST_DATA_PILOT` (`--define` with `--rust`) | the same flags | round 12 (2026-12-20/21, 12 agents): the rest of the game and engine except the script editor and the listbox: the allocators, file objects, table parsers, the path graph loader, spell cast and object lives, the main loop, the console and save files. Step 0's devices for frame objects, virtual tables, variadics and allocators (`[Debug] FillAlloc`, `AllocTrace`); `repro-run --tableimage` hashes the game's tables (`tools/table-image-diff.mjs`). `--retire` takes 64 modules. The script editor's windows never got input in v1.40; the 64-bit C++ build passes it to them in agent mode only (owner to decide; `src/rust/notes/editor-trial.md`) ([Rust port](docs/future/rust-port.md#parallel-round-12-2026-12-20-to-21)) |
| `RUST_LISTBOX`, `RUST_EDITOR_FILES`, `RUST_EDITOR_WINDOWS`, `RUST_EDITOR_WORLD` (`_CHECK`); `RUST_DATA_<GROUP>_AUTO`/`_HAND` (`--data LIST`); `RUST_INIT_<UNIT>` (`--define`) | the same flags | round 13 (2026-12-21/22, 16 agents in two stages): the script editor and the list box (four slots, ported in stage 2), the data guards of 177 units and the editor's two (since stage 2, 2026-12-21: every group on by default with `--rust`, `--rust-check`, `--retire`; `--data none` turns them off, `--data LIST` picks groups), the start-up device (each unit's C++ initialiser slot calls its Rust function). 108 live data objects stay C++, none the game's own (`src/rust/notes/data-move.md`). Tools: `data-to-rust.mjs`, `data-check.mjs`, `init-order.mjs`, `init-trace.mjs`, `startup-lists-diff.mjs`, `globals-image-diff.mjs` (second form), `editor-run.mjs` (docs/tools.md) ([Rust port](docs/future/rust-port.md#parallel-round-13-2026-12-21-to-22); [plan](src/rust/notes/round13-plan.md)) |
| `RUST_HOST_DS`, `RUST_HOST_GL`, `RUST_HOST_DISPLAY`, `RUST_HOST_KEYS`, `RUST_HOST_MOVIES`, `RUST_HOST_VK_DEVICE`, `RUST_HOST_VK_DRAW`, `RUST_HOST_FEATURES`, `RUST_HOST_JPEG` (`_RETIRED` with `--retire host_<part>`); `RUST_DS_TRACE`, `RUST_GL_TRACE`, `RUST_TRACES_A`, `RUST_TRACES_B`, `RUST_TABLE_IMAGE` | the same flags (the two Vulkan parts only with `VULKAN_SDK`) | round 14 (2026-12-22/23, 19 agents in two stages): stage 1 the instruments in Rust (`[Debug] RustTraces=0\|1\|2`; 2 writes the C++ file and a `.rs` twin, which must be byte-identical), stage 2 the host: each part's C++ is renamed `cpp_*` and kept whole, `[Debug] RustHost=0\|1` (default 1) picks the side in one exe. New checks: `HostTrace`, `MovieTrace`, `MovieSilent`, `DsReadBack`, `repro-run --vkvalidate`, `tools/host-ffi-check.mjs`, `tools/gamma-ramp.ps1`. The Vulkan parts use `ash` (cargo feature `host_vulkan`); glslc cannot write a path over 260 characters, so keep build folders short. `--retire` takes 80 modules. What is still C++: `src/rust/notes/host-census-r14.md` ([Rust port](docs/future/rust-port.md#parallel-round-14-2026-12-22-to-23); [plan](src/rust/notes/round14-plan.md)) |
| `RUST_MP_SHARED` (`_CHECK`); cargo features `retired_<module>` | the same flags; `--retire all` | round 15 (2026-12-23/24): **the first exe without the game's C++**: `link-build --retire all`, then `spike-build --from DIR --name N --no-cpp`. The Rust modules call each other directly in it (`src/rust/pathfinding/src/rewire/`); multiplayer, Direct3D and Glide are stubs (`mp_stub.rs`, `gr_stub.rs`), and all 64-bit builds start OpenGL for `Renderer=Direct3D` or `Glide`. Judge an exe with `tools/golden-diff.mjs` against the golden traces (outside the repository). `[Debug] MovieDecoder=rust` picks the Rust Bink decoder (default FFmpeg). Tools: `glue-rewire.mjs`, `align-check.mjs`. Plant a fault in the source, not in the exe: inlined bodies never run a patched copy ([Rust port](docs/future/rust-port.md#parallel-round-15-2026-12-23-to-24); [plan](src/rust/notes/round15-plan.md)) |
| `_WIN64` | `--arch x64` | 64-bit; `PTR32` pointer fields in relocated file formats, `POOL64` pools, `LAYOUT_CHECK_32` |

The 64-bit **player build** is `--config experimental --compiler clang --arch x64`.

## Environment

| Variable | Value | Used by |
|---|---|---|
| `VC6_DIR` | the `VC98` folder of VC6 with SP5's compiler (`c2.dll` 8966) | every VC6 build, the sweep, the 32-bit clang build (headers, libs) |
| `CLANG_DIR` | llvm-mingw's `bin` (LLVM 16+; 20260908 used) | clang builds, SummonerFix |
| `FFMPEG_DIR` | FFmpeg n9.0 LGPL shared, extracted | 64-bit movies |
| Rust | rustup, stable, default toolchain `stable-x86_64-pc-windows-gnullvm` (1.100.1 used); `cargo` on `PATH` | every `--rust` build and the difftests |
| `VULKAN_SDK` | the LunarG Vulkan SDK (1.4.363.0 used; its installer sets it) | the Vulkan renderer of the 64-bit build (headers, `glslc`, validation layer) |
| `SUMMONER_GAME`, `SUMMONER_EXE` | a test folder and the exe in it | `tools/agent.mjs` and the check tools |
| `VC6_STRICT=1` | | the sweep's exact mode (use it) |

## Invariants: check before every commit

`node tools/check.mjs` runs 1 (when game, engine or header source changed), 3 and 4's path check, plus a
cross-check of the setting names; GitHub Actions (`.github/workflows/ci.yml`) runs it without the sweep on every push
and builds SummonerFix, the save editor and the 64-bit exes. 2 stays manual.

1. `VC6_STRICT=1 node tools/vc6-sweep.mjs --check src/decomp/vc6-matches.txt` must end with `0 lost` (5,618).
   Code for the other builds goes under its define, so the shipped configuration's bytes never change.
2. The configurations you touched build with `unresolved 0; multiply defined 0`.
3. `node tools/docs-check.mjs` reports no broken link or missing front matter.
4. Never commit game files, binaries, compilers, DLLs, a player's saves or the texture pack; never personal paths or names.
   The one kind of save allowed (owner's decision, 2026-11-03): the purpose-made test saves in `testsaves/`.

## Writing documentation

Rules: [docs/contributing.md](docs/contributing.md). Key ones:
- Every claim is tagged **Observed** (read or run), **Inferred** (concluded, not run) or **Unknown**.
- Dates are absolute (2026-10-26).
- Corrections stay visible.
- New tools go into `docs/tools.md`.
- A bug goes into `docs/sum-exe/game-bugs.md` only once confirmed in the code and in the game.
The docs are also the project's log: long pages are chronological under a summary.

## Testing the game (agent mode)

`node tools/agent.mjs start|run "cmds"|stop` drives a running exe through `agent\cmd.txt` / `agent\result.txt`.
Command reference: `docs/tools.md`, section `tools/agent.mjs`. Some commands:
- `info` (state, screen, fps), `capture NAME`, `click X Y`, `key NAME`, `postkey NAME`;
- `peek` / `poke ADDR` (Sum.exe addresses); `party` (each member's position, layer, HP, flags, in both hosts: use it,
  not `peek` at structure offsets, which differ in the 64-bit exe); `doors [R]` (nearby doors: index, position,
  layer, open or closed, distance) and `dooropen I 1|0` (both hosts);
- `level NAME SCRIPT`, `npcgoto NAME`, `summon N`, `firewall N`, `shop NAME`, `savenow`, `speedkey 1|0`.
- Repeatable runs (64-bit build, 2026-12-12): `node tools/repro-run.mjs --save S --script tools/repro/X.txt --out T`
  plays a scenario the same every time (`[Debug] FixedSeed`, `FixedFrameTime`, `StateTrace`; `loadsave`, `atframe N`);
  `node tools/trace-diff.mjs A B` finds the first frame where two runs or two builds differ
  ([docs/future/repeatable-runs.md](docs/future/repeatable-runs.md)). Compare builds this way, not by single free runs.

Coordinates are capture pixels (half the window).

Gotchas, each found the hard way:
- The game is single-instance: `agent.mjs stop` before starting another exe, or the new one exits with code 1. Since
  2026-12-16 the 64-bit build has `[Debug] MultiInstance=1`, which lets two test folders run at once; each needs its
  own exe name, because agent.mjs finds and stops the game by exe name (docs/tools.md, "Parallel runs").
  `MultiInstance` is the 64-bit build's only: `Sum-orig.exe` and every 32-bit exe stay single-instance (2026-12-16).
- `summonerfix.ini`: a second `[Debug]` section is ignored. Set keys inside the first.
- Esc on the main menu quits the game. `agent.mjs start` already waits out the intro movies.
- `level` during a cutscene crashes even the original. Wait for state 4 with `game_flags` (0x5fbfd8) bit 0x20 clear.
- Quicksave refuses in combat and in some areas. Use `savenow`.
- Clicks toward a point behind the camera barely move the party (the HUD hides the bottom of the screen). Turn the
  camera first: `postkey Left 3000` is about half a circle (Left/Right arrows).
- A click on the ground selects whoever stands under the cursor, and the save keeps the selected member. Click
  Joseph's portrait before `savenow` (or use `testsaves.mjs place`).
- `talkto` skips hidden characters since 2026-11-09. A harness command that reaches what a player cannot see or click
  proves nothing about the game (G312 was withdrawn for that).
- `talkto` while a conversation is still open (screen 13) crashes even the original in `dialogue_frame`. Page with
  `dlg` until mode 0 or state 0 first.
- Use test saves only (`[Debug] TestSaves=1`, folder `savetest\`), never the player's `savegame\`.
- link-build recompiles when sources, the headers they include (since 2026-11-03), defines or clang flags change.
  Shader changes need `--recompile`.
- Git Bash's `sed -i` and `node -e` mangle backslashes and `\b` in replacement text. Edit files that contain them
  with an editor or a script file.
- `tasklist` cuts process names to 25 characters; `agent.mjs` compares that much since 2026-12-12 (before, an exe with a
  longer name, such as `Sum-exp-clang-x64-rustcheck.exe`, counted as not running).
- The "gamma" console command only stores the value; `gr_gamma` is 0x5a6064.
- Compare captures only between the settled build and a Rust build, in one test folder: plain keeps never-written bytes (the
  font atlas), and an identical `GrTrace` does not prove identical pixels (2026-12-18).
- `poke ADDR BYTE` writes **one byte**; four pokes set an int. Check in `symbols/sum.symbols` that the address is `data`.
- Our own C++ (`modern/`, `experimental/`) must not keep data from `new` or a `std` container past a level: the game's
  `operator new` allocates from the current memory pool, which is emptied (`GlTrace` crashed, 2026-12-18). Use `malloc`.
- A scenario that saves can overwrite files in `savetest\`. Those that need a prepared folder name their setup in the header
  (`tools/savetest-setup.mjs`); copy `savetest\` first. Three old test saves were overwritten on 2026-12-18.
- The sweep reads `Summoner/Sum.exe` of the checkout it runs in. In a git worktree there is none, and every unit
  reports "lost" (an ENOENT error per unit): copy `Sum.exe` into the worktree's `Summoner/` first (git-ignored).
- A worktree's link build writes no `<exe>.addr` unless `build/hybrid-all/hybrid-addrs.txt` is copied in from the main
  checkout (2026-12-14). Every exe in a test folder needs its `.addr`: without it each agent command with a Sum.exe
  address (`callt`, `callstr`, `peek` ...) fails after a 10 s wait, and the run plays differently.
- One summon at a time (`skill_is_usable`). A scenario that summons again ends the creature with `calli 47f270 0` (`summon_dismiss`, what
  Banish calls); the `kill_summon` console command skips the creature's effects, and the next summon then crashes (2026-12-21).
- The globals image (second form) is read with the exe that wrote it: keep a copy of each exe beside its image, a rebuilt exe gives nonsense.
- Builds with `--data` share a cargo target folder per feature set: a test build made while planted faults are in the source leaves them
  in that library for the next build of the same set (2026-12-21). Rebuild the set after removing them.
- A run that can end in a modal error box (a parse error, `DebugError`) must be stopped by its own time limit with no restart loop:
  the box stays on the owner's desktop otherwise (2026-12-21).
- Stopping a `repro-run.mjs` from outside leaves `summonerfix.ini.before-repro`, and the next run refuses to start;
  stopping its parent shell can leave the node process running. Wait for it, then restore the ini by hand.
- Keep the toolchain's environment script outside `%TEMP%`: a copy there was deleted on 2026-12-21 (cause unknown), and every build then
  lost `VC6_DIR`. Screen traces of long editor runs are hundreds of MB each and filled C: on 2026-12-21; delete judged traces and stop
  runs when free space is low.
- A scenario with many agent commands close together (`items-popup`) never reaches its end: the commands fall behind the frames, and each
  build stops at a different point, so the traces differ late in the run without a real difference (2026-12-22). Space the commands out.
  Correction, 2026-12-24: there was a real difference too. The Rust harness stopped running commands once its 16 KB answer was full (round 15, fault F2,
  fixed in `harness/agent.rs`); the C++ only dropped the line.

## Evidence and history

- `src/decomp/NOTES-*.md`: the per-round notes of the byte matching.
- `docs/decomp-plan.md`: the whole decompilation story.
- `docs/hybrid-review.md`: the decompilation errors found by running the code.
- `src/decomp/include/DECISIONS.md`: why each matching device exists.
