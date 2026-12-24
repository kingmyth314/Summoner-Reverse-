# The objects of the retired build: tables, constructors, destructors (round 15 stage 2, 2026-12-23)

Lane s2_objects: object_life, objects, characters, dialogue, listbox, ui_gadget, ui_widgets, ui_window, mp_shared, mp_stub. Since this lane the
`--retire` build has no C++ virtual table, and none of these nine glue files is compiled into it (`modern/rust_<m>.cpp` is empty under
`RUST_<M>_RETIRED`; `rust_mp_shared.cpp` under `RUST_MP_STUB_RETIRED`). `--rust` and `--rust-check` keep all their C++.

## The 26 virtual tables

`object_life/vtables.rs`: one Rust static per class, under the C++ symbol (`_ZTV9ui_button`), so the map and the globals image keep the names.
- **Layout** (Itanium ABI, Observed in clang's objects): offset to the top (0), type information, the functions. An object's first word is the table + 16.
- **Type information is 0** in the Rust tables. Nothing reads it: no `dynamic_cast`, `typeid` or `throw` in the game or the host (Observed, search of the sources).
- **A slot holds the Rust export itself.** In the C++ tables it held the public C++ function, which jumped there.
- The two abstract slots (`__cxa_pure_virtual`) and camera_sequence's deleting destructor (a `ud2` in the C++: no object of the class itself is made)
  are `whole::pure_virtual`: the error box, then `ud2`.
- A table is compiled when either module that needs it is retired (`cfg`); `_ZTV9Character` needs `char_records` and `object_life` both.
- Comparing two retired exes' table addresses is meaningless, as before: the tools print names.

`tools/vtable-diff.mjs OLD.exe NEW.exe` compares every slot of a `--rust` exe with a retired one (docs/tools.md).

## Constructors and destructors

`object_life/whole.rs`: what clang wrote around the bodies of `ctors.rs`. The table pointer is stored at the C++ moments: a base's during the base's
constructor, the object's own after it and before the members' constructors, and again at the start of a destructor.
Two stores that clang left out are left out here, too (`~Character`, `~ui_listbox_text_entry`), so an object's bytes are the same after every step.
- `rs_ctor_<class>` is the whole constructor, `rs_object_life_<class>_ctor` the body alone.
- `rs_delete_<class>`: destructor and operator delete. The game deletes gadgets and pool objects through the base (their destructors are not virtual); so does the Rust.
- The C++ names (`_ZN9ui_buttonC1Ev`, ...) are aliases (`tools/retire-aliases-objects.mjs`, 494 rows) for the C++ of other modules and the address table.
  Rows nobody links any more do no harm.

## What differs from the C++ on purpose

- `spell_prepare_cast`'s result: the C++ callback copied 13 words of which some stayed unwritten stack; the Rust has 0 there.
- `[Debug] Rust<Module>Fault` of these modules is not read in the retired build (its reader was in the glue). A planted fault there is a source edit.

## Checks (Observed, 2026-12-23)

| Check | Result |
|---|---|
| `--rust` exe against the round's base build (every section, byte for byte) | 0 bytes differ |
| strict sweep | 5,618 match, 0 lost |
| `--retire all` link | unresolved 0, multiply defined 0; the nine glue objects hold no code or data but the start-up slots of `objects` and `mp_stub` |
| `vtable-diff.mjs` | 26 tables, 125 slots, 0 differ (8 by rule); the planted wrong slot is reported |
| `align-check.mjs` | 0 misaligned |
| AllocTrace, `--rust` against retired | identical: `characters-levels` 35,189 blocks, `writer-spells-summons-b-v4` 2,068 (AllocTrace logs no frees) |
| play against the golden traces | 10 scenarios of the batch and 2 of the editor (the list box): no difference beyond the listed ones. One more, `writer-spells-summons-a-v4`, differed in one picture cell at frame 1080 in the first of three runs, with equal state and OpenGL calls; the other two runs were equal to the golden one |
| `glue-rewire.mjs --verify`, `--abi-check` | 0 wrong; 1 disagrees, in `editor_windows` (a bool read as a byte), none in these modules |
| `mp_shared-console`, `--rust` against retired (no golden run) | the same up to the scenario's last frame |
| planted fault: `effect_object`'s table slot set to `obj::deinit` | caught in play by the state, picture, screen, GL, GrTrace and sound traces and the captures |

The hand-written callback bodies (`src/rewire/`, "Written by hand") were compared with the C++ ones by the machine code of both exes, read side by side.
No existing difftest reaches them: they exist in the retired build only. **Not run** in any scenario: `object_life_cb_reload_slot_textures` (multiplayer), the error boxes, `pure_virtual`.

## Left in the retired exe

- The start-up slots (`item_obj_pool`, `mp_stub`, and those in the units) belong to the start-up lane.
- Dead code of the original in the units themselves (`ui_listbox::set_vscroll_fraction`, `ui_find_gadget_by_name`, ...): nothing calls it (census: unreachable), it was never ported,
  and it goes when the units leave the build.
