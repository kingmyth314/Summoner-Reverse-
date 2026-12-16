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
  `strstr`, `atoi`, `strtoul`, `sscanf("%2x")`), 799 lines of Rust. Every public function is compared in
  `--rust-check`, including the calls that change the world (the real registry, the ini writes, the log lines),
  through a recorder (below).
- **The check of a host unit** works without a Sum.exe original: the reference is the C++ host, run in the same
  process. The difftest found one CRT quirk the first Rust got wrong (UCRT's `sscanf("%2x")` on `0x`: no match).
- **Acceptance**: see "Acceptance results".

## Times (from `date`, 2026-12-15, EST)

| Step | Time |
|---|---|
| start (step 0) | 21:25:59 |
| end of the pre-port check | 21:33 |
| the crate spike linked (`--rust-check`, unresolved 0) | 21:39 |
| first build of the Rust (cargo, the port) | 21:44 |
| difftest 0 differences (40 ini variants x 3000 cases) | 21:52 |
| end | (see the final section) |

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
   (below) and so came from llvm-mingw's `libadvapi32.a`: lld merges the two sources by DLL name. All hints are 0.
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
ten `[Display]` shapes (numbers, junk, empty, Auto with and without the interface scale and CenterHud, out-of-range
scales, every Renderer spelling) times four `[Sound]` shapes, and 24 random `[Registry]` keys with values of every
shape (`dword:` with junk, signs, `0x`, overflow; `sz:` short and up to 2,090 bytes; `hex:` odd, signed, spaced,
long; unknown prefixes). Random calls of the seven functions: the predefined keys, open fake keys, unused fake
values, paths with the marker in any case and place and long enough to be cut, names (the config names in any case,
the ini's keys, unknown, NULL, ""), every buffer shape, every value type and size (no terminator, negative
precision), the host switched off now and then; the table fills now and then. The real registry is only read: writes
go to fake keys or to invalid handles. Then the pure pieces against the CRT on random strings.

Results (Observed, 2026-12-15): see "Acceptance results".

## Acceptance results

(filled in below)
