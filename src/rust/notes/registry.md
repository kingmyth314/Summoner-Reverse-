# Pilot `registry`: the first host unit in Rust, and the first crate (round 5, 2026-12-15)

Round 5's plan (`src/rust/notes/round5-plan.md`) gave this pilot two questions: can a unit of the host layer
(`src/decomp/modern`, which has no Sum.exe original) be ported with a check, and how does a crate dependency
(`windows-sys` 0.61.2, fetched by the lead with the owner's yes) link through `tools/link-build.mjs`? The unit is
`modern/registry.cpp` (283 lines): the game's registry key `Software\Volition\Summoner` answered from
summonerfix.ini, as SummonerFix's `reghook.c` does for the 32-bit builds.

**Summary** (details and evidence below):
- **windows-sys links with no change to the tooling** (Observed, 2026-12-15). Its functions are `raw-dylib` imports
  (`windows-link`'s `link!` macro); rustc 1.100.1 writes their import members into `libpathfinding.a` itself, one per
  function of every enabled feature (637 archive members in all, 80 of them `advapi32.dll`, 95 `kernel32.dll`). No
  `dlltool`, no import library, no `windows-link` library; the C++ side's own imports of the same DLLs merge into the
  same import descriptor. `--rust` and `--rust-check` build with `unresolved 0; multiply defined 0`.
- **The port**: 17 functions of the unit plus the CRT pieces the C++ leans on (`_snprintf`'s truncation, `_stricmp`,
  `strstr`, `atoi`, `strtoul`, `sscanf("%2x")`), about 800 lines of Rust (887 with the `cargo test` stand-ins and tests). Every public function is compared in
  `--rust-check`, including the calls that change the world (the real registry, the ini writes, the log lines),
  through a recorder (below).
- **The check of a host unit** works without a Sum.exe original: the reference is the C++ host, run in the same
  process. The difftest found one CRT quirk the first Rust got wrong (UCRT's `sscanf("%2x")` on `0x`: no match).
- **Acceptance** (Observed, 2026-12-15): the RegistryDump file is byte-identical in plain, `--rust` and `--rust-check`
  for the test folder's ini (514 lines) and for an ini with every key the layer reads changed (572 lines), and so are
  the ini after the run and the layer's 278 / 316 log lines. In the game the check mode compared 402 calls with 0
  differences. The difftest: 0 differences in 126,504 calls of the seven functions over 40 ini variants and 3,000,000
  calls of the CRT pieces; mutants: see "The difftest".

## Times (from `date`, 2026-12-15, EST)

| Step | Time |
|---|---|
| start (step 0) | 21:25:59 |
| end of the pre-port check | 21:33 |
| the crate spike linked (`--rust-check`, unresolved 0) | 21:39 |
| first build of the Rust (cargo, the port) | 21:44 |
| difftest 0 differences (40 ini variants x 3000 cases) | 21:52 |
| in-game acceptance runs (game lock) | 22:12-22:20, 22:26-22:28 |
| final difftest and mutant run on the committed test | 22:48 |
| end | 22:50 |

## Pre-port check (rust-port.md "Before porting a module")

There is no disassembly (host code, not in Sum.exe): steps 1-3 were a reading of the C++ for undefined behaviour and
of the Win32 and CRT calls' exact semantics (Observed by reading, 2026-12-15), then the difftest against the C++ and the
CRT (Observed by running).

Undefined behaviour: none that changes the behaviour.
- `modern_RegSetValueExA` reads a `REG_DWORD` as `*(const DWORD *)data`, an unaligned read if the caller's data is
  unaligned (fine on x86-64; the Rust reads four bytes).
- The static table is not thread safe; the game calls the layer from its main thread only (Inferred: vsdk's seven
  callers run from the settings code and the menus).

Quirks the port keeps (behaviour of the reference, shared with SummonerFix's `reghook.c`, not fixed):
- **`sz:` loses the last byte when the caller's size has no terminator.** `os_registry_write_string` passes
  `strlen(s)` (vsdk/registry.cpp, 0x512310), and the layer stores `%.*s` with precision `cb - 1`. The game writes two
  strings: `InstallPath` (summoner.cpp:467; read back from `modern_dir()`, never from the stored value, so harmless)
  and `Multiplayer Char` (new_charselect.cpp:700; multiplayer only: the name read back would lose its last letter,
  Inferred, not run). The test folder's ini holds `InstallPath=sz:` followed by the folder without a trailing
  backslash, consistent with a path that ended in one (Inferred). Not a bug list entry: the 32-bit builds under
  SummonerFix do the same (reghook.c line 219), and a fix belongs to both at once (a decision for the lead).
- The marker `volition\summoner` is found anywhere in the lower-cased path (`Other\Volition\SummonerX\Deep` is the
  sub key `X\Deep`); `CharLowerA` uses the user's locale while `_stricmp` uses the C locale (the game never calls
  `setlocale`).
- `*lp_type` and `*lp_cb` are written before the size check (a short buffer gets the type and the needed size and
  `ERROR_MORE_DATA`); data without a size pointer is `ERROR_INVALID_PARAMETER`; `lpReserved` is ignored on the fake path.
- Sub paths are cut to 127 bytes (the table's `char sub[128]`), value keys to 255, the stored value to 2099; a full
  table (16 handles) gives `ERROR_NOT_ENOUGH_MEMORY` without writing `*out`.
- `_snprintf` + `out[len - 1] = 0` always writes the buffer's last byte (the Rust does the same; the difftest's first
  run caught the Rust leaving it untouched).
- A fake handle closed twice goes to the real `RegCloseKey` with an invalid handle (an error code; under a debugger
  Windows raises `STATUS_INVALID_HANDLE` first, Observed under lldb in the difftest, 2026-12-15).

CRT semantics, settled by the difftest against llvm-mingw's UCRT (600,000 random strings each, Observed):
`atoi` saturates at `INT_MAX` / `INT_MIN`; `strtoul(s, NULL, 16)` takes white space, a sign (a minus negates),
`0x` and overflows to `0xFFFFFFFF`; `sscanf(p, "%2x")` skips white space outside the width, counts a sign within it,
and **`0x` inside the width is a prefix that must be followed by a digit** (`"0x"`, `"0X-"` match nothing; the first
Rust read them as 0, the difftest caught it).

No C++ fix: nothing behavioural was confirmed wrong in the unit's own terms.

**Step 4 (dual calls against the original): struck.** The dual-call checker (`[Hybrid] Dual=`,
`src/summonerfix/dualcall.c`) calls a Sum.exe function and its rebuilt twin; this unit has no Sum.exe twin (it is the
host's stand-in for advapi32), so there is nothing to call it against. Its reference is the C++ host, which the
check mode and the difftest compare in the same process.

## How windows-sys links (the answer for the later host crates)

All Observed on 2026-12-15 with rustc 1.100.1, cargo offline (`CARGO_NET_OFFLINE=true`), llvm-mingw 20260908.
1. **windows-sys 0.61.2 declares each function with `windows_link::link!`**, which expands on Windows to
   `#[link(name = "advapi32.dll", kind = "raw-dylib", modifiers = "+verbatim")] extern "system" { ... }`.
   windows-link 0.2.1 is macros only (its rlib carries no code and no import library).
2. **In the `staticlib`, rustc writes the import members itself.** `llvm-ar t libpathfinding.a`: 637 members, of which
   short import members named by DLL: 95 `kernel32.dll`, 80 `advapi32.dll`, 53 `advpack.dll`, 15 `user32.dll`,
   13 `oleaut32.dll`, 13 `ntdll.dll`, ... one for **every function of the enabled features** (Win32_Foundation,
   Win32_System_Registry, Win32_System_WindowsProgramming), used or not. Each defines both `RegCloseKey` and
   `__imp_RegCloseKey` (`llvm-nm`). They are archive members, so nothing unused is linked. No `dlltool` was needed
   (rustc's own writer for the gnullvm target), and nothing in `link-build.mjs` or `rust-build.mjs` changed.
3. **The clang link (lld, MinGW mode):** `unresolved 0; multiply defined 0` in `--rust-check` (where the C++ bodies
   import the same advapi32 functions through `-ladvapi32`) and in `--rust`. The exe has **one** `advapi32.dll`
   import descriptor, named in lower case (the Rust members' spelling: they come before `-ladvapi32` on the link
   line), with all eight advapi32 functions under it, `RegCreateKeyExA` included, which windows-sys does not give
   (below) and so came from llvm-mingw's `libadvapi32.a`: lld merges the two sources by DLL name.
   **No dlltool**: a fresh offline `cargo build --release` with only cargo's folder and the Windows folders on PATH
   (`env -i`, no llvm-mingw, so no `dlltool` / `llvm-dlltool` reachable) built the library with the same 80
   `advapi32.dll` members in 19.8 s (Observed): rustc writes the import members itself. All hints are 0 (in the plain exe too, whose descriptor is llvm-mingw's
   `ADVAPI32.dll`).
4. **Feature gates.** windows-sys gates `RegCreateKeyExA` on `Win32_Security` (its `SECURITY_ATTRIBUTES` argument),
   `lstrcpynA` is in `Win32_Globalization`, `CharLowerA` in `Win32_UI_WindowsAndMessaging`; none is enabled. The Rust
   declares these three by hand (`#[link(name = "advapi32")]` / `"kernel32"` / `"user32"` `extern "system"`); in a
   staticlib that `#[link]` is only a note, and link-build's `-ladvapi32 -luser32` (and the default kernel32) resolve
   them. **Features the lead would add to make them windows-sys calls:** `Win32_Security`, `Win32_Globalization`,
   `Win32_UI_WindowsAndMessaging` (and `Win32_Graphics_Gdi` if screensize.h's `EnumDisplaySettingsA` moves to Rust).
5. **A rustc-only build** (the difftests' pattern, a crate root of its own) needs the dependency's rlib by hand:
   `--extern windows_sys=<rlib> -L dependency=<its folder> -L dependency=<windows-link's folder>`. This cargo puts the
   rlibs under `<target>/x86_64-pc-windows-gnullvm/release/build/<crate>/<hash>/out/`, not `deps/`
   (tools/rust-registry-difftest.mjs finds the newest by name).
6. **For the later host crates:** use windows-sys through the existing crate and `link-build`; add features as
   needed. Each feature adds its import members to the archive (more members, no runtime cost). A COM interface
   (DirectSound) is not in windows-sys's raw declarations as callable methods (Unknown here; the plan's crate list
   names the larger `windows` crate for COM).

## The port

Files: `src/rust/pathfinding/src/registry.rs` (the Rust), `src/decomp/modern/rust_registry.cpp` (the public names,
the shims, the check, the dump), `src/decomp/include/engine/rust/registry_rust.h` (new), and the unit
`src/decomp/modern/registry.cpp` (the rename window, the shared data, the recorder defines).

**The shared change.** The pilot asked for a dump that is identical in plain and `--rust`, so the dump must exist in
plain, where the glue was empty. In every 64-bit FIXED_BUILD build (`REGISTRY_WRAPPED`) registry.cpp's seven public
bodies are now `cpp_modern_Reg*`, and the glue defines the public `modern_Reg*` over them (plain), over the Rust
(`--rust`) or over both (`--rust-check`), with the dump recorder in all three. Plain's behaviour is unchanged (one
extra call and a test of an int per registry call). The 32-bit clang build and the shipped configurations are
untouched (no `REGISTRY_WRAPPED`).

**Data stays C++'s**: the fake key table and the cached size, as `extern "C"` `registry_fake[16]` (129-byte records,
size and offset asserts on both sides) and `registry_reg_width` / `registry_reg_height` under RUST_REGISTRY.

**Calls out of the unit** go through the glue's `registry_*` shims: `modern_host`, `modern_ini_str`, `modern_ini_int`,
`modern_dir`, `modern_ini_path`, `modern_log` (the Rust formats the line, the shim logs it with `"%s"`: the same
bytes, so the same truncation in `modern_log`'s 1024-byte line), and screensize.h's `DisplaySizeForScreen[Scaled]`
(kept C++: it is shared with SummonerFix's C and its `EnumDisplaySettingsA` / `GetSystemMetrics` need features that
are not enabled). The clamp of the interface scale is ported.

**Check mode.** One instance (the data is shared): snapshot (the table, the size, the caller's out-values: `*out`,
`*disp`, `*type`, `*cb`, the data buffer up to 16 KB), the Rust in **dry mode**, the snapshot written back, the C++,
compare. In dry mode (`rs_registry_dry`) the Rust makes no call that changes the world but hands it to the glue's
recorder (`registry_rec`, side 0); in `--rust-check` registry.cpp's own world calls (`RegOpenKeyExA` ...
`RegCloseKey`, `WritePrivateProfileStringA`, `modern_log`) are `#define`d to recorders that record (side 1) and then
make the call. The two lists are compared as text; when a call went to the real registry, only the lists are compared
(the C++ made the call, the Rust only named it). So even the ini writes and the log lines are compared, and nothing is
written twice. No function is trace-only.

## Function ledger

Coverage classes (rust-port.md): (a) reached by a game run; (b) a difftest row with a caught mutant; (c) unverified.

| Function | Ported | Check mode | Class |
|---|---|---|---|
| `modern_RegOpenKeyExA` | yes | compared | (a) game start, (b) |
| `modern_RegCreateKeyExA` | yes | compared | (a) game start, (b) |
| `modern_RegQueryValueExA` | yes | compared | (a) game start, (b) |
| `modern_RegSetValueExA` | yes | compared (the ini write through the recorder) | (a) game start, (b) |
| `modern_RegDeleteValueA` | yes | compared (the ini write through the recorder) | (b); no game caller (`os_registry_delete` has none), the dump's level 2 probe |
| `modern_RegDeleteKeyA` | yes | compared | (b); no game caller, the dump's probe |
| `modern_RegCloseKey` | yes | compared | (a) game start, (b) |
| `read_size` | yes | inside the query | (a), (b) |
| `fake_index` | yes | inside | (a), (b) |
| `resolve_game_key` | yes | inside | (a), (b) |
| `make_fake` | yes | inside | (a), (b) |
| `store_name` | yes | inside | (a), (b) |
| `return_value` | yes | inside | (a), (b) |
| `return_dword` | yes | inside | (a), (b) |
| `return_string` | yes | inside | (a), (b) |
| `query_config_value` | yes | inside | (a), (b) |
| `query_stored_value` | yes | inside | (a), (b) |
| the CRT pieces (`atoi`, `strtoul16`, `scan_hex2`, the `_snprintf` device, `stricmp_eq`, `format_sz`) and `DisplayClampScale` | yes | inside | (b), each its own row or mutant |
| screensize.h's `DisplaySizeForScreen` / `...Scaled` | left in C++ | - | shared header with SummonerFix's C; features not enabled |

Left in C++ by the brief's rule: nothing (no destructor locals, EH, virtuals, variadics or constructors in the unit).
Index checks: none can stop the Rust (every index is checked against the table size first, as the C++ does).

Counters: `rust registry:` lines in experimental.log every 5 s and at exit (seven per line: the public functions,
then the helpers, which only the Rust counts; one `NOT CALLED` line for functions neither side ran).

## The difftest

`node tools/rust-registry-difftest.mjs [--cases N] [--variants V] [--mutate NAME|all]` (through the build lock).
registry.cpp in check mode, the glue in check mode, the Rust alone (rustc; windows-sys from the cargo build), and a
host stand-in over a scratch ini (`build/registry-difftest/`). Per ini variant one process (the size is read once):
twelve `[Display]` shapes (numbers, 1, junk, empty, Auto in any case with and without the interface scale and CenterHud,
out-of-range scales, every Renderer spelling) times four `[Sound]` shapes, and 24 random `[Registry]` keys with values of every
shape (`dword:` with junk, signs, `0x`, overflow; `sz:` short and up to 2,090 bytes; `hex:` odd, signed, spaced,
long; unknown prefixes). Random calls of the seven functions: the predefined keys, open fake keys, unused fake
values, paths with the marker in any case and place and long enough to be cut, names (the config names in any case,
the ini's keys, unknown, NULL, ""), every buffer shape (none, short, exactly four bytes, large), every value type and size (no terminator, negative
precision), the host switched off now and then; the table fills now and then. The real registry is only read: writes
go to fake keys or to invalid handles. Then the pure pieces against the CRT on random strings.

Results (Observed, 2026-12-15, `--cases 3000 --variants 40`, 196 s, on the committed test):

| Row | Calls | Differences |
|---|---|---|
| RegOpenKeyExA | 21,837 | 0 |
| RegCreateKeyExA | 7,111 | 0 |
| RegQueryValueExA | 45,670 | 0 |
| RegSetValueExA | 16,790 | 0 |
| RegDeleteValueA | 7,025 | 0 |
| RegDeleteKeyA | 4,748 | 0 |
| RegCloseKey | 23,323 | 0 |
| atoi, strtoul16, scan_hex2, clamp_scale, cat3 (against the CRT / the C) | 600,000 each | 0 |

What the first runs found (all in the Rust, fixed before the numbers above): the `_snprintf` device left the buffer's
last byte untouched when the text fitted (the C++ always zeroes it); `sscanf("%2x")` on `0x` (above).

**Mutants** (`--mutate all` on the committed test, one run, 12 variants x 800 cases per mutant; the table is in the
tool; Observed 2026-12-15, 22:48): **24 of 24 caught.** Differences per mutant: RegOpenKeyExA 32, RegCreateKeyExA 214,
RegQueryValueExA 1,857, RegSetValueExA 118, RegDeleteValueA 432, RegDeleteKeyA 284, RegCloseKey 1,426, read_size 1,
fake_index 12, resolve_game_key 464, make_fake 360, store_name 1,810, return_value 8, return_dword 33, return_string
47, query_config_value 3, query_stored_value 10, format_sz 115, atoi 1,114, strtoul16 784, scan_hex2 18,356,
clamp_scale 131, cat_into 12,640, stricmp_eq 37. Thin catches: `read_size` (1: only one ini variant has
`GameWidth=1`), `query_config_value` (3), `return_value` (8).

How the table got there: the first `--mutate all` caught 18 of 24. The open mutant (`ERROR_NOT_ENOUGH_MEMORY`) and
`fake_index` (slot 15) went uncaught because the test never filled the handle table (it now does, now and then);
`read_size` (`GameWidth=1`) because no ini had that width (one now has); three mutants could not change any result
(an "other:" value that fails either way, an `atoi` overflow bound no random string reached, a clamp bound that
gives the same value) and were replaced, one of the replacements again (`p > 99` clamps 100 to 100). An exact
four-byte buffer shape was added for `return_value`.

## Acceptance results

All Observed on 2026-12-15 in the test folder (`SummonerToolchain/rebuilt-test`), through the game lock, with the
exes built from commit e5c3388's sources (the Rust's game code is the same in 1814e93, which added only test code): plain (`--config experimental --compiler clang --arch x64`), `--rust` and
`--rust-check`. Script: the pilot's `session.sh` (scratch folder): per ini and exe, the ini written fresh,
`agent.mjs start`, `info`, `stop`; then the dump, the ini after the run and summonerfix.log copied out.

| Ini | What | plain = --rust | plain = --rust-check |
|---|---|---|---|
| A: the test folder's + `[Debug] RegistryDump=2` | registry-dump.txt (514 lines: 474 probe, 40 game) | identical (cmp) | identical |
| A | summonerfix.ini after the run (the game's own writes: `Version\*`, `InstallPath`; the probe's writes and deletes) | identical | identical |
| A | the layer's log lines (`reg query`, `reg set`, `registry:`; 278, time stamps cut) | identical | identical |
| B: A with every key changed | registry-dump.txt (572 lines: 541 probe, 31 game) | identical | identical |
| B | the ini after the run | identical | identical |
| B | the log lines (316) | identical | identical |

Ini B changes `[Display] GameWidth=Auto, GameHeight=600, Renderer=Glide, InterfaceScale=80, CenterHud=1`,
`[Sound] Soundcard`, and `[Registry]` (the three Version values, InstallPath, and five new keys: `sz:`, odd and spaced
`hex:`, `dword:0x10`, an unknown prefix); `[Debug] Agent=1` and `TestSaves=1` stay. The size came out 1706x960
(the screen's shape at 80 %) in all three. **With ini B none of the three exes reached the main menu** (state 0,
frame 0 after 120 s, killed): the same in plain, so not the port's doing; which key stops it is Unknown (the first line of
summonerfix.log that ini A has and ini B never reaches is `modern display: borderless ...`: the game stops after the
registry reads and before the window is set up). It is a finding about the plain build with that ini, not about this
port; with ini B the game made 31 calls of the layer against ini A's 40, and the check exe wrote no report (below).
The dump was complete anyway (it is written at the layer's
first call, before the renderer starts).

What the dump covers: the probe (level 2) reads the six config names in two spellings, unknown names, NULL and "",
every `[Registry]` key of the ini from the root and from its sub key, each in five buffer shapes (64-byte buffer filled
with 0xCC and written out whole, a size query, a 4-byte buffer, data without a size, the type alone); sub keys from
HKCU, HKLM, a fake parent, nested, the marker in another place, a 400-byte path; the handle table filled (two opens
fail with 8); create with and without a disposition; delete key; one real key (`HKCU\Control Panel\Desktop`, read
only: the passthrough); and writes of every type (dword, short dword, sz with and without the terminator, expand_sz,
binary, empty, multi_sz, 1,500 bytes), each read back, deleted and read again, also through a sub key. Then every call
the game makes (40 with ini A: 9 opens and 13 closes of the game key, 4 creates, 4 sets, 10 queries).

**Check mode in the game** (a second session, ini A with `[Debug] ExperimentalLog=1`; the test folder's
experimental.log restored after): `rust registry: at exit: 0 differences in 402 compared calls; 2156 Rust calls, 402
C++ calls`, every public function compared (Open 46, Create 6, Query 275, Set 14, DeleteValue 10, DeleteKey 2,
Close 49). With ini B the game never reached a frame, so there is no report (the dump of the check exe is identical,
but it holds the C++ side's results, so it shows only that the check did not disturb the run).

The test folder's ini was restored byte for byte after each session (`cmp`), and the exes, their `.addr` files and
the dump were removed (none left: `ls | grep -c r5reg` = 0).

## Builds and checks (Observed, 2026-12-15)

- `--config experimental --compiler clang --arch x64`: plain, `--rust`, `--rust-check`: each `unresolved 0; multiply
  defined 0`, each with its `.addr`.
- The exes' advapi32 imports: plain `ADVAPI32.dll` (llvm-mingw's import library), `--rust` and `--rust-check`
  `advapi32.dll` (the Rust archive's members), the same eight functions in each (`GetUserNameA`, the seven `Reg*`);
  `CharLowerA` under USER32, `lstrcpynA` / `WritePrivateProfileStringA` under KERNEL32.
- `cargo test --release`: 132 passed (2 of them this module's: the CRT pieces, a fake key opened, queried and closed).
  This needed `cargo test` stand-ins for the C++ data and the glue's shims (`#[cfg(test)] mod test_env`, as camera.rs
  does): without them the test exe does not link (the module's `#[no_mangle]` exports keep the references).
- registry.cpp is not a VC6 unit (MODERN_BUILD only) and vsdk/registry.cpp did not change; still: the strict sweep of
  `vsdk/registry` (`VC6_STRICT=1`): 14 matched, 0 lost; `--config fixed` (VC6): `unresolved 0; multiply defined 0`;
  the 32-bit clang build (`--config experimental --compiler clang`, which compiles both edited files with neither
  define): `unresolved 0; multiply defined 0`.
- `tools/check.mjs`'s setting-name check exempts `[Debug]` keys (its rule e), so the new `[Debug] RegistryDump` should
  not fail it (Inferred from reading check.mjs; not run: the lead runs check.mjs at the merge).

## What the lead must run at the merge

- `node tools/rust-registry-difftest.mjs` (and `--mutate all`) through the build lock: 0 differences, 24 of 24.
- The merged `--rust` / `--rust-check` builds, and one start with `[Debug] RegistryDump=1` per build if wanted:
  the dump must equal plain's.
- Cargo.toml (the lead's file): if the hand declarations should become windows-sys calls, add the features
  `Win32_Security` (RegCreateKeyExA), `Win32_Globalization` (lstrcpynA), `Win32_UI_WindowsAndMessaging` (CharLowerA),
  then replace the three `#[link]` blocks in registry.rs with `use` lines.
- docs/tools.md (not this pilot's file): rows for `[Debug] RegistryDump` (1 read only, 2 with writes into
  `[Registry]`; `registry-dump.txt` beside the exe) and `tools/rust-registry-difftest.mjs`.

## What the later phases should do differently

- **Host units can be ported with a check like the game units**, if the check also compares the calls that change
  the world: the recorder device here (the Rust in a dry mode names its world calls; the C++'s are `#define`d to
  recorders) is reusable for any host unit that writes files, the registry or the log.
- **Use windows-sys freely**: no tooling change. Expect each feature to add import members to the static library;
  lld merges them with llvm-mingw's import libraries by DLL name.
- **Write the CRT out with a test against the CRT**, not from memory: the two places the first Rust was wrong were CRT
  details (`sscanf` widths, `_snprintf`'s last byte).
- **A host unit's acceptance needs a probe**: the game itself makes 40 registry calls at start, which reach a third of
  the shapes; the probe in the dump reached the rest in the game, the difftest everything.
- **Mutants need a look**: three of the first 24 could not change any result, and two were caught only once the test
  reached a state (a full handle table, `GameWidth=1`) it had not reached.
