# format: the C runtime's number formatting and reading in Rust (round 15 stage 1, 2026-12-23)

The owner's answer 1 of [round15-plan.md](round15-plan.md) (Rust only wherever it can be) includes number formatting. The text reaches saves,
config files, the screen and the traces, so its bytes must not change. The whole list of C runtime functions the crate uses is
[crt_inventory.md](crt_inventory.md).

- The code: `src/rust/pathfinding/src/cfmt.rs`, reached as `crate::glue::cfmt` (glue.rs names it by path, so every stand-alone difftest root
  that has the helpers has it). `no_std`, no new crate, no allocation, nothing shared between threads.
- The test: `tools/rust-format-difftest.mjs` with `cfmt/difftest.rs`, the only place that still calls the C functions beside these.

## What there is

| In Rust | For | Notes |
|---|---|---|
| `sprintf!`, `vsprintf` | `sprintf`, `vsprintf` | no limit, as C |
| `snprintf_ms!` | `_snprintf`, `_vsnprintf` | writes at most n bytes; **no terminator** when the text has n bytes or more; -1 when it has more than n; the length when the buffer is NULL |
| `snprintf!` | `snprintf`, `vsnprintf` | C99's: always terminated, the whole text's length (the harness's trace lines) |
| `printf!`, `fprintf!`, `puts` | the same | text up to 1 KB is one `fwrite`; the FILE stays the C runtime's |
| `sscanf!` | `sscanf` | `%d %i %u %o %x` (`h hh l ll I64`), `%f %e %g` (`l`), `%s`, a width, plain characters. Any other conversion ends the reading |
| `atof`, `atoi`, `strtol`, `strtoul` | the same | with infinity, NaN and hexadecimal texts |

A call looks as before with a `!`. The macro turns each argument into its 8-byte slot, as the Windows x64 convention passes variadic
arguments, so a wrong type behaves as in C: `%d` of a wider value takes the low 32 bits, `%f` of an integer reads its bits (the editor's
level script line does that on purpose, `editor_windows.rs`). `vsprintf` reads a C `va_list` for the two Rust functions that C++ calls
with variadic arguments (`console_printf`, `TextBuffer_printf`).

## What ucrtbase really does (Observed 2026-12-23, ucrtbase 10.0.26100 through llvm-mingw's wrappers)

- **Ties go to the even digit**, from the exact value: `%.1f` of 0.25 is 0.2, `%.0f` of 2.5 is 2. That is an option bit the wrapper
  passes: the same DLL called without it gives 0.3 and 3. So the rounding depends on llvm-mingw's library as well as on Windows.
  The original 32-bit game rounds in its own VC6 library and is no reference here.
- Every digit is exact, however many are asked for.
- `%a` ends in a one-digit exponent (`p+0`); `%e` has two digits, three from 100 on.
- `inf`, `nan`, `nan(ind)` (the negative NaN that arithmetic makes, printed `-nan(ind)`), `nan(snan)`; never padded with zeros.
  With `#` and precision 0 a point lands behind the first character (`i.nf`, `-.inf`; `%#.0a` gives `-0x.inf`), and after a minus `0` then pads
  with zeros (`-000.inf`): kept.
- `%p` is 16 capital digits whatever the flags; `%s` of NULL is `(null)`, cut by the precision; `0` pads text with zeros too.
- **An unknown conversion is not an error**: the `%` and its flags vanish and the character is printed (`%y` gives `y`, `%5%` gives `%`),
  a `%` at the end of the format prints nothing. Digits after a `*` replace it (`%*5d`).
- **Invalid** (the runtime's handler ends the process; with a handler set the text is empty and the result -1): `%n`; an integer with
  `L`, `w` or `T`; two sizes in a row (`%hld`).
  But an `I` that is neither `I32` nor `I64` and stands before another size is skipped: `%Ihd` is `%hd`.
- `sscanf` does not go back: `1e+x` is no number for it, while `atof` reads 1. `%d` reads 64 bits and stores the low 32, so
  99999999999 becomes 1215752191; `atoi` stops at 2147483647.
- `strtol` of `0x` without a digit is no number (the end pointer stays at the start).
- **Reading has one slip, reproduced here**: a text with 1 to 9 decimals that lies exactly half way between two numbers goes to the upper one, even
  when the lower one is even, if the fraction's shifted numerator needs more than 32 bits. `50358.931640625` read as a float gives 0x4744b6ef,
  not 0x4744b6ee. Every other exact tie goes to the even one.

## Where it is bounded and C is not

- A conversion without an argument writes nothing (C reads whatever lies in the next slot).
- `%s` whose argument is a number writes `(null)` (C reads that address).
- An invalid conversion gives an empty text and -1; the game goes on instead of ending. A translated `strings.tbl` with such a format would
  end the C++ build.
- Wide text (`%ls`, `%S`, `%lc`) counts as invalid. No format of the crate or of the game's tables has any (the list below).
- `sprintf` into a buffer that is too small still overruns it, as C: the sizes are the callers'.

## The formats (Observed)

The runner reads every string literal of the crate that has a conversion, and with `--tables` the quoted texts of extracted tables:
871 of the crate (the harness, the traces and the C++'s kept texts included) and 170 of `tables.vpp`, nearly all of them `strings.tbl`'s
three languages. The game's own text uses `%d`, `%s`, `%c`, `%3.2f` and `%.f`. A few German and French texts hold a bare percent sign
("% b..."); those are shown, not formatted (Inferred: no caller passes them to a formatter).

## The swap

314 calls in 42 files, by script, then each file type-checked alone and in the crate. An audit counted the arguments of all 526 formatting
calls against their literal formats: no mismatch. The harness's files followed the same day, after
the harness lane's merge (`harness/`, `repro_host/alloc.rs`, `traces_b/sys.rs`, `table_image.rs`): `harness_fmt_ms` became `snprintf_ms!`,
`harness_fmt_c99` became `snprintf!`, and both shims are gone. Changed by hand:
- `host_keys_c_fmt`, `vkh_fmt` and `file_objects_cb_vsprintf`: the C++ shims are gone, the Rust formats.
- `exp_log`, `modern_log`, `vk_log`, `rs_tentacle_cb_log`, `files_w_printf`: variadic C++ functions that other C++ still calls. The Rust
  now formats its text (cut at the same 1,023 bytes) and passes it with `"%s"`, so no Rust call hands a C function anything to format.
- Four difftests: three crate roots got the helpers; main_loop's, which replaces `printf` to log it, replaces `fwrite` the same way.

Not changed:
- `wsprintfA` and `wvsprintfA` in main_loop's crash report: Windows' own functions (`user32.dll`), not the C runtime's.
- **Text that C++ glue formats for a Rust module** (stage 2, with the glue): among them "%s gained level %d!" (`rust_char_records.cpp`), "Stole %d gold!"
  (`rust_combat.cpp`), "%d items picked up" (`rust_ui_window.cpp`), and the debug lines printed by about 20 callbacks. `sprintf!` and `printf!` replace them one for one.
- Small formatters of rounds 14 and earlier (`traces_a/out.rs`, `traces_b/fmt.rs`, `host_display/cfmt.rs`): already Rust, each with its own
  difftest. They could become calls of this one.

## Results (Observed 2026-12-23)

- **`rust-format-difftest`**, 1,000,000 rounds with each of two seeds: 0 differences. Per run about 974,000 formats of the grammar (every one of
  up to four characters after the `%`), 1,000,000 each of floats, integers, text, `atof`, `atoi`, `strtol`, `strtoul` and `sscanf`, 750,000 of
  `_snprintf` and of `snprintf`, and each of the 1,041 formats above 1,000 times. All 35 mutants caught. One of them first changed nothing (it
  set a bit that is always set) and was replaced by one in the last of the 1,074 decimals.
- **The modules' own difftests** (35, and `harness_r15`, `traces_b` and table_image's unit tests): 0 differences. The movies test failed twice on
  the wall time of a playback in the log (0.57 s against 0.56 s, real time and no formatting); it now leaves that number out.
- **Builds**, on main 9393cf7b with this lane: `--rust` and `--retire all` unresolved 0, multiply defined 0, align-check 0 misaligned. `--rust-check`:
  unresolved 0 before that merge, not linked again after it.
- **In the game**, one run: `writer-status-pages` on `--rust`, `RustHarness=2`: the screen texts with their draws, OpenGL, picture, file and state
  traces identical to the golden set's (without the `R` lines, which the golden run did not write), and the state trace's Rust twin identical to
  the C++'s. The wider list (saves, config files, console, conversations, the editor) is asked of the game agent.
