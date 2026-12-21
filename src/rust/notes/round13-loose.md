# Round 13, stage 1: the loose ends agent (2026-12-21)

The preparation of the script editor's port (plan item 7) and three open questions of round 12. Plan: `round13-plan.md`.

## 1. The four function slots (Observed, 2026-12-21)

Commit c9e65c88. The lanes and their functions, with the instructions per lane, are in the round folder (`R13\lanes13.md`, written by
`R13\loose\lanes.mjs` and `lanesdoc.mjs`; the windows by `gen13.mjs`; not committed, as round 12's `prep.mjs`).

| Lane | Functions | Instructions | Contents |
|---|---|---|---|
| listbox | 56 | 3,371 | `vsdk/unnamed_listbox_0x52ca60.cpp`: every live member (the 13 that nothing calls are not windowed) |
| editor_files | 54 | 4,950 | what reads or writes files, Save and Load, `remove_nav`, the dialogs that change scripts, the message boxes |
| editor_windows | 42 | 5,683 | `script_editor_create_ui`, the ambient, door, door lock, creature, level item and mode windows, their callbacks, the action lists |
| editor_world | 43 | 4,678 | the frame, input, picking, drawing, placing, deleting, selecting; the helpers only the editor uses (spheres and arrows, ray tests, small widget calls) |
| **together** | **195** | **18,682** | |

The split follows the census's caller lists (`R12\lead\rust12.tsv`): 68 functions are called from another lane, 32 of them only from
`create_ui` (as callbacks it stores); `lanes13.md` lists each with its callers, and the callers outside the editor (main_loop, game_misc,
input_os, ui_widgets, visibility_states, the debug states screen, the vtables).

**The device.** Under `RUST_<LANE>` each function's signature line is renamed: a free function to `cpp_<name>`, a member to
`<class>_<lb|ef|ew|eo>_cpp::cpp_<name>` (reference classes in `include/engine/rust/<lane>_rust.h`), and the four constructors and destructors
of the list box classes to a `cpp_ctor()` / `cpp_dtor()` body. `modern/rust_<lane>.cpp` defines every public name again and forwards it to
the C++ reference, so a lane ports one function at a time by changing one line, and the exe links and plays at every step.
`src/rust/pathfinding/src/editor_shared.rs` declares the 191 windowed functions that are not constructors by their mangled names: the Rust of one
lane calls another lane's function, or stores it as a callback, through the public name (the same address the C++ stores).

- **A trap:** a constructor window written as `#ifdef` / reference signature / `#else` / original signature / `#endif` below the `// 0x` comment
  loses the function in the sweep (4 lost, Observed). With the `#ifdef` above the comment it is 0 lost.
- **Not windowed, on purpose:** the implicit `script_editor_pick::operator=` (inline copy); the 13 list box members nothing calls; the static
  `listbox_delete_entry`; and the four small constructors and destructors round 12 left (`Character::Character`, `Character::~Character`,
  `obj::~obj`, the implicit `conversation_controller::~conversation_controller`): they run as start-up and exit code of the character pool and
  `conversation_active`, so they go with helper_b's start-up device (`obj::~obj` with object_life's `OL_REF_*`).

**Checks (Observed).** `--rust` and `--rust-check` link with unresolved 0, multiply defined 0, `.addr` written; every `link_name` of
`editor_shared.rs` is defined in the build's objects (191 of 191); the strict sweep of the ten touched units: 0 lost. The slot exe against
main's `--rust` exe (218c66c7's code), one folder, `ui_gadget-loadgame.txt` and `writer-states-loadgame.txt` (the load screen and its two list
boxes): state trace, PixTrace 60 and GlTrace identical (1,200 frames each).

## 2. Animated characters kept over a level change (Inferred from the code, 2026-12-21; not run)

**No reader before the pointers are renewed, in the original as in ours.** Only the four hero records stay `CA_LOADED` over a level change
(`character_load(..., keep_loaded = 1)` in GameInit, `summoner.cpp:732-738`); `character_release_all` releases every other record, and
`character_unload` clears its name and count (`character_clear`), so `ca_find_character`, which matches by name only, cannot find it. The heroes'
skeletons live in the anim buffers that `characterinfo_alloc_level_buffers` takes from `level_mempool`, so after `level_load_s3d` empties the pool
(`s3d.cpp:866`) they point at the new level's data. Every reader of a hero's skeletons comes after a reset of the count:
- `characterinfo_alloc_level_buffers` calls `charinfo_unload_anims` (count 0, nothing freed: `CA_IN_MEMPOOL`) for every member of `party_list`
  and, in single player (`game_flags & 1`), of `player_list_other`, before it builds their new instances;
- a hero spawned as anyone else goes through `Character::init`, whose `characterinfo_load_party_anims` unloads first;
- `charinfo_load_script_anim` (the one reader by name, `add_skeleton`'s duplicate test) is called by the script parser for a spawned character,
  after its init.
Between the pool's reset and `characterinfo_alloc_level_buffers` the loader reads level files only; the loading screen (`LoadingScreenDraw`) draws a
bitmap and a bar. So the stale pointers are seen only by our table image (which no longer follows them). No scenario, no game-bugs entry.
- On the way (Inferred, not run): in Masad before `masad_v2`, a non-Joseph party member skips its new instance (`continue`) after
  `player_instance_mempool` was reset, so its `instance` points at reused memory. In play the party there is Joseph alone.

## 3. Difftests that rename symbols with `llvm-objcopy --redefine-sym` (Observed, 2026-12-21)

55 difftest tools use the rename (the glue's public names become `difftest_glue_*`, so the test's own public names win). The question was whether
the C++ side of such a test really runs the C++. `R13\loose\reach.mjs` answers it on the objects: it builds the call and address graph of a
difftest's objects (`llvm-objdump -d -r`) and searches, from every C++ reference function (`cpp_*`, `*_cpp`) of the units, for a path to a
symbol the module's Rust library defines.
- **Main checkout's build folders: 76 test folders with objects** (48 of the 56 tools that rename): in no test does a C++ reference
  call the Rust through a renamed glue function (gameplay's test names one by its address, below). In 21 a path to the Rust exists, and each is harmless: 18 compile the glue in check mode
  (char_harm, char_records, game_sound, khosani_lab, the four level-script tests, mem_time, ds_layer, file_objects, character_instance, level_load,
  parse_strings, scene_effects, skeleton, vfx, vfx_lines: a call nested in the C++ runs only the C++, by the glue's `RG_NESTED` guard); two switch
  sides in the test's own public names (characterinfo's `SIDE`, ca_mesh); gameplay compares callback addresses by name (`LoadingScreenDraw`), and
  player's teardown calls the Rust's atexit. (`___chkstk_ms`, which the C++ objects share with the Rust library, is left out.) Shims of the glue that pass one of their own public names on, so
  the Rust side gets the renamed glue's address: gameplay 2, visibility_states 3, sound_lib 2, ls_common 1, path_assets 1, object_life 1 (the C++
  side has the test's; such a stored pointer is compared by name in those tests, or a difference would show, not hide).
- **The eight of the family without objects** there (dialogue, hud, inventory, shops, skill_spell, status, ui_core, ui_widgets): built and run
  here, see below.

They were built in the loose worktree and run with `--cases 3000` (17:13 to 17:20): 0 differences in each, and `reach.mjs` finds no
C++ reference that reaches the Rust in any of them. Two harmless renames seen on the way: dialogue's test renames every defined symbol, so the glue's
`.refptr` copies get new names (they still point at `conversation_active` and the counters); ui_widgets' atexit shim passes its own no-op.
**So no difftest compared Rust with Rust, and nothing goes to requests.md.** Limits: the graph follows direct references only (an address
stored in data, a vtable, is not followed), and objects older than a tool's last change were read as they are (the main checkout's build folders).

## 4. The settled build's first heap block of 43,008 bytes (Observed in the code, 2026-12-21)

It is `localize_string_pool`'s buffer: `StringPool localize_string_pool(0xa800)` (`vsdk/unnamed_localize_0x503f60.cpp:74`), a static
initialiser whose `StringPool::StringPool(int)` allocates 0xa800 = 43,008 bytes with `operator new`. Under `RUST_LOCALIZE` without `_CHECK` the
whole unit body is compiled out (line 30) and the Rust holds the pool as a static array (`localize.rs`, `STRING_POOL`), so `--rust` has no such
block (`llvm-nm` of the `--rust` object: no `localize_string_pool`). The plan's answer (two function-local timers moved to file scope,
`level_script_eleh.cpp:59`) is withdrawn: a `GameTimer` allocates nothing.
**Observed by AllocTrace** (2026-12-21, `pt-03`, 120 frames, one folder): the `--rust-check` build, which compiles the C++ localize unit, logs
`1 h 43008` as its first block, then the same sequence as `--rust` (`12288`, `5`, `262144` ...), which has no such first block.

## Times

Started 16:43; slots built 16:57, committed 17:08; the eight difftests 17:13 to 17:20; the --rust-check link done by 17:20; AllocTrace 17:22; notes 17:24.
