# The C runtime under the Rust crate: every function, its uses, and whether it can become Rust (round 15 stage 1, format, 2026-12-23)

The owner's answer 1 of [round15-plan.md](round15-plan.md): Rust only wherever it can be. This is the list of what the crate still
asks of the C runtime. `node tools/crt-inventory.mjs [--lib LIBPATHFINDING.A] [--exe GAME.EXE] [--md]` makes it again (it reads the crate's
`extern "C"` blocks; the stand-alone tests are left out). Counts are **Observed** on main 075254dd, before this lane's swap: 76 functions
(two rows below, `__acrt_iob_func` and `fwrite`, have one use more since, `cfmt.rs`). "Left after optimisation" is `llvm-nm -u` of a release
library of the main checkout (a retire build, not of this exact commit).

## What "the C runtime" is here (Observed)

llvm-mingw's `libucrt.a` is mostly an import library: the exe imports `api-ms-win-crt-*.dll`, which Windows maps to **its own
`ucrtbase.dll`** (10.0.26100 on the test machine). Only the printf and scanf names are small wrappers compiled into the exe
(`sprintf` calls `__stdio_common_vsprintf`). `libmingwex.a` defines none of the 76. So the results of these functions belong to the player's
Windows, not to our build: a Windows update can change them without a rebuild.

## Mathematics (not changed; the results depend on the last bit)

| Functions | Files, calls | Can become Rust? |
|---|---|---|
| `sin` 3, 6; `cos` 3, 5; `sinf` 7, 20; `cosf` 6, 17; `tan` 2, 5; `tanf` 1, 1 | vecquat, matrix, avoidance, ai_combat, lights, tables_game, automap, camera, editor_world, gr2d, gr3d, ui_core, scene_effects, features | **High risk** |
| `atan` 5, 7; `atanf` 2, 2; `atan2` 1, 1; `atan2f` 2, 3; `acosf` 4, 7; `asinf` 2, 3 | vecquat, matrix, lights, camera, gr3d, engine_misc, ai_move, ai_think, avoidance, scene_effects, features | **High risk** |
| `exp` 2, 2; `log` 1, 2; `pow` 2, 3 | engine_misc (movement, splines), startup, ds_layer (the volume table), gr2d (the brightness ramp) | **High risk** (exp and pow in movement and splines); the two tables could be compared whole |
| `sqrt` 4, 4; `sqrtf` 3, 6 | matrix, editor_world, engine_misc, Vulkan device, harness | **None**: IEEE 754 fixes the result. Most calls are already the `sqrtsd` instruction; 6 calls are left for negative arguments (errno). A NaN's sign is the one thing to check (`glue::sqrt_f64`, matrix.rs's `sqrt_errno`) |
| `floorf` 1, 1; `floor` 1, 0 | engine_misc (splines) | **None**: exact |

- **What they bind to today (Observed):** all 24 mathematics imports of the retire-80 exe come from `api-ms-win-crt-math-l1-1-0.dll`, that is
  `ucrtbase.dll`. The C++ calls the same ones, which is why the two sides agree.
- **Rust's own would not help (Inferred, from the libraries' documentation):** `std`'s `f32::sin` and friends call the platform's C library, so they are the same calls
  under another name; `core` has no such functions in stable Rust. A port means our own code, or the `libm` crate (a port of musl), and neither
  promises `ucrtbase`'s last bit.
- **They already vary (Inferred):** `ucrtbase.dll` exports `_set_FMA3_enable` and `_get_FMA3_enable` (**Observed**), the switch of its
  second code path for processors with FMA3. Its sines need not be the same on a processor without it, nor in another Windows version. So
  golden traces are a reference for this machine and this Windows, not for every player's.
- **If they are ported one day:** our own code would make the game the same on every machine, which the C runtime does not. It would also change
  results by a last bit here and there, so every golden trace would have to be made again from a build whose C++ calls the same new functions.
  For `f32` arguments a comparison over all 2^32 values is possible (minutes per function), so the size of the change can be measured before deciding.

## Formatting and reading numbers (this lane: now Rust, [format.md](format.md))

| Functions | Files, calls | State |
|---|---|---|
| `sprintf` 23, about 250; `printf` 14, 46; `fprintf` 2, 8; `_snprintf` 2, 6; `vsprintf` 1, 1 | | Rust (`glue::cfmt`), except table_image's `_snprintf` (after harness) |
| `sscanf` 5, 7; `atof` 8, 31; `atoi` 13, 70; `strtol` 3, 3; `strtoul` 1, 20 | | Rust, except harness, traces_b and table_image (after harness) |
| `puts` 1, 5 | avoidance | easy: `printf!` with a newline |

## Text and memory

| Functions | Files, calls | Can become Rust? |
|---|---|---|
| `strlen` 22, 63; `strcpy` 21, 104; `strcat` 17, 72; `strcmp` 11, 17; `strncpy` 11, 22; `strncat` 3, 3; `strncmp` 3, 5; `strchr` 9, 10; `strrchr` 4, 7; `strstr` 8, 13 | most modules | **Low risk**. About ten modules have their own copies already. Keep: strncpy fills the rest with zeros, strncat always ends the text, characters compare unsigned |
| `strtok` 3, 9 | characterinfo, conversation, effect_mem | Low. It keeps its place in a per-thread variable, so the three modules must move together with any C++ that continues a scan |
| `_stricmp` 43, 193; `_strnicmp` 20, 33; `_strlwr` 3, 3; `tolower` 7, 12; `toupper` 1, 2 | most modules | **Low to medium**: the crate never sets a locale, so only A to Z change (Inferred); the sign of `_stricmp`'s result is used by sorts. Compare over all byte pairs first |
| `memcpy` 2, 3; `memmove` 3, 3; `memset` 6, 18; `memcmp` 1, 1 | | Low by name, but the compiler itself emits calls to them. In a `no_std` crate they stay linked (C runtime, or Rust's `compiler_builtins`) |

## Heap, sorting, the process

| Functions | Files, calls | Can become Rust? |
|---|---|---|
| `malloc` 11, 20; `calloc` 5, 6; `realloc` 6, 10; `free` 11, 31; `_aligned_malloc`, `_aligned_free` 1, 1 | allocators, the host, the traces, host_jpeg | **Medium**: Windows' `HeapAlloc` does the same. A block must be freed by the heap that made it, so all sides move at once. Fresh memory's bytes differ (`[Debug] FillAlloc`) |
| `qsort` 8, 11 | ai_think, avoidance, editor_files, goals_doors, party_inventory, lights, harness, table_image | **Medium**: the order of equal elements is this `qsort`'s own. Rust's sorts order them differently, so the algorithm itself must be ported (and compared with ties) |
| `bsearch` 1, 3 | goals_doors | Low; with equal keys the element found depends on the algorithm |
| `rand` 2, 7 | engine_misc, ls_temples | None: in the game it is `modern/repro.cpp`'s own, which the harness lane ports |
| `abort` 6, 8; `exit` 1, 1 | panic handlers, localize, host_jpeg | Low: `ExitProcess`. `exit` also runs the exit functions |

## Files and time

| Functions | Files, calls | Can become Rust? |
|---|---|---|
| `fopen` 11, 16; `fclose` 8, 11; `fread` 2, 2; `fwrite` 9, 19; `fflush` 8, 11; `setvbuf` 6, 6; `fputc` 1, 3; `fputs` 2, 3; `fgets`, `ferror`, `ftell` 1, 1; `fseek` 1, 2; `__acrt_iob_func` 2, 2 | the traces, the harness, the host, bitmaps (Targa), console_saves, host_jpeg | **Medium**: text mode turns a line feed into two bytes, `"a"` seeks to the end before each write, buffered bytes are lost in a crash at other points. The virtual file layer's own file calls go through C++ glue and are not in this count |
| `_time64` 1, 0; `_localtime64` 1, 1 | features (the autosave's clock) | Low to medium: Windows' `SystemTimeToTzSpecificLocalTime`; the daylight saving rules must agree |

## Not in the crate's list, but in the exe

- The start-up code of the toolchain and the C++ glue call more of it (134 imports of 12 `api-ms-win-crt-*` DLLs in the retire-80 exe, **Observed**).
- `wsprintfA` and `wvsprintfA` (main_loop's crash report) are Windows' own, from `user32.dll`: no floats, 1,024 bytes at most.
