# characterinfo: round 5 notes (2026-12-15)

Module `characterinfo` (`RUST_CHARACTERINFO`, `RUST_CHARACTERINFO_CHECK`): `src/decomp/game/characterinfo.cpp`
(Sum.exe 0x4425b0-0x449d88): the character records and their moves, the `<species>.tbl` parser, the skill and
chain-skill tables, the multiplayer record copies, the anim loaders of a record and the 15 pools. The round's
shared-data module: the design is in [characterinfo-design.md](characterinfo-design.md) (written and committed before
the port, ac9ffbe).

70 compiled functions after the static initialisers: **65 ported** (ledger below), 5 left in C++. About 2,000 code
lines ported (non-blank, not a `//` comment, inside the rename windows; Observed by a count of the unit, 2026-12-15).

Files: `src/rust/pathfinding/src/characterinfo.rs` (the Rust and the Rust-owned tables), `src/decomp/modern/
rust_characterinfo.cpp` (the glue: shims, the check mode, the report, the layout check),
`src/decomp/include/engine/rust/characterinfo_rust.h` (layout asserts, declarations), the rename windows and data
guards in the unit, the difftest (`tools/rust-characterinfo-difftest.mjs`,
`src/rust/pathfinding/src/characterinfo/{difftest.cpp,difftest_root.rs}`), the scenario
`tools/repro/characterinfo-chains-console.txt` (queued for the game agent; not run by the porter).

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read, step 0) | 21:25 |
| End of the pre-port check | 21:32 |
| Design note committed (ac9ffbe) | about 21:40 |
| First build of the Rust (cargo, the game library) | about 21:50 |
| `--rust` link: unresolved 0, multiply defined 0; link proof | 22:05 |
| Difftest: 0 differences in 30,000 cases (60 functions) | 22:17 |
| `--rust-check` link, strict sweep, `--config fixed` link (the 60-function state) | 22:10-22:35 |
| Five more functions ported (the anim loaders, the level buffers, the stat screen) | 22:20-22:45 |
| `--rust` / `--rust-check` / fixed / plain links and the sweep of the final sources | 22:56-23:00 |
| Difftest 300,000 cases: 0 differences; 68 of 68 mutants caught | 23:05-23:09 |
| End | 23:10 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-5)

1. **Open functions (Observed, 2026-12-15).** `vc6-compare` of the unit before any change: 68 match, 1 `target`
   (0x448800), 1 differs (0x449650). Tags: 16 `unsure` (the 15 empty pool initialisers 0x444850-0x444a10 and their
   order), 5 `likely` (init_chain_skill_names 0x4425c0, init_skill_table 0x442ba0, characterinfo_alloc_level_buffers
   0x448800, character_learn_chain_skill 0x449650, init_ccmd_charinfo 0x449bb0).
2. **Read against the disassembly** (`tools/asm.mjs fn`, Observed):
   - **The 15 `unsure` initialisers:** each is a bare `ret` behind a `jmp` thunk (0x444840 / 0x444850 ... 0x444a10).
     Nothing to get wrong in behaviour; which pool each belongs to stays Unknown and does not matter (no code).
   - **init_chain_skill_names / init_skill_table (`likely`):** the stores of both initialisers emulated from the
     disassembly (a small store emulator over `mov [abs], imm/reg`; 5,048 bytes stored, the 120 missing are the
     chain records' padding) and compared field by field with the source tables compiled by clang: **40 chain records
     and 84 skill records identical** (localize slot ids, ints, the float hp_share, flags).
   - **characterinfo_alloc_level_buffers 0x448800 (`target`):** the bytes match; the three "wrong" targets are the
     loads of `charinfo_anim_mem_total`'s sum, which the binary adds as rosalind + flece + jekhar + joseph and the
     source as joseph + jekhar + flece + rosalind: an int sum, the same value (and the variable is written only).
     The shared summon size store of the town and multiplayer branches is as the source. Not behavioural.
   - **character_learn_chain_skill 0x449650 (differs, `likely`, "the order of the float compare operands"):** read
     instruction by instruction. `fild ap_cost; fstp float` (cost as float), `frand; fld cost; fmul 0.23f; fcompp;
     test ah, 0x41; jne skip` = `frand() < cost * 0.23f`; `fild count; fmul cost; fmul 0.2f; floor; _ftol; inc; neg`
     = `-(floor(count * cost * 0.2f) + 1)`; `frand; fcomp 0.13f; test ah, 0x41; je return` = `!(frand() <= 0.13f)`;
     the slot loop keeps the last match; the threshold test `points < thr && new >= thr`; the message box arguments.
     All as the source; the difference is register allocation (`push ebp` placement). The x87 products are of two
     floats or an int and a float, exact in double, so the 64-bit build's double evaluation gives the same values
     (Inferred). The clang x64 assembly was read for the port (`cvtsi2ss` for the cost, `notl` for `-(x + 1)`).
   - **init_ccmd_charinfo (`likely`):** `console_command(&ccmd_charinfo, "charinfo", "dump info ...",
     empty_function)`, as the source.
   - No behavioural difference found: **no C++ fix, no `D` number.**
3. **Undefined behaviour of the original (Observed in the source and the binary; kept):** the parser does not bound
   `num_default_weapons` (2 slots), the trigger count (3), the `$Skill:` index (an unknown name writes `skill[84]`,
   `up_skill` in both layouts) or `num_char_infos` (256); `characterinfo_load_party` does not bound
   `charinfo_cast_spells` (250); `chain_config_reset_defaults` indexes `char_infos[-1]` when a hero has no record;
   `level_load_preload` reads before its hash buffer when the decimal hash has fewer than 4 characters;
   `move_get_trigger_time` and the multiplayer slot search end in DebugError loops; `charinfo_remap_town_moves`,
   `statscreen_load_anim` / `_unload_anim` read `src->anim` / `m->anim` through NULL when the move is missing;
   `character_learn_chain_skill` calls `c->get_display_name` with `c` NULL when the player has no character. The Rust
   computes the same byte addresses (raw pointers, wrapping arithmetic, no bounds checks), so it reads and writes where
   the C++ does; where the neighbour is Rust-laid-out (past `char_infos`, past `charinfo_cast_spells`, before the hash
   buffer, `char_infos[-1]`) the event is counted (`events:` in the report, counters `E_*`).
4. **Step 4 (dual calls against the original): a request to the lead.**
   - `character_learn_chain_skill` 0x449650 (the one non-matching ported function): reads `char_infos`,
     `skill_table`, `chain_skill_table`, the savegame ints, draws `frand` twice and writes the AP (character pool)
     and savegame ints; the message box is the risk (UI state). Save: `testsaves/02-iron-golem.sav` with the scenario
     `characterinfo-chains-console` (Quick_combo on, so a point per landed chain; the console key is `Quick_combo`).
   - `characterinfo_parse_table` 0x4452f0 at startup (all 160 tables): byte-matching, so a dual call adds little;
     struck unless the lead wants the parse compared against the original's tables (the checker would need the
     string pool, sound and path tables copied: Unknown whether it can).
   - Struck: 0x448800 (an int sum's operand order, read above) and the two initialisers (emulated above). The other
     ported functions byte-match.
5. **Recorded here.** Open after the check: which empty initialiser is which pool (no behaviour); whether the game
   ever reaches the counted undefined behaviour (the counters will say).

## Design as built (summary; details in characterinfo-design.md)

- **Rust owns** `char_infos`, `num_char_infos`, `move_infos`, `move_info_free_list`, `multi_charinfo_slots`,
  `charinfo_cast_spells`, `charinfo_cast_spells_used`: `#[no_mangle] static mut`, zeroed `.bss`, 16-byte aligned.
  The skill and chain tables, the name tables, the pools and buffers stay C++ (constant data or C++ objects).
- **Link proof (Observed, `--rust` build, 2026-12-15):** `llvm-nm --defined-only` of `game_characterinfo.obj` and
  `modern_rust_characterinfo.obj` shows only `.refptr.*` entries for the seven names (all `U`); the map places
  `.bss$char_infos` (0x48800 = 296,960 bytes, align 16) in `pathfinding-*.rcgu.o`; the `.addr` table maps 0x6d7e50,
  0x714e54, 0x7e12e8, 0x7916dc, 0x7def08, 0x88904c and 0x68e1f4 to the Rust statics.
- **Check mode:** one instance. 38 of 65 functions compared, Rust first over a snapshot of what they write, the C++
  result used; `characterinfo_parse_table` C++ first (the real parse), then the Rust on a second TextFile over the
  restored tables, compared byte for byte, the C++'s tables kept. Why a second parse gives the same bytes (Observed
  by reading, 2026-12-15): `StringPool::AddUnique` (stringpool.cpp:103) returns the first case-insensitive match;
  `file_add_path` (unnamed_vfile_0x5128b0.cpp:219) returns the id of a directory already in the table;
  `snd_get_handle` (unnamed_snd_0x5204c0.cpp:194) returns the slot of a sound with the same name and exactly equal
  stored volume, rolloff and min_range. **Exception:** it stores a min_range <= 0 as 1.0, so a `+Footstep sounds:`
  line with a first number <= 0 (or a NaN parameter) takes a new sound slot on the second parse: the check build would
  then log a parse difference in `footstep_sounds_*` and hold more sound slots than plain. Whether a table has such a
  line is Unknown (the game data are not in the repository); the default footsteps use 5.0. The `--rust` build is not
  affected (it parses once). 27 trace-only (they change the TextFile position, the string pool, skeletons,
  sounds, pools, character instances, savegame values or the console; `chain_config_get` may reset the defaults).
  The design note's re-grep (advisor): no writer into `move_infos` outside the unit (`sound_ref_load(`,
  `->sound.handle`, `cur_move->`, `->triggers` give only readers; the boss flinch tables hold move pointers).

## The function ledger

c = ported, compared in check mode; t = ported, trace-only. Coverage (Observed): (a) reached in a scenario of the
round-5 `reach.md` (the game agent's source-coverage build over the 86 scenarios, 2026-12-15; calls in brackets) or in
a round-5 scenario that ran twice identical on plain (`characterinfo-chains-console`, `characterinfo-chain`, the game
agent's results of 22:50-22:51); (b) not reached, covered by the difftest with its per-function mutant caught. Every (a)
function has its mutant too. None is (c).

| Function | Mode | Coverage |
|---|---|---|
| move_skip_on_level | c (the move record) | (a) 31,834 |
| characterinfo_load_party | t | (a) 85 (load) |
| characterinfo_parse_table (body; the File / TextFile frame is the glue's) | c, C++ first | (a) 13,600 (load) |
| characterinfo_add_move | c (free list) | (a) 259,243 |
| move_info_free | c (free list, record) | (a) 27,895 |
| sound_ref_parse, characterinfo_parse_name, characterinfo_parse_resistances | t | (a) 259,250 / 18,955 / 18,955 (load) |
| living_entity_setup_head (the bone transform in one shim) | t | (a) 4,958 |
| charinfo_find_by_name, charinfo_find_by_species, summon_find_charinfo | c | (a) 1,950,476 / 4,456 / 97,803 |
| summon_skill_creature_name (strings compared: the Rust's "" is its own) | c | (a) 8,840 |
| charinfo_find_move_any, charinfo_find_move, charinfo_find_move_alt | c | (a) 586 / 47,181 / 2,104 |
| charinfo_collect_moves (the Rust's list in a scratch array) | c | (a) 2,034 |
| move_get_trigger_time, skill_is_summon, skill_has_flag8, skill_is_combat_special | c | (a) 2,609 / 698,038 / 5 / 4,176 |
| character_can_use_summon | c | (a) 3 |
| charinfo_load_move_anim | t | (a) 31,834 |
| charinfo_remap_town_moves | c (all of move_infos) | (a) 1,148 |
| str_hash_nocase_rol6 | c | (a) 764 |
| charinfo_mark_anims_loaded, charinfo_mark_anims_unloaded | c (char_infos, slots) | (a) 764 / 1,189 |
| character_reinit_anims, charinfo_free_moves, charinfo_unload_anims, charinfo_page_in_sounds | t | (a) 399 / 20,962 / 1,189 / 4,681 |
| offense_point_name, resistance_level_damage_mult, summon_skill_from_creature_name, charinfo_find_anim | c | (a) 670 / 7,454 / 586 / 96,844 |
| charinfo_select_mempool | c (summon_mempool.offset) | (a) 4,978 |
| characterinfo_level_unload | t | (a) 99 |
| chain_config_set, chain_config_get, chain_points_set, chain_config_reset_defaults | t | (a) 4,112 / 10 / 4,112 / 257 |
| chain_points_get, chain_count_unlocked_skills, chain_get_unlocked_skill | c | (a) 260 / 10 / 40 |
| character_get_chain_skill | t | (a) 10 |
| character_cycle_default_chain | c (default_chain) | (a) `characterinfo-chain` |
| species_is_hero | c | (a) 66,609 |
| characterinfo_find_multi_slot | c (slots) | (a) 4,958 |
| cmd_All_summons, cmd_Quick_combo | t | (a) `characterinfo-chains-console` |
| characterinfo_load_party_anims, level_load_preload, characterinfo_alloc_level_buffers | t | (a) 6,988 / 764 / 99 |
| statscreen_load_anim, statscreen_unload_anim | t | (a) 5 / 5 (`writer-statscreen`) |
| character_set_chain_skill, chain_config_find_skill, chain_skill_set_points, character_learn_chain_skill | t | (b) never reached (learn: no landed chain attack in either chain scenario) |
| chain_skill_get_points | c | (b) |
| multi_charinfo_slot, multi_charinfo_slot_release, multi_charinfo_slots_clear, charinfo_get_multi_appearance | c (slots) | (b) multiplayer only |
| skill_find_by_display_name | c | (b) |

Counts: 65 ported (38 compared, 27 trace-only), 5 left in C++; coverage 55 (a), 10 (b), 0 (c).

**Left in C++ (5 functions and the static initialisers), with the reason:**
- `charinfo_load_script_anim` 0x4482a0: a `File` local with a destructor (the brief's rule).
- `charinfo_create_character_instance` 0x448de0: `new character_instance(ca)` (a constructor call); the Rust calls it
  through a shim.
- `summon_stash_for_cutscene` 0x448000, `summon_restore_after_cutscene` 0x448500: list surgery on four object and
  living lists, the fx list, the FIXED_BUILD C317 branch, and every call is a member of Character, ai_state or
  character_instance; trace-only at best, left so this round's port stays verifiable (a scope choice, not a rule).
- `cmd_levelchars` 0x449c00: CRT file output with `time` / `localtime` / `asctime`, console only.
- The static initialisers (the skill and chain tables, `resistance_level_names`, the 15 pools, the two StringPools
  with their atexit destructors, the four console commands): constructors and C++-owned data.


## Traps (Observed in the clang x64 assembly of the unit, 2026-12-15)

- `(ubyte)(ParseFloat() * 255.0f)` is `cvtss2sd; mulsd; cvttsd2si; movb`: `cvtt(..) as u8`, not Rust's saturating
  `as u8`. `(ubyte)ParseFloat()` is `cvttss2si`.
- `tolower(*p)` takes the sign-extended char (`movsbl`); the Rust calls the CRT's `tolower` with the same int.
- `1 << ParseTypeString(...)` with -1 is a shift by 31 on x86: `wrapping_shl`.
- `-(int)floor(x) - 1` is `notl` of the cvtt result: `!x`.
- `c->info - char_infos` (statscreen's party match) is clang's exact division: `sar 3`, then a 64-bit multiply by the
  inverse of 145 (0x70fe3c070fe3c071), compared with the sign-extended `p->char_info`; a slot record gives a value no
  player holds, in both.
- The struct copy `m->sound = src->sound` can copy a record onto itself (a list-4 source with id 0x81 / 0x82): a
  memmove in the Rust.
- C++ `bool` globals (`level_is_town`, `All_summons`, `Quick_combo`, `charinfo_party_loaded`) are read as bytes, and
  the toggles `^= 1` a byte, so no Rust `bool` is ever made from C++ memory.
- `sprintf("chainconfig%d%d")` into the 0x14-byte buffer is called as in the C++ (CRT sprintf), not rewritten.
- In the glue, `PURE` is a Windows header macro (`= 0`): the glue's macros are `CI_*`.

## Check results

- `cargo test --release`: 133 passed (Observed).
- Builds of the final sources (Observed, 2026-12-15, 22:56-23:00, after all 65 windows): `--rust`, `--rust-check`,
  `--config fixed` (VC6) and plain x64: each "unresolved 0; multiply defined 0"; strict sweep of the unit
  (`VC6_STRICT=1 vc6-sweep --only characterinfo --check`): 68 match, 1 wrong target, 1 differ, "68 matched there, 68
  now, 0 lost".
- Difftest (Observed): 0 differences in 100,000 cases (seed 1) and in 300,000 cases (seed 7; 4,615 per function; 2,145
  cases ended by DebugError on the C++ side and the same way on the Rust side, mostly the parser's generated errors:
  unknown species, missing weapons, a missing file). The 100,000-case run of 22:5x reported higher DebugError counts:
  its copy of the C++ log was not NUL-terminated, so the count read stale text (fixed; the differences were not
  affected, they compare by length).
- Difftest bugs found and fixed on the way (none in the port): the arguments drawn inside a run came from a stream the
  first side had advanced; `__builtin_longjmp` on Win64 returned with main's xmm12 clobbered (the CRT longjmp now);
  the generated text gave 160 tables the same alternates (past 256 records) and too many cast moves (past 250 cast
  spells), the original's unchecked writes, which in the test hit the Rust statics' neighbours; the fake skeleton sets had
  no names (a short hash, read before its buffer on both sides); records without the 0x92 and stat screen moves sent
  both sides through NULL, as the original would.

## What the lead must run

- The scenarios on plain, `--rust` and `--rust-check` (every scenario reaches the parse and the level loads); the
  `rust characterinfo:` lines (`layout same`, `0 differences`, the `events:` counts) in the check build's log.
- `tools/repro/characterinfo-chains-console.txt` (queued in scen-queue): the console toggles and the chain points.
- The dual call of 0x449650 above.
- Note for the merge: in the merged tree other round-5 modules (parse_strings owns vsdk/parse.cpp's TextFile) may
  change what the shims `rs_characterinfo_cb_tf_*` reach; the shims call the C++ members by name, so nothing changes
  here (Inferred).

## Final runs

- **Mutants (Observed, 2026-12-15, 23:05-23:09):** `--mutate all`, 68 one-line mutants (one per function, three more
  late in the parser: the trigger-time constant, the hurt-variation free, `alt->alt_index`), each run on that function's
  cases only: 66 caught at once. Two were not reached by the inputs and were replaced: `character_can_use_summon`'s
  `level >= 16` (multiplayer, skill 0x24, level 15 only) by the `All_summons` return (242 differences in 1,539
  calls), and `skill_find_by_display_name` caught after its inputs got the summons' display names (1,075 in 1,538).
  So 68 of 68 caught.
- Difftest again after the input change: 0 differences in 300,000 cases (seed 7).
- `cargo test --release`: 133 passed.
- End of the porter's work: 23:10 (date).
