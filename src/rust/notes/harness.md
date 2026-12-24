# Round 6 `harness`: the test harness in Rust (2026-12-16)


**Update 2026-12-17 (round 7's merge):** `RustHarness` defaults to 1 under `--rust`. The 185 scenarios were trace-identical
under 0 and 1 on the merged `--rust` build (docs/future/rust-port.md, "Parallel round 7"). 0 still picks the C++ harness;
`--rust-check` keeps 2. The tables below describe the round-6 defaults.
The slot `harness` of round 6 (`src/rust/notes/round6-plan.md`, the pilots' brief): `src/decomp/modern/agent.cpp`
(agent mode, frame mode; 1,322 lines) and `src/decomp/modern/repro.cpp` (the state trace of repeatable runs; 1,581
lines) in Rust under `RUST_HARNESS`. Host code with no Sum.exe original: the reference is the C++ harness itself.

**Summary** (details below):
- **Acceptance (Observed, 2026-12-16):** 13 scenarios, each run three times on one `--rust` exe (`RustHarness=0`
  C++ harness, `1` Rust harness, `2` C++ with the Rust trace beside it). In all 13: the state traces of 0 and 1 are
  **byte-identical** apart from `# cost` lines, the agent result logs (`repro-run --log`) are identical (compared with 16-digit hex
  pointers masked; even unmasked they are equal: ca_mesh's `items` line prints a container address, the same in both
  runs), and the dual trace of 2 is byte-identical to the C++ trace of the
  same run (and that C++ trace to run 0's). 84,000+ F lines, 350,000+ trace lines in all.
- **Mutants:** 10 of 10 planted faults caught (a scratch build of `harness/mutants.mjs apply`, a fault picked by
  `[Debug] RustHarnessMutant=N`; the committed code has no switch). Mutant 4 (`trigger_status`' line branch) needed a
  scenario that crosses line triggers: `writer-ls-worldmap-khosani` (11,993 `cross:` events).
- **The difftest is the dual trace**: no stand-alone difftest of C++ pieces was written; the in-process comparison of
  every trace line (RustHarness=2) and frame-mode expansion, plus 0 against 1, replaces it.
  `node tools/rust-harness-difftest.mjs` runs and compares the three keys (below).
- **Found by the runs:** two descriptor bugs that a static read would not show (a subscripted member's `decltype` is a
  reference, so its kind came out "other" and read 0; the 64-bit build's `PTR32` fields are 4-byte pointers), both
  fixed (5ca5bc1). One C++ bug found by the pre-port reading, fixed before the port (851ee0c).
- **Builds:** `--rust`, `--rust-check` and plain x64 (`--config experimental --compiler clang --arch x64`):
  `unresolved 0; multiply defined 0`. `cargo test --release`: 154 passed.
- **Size:** about 4,180 code lines of Rust (harness.rs, harness/*.rs; fields_list.rs generated) and 300 of glue for
  2,633 code lines of C++.

## Times (from `date`, 2026-12-16, EST)

| Step | Time |
|---|---|
| start (step 0) | 06:44 |
| end of the pre-port check (C++ fix committed, 851ee0c) | 07:12 |
| first cargo build of the Rust | 07:10 |
| first exe linked (after two failed builds: bit fields, a shim's signature) | 08:01 |
| first acceptance run | 08:20 |
| last acceptance run | 09:22 |
| end | about 09:35 |

Most of the wall time went to the shared locks (the game lock waited 750 to 1,100 s per hold; two full recompiles
of 10+ minutes when a unit failed and `defines.txt` was not written).

## Acceptance runs (Observed, 2026-12-16)

One exe (`--config experimental --compiler clang --arch x64 --rust`, named `Sum-harness-rs.exe` / `Sum-hrs2.exe`
in the two test folders), `tools/repro-run.mjs` with a `#ini Debug RustHarness=K` line added. Batch B and D ran
with `--every 30` (twice the dumps).

| Scenario | Frames | Trace lines | Commands in the result log |
|---|---|---|---|
| goals_doors-doors-v2 | 2,400 | 6,446 | doors, dooropen, party, frame, loadsave |
| writer-cutscene-load | 4,200 | 6,906 | postkeydown / up |
| khosani-rooms | 4,200 | 10,641 | navgoto, npckill, callstr, flag |
| combat-golems | 5,400 | 12,992 | summon, firewall, move, down / up |
| ai-savenow | 3,600 | 5,683 | savenow, npchp, flag |
| ca_mesh-captures | 3,600 | 28,778 | capture, talkto, dlg, items, useitem, goldpile, npcgoto, clicks |
| writer-avoidance-axis-v2 | 2,400 | 9,010 | identify, nudge, poke, useitem, firewall, callstr |
| ls_iona-levels (StateTraceScripts) | 6,300 | 60,406 | level, poke, callstr |
| conversation-merden | 3,600 | 53,768 | talkto, dlg, clicks |
| gametarget-mouse | 2,400 | 17,207 | callt, goldpile, keydown / up, talkto, poke |
| ls_temples-palace-sneak (StateTraceScripts) | 7,200 | 38,973 | navgoto, npcgoto, dlg, flag, callstr |
| ls_temples-temple-tiger (StateTraceScripts) | 12,000 | 37,139 | navgoto, npcgoto, npchp, npckill, callstr |
| writer-ls-worldmap-khosani (StateTraceScripts) | 15,000 | | line-trigger crossings (11,993 `cross:` events) |

`peek` and `info` are in the set too: their lines (`5FBFD8: ..`, `state=..`) are in writer-cutscene-load's (6) and
writer-avoidance-axis-v2's (3) logs. After the mutant switches were stripped and the zero-read log added (the last
build), ls_iona-levels, ca_mesh-captures and goals_doors-doors-v2 ran again through `tools/rust-harness-difftest.mjs`
(results below, "Last build").

All 13: k0 = k1 (trace and log), k2 dual = k2 C++ = k0. The first round of runs (before 5ca5bc1) differed in
`goals_doors` (attack slots, door layers), `ai-savenow` / `avoidance-axis` / `ls_iona` (status effects held by an
item) and `ca_mesh` / `conversation-merden` (dialogue text lines): every difference was one of the two descriptor
bugs, and the dual mode showed each in the frame where it appeared. `ai_think-stealth` stopped within 6 s of its start in all
three keys (the C++ harness too), on a save that `combat-golems` loads: not counted; a scenario or game problem
(Inferred; its history on plain not checked). Families not in the set: `exitto`, `join` / `xpto`, `pad`,
`dumpdata`, `knock`, `bag`, `spellhit`, `open`, `shop` (class (c) below).

**Unknown:** the glue's `rust harness:` counter lines (every 5 s and at exit, through `exp_log`) never appeared in
the test folders' `experimental.log` (not written in these runs), so the counters, and the count of frame-mode
expansions compared in RustHarness=2, are not seen. No "frame expansion differs" line was in the one
`summonerfix.log` read after hold E; the last build's difftest scans every run's `summonerfix.log` for it.

## Mutants (Observed, 2026-12-16)

A scratch build only: `node harness/mutants.mjs apply` (in `src/rust/pathfinding/src`) inserts the ten faults behind
`[Debug] RustHarnessMutant=N`, `revert` removes them (the runs below used such a build; the committed code has no
switch since the last commit). Caught =
the Rust trace of a dual run differs from the C++ trace of the same run, or a solo run's trace or log differs from
run 0's.

| N | Function | Scenario, mode | Result |
|---|---|---|---|
| 1 | `Fnv::blob` (shift 29 -> 28) | ca_mesh, dual | caught: 3,660 lines, from F 1 |
| 2 | `hash_character` (obj_flags left out) | ca_mesh, dual | caught: 3,599 lines, from F 2 |
| 3 | `dump_name` (spaces kept) | ca_mesh, dual | caught: 2,640 lines, first D 60 L |
| 4 | `trigger_status` (line step 0.3 -> 3.0) | writer-ls-worldmap-khosani, dual | caught: 51 lines, from F 2983 (not caught in ls_iona, palace-sneak, temple-tiger: no line trigger crossed there) |
| 5 | `sv_format` (int separator) | ls_iona, dual | caught: 105 lines, first D 60 W |
| 6 | `DLine::ti` ("x" for an invalid timer) | ca_mesh, dual | caught: 8,820 lines |
| 7 | `frame_expand` (click's wait 4 -> 3) | ca_mesh, solo | caught: trace diverges at frame 604 |
| 8 | level objects' flag hash | ca_mesh, dual | caught: 60 lines (the V dumps) |
| 9 | `party`'s line (hp + 1) | ca_mesh, solo | caught: 2 log lines |
| 10 | `dump_floats` (%.8g) | ca_mesh, dual | caught: 9,417 lines |

Each identical result above is also a two-runs-of-one-exe check: k0 and k2's C++ trace are two runs of the C++
harness, identical in all 12.

## Design (Observed in the code, 2026-12-16)

**The C++ harness stays, and is the default.** Under `RUST_HARNESS` agent.cpp and repro.cpp keep compiling, their four
entry points renamed `cpp_modern_agent_init`, `cpp_modern_agent_frame`, `cpp_modern_repro_init`,
`cpp_modern_repro_flush`; `modern/rust_harness.cpp` defines the public names and picks the side once at start by
`[Debug] RustHarness`:

| RustHarness | Agent mode | State trace |
|---|---|---|
| 0 (default; `--rust`) | C++ | C++ |
| 1 | Rust | Rust |
| 2 (default under `--rust-check`) | C++ | C++, **and** the Rust trace of the same frames written to `<trace>.rs` (the trace check); frame mode's line expansion is compared line by line (`rs_harness_expand_compare`, counted, logged) |

So every other module's `--rust` run at the merge still uses the C++ harness, the round's instrument (round6-plan.md:
"The C++ harness stays the round's instrument").

**Why not `--define RUST_HARNESS` alone (the pilots' brief's acceptance build)**: `tools/link-build.mjs` links the
crate only under `--rust` / `--rust-check` (line 307), and the crate is one object (`codegen-units = 1`), so linking
it pulls every module's references to shims that exist only under their own defines (Inferred from the build
options; not tried). Acceptance is therefore **one `--rust` exe, `RustHarness=0` against `RustHarness=1`**: the same
code, the same layout, only the harness differs. That is a stricter comparison than two exes (Inferred). **Shared
change the lead may want**: a link-build option that links the crate for a single `--define RUST_<MODULE>` (it would
need the crate split, or `-Wl,--gc-sections`-style tolerance of the other modules' undefined shims).

**Data stays C++'s, read through compiler-made descriptors.** `include/engine/rust/harness_rust.h` lists every field
and global the harness reads (398 entries: `F(NAME, Type, member)`, `G(NAME, global)`, `S(NAME, Type)` sizes,
`K(NAME, value)` constants). The glue turns the list into `rs_harness_fields[]`: for each entry the compiler's
`offsetof` (or the global's address), the field's size, and its kind (signed, unsigned, float, double, pointer, bool,
other) from `<type_traits>`. The Rust (`harness/fields.rs`) reads each field with the C++'s own conversion (a bool
or short widened to int, an unsigned widened to unsigned, an int read as float converted, a char[] decayed to its
address and a char * read). No offset is written by hand; the Rust's list (`harness/fields_list.rs`, generated from
the header, same order) is checked name by name against the table at start, and a mismatch turns the Rust harness
off with a log line. Bit fields have no offset: `spell_effect::used / slot` and `cutscene_saved_actor`'s four flags
go through one glue accessor (`harness_bits`). `repro.cpp` exports its `script_vars` table (layout asserted) and
the rand and script-call logs.

**Formatting goes through the same C runtime calls**: every result line and trace line is formatted by the glue's
`harness_fmt_ms` (`_vsnprintf`, as agent.cpp's `out`, repro.cpp's `dline` and `dump_floats`) or `harness_fmt_c99`
(`vsnprintf`, the family of repro.cpp's `fprintf`), with the same format strings, so `%.9g`, `%.2f`, `%p`, `%I64X`
and the truncation return values are the CRT's. The trace file is the CRT's `FILE` (`fopen("w")`, text mode, 1 MB
`setvbuf`, never closed), as in the C++. A Rust float formatter that matches the CRT on ties is left for later.
(Corrected 2026-12-23, round 15: that formatter is `cfmt.rs`, [format.md](format.md); both shims are gone.)

**Calls out** go through `harness_*` shims (member functions: `savegame::read_info / set_flag / get_flag /
set_pending_load`, `Character::add_hp / add_xp`, `ai_state::knock_down_local`, `obj::is_living`; header inlines:
`KeyParse`; C++ names: `party_teleport_to`, `door_is_open`, ...). The call commands (`call0`, `calli`, `callt`,
`callstr`, `savenow`, `goldpile`, `bag`, `firewall`, `spellhit`) call Sum.exe addresses through the address table
as the C++ does. Win32 is declared by hand (`harness/sys.rs`).

**windows-sys features the harness would use** (not added; Cargo.toml is not this slot's): `Win32_Storage_FileSystem`
(CreateFileA, ReadFile, WriteFile, MoveFileExA, DeleteFileA, CreateDirectoryA), `Win32_System_Threading`
(CreateThread, Sleep, GetCurrentThreadId), `Win32_UI_WindowsAndMessaging` (PostMessageA, SendMessageA),
`Win32_UI_Input_KeyboardAndMouse` (MapVirtualKeyA), `Win32_System_Performance` (QueryPerformanceCounter /
Frequency).

## Pre-port check (rust-port.md "Before porting a module"; Observed by reading, 2026-12-16)

No disassembly exists (host code). The reading was for undefined behaviour, the exact file and Win32 semantics, and
the 64-bit build's float evaluation.

- **C++ fix (commit 851ee0c, its own commit before the port):** `npckill` / `npchp` formatted their result line
  with `r->name` after `run_sync`, but `npc_body` frees `r` on the game thread before `run_sync` returns (directly in
  frame mode; after the posted call outside it). The line read freed memory. It now names a copy. Host code only.
- `-ffp-eval-method=double` and casts: a test compile (clang 20260908, `-O2 -ffp-eval-method=double`) shows
  `(double)(a - b)` of two floats is **not** rounded to float, and `a / n` (float by int) is computed in double and
  rounded once at the store. The Rust follows this in `trigger_status`, `door_pos`, `doors` (`dy`), `items`,
  `talkto`, `npchp`, `nudge`, `firewall`.
- Argument evaluation in the result lines: clang evaluates left to right and a `char[]` argument is only its address,
  so text read in the line is read **after** the game-thread call (e.g. `useitem`'s name is printed as the body cut
  it at the `@`). The Rust calls first, then formats, with the same reads.
- Kept quirks (not bugs of the game; noted): `out` drops lines past 16 KB (a frame-mode script's output shares one
  buffer); `frame_emit` has no bound check before its '\n' (a script expanding past 64 KB would overrun; the Rust
  would stop on Rust's bounds check instead: Unknown whether any script gets near); `sscanf("%31s %d")` on a word of
  32+ characters reads `%d` from the word's rest (the Rust returns early: no frame-mode word is that long);
  `dump_floats`' `len +=` of a truncated `_snprintf` (-1) is kept (wrapping add).
- Threads: agent mode's thread and the game thread share statics through `volatile` flags and `InterlockedExchange`
  in the C++; the Rust uses `SeqCst` atomics for the same flags.

**Step 4 (dual calls against the original): struck.** No Sum.exe twin exists; the reference is the C++ harness,
compared in the same exe (RustHarness 0 against 1) and in the same run (RustHarness 2).

## Never-written reads

None found in the harness (it reads the game's state; it adds no uninitialised read of its own). Nothing to add to
`SETTLE_UNINIT`.

## Left in C++ (and why)

- `rand`, `srand`, `repro_rand_get`, `repro_rand_set`, the rand log's capture (`RtlCaptureStackBackTrace`): a
  `thread_local` state in a `no_std` crate (stable Rust has no `#[thread_local]`), and every module's check mode calls
  them; the Rust trace reads them.
- The variadic formatting itself (the CRT, through two shims), and `modern_log` (a `"%s"` shim).
- The member-function calls and header inlines the commands make (shims, one line each).

## Function ledger

Classes: (a) reached by the acceptance scenarios with identical output; (b) a caught mutant; (c) unverified.

**repro.cpp** (all ported, all compared in the dual mode): `fnv` bytes / i / u / f / fs / s / blob (a, b: 1),
`trem`, `item_type_index`, `hash_ai`, `hash_combat`, `hash_status`, `hash_spells`, `hash_inventory`,
`hash_story`, `hash_level` (b: 8), `hash_camera_ext`, `hash_character` (b: 2), `dump_name` (b: 3), `dump_floats`
(b: 10), `dline` put / key / ti (b: 6) / fl, `dump_ai`, `dump_world`, `sv_canon`, `sv_format` (b: 5), `sv_hash`,
`script_log_call`, `script_trace_use`, `script_trace_action`, `script_wrap_hooks`, `script_hook_code`,
`cutscene_entry_index`, `cutscene_name_index`, `cutscene_entry_name`, `hash_str`, `hash_script_object_actions`,
`hash_scripts_w / q / e`, `ev_level_data`, `script_events`, `dump_script_object_actions`, `dump_scripts`,
`scripts_epoch`, `trace_frame`, `trace_frame_body`, `repro_tick`, `repro_epoch`, `modern_repro_init`,
`modern_repro_flush`: (a). `trigger_status`: (a) (radius and line triggers, writer-ls-worldmap-khosani) and (b: 4).
The R lines (`StateTraceRand`): (c), not run (they print image
offsets, which differ between exes but not between keys of one exe).
Left in C++: `srand`, `rand`, `rand_state`, `rand_calls`, `repro_rand_get`, `repro_rand_set` (reasons above).

**agent.cpp** (all ported; trace-only, since every command changes the world or the result file; compared by
RustHarness 0 against 1): `out`, `path_of`, `agent_msg_handler`, `run_sync`, `teleport_body`, `sum_va`,
`door_pos`, `door_name`, `door_sort_cmp`, `doors_body`, `dooropen_body`, `change_level`, `loadsave_body`,
`callstr_body`, `callt_body`, `savenow_body`, `summon_body`, `goldpile_body`, `firewall_body`, `npc_body`,
`talkto_body`, `useitem_body`, `join_words`, `button_of`, `move_to`, `run_line` (b: 9), `write_result`,
`frame_emit`, `frame_read_only`, `is_number`, `frame_expand` (b: 7; also compared line by line in the dual mode),
`modern_agent_frame`, `agent_thread`, `modern_agent_init`: (a). Not reached: `call0_body`, `calli_body`,
`shop_body`, `knock_body`, `bag_body`, `spellhit_body`, `exitto_body`, `join_body`, `open_body`,
`dumpdata` (with its `fscanf("%x %x %I64x")` stand-in) and the `peek`, `info`, `pad`, `postmsg`, `count`,
`drag`, `key` (outside frame mode) branches of `run_line`: (c), unverified, ported line by line.
Left in C++: nothing of agent.cpp's own code; the game calls it makes go through shims.

## What the lead must run at the merge

- The acceptance set again on the merged `--rust` exe: every scenario with `#ini Debug RustHarness=1` against the
  same exe without it (`trace-diff` must say identical; the `--log` files identical), and once with
  `RustHarness=2`: `<game>\agent\repro-statetrace.txt.rs` must equal the trace (`grep -v "^# cost"` both).
- The commands of class (c); `node tools/rust-harness-difftest.mjs --out DIR --exe NAME SCENARIO...` (under the game
  lock) runs and compares all three keys and scans each run's summonerfix.log for the Rust side's complaints.
- Nothing changes for the other modules: their runs keep `RustHarness=0`, the C++ harness.

## Open risks

- A field read as 0 by a descriptor bug passes the trace compare where the field is 0 in every scenario (both bugs
  found today showed only where the value was not 0). The remaining "other"-kind entries are arrays and structs read
  by address only (Inferred from the list; not dumped).
- The harness's output still goes through the CRT's printf family; a Rust formatter (ties!) is later work.
- `RustHarness=1` makes the Rust own the tick and epoch hooks; a crash in the Rust there ends the run (the C++ is
  still there to fall back to, by the key).

## For the lead (shared changes this slot may not make)

- **New ini keys** (for `docs/tools.md` and `check.mjs`'s setting-name cross-check): `[Debug] RustHarness` (0 / 1 / 2,
  read by `modern/rust_harness.cpp`; only in `RUST_HARNESS` builds). `[Debug] RustHarnessMutant` exists only in a
  scratch build made with `harness/mutants.mjs apply`.
- **`--rust-check`** builds with `RustHarness=2` as the default (built, `unresolved 0`; not run in the game). It writes
  the Rust trace to `<trace>.rs` beside the trace in `agent\`; nothing compares it automatically except
  `tools/rust-harness-difftest.mjs`. Other modules' check runs leave that file in the test folder.
- **link-build**: an option that links the crate for one `--define RUST_<MODULE>` would allow the brief's
  "--define RUST_HARNESS only" build (see Design).
- **New tool** for `docs/tools.md`: `tools/rust-harness-difftest.mjs`. Generator: `harness/genfields.mjs` (run it after
  any change to `HARNESS_FIELDS`; the start-up name check catches a forgotten run).

## Builds and sweep

`--rust`, `--rust-check`, plain x64: `unresolved 0; multiply defined 0` (Observed, 2026-12-16). **`--config fixed`
(VC6) and the strict sweep: struck**: every changed C++ file is in `src/decomp/modern/` (agent.cpp, repro.cpp,
rust_harness.cpp) or a new header included only there, and `modern/` is the clang host (64- and 32-bit), compiled in no VC6
build and in no unit the sweep checks (Inferred from link-build's unit lists and vc6-matches.txt, not built). The
32-bit clang build (which compiles agent.cpp's npckill fix, a memcpy) was not built.

## Last build (Observed, 2026-12-16, 09:30-09:33)

The committed code (mutant switches stripped, a scalar read with no case logged by name): `node
tools/rust-harness-difftest.mjs --every 30` on ls_iona-levels (StateTraceScripts, 6,300 frames), ca_mesh-captures
(3,600) and goals_doors-doors-v2 (2,400): in all three, trace 0 = 1, log 0 = 1, dual identical, and no
"rust harness: field ... has no case", "frame expansion differs" or table-check line in any run's summonerfix.log.
