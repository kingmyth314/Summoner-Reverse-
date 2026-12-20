# object_life (Rust port round 12, 2026-12-20)

The lane "object_life" of `R12\lanes12.md` (89 rows, 86 functions after the duplicates): the spell cast
(`spell_cast_execute`, `spell_spawn_creature`), the objects' constructors, destructors and virtual deinits, Character's
animation members, the summon around a cutscene, the quaternion and matrix constructors, the screenshot and the small rest,
from 35 units. **81 functions ported**, 5 not (below).

Files: `src/rust/pathfinding/src/object_life.rs` (counters, layouts) and `object_life/{maths,spell,objs,small,ctors}.rs`;
the glue `src/decomp/modern/rust_object_life.cpp`; the headers `src/decomp/include/engine/rust/object_life_rust.h` (layout
asserts, reference classes of the members, `cpp_` / `rs_` declarations) and `object_life_ref.h` (the reference classes of
the constructors and destructors, declared by macro in each unit and in the glue); the rename windows in 35 units; the
difftest `tools/rust-object_life-difftest.mjs` with `object_life/{difftest.cpp,difftest_root.rs}`; the retire row
`object_life` in `tools/link-build.mjs`.

## Times (from `date`)

| Step | Time |
|---|---|
| Start (step 0: fast-forward to 7f28d2f8; Sum.exe, hybrid-addrs.txt, third_party/jpeg6b copied) | 15:22 |
| Pre-port check done (no C++ error) and the first Rust built (cargo) | 15:37 |
| Spell cast, deinits, Character, summon, quaternion, small rest: glue and windows compile | 15:47 |
| Difftest of those 18: 0 differences after three difftest fixes (16:18) | 16:18 |
| Constructors and destructors (58), gr_screenshot: Rust, glue, windows compile | 16:25 |
| (the rest: see "Check results") | |

## Pre-port check (rust-port.md, "Before porting a module")

1. **Open functions (Observed, 2026-12-20, the tags and `vc6-matches.txt`).** Of the lane's functions only two do not
   byte-match, both tagged `likely`: `spell_cast_execute` 0x47c5d0 (the EH frame of `where`, D5508) and `gr_screenshot`
   0x5061f0. Three more are `likely` but byte-match or are folded: `ai_state::~ai_state`, `conversation_slot::~conversation_slot`,
   `fx_summon_hook` (empty functions folded into `empty_function` 0x4f13e0). Everything else is `exact` and byte-matches.
2. **Read against the disassembly (Observed).**
   - `gr_screenshot` (`tools/asm.mjs fn 0x5061f0`): the format switch (3 / 6 / 7 = 565 / 888 / 8888, `sub eax,3; je; sub eax,3;
     je; dec eax; je`), the endless `VSDK_ERROR` loop (0x506281 `jmp 0x50626a`), the TGA header bytes in order, the row loop
     from h-1 down with `tga_rle_encode_row(rle, buf + y*pitch, 3, bpp, pitch)`, the `rle == NULL` exit through `delete[] buf`,
     the File's close / `delete[] rle` / destructor order, and the three JPEG cases (565: `mov bl,ch; and bl,0xf8`, `shr 3; and
     0xfc`, `shl cl,3`, the row step `pitch / 2` as a signed `cdq; sub; sar`) all agree with the C++. No difference.
   - `spell_cast_execute`: read in round 4 (D27207, D27209; src/rust/notes/spells.md); its C++ is unchanged since. Not re-read.
   - The quaternion constructors 0x522610 / 0x522790 (exact, byte matches): the original keeps `trace` and `s` on the x87
     stack (no store: `fst [esp+8]` stores only `uvec.y + fvec.z`, used by case 0), where the 64-bit build stores both as
     floats (`trace` a float local; `s = (float)sqrt(...)` rounded at the cast). That is the 64-bit build's last-bit class,
     which the owner keeps (brief); the Rust ports the 64-bit build's form (each full expression in double, rounded at the
     float locals). **No C++ fix.**
3. **Undefined behaviour of the original, settled (both sides, `#if defined(RUST_OBJECT_LIFE) || defined(SETTLE_UNINIT)`,
   all three in `spell_cast_execute`, game/spells.cpp):**
   - the multiplayer request `req`: the fields it leaves unwritten (the position words outside spells 0x1d / 0x1f, the padding)
     are zero (`memset`); `mp_spell_cast_sync` sends the request (multiplayer only);
   - `where`: zero first; read unwritten only with no caster, no living target and a zero target point (no caller does that:
     Inferred, the K300 start sets it otherwise);
   - `created[4]` of the creature spells 0x1c / 0x4f / 0x64: NULL first; `spell_spawn_creature` leaves it unwritten when it
     lists no friend (then both crash on `created[i]->handle`; the caster is its own friend in play, Inferred).
   Others noted, not changed: the summon stash's C317 (FIXED_BUILD) is ported as compiled; `charinfo_create_character_instance`'s
   multiplayer texture loop is reached through one shim (`object_life_cb_reload_slot_textures`, multiplayer only).
4. **Step 4 (dual calls): requested** in `R12\dual\requests.md`: `0x47c5d0 v` (saves 04, 09, 19) and `0x47bd30 v` (save 19,
   alone). Struck: `gr_screenshot` (back buffer and a file: nothing the checker can copy) and the rest (byte matches, or
   constructors / destructors, which the checker must not list).

## Function ledger

Mode: C = compared in `--rust-check` (snapshot or restore, Rust, C++, compare); T = trace-only (the C++ alone in
`--rust-check`); R = the Rust in both builds (constructors and destructors that allocate, free or reach the world, every
destructor, the abstract classes' constructors: helper_a's rule, a destructor cannot run twice). Coverage (rust-port.md):
(a) reached in a scenario (cpp-left.md "runs", to be confirmed by the game agent's runs), (b) the difftest with its mutant
caught, (c) unverified. Function rows of `lanes12.md` that are the same function twice are one row here.

(The table and the counts are filled in from the final runs below.)

## Not ported (5), with the reason (confirmed by reading the callers)

- `camera_sequence::camera_sequence(int)` 0x493f20, `cutscene_camera_sequence::cutscene_camera_sequence()` 0x493f80: no default
  constructor in camera_sequence, so their reference class needs a header edit (helper_a's device notes, "no default
  constructor"); asked of the lead (`R12\lead\requests.md`). 4 instructions each.
- `vector3::cross` (lanes12: game_spells): the header inline of `vsdk/math/vector.h`; clang emits it as a linkonce copy wherever
  it is not inlined, so no unit owns a definition to window. Its 64-bit semantics are in the Rust of its callers here.
- `TextBuffer_printf`: helper_a's (device 3), per the brief.
- `ca_character::ca_character` / `~ca_character` are ported (they are out of line in vsdk/character.cpp in this build).

## Traps (Observed)

- **The constructors' reference classes need a default constructor of the base**, and an abstract base cannot be built at all:
  `dialogue_box_base` and `ui_element` have pure virtual functions, so their constructors run the Rust in both builds and the
  difftest cannot run their C++ (class (a) only).
- **A destructor's `return` still destroys the members and bases**, so a destructor cannot be compared in game (the reference
  would destroy them a second time): every destructor runs the Rust in both builds; the difftest compares the bodies.
- **The glue's renamed public functions must include read-only data**: the glue defines `obj::deinit`, the key function of
  obj, so obj's vtable is emitted there; the difftest's `llvm-objcopy` renames `R` symbols too.
- **The difftest's public names of the module's own functions** must forward to the C++ bodies (the C++ bodies call them by
  their public names): `spell_spawn_creature`, `obj::deinit`, `Character::anim_lod_skip`, `charinfo_create_character_instance`,
  the matrix constructors. Without them the generated stubs answered (0 differences turned into 1,221-10,032).
- **`operator new` in the difftest** is a bump arena reset with the world: the instance pointer `summon_restore_after_cutscene`
  stores differed between the two sides otherwise.
- `VSDK_ERROR` is `for (;;) DebugError(...)`: the Rust loops on the shim the same way (skeleton, screenshot).
- The skeleton's pointers are `__ptr32 __uptr` (zero-extended reads, truncated stores); the difftest's skeletons live below
  4 GB (`VirtualAlloc` at 0x20000000).
- `len_sq() > 225.0f` (process_anim): clang compares the double sum with the midpoint above 225.0f (the ls_wolong fold); the
  rounding to float and the float compare in the Rust give the same answer (the fold is exact).
