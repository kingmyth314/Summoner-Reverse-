# The shims' C names in stage 2 (round 14, step 0 item 6; helper_a, 2026-12-22)

Plan: [round14-plan.md](round14-plan.md), step 0 item 6. The question: in stage 2 the OpenGL and DirectSound shims move into
Rust, but the C++ reference units (`vsdk/gr_opengl.cpp`, `game/levelrender.cpp`, the sound units) and the Rust ports of
them call the shims by their C names (`gl_shim_glBegin`, `ds_shim_dsb_play` ...), and `[Debug] RustHost` picks the side at
run time, so both shims must be in the exe at once.

## The rule

1. **The public C name belongs to the Rust.** The Rust shim is `#[no_mangle] pub unsafe extern "C" fn gl_shim_glBegin(...)`
   (`extern "system"` where the C++ is `__stdcall`: the same on x64). Every caller, C++ or Rust, keeps calling that name;
   no caller changes. The Rust modules that already declare the shim in an `extern "C"` block keep the declaration: it
   resolves to the crate's own definition at the link.
2. **The C++ shim becomes `cpp_<name>`** under the lane's stage 2 define, and stays whole as the reference (owner,
   2026-12-17). In `gl_shims.cpp` the X-macro `GL_SHIM_DEFINE` defines `cpp_gl_shim_##name` instead of `gl_shim_##name`
   under the define (one line); in `ds_shims.cpp` each `extern "C"` definition gets the prefix through a name macro
   (`DS_NAME(ds_shim_dsb_play)`), and the declarations in `ds_shims.h` / `gl_shims.h` stay as they are (the public names).
3. **The Rust shim picks the side:** `if glue::rust_host() == 0 { cpp_gl_shim_glBegin(mode) } else { /* Rust */ }`. So
   under `RustHost=0` one exe runs the C++ host through the Rust symbol (one extra jump), and the census counts the C++
   behind `cpp_*` as reference (`tools/cpp-census.mjs --rest`, the rule of 2026-12-22).
4. **Tables of function pointers name the public symbol.** `ds_shims.cpp` builds the proxies' vtables from the shim names
   (`F(ds_shim_dsb_play)`, line 1140 on 2026-12-22). Under rule 2's name macro those entries would become the `cpp_*`
   functions and bypass the switch. Stage 2's ds lane gives the proxies Rust vtables (the proxies are Rust); until
   then a C++ table must spell the public name (the macro is applied only at the definitions).
5. **The rehearsal (`--retire`)**: without the C++ host there is no `cpp_*`; the Rust then calls its own body only
   (a cargo feature of the retire row, as `retired_ls_common` in round 12), so the exe links with `unresolved 0`.
6. **The check-mode recorders** (`gl_shim_rec_*`, `ds_shim_rec_*`, `gls_*`) stay C++ until the switch (plan step 0 item
   7): they keep their names and are not renamed.

## The proof (a throw-away branch, no game run)

Branch `r14-helper-a-cnames-pilot` (commit eefebf75, on be023c5f; not to be merged), `--define RUST_HOST_CNAMES_PILOT` with
`--rust` (cargo feature `host_cnames_pilot`, module `host_cnames_pilot.rs`). Two shims of each file: `gl_shim_glBegin`,
`gl_shim_glEnable` (`gl_shims.cpp`: two object-like macros before `GL_SHIM_DEFINE`; the pasted name is rescanned, so the
X-macro defines `cpp_gl_shim_glBegin`), `ds_shim_DirectSoundCreate` (`__stdcall`), `ds_shim_dsb_play` (a vtable slot)
(`ds_shims.cpp`: the macro around the definition only, `#undef` after it). The Rust defines the four public names; each
calls `glue::rust_host()` and forwards to the `cpp_*` (no Rust body yet). **Observed 2026-12-22:**
- the link: `unresolved 0; multiply defined 0` (409 units compiled);
- `llvm-nm`: `modern_gl_shims.obj` defines `cpp_gl_shim_glBegin` and `cpp_gl_shim_glEnable` and no public name;
  `modern_ds_shims.obj` defines `cpp_ds_shim_DirectSoundCreate`, `cpp_ds_shim_dsb_play` and has `U ds_shim_dsb_play` (the proxy
  vtable's `F(ds_shim_dsb_play)` takes the public name, rule 4); `vsdk_gr_opengl.obj` has `U gl_shim_glBegin`, `U gl_shim_glEnable`;
- the map: the four public names are in the Rust object (`pathfinding-...rcgu.o`), the `cpp_*` in the C++ objects;
- the exe's `gl_shim_glBegin` (llvm-objdump): `call modern_rust_host`, one counter add, `jmp cpp_gl_shim_glBegin`: one call and
  a tail jump on top of the C++ shim. The Rust callers (`ds_layer.rs`'s `extern "C"` block names `ds_shim_dsb_play`) resolve
  to the Rust definition without a change.

Not shown by the pilot (Inferred): the run-time behaviour (no game run, as the brief asked), the `--retire` form (rule 5).

## Stage 2: the parts and their rows (helper, 2026-12-22)

`tools/rust-build.mjs` `HOST_PARTS`; each lane asked for its row in `R14\helper\requests.md` (Observed: the rows as built on
2026-12-22, helper commits 98ab1ea8 and 9e96e175).

| Part (lane) | C++ define | cargo feature | `--retire` row | retire feature | glue |
|---|---|---|---|---|---|
| ds (ds2) | `RUST_HOST_DS` | `host_ds` (with `ds_trace`) | `host_ds` | `retired_host_ds` | in `modern/ds_shims.cpp` |
| gl (gl2) | `RUST_HOST_GL` | `host_gl` (with `gl_trace`) | `host_gl` | `retired_host_gl` | in `modern/gl_shims.cpp`, `vsdk/gr_opengl.cpp` |
| display | `RUST_HOST_DISPLAY` | `host_display` | `host_display` | `retired_host_display` | `modern/rust_host_display.cpp` |
| keys | `RUST_HOST_KEYS` | `host_keys` | `host_keys` | `retired_host_keys` | `modern/rust_host_keys.cpp` |
| movies | `RUST_HOST_MOVIES` | `host_movies` | `host_movies` | `retired_host_movies` | `modern/rust_movies.cpp` |
| vk device (vk_a) | `RUST_HOST_VK_DEVICE` | `host_vk_device` (with `host_vulkan`) | `host_vk_device` | `retired_host_vk_device` | `modern/rust_host_vk_device.cpp` |
| vk draw (vk_b) | `RUST_HOST_VK_DRAW` | `host_vk_draw` (with `host_vulkan`) | `host_vk_draw` | `retired_host_vk_draw` | `modern/rust_host_vk_draw.cpp` |
| features | `RUST_HOST_FEATURES` | `host_features` | `host_features` | none (the glue's `cpp_*` table is NULL when retired) | `modern/rust_features.cpp` |
| jpeg | `RUST_HOST_JPEG` | `host_jpeg` | `host_jpeg` (links no libjpeg object) | `retired_host_jpeg` | `modern/rust_host_jpeg.cpp` |

The two Vulkan parts exist only in builds with the Vulkan SDK (as `MODERN_VULKAN`). A VC6 unit (`vsdk/gr_opengl.cpp`,
`vsdk/unnamed_movie_0x5172f0.cpp`) renames its function only under the x64-only define, so the shipped bytes stay (the strict sweep).
