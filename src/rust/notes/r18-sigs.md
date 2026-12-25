# Round 18, "sigs": every extern declaration against the function it reaches (2026-12-25)

The crate's modules call each other through `extern "C"` declarations, so the compiler never compared a call with the function it reaches.
Its lint `clashing_extern_declarations` (1,126 of the crate's 1,164 warnings) compares declarations with each other only: it does not say which
one is wrong, and says nothing when the only declaration is wrong. `tools/extern-check.mjs` compares each declaration with the definition; it
reads the source itself, takes about 4 s and is section 6 of `tools/check.mjs`.

## What was wrong

None of these gives a wrong value in the exe before the change (Observed in the source and in the LLVM IR; which argument register a function
ignores is Inferred from the Windows x64 calling convention).

| What | The caller said | The function is | What it did |
|---|---|---|---|
| 46 calls of network functions (`mp_*`, `multi_*`, `container_*`, `door_find_by_mesh`, `*_mouse_in_panel` ...) | 1 to 4 arguments, a result or none, as in the C++ | stubs of `mp_stub.rs`, all `fn() -> usize` | extra arguments ignored, 0 read as false or 0. Only a network game asks for them. 21 more callers had been written to the stub (arguments left out) |
| `rs_avoidance_rect2d_overlap` | two pointers | two `rect2d` by value | the same machine code: 16-byte structs are passed by address |
| `rs_harness_repro_init` | one argument | none | ignored |
| `rs_tentacle_cb_log` | variable arguments | `(fmt, text)` | the same registers |
| `ui_message_box_callback` | `fn(i32)` (`ui_core.rs`, which calls it) | the static said `fn()` | same size; the C++ is `void (*)(int)` |
| `automap_label_type_colors` | `[u32; 2]`, aligned to 4 | two `Color`, aligned to 1 | only its address is passed on |
| `path_assets_vector2_nearly_equal` | called | defined nowhere | linked only because the optimiser dropped the call: such old path graphs are refused before |
| `skeleton_cb_error_cannot_load` | called | defined nowhere | the same: `character_create_base` never returns null |

The definitions follow the C++ (`src/decomp`). The stubs now take the functions' arguments and give their results, the 21 callers pass the
arguments, the two missing functions exist. Behaviour is unchanged. A build without optimisation did not link before (Inferred, not tried).

Read by eye and right: 50 pointers to a type of another shape (a prefix of a struct, `f32` against `u32` in a copy).

## The harmless ones

1,819 declarations whose types differ from the definition's in pointers, or in an integer's sign, are now `#[inline(always)]` wrappers of the
same name and types that call the real function by its path and cast there, so the compiler checks the call from now on. They were rewritten by a script
from the tool's own parse. The files the other lanes of round 18 were editing are in a commit of their own (54 files, 660 declarations).
No `allow` hides the lint; 81 wrappers have `#[allow(non_snake_case)]`, because they carry the original's names.

`clashing_extern_declarations`: 1,126 before, 89 after (all warnings 1,164 -> 127). Left: the C runtime and Win32 functions that several modules
declare with their own `FILE` or handle type (75; a shared declaration module would end them), and 14 inside macros or in code the unit tests compile
without the definition.

## Evidence

- The tool: 11,146 definitions, 14,300 declarations, 0 real. Six faults planted in a copy (an argument too many, `bool` read as `i32`, `f32` as
  `i32`, two statics, `_chdrive` with an `i64`): six found, none reported in the clean copy.
- A second source: the call shapes in the crate's LLVM IR against the definitions: 12,278 shapes, 16 differ, all calls of functions with variable
  arguments. Before the change 82 differed.
- The exe before and after the wrappers, instruction by instruction: 10,299 of 10,344 functions the same with addresses masked. The other 45: a
  small function of another module is now inlined or merged at the call (17 with another instruction count, most in `editor_windows.rs`, where
  `rs_ui_widgets_cb_is_checked` and `el_set_visible` are inlined), another register, stack offset or order of the same instructions and blocks, or text constants
  that look like addresses.
- 14 scenarios of the golden batch (bosses, spells and summons, two level scripts, a cutscene, a conversation, doors, inventory, skills, save screens,
  sound), every instrument on, the exe before and the exe after: 14 of 14 OK with both.
- `tools/rust-game.mjs --test`: 324 passed. `tools/check.mjs --no-sweep`: 0 errors, 0 warnings.

## Not checked

- Calls through a function pointer made by a cast or a `transmute` (the tables of virtual functions, level scripts and tutorials were read by eye).
- A network game (there is none in the Rust exe), the editor and Vulkan scenarios.
- 46 declarations are used by nobody and defined nowhere; they are counted, not removed.
