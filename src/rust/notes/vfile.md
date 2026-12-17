# Module `vfile`: the virtual files in Rust (round 7, 2026-12-16)

Round 7 of the full rewrite ([round7-plan.md](round7-plan.md), lane 3). The units:
- `vsdk/unnamed_vfile_0x5128b0.cpp`: the search paths, the four open-file slots with their 32 KB read buffers, File's
  find / open / close / seek, FileReader;
- `vsdk/unnamed_vfile_rw_0x525720.cpp`: File's typed readers, writers and sync calls, the buffered `File::read`;
- `vsdk/unnamed_vfile_array_0x544e50.cpp`: the array helpers.

Files: `src/rust/pathfinding/src/vfile.rs` (the Rust), `src/decomp/modern/rust_vfile.cpp` (the public names, the
shims, the world layer, the check), `src/decomp/include/engine/rust/vfile_rust.h` (the reference classes, the world
shims and the units' check-build macros), the three units (the rename windows and four settle sites),
`tools/rust-vfile-difftest.mjs` with `src/rust/pathfinding/src/vfile/difftest.cpp` and `difftest_root.rs`.

**Summary** (all Observed on 2026-12-16 unless tagged):
- 142 functions in the survey's count: **113 ported** (all with check mode or a direct difftest comparison), **3 left in
  C++** (File's constructor and destructor, FileReader's constructor), **26 not ported** (scope ledger, each reason
  confirmed by reading the callers).
- Check mode (`--rust-check`) compares 108 functions in the game; 5 are trace-only there and compared by the difftest.
- The difftest: 0 differences in about 9,000 compared calls per seed, ten seeds; mutants: see "The difftest".
- Four settle sites (`RUST_VFILE || SETTLE_UNINIT`): File::find's `ext`, and the `path` buffers of
  `file_find_files`, `file_exists_on_disk`, `file_delete`. So the `--rust` C++ differs from plain at these four
  places (only after a failed lookup with an explicit or invalid path id; Inferred harmless, below).
- FileTrace's three hooks fire from the Rust through the glue (`vfile_w_ft_open` / `_close` / `_write`), exactly once
  per real call in every build (the difftest counts them).
- No C++ fix: every function of the three units byte-matches Sum.exe.

## Times (from `date`, 2026-12-16, EST)

| Step | Time |
|---|---|
| start (step 0) | 19:45 |
| end of the pre-port check (settle site committed) | 19:58 |
| first build of the Rust (cargo) | 20:08 |
| glue compiles in both modes | 20:20 |
| difftest: 0 differences on ten seeds | 20:33 |
| strict sweep 0 lost; `--rust` linked | 20:41 / 20:51 |
| mutants 110 of 113 (three replaced, then caught) | 21:14 / 21:25 |
| final difftest, fault, `--rust-check` on the final tree | 21:27 |
| end | 21:32 |

## Pre-port check (rust-port.md "Before porting a module")

**Steps 1-3.** All 142 functions are in `src/decomp/vc6-matches.txt` (byte-identical under VC6 SP5; the twelve lines
without a match are compiler-generated initialisers, not counted), and every confidence comment is `exact`. There is no
`likely` / `unsure` function and no non-matching one, so no disassembly reading was needed beyond the comments
(Observed: a scan of the address comments against vc6-matches.txt). No float arithmetic: the floats are copied by
bits (read, written, the defaults), so the order of float operations is not a question here.

The 64-bit build differs from the original only where the source says so (both ported as compiled):
- `file_init`: FIXED_BUILD C310 (`LongInstallPath`), the 8.3 short path for an install path of 64 characters or more;
- `File::read_matrix43`: MODERN_BUILD's in-bounds stores (m[1][0], m[2][0], m[3][0] = 0; the original's 1.0f one
  float past the matrix left out).

**Undefined behaviour and never-written reads** (the units' comments name most of them; each checked by reading):
- **Settled (four sites):**
  - `File::find`: an explicit path id whose lookup fails reaches the second loop with `ext` unwritten (only the
    PATH_ANY branch writes it). Settled as "" (the first valid path whose extension list contains "", normally path 0).
    The result only decides `path_id` and `full_path` of a lookup that failed; `File::open` then searches again with
    PATH_ANY and overwrites both, and `size`, `Delete`, `make_backup`, `get_attributes` return -4 without using them
    (Inferred: no caller reads them after a failed find).
  - `file_find_files`, `file_exists_on_disk`, `file_delete`: `file_make_path` returns NULL for an invalid path id and
    leaves `path` unwritten, which `_findfirst` / `_stat` / `SetFileAttributesA` + `_unlink` then read. Settled as "".
    No game call passes an invalid id (Inferred).
- **Kept as the C++ (out of range, same bytes):** `file_slots[slot]` with `slot == -1` (a closed File's
  `check_version`, `tell` ...), `file_path_table[PATH_ANY]` in `file_make_path` (no caller passes PATH_ANY; it crashes
  the C++ too: the difftest hit it once), `strcpy(file_last_ext, ext)` past the 8-byte array for a longer extension (the
  Rust writes the same bytes through the same C++ array; counted, `last ext long`), `install_path[strlen - 1]` for an
  empty path.
- **Where the C++ overflows a local buffer** (the Rust's buffer is larger, so it does not; counted as an event in the
  report): `file_add_path`'s `ext[8]` (only fed to a `stristr` whose result is dropped), `File::find`'s `ext[16]` (an
  extension of 15 or more characters), `file_find_files`' 40-byte `entry.name` (a name of 40 or more characters; the
  Rust keeps the C++'s spill into `attributes` and `time` within the node, which are written after), `make_backup`'s
  `path[256]`. No game file name reaches them (Inferred); each would be a stack smash in the original.
- **Reads past a literal:** `write_string(NULL, len > 0)` and `write_line(NULL, len > 0)` write `len` bytes from the ""
  literal: the C++ and the Rust read different neighbours. No caller passes NULL with a length (Inferred); the
  difftest's first run found it with such calls, and the driver no longer makes them.
- `file_chdir` reads `buf[-1]` (another local) for a path that starts with ':'. The Rust reads a zero byte there.
  `file_chdir`'s only caller is `file_dir_exists`, which has no caller (not settled; listed as an open item).
- `file_find_files` copies the unwritten tail of `entry.name` and `entry.next` / `prev` into the heap node. Nothing
  reads them (the name is read as a C string, the links are written next), and the function is trace-only in the check:
  not settled.

**No C++ fix:** nothing behavioural was confirmed wrong in the units' own terms.

**Step 4 (dual calls against the original): struck for all 142.** Every function byte-matches Sum.exe, so there is no
open function to call against the original; `R7\dual\requests.md` has a line saying so.

**The scope ledger** (reach-r6.md's name scan, confirmed by reading every caller in `src/decomp`, `src/rust` and the
glue files on 2026-12-16): the 26 not-ported functions hold their reasons.
- No caller in the source (24): `file_get_path_string`, `file_get_dir_string`, `file_get_dir`, `file_delete_all`,
  `file_getcwd`, `file_dir_exists`, `file_list_files`, `File::find_on_cd`, `File::get_filename`,
  `File::set_cipher_key`, `File::check_stream_error`, `File::is_in_packfile`, `File::get_path_id`,
  `File::set_attributes`, `File::clear_attributes`, `File::calc_crc32`, `File::read_String8`,
  `File::read_line_String`, `File::sync_bool`, `File::sync_int8`, `File::sync_matrix43`, `File::sync_String`,
  `file_read_int_array`, `file_write_int_array`.
- Multiplayer only (1): `file_delete_small_files` (new_pxochat.cpp).
- Script editor only (1): `File::get_attributes` (unnamed_script_editor_0x4de0b0.cpp).
They stay C++ in every build; the glue defines File's not-ported members as forwarders to the reference bodies.
Ported although their only callers are themselves not ported (the ledger counts them as ported; small, and the
difftest covers them): `file_chdir`, `file_chdrive`, `file_make_cd_path`, `File::read_matrix43`,
`File::write_matrix43`, `File::write_bool`, `File::write_int8`, `File::read_String`, `File::read_String_raw`.

## The port

**Data stays C++'s:** `file_path_table`, `file_slots`, `install_path`, `cd_root_path`, the flags, `file_last_path_id`,
`file_last_ext`, the defaults, `file_string_pool`. The Rust reads them as `extern` statics through `#[repr(C)]` mirrors
of the 64-bit layouts (`File` 0x118, `file_slot` 0x8050, `FileReader` 0x20, `PackfileEntry` 0x30, `file_find_node`
0x48, UCRT's `_finddata64i32_t` 296, `String` 16), asserted in both the Rust and the glue. Indexing is raw pointer
arithmetic (the C++'s out-of-range reads stay reads, not panics).

**The window device** (README, "Shared helpers"), with one change: File's members cannot be renamed by macro (`size`
and `error` are also fields of `file_slot`, `read_int` is called on a public `File *` inside FileReader), so the
reference class `File_vf_cpp` declares them under the **same names** (as parse_strings did for String's operators)
and the unit's definitions become its members under `#define File File_vf_cpp`. A call between two reference bodies
stays C++ (and so does a world call inside them, through the macros below). Free functions: `cpp_<name>`.

**The world layer.** Every call that touches the outside goes through one set of `extern "C"` shims in the glue,
`vfile_w_*`: `fopen` / `fclose` / `fread` / `fwrite` / `fseek` / `setvbuf` / `_fileno` / `_filelength`, `_stat`,
`_findfirst` / `_findnext` / `_findclose`, `_mkdir`, `_unlink`, `rename`, `SetFileAttributesA` /
`GetFileAttributesA`, `_getdrive` / `_chdrive` / `_chdir`, the packfile streams (`packfile_fopen` / `fclose` / `fread`
/ `fseek` / `fstatus`), `progress_update` and the three FileTrace hooks. The Rust calls them; in `--rust-check` the
units call them too (function-like macros in vfile_rust.h, after the CRT's own object-like ones, so `struct _stat`
keeps its name). Calls out of the units that do not touch the world go through plain shims: the game's `stristr` and
`strlwr`, `file_string_pool.Add` / `AddUnique`, `packfile_find`, the cipher (`lfsr_cipher`, engine_misc's unit),
String's `free` / `alloc` / `operator=`, the defaults' setters, `atexit`, `operator new`. The CRT's `_stricmp` and
`_strlwr` (C locale) are called directly.

Lines: vfile.rs 2,280; the glue 1,559 (both with comments); the three units hold 1,755 non-blank, non-comment lines
before the port, of which the 26 not-ported functions are about 260 (Inferred from the definitions).

## Check mode

**C++ first** (plan, "How lanes 3 to 6 are checked"): a read feeds the logic, so the C++ side runs live; the Rust side
replays.
1. The state the call can write is saved: the File (or FileReader, and its File in file mode), the four slots'
   headers and tails, the File's slot buffer (32 KB), `file_last_path_id` / `file_last_ext`; for the path functions
   `file_path_table`, `file_root_exts_set`, the string pool object and its buffer; the roots; the access level and
   `string_buffer`.
2. The C++ runs with the world layer in RECORD: each world call is made (with the layer off inside it, so calls a
   callee makes are not recorded) and recorded with its arguments, strings and result, and the bytes it read
   (`fread`, `packfile_fread`, `_findfirst`) or wrote (`fwrite`, the write hook).
3. The state is set back; the Rust runs in REPLAY: each world call must be the next recorded one (kind, arguments,
   strings, bytes written) and returns the recorded result and bytes. Nothing reaches the world twice: each file is
   opened, read, written and closed once, by the C++, and **each FileTrace hook fires once per real call**.
4. Compared: the result, the state, the caller's output buffers (the Rust writes scratch copies, prefilled before the
   C++ ran; an input pointer into an output buffer is mapped onto its copy, for in-place calls such as
   `file_strip_ext(buf, buf)`), and the two call lists (a different call, argument, string or written byte, a call
   too many or too few). The C++'s end state is written back.

Forms per function: **compared** (the above) for 93; **pure** (both sides on every call, results compared, no
snapshot: the getters `file_path_id_valid`, `file_get_ext`, `is_absolute_path`, `find_free_slot`, `check_flags`,
`check_version`, `get_version`, `get_full_path`, `tell`, `eof`, `error`, `is_open`, `FileReader::tell` / `eof` /
`error`) for 15; **trace-only** for 5: `file_init` and `file_shutdown` (atexit; closing every open file),
`file_find_files` (heap nodes), `File::read_String_raw` and `File::read_String` (String allocation). The difftest
compares those five directly.

**Sampling:** the hot functions (reach-r6.md: `file_path_id_valid` 312 M calls, `File::read` 192 M, `error` 204 M ...)
would make a full snapshot per call too slow. Pure getters are compared on every call (no snapshot). Every other
function compares its first 2,000 outermost calls, then one in 64 (as vecquat did); the others run the C++ alone
(`sampled out` in the report). A call whose output buffer exceeds 4 MB (a save is one write of about 270 KB) runs the C++ alone (`skipped (large)`).
The difftest compares every call (`rust_vfile_sample_all`).

**String outputs with the size -1** (s3d.cpp's `sync_string_buf(name, -1, ...)`: the C++ takes 0xffff, the real
buffer is smaller): only the caller's current string (up to its first NUL) is copied before the C++ runs, not 64 KB
(that read could fault); the Rust writes a 64 KB copy, compared up to the shorter string's terminator (a
weaker check: the old bytes past the caller's first NUL were not copied, and a short read leaves some in place, as the
difftest showed; the File's position and error are still compared in full). Found
by the advisor's review, 2026-12-16; the first `--rust-check` exe (20:51) was linked before this and before the 4 MB
cap, the rebuilt one (see "Builds and checks") after.

**Threads:** the check keeps one snapshot, one recorder and a global mode, so it assumes File is used from one thread.
The threads in the source (agent.cpp's command thread, keys.cpp's hotkey and ini watchers, ftp / http) use CreateFileA
or raw fopen, never File (Observed by grep, 2026-12-16).

**Other lanes' counters:** in a compared call `packfile_find`, `stristr`, `strlwr` and the pool's `Add` / `AddUnique`
run on both sides, so files' and parse_strings' counters show those calls twice in `--rust-check` (the pool's second
write is undone by the write-back).

**Nested modules:** a callee of another module that runs inside the C++ side (packfile, stringpool, parse_strings'
`stristr`, the cipher) makes its own calls with the layer off; the Rust side calls the same pure callees for real
(`stristr`, `packfile_find`, the pool's Add, whose writes the snapshot covers and the write-back undoes). A call of a
vfile public name while a comparison runs goes to the C++ body (the depth guard).

**The report:** `rust vfile:` lines every 5 s and at exit (`events`: the local-buffer overflows the Rust avoided, the
planted fault's firings, sampled-out and skipped calls, world call mismatches).

## The planted fault (acceptance: FileTrace must catch a Rust read fault)

Build: `node tools/link-build.mjs --config experimental --compiler clang --arch x64 --rust --define RUST_VFILE_FAULT`
(the glue sets `rs_vfile_fault = 1` at start; the banner line says `PLANTED READ FAULT`). Then every `File::read` of a
file whose path ends in `items.tbl` changes the first digit after the first `$Weight` in the bytes read ('9' becomes
'8', other digits go up by one). The item table is parsed from those bytes (TextFile::Open reads it with `File::read`;
the blasted-packfile branch has no caller anywhere in src/, Observed by grep; items.cpp opens "items.tbl" and expects
`$Weight:`), so FileTrace's `O` line of items.tbl (the hash of the text read) and its `items` table dump should
differ from plain's at the first dump (Inferred; the save_check pilot caught an armour `$Weight` change there). The
report's `planted fault fired N` counts the firings: a run where it stays 0 proves nothing.
Observed in the difftest (`--fault`): see "Builds and checks".

## Function ledger

Classes (coverage.md): (a) reached by a scenario in reach-r6.md (the lead runs them plain vs `--rust`; all also have
a difftest mutant); (b) the difftest row with its mutant caught; (c) unverified. "cmp" = compared in check mode, "pure"
= compared every call without a snapshot, "trace" = trace-only (the difftest compares it directly).

### unnamed_vfile_0x5128b0.cpp (82)

| Function | Status | Check | Class |
|---|---|---|---|
| file_get_full_dir, file_make_path, file_add_path, file_remove_path, file_change_ext, file_strip_ext, file_get_filename, file_make_path_dirs, file_make_dirs, vfile_raise_access_level, vfile_lower_access_level, file_set_cd_root | ported | cmp | (a) + (b) |
| file_path_id_valid, file_get_ext | ported | pure | (a) + (b) |
| file_init, file_shutdown, file_find_files | ported | trace | (a) + (b) direct |
| file_make_cd_path, file_exists_on_disk, file_delete, file_chdrive, file_chdir | ported | cmp | (b) |
| FileReader: attach_memory, attach_file, read, read_int, read_float, read_int16, read_uint16, read_int8, read_uint8, read_vector, read_quaternion, read_string | ported | cmp | (a) + (b) |
| FileReader: eof, error | ported | pure | (a) + (b) |
| FileReader: seek | ported | cmp | (b) |
| FileReader: tell | ported | pure | (b) |
| File: find_at, find_in_path, get_packfile_path, set_version, find, open_found, open, close, get_async_status, size, seek | ported | cmp | (a) + (b) |
| File: is_absolute_path, find_free_slot, check_flags, check_version, get_version, get_full_path, tell, eof, error | ported | pure | (a) + (b) |
| File: Delete, make_backup | ported | cmp | (b) |
| File: is_open | ported | pure | (b) |
| File::File, File::~File, FileReader::FileReader | left in C++ (constructors / destructor) | - | - |
| file_get_path_string, file_get_dir_string, file_get_dir, file_delete_all, file_getcwd, file_dir_exists, file_list_files, File: find_on_cd, get_filename, set_cipher_key, check_stream_error, is_in_packfile, get_path_id, set_attributes, clear_attributes, calc_crc32 | not ported: no caller | - | - |
| file_delete_small_files | not ported: multiplayer only | - | - |
| File::get_attributes | not ported: script editor only | - | - |

### unnamed_vfile_rw_0x525720.cpp (51)

| Function | Status | Check | Class |
|---|---|---|---|
| read_bool, read_int8, read_uint8, read_int16, read_uint16, read_int, read_uint, read_float, read_vector, read_quaternion, read_matrix, read_string_buf, read_string, read_line, read, write, sync_uint8, sync_int16, sync_uint16, sync_int, sync_uint, sync_float, sync_vector, sync_quaternion, sync_matrix, sync_string_buf, sync_bytes | ported | cmp | (a) + (b) |
| read_matrix43, write_bool, write_int8, write_uint8, write_int16, write_uint16, write_int, write_uint, write_float, write_vector, write_quaternion, write_matrix, write_matrix43, write_string, write_string_z, write_line | ported | cmp | (b) |
| read_String_raw, read_String | ported | trace | (b) direct |
| read_String8, read_line_String, sync_bool, sync_int8, sync_matrix43, sync_String | not ported: no caller | - | - |

### unnamed_vfile_array_0x544e50.cpp (9)

| Function | Status | Check | Class |
|---|---|---|---|
| file_read_vector_array, file_sync_vector_array, file_sync_float_pair_array, file_read_int16_array, file_sync_int16_array | ported | cmp | (a) + (b) |
| file_write_vector_array, file_write_int16_array | ported | cmp | (b) |
| file_read_int_array, file_write_int_array | not ported: no caller | - | - |

**Counts:** 113 ported (93 cmp, 15 pure, 5 trace), 3 left in C++, 26 not ported. Coverage: 83 in (a) (reach-r6.md,
pending the lead's plain / `--rust` runs) and every one of the 113 in (b) once its mutant is caught; (c) none, unless
a mutant is missed (see "The difftest").

## The difftest

`node tools/rust-vfile-difftest.mjs [--rounds N] [--seed S]`, `--mutate all|NAME`, `--fault` (through the build lock).
The three units with RUST_VFILE (the reference bodies), the glue in check mode (every call compared), the cipher unit,
the Rust alone (rustc), and a driver (`difftest.cpp`) with stand-ins for the callees (the pool, String, `stristr`,
`strlwr`, a packfile of five entries over a real `pack.bin`, the FileTrace hooks counted). It writes a tree of real
files under `build/rust-vfile-difftest/root/` (binary files of 0 to 70,001 bytes around the 32 KB buffer, text files
with every line ending, the packfile; fixed names, rewritten each run, nothing deleted) and runs random calls of every
ported function through the public names: path functions with every kind of path id, opens by name and path (relative,
absolute, upper case, missing, in the packfile, all four slots and a fifth that fails), every reader at random
positions and sizes (reads of 32 KB and more, seeks into and out of the buffer, past the end), the cipher on and off
(through the not-ported `set_cipher_key`), every writer and sync in both modes, text files, deletes, renames, directory
creation, `chdir` there and back. The five trace-only functions are compared directly (both bodies on the same input).
The hook rows check that FileTrace's open hook fired once per write-mode open, the close hook once per close of a
non-packfile file, and that the write hook saw exactly the bytes the files got.

Results (Observed, 2026-12-16, 400 rounds): seeds 1-10, 0 differences each, 8,512 to 9,434 compared calls per seed, no
function without a case; hooks equal to the expected counts in every seed (e.g. seed 2: 106 opens, 620 closes,
28,807 bytes).

What the first runs found, all in the driver (none in the Rust): a call of `file_make_path` with PATH_ANY (crashes the
C++ too; the driver no longer makes it), `write_string` / `write_line` with NULL and a length (reads past the ""
literal, above), the cipher writing into a string literal (crashes the C++ too; the driver writes from buffers), and
`read_line` on a binary file overflowing the driver's 300-byte buffer (the size argument is never used: as the source
says).

Mutants (`--mutate all --rounds 200`, 21:08-21:14): 110 of 113 caught at the first run. Two mutants crashed the C++
reference itself (`find_in_path` with `path_id + 1`, `check_version` with `>`; exit 0xC0000005, no row) and one
(`is_absolute_path`) had no absolute name among its cases; replaced (`path_id ^ 1`; `|| min_ver == 1`) and a driver
call added (`is_absolute_path(root)`, `find_in_path("p2.pak", 0, ...)`): all three caught (32, 2 and 12 differences).
**113 of 113 caught.** Thinnest catches: `check_version` 2, `file_write_vector_array` / `file_write_int16_array` 13.

After the advisor's review the size -1 string outputs changed form (see "Check mode"); the first run of that form
showed 1 to 11 differences per seed, all the caller's old bytes past its first NUL (the compare's fault, not the
Rust's), and the final form gives **0 differences on seeds 1-10** (8,716 to 9,655 compared calls each, 21:26).

## Builds and checks

All Observed on 2026-12-16, through the build lock:
- `VC6_STRICT=1 node tools/vc6-sweep.mjs --only unnamed_vfile --check src/decomp/vc6-matches.txt`: 3 units, 142 match,
  0 lost (20:41).
- `--config experimental --compiler clang --arch x64`: plain, `--define SETTLE_UNINIT`, `--rust` (20:51; its Rust and
  `--rust` glue did not change after), `--rust-check` (rebuilt on the final tree, 21:27): each `unresolved 0; multiply
  defined 0`, each with its `.addr`.
- `--config fixed` (VC6): `unresolved 0; multiply defined 0` (21:18).
- `cargo test --release`: 169 passed (vfile.rs is `#![cfg(not(test))]`, as parse_strings.rs).
- The difftest: 0 differences, seeds 1-10 (above); mutants 113 of 113.
- `--fault` (the planted read fault in the difftest, 400 rounds, seed 1): fired 7 times (the driver's items.tbl reads),
  7 differences in the read rows: caught by the comparison.
- Not run here (no game): the scenarios, FileTrace, the check-mode report in the game.

## What the lead must run at the merge

- `node tools/rust-vfile-difftest.mjs` and `--mutate all` and `--fault` (through the build lock).
- The merged `--rust`, `--rust-check` and `--define SETTLE_UNINIT` builds.
- Acceptance (plan): `FileTrace` identical on plain and `--rust` for the writer's save-and-reload scenario
  (`writer-files-save-reload*`), `save_check-saves`, `save_check-load` (needs a save from another run) and the 48-level
  run; the planted-fault build (above) caught by FileTrace's `items` dump, with `planted fault fired` > 0 in its
  experimental.log.
- Compare `--rust` against the settled build too: the four settle sites change the C++ of `--rust` (and SETTLE_UNINIT)
  only after a failed lookup.
- The `--rust-check` exe's report: `0 differences`, `world call mismatches 0`.

## Open items

- `file_chdir`'s `buf[-1]` read for a path starting with ':' (dead code: its only caller has no caller).
- The local-buffer overflows of the original (events in the report): if a run shows a non-zero event, the original
  would have smashed its stack there; the Rust does not, so the two differ from that call on.
- FileTrace's own check of the read path is the `items` dump only; the other 23 tables have only their `O` line (text
  hash), which would also see a changed byte (Inferred from save_check.md: the hash is of the text read).
