# conversation: round 5 notes (2026-12-15)

*Renumbered at the merge (2026-12-15): D27530-D27533 are now D27216-D27219, in DECISIONS.md; this page uses the new numbers ("to renumber at merge" below is the text as written).*

Module `conversation`: the units `src/decomp/game/conversation.cpp` (Sum.exe 0x4d7b30-0x4d87ce: the conversation
object `conversation_db`, its speakers and topics, the offered-topic list, the topic state in the savegame) and
`src/decomp/game/conversationctl.cpp` (0x4d87d0-0x4db249: the running conversation `conversation_active`, the
walk-up, the conversation camera, the talk animations, topic selection, the end, and three console commands).
55 compiled functions with code of their own (plus the compiler's static initialisers and the empty slot destructor);
51 ported, 4 left in C++.

Files: `src/rust/pathfinding/src/conversation.rs` (the Rust), `src/decomp/modern/rust_conversation.cpp` (the glue: the
shims, the public names, check mode, the report), `src/decomp/include/engine/rust/conversation_rust.h` (layout asserts,
declarations, the three window classes), the rename windows in the two units, the difftest
(`tools/rust-conversation-difftest.mjs`, `src/rust/pathfinding/src/conversation/difftest.cpp`, `difftest_root.rs`), one
scenario (`tools/repro/conversation-apothecary.txt`, queued for the game agent, not run by the porter).

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read, base 3dfb832 checked, Sum.exe and hybrid-addrs.txt copied) | 21:25 |
| End of the pre-port check (fix commit 6f36e23) | 21:33 |
| First build of the Rust (cargo build of the crate) | 21:45-21:46 |
| Glue, windows, difftest written; difftest first built (a crash in the world generator: a placeholder topic without text, fixed) | 21:46-22:05 |
| Difftest: 0 differences in 100,000 cases; mutants 50 of 51, one replaced (open_dialogue's state store is overwritten by select_topic), then 51 of 51 | 22:10-22:13 |
| `--rust`, `--rust-check`, plain x64, `--config fixed` links and the strict sweep of both units (one build slot) | 22:13-22:27 |
| End | 22:30 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-5)

**Open functions (Observed, 2026-12-15).** In `vc6-matches.txt` 49 of the units' 54 listed functions match; five
differ, and they are the five tagged `likely` or `unsure` that have code: `conversation::restore_state` 0x4d84d0
(likely), `conversation_controller::camera_compute_shot` 0x4d8f50 (unsure), `camera_blend` 0x4d9ad0 (likely),
`camera_update` 0x4d9d90 (likely), `frame` 0x4da010 (likely). The slot destructor (likely) has no code of its own
(folded into `empty_function`); `conversation_speaker::release` (unsure: its name) is empty.

**Read against the disassembly (Observed, `node tools/asm.mjs fn`; the 64-bit side read in the clang x64 assembly
of the unit, `-S -O2 -ffp-eval-method=double`):**
- `restore_state`: the same calls (the speaker bit, then the four topic bits 0-3 in order), the same masks (0x8 on
  the 16-bit speaker flags; 0x1, 0x8, 0x20 on the topic word) and the greeting store. No behavioural difference.
- `camera_update`: the same branch structure, the same option test (flag 1, option 1, option 2 without flag 8). One
  difference in kind: the binary compares the unrounded `1 - remaining / total` with 1 (fcomp at 0x4d9f1f, the rounded
  value stored before it); the C++ compares the rounded float. They can differ only when the quotient is below 2^-25,
  which needs a move time of more than 2^25 ms; the times are 16-bit (Inferred: no difference in the game).
- `camera_blend`: the easing and the axis-angle steps as the C++; **D27216** below.
- `camera_compute_shot`: the four branches, the side choice, the shot cut and the timer reads as the C++. The vector
  operators of the binary are out of line (each component rounded), as the 64-bit build's inline ones; **D27217**
  below. The unused `out.pos - chosen` is in the binary (0x4d99f4).
- `frame`: the switch, the walk-up, the slide, the give-up path and the tail as the C++; **D27218** and **D27219**
  below.

**C++ fixes (one commit, 6f36e23; `MODERN_BUILD` only, so the VC6 bytes are unchanged: strict sweep of both units
0 lost, Observed). D numbers "round 5, conversation, to renumber at merge":**
- **D27216** (`camera_blend`): the binary multiplies `axis_b` by the unrounded `1 - t` (0x4d9c29-0x4d9c4f: fsub, then
  fst and the three products from the register) and adds z's two products unrounded (0x4d9c7c); the angle uses the
  rounded `1 - t` (fst 0x4d9c37, read 0x4d9ca4). The 64-bit build rounded `1 - t` (the float parameter of the vector
  operator) and every product, and used the unrounded `1 - t` for the angle (double evaluation).
- **D27217** (`camera_compute_shot`, the 0x1000 and the default branch): the binary rounds the speaker's height times
  0.75 to float (fstp 0x4d90d5, 0x4d97a6: the call that follows spills it); the 64-bit build kept it in double.
- **D27218** (`frame`, the walk-up point): the binary keeps the radius sum on the x87 stack (0x4da646, 0x4da64c, no
  store) for the three products, rounds the x and y products and adds the z product to `target.z` unrounded
  (0x4da666, 0x4da68e). The 64-bit build rounded the radius (a float local) and every product.
- **D27219** (`frame`, the slide): the quotient stays on the x87 stack for both products (0x4da2bd-0x4da2d1); vector2's
  `float * vector2` of the 64-bit build rounded it (the parameter). This one moves the player in the 64-bit build.

These four change the plain 64-bit build (the camera during conversations, the walk-up point, the slide), so the
merged plain build differs from the plain before it in conversation scenarios (Inferred).

**Open, not fixed (compare-only, Inferred negligible):** the binary compares several unrounded values with a
threshold where the 64-bit build compares the rounded float: `len < 0.05f` (vector2::len returns the unrounded sqrt,
0x4da271), `distance(...) < 0.75f` and the second distance in the slide test (0x4da798, 0x4da7d0),
`(pos_b - view).len_sq() < dist_a` (0x4d994a), `fabsf(angle_a - angle_b) > PI` (0x4d9bf7), the dot sign (0x4d9b8e),
and the keep-facing test of `frame` (0x4da170-0x4da1b1: the centre's x unrounded, the differences unrounded, summed
z, y, x, compared unrounded with 0.1f). Each differs only when the value is within a rounding step of the threshold.

**Undefined behaviour of the original, settled:**
- `camera_compute_shot` never writes `side.y` (the binary writes +0x54 and +0x5c only; the clang x64 build leaves
  48(%rsp) unwritten too, Observed in its assembly) and normalises the vector, so the camera side reads stack
  garbage in Sum.exe and in the plain 64-bit build. **Under `RUST_CONVERSATION` both sides use 0.0** (a line in the
  C++ under the define, the Rust's initial value), so the `--rust` and `--rust-check` C++ differs from plain there,
  as round 3's character_instance and ai_combat do. The Rust counts every read (event `side.y reads`). Whether the
  plain build's garbage is ever large is Unknown; a nonzero side.y tilts the shot's side vector, so plain against
  `--rust` traces can differ in the camera (`c`) in conversation scenarios. **Owner decision wanted:** give plain the
  same 0.0 (a FIXED_BUILD fix, with a bug id) or leave it.
- The `+Remove initial topic:` loop of `apply_topic_effects` steps with the outer entry's next pointer (a game bug,
  kept in both): it hangs when the removed topic is the hail topic, the topic has `+Add initial topic:` entries and
  another `+Remove initial topic:` entry follows. Both sides hang the same way; the difftest's worlds keep that list
  to one entry.
- The text box ring indexes `(first + i) % 64` have no bound check in the C++; the Rust uses the same address
  arithmetic. `add_name` writes `names[name_count]` without a bound (128 entries); the Rust too.
- `cmd_dialogue_make_topic_*` copies `next_arg` (char[256]) into an `_alloca` buffer of its length: the Rust copies it
  into a 257-byte stack buffer (any string the 256-byte array holds).

**Step 4 (dual calls against the original): request to the lead.** Of the five non-matching functions, three keep
their state in the conversation records and the controller, which the checker can copy:
- `camera_blend` 0x4d9ad0 (pure: three poses and t; writes `*out`) and `camera_compute_shot` 0x4d8f50 (reads the two
  characters, `camera_view_pos` and the camera timer, writes the controller 0x25464b0, 0x27c bytes), on
  `testsaves/playthrough/pt-03-lenele-arrival.sav` with `talkto Apothecary` (the scenario's first conversation; the
  camera moves in at about frame 430-800). These test the VC6 code only: D27216-D27217 are 64-bit only.
  `camera_compute_shot` reads side.y uninitialised: on the original both copies read the same stack garbage only if
  the checker's frames line up, so a difference in `shot` alone may be that.
- `restore_state` 0x4d84d0 (reads the savegame, writes the speakers' and topics' flags in the pool at
  `conversation_db` +0x210's block): at a level load with conversation data (any level entered a second time).
Struck: `camera_update` and `frame` (they push and pop the camera's state stack, set the view, and give the AI goals,
walk orders and moves: state the checker cannot copy and run twice).

## The function ledger

Classes: (a) reached by a scenario in Rust; (b) covered by the difftest with a mutant caught; (c) unverified. The
reach table of round 5 (`scratchpad\round5\reach.md`, preliminary, 40 scenarios, 22:15) reaches 46 of the 51 on the
C++ build; the five it does not reach are `set_topic_available`, `topic_talker` and the three console commands
(Observed). The (a) column below names where a scenario is expected to run the function in Rust (Inferred until the
lead's plain-against-`--rust` runs); `conversation-apothecary` is written for four of the five.
Every function has a caught mutant (51 of 51, Observed 2026-12-15).

| # | Function | Ported | Coverage |
|---|---|---|---|
| 0 | `conversation::alloc_storage` 0x4d7c20 | trace-only (pool blocks) | (a) at GameInit; (b) |
| 1 | `conversation::clear` 0x4d7c70 | check mode | (a) every level load; (b) |
| 2 | `conversation::free` 0x4d7ca0 | trace-only (pool release) | (b); (a) at exit |
| 3 | `conversation::add_speaker` 0x4d7cc0 | check mode | (a) level load (the parser); (b) |
| 4 | `conversation::alloc_speaker` 0x4d7ce0 | check mode | (a) level load; (b) |
| 5 | `conversation::alloc_topic` 0x4d7d10 | check mode | (a) level load; (b) |
| 6 | `conversation::set_speaker` 0x4d7d50 | check mode | (a) `conversation-apothecary`, `inventory-shop`; (b) |
| 7 | `conversation::clear_speaker` 0x4d7e10 | check mode | (a) as 6; (b) |
| 8 | `conversation::set_topic` 0x4d7e40 | trace-only (quest journal) | (a) as 6; (b) |
| 9 | `conversation::select_greeting` 0x4d7e90 | trace-only (calls 8) | (a) as 6; (b) |
| 10 | `conversation::apply_topic_effects` 0x4d7eb0 | trace-only (quest journal) | (a) as 6; (b) |
| 11 | `conversation::has_speaker` 0x4d80c0 | check mode | (a) every frame with characters on screen (render_scene); (b) |
| 12 | `conversation::has_speaker_hash` 0x4d8100 | check mode | (b) |
| 13 | `conversation::first_topic` 0x4d8140 | check mode | (a) as 6; (b) |
| 14 | `conversation::next_topic` 0x4d8170 | check mode | (a) as 6; (b) |
| 15 | `conversation::add_name` 0x4d81a0 | check mode | (a) level load; (b) |
| 16 | `conversation::find_name` 0x4d81d0 | check mode | (a) level load; (b) |
| 17 | `conversation::set_topic_available` 0x4d8220 | check mode | (a) `conversation-apothecary` (console) and level scripts; (b) |
| 18 | `conversation::find_speaker` 0x4d82b0 | check mode | (a) every frame (render_scene); (b) |
| 19 | `conversation::load` 0x4d82f0 | trace-only (parser, savegame) | (a) level load; (b) |
| 20 | `conversation::save_state` 0x4d8390 | trace-only (savegame) | (a) at a level change or save; (b) |
| 21 | `conversation::save_topics` 0x4d83a0 | trace-only (savegame) | (a) as 20; (b) |
| 22 | `conversation::restore_state` 0x4d84d0 | check mode | (a) a level entered again; (b) |
| 23 | `conversation::build_topic_list` 0x4d8620 | check mode | (a) as 6; (b) |
| 24 | `conversation::remove_topic_entry` 0x4d86f0 | check mode | (a) as 6; (b) |
| 25 | `conversation::farewell` 0x4d8760 | check mode | (a) a conversation back at its topics; (b) |
| 26 | `conversation_controller::add_talker` 0x4d8880 | check mode | (a) as 6; (b) |
| 27 | `conversation_controller::topic_talker` 0x4d8900 | check mode | (a) as 25; (b) |
| 28 | `conversation_controller::line_talker` 0x4d8940 | check mode | (a) as 6; (b) |
| 29 | `conversation_controller::update_talk_anims` 0x4d8a90 | trace-only (moves) | (a) as 6; (b) |
| 30 | `conversation_slot::reset` 0x4d8cc0 | check mode | (a) as 6 and at start; (b) |
| 31 | `conversation_controller::open_dialogue` 0x4d8db0 | trace-only (interface) | (a) as 6; (b) |
| 32 | `conversation_controller::camera_capture` 0x4d8e10 | check mode | (a) as 6; (b) |
| 33 | `conversation_controller::camera_compute_shot` 0x4d8f50 | check mode | (a) as 6 (dialogue camera on); (b) |
| 34 | `conversation_controller::camera_blend` 0x4d9ad0 | check mode | (a) as 33; (b) |
| 35 | `conversation_controller::camera_update` 0x4d9d90 | trace-only (camera stack, view) | (a) as 6; (b) |
| 36 | `conversation_controller::frame` 0x4da010 | trace-only (AI, moves, positions) | (a) every frame; (b) |
| 37 | `character_has_ai_goal_10` 0x4da860 | check mode | (a) as 6; (b) |
| 38 | `conversation_controller::camera_begin` 0x4da890 | trace-only (camera, AI, scripts) | (a) as 6; (b) |
| 39 | `conversation_controller::end_cleanup` 0x4daa70 | trace-only (AI, shop, interface) | (a) as 6; (b) |
| 40 | `conversation_controller::choose_topic` 0x4dabb0 | trace-only (calls 8, 45) | (a) `conversation-apothecary`, `inventory-shop`; (b) |
| 41 | `conversation_controller::request_end` 0x4dabf0 | trace-only (calls 44) | (b) |
| 42 | `conversation_controller::reset_state` 0x4dac10 | check mode | (b) |
| 43 | `conversation_controller::is_idle` 0x4dac20 | check mode | (a) every frame; (b) |
| 44 | `conversation_controller::end` 0x4dac30 | trace-only (shop, interface) | (a) as 40; (b) |
| 45 | `conversation_controller::select_topic` 0x4dacb0 | trace-only (text box, actions) | (a) as 6; (b) |
| 46 | `conversation_controller::load_for_level` 0x4daef0 | trace-only (calls 19) | (a) level load; (b) |
| 47 | `conversation_begin` 0x4daf50 | trace-only (AI, status effects) | (a) as 6; (b) |
| 48 | `cmd_dialogue_make_topic_available` 0x4db010 | trace-only (console) | (b) |
| 49 | `cmd_dialogue_make_topic_unavailable` 0x4db100 | trace-only (console) | (a) `conversation-apothecary`; (b) |
| 50 | `cmd_dcamera` 0x4db1f0 | trace-only (console, options) | (a) `conversation-apothecary`; (b) |

Left in C++ (4), with the reason: the constructors `conversation::conversation` 0x4d7b80,
`conversation_controller::conversation_controller` 0x4d8ce0 and `conversation_slot::conversation_slot` 0x4d8ca0
(constructors; they call the public `clear` and `reset`, so those run in Rust from the static initialisers on), and the
empty `conversation_slot::~conversation_slot` (a destructor, folded into empty_function). The empty
`conversation_speaker::release` (no address of its own, D18000) is not called by the Rust (it does nothing).

Counts: 51 ported (28 check mode, 23 trace-only), 4 left in C++. Coverage: every function class (b) (difftest, mutant
caught); 46 reached on the C++ build by the preliminary survey, so class (a) once the lead's `--rust` runs are
identical; `set_topic_available`, `cmd_dialogue_make_topic_unavailable` and `cmd_dcamera` (a) only if
`conversation-apothecary` runs; `topic_talker` and `cmd_dialogue_make_topic_available` (b) only. None (c).

**Why these 23 are trace-only.** Each changes the world through code a snapshot cannot hold: the quest journal
(`apply_topic_effects` and its callers), the dialogue table parser and the savegame, the pool's blocks, the interface
screens and the text box, the conversation actions (level script code), the camera's state stack and the view, the
characters' moves, AI goals, positions and status effects, script objects, the shop, the console. The 28 compared
ones snapshot `conversation_db`, its pool's record block (128 KB, so `RG_SNAP_BYTES` is 0x24000 in this glue),
`conversation_active`, the topic box and `dialogue_selected_topic`; their callees outside the units only read (the
savegame's bit reads, the speaker and topic finders, the vector and matrix helpers, the timers, `goal_find`) or write
inside the snapshot (the pool, the topic box; `localize_topic_name`'s buffer is rewritten with the same text). No
compared function draws random numbers. Other modules' Rust runs nested only through the vector and matrix helpers
and `goal_find`, which write nothing outside the snapshot (Inferred from their notes).

## Traps (Observed in the 64-bit assembly and the difftest)

- The float semantics as in every module: f64 for an expression of more than one operation, rounded at stores,
  arguments and returns; a vector3 operator is one f32 operation per component.
- `matrix43(rot).transform((0, 0, 1))` is written out (`0 * r + 0 * u + 1 * f + 0` per component, in double): IEEE
  forbids folding `0 * x`, so both compilers keep the same operations.
- The species constants of the line kinds are Joseph 0, Jekhar 1, Flece 2, Rosalind 3 (characterinfo.h), not the
  order of the CLINE_* kinds.
- The difftest's own trap: the mutant of open_dialogue's `state = 1` was not caught (select_topic always overwrites
  the state); the busy bit is the mutant now.
- `is_idle` is hot (about 575,000 calls in the 4,800-frame walk of the survey): its check-mode snapshot is the
  controller's state alone; the other compared functions snapshot only the parts they can write (S_DB, S_POOL,
  S_ACTIVE, S_BOX in the glue).

## Check results

All Observed 2026-12-15 on this branch:
- `cargo test --release`: 134 passed (4 of them this module's).
- Difftest `node tools/rust-conversation-difftest.mjs`: 100,000 cases (1,877 to 2,066 per function), 0 differences;
  `--mutate all`: 51 of 51 caught (26 to 3,000 differences in 3,000 calls of the function).
- Links: `--config experimental --compiler clang --arch x64` with `--rust`, with `--rust-check`, and plain; and
  `--config fixed` (VC6): unresolved 0, multiply defined 0 each; the three x64 exes wrote their `.addr`.
- `VC6_STRICT=1 node tools/vc6-sweep.mjs --only conversation --check src/decomp/vc6-matches.txt`: 49 matched, 0 lost
  (after the fix commit and again after the windows).
- Not run (the porter does not run the game): check mode in the game, the scenario.

## What the lead must run

- `node tools/rust-conversation-difftest.mjs` and `--mutate all` (through the build lock).
- The scenario `conversation-apothecary` (queued) plain against `--rust` and `--rust-check`; also `inventory-shop`
  (the shop conversation) and any scenario with a `talkto`. Expect plain against `--rust` to differ in the camera
  during conversations if the plain build's `side.y` garbage is not 0 (see above); the `--rust` and `--rust-check`
  builds should be identical to each other.
- Step 4: the dual-call request above.
- At the merge: renumber D27216-D27219 into DECISIONS.md (entries to write from the text above).
