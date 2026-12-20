# Round 12 of the Rust port: plan (draft, 2026-12-20)

Drafted on 2026-12-20 at the owner's request, after round 11 (pushed, c418525a), with the advisor. **Not launched.**

## Summary

Round 12 ports the rest of the game's and engine's code except the script editor: about 258 functions (19,077 instructions).
They stayed C++ for structural reasons (objects with destructors, virtual tables, variable arguments, the allocators), so the round
first makes one tested device for each reason and then uses it everywhere.

The planning also counted, for the first time, **everything** C++ in the Rust exe, not only functions. It found work that no plan had:
about 2,460 data objects that C++ still defines, and the glue between the two languages. So the way to the switch is
**rounds 12, 13 and 14, then the switch**, not 12 and 13.

## What the planning found (Observed, 2026-12-20, `tools/cpp-census.mjs --rest` on c418525a)

| Still C++ in the `--rust` exe | Size | In an earlier plan? |
|---|---|---|
| game and engine functions to port | 430 (25,476 instructions), plus 10 small ones of round 11's units | yes |
| the script editor | 253 functions (16,152) and 20 helpers only it uses (1,066) | yes |
| **data objects of the game and engine** | **2,307 variables and 153 constants, 70 MB, in 171 units** | **no** |
| virtual tables | 10 in the game's units, 16 in the glue | no |
| **glue of the Rust modules** | **8,865 functions (50,148)** | **no** |
| Vulkan renderer, host, features | 109 (12,993), 50 (4,660), 59 (5,110) | yes |
| OpenGL and DirectSound shims | 139 (21,270) | yes |
| test harness and traces | 155 (43,846) | yes |
| libjpeg 6b (C) | 125 (12,862) | yes |

- **The ledger holds:** every one of its rows is unchanged. The census now also lists 12 functions of round 11's units, which the ledger
  left out: the Direct3D and Glide draw lists (not carried over) and 10 small ones (320 instructions).
- **The data.** Rust reads 1,282 of the 2,460 objects today, through C++ definitions. Each must be defined in Rust at the end, with the
  same start value. The 118 static initialisers are the same job.
- **The glue is mostly not work to port (Inferred from a rule of thumb: names and callees).** 2,430 functions only pass a C++ call to Rust,
  and 4,241 are callbacks whose target is itself Rust: both kinds vanish when the caller is Rust. 588 are counters and reports. What remains
  is about 1,600 functions with 16,500 instructions, most of them field access or calls into the host.
- **The rehearsal exe (56 modules retired) removes almost none of it:** 8,640 glue functions and 2,430 data objects remain. It proves that
  reference bodies can go, not that C++ can.

## Scope

| Part (cpp-left.md) | Functions | Instructions | Lane |
|---|---|---|---|
| allocators | 22 | 409 | step 0 |
| file, string and timer objects (part of "object life" and "tables") | about 20 | small | step 0 |
| table parsers | 23 | 6,387 | 1 and 2 |
| path graph loader, asset files | 31 | 3,085 | 3 |
| spell cast, object life, small rest | 100 | 3,948 | 4 |
| main loop, crash handler | 33 | 2,229 | 5 |
| console, saves | 49 | 3,019 | 6 |
| **together** | **258** | **19,077** | |

**Not in this round:** the script editor and the listbox (round 13), the 118 static initialisers (they go with the data, round 13), the two
movie functions (the host, round 14), multiplayer, Direct3D and Glide.

## Step 0: one device for each reason

Made and tested before the porters start, by the lead's helpers:

1. **Objects that live in a frame** (`File`, `TextFile`, `LineFile`, `StringPool`, `NoRlsAllocPool`): their constructors and destructors in
   Rust first, with an explicit order of destruction. Then a parser owns its file itself, without a C++ frame.
2. **Virtual tables.** A constructor writes a pointer to one. 26 are live. Decide which table a Rust constructor stores while C++ still
   derives from the class, and test it on one class.
3. **Functions with variable arguments** (`console_printf`, `TextBuffer_printf`, `hprintf`). Stable Rust can define them (**Observed**: rustc
   1.100.1 compiled one, and a C program called it and read its argument back). No nightly toolchain is needed.
4. **The allocators.** Round 7 stopped because fresh memory holds different bytes in every run. New: `[Debug] FillAlloc`, which fills every
   fresh block with a fixed byte in both builds, under repeatable runs only. It goes on the list "Before the switch". It also tests whether
   the odd pixels of round 11 (cause Unknown) are reads of fresh memory.
5. **An image of the tables.** A parser cannot run twice, so check mode does not cover it. New: a hash and a dump of every table and pool after
   `GameInit` and after each level load, compared between the settled build and `--rust`.
6. **The start-up order**, read from the linked exe's initialiser table, and an image of all globals at `WinMain`. Round 13 needs both.

**Two pilots for the later rounds,** one agent each:
- **Data:** one unit's variables move to Rust, with a tool that reads their types from the debug information. The result is a rate per object.
- **Glue:** in one retired module, calls from Rust to Rust no longer pass through C++. The result shows how much a tool can do.

## Rules for the lanes

- **Parsers** are accepted by the table image, `FileTrace` and a difftest on the game's real tables plus made-up broken ones (a missing
  `#End`, names that are too long, a full table). `DebugError` must be reached with the same text and line.
- **The spell cast** (`spell_cast_execute`) draws random numbers and spawns objects: same calls, same order; dual calls against the original.
- **The path graph loader** runs for every level: the 48-level run, and the loaded graph compared byte by byte.
- **The main loop** decides the order of everything: the whole batch is its test.

**Functions that a normal scenario cannot show,** each with its own check:

| Function | Why | Check |
|---|---|---|
| `frametime_wait_us` | repeatable runs skip it | a free run, frame times measured |
| `RecordExceptionInfo`, `hprintf` | run only in a crash | a difftest with a made-up crash record; then one planted crash |
| `launch_updater` | starts an external program | read only, its command line compared in a difftest; never run |
| `saveload_delete_save`, `saveload_save_to_slot`, `automap_labels_save` | delete or write files | in a prepared `savetest\` folder, copied first, `FileTrace` |

## The script editor: a trial now, the port in round 13

It has no scenario, 46 functions marked `likely` and 8 `unsure`, and our C++ of it has hardly been played. On 2026-10-25 it opened under the
test tool, but its buttons did not answer the tool's clicks (modern-port.md). So in this round one agent only:
- finds out why the clicks do not arrive, and makes the editor usable by the test tool;
- plays one editing session on `Sum-orig.exe` and on the settled build and compares the files both write.

**Safety:** Save writes over the folder's table files, and bug C221 makes it fill the disk when a table lacks a line it looks for. The trial
uses its own copy of the game folder, checks those lines before each Save, and limits the run time.

## The agents (10)

Six porters, the helper for step 0, the pilots and the editor's trial (one agent, in turn), the scenario writer, and the game agent. The
lead keeps the ledger. Step 0's devices 1 to 5 come before the porters that need them; lanes 3 and 5 can read and test first.

Round 11's rules stay: one build per branch, made by the game agent; four test folders and no more (the processor was at 97%);
`--pixtrace 60 --gltrace` always; a differing scenario runs again before it is judged; worktrees get `Sum.exe` and `third_party/jpeg6b`.

## How it is accepted

- **Per lane:** state trace, `GrTrace`, `GlTrace`, `PixTrace`, captures and the new table image identical between the settled build and
  `--rust`; check mode without a difference where it applies; planted faults and mutants caught.
- **At the merge:** the whole batch on four builds, Vulkan on at least 20 scenarios, saves exchanged both ways, the sweep (0 lost).
- **`cpp-census.mjs --rest`** runs before and after: the round's result is what left C++, not what was planned.
- **Speed:** within 5% of the C++ build (round 11: within 1%). The allocators and the main loop are the risk.

## Expected time (Inferred)

About 10 hours: step 0 about 2, the porters about 3, the merge and builds about 1, the batch about 4.5 (361 scenarios and the new ones on four
builds; round 11 needed 4 hours 16 minutes).

## After round 12 (Inferred, no date)

1. **Round 13:** the script editor and the listbox (about 325 functions, 20,500 instructions); all data and the static initialisers move to Rust.
2. **Round 14, the host:** display, input, movies, the Vulkan renderer, the features, both shim layers, the test harness's C++ half, and a
   replacement for libjpeg. SummonerFix is separate from the exe and is planned after the switch.
3. **The switch:** the glue goes, all C++ out in one step, then the full test and the list "Before the switch".

The two pilots decide whether the data fits into round 13.

## Questions for the owner

1. **The go for round 12**, with 10 agents.
2. **The script editor in round 13** instead of now. Recommended: its C++ must first be shown to work, otherwise there is nothing to
   compare the Rust with.
