# gl_backend: round 11 notes (2026-12-19)

Module `gl_backend` of round 11 (`round11-plan.md`, lane 1): the OpenGL back end (`vsdk/gr_opengl.cpp`, Sum.exe
0x54d5c0-0x550658) in Rust.

Claims are tagged **Observed** (run or read), **Inferred** (concluded, not run) or **Unknown**.

Files: `src/rust/pathfinding/src/gl_backend.rs` (the Rust), `src/decomp/modern/rust_gl_backend.cpp` (the glue),
`src/decomp/include/engine/rust/gl_backend_rust.h` (layout asserts, declarations, the renames), one block and one settle
site in the unit, `tools/rust-gl_backend-difftest.mjs` with `src/rust/pathfinding/src/gl_backend/difftest.cpp` and
`difftest_root.rs`.

## Times (Observed, from the clock, 2026-12-19)

| Step | Time |
|---|---|
| Start (prep e0fe820c fast-forwarded) | 15:47 |
| The recorder request to the helper / the helper's interface | 15:49 / 15:54 |
| End of the pre-port check (the four functions read) | 15:55 |
| The Rust written, first cargo build | 16:03 |
| Header, glue, difftest written; first difftest run, 0 differences | 16:13 |
| The recorder merged (2a1971fd) | 16:19 |
| End | 17:30 |

Code lines (neither blank, nor a `//` comment, nor a preprocessor line): the unit 1,312, the Rust 1,302 with its tests,
the glue 609.

## Pre-port check (rust-port.md "Before porting a module")

**Step 1 (Observed).** 54 compiled functions in `src/decomp/vc6-matches.txt` (the initialiser included): 50 match, four
differ: `gl_build_mipmaps` 0x54e0e0, `gr_opengl_set_mode` 0x54efe0, `gr_opengl_bitmap` 0x54fa30,
`gr_opengl_read_backbuffer` 0x5502c0. No `unsure`.

**Step 2, read against the disassembly (Observed).** All four, instruction by instruction: the same behaviour.
- `gl_build_mipmaps`: the level sizes, the three filters' source offsets (565: `p0 = s[0]`, `s[1]`, `s[pw]`, `s[pw + 1]`, the
  source moving 4 bytes a texel and never past the second row: the known defect), the halving and the clamp to 1.
- `gr_opengl_set_mode`: the order of the calls, the five jump tables (texture 4 goes with 1, 3 with 2), the fog's `0..=2` test.
- `gr_opengl_bitmap`: the operand order of the four coordinates (`n * scale / size`, the size from `fild`), the corner
  sums in int, the corners' order, the second `set_bitmap` before the draw.
- `gr_opengl_read_backbuffer`: `max_h - y - h`, the row step, both alphas 0xff, the three swaps.

No behavioural error, so no C++ fix.

**Open, not changed (Observed).** `gr_opengl_set_fog` multiplies the colour by the float 1/255 (0x57f030); clang folds
`1.0f / 255.0f` in double. The last bit of 126 of 256 values (`const-fold.md`, group 3: left by the owner's rule). The
Rust folds as the C++ does, so both builds agree.

**Step 3, undefined behaviour (Observed in the code):**

| Site | What the original does | The Rust builds |
|---|---|---|
| `gr_opengl_tmapper`, the texture coordinates of a vertex without flag 1 | never written; OpenGL reads them if a texture is on | **settle site**: (0, 0, 0, 1), in the C++ under `RUST_GL_BACKEND \|\| SETTLE_UNINIT` |
| `gr_opengl_tmapper`, more than 30 vertices | writes past its stack arrays | room for 64, the rest left out; counted ("over 30 vertices") |
| `gr_opengl_create_texture`, a format no converter handles (8-bit paletted, 88) | uploads the conversion buffer as it is | the same memory; counted ("levels without a converter") |
| `gr_opengl_create_texture`, a filter for 565 / 888 / 8888 only | for the other formats the levels after the stored ones are converted from the conversion buffer's own contents, source and destination overlapping | the same reads and writes in the same order, by raw pointers |
| an RGB upload of odd width at alignment 2 | OpenGL reads each row at an even stride, the converter writes them tight: the rows of such a level are shifted, and the last ones read what lay after it | the same memory |
| `gr_opengl_texture_init` | `u_scale`, `v_scale` and `dirty` of a new slot are never written; the first `tcache_set` uploads (bitmap -1), which writes all three | the same |
| `gr_opengl_create_texture`, a bitmap of size 0 | returns without restoring the memory pool | the same; check mode compares the pool |

**Step 4, dual calls:** requested for `gr_opengl_set_mode` (R11\dual\requests.md). Struck for the other three: the mipmaps
and the pixels read back are heap memory, which the checker does not compare; `gr_opengl_bitmap`'s output goes to OpenGL.

**Scope (Observed: callers by a search of src/decomp and src/rust).** Not ported, no caller in the source:
`gl_convert_888_to_rgba8888_scaled` 0x54d630, `gl_convert_1555_to_rgba8888_scaled` 0x54dc20, `gr_opengl_get_texture_scale`
0x54ed50, `gr_opengl_set_flag_5ad7e8` 0x54ef90, `gr_opengl_set_flag_2f13318` 0x54efa0, `gr_opengl_set_scale_2f13360`
0x54fe20, `gr_opengl_invalidate_mode` 0x5503b0, `gr_opengl_setup_view` 0x550500, `gl_set_vertex_arrays` 0x5505d0.
`reach-r6.md` gives the same reason to `gr_opengl_set_antialias`; that does not hold: `gr_set_antialias` calls it (through
`modern/vk_dispatch.cpp`), so it is ported. `gr_opengl_apply_tint` ("code not measured") has callers in the unit.

**What selects the packed-pixel converters (Observed in the code):** `gl_packed_pixels_supported` and the registry value
`PackedPixels` (default 1). The first is set by `gr_opengl_init` when the driver's version string contains "1.2" or its
extensions "GL_APPLE_packed_pixel"; it reads 0 in the running 64-bit build (docs/future/vulkan-renderer.md). So no player
on a current driver reaches them (Inferred); the writer's `writer-tex-formats` pokes the flag.
No code in the source makes a bitmap of format 2 (8-bit alpha); whether a game picture has it is **Unknown** here.

## How it is built

- **The data stays the C++'s.** The Rust declares the unit's globals `extern`, with mirrors of `gr__Screen` (the fields it
  uses), `gr_vertex` and `gl_tcache_entry`, asserted in both languages. `gr::Mode` is its 32 bits.
- **OpenGL** through `gl_shim_*` (`modern/gl_shims.cpp`) only.
- **The unit:** a block after its last include renames the 44 functions to `cpp_*`, definitions and calls alike. So the C++
  reference never calls the Rust, and there is no window per function.
- **Memory:** `operator new` / `delete` through the glue, the same sizes in the same order (two blocks at start).
  `gr_opengl_create_texture` sets no pool around the bitmap lock, as the C++.
- **Window and context calls** (`GetDC`, `wgl*`, the pixel format) stay C++: `gl_backend_cb_attach_window` holds that part of
  `gr_opengl_init_context`, `gr_opengl_set_pixel_format` is untouched.
- **Hot functions:** `tcache_set`, `set_mode`, `page_in` and `set_bitmap` have their early return inline and the rest in
  functions of their own; they count only past it (a bind, a change), so their counters are not calls.

## Check mode

The C++ first, recorded by the helper's recorder (`gl_shim_rec_begin`); the snapshot put back; the Rust replayed against the
record. Then results, the snapshot, the memory pool and the calls are compared, and the C++'s state is written back.
- **The bitmap lock** (reads files, allocates) is recorded by the glue. The C++'s unlock waits until the Rust is done, so the
  Rust reads the C++'s pixels and no file is read twice. A bitmap locked again after its unlock inside one call cannot be
  replayed: counted ("locked twice"), not compared.
- **The swap** in `gr_opengl_flip` is recorded the same way.
- **The conversion buffer** is put back before the Rust runs, as far as the upload can read or write it.
- The converters and the mipmap builder compare the bytes they write. The Vulkan texture cache calls them, so they are compared
  under Vulkan too.
- Sampled: one outermost call in 61 of `tcache_set`, `set_mode`, `page_in`, `set_bitmap`, `get_current_mode` and `set_color`, one in
  7 of `tmapper`; every call that uploads a texture is compared.
- A call while another module records or replays (`gl_shim_mode() != 0`) runs the C++ alone ("foreign").
- Trace-only: `gr_opengl_init_context`, `gr_opengl_init`, `gr_opengl_close`, `gr_opengl_tcache_close`, `gr_opengl_texture_init`,
  `gl_init_multitexture` (once a run, with the context).

## The function ledger

Class (a): reached by a scenario (reach-r6.md, Observed on the C++ build). Class (b): the difftest with a mutant caught. All 44
have a mutant.

| Functions | State | Class |
|---|---|---|
| `gl_convert_565_to_rgb888`, `_888_to_rgb888`, `_4444_to_rgba8888`, `_1555_to_rgba8888`, `_8888_to_rgba8888`, `gl_build_mipmaps`, `gr_opengl_delete_texture`, `_tcache_flush`, `_tcache_frame`, `_create_texture`, `_tcache_set`, `_mark_texture_dirty`, `_tcache_free`, `_set_mode`, `_page_in`, `_set_bitmap`, `_flip`, `_clear`, `_zbuffer_clear`, `_set_viewport`, `_bitmap`, `_set_color`, `_line`, `_line_3d`, `_tmapper`, `_read_backbuffer`, `_set_fog`, `gl_setup_multitexture_state`, `gl_extension_supported` | ported, check mode (the last two run inside trace-only callers) | (a), (b) |
| `gr_opengl_tcache_close`, `_texture_init`, `_init_context`, `_init`, `_close`, `gl_init_multitexture` | ported, trace-only | (a), (b) |
| `gl_convert_4444_to_rgba4444`, `_1555_to_rgba5551`, `_888_to_rgba5551`, `_8888_to_rgba4444` | ported, check mode | (b); (a) with `writer-tex-formats` |
| `gr_opengl_apply_tint` | ported, check mode | (b) only. Correction (2026-12-19): `writer-tint-palace` does not reach it (the game agent's coverage run); no scenario does |
| `gl_convert_a8_to_rgba8888`, `gr_opengl_set_antialias`, `gr_opengl_get_current_mode`, `clamp_ubyte` | ported, check mode | (b): no scenario known. The Rust reads the mode itself and needs no clamp (it ran on a byte already cut, and never changed it), so these two exports have no caller in a `--rust` run |
| `gr_opengl_set_pixel_format`; the initialiser 0x54efb0 / 0x54efc0 | left in C++: Windows calls only; compiler-generated | |
| the nine of "Scope" | not ported: no caller | |

## Traps

- `t[1] = t[3] * (v_scale * v)` keeps its brackets: another grouping moves the last bit (the mutant that rounds the inner product is caught).
- `gr_opengl_apply_tint` cuts to a byte through x86's int conversion: a product over 255 wraps, a negative one too.
- The converters' destination can be an odd address (after an 888 chain): every 16-bit and 32-bit access is unaligned.
- `levels == 0` is neither "one level" nor "more than one": it goes down to 1x1 reading past the locked pixels. Kept, and in the
  difftest's inputs.

## Check results (Observed, 2026-12-19)

- `cargo test --release`: 249 passed (5 of this module).
- Difftest: 440,000 cases, seed 1, 10,000 of each function: **0 differences** (20,269 packed levels, 4,468 levels without a
  converter). Not varied there: more than 30 vertices, textures over 64 texels a side.
- Mutants: **44 of 44 caught**. `clamp_ubyte`'s first one was caught by one case only; its replacement by 334 of 1,000.
- Strict sweep `--only gr_opengl`: 50 match, 4 differ, **0 lost**.
- `--rust` link (x64 experimental): unresolved 0, multiply defined 0. It was made at dd69ca46 with 2a1971fd merged; only
  check-mode code, the difftest and notes changed after it.
- Check mode out of the game (`--check`, the glue and the real recorder): 0 differences in 168,011 and 168,039 compared calls (seeds 1 and 7); planted faults 1 and 2 are reported (2,946 and 17,552 differences).
- Game runs: none by this lane; asked for in R11\game\requests.md.

What `--check` found in the glue, not in the Rust (all fixed): the mipmap bound ignored that the 565 filter rounds an odd side
up; a direct `create_texture` did not put the conversion buffer back; suspending the recorder around the bitmap lock handed
the C++'s array pointers to the replay. Each showed as a difference where the direct comparison had none.

## What the lead must run

- `node tools/rust-gl_backend-difftest.mjs`, `--mutate all` and `--check`, through the lock.
- The acceptance asked for in R11\game\requests.md: settled against `--rust` on the state trace, `GrTrace`, `GlTrace`, `PixTrace`
  and captures; `--rust-check` without a `rust gl_backend: ... differs` line; the two planted faults
  (`[Debug] RustGlBackendFault=1`: blend 3 drawn as additive; `=2`: one bit of the last texel of each texture's last level).
- The speed of `--rust` (the hottest functions of the engine are here).

## Open

- `GlTrace` starts at the first epoch (a save load), so it does not show the calls of the start (`gr_opengl_init_context` and the
  multitexture set-up). The difftest compares them with stand-ins; in the game only the picture can show an error there.
- Check mode writes the C++'s state back after every compared call: the check build plays as the C++ does.
