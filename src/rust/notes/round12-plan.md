# Round 12 of the Rust port: plan (draft, 2026-12-20)

Drafted on 2026-12-20 at the owner's request, after round 11 (pushed, c418525a), with the advisor. *(Was: "Not launched.")* **Launched on
2026-12-20 at 15:22** from 7f28d2f8 with 12 agents, after the owner's go. The lanes' function lists were made by the lead's `split12.mjs` from
`cpp-left.md` (236 functions, 18,673 instructions, as in the scope table).

## Summary

Round 12 ports the rest of the game's and engine's code except the script editor: about 236 functions (18,673 instructions).
They stayed C++ for structural reasons (objects with destructors, virtual tables, variable arguments, the allocators), so the round
first makes one tested device for each reason and then uses it everywhere.

The planning also counted, for the first time, **everything** C++ in the Rust exe, not only functions. It found work that no plan had:
about 2,460 data objects that C++ still defines, and the glue between the two languages. So after
round 12 come **at least three more rounds** (13, 14 and 15), then the switch. Earlier plans said one.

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
| multiplayer, Direct3D and Glide: what the rest of the game calls in them | 111 and 54 functions, to be stubbed at the end | only "stubbed" |
| libjpeg 6b (C) | 125 (12,862) | yes |
| SummonerFix and its config app (not in this exe) | 11,724 lines of C | named, no round |

- **The ledger holds:** checked with `--plain` and `--answers` on fresh builds, 827 of its 828 rows have the same answer. The one other is a
  9-instruction operator that only round 11's coverage run saw running (this check had no coverage). The census also lists 12 functions of
  round 11's units, which the ledger left out: the Direct3D and Glide draw lists (not carried over) and 10 small ones (320 instructions).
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
| path graph loader, asset files | 23 | 3,006 | 3 |
| spell cast, object life, small rest | 100 | 3,948 | 4 |
| main loop, crash handler | 23 | 2,114 | 5 |
| console, saves | 45 | 2,809 | 6 |
| **together** | **236** | **18,673** | |

**Not in this round:** the script editor and the listbox (round 13), the 140 static initialisers and start-up
destructors (3,189 instructions; they go with the data, round 13; 22 of them stand in the ledger under console, main loop and asset files), the two
movie functions (the host, round 14), multiplayer, Direct3D and Glide.

## Step 0: one device for each reason

Made and tested before the porters start, by two helpers (the first has 1 to 4, the second 5, 6 and the traces):

1. **Objects that live in a frame** (`File`, `TextFile`, `LineFile`, `StringPool`, `NoRlsAllocPool`): their constructors and destructors in
   Rust first, with an explicit order of destruction. Then a parser owns its file itself, without a C++ frame.
2. **Virtual tables.** A constructor writes a pointer to one. 26 are live. Decide which table a Rust constructor stores while C++ still
   derives from the class, and test it on one class.
3. **Functions with variable arguments** (`console_printf`, `TextBuffer_printf`, `hprintf`). Stable Rust can define them (**Observed**: with
   rustc 1.100.1 such a function passed its arguments on to `vsprintf`, as two of the three do; whole numbers, fractions and text came out
   right). `hprintf` uses `wvsprintfA` (not tried).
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

**The 46 functions in scope that never ran in a scenario,** each with its own check:

| Function | Why | Check |
|---|---|---|
| `frametime_wait_us` | repeatable runs skip it | a free run, frame times measured |
| `RecordExceptionInfo`, `hprintf`, `modern_crash_filter` | run only in a crash | a difftest with a made-up crash record; then one planted crash |
| `launch_updater` | starts an external program | read only, its command line compared in a difftest; never run |
| 21 console commands, `cmd_play_sound`, `cmd_stop_sound`, `console_sound_stop`, `cmd_gamma` | nobody types them | `[ConsoleKeys]`, as `ai-console.txt` and others do; the writer adds one scenario per unit |
| `TextBuffer` and `TextBuffer_printf` | only `cmd_sysinfo` uses them | its console key; the text holds the PC's speed, so it is compared by a difftest |
| `gr_screenshot` | called by the frame's screenshot code | the writer finds what triggers it; the written files are compared |
| `vim_reload_bitmaps`, `skeleton::~skeleton` | reach Unknown | the writer looks for a way; otherwise a difftest |
| six more destructors and small functions (cpp-left.md) | one instruction each, or folded | read |
| `savegame::read_thumbnail_file`, `saveload_delete_save`, `saveload_save_to_slot`, `automap_labels_save` | read, delete or write files | in a prepared `savetest\` folder, copied first, `FileTrace` |

## The script editor: a trial now, the port in round 13

It has no scenario, 46 functions marked `likely` and 8 `unsure`, and our C++ of it has hardly been played. On 2026-10-25 it opened under the
test tool, but its buttons did not answer the tool's clicks (modern-port.md). So in this round one agent only:
- finds out why the clicks do not arrive, and makes the editor usable by the test tool;
- plays one editing session on `Sum-orig.exe` and on the settled build and compares the files both write.

**Safety:** Save writes over the folder's table files, and bug C221 makes it fill the disk when a table lacks a line it looks for. The trial
uses its own copy of the game folder, checks those lines before each Save, and limits the run time.

## The agents (12)

Six porters, two helpers for step 0, one agent for the two pilots, one for the editor's trial, the scenario writer, and the game agent. The
lead keeps the ledger. Step 0's devices 1 to 5 come before the porters that need them; until then each porter reads its functions against
the disassembly and writes its difftests.

Round 11's rules stay: one build per branch, made by the game agent; four test folders and no more (the processor was at 97%);
`--pixtrace 60 --gltrace` always; a differing scenario runs again before it is judged; worktrees get `Sum.exe` and `third_party/jpeg6b`.

## How it is accepted

- **Per lane:** state trace, `GrTrace`, `GlTrace`, `PixTrace`, captures and the new table image identical between the settled build and
  `--rust`; check mode without a difference where it applies; planted faults and mutants caught.
- **At the merge:** the whole batch on four builds, Vulkan on at least 20 scenarios, saves exchanged both ways, the sweep (0 lost).
- **`cpp-census.mjs --rest`** runs before and after, on `--rust` **and on the rehearsal exe**: the round's result is what left C++, not what
  was planned. Every lane adds its retire guards, so the rehearsal exe covers the new modules too.
- **Speed:** within 5% of the C++ build (round 11: within 1%). The allocators and the main loop are the risk.

## Expected time (Inferred)

About 10 hours: step 0 about 2, the porters about 3, the merge and builds about 1, the batch about 4.5 (361 scenarios and the new ones on four
builds; round 11 needed 4 hours 16 minutes).

## After round 12 (Inferred, no date)

1. **Round 13:** the script editor and the listbox (325 functions, 20,534 instructions); all data and the static initialisers move to Rust.
2. **Round 14, the host:** display, input, movies, the Vulkan renderer, the features, both shim layers, the test harness's C++ half, and a
   replacement for libjpeg.
3. **Round 15, the glue:** Rust calls Rust directly, the 1,600 functions that do something of their own are ported, the rest falls away, and
   multiplayer, Direct3D and Glide become stubs. All of it under the retire switches, so a normal build still holds the C++ (owner, 2026-12-17).
4. **Ready for the switch** means: the census of the rehearsal exe finds **no C++ at all**, and that exe has passed the full test and worked off
   the list "Before the switch". The switch itself then only makes the rehearsal exe the normal one.

The two pilots decide whether the data fits into round 13 and the glue into round 15. SummonerFix patches the original exe and is in none of
these rounds (question 3).

## Questions for the owner (answered 2026-12-20)

1. **The go for round 12**, with 12 agents.
2. **The script editor in round 13** instead of now. Recommended: its C++ must first be shown to work, otherwise there is nothing to
   compare the Rust with.
3. **SummonerFix after the switch.** The owner wants it ported and merged (2026-12-15). Recommended: after the switch, because it patches the
   original exe and the Rust game does not need it.

**Answers (owner, 2026-12-20):** 1. go. 2. yes, the script editor can wait. 3. yes, after the switch, but SummonerFix is then incorporated
directly into the game's own code.

## Results (2026-12-21)

Done: launched 2026-12-20 15:22, verified 2026-12-21 about 02:30. The lanes report 234 of the 236 functions ported; all 405 batch scenarios
are identical to the settled build in the state trace on `--rust`, `--rust-check` and the rehearsal exe (64 modules); speed within 3.3% of
plain. The full account: [docs/future/rust-port.md, "Parallel round 12"](../../../docs/future/rust-port.md#parallel-round-12-2026-12-20-to-21).
