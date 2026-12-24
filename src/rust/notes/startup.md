# Start-up and exit: the static initialisers, the start-up device, the exit destructors (round 13, 2026-12-21)

helper_b's part of round 13's step 0 ([round13-plan.md](round13-plan.md), items 4 and 5). Not original code.

**Summary.**
- **The order is now observed** (it was Inferred): `tools/init-trace.mjs EXE` runs the exe under a debugger to `WinMain` and logs each
  static initialiser as it is entered. In the plain, the settled and the `--rust` builds every initialiser runs once, all before
  `WinMain`, in exactly the order `tools/init-order.mjs` predicts: the `.ctors` list from its last entry to its first, i.e. **reverse link
  order**.
- **The device:** a unit whose start-up objects go to Rust keeps one C++ initialiser of its own, a *slot*, which calls that unit's Rust
  function `rs_startup_<unit>`. The unit's place in the order is therefore kept by construction. Default off: `RUST_INIT_<UNIT>`.
- **Proved on three units:** `game/summoner.cpp` (nine command-line parameters, three console commands, the options' defaults),
  `game/combat.cpp` (three console commands) and `vsdk/unnamed_ui_manager_0x52f570.cpp` (the head of the window list and the tooltip
  timer). Results below.
- **Exit:** the 180 exit destructors of the game's and the engine's units were read; none is seen by a player or a file. All 180 are dropped
  (table below).

## 1. The order, observed

`node tools/init-trace.mjs EXE [--all]` (2026-12-21): `tools/init-trace.cpp`, built with clang into `build/init-trace`, starts the exe as
a debuggee, puts an `int3` on every initialiser `init-order.mjs` lists and on `WinMain`, prints each hit and puts the byte back, and ends
the process at `WinMain`: no window opens and no game code runs. FFmpeg's DLLs come from `FFMPEG_DIR`; no test folder is used.

**Observed, 2026-12-21:**

| Exe | Initialisers | Result |
|---|---|---|
| main's plain experimental x64 of 2026-12-20 | 120 | each once, all before `WinMain`, the predicted order |
| main's `--rust` of 2026-12-20 | 127 | the same |
| this branch's settled (`--define SETTLE_UNINIT`) | 120 | the same |
| this branch's `--rust` with the three `RUST_INIT_*` units | see section 3 | |

So `init-order.mjs` can be trusted, and an exe's order can be checked without running it.

**Against Sum.exe (Inferred, from the code, not run):** VC6's `_initterm` runs the table `0x5885xx` from its first entry to its last, in
link (address) order, so the clang builds run the units **in the reverse of the original's order**. Within a unit the order is the same
(source order). The only places where the order between units shows are the three lists: command-line parameters (looked up by name; no
two have one name), console commands (kept sorted by name; a second command of the same name would be dropped, and there is none:
143 names, no two equal ignoring case) and windows (not linked at start-up, below). So no difference follows (Inferred).

## 2. The device

```
// in the unit, under RUST_INIT_<UNIT> (engine/rust/startup_rust.h)
STARTUP_STORAGE(console_command, ccmd_bloodspots);   // the object as zeroed bytes under its symbol: no constructor, no exit destructor
...
STARTUP_SLOT(combat)                                 // after the last one: a C++ initialiser that calls rs_startup_combat()
```

- `STARTUP_STORAGE(T, name)` declares `extern T name;` and defines `name` as `sizeof(T)` zeroed bytes with clang's alignment for it (16 from
  16 bytes on). When Rust owns the data (the data tool's `RUST_DATA_<GROUP>_HAND`), the tool's `extern` declaration stands in its place
  and the slot stays; `rs_startup_<unit>` refers to the objects by their C names and does not change.
- `STARTUP_SLOT(unit)` is `static const bool startup_slot_<unit> = (rs_startup_<unit>(), true);`: clang puts it in the unit's own
  `_GLOBAL__sub_I_<unit>.cpp`, at the unit's own place in `.ctors`.
- `src/rust/pathfinding/src/startup.rs` and one file per unit, `startup/<unit>.rs`: `rs_startup_<unit>` fills the objects **in the
  unit's definition order**. A class object is built by its own public constructor through `modern/rust_startup.cpp`
  (`startup_c_console_command`, `startup_c_cmdline_param`, `startup_c_ui_window`: placement `new`), so the C++ virtual table stays and
  the constructor reaches its owner (the Rust of `console_saves` and `object_life`; both compared under `--rust-check`). A constant start
  value (the timer's `-1`, the options' defaults) is stored by the function while C++ holds the bytes; once Rust owns them it becomes the
  static's start value.
- **All start-up objects of a unit move together.** A C++ initialiser left in the unit would run before or after the whole slot,
  not between two of the objects.
- **Exit:** the storage has no destructor; see section 4 for why none is registered.
- **Before `WinMain`** nothing of the game is set up (no log, no ini, no memory pool): a start-up function may only store and call
  constructors.

## 3. The three units, checked (Observed, 2026-12-21)

| Unit | Start-up objects | Rust | Kind |
|---|---|---|---|
| `game/summoner.cpp` | `Summoner_options`, nine `CmdLineParam`s (`-port` ... `-dsinit`), `ccmd_gamma`, `ccmd_play_sound`, `ccmd_stop_sound` | `startup/summoner.rs` | appends to the command-line list |
| `game/combat.cpp` | `ccmd_bloodspots`, `ccmd_death`, `ccmd_Super_power` | `startup/combat.rs` | registers console commands |
| `vsdk/unnamed_ui_manager_0x52f570.cpp` | `ui_tooltip_timer`, `ui_window_sentinel` | `startup/ui_manager.rs` | builds the window list's head (a C++ class with a virtual table) |

Builds: the worktree's settled (`--define SETTLE_UNINIT`) and `--rust --define RUST_INIT_SUMMONER --define RUST_INIT_COMBAT --define
RUST_INIT_UI_MANAGER`; both `unresolved 0; multiply defined 0`. One test folder, the short Undead Rider load (120 frames), `repro-run.mjs
--globalsimage --startuplists`.
- **Order:** `init-order.mjs` settled against `--rust`: the 119 initialisers both have run in the same order; the three units'
  `_GLOBAL__sub_I_` are at their places, now holding the slots (`startup_slot_summoner` ...). `init-trace.mjs` on the `--rust` exe: 127 of
  127 in the predicted order. The exe has no exit destructor left for those objects (`__dtor_cmdline_param_port` and the others are gone).
- **The lists at `WinMain`** (`startup-lists-diff.mjs`): settled twice identical; settled against `--rust` identical, element by element:
  13 command-line parameters, 149 console commands (callbacks named the same), 0 windows (the head is set up, the list is empty: a window
  is linked by `ui_window::init`, not by its constructor; the plan's "windows link into one list" holds from `ui_init` on, not at start-up).
- **The globals image at `WinMain`:** settled against `--rust`: 3,177 objects in both, all identical (table_image.md, second form).
- **The state trace** of the 120 frames: identical in all four runs.
- **A swap is caught:** a build with `-eax` and `-pack` swapped in `startup/summoner.rs` (made and run, never committed):
  `startup-lists-diff` says `cmdline: differs at element 6: -eax ... | -pack ...`, "the same elements in another order"; the globals image
  shows the four parameters' links differ. The state trace of the same run is identical: only these two checks see an order fault.

**Devices still C++ while a unit's start-up objects stay C++:** nothing. The slot is the unit's only initialiser under `RUST_INIT_<UNIT>`.

## 4. The exit destructors (Observed, 2026-12-21)

The list: every `__dtor_` function of the plain experimental x64 exe of 2026-12-20, **180 objects**, 126 of them the script editor's
windows and gadgets. Each class's destructor was read in its unit. The whole table (object, unit, class, what it does, seen?, decision) is
`R13\helper_b\exit.md` (the round folder); by class:

| Class (objects) | What the destructor does | Seen by a player or a file? |
|---|---|---|
| `ui_button` 46, `ui_inputbox` 25, `ui_static` 18, `ui_listbox` 14, `ui_radio_button` 10, `ui_container` 5, `ui_checkbox` 2 | clears its state bitmaps (button, static), frees list entries (list box), unlocks its mask bitmap (container); then the gadget's: clears `ui_current_gadget` if it is this one, frees its tooltips | no: memory and lock counts |
| `ui_window` 17 | unless `ui_process` is running: clears its bitmaps, frees or ends its gadgets, unlinks itself, frees its tooltips | no |
| `CmdLineParam` 14 | frees its argument's heap copy, unlinks itself | no |
| `StringPool` 14, `NoRlsAllocPool` 3, `s3d_level` 1, `conversation` 1 | frees its heap buffer or blocks (the last two through their pool member) | no |
| `Character` 3, `container` 1 | `type = 0` (and `num_items = 0`) | no |
| `effect_object` 2, `cutscene` 1 | empty | no |
| `camera` 1 (`game_camera`) | if a camera sequence runs: frees it, pops the camera state, clears `game_flags` 0x800 | no |
| `character_instance` 1 | frees its four buffers | no |
| `File` 1 (`effect_stream_file`) | closes the file if one is open | no: the stream only reads (mode 1), and the C runtime closes open files at exit anyway. `FileTrace` logs the close if a stream is open at exit |

**Decision: drop all 180, register none.** They run after `WinMain` returns (or at `exit()`), after every handler registered later
(`key_close`, `mouse_close`, `snd_close`, `timer_close`, `file_shutdown` ...: function code, which stays with its module and is not in
this table). Dropping them changes no file, no screen and no device state. One trace can see it: `FileTrace`, if an effect stream is
open at exit (Inferred: rare; not seen).

## 5. What stage 2 must know

- **A unit's start-up objects move together**, with one `STARTUP_SLOT` after the last of them, and the Rust fills them in definition
  order. A unit that keeps one C++ initialiser for an object it does not move breaks the order inside the unit.
- **Classes with virtual tables** (`ui_window` and the other gadgets, `effect_object`, `Character` ...) are built by their C++
  constructor through `modern/rust_startup.cpp` (add one `startup_c_<class>` per class). The 125 editor windows and gadgets need the
  gadget constructors added there.
- **Constant start values** become the Rust static's start value once Rust owns the bytes; until then the start function stores them.
- **No exit destructor is registered** (section 4). A lane that finds a destructor with a visible effect writes it in
  `R13\lead\requests.md`; the device would then be `startup_c_atexit` from the slot, at the same place.
- **Checks per unit:** `init-order.mjs` (order), `startup-lists-diff.mjs` and `globals-image-diff.mjs` at `winmain` (settled against the
  build), each with a planted swap or wrong value once per lane.
- **With the data tool** (`RUST_DATA_<GROUP>_HAND`): the tool's `extern` declaration replaces `STARTUP_STORAGE`, and the slot stays under
  `#if defined(RUST_INIT_<UNIT>) || defined(RUST_DATA_<GROUP>_HAND)`. The Rust start function does not change.
- **Sum.exe's order is the reverse of ours between units** (section 1): harmless today (Inferred); a new list that depends on the order
  between units would differ from the original.

## 6. Stage 2 (helper_b, 2026-12-21, from 20:42)

### The constructors (`modern/rust_startup.cpp`)

The lanes asked for these, and they were added as asked (**Observed**: they compile with the `--rust` defines, and the size asserts hold):
- gadgets: `startup_c_ui_button`, `_ui_inputbox`, `_ui_container`, `_ui_listbox`, `_ui_static`, `_ui_checkbox`, `_ui_radio_button` (the radio button
  has no constructor of its own: the implicit one runs the check box's constructor, then stores its own virtual table);
- `startup_c_norlsallocpool`, `startup_c_string_pool_size(p, max_length)` (`StringPool(int)` allocates its buffer at start-up, as in the original);
- data_a's `startup_c_dialogue_box`, `_dialogue_topic_list`, `_conversation`, `_conversation_controller`;
- data_b's `startup_c_container`, and data_c's `startup_c_character`, `startup_c_obj(p, type)` (links the object when `type != 0`), `startup_c_cutscene`,
  `startup_c_effect_object`.

All of them are declared `pub` in `startup.rs`. An array is built one element at a time, in index order: clang's initialiser of the unit does the
same (**Observed** for the editor's two arrays). `startup_rust.h` gained `STARTUP_STORAGE_ARRAY(T, n, name)`.

A unit whose start-up objects all have a constant start value gets that value as the Rust static's start value and no slot (data_b and data_c).
Its `_GLOBAL__sub_I_` is then gone, and `init-order.mjs` lists it as only in the settled exe; the lane names each such unit in its notes.

### The script editor's start-up objects

`game/unnamed_script_editor_0x4de0b0.cpp` has 130 start-up objects:
- the action defaults table;
- the status timer;
- 125 windows and gadgets (12 windows, 43 buttons, 25 input boxes, 17 statics, 11 list boxes, 5 containers, 10 radio buttons, 2 check boxes;
  two of these entries are arrays of 5);
- the allocation pool;
- two console commands.

The editor dialogs unit has no start-up object. `startup/script_editor.rs` (`rs_startup_script_editor`) fills them in the order clang's initialiser
runs them; that order was read from the unit's object file and is its definition order. The device is `RUST_INIT_SCRIPT_EDITOR`. The slot comes
after `ccmd_render_s3d_navpoints`, the unit's last start-up object, which is near the end of the file.

helper_a's group `editor` (369d1d2b; `RUST_DATA_EDITOR_AUTO` / `_HAND`) makes Rust own the bytes. In `data/editor/hand_...rs`:
- the defaults table has the constructor's 33 records as its start value, and the timer has -1 (the start function stores both again);
- the 128 other objects stay zero until the start function builds them.

**Checks (Observed, 2026-12-21):**
- `--rust --define RUST_INIT_SCRIPT_EDITOR` links with `unresolved 0; multiply defined 0`.
- `init-order.mjs` against main's `--rust`: the same order, 127 of 127. No `__dtor_script_editor_*` is left in the map.
- The strict sweep of the editor unit: 109 matched, 0 lost.
- The short Undead Rider load (120 frames), the settled build (`--define SETTLE_UNINIT`) against `--rust` plus the device, one test folder:
  - the state trace is identical;
  - the start-up lists are identical element by element: 13 parameters and 149 console commands (`remove_nav` and `render_s3d_navpoints`
    included, callbacks named the same), 0 windows;
  - the globals image at `WinMain`: 3,356 objects identical, 0 differ. The editor's gadgets were compared word by word: virtual table,
    tooltip list heads, zeros. Of the objects only in one exe (53 only in settled, 27 only in `--rust`), none is the editor's except the slot's
    own flag `startup_slot_script_editor`. The rest are objects that `--rust` holds in Rust (the object slots, localize, the character tables ...).
- `--rust --data editor_auto,editor_hand` (437f9751): all 161 objects are Rust's, and the slot calls the same start function.
  - It links with `unresolved 0; multiply defined 0`.
  - `init-order.mjs` gives the same 127 initialisers in the same order.
  - `data-check.mjs --units "script_editor|editor_dialogs"`: 161 objects the same, 0 different, 0 not compared. The 130 start-up objects are
    checked for size, alignment and kind; 8 are padded to their alignment in Rust.
  - The Undead Rider load against settled: the state trace and the start-up lists are identical. The globals image at `WinMain` and after
    `GameInit` lists 184 objects as moved (the editor's 161 among them), and none of the editor's differs. The objects that differ or are
    only in one exe are the same ones as without the group (`localize_*`, `item_obj_pool`'s size, the harness's message handler, the install
    path that holds the exe name).
  - First reading of that image: all 161 editor objects came out as "only in A". The exe copy beside the image had no `.map`, so the tool
    did not see the Rust statics. With the map: as above (docs/tools.md).
  - The strict sweep of the two editor units after the merge with helper_a's guards: 113 matched, 0 lost.
- **Two planted faults** (one build, `build/hb-plant`, its own cargo folder; never committed; the source was put back before anything else
  was built):
  - a wrong start value: `wander`'s `arg0c` 50 to 51 in the Rust static;
  - a swapped registration: `remove_nav` registered with `render_s3d_navpoints`'s callback.

  Results:
  - `startup-lists-diff` caught the second: `command: differs at element 94: remove_nav ... fn:_Z14cmd_remove_navv | ...
    fn:_Z24cmd_render_s3d_navpointsv`.
  - The globals image caught both, at `WinMain` and after `GameInit`: `script_action_default_table +48 32... | 33...` and
    `ccmd_remove_nav +16`.
  - The state trace of the same run is identical, and `data-check` passes both. By design, data-check compares only the size, alignment
    and kind of a start-up object, so a start-up value is the globals image's to check.
- **The editor scenarios** (editor agent, 2026-12-21 22:18, `R13\editor\results\helper_b-437f9751.txt`). All 13 scenarios, settled against
  `--rust --data editor_auto,editor_hand`:
  - the written files are byte-identical in all 13;
  - the state, pictures, screen, files, GL, sound and table image traces and the captures are identical in all 13;
  - GrTrace differs in 11. It also differs between two runs of the settled build (stale vertex flags of the editor's line markers; editor_world
    settles it), so it is not counted.

  Verdict: PASS. Also seen: the folder's peak growth during a run is about 1 MB on the Rust build and about 40 KB on settled. What the extra
  file is was not looked at (**Unknown**).

### Exit with all data on (Observed, 2026-12-21 22:40)

The exe: helper_a's all-data build of 22:16, `--rust --data all` (helper_a's branch: waves 2 and 3, data_a, data_b, data_c and this branch merged;
copied with its `.map`). The reference: this branch's settled build.
- **Exit destructors left:** the all-data exe still has 8 `__dtor_` of the 180 in the plain exe. 172 are gone. The 8 belong to units outside round
  13's data and run as before:
  - `state6_window`, `state6_button` and `state6_listbox` (the debug states screen of `mlayout`, class multiplayer);
  - `cmdline_param_fb2`, `_rz` and `_vertexfog` (the Direct3D and Glide units);
  - `replay_names` (a check device in `modern/rust_level_load.cpp`, a `StringPool`);
  - `characters_pool_lifetime_object` (round 3's device in `game/living_entity.cpp`, `--rust` only: it builds the Rust-owned
    `living_entity_pool` in place, and at exit its destructor runs `~Character` on each record, which only sets `type = 0`).
- **The run:** one test folder, the Undead Rider save, 300 frames, then the agent's `quit` (a normal exit: `WinMain` returns and the C runtime runs
  its exit handlers). Order: settled, all-data, settled again.
  - The state trace and the file trace are identical. The file trace shows 0 files written and the same 242 tables opened.
  - `summoner.cfg`, which the game writes at the end, is byte-identical after each of the three runs (one MD5).
  - The `savetest\` saves are unchanged.
  - The same files changed in the folder in all three runs. The only differences: `summonerfix.log` (the exe's name, the address count, the
    line "rust harness: RustHarness=1") and `agent\result.txt`, which the harness leaves after the all-data run's last command.
- **So** nothing a file or the player sees changes at exit with all data on. This is the stage 1 reading of the 180 destructors (section 4),
  now confirmed by a run.

**Not covered:** an exit with an effect stream open (`effect_stream_file`, section 4: `FileTrace` would log its close), the editor at exit, and
the 32-bit and `--retire` builds.

## 7. The retired build (round 15 stage 2, 2026-12-23)

`link-build --retire all` has no C++ initialiser of the game's any more. `--rust`, `--rust-check` and the plain builds keep their slots.
- **The list:** `src/rust/pathfinding/src/startup/order.rs`, a table of the start-up functions in the order `init-trace.mjs` observed on the retired exe
  before the change. It is written by hand from now on: a new unit gets a row.
- **When it runs:** first thing in `rs_main_loop_WinMain`. Before, the C runtime ran the slots before `main`. Between the two lies only the runtime's own
  `main` (it cuts the command line), which touches nothing of the game (Inferred from crtexewin.c and `src/rust/game/src/main.rs`).
- **The switches:** row `startup` of `--retire` (`RUST_STARTUP_RETIRED`, cargo feature `retired_startup`): `STARTUP_SLOT` is empty, `modern/rust_startup.cpp`
  compiles to nothing, the `startup_c_*` constructors bind to the classes' own. The row needs `main_loop` (its WinMain runs the list) and every data
  group; link-build refuses the list otherwise.
- **`ui_radio_button`** has no constructor of its own: `startup_c_ui_radio_button` in order.rs runs the check box's and sets the radio button's table.
- **No exit destructor** is registered (section 4: none is seen by a player or a file).
- **Checking the order:** `init-order.mjs OLD NEW` reads the table `rs_startup_order` from the exe and compares it with the slots of the old one;
  `init-trace.mjs` puts breakpoints on the table's functions and ends at `rs_host_display_init`, WinMain's next call.

### Checks of the retired build (Observed, 2026-12-23)

The exe: this lane's branch, `--retire all` (122 modules), and the cargo exe made from it. The first build also had eight objects of `files`, `mem_time` and `tables_game` in Rust, which
this lane then left to those modules; the six scenarios and the planted crash ran on that one. The final build repeated the link, order and trace checks, three of the scenarios
(`writer-r9-help-credits`, `writer-dialogue-wolong-v3`, `writer-fxs-palace-lamps`) on link-build's exe and the first of them on the cargo exe: all OK. `golden-diff` never judges `DsTrace`
(its golden is unpaced), so the sound device's calls are not proved by these runs.

| Check | Result |
|---|---|
| link | unresolved 0, multiply defined 0; `align-check` 0 misaligned of 21,017 |
| `init-order.mjs` against the retired exe before the change | the 67 start-up functions in the same order |
| `init-trace.mjs --main`, both exes | `main` after the 5 initialisers left (four of other lanes' glue, libc++'s), `WinMain`, then the 67 in the predicted order |
| `--rust` against the base's exe | every section byte for byte the same; strict sweep 0 lost |
| `golden-diff`, start-up lists included: `mainmenu-screen`, `writer-r9-help-credits`, `writer-dialogue-wolong-v3`, `writer-fxs-palace-lamps`, `writer-console-frame`, `ui_core-options` | 6 of 6 OK on link-build's exe, 6 of 6 on the cargo exe |
| `writer-load-hops`, link-build's exe (without HostTrace) | all as golden but the table image: `pf_grid` (known) and 5 doors of KhosaniLab. The base's retired exe differs from golden at the same 5 doors, so the change is not the cause; why was not looked at (**Unknown**) |
| planted fault: `[Debug] RustBitmapsFault=1` and `RustGr2dFault=1`, which the new `bm_init` and `gr_init` bodies read | caught (picture, `GlTrace`, `GrTrace`, captures) |
| `[Debug] PlantCrash=200`, both exes | the report is written to `errorlog.txt`, the process ends by itself within 16 s, no box |
| 26 of main_loop's hand-written callbacks against the C++ object of the base, stubbed callees, random arguments (s2_scripts' harness, not in the repository) | equal in 1,538 calls; a planted wrong index caught. For eight of them the C++ callee behind the callback was written again for the stub, so those show less |

**Not checked:** the Win32 bodies (log file, clock, `CreateProcess`) but through the planted crash; `launch_updater` was not run. `glue-rewire --verify` calls 28 bindings of
main_loop.rs and startup*.rs wrong: their names (`_Z...`) are defined only under a `retired_` feature or in C++, and the tool looks in an IR without either. The link resolves them.
