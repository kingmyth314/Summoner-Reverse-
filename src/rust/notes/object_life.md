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
| Camera sequence constructors, snd_file_exists (the lead's allowance, 16:50) | 16:55 |
| Strict sweep of the 35 units: 0 lost | 16:58 |
| Main 3f8141d0 merged (helper_a's devices 1-4); `cargo test --release` 268 passed | 17:05 |
| `--rust` and `--retire object_life` link builds: unresolved 0, multiply defined 0 | 17:12 |
| Difftest 0 differences (78 rows); 60 of 60 mutants caught | 18:00 |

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

| Function(s) | Address | Mode | Coverage |
|---|---|---|---|
| spell_cast_execute | 0x47c5d0 | T | (a) runs; (b) |
| spell_spawn_creature | 0x47bd30 | C (living order, out, rand; list rebuilt) | (a) runs; (b) |
| quaternion(const matrix &) | 0x522610 | C | (a); (b) |
| quaternion(const matrix *) | 0x522790 | C | (a); (b) |
| Character::process_anim | 0x46adf0 | T | (a); (b) |
| Character::fill_locomotion_anims | 0x46af70 | C | (a); (b) |
| Character::anim_lod_skip | 0x46ad10 | C | (a); (b) |
| obj::deinit | 0x469e10 | T | (a); (b) |
| item_obj::deinit | 0x46a710 | T | (a); (b) |
| container::deinit | 0x46a920 | T | (a); (b) |
| effect_object::deinit | 0x489dc0 | T | (a); (b) |
| summon_stash_for_cutscene | 0x448000 | T | (a); (b) |
| summon_restore_after_cutscene | 0x448500 | T | (a); (b) |
| charinfo_create_character_instance | 0x448de0 | T | (a); (b) |
| cutscene_camera_sequence::get_pos / get_orient | 0x4943d0 / 0x4943e0 | C | (a); (b) |
| operator*(float, vector3) | 0x468a90 | C | (a); (b) |
| Color::Color | 0x5067f0 | C | (a); (b) |
| empty_function, fx_summon_hook | 0x4f13e0 / folded | C | (a) empty_function; fx_summon_hook (c): never reached, an empty body (no mutant possible) |
| gr_screenshot | 0x5061f0 | T | (a) writer-shot-jpeg (6 calls); (b) |
| snd_file_exists | 0x5219a0 | T | (a); (b) |
| camera_sequence(int) | 0x493f20 | R (abstract class) | (a); no difftest (abstract) |
| cutscene_camera_sequence() | 0x493f80 | C | (a); empty body |
| constructors that only write their object (27): ai_state, conversation_controller, conversation_slot, cutscene_entry, cutscene, decal_record, dialogue_box, dialogue_topic_list, effect_object, lobj, projector_record, shadow_record, tentacle_slot, ca_character, character_instance(), vim, ui_container, ui_checkbox, ui_gadget, ui_state_bitmap, gr_light_desc, ui_inputbox, ui_button, ui_slider_base, ui_static, ui_window, item_obj, container, obj() |  | C | (a) (runs, cpp-left.md); (b) for every one with a body (mutant caught); the empty ones (ai_state, dialogue_box, dialogue_topic_list, tentacle_slot, ca_character, vim, ui_gadget) have no mutant |
| constructors that allocate or reach the world (8): living_combat, conversation, s3d_geom_block, character_instance(ca), skeleton(5 args), spline(n, pts), obj(int), the matrix and matrix43 constructors (5; hot) |  | R | (a); (b) |
| abstract classes' constructors: dialogue_box_base(), ui_element() |  | R | (a) only (the reference cannot be built) |
| destructors (19): ai_state, conversation_slot, cutscene, cutscene_camera_sequence, camera_sequence, dialogue_box_base, effect_object, ca_character, character_instance, skeleton, ui_gadget, ui_state_bitmap, ui_element, ui_tooltip, ui_window, item_obj, container |  | R | (a) where cpp-left says runs; never reached: item_obj, cutscene_camera_sequence, camera_sequence, skeleton (b) for skeleton; the empty ones (c) no mutant possible |

Counts: **84 functions ported** (22 named rows above plus 62 constructors and destructors); in `--rust-check` 41 compared
(C), 11 trace-only (T), 32 the Rust in both builds (R). 2 not ported and 2 helper_a's (below). Coverage: (a) 76 (cpp-left.md "runs" and
writer-shot-jpeg, to be confirmed by the game agent's runs of the `--rust` build); (b) every function the difftest can
call, with a mutant for each non-empty body; (c) the empty bodies never reached (fx_summon_hook, ~item_obj,
~cutscene_camera_sequence, ~camera_sequence: nothing to mutate, run only at exit).

## Not ported (2 in the lane) and helper_a's (2)

- `vector3::cross` (lanes12: game_spells): the header inline of `vsdk/math/vector.h`; clang emits it as a linkonce copy wherever
  it is not inlined, so no unit owns a definition to window. Its 64-bit semantics are in the Rust of its callers here (the lead
  accepted, 2026-12-20).
- `TextBuffer_printf`: helper_a's (device 3), per the brief.
- The two camera sequence constructors were first left C++ (no default constructor in camera_sequence); with the lead's
  allowance (2026-12-20) `engine/camera/camera_sequence.h` has, under `RUST_OBJECT_LIFE`, a protected empty default
  constructor (layout unchanged, a static_assert), and both are ported. cutscene_camera_sequence's mem-initialiser names
  camera_sequence, an indirect base of the reference class: the window maps it to the direct base through a typedef.

## Check results (Observed, 2026-12-20)

| Test | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding, after merging main 3f8141d0) | 268 passed |
| Difftest, seeds 1 and 7 (20,000 cases per function, 2,001 per constructor / destructor) | 0 differences in all 78 rows (seed 7 before the answer fix, seed 1 after it) |
| Mutants (`--mutate all`, 60 one-line changes in the C++ bodies, 4,000 cases each; 401 for a constructor) | **60 of 60 caught** (5 to 4,000 differences each) |
| Strict sweep (`VC6_STRICT=1 --only` the 35 units) | 1,155 match, 62 differ (as before), 0 lost |
| `--rust` link build (bebf026e) | unresolved 0, multiply defined 0, .addr written (8,726 symbols) |
| `--retire object_life` link build | unresolved 0, multiply defined 0; `llvm-nm`: none of the module's `cpp_*` / `*_ol_cpp` symbols (197 in the `--rust` exe) |
| `--rust-check` | compiled (glue and units); not linked by me (one `--rust` build per porter); the game agent builds it |

The difftest rows that "changed the world" in few cases are listed with that count (spell_cast_execute 775 of 20,000: most
casts only call mocks, which the log compares; gr_screenshot and snd_file_exists write only through the logged mocks).

## What the lead must run

- `node tools/rust-object_life-difftest.mjs` and `--mutate all` (through the build lock; about 25 minutes with the mutants).
- The full sweep and check.mjs at the merge; the 35 units' strict sweep passed here.
- The game agent's acceptance (`R12\game\requests.md`, "object_life"): writer-shot-jpeg (files compared), the spell scenarios, a boss
  cast, a cutscene, the 48-level run; settled vs `--rust` and `--rust-check` (`rust object_life:` lines, `differs`).
- The dual calls of step 4 (`R12\dual\requests.md`).
- Merge note: the RETIRE row `object_life` is appended after main's `allocators` row (the merge of 3f8141d0 had a one-line conflict
  there); `engine/camera/camera_sequence.h` has the protected constructor under `RUST_OBJECT_LIFE` (the lead's allowance).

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
- **The difftest's mock answers came from the low bits of an FNV hash**, which never see the case's seed (a product carries low
  bits upward only): the first mock call of a case answered the same in every case, so summon_stash never took its emerge
  path and its mutant was missed. The answers use the high bits since.
- **A polymorphic reference destructor must be called non-virtually** (`p->X_ol_cpp::~X_ol_cpp()`): the difftest's 0xAA buffer
  has no vtable.
- **The 5-argument skeleton constructor's reference** first runs skeleton::skeleton() (not ported: a memset of the object); in
  the game the public constructor does not, so the difftest starts both sides from a zeroed buffer.
- `VSDK_ERROR` is `for (;;) DebugError(...)`: the Rust loops on the shim the same way (skeleton, screenshot).
- The skeleton's pointers are `__ptr32 __uptr` (zero-extended reads, truncated stores); the difftest's skeletons live below
  4 GB (`VirtualAlloc` at 0x20000000).
- `len_sq() > 225.0f` (process_anim): clang compares the double sum with the midpoint above 225.0f (the ls_wolong fold); the
  rounding to float and the float compare in the Rust give the same answer (the fold is exact).
