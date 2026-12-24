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
