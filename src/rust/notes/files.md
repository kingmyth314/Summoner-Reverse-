# Module `files` (round 7, 2026-12-16)

Round 7's lane 4 of the full rewrite ([round7-plan.md](round7-plan.md)): the packfile layer, the line file, the CRC,
the string pools, the command line, the engine's registry layer, the disc search and the build stamp.

| Unit | Functions | Ported | Left in C++ | Not ported |
|---|---|---|---|---|
| vsdk/file_packfile.cpp | 20 | 20 | 0 | 0 |
| vsdk/unnamed_crc32_0x5520d0.cpp | 4 | 4 | 0 | 0 |
| vsdk/stringpool.cpp | 16 | 10 | 4 (constructors, destructor) | 2 |
| vsdk/cmdline.cpp | 16 | 10 | 2 (constructor, destructor) | 4 |
| vsdk/registry.cpp | 14 | 10 | 0 | 4 |
| game/summoner_cd.cpp | 6 | 6 | 0 | 0 |
| vsdk/unnamed_build_stamp_0x52f450.cpp | 3 | 2 | 0 | 1 |
| vsdk/unnamed_linefile_0x558340.cpp | 14 | 9 | 2 (constructor, destructor) | 3 |
| vsdk/unnamed_time_format_0x532660.cpp | 1 | 0 | 0 | 1 |
| **All** | **94** | **71** | **8** | **15** |

Files: `src/rust/pathfinding/src/files.rs` (the Rust), `src/decomp/modern/rust_files.cpp` (the glue: public names,
world-call recorder, check mode, report), `src/decomp/include/engine/rust/files_rust.h` (reference classes, exports,
world calls, layout asserts), the units (rename windows, the check build's recorder `#define`s, five settle sites),
`tools/rust-files-difftest.mjs` with `src/rust/pathfinding/src/files/difftest.cpp` and `difftest_root.rs`, the scenario
`tools/repro/files-console.txt`.

## Times (from `date`, 2026-12-16, EST)

| Step | Time |
|---|---|
| start (step 0) | 19:45 |
| end of the pre-port check | 19:52 |
| first build of the Rust (cargo) | 20:07 |
| `--rust-check` link build, unresolved 0 | 20:31 |
| difftest first 0 differences | 20:36 |
| end | (below) |

## Pre-port check (rust-port.md "Before porting a module")

**Steps 1-2 (Observed, 2026-12-16, `tools/asm.mjs fn` against the C++):** the open functions are the eight that are
`likely` / `unsure` or do not byte-match (vc6-matches.txt "differs"):

| Function | Tag | Read against the disassembly |
|---|---|---|
| `packfile_read_directory` 0x533f90 | likely, differs | same semantics: 60-byte `rep movsd`, the size after it, hash / Add / lookup insert per record |
| `cmdline_take_argument` 0x53e250 | likely, differs | same: `is_done` stores, the dropped `sprintf`, `operator new(len + 1)`, the reload of `cmdline_args[next]` |
| `StringPool::Add` 0x544c40 | likely, differs | same: signed `jle` against `max_length`, the `DebugError` loop, `count` after the copy |
| `Crc32::update` 0x552130 | likely, differs | same: `init_table` when not built (which also zeroes `value`), the byte loop on `dec edi` |
| `LineFile::detect_eol` 0x558430 | likely, differs | same: the signed `cr - buffer < count - 1`, every flag branch |
| `LineFile::read_line` 0x558600 | likely, differs | same: `eol` cleared once before the loop, the jump table, `neg/sbb` for the 1-or-2 skip |
| `cd_set_root` 0x43e8e0 | likely, differs | the 64-bit build compiles the shipped no-CD patch (`SHIPPED_NOCD`): `".\"`, `file_set_cd_root` |
| `cd_find_drive` 0x43e660 | unsure, differs | the patched shape. One difference: the binary calls `GetDriveTypeA` in the found block only when `has_levelm` (its short-circuit survives the patch); the C++'s `SHIPPED_NOCD` branch calls it always. `GetDriveTypeA` changes nothing, so no behaviour differs; not fixed, and the Rust follows the C++ |

The root template at 0x594f50 reads `2e 5c 5c 00` (`".\\"`), the C++'s; `cd_set_root`'s format at 0x594f70 `2e 5c 00`.
**No behavioural C++ error was found; no C++ fix.** No float arithmetic in a ported function but `packfile_init`'s
load-time print (`(float)elapsed * 0.001f`, rounded to float at the argument as the brief says; the text is compared in
check mode).

**Step 3, the original's undefined behaviour** (Observed by reading; how each is settled):
- **Never-written reads, settled under `#if defined(RUST_FILES) || defined(SETTLE_UNINIT)` in the same commit (5 sites):**
  1. `LineFile::LineFile` leaves `flags` unwritten and `open_read` / `open_write` read it with `&=`. Only bits 0-3 are
     ever tested and both opens set or clear each first, so nothing depends on it; both sides start from 0.
  2. and 3. `packfile_load_cd` / `packfile_load_hdd`: the sector buffer is not cleared; a `.vpp` shorter than one
     sector leaves (part of) it unwritten for the header test. Both sides start from zeros.
  4. and 5. `os_registry_read_string` / `..._nodefault`: a value stored without a terminator makes `strcpy` read past
     the 1 KB buffer into unwritten stack (the host layer's `return_string` always adds one, so the game never does;
     the difftest's fake registry does). Both sides start from zeros.
  6. `cd_find_drive`'s `cwd` stays unwritten when the current folder does not fit 260 bytes. Both sides zero.
  (Six reads at five places: the two loads count as one site each; `os_registry_read_String`, not ported, keeps its.)
- **Fixed buffers that overflow** (stack smashing in the original; the Rust uses larger buffers and counts the event
  `buffer overflow`): the packfile paths (128 bytes), the command line (1 KB `cmd_line` and `options`, the 512-byte
  joined argument), the registry paths (1 KB) and HKEY names (256), `cd_has_level_data`'s path (256).
- **Dropped messages that overflow** their 256-byte buffer (`cmdline_take_argument`, `cmdline_check_unknown`,
  `os_registry_*`'s error texts, `hkey_from_string`): the Rust formats nothing but counts `message overflow`.
- **A 60-byte directory name without a terminator** makes the original hash and copy past it (into the next locals):
  the Rust stops at 60 and counts `name60`. The game's packfiles have none (Inferred: the survey's runs would count it).
- **Kept as the C++ does it, through raw pointers:** `cmdline_split`'s missing bound against 50 arguments;
  `os_registry_resolve_key` copying past the terminator of an `HKEY_xxx` string without a backslash; a negative
  `packfile_hash` (`abs(INT_MIN)`) giving a negative lookup slot; `Crc32::update` with a negative length;
  `LineFile::read_line` reading one byte past the chunk when a `'\r'` ends it; `packfile_fclose` passing a NULL CD
  stream to `fclose`.
- **A defect found by the difftest (Observed, 2026-12-16; original behaviour, kept):** a packfile whose header fails
  (`packfile_check_header` returns 0) stays in `Packfiles` with its `num_files` set and `entries` NULL;
  `packfile_find_in_packfile` on it reads NULL (the difftest's first run crashed there in the C++). Its only caller is
  `TextFile::Open`, for the packfiles the game itself loads (all good), so the game never does it (Inferred).
- `strtok`: the Rust keeps its own position, so the CRT's `strtok` state differs after `cmdline_split`. Every other
  `strtok` caller in the source (characterinfo.cpp, conversationctl.cpp, multichat.cpp) starts with a new string
  (Observed by grep), so nothing reads it.
- `sprintf(path, "%s\\eleh.s3d", path)` (`cd_has_level_data`): its own source; the Rust appends, which is what UCRT
  does (the difftest compares the opened path).

**Step 4 (dual calls):** requested in `R7\dual\requests.md` for `StringPool::Add` 0x544c40 and `Crc32::update`
0x552130 (any save; state: the object, the pool bytes / the 1 KB table) and, optionally, `packfile_read_directory`
0x533f90 (only on a level load; about 1 MB of state). Struck for the other open functions: `cmdline_take_argument`
runs only at start, before the checker is armed; `cd_find_drive` and `cd_set_root` read the file system and the
current folder, which the checker cannot copy; `detect_eol` and `read_line` are never reached in a run (only the
console's `script` command with an existing `.vcs` would reach them).

**The scope ledger, confirmed (Observed, grep over src/decomp and src/rust, 2026-12-16):** the 15 not-ported functions
have no caller anywhere in the source: `cmdline_get_unclaimed_arg`, `cmdline_reparse`, `CmdLineParam::get_arg_float`,
`CmdLineParam::get_arg`, `os_registry_delete`, `os_registry_read_int`, `os_registry_read_String`,
`os_registry_write_binary_int`, `StringPool::GetBuffer`, `StringPool::GetRemaining`, `build_stamp_get_name_String`,
`LineFile_create`, `LineFile_printf`, `LineFile::putc`, `time_format_hms`. Two reasons in reach-r6.md were name-scan
collisions: `LineFile::flush` ("multiplayer" callers: those are other `flush` functions; it has no caller at all) and
`LineFile::close` / `LineFile::write` (the `savegame::*` callers are `File::close` / `File::write`). Ported anyway
(class (b)): `flush`, `write` and `open_write` (callers only the unported `LineFile_create` / `LineFile_printf`).

## Check mode (the registry template, turned round: C++ first, the Rust replays)

Every one of the 71 functions is compared; none is trace-only. These functions open, read and seek files, read and
write the registry, ask the OS for drives and folders, read the clock, allocate, print and draw, so they cannot just
run twice. The glue's order (modern/rust_files.cpp, file comment):
1. snapshot of the state the call can write (`rg_snapshot`, 1.5 MB: the whole packfile layer for `packfile_init`,
   `_add` and the loads; the object, the pool bytes an Add can write, the `TextFile`, the parameter list ...);
2. the C++ with the **recorder** on: in the check build the units `#define` their world calls (fopen, fread, fseek,
   fclose, fwrite, setvbuf, fflush, printf, timer_get, time, GetCommandLineA, atexit, `new`, allocate_in_commonblock,
   the five registry calls, the drive and folder calls, MessageBoxA, exit and the screen calls of `cd_prompt_disc2`)
   to the glue's `files_w_*` shims, which make each call and record its arguments, result and the bytes it wrote
   (`fread`: what the stream position moved, so a short read's partial item counts too);
3. the C++'s end state kept, the snapshot written back, the blocks the C++ allocated saved;
4. the Rust in **replay**: its world calls (the same shims) are not made; each is matched against the next record
   (kind and arguments) and gets the C++'s result and bytes;
5. compared: the results, the snapshot, the caller's buffers written ("post ranges", sized after the C++: `fread`'s
   buffer, the registry strings, `read_line`'s line ...), the allocated blocks' contents, and the world calls (none
   missing, none extra, same arguments). Then the C++'s state and bytes are written back: the game always goes on
   with the C++'s.

Frees (`delete`, `deallocate_from_commonblock`) are not recorded: the C++ frees, the Rust's frees are skipped in
replay, so a Rust that forgets or misplaces a free is not seen by the check (the difftest's leak-free runs do not show
it either; Unknown). The `new` of the units is recorded through `#define new new (files_rec_tag)` and a placement
`operator new` in the glue (check build only). Hot functions (`Crc32::update` 26 million calls in the survey,
`StringPool::Add` 2.6 million, `packfile_hash` 2 million) are compared on every call: their snapshot is a few bytes
(the CRC table only while it is not built).

The world calls also make the module's cross-exe checks work unchanged: the Rust calls the same CRT functions in the
same order (the difftest compares the order), so `FileTrace`'s hooks in vfile see the same calls.

**The planted read fault** (acceptance): `--define FILES_PLANT_FAULT` sets `rs_files_plant_fault`, and the Rust's
`packfile_fread` then flips bit 0 of byte 64 (or the last byte of a shorter read) of every read of a `.tbl` entry. In
`--rust` that byte reaches the game (FileTrace's table dumps must catch it); in `--rust-check` the check catches it
(`buf` post range) and the game gets the C++'s bytes.

## Function ledger

Coverage classes (coverage.md): (a) reached by a scenario; (b) difftest row with a caught mutant; (c) unverified.
Every ported function is compared in check mode. Reach from reach-r6.md (Observed on the C++ build).

(the table: see "Results" for the counts and the mutant per function)

## Results

(filled in below)
