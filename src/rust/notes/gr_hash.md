# gr_hash: the renderer call hash (round 6 pilot, 2026-12-16)

A check, no porting ([round 6 plan](round6-plan.md), lane "New checks"). Rendering (about 16,500 lines above the back
ends, plus OpenGL and Vulkan) had no check: the state trace sees no pixel. This pilot adds a per-frame hash of every
call the game makes into the renderer back end, behind `[Debug] GrTrace=1` (off by default), and a tool that names
the first frame, kind and call that differ.

Claims are tagged **Observed** (run or read), **Inferred** (concluded, not run) or **Unknown**.

## What was built (2026-12-16)

| File | What |
|---|---|
| `src/decomp/modern/gr_trace.cpp` (new) | the recorder: one `grt_<entry>` function per back-end entry point, the per-frame hash, the file |
| `src/decomp/modern/vk_dispatch.cpp` | one `GRT(...)` line at the top of each entry point it defines (the 25 of `GL_REDIRECT_ENTRIES`, the two init calls, the level draw list, the character mesh), under `FIXED_BUILD` |
| `src/decomp/experimental/exp_hooks.cpp` | one call line in `exp_frame_end` (64-bit `MODERN_BUILD` only): `modern_gr_trace_frame()` |
| `tools/gr-trace-diff.mjs` (new) | `node tools/gr-trace-diff.mjs A B [--all] [--common]` |

### Where the calls are taken, and why there (Observed in the code, 2026-12-16)

`vsdk/gr.cpp` has no function-pointer table: it selects the back end with a `switch (gr_screen.mode)` at each of
about 45 sites. In the 64-bit build the OpenGL back end's entry points are renamed `<name>_gl`
(`include/modern/gl_redirect.h`) and `modern/vk_dispatch.cpp` defines the original names, sending each call to OpenGL
or to Vulkan ([Vulkan renderer](../../../docs/future/vulkan-renderer.md#a-fourth-back-end-in-opengls-slot)). That
file is therefore the one place every call into the back end passes, **for both back ends**, with the game's own
arguments: hashing there is hashing "what the game asks for". It also leaves every VC6-matched unit alone (the pilot
brief said "hooks in `vsdk/gr*.cpp`"; none were needed, and `gr.cpp` is part of the byte match).

The OpenGL level draw list and character mesh renderer call two dispatched entry points themselves
(`gr_opengl_set_mode`, `gr_opengl_tcache_set`); their Vulkan versions call the Vulkan functions directly. A depth
counter therefore records only the outermost call, so the two back ends hash the same.

The 32-bit clang build has no dispatch layer and no trace (Inferred: it is not where the Rust port runs).

### What a call contributes

FNV-1a 64 over: the kind; the value arguments; a bitmap by file name and size, not by handle; floats by their bits.
Never a pointer or a clock. Before a call, the `gr_screen` drawing state it reads (clip and offset, colour, the two
current textures, fog, tint) as a `state` record whenever it changed since the last record. In detail:
- `tmapper` (every 3D polygon and most 2D): per vertex the fields the OpenGL tmapper reads, conditionally as it reads
  them (sx, sy, z, flags; u, v, sw with flag 1; r, g, b with flag 4; a with flag 8; u2, v2 in a multitexture mode),
  and the current texture(s). The other fields can be stale stack data and are not hashed.
- `bitmap`, `line`, `line_3d`, `set_bitmap`, `set_mode`, `page_in`, `tcache_*`, `mark_dirty`, `set_fog`, `clear`,
  `flip` ...: their arguments.
- `level` (`levelrender_draw_list_opengl`, the level geometry): the object's name and flags, alpha, the lights
  (position, colour, intensity, range), the view and projection, the mesh's vertices, normals, uvs, vertex
  duplicates, vertex colours, faces (both face arrays) and render groups.
- `mesh` (`gr_opengl_render_character_mesh`): the position, orientation, light description (alpha, tint, hide mask,
  appearance), each drawn sub-mesh's texture by name, vertices, normals, uvs, seam table, bone weights and triangles,
  and with an animation instance its anim, frame, phase, anim time and skin matrices.

### File format

`agent\grtrace.txt` (or `[Debug] GrTraceFile`, relative to the game folder or absolute):
```
# grtrace 1
E <epoch>
F <frame> h <hash> n <calls> | <kind> <count> <hash8> | ...
C <frame> <i> <kind> <hash> <readable arguments>
```
One `F` line per frame from the first epoch on (the same frame numbers as the state trace), with a per-kind count
and sub-hash so the diff can name the kind of call that differs without per-call lines. `C` lines (each call, its
hash and readable arguments) for the frames `GrTraceDumpFrom`..`GrTraceDumpTo`, or for every frame with
`GrTraceCalls=1`. `GrTraceLast=N`, `GrTraceBeforeEpoch=1` as for the screen trace.

## Not covered (Inferred from the code, 2026-12-16)

- **What happens inside the two composite calls.** The level draw list and the character mesh renderer do part of
  the game's own work inside the back end (transform, lighting, skinning). Their inputs are hashed, their output is
  not, because the output is back-end work: a fault in the C++ or Rust body of the character mesh renderer
  (`RUST_CA_MESH`) or in `vk_scene_*.cpp` changes no input and is not caught. The captures stay the check there.
- **Bitmap pixels.** A bitmap the game rewrites (`mark_dirty`) is recorded as a call; its new pixels are not hashed.
- The waving vertices of lobj flag 0x20 (computed inside the level call from the base vertices, which are hashed).
- The light table the mesh renderer selects from (`lights_select_nearest`, inside the call).
