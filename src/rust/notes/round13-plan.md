# Round 13 of the Rust port: plan (2026-12-21)

Drafted on 2026-12-21 at the owner's request, after round 12 (pushed, 414e4736). *(Was: "Not launched: it waits for the owner's go.")* **Stage 1 launched on 2026-12-21 at 16:45** from 218c66c7 with 5
agents, after the owner's go. *Stage 1 ended 19:13 with the gate passed (results at the end); stage 2 waits for the owner's go.* *(Stage 2 launched 20:41 the same day after the go and ended on 2026-12-22; results at the end.)* A separate agent reviewed the
draft against the code the same day (its main findings were checked by the lead), then the advisor reviewed the result. Both are worked in.

## Summary

Round 13 has two halves that hardly touch each other:
- **Functions:** the script editor, the list box it is built on, and the helpers only the editor uses: about 196 functions (18,700
  instructions), about as much as round 12.
- **Data:** the game's and the engine's 2,458 live data objects (70 MB), still defined in C++, move to Rust, with the 153 start-up
  initialisers and exit destructors that belong to them. A tool does about four fifths of the objects. The editor's own 161 objects follow
  its functions.

After it, two rounds remain (14 the host, 15 the glue), then the switch.

## How the counts on this page differ (added 2026-12-21)

They come from different tools and sets, so they are not expected to agree:
- **Data objects:** 2,458 is the census's live game and engine objects on the round 12 build (2,303 variables, 155 constants); 2,460 is
  the same count on round 11's build (round 12's plan); 2,555 is every object `data-to-rust.mjs` guards in the 177 units that are not
  multiplayer, Direct3D, Glide or script editor, live or not (**Inferred:** the difference is mostly the dead objects).
- **Units:** 170 to 171 are the census's units with live game data; 210 and 211 are the survey's units with any data, the script editor's
  included or not; 177 are the units the tool guards.
- **The list box:** 52 functions in round 11's ledger; 53 in this page's count of the merged round 12 build; 56 in `round13-lanes.md`, which
  also gives the lane the editor-only list box helpers (`set_sorted`, `set_font`, `clear_selection`).
- **The editor's bodies:** 117 are the census's "body" kind; 121 are every function body of the unit in the coverage build, console
  commands, an operator and a trivial one included.

## What the counts say (Observed, 2026-12-21, `cpp-census.mjs --rest` and `data-to-rust.mjs --survey` on the merged round 12 build)

| Part | Functions | Instructions |
|---|---|---|
| script editor and its dialogs, without start-up code | 126 | 14,334 |
| helpers only the editor uses (spheres and arrows, ray tests, small window calls) | 17 | 1,025 |
| list box (editor, the debug states screen, two multiplayer screens) | 53 | 3,359 |
| **functions together** | **196** | **18,718** |
| start-up initialisers and exit destructors: the game's | 153 | 3,155 |
| the same: the script editor's | 127 | 1,837 |

- `script_editor_create_ui` alone is 2,504 instructions; the next largest is 628.
- **Data:** 2,303 variables and 155 constants of the game and engine are live, 1,302 of them read by Rust today through the C++
  definition; the script editor has 161 more. Of all 3,400 objects (dead, multiplayer and Direct3D ones included) the tool raises no flag on
  2,692 (79%). The rest: 389 have a start-up initialiser, 146 also a virtual table (125 of them the editor's windows and buttons),
  167 are private to their file, 6 point into another section.
- **Not in this round:** the data of multiplayer (410 live objects), Direct3D and Glide (214), the glue (444), the host (476) and the harness (190). They go
  with their code in rounds 14 and 15.

## Step 0: before any lane starts

1. **An object-file check for data (new; the main check of this half).** It compares each symbol's C++ definition with the Rust one: size,
   alignment, bytes, and what each pointer points to, string literals by their text. It needs no game run and covers constants and dead
   objects. The globals image cannot be the main check (**Observed**): it lists only `.data` and `.bss`, so none of the 155 constants; any
   address it cannot name becomes `img`, so a pointer to the wrong text compares equal; and it skips objects whose sizes differ. It stays
   for the objects that start-up code fills.
2. **The data tool writes the C++ side for all units at once** (`#ifndef` guards, `extern` declarations), before the lanes start. 128 of
   the 210 units hold both kinds of objects (**Observed**), so each unit group gets two defines, `RUST_DATA_<GROUP>_AUTO` and `_HAND`. The hand
   lanes then edit only Rust files. The tool always reads a build with the groups off, because afterwards the C++ object no longer holds the
   data. `link-build.mjs` knows two hard-coded cargo features today; it needs general group switches that also work with `--rust-check` and
   `--retire`.
3. **A narrower "start-up initialiser" flag.** The tool flags every object an initialiser mentions. `level_mempool_buffer` (51 MB) is flagged
   only because its address is an argument (**Observed**, `s3d.cpp:98`). Separate "written" from "address passed", then size the hand lanes.
4. **Start-up code.** A constant start value is written as one and needs no code. For what is left, each unit **keeps its C++ initialiser
   slot, which calls that unit's Rust function**, so its place in the order is kept by construction. The order matters (**Observed**):
   command-line parameters append to a list, console commands drop a second one of the same name, and windows link into one list; the
   initialisers that stay C++ (multiplayer, Direct3D) use the same lists. Check: those three lists compared at `WinMain` between settled and
   `--rust`. The slots themselves go at the switch (added to "Before the switch").
5. **Exit destructors.** `WinMain` returns and the C runtime runs them. The review saw none that a player or a file would notice, but did not
   read them all. Each is read once; those without a visible effect are dropped and listed, any other is registered in the same order.
6. **The editor's input in Rust.** `input_os.rs` has no `ui_process` call (**Observed**), so the Rust editor would be deaf and no editor
   scenario could run on `--rust`. The C++ lines with their agent-mode gate go in first.
7. **The editor's shared helpers and renames** (`script_action_format`, `script_editor_store_string`, `script_editor_set_status`, the
   `show_*` functions, the callbacks `create_ui` points to), so that three porters can work in one file.

8. **The globals image made fit for the start-up objects.** It is the only check for what start-up code fills, and today it skips an object
   whose size differs, mixes text and raw words in one hash, and lists renamed statics as "only in". Sizes come from the debug information,
   each word is compared in one form, and names are matched across the rename. An address it cannot name is reported, not passed as `img`.
9. **A lock slot for `Sum-orig.exe`.** The original is single-instance on the whole machine and collided twice in round 12. The editor tester
   and the dual calls both need it.

## The data half: in waves, then by hand

What the tool can do goes in as three waves, each one build and one check: 10 units of different kinds, then half, then all. The other
objects go to three lanes by unit; they can start once step 0's guards are on main.

**Risks:**
- **Pointers in 32-bit fields** (`PTR32`) need the whole program below 4 GB. The linker flag `-largeaddressaware:no` guarantees it
  (below 2 GB); it and the image base stay.
- **Constants in the C++:** one used as an array size or a case label no longer compiles once it is `extern`; none was found in a limited
  search. *(The first draft feared different last bits. The review checked: round 10's 94 places are literal expressions, not named
  constants, and Rust reads 141 of the 155 through the C++ definition already. No difference is expected, **Inferred**.)*
- **Data shared with multiplayer and the back ends** must stay visible to the C++ under the same name.

**Checks:** the object-file check for every moved object, the globals image at `WinMain` for those with start-up code, then the batch.
The settled build keeps its own data and stays the reference.

## The functions half

| Lane | Contents |
|---|---|
| listbox | the class, 53 functions, and its three virtual tables and `ui_slider`'s; then the ten small accessors and four small constructors and destructors round 12 left |
| editor_files | everything that reads or writes files, and the dialogs that change scripts (action, parameters, new, `script_create`) |
| editor_windows | `create_ui`, the other windows and their callbacks, the action lists |
| editor_world | input, picking, drawing, placing and deleting, the ray and sphere helpers |

The list box need not come first: the editor can call the C++ one until the Rust one is there. When the functions are done, the same
porters move the editor's 161 objects and 127 start-up functions (125 objects are windows and buttons with virtual tables).

**The reference must be shown right first.** Round 12's trial compared one session with `Sum-orig.exe`. The door window, the click-object
window, camera navpoints, cutscene scripts, Load, dragging, the action lists, Del and towns were not tried. An editor tester plays them on
`Sum-orig.exe` (with the input patch in memory) and on the settled build, compares the files, and turns each into a repeatable scenario. **The
tester starts before the porters.** Clicked positions vary between runs of one exe and can round differently in the file, so a comparison places
nothing by mouse or runs each exe several times. The porters port against the settled build only what has been compared, or say so.

**Safety:** every editor run uses `SummonerToolchain\editor-test`, never a shared test folder and never `Summoner/`. Save overwrites tables and
can fill the disk (C221), so each run checks the lines it needs first and has a size and a time limit. That folder is therefore needed for this
round.

**Players:** the editor's windows never got input in v1.40. The Rust build does what the C++ does: agent mode only, unless the owner
decides otherwise. *Owner, 2026-12-21: all versions get the editor, after the port works in Rust; this round keeps agent mode.*

## Loose ends of round 12 (one agent)

- Animated characters that keep pointers into the emptied level memory: read by anything after a level change?
- Earlier difftests built with `llvm-objcopy --redefine-sym`: spot-check that they compared C++ with Rust.
- The settled build's first 43,008-byte memory block. *(Settled by the review: the two extra initialisers of `--rust` are function-local
  timers that round 6 moved to file scope; `level_script_eleh.cpp:59`.)*
  *Answered 2026-12-21 (the loose agent, Observed by AllocTrace): the 43,008-byte block is `localize_string_pool`'s buffer, which `--rust`
  keeps as a static array. The note above answers another question, the two extra initialisers; the first draft put both under one item.*

## Two stages, and the time (Inferred)

- **Stage 1:** step 0, wave 1 (10 units), the editor tester and the loose ends: 5 agents (the two helpers, the tester, the loose ends, the game
  agent). About 3 to 5 hours; round 12's step 0 took 1 to 4.5.
- **Gate:** stage 2 starts only when step 0 is on main and wave 1's three planted faults are all caught. If not, the data half stops there and
  the editor half goes on alone.
- **Stage 2:** the four porters, the three data lanes, waves 2 and 3, then the merge and the batch. About 11 to 14 hours. Round 12 needed 11 in
  all for a function half of this size; the pilots put the data at 60 to 75 agent-hours, which is a round's work by itself.
- If stage 2 runs long, the data lanes that need a hand become a round of their own. The waves and the editor do not depend on them.

## The agents (12)

Two helpers (the data tool, its check and the waves; start-up, exit and the editor's input), three data lanes, four function porters, the editor tester,
the loose ends, the game agent. The lead merges and keeps the counts.

## How it is accepted

- **Functions:** difftests with mutants, `--rust-check`, the editor scenarios with byte-identical files, and planted faults caught.
- **Data:** the object-file check, the globals and table images, and three planted faults per wave that must be caught: a wrong number, a
  wrong constant, a pointer to the wrong text.
- **At the merge:** the whole batch (405 scenarios and the new ones) on four builds, Vulkan on at least 20 scenarios, saves both ways, the
  sweep (0 lost), speed within 5%.
- **The census afterwards:** no live game or editor function outside the Direct3D, Glide and movie code,
  `gr_opengl_set_pixel_format` and the header inline `vector3::cross`; no live game, engine or editor data object defined in C++. Every other
  exception is listed by name.

## After round 13 (Inferred, no date)

Round 14, the host (display, input, movies, Vulkan, the features in `experimental/`, both shim layers, the harness's C++ half, a replacement for libjpeg); round 15, the glue,
with its 22 virtual tables, and stubs for multiplayer, Direct3D and Glide;
then the switch, and SummonerFix into the game's own code.

## Stage 1 results (2026-12-21, 16:43 to 19:13)

**The gate is passed (Observed).** All five agents finished; their work is on main (4524abca and the results commit after it).
- **Planted faults in wave 1** (a wrong number, a wrong constant, a pointer to the wrong text): `tools/data-check.mjs` caught all three in the linked
  exe. In the game, the screen trace caught the first two on the options screen, and the third stops the game at start-up (helper_a).
- **Wave 1** (group `first`, 10 units, 150 objects moved by the tool): on the final main, 36 scenarios on settled, `--rust` and
  `--rust --data first_auto`. 100 of 108 comparisons were identical at once; the 4 scenarios with a difference ran again and gave 12 of 12 identical
  (game agent). The data check: 150 of 150 the same.
- **The reference** for stage 2: 30 scenarios, settled against `--rust`, all identical; `--rust-check` and the rehearsal exe on five, 15 of 15.

**Step 0 (Observed unless marked):**
- **Data tool and guards:** all 177 units guarded, 12 groups with AUTO and HAND switches, all off by default. With every group off the guarded files
  preprocess to the same tokens in all 9 define sets, and the objects are identical with debug information stripped. The tool moves 2,198 of 2,555
  objects alone (86%); 357 need a hand, 336 of them start-up objects (`src/rust/notes/data-move.md`).
- **Start-up device:** each unit keeps its initialiser slot, which calls its Rust function; proved on three units. The order was observed by running
  (`tools/init-trace.mjs`): reverse link order, as predicted. *(Correction of step 0 item 4: a window's constructor does not link it into the window
  list, `ui_window::init` does, so that list is empty at `WinMain`.)*
- **Exit destructors:** all 180 read; none changes a file, the screen or a device, so all are dropped (`src/rust/notes/startup.md`; the table:
  `round13-exit-destructors.md`).
- **Globals image, second form:** sizes from the debug information, constants included, moved objects listed; settled against `--rust` only explained
  objects differ.
- **The table image read two tables wrongly** (`surface_types`, the footstep feedback tables), in round 12 too; fixed (2fe1584d, `table_image.md`).
- **The editor's input in Rust** (agent mode only) and **the four editor slots** with their rename windows (`round13-lanes.md` in this folder, copied from the round folder on 2026-12-21: listbox 56 functions,
  editor_files 54, editor_windows 42, editor_world 43; 18,682 instructions).
- **The editor tested against `Sum.exe`:** 10 scenarios, byte-identical files apart from positions that follow the mouse; 101 of 121 editor bodies ran
  (`editor-trial.md`, section 5). Found in both exes alike: C221's endless file and C222's 751st navpoint reproduced; a saved cutscene script loses
  its `#Objects` records (cause **Unknown**).
- **Loose ends:** the kept skeletons are not read before they are renewed (**Inferred** from the code); no earlier difftest compared Rust with Rust; the
  43,008-byte block is `localize_string_pool`'s buffer.

**Not yet covered (for stage 2):** the start-up device and the editor slots were checked by their own agents' runs, not by the game agent's set of 30;
the whole batch covers them. Wave 1's in-game run of the planted faults used the table image before its fix (the faults were caught by other traces).
A `--config fixed` Rust build was not searched for data differences.

## Stage 2 results (2026-12-21 20:41 to 2026-12-22)

**Done (Observed unless marked).** 11 agents; all lanes merged at 23:54 (4cdb55e8), the editor agent's scenarios at 01:22 (2293b80c). The
batch, the checks and the speed test are in [Parallel round 13](../../../docs/future/rust-port.md#parallel-round-13-2026-12-21-to-22).
- **Functions:** listbox 56, editor_files 54, editor_windows 42, editor_world 43 (195). Each difftest gave 0 differences and caught its
  mutants.
- **Data:** waves 2 and 3 by the tool, the hand objects by three lanes (131, 94, 132) and the editor's 161 by helper_b. Every group is on by
  default with `--rust`, `--rust-check` and `--retire` (5ef9a51a); `--data none` turns them off. `data-check.mjs`: 2,716 of 2,716 the
  same. Census: 108 live data objects stay C++, none the game's own (`data-move.md`).
- **Exit:** with all data on, 172 of the 180 exit destructors are gone and the exit writes the same `summoner.cfg` (`startup.md`).
- **The batch:** 416 scenarios on four builds; no difference that comes from the round. `items-popup`'s difference was the scenario's
  timing (withdrawn the same day).
- **The census's goal** ("no live game, engine or editor data object defined in C++; every exception listed by name") is met with the 108
  listed in `data-move.md`. The function goal leaves the Character constructor and destructor, `obj::~obj` and the conversation
  controller's destructor in C++ (**Observed** in the lanes' census; **Inferred:** they go with the glue's virtual tables in round 15).
