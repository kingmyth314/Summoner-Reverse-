# Round 13 of the Rust port: plan (draft, 2026-12-21)

Drafted on 2026-12-21 at the owner's request, after round 12 (pushed, 414e4736). **Not launched**: it waits for the owner's go. The advisor was not available, so a separate agent reviewed the
draft against the code the same day; its main findings were checked by the lead and are worked in.

## Summary

Round 13 has two halves that hardly touch each other:
- **Functions:** the script editor, the list box it is built on, and the helpers only the editor uses: about 196 functions (18,700
  instructions), about as much as round 12.
- **Data:** the game's and the engine's 2,458 live data objects (70 MB), still defined in C++, move to Rust, with the 153 start-up
  initialisers and exit destructors that belong to them. A tool does about four fifths of the objects. The editor's own 161 objects follow
  its functions.

After it, two rounds remain (14 the host, 15 the glue), then the switch.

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
4. **Start-up code.** A constant start value is written as one and needs no code. What is left becomes one Rust function **per unit**, called in
   the order `init-order.mjs` gives. The order matters (**Observed**): command-line parameters append to a list, console commands drop a
   second one of the same name, and windows link into one list. The initialisers that stay C++ (multiplayer, Direct3D) use the same lists, so
   the hook must run each Rust one in its old place between them. A plain start-up entry in the Rust library would run before all of
   them (**Inferred**: it is linked last, and the entries run in reverse).
5. **Exit destructors.** `WinMain` returns and the C runtime runs them. The review saw none that a player or a file would notice, but did not
   read them all. Each is read once; those without a visible effect are dropped and listed, any other is registered in the same order.
6. **The editor's input in Rust.** `input_os.rs` has no `ui_process` call (**Observed**), so the Rust editor would be deaf and no editor
   scenario could run on `--rust`. The C++ lines with their agent-mode gate go in first.
7. **The editor's shared helpers and renames** (`script_action_format`, `script_editor_store_string`, `script_editor_set_status`, the
   `show_*` functions, the callbacks `create_ui` points to), so that three porters can work in one file.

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
tester starts before the porters.** They port against the settled build only what has been compared, or say so.

**Safety:** every editor run uses `SummonerToolchain\editor-test`, never a shared test folder and never `Summoner/`. Save overwrites tables and
can fill the disk (C221), so each run checks the lines it needs first and has a size and a time limit. That folder is therefore needed for this
round.

**Players:** the editor's windows never got input in v1.40. The Rust build does what the C++ does: agent mode only, unless the owner
decides otherwise.

## Loose ends of round 12 (one agent)

- The crash after a chain of summons: play it on `Sum-orig.exe` with real casts. If it crashes too, it goes into game-bugs.md.
- Animated characters that keep pointers into the emptied level memory: read by anything after a level change?
- Earlier difftests built with `llvm-objcopy --redefine-sym`: spot-check that they compared C++ with Rust.
- The settled build's first 43,008-byte memory block. *(Settled by the review: the two extra initialisers of `--rust` are function-local
  timers that round 6 moved to file scope; `level_script_eleh.cpp:59`.)*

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
