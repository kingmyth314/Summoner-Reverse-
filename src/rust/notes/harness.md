# Round 6 `harness`: the test harness in Rust (2026-12-16)

The slot `harness` of round 6 (`src/rust/notes/round6-plan.md`, the pilots' brief): `src/decomp/modern/agent.cpp`
(agent mode, frame mode; 1,322 lines) and `src/decomp/modern/repro.cpp` (the state trace of repeatable runs; 1,581
lines) in Rust under `RUST_HARNESS`. Host code with no Sum.exe original: the reference is the C++ harness itself.

RESULTS_PLACEHOLDER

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

FUNCTION_LEDGER_PLACEHOLDER
