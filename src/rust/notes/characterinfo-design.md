# characterinfo: design note (round 5, shared data, 2026-12-15)

Module `characterinfo` (`RUST_CHARACTERINFO`, `RUST_CHARACTERINFO_CHECK`): `game/characterinfo.cpp`, the character
records (`char_infos`), their moves, the skill and chain-skill tables, the parser of the `<species>.tbl` files and the
15 pools. Written before the port, as the brief asks; the results go in `characterinfo.md`. Models: `objects-design.md`,
`characters-design.md`.

## 1. Check mode (the first question): one instance, the functions' results compared

**Choice: one instance. The Rust statics are the only copy, exported under the C names; in `--rust-check` the C++
bodies (renamed `cpp_*` by the window device) work on that same memory. A compared call snapshots what it can write
(rust_glue.h's `rg_snapshot`), runs the Rust, restores, runs the C++, compares results and state and keeps the C++'s.
Functions that change the world outside the unit's data (sounds, string pools, skeletons, savegame values, the AP,
message boxes, the TextFile position) are trace-only.** Localize's two instances cannot work (Observed by grep,
section 2): C++ outside the unit writes the records (`ai_move` doubles and halves `info->moving_turn_rate`, in its C++
and in its round-3 Rust), and every Character holds `info`, a pointer into `char_infos` (or into
`multi_charinfo_slots`), that other units compare by address (`c->info - char_infos` in player.cpp and
`unnamed_mp_objects_0x47f860.cpp`; the Rust of player.rs computes the same difference). A second copy would neither see
those writes nor give the same addresses.
- The getters (`charinfo_find_move`, `species_is_hero`, `skill_is_summon`, ...) write nothing: they compare only their
  result. The record writers of the unit (`move_skip_on_level`, the anim-class markers, the town remap, the move free
  list, the multiplayer slots) compare the whole tables they can reach (`char_infos`, `move_infos`, the free list head,
  `multi_charinfo_slots`; about 640 KB, so `RG_SNAP_BYTES` is raised in the glue); they run at level loads only.
- **Rejected: no check mode.** The lookups are where a layout error of the Rust-owned tables would show first, and they
  are safe to run twice.

## 2. Who reads and writes the data (grep over src/, tools/, 2026-12-15, Observed)

| Data | Rust owns | Writers outside the unit | Readers outside the unit |
|---|---|---|---|
| `char_infos[256]` | yes | `unnamed_ai_move_0x4b1410.cpp:1064,1067` (`moving_turn_rate`, through `owner->info`) and ai_move's Rust | 16 game files by name (boss_ai, gameplay, level_scripts, living_entity, multisave, new_charselect, new_spell, player, script_internal, spells, icam, mlayout, mp_objects, script_editor, shadow_table, tentacle_beast), `vsdk/character.cpp`, the glue of boss_ai and skeleton, the Rust of boss_ai, player, spells, tentacle; every reader of `c->info` |
| `num_char_infos` | yes | none | boss_ai.cpp (C++ and Rust), mlayout, script_editor |
| `move_infos[3250]`, `move_info_free_list` | yes | none by name; moves are reached through `info->moves[]` and `c->cur_move` (summon_stash_for_cutscene moves trigger times; combat reads) | through `info->moves[]` |
| `multi_charinfo_slots[4]` | yes | none by name (`living_entity.cpp:539` and `netsession:453` call the unit's release / clear) | through `c->info` |
| `charinfo_cast_spells[250]`, `charinfo_cast_spells_used` | yes | none | through `info->cast_spells` |
| `skill_table[84]`, `chain_skill_table[40]`, `resistance_level_names` | **no, stay C++** | none (grep for stores through `skill_table[...]`: 0) | 10 game files, the Rust of gametarget, items, player, spells |
| `species_table`, the name tables (.data / .rdata) | no, stay C++ | none (const or never written) | dialogue_table, spells, boss_ai |
| the 15 Mempools, the two StringPools, the pool buffers, the anim buffer pointers and sizes, `stashed_summon*`, `All_summons`, `Quick_combo`, the console commands | no, stay C++ | | |

Why the skill and chain tables stay C++: they are constant after their dynamic initialisers (which store
`&localize_strings[id]`, an address in localize's Rust-owned table), nothing writes them, and moving them would mean
transcribing 124 records with no reader changed. They are read by their C names from the Rust. The pools are C++
objects with member functions (`Copy`, `Add`, `Reset`) and constructors (the StringPools' destructors run at exit),
so they stay with their buffers.

## 3. How the addresses stay stable

Every Rust-owned object is a `#[no_mangle] pub static mut` under the C name (namespace-scope variables are not
mangled), zero-initialised, so in `.bss` as the C++ arrays were; nothing is allocated, moved or freed. The arrays are
`#[repr(C, align(16))]` byte arrays (clang reads C++ arrays with `movdqa`). `characterinfo.cpp` defines them only
`#ifndef RUST_CHARACTERINFO`; the header's `extern` declarations are unchanged, so every C++ access compiles as before.
The C++ objects have no constructors (`char_info`, `move_info`, `multi_charinfo_slot_t` are plain structs), so no
static initialiser is lost; `characterinfo_load_party` threads the free list at startup, as before. The `.addr` table
joins by name (link-build: the lld map's plain data names), so `peek 0x6d7e50` still finds `char_infos`.

## 4. The layout proof

- 64-bit sizes and offsets from a clang probe of the headers on the build's flags (2026-12-15, Observed):
  `char_info` 1160 (align 8; `species` +32, `anim_class` +44, `moves` +96, `skill` +232, `up_skill` +316,
  `resistance` +336, `flags` +768, `alt_parent` +800), `move_info` 104 (`anim` +16, `category` +24, `id` +28,
  `variant` +32, `triggers` +36, `sound` +64, `next` +80), `multi_charinfo_slot_t` 1192 (`info` +8, `textures` +1168),
  `skill_info` 72, `chain_skill` 24, `species_info` 16, `sound_ref` 16, `Mempool` 32 (`offset` +12).
- Table sizes: 256 x 1160 = 296,960; 3250 x 104 = 338,000; 4 x 1192 = 4,768 (all multiples of 16); 250 x 4 = 1,000,
  which the align(16) type pads to 1,008 (8 bytes nothing reads).
- Rust: `const` asserts on every `size_of` / `align_of` and the offsets as constants. C++ (`characterinfo_rust.h`):
  `static_assert`s of the same numbers; at the first frame the glue compares `sizeof(char_infos)` etc. with the Rust's
  `rs_characterinfo_layout[]` and logs `rust characterinfo: layout ...` (`differs` on a mismatch).
- Link: `llvm-nm --defined-only` of the `--rust` objects must show no C++ definition of the seven names, and the map
  must put them in `pathfinding-*.rcgu.o`. Recorded in `characterinfo.md`.

## 5. What stays C++, and the second writers it makes

Constructors, destructors and the static initialisers (tables, pools, console commands), and the functions with a
class-type local that has a destructor or a constructor call: the parser's frame (`File f; TextFile tf;`, kept as a
two-line C++ wrapper around the ported body), `charinfo_load_script_anim` (a `File` local),
`charinfo_create_character_instance` (`new character_instance`), `cmd_levelchars` (CRT file I/O, console only). The
anim loaders and the cutscene stash that call into skeletons, pools and lists are ported trace-only where their shims
are simple, else left (the ledger in `characterinfo.md` says which). Every C++ function left in the unit, and
`ai_move`, writes the Rust-owned tables through the same symbols, so both languages see one state; a compared
function's snapshot covers the whole tables, so such a nested writer cannot slip past it.

## 6. Undefined behaviour kept (pre-port reading, Observed in the source and the binary)

The parser does not bound `num_default_weapons` (2 slots), the trigger count (3), the `$Skill:` index (an unknown name
writes `skill[84]`, which is `up_skill` in both layouts) or `num_char_infos` (256). The Rust computes the same byte
addresses as clang (raw pointer arithmetic, no bounds check), so it writes where the C++ writes; only past the end of
`char_infos` does the neighbour differ (Rust's `.bss` order), and that is counted. `chain_config_reset_defaults`
indexes `char_infos[-1]` if a hero has no record: counted too (the four hero tables always load, Inferred).

## Corrections after the port (2026-12-15, 23:00)

- Section 1's counts as built: 38 of 65 ported functions compared, 27 trace-only; the parse is compared C++ first (the
  real parse, then the Rust on a second TextFile over the restored tables), which section 1 did not foresee: the string
  pool, the sound table and the path table answer a second parse with the entries of the first (Observed by reading
  `StringPool::AddUnique`, `snd_get_handle`, `file_add_path`), so the two parses must give the same bytes.
- Section 2, the re-grep for writers into the moves (advisor): `sound_ref_load(`, `->sound.handle`, `cur_move->`,
  `->triggers` outside the unit find only readers and pointer holders (the boss flinch tables of serpent, tiger,
  phoenix and Giant Salamanka keep `move_info *` from `info->moves[4]`); the only writer outside the parse is the
  unit's own `summon_stash_for_cutscene` (left in C++, it moves a summon's trigger times).
- Section 5: `characterinfo_load_party_anims`, `level_load_preload`, `characterinfo_alloc_level_buffers` and the
  stat screen pair were ported too (trace-only); left in C++: `charinfo_load_script_anim`,
  `charinfo_create_character_instance`, the cutscene stash and restore, `cmd_levelchars` (characterinfo.md).
- The parse check's premise, read in full after the port (Observed): `snd_get_handle` stores a min_range <= 0 as 1.0, so
  a footstep line with such a first number would take a new sound slot on the second parse (a false difference in
  check mode, more sound slots in the check build); characterinfo.md, "Design as built".
