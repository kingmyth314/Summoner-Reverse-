# player: round 3 notes (2026-12-14)

Module `player`: the unit `src/decomp/game/player.cpp` (Sum.exe 0x433340-0x43439f), the party unit: the party lists
and the five Player records (allocating, removing, sorting, counting, the lookup by handle), the leader change, a
record's AI control, a hero's creation and set-up from a character (skill progressions, cooldowns), the skill unlock
tests, members who leave and rejoin the party, and the `max_skills` console command. 542 code lines (non-blank, not a
`//` comment, the unit before the windows); 23 compiled functions after the static initialisers, all byte-matching.

The Rust module is named `player` (the slot's name): no collision in the crate (Observed: `lib.rs` has no other
`player` item; other modules only use `player` as a local variable name).

Files: `src/rust/pathfinding/src/player.rs` (the Rust, 986 lines), `src/decomp/modern/rust_player.cpp` (the glue),
`src/decomp/include/engine/rust/player_rust.h` (layout asserts, the window class `Player_pl_cpp`, declarations), the
rename windows in the unit, the difftest (`tools/rust-player-difftest.mjs`,
`src/rust/pathfinding/src/player/{difftest.cpp,difftest_root.rs}`), one scenario (`tools/repro/player-console.txt`).

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read, base c1d8f89 already an ancestor) | 16:39 |
| End of the pre-port check | 16:44 |
| First build of the Rust (cargo, the game library) | 16:49 |
| Difftest: 0 differences, 23 of 23 mutants caught | 16:58 |
| Strict sweep of the unit (23 match, 0 lost) | 16:59 |
| `--rust` and `--rust-check` link (unresolved 0; multiply defined 0) | 17:02, 17:07 |
| x64 plain and VC6 `--config fixed` link (unresolved 0; multiply defined 0) | 17:48 (most of it waiting for the build lock) |
| End | 17:50 |

`cargo test --release`: 60 passed (3 of them this module's). Builds: full recompiles (the define set changed).

## Pre-port check (rust-port.md "Before porting a module", steps 1-5)

1. **Open functions (Observed, 2026-12-14).** All 23 functions of the unit (0x433430 ... 0x434350) are tagged
   `Confidence: exact` and are `match` rows of `src/decomp/vc6-matches.txt` (lines 2113-2135); the strict sweep of the
   unit before any change: 23 match, 0 lost. The two `likely` tags are static initialisers, not ported (they construct
   objects): `init_gametimer_arrays_5fc378` 0x433350 (the one declaration `Player party_list, player_free_list;`) and
   `init_gametimer_arrays_5fc500` 0x4333d0 (compiler-generated).
2. **Read against the disassembly** (`node tools/asm.mjs fn`, Observed): 0x433350 constructs 0x54 GameTimers from
   0x5fc378 (party_list + 0x28) and then 0x54 from 0x5fc1f0 (player_free_list + 0x28); 0x4333d0 calls the vector
   constructor iterator (GameTimer constructor, 0x54 elements of 4 bytes) for five records 0x188 apart from 0x5fc500
   (Players + 0x28); 0x433410 constructs ccmd_max_skills ("max_skills", "Toggles Max_skills", cmd_max_skills). All as
   the source says; nothing behavioural is open. The byte-matching functions need no reading against Sum.exe (their
   bytes are the original's); what was read instead is the clang x64 assembly of the unit, for the port (Traps, below).
   No float expression of more than one operation exists in the unit (the floats are `lent_max_hp = 0`, the HP store
   `(float)int`, the sound's constants `1.0f, 0.0f`, and `(int)xp_level_skill_cap(...)`), so there is no x87 order
   to check.
3. **Undefined behaviour of the original, copied literally by the Rust (Inferred from the code; none fixed):**
   - unchecked pointers: `living_from_handle`'s result is dereferenced without a test in party_remove_player's
     single-player test (every other party member), party_set_leader (`c->ai.flags` once `obj_from_handle` is not
     NULL: an object that is not living crashes), party_remove_member and party_add_member (each member while looking
     for the name); `o->deinit()` in party_remove_player when neither lookup finds the object; `cur_character->ai.group`
     in party_add_member and in Player::create (single player, not the leader); the leader's AI group in
     party_set_leader;
   - unbounded indexes: `skill_cooldown[skill]` and `skill_table[skill]` in player_start_skill_cooldown,
     `c->skill[progression[i].skill]` in Player::create, `char_infos[char_info]` in Player::create and
     Player::skill_unlocked. The Rust computes the same addresses with wrapping pointer arithmetic, so it never stops
     where the C++ goes on: no index-check counter is needed (none was added);
   - `skill_table[skill].recovery * 1000` is a signed overflow in C++; clang emits a 32-bit `imul`, the Rust
     `wrapping_mul`;
   - `(int)xp_level_skill_cap(level)`: out of range or NaN gives `INT_MIN` (`cvttss2si`), the Rust `cvtt`;
   - player_alloc_slot on an empty free list loops on DebugError (which exits): the same in the Rust;
   - party_lists_init registers its cleanup with atexit at every call (once per run in the game).
4. **Step 4 (dual calls against the original): struck.** No function of the unit is open: all 23 byte-match in the
   shipped configuration, which says more about the 32-bit build than a dual call would, and the only 64-bit branch
   is the `FIXED_BUILD` one of party_remove_player (G8), which the original does not have by design. No request to
   the lead. (Had one been open: player_from_handle, party_count_active, the skill tests and the list functions only
   read or write `.bss` / `.data`, which the checker copies; party_set_leader and the create / add / remove functions
   reach the camera, the interface, the AI and the object lists and would not qualify.)
5. **No C++ fix, so no `D` number.** The strict sweep of the unit after the windows: 23 match, 0 lost (Observed).

## How it is ported

- Each `rs_<name>` export behaves as the 64-bit clang build's `<name>`; the Player members are `rs_player_<member>`
  taking `this` first. The 64-bit experimental build compiles the `FIXED_BUILD` branch of party_remove_player (G8
  SummonKeepsLeader: in single player, while another record leads, the re-pick loop is skipped), so the Rust has it
  unconditionally (the C++ has no runtime `[Fixes]` switch for it: Observed, only `#ifdef FIXED_BUILD`).
- Calls out of the unit go through the shims `rs_cb_pl_*` of the glue (the lookups, the AI group, the object's
  virtual deinit, living_entity_create with all nine arguments from the Rust, GameTimer::SetTimeout, the Character
  members, the ai_state members, skill_is_summon, savegame::get_flag, xp_level_skill_cap, atexit, the interface, pick
  filters, camera, draw lists, sound, HUD message, the localized text, the console, DebugError); `sprintf` and
  `_stricmp` are called in the C runtime directly. Calls between the unit's functions are plain Rust calls, counted.
- The data stays C++'s, reached by name. Player is a `#[repr(C)]` mirror (0x1a0 bytes, offsets asserted on both
  sides); Character (0x8 next, 0x10 prev, 0x90 handle, 0x330 / 0x338 the living links, 0x340 flags, 0x348 ai, 0x3a0
  ai.flags, 0x510 ai.group, 0x65c hp, 0x662 ap, 0x664 level, 0x678 skill, 0x788 info), char_info (0x488, species 0x20),
  skill_info (0x48, recovery 0xc), ai_group (leader 0x48), mp_player (next 0, object 0x30) and obj (next 8, prev 0x10)
  through byte offsets asserted in `player_rust.h`.
- The members use the shared window device: the unit's member definitions become members of `Player_pl_cpp`
  (derived from Player, no data), called as `RG_CPP_REF(Player_pl_cpp, this)`; the free functions only
  `#define foo cpp_foo`. `party_lists_atexit_cleanup` is static in the unit and is not renamed: the C++
  party_lists_init registers the C++ one, the Rust party_lists_init the Rust one.

## Traps (Observed in the clang x64 assembly, 2026-12-14)

- `c->info - char_infos` (Player::init_from_character): `shr 3`, then `imul` by 0x0FE3C071 (the inverse of 145
  modulo 2^32) in 32 bits, stored as the int. The Rust does the same (`maths::char_info_index`, host-tested).
- Player::create's progression loop re-reads `progression`, `num_progression` and `Max_skills` every iteration (the
  skill store may alias as far as the compiler knows); the Rust reads them through the pointers every iteration too.
  Player::skill_unlocked_at_level reads `num_progression` once; the loop writes nothing, so either is the same.
- The skill zeroing of Player::create is one 81-byte store (`skill[3..0x53]`), the Rust a byte loop: same bytes.
- `(skill == 0x16 || skill == 0x17)` is `(skill & ~1) == 0x16`, and clang tests `Max_skills` before `game_flags`:
  pure tests, reordered; the `get_flag` calls (the only calls) are in the source's order on both sides (the
  difftest's call log checks it).
- party_remove_player's G8 test is computed without short-circuit (`setne` / `and`): same value.
- The bool parameters and globals are compared as bytes against 0 (`cmpb $0`, `testb`); `Max_skills ^= 1` is
  `xorb $1`. C++ callers only pass 0 / 1, so the Rust's `bool` parameters are sound.
- party_add_member tests `CF_DEAD` on the flags before the clear (`testb %al, %al` on the old byte); the bit is not
  cleared, so reading after (the Rust, as the source) is the same.
- In the 64-bit build Player is 0x1a0 bytes (pointers 8 bytes), GameTimer 4, Character 0x828.

## Check mode

14 functions are compared (Rust first, outermost call only), 9 are trace-only:
- **trace-only:** `cmd_max_skills` (process_command consumes the console arguments), `party_remove_player` and
  `party_remove_all` (the object's virtual deinit, the AI group, party_set_leader), `Player::create`
  (living_entity_create, the AI reset and group), `Player::init_from_character` (ai_state::reset frees the path and may
  load the boss AI; set_team; the AI group), `party_lists_atexit_cleanup` (at exit; in the check build the C++ one is
  registered, so the Rust one never runs), `party_set_leader` (interface, pick filters, camera, draw lists, sound, AI
  goals), `party_remove_member` and `party_add_member` (object and living lists, AI group, resurrection, effects, HUD).
- **compared, the snapshot:** the eight Player records (`party_list`, `player_free_list`, `player_list_other`,
  `Players`: every record there is, 3,328 bytes) for player_alloc_slot, player_clear_handle_of, party_lists_init,
  party_sort_by_species, and for set_ai_control / make_leader / drop_leader with the record itself (when not one of
  them) and its character's `ai.flags` word; `player_input` for player_alloc_slot and input_reset; the one timer
  `&p->skill_cooldown[skill]` player_start_skill_cooldown sets (wherever the unbounded index puts it);
  `party_lists_initialized`, `party_leader`, `cur_character` for party_lists_init, whose Rust side's atexit request is
  counted by the glue instead of made (`atexit requests` compared with 1; the C++ side registers the C++ cleanup as in
  the plain build). The other six (is_leader, skill_unlocked, skill_unlocked_at_level, player_from_handle,
  party_count_active) only read and are compared by result, without a snapshot.
- **No sampling:** the hottest, player_from_handle (9.6 million calls over the 49 reach runs, about 200,000 a run),
  is a walk of at most five records; its comparison takes no snapshot.
- **Nesting:** the compared functions call only lookups (living_from_handle, obj_from_handle, savegame::get_flag,
  skill_is_summon) and GameTimer::SetTimeout (writes its own timer). living_from_handle / obj_from_handle are in
  objects.cpp, which round 3 ports (module `objects`); they are pure lookups, so their Rust running inside this
  snapshot writes nothing it would need. The other way round (a merge risk, Inferred): `player_start_skill_cooldown`
  is called from `game/ai.cpp` and `game/unnamed_ai_move_0x4b1410.cpp` (round-3 modules `ai`, `ai_move`), and
  `player_alloc_slot`, `make_leader`, `drop_leader`, `party_sort_by_species` from gameplay.cpp, level_scripts.cpp and
  spells.cpp (not ported). If a module makes a caller of these compared, its snapshot must cover the Player records
  (and the timer / player_input / the character's ai.flags), or that caller must stay trace-only.
- The difftest's `--check-glue` runs the real wrappers out of the game (below).

## The function ledger and coverage

Coverage classes as in `coverage.md`: (a) ran in Rust in a repeatable scenario with an identical trace, (b) covered by
the difftest with a per-function mutant caught, (c) unverified. **Every function is (b)** (Observed 2026-12-14). For
(a), reach on the C++ build is from the game agent's `scratchpad/round3/reach.md` (49 runs); the `--rust` runs are the
lead's.

| # | Function | Port | Reach in scenarios (C++ build, reach.md) | Class |
|---|---|---|---|---|
| 0 | cmd_max_skills | trace-only | combat-skills, stealth-skills (2 calls); player-console (new) | (b); (a) pending |
| 1 | player_alloc_slot | check | 29 scenarios (156) | (b); (a) pending |
| 2 | player_clear_handle_of | check | 29 scenarios (154) | (b); (a) pending |
| 3 | party_remove_player | trace-only | 29 scenarios (156) | (b); (a) pending |
| 4 | party_remove_all | trace-only | load / exit only (47) | (b); (a) pending |
| 5 | Player::input_reset | check | 27 scenarios (296) | (b); (a) pending |
| 6 | Player::set_ai_control | check | 27 scenarios (713) | (b); (a) pending |
| 7 | Player::create | trace-only | **none** (0 calls); player-console (new) | (b); (a) pending the new scenario |
| 8 | Player::make_leader | check | 25 scenarios (199) | (b); (a) pending |
| 9 | Player::drop_leader | check | 23 scenarios (97) | (b); (a) pending |
| 10 | Player::is_leader | check | 32 scenarios (1,465) | (b); (a) pending |
| 11 | Player::skill_unlocked | check | 38 scenarios (92,485) | (b); (a) pending |
| 12 | Player::skill_unlocked_at_level | check | 31 scenarios (2,483) | (b); (a) pending |
| 13 | Player::init_from_character | trace-only | 29 scenarios (153) | (b); (a) pending |
| 14 | party_lists_init | check | load / exit only (47) | (b); (a) pending |
| 15 | party_lists_atexit_cleanup | trace-only | at exit only (47); runs after the module's exit report, so no report counts it | (b) |
| 16 | party_set_leader | trace-only | 24 scenarios (148) | (b); (a) pending |
| 17 | player_from_handle | check | 47 scenarios (9,606,664) | (b); (a) pending |
| 18 | player_start_skill_cooldown | check | combat-golems, combat-skills, stealth-skills (3) | (b); (a) pending |
| 19 | party_remove_member | trace-only | 6 scenarios (17) | (b); (a) pending |
| 20 | party_add_member | trace-only | khosani-lab (3) | (b); (a) pending |
| 21 | party_sort_by_species | check | khosani-lab (50, beyond load); player-console (new) | (b); (a) pending |
| 22 | party_count_active | check | 21 scenarios (1,348); player-console (new) | (b); (a) pending |

Counts: 23 ported (14 check mode, 9 trace-only); left in C++: the static initialisers 0x433340-0x433410 (the
GameTimer constructors of the records, the `ccmd_max_skills` constructor) and the unit's data; class (c): none.

## The difftest

`node tools/rust-player-difftest.mjs [--cases N] [--seed S] [--mutate NAME|all] [--check-glue]` (built like the
party_inventory difftest; the unit and the glue compiled with `-Datexit=difftest_atexit`, so the test logs
party_lists_init's registration and calls the C++ static cleanup through the pointer it registers; `PL_DIFFTEST_TRACE=1`
names each case on stderr, for a crash). Random worlds: the five records spread over the three lists in random order
(handles of a character, -1, stale, or a plain object's; flags; multiplayer owners; one of the four progression
tables with its full or a shorter count, or none; random cooldowns), party_leader / summon_player / cur_character /
cur_summon, eight fake characters in fake object and living rings with the sentinels, two plain objects, three AI
groups, multiplayer records, char_infos species -1..5, skill_table recoveries that overflow the `* 1000`, skill caps
including 3e9 and NaN, maximum stats 16777217 (float rounding) and 70000 (short truncation), game_flags single /
multi / both / none with solo mode and leader sound, Max_skills, All_summons, the console globals and the command's
argument type; the progression tables randomised (Max_skills rewrites them) and restored per case. Worlds for the
functions that dereference every member (remove player / all / cleanup, set_leader, remove / add member) hold only
living members. Compared per case: the return value, the records, the unit's globals and tables, characters,
objects, groups, multiplayer records, sentinels, char_infos, skill_table, hud_target_mode, the console buffer, and the
ordered call log of every mock.

Results (Observed 2026-12-14): 0 differences in 100,000 cases (seed 1, 1.3 s) and 300,000 (seed 7). `--mutate all`
(20,000 cases each): 23 of 23 caught; the thinnest: cmd_max_skills 8 differences in 832 calls (only the toggle
branch), skill_unlocked 17 in 908 (0x17 with Max_skills off, single player and the flag clear), party_sort_by_species
24 in 853 (a Flece-species member in the party).

`--check-glue`: 0 differences in 100,000 cases, 0 counted by the wrappers. `--check-glue --mutate all`: the wrappers
counted differences for 13 of the 14 compared functions at 20,000 cases (48 to 11,371); `Player::skill_unlocked` at
100,000 cases (9: its mutant mostly changes the call log, which this mode does not compare, not the result); the 9
trace-only ones are expected NOT CAUGHT there (so that run exits 1).

## What the lead must run

- Out of game (done here, Observed): `node tools/rust-player-difftest.mjs` (0 differences), `--mutate all` (23 of
  23), `--check-glue`, `--check-glue --mutate all` (see above).
- In the game: the reach scenarios plain against `--rust` and `--rust-check`, and the new
  `tools/repro/player-console.txt` (pt-09; written, not run: check that the two `[ConsoleKeys]` bindings from `#ini`
  lines take, and that `character Joseph` replaces the leader: Player::create has 2 Rust calls in the `--rust` exit
  report). Look for `rust player: ... differs` lines in the `--rust-check` logs and the NOT CALLED lines (expected
  NOT CALLED in both builds' reports: `party_lists_atexit_cleanup`, which runs after the report; `Player::create`
  without the new scenario).
- A request (shared file): `tools/rust-player-difftest.mjs` belongs in `docs/tools.md` (AGENTS.md), which this agent
  may not edit.

## Open

- The empty-free-list path of player_alloc_slot (DebugError) is not run by the difftest (DebugError exits); it is the
  same loop on both sides by reading.
- `party_lists_atexit_cleanup` is class (b) only: no exit report can count it (Inferred: party_lists_init runs at
  game start, before the first frame registers the report's atexit handler, so the cleanup runs after the report,
  LIFO) and the state trace ends before exit.
- Merge risks: see "Nesting" above (ai / ai_move calling player_start_skill_cooldown).
