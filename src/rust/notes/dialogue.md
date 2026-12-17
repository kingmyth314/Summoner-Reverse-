# dialogue: round 8 notes (2026-12-17)

Module `dialogue` of round 8 (`round8-plan.md`, lane 4): the conversation screen (screen 13) in Rust.

Units: `game/unnamed_dialogue_box_0x4d6660.cpp` (Sum.exe 0x4d6660-0x4d7b2f: the text box, the topic list, their line
and entry records, the free helpers), `game/new_dialogue.cpp` (0x408d80-0x4099ac: the panel) and
`game/unnamed_dialogue_table_0x4feb50.cpp` (0x4feb50-0x500a22: the conversation records' small members and the
`_dlg.tbl` parser). 62 compiled functions (reach-r6.md); 57 ported, 5 left in C++.

Files: `src/rust/pathfinding/src/dialogue.rs` (the Rust), `src/decomp/modern/rust_dialogue.cpp` (the glue: shims,
public names, check mode, report), `src/decomp/include/engine/rust/dialogue_rust.h` (layout asserts, the reference
classes, declarations), the rename windows in the three units, the difftest (`tools/rust-dialogue-difftest.mjs`,
`src/rust/pathfinding/src/dialogue/difftest.cpp`, `difftest_root.rs`).

## Times (Observed, from the clock, 2026-12-17)

| Step | Time |
|---|---|
| Start (base 35732b76 fast-forwarded, Sum.exe and hybrid-addrs.txt copied) | 06:51 |
| End of the pre-port check (two C++ fixes committed: e7209221 07:00, 66a3102d 07:02) | 07:04 |
| First build of the Rust (cargo build / cargo test of the crate) | 07:11 |
| Glue, header, windows; `--rust` link (unresolved 0, multiply defined 0) | 07:13-07:22 |
| Difftest: 0 differences in 57,000 cases (after two fixes in the test's own world) | 07:28 |
| First `--mutate all`: 55 of 57 (two boundary mutants missed; the test strengthened) | 07:29-07:34 |
| Advisor review: counters into the inner functions, sounds swallowed in dry mode, arrow cases (3efcbd92) | 07:40-07:45 |
| Strict sweep after the windows (55 matched, 0 lost); full difftest 285,000 cases, 0 differences | 07:52 |
| Links: `--rust-check`, settled, the two plant exes, `--rust` / `--rust-check` again from 3efcbd92 | 07:46-08:18 |
| Final `--mutate all`: 59 of 59 caught; game acceptance results in | 08:25 |
| Plain x64 and VC6 `--config fixed` linked; end | 08:33-08:36 |

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed, 2026-12-17).** `vc6-matches.txt`: 55 of the units' 59 listed functions match; four
differ, all tagged `likely` or `unsure`: `dialogue_frame` 0x409000 (likely), `dialogue_box::draw` 0x4d7680 (likely),
`dialogue_topic_list::draw` 0x4d7930 (likely), `conversation::parse_table` 0x4fee50 (unsure). `conversation_topic::add_line`
(likely) has no address of its own (folded into `add_topic` 0x4fec50 by the linker, D5309). The strict sweep of the
three units: 55 matched, 0 lost (before and after the fixes).

**Step 2, reading against the disassembly** (`node tools/asm.mjs fn`, and the clang x64 assembly of each unit,
`-S -O2 -ffp-eval-method=double` with the experimental defines):
- `dialogue_frame`: the binary's branches, calls and their order match the C++ (Esc and the close button, the mode
  update, case 1's "more" / end, case 3's hover loop with `entry[i].height` (not the ring index, a game quirk kept), the
  arrows with `first > 0` / `last < count - 1`, the tail). The scroll compares are `fild int; fcomp float` (exact in
  double, as clang's `cvtsi2sd` / `cvtss2sd`). No behavioural difference.
- `dialogue_box::draw` / `dialogue_topic_list::draw`: the binary multiplies the elapsed ms by 1/7 (0x581c74) and adds the
  product to the scroll **without a store** (0x4d76bd / 0x4d796d: `fmul`, then `fadd` / `fsubr`, `fst`). The 64-bit
  build rounded the step to a float local first (`cvtsd2ss`), so the scroll animation took other values: **D28440**
  below. After the `fst` the binary compares the unrounded sum with the target, the 64-bit build the rounded one;
  rounding is monotone and the clamp writes the target either way, so the result is the same (open, no effect). The
  visibility test `(float)height + top + scroll >= 0` is `fild; fiadd; fadd` in the binary, exact in double as clang's.
- `parse_table` (stays C++): read in outline: every branch's calls and constants in the C++'s order (`$Character:`,
  `has_speaker`, `find_name`, the move times, `+Flags:` through `parse_cflags`, `+Topic:`, the hash check, `+Shop` /
  `+Hidden`, the six line kinds, the fourteen action kinds (the "+Unhide by item:" and "+Hide by item:" tails merged in
  the binary at 0x4ff8f4), the references, `+Farewell`). Not read instruction by instruction (it is not ported; levels48
  loads every table through it).
- **The 64-bit records (found reading the clang assembly of new_dialogue.cpp):** `conversation_node`, the view
  new_dialogue.cpp has of the speaker and the topic, puts the flag word at +4, where the 32-bit records have it. In the
  64-bit records +4 is the high half of the `next` pointer (the flags are at +8: conversation_rust.h asserts it), and the
  exe is linked below 2 GB, so the 64-bit build read 0: **D28441** below.

**C++ fixes (each its own commit; `MODERN_BUILD` only, so the VC6 bytes are unchanged: the strict sweep stays 55 matched,
0 lost). D numbers "round 8, dialogue, to renumber at merge":**
- **D28440** (e7209221): the two box drawers keep the step in double (`double step = elapsed * (double)SPEED;`), so the
  sum is rounded once, at the store, as in the binary.
- **D28441** (66a3102d): new_dialogue.cpp tests `conversation_db.speaker->flags & CFLAG_NO_ABORT`,
  `conversation_db.topic->farewell` and `->shop` under `MODERN_BUILD` (macros `DLG_NO_ABORT`, `DLG_FAREWELL`,
  `DLG_SHOP`; without the define the old expressions, byte-identical). Before: Esc and the close button ignored
  Cflag_NoAbort, and a farewell or shop topic ended at once (`request_end`) instead of offering "end" (Inferred from the
  code; not run).

Both change the plain 64-bit build: every conversation of a plain exe built before them differs from one built after
(Inferred). The lead and the game agent must build plain and the settled reference from this branch.

**Step 3, undefined behaviour of the original, and what the Rust builds do:**
- `line_fits((first + count - 1) % 64)` with an empty text box (dialogue_frame and dialogue_draw in mode 1, e.g. the frame
  after dialogue_init) reads record -1: in the 32-bit layout the box's `w` and `lines`, in the 64-bit one the scroll's
  bits and `w`. The values differ by layout, the result is "does not fit" in both for any box wider than its page
  (Inferred). The Rust reads the same bytes as the 64-bit C++ (raw pointer arithmetic). Open; not a never-written read.
- The stack rows of the two record drawers (`char wrapped[16][100]`, `segment[100]`, `int seg[32]`) have no bound in the
  C++. The Rust's buffers are larger (rows of 0x400 bytes, 2048 segment slots) and it counts the cases the C++ would
  overflow (events `row overflow`, `segment overflow` in the report). The labels' `strcpy` (0x80 bytes) and
  `dialogue_title`'s (64) have no bound either; the Rust copies the same way.
- The rings `(first + i) % 64`, `entry[i]` in dialogue_frame / dialogue_draw, `pos[resolution_index]`,
  `ui_bitmap_suffix_tga[ui_hires]`: raw pointer arithmetic, no checked index, as the C++.
- No never-written read found: no settle site added (`SETTLE_UNINIT` builds the units unchanged).

**Step 4 (dual calls against the original): request** in `R8\dual\requests.md`: `dialogue_frame` 0x409000 on
`testsaves/playthrough/pt-03-lenele-arrival.sav` (conversation-apothecary or writer-dialogue-*), frames with the panel open
and no click; state = new_dialogue's .bss 0x5bc418-0x5bc490, the two boxes, `dialogue_selected_topic`. **Struck:** the
two box drawers (they draw and read the clock: a second run draws twice and steps the scroll by another elapsed time;
their step is in the difftest, two mutants) and `parse_table` (reads a file through TextFile and allocates in the
conversation pool; not ported).

**The scope ledger.** No function of the three units is out of scope (none is multiplayer-only or editor-only; every one
has a caller in the source, read 2026-12-17). Four were never reached in reach-r6.md; `R8\reach-update.md` (round 8)
reaches `alloc_label` (the red "<Quest Journal Updated>" line, writer-ls-* scenarios) and `scroll_next_page` (a long
answer and "more", 20 writer-ls-* scenarios). Still never reached: `free_label` (needs a full ring of 64 lines with a
kind-1 line at its head) and `push_clear_important` (parse_table calls it only for a `+Clear important` entry; no table
the scenarios load has one, Inferred from the reach).

## The port

Data stays C++'s (the boxes, colours, the "more" / "end" slots, `dialogue_selected_topic`, the panel's table, records,
title, mode and built flag, the records). The panel's nine position tables were `static const` (internal linkage):
under `RUST_DIALOGUE` they are `extern const` (`DLG_RDATA`), so the Rust reads the same data. The parser's two inline
helpers are public under `RUST_DIALOGUE` (`DLG_INLINE`), so parse_table calls the glue's names.

**Virtual calls:** the window device (README, "Shared helpers"); clang builds the vtables from the unchanged class
declarations, so `reset`, `draw`, `layout` and the records' `draw` slots point at the glue's definitions. The Rust makes
the C++'s virtual calls through the object's vtable (set_rect's `reset`, add_text's and add's `layout`, the box drawers'
record `draw`): they reach the same glue forwarders. Calls of non-virtual members and of virtuals on the two global boxes
(which clang devirtualises) go to the Rust functions directly.

**Build branches (the 64-bit player build's):** `FIXED_BUILD` K292 ConversationHover, two sites in
`dialogue_topic_entry::draw` ("more" / "end" hover tests the mouse y): the fixed form ported. The widescreen wrappers
(`experimental/ui_shift.h`: `gr_string`, `gr::set_clip`, `gr_get_clip`, `mouse_get_pos` become `ui_gr_string`,
`gr::ui_set_clip`, `ui_gr_get_clip`, `ui_mouse_get_pos`): the glue's shims call the wrappers under `FIXED_BUILD`, so the
draw hash sees the Rust's draws (`ui_mouse_get_pos` writes `game_mouse_z` from a draw function, as the C++). `MODERN_BUILD`:
D28440 (two sites) and D28441 (one macro set). `POOL64` (parse_table's pools, C++). No `EXPERIMENTAL_BUILD` site.
**Widgets:** the screen uses none.

**PTR32 fields:** `dialogue_line::text` and `dialogue_action::name` / `flag` are 4 bytes in the 64-bit layout (clang's
`__ptr32 __uptr`): the Rust stores the low 32 bits and zero-extends on read (`free_label`'s compare included). The asserts
in dialogue_rust.h and dialogue.rs check the sizes.

### Function ledger

Check mode (`--rust-check`), outermost call only: compared = Rust on a snapshot of the units' memory (both boxes,
`dialogue_selected_topic`, the panel's title, buttons, built flag and mode; plus the records a member writes: `this`,
its argument, the list's tail; parse_cflags and the helpers also the TextFile object and their out arguments), the
snapshot written back, the C++, results and bytes compared, the game keeps the C++'s. **Dry** = compared with the Rust
in dry mode: the shims that act on the world (end_cleanup, request_end, choose_topic, the HUD message, TextFile::Close,
the interface screen) only record that they were asked; if the Rust asked, the snapshot is written back and the C++
runs alone (a C++ call, not a compared one): the Rust is its own predictor. Sounds are swallowed in dry mode without a
record (they change nothing the comparison reads; the C++ side plays them once), so the hover, the arrows and the
"more" paging of dialogue_frame are compared too (advisor review, 2026-12-17; the first version skipped every call
that played a sound). Trace-only = not run twice (they
draw, load bitmaps, or open screens); the draw hash, `GrTrace` and the state hash compare them across builds.

| # | Function | Address | Check mode | Coverage |
|---|---|---|---|---|
| 0 | dialogue_line::split_quotes | 0x4d68c0 | compared | (a); (b) |
| 1 | dialogue_box::layout | 0x4d69d0 | compared | (a); (b) |
| 2 | dialogue_box::alloc_label | 0x4d6a20 | compared | (a) writer-ls-* (reach-update); (b) |
| 3 | dialogue_box::free_label | 0x4d6a50 | compared | (b) only: a full ring with a kind-1 head |
| 4 | dialogue_topic_list::layout | 0x4d6a90 | compared | (a); (b) |
| 5 | dialogue_line::init | 0x4d6ad0 | compared | (a); (b) |
| 6 | dialogue_line::draw | 0x4d6b80 | trace-only (draws) | (a); (b) |
| 7 | dialogue_topic_entry::init | 0x4d6de0 | compared | (a); (b) |
| 8 | dialogue_topic_entry::draw | 0x4d6e70 | trace-only (draws) | (a); (b) |
| 9 | dialogue_box_base::reset | 0x4d7140 | compared | (a); (b) |
| 10 | dialogue_box_base::set_rect | 0x4d7160 | compared | (a); (b) |
| 11 | dialogue_box::add_text | 0x4d7190 | compared | (a); (b) |
| 12 | dialogue_box::first_visible_line | 0x4d7410 | compared | (a); (b) |
| 13 | dialogue_box::last_visible_line | 0x4d7480 | compared | (a); (b) |
| 14 | dialogue_box::scroll_next_page | 0x4d74f0 | compared | (a) writer-ls-* (reach-update); (b) |
| 15 | dialogue_box::line_fits | 0x4d7600 | compared | (a); (b) |
| 16 | dialogue_box::reset | 0x4d7650 | compared | (a); (b) |
| 17 | dialogue_box::draw | 0x4d7680 | trace-only (draws; steps the scroll and its timer) | (a); (b) |
| 18 | dialogue_topic_list::add | 0x4d7800 | compared | (a); (b) |
| 19 | dialogue_topic_list::item_visible | 0x4d78b0 | compared | (a); (b) |
| 20 | dialogue_topic_list::item_y | 0x4d7900 | compared | (a); (b) |
| 21 | dialogue_topic_list::reset | 0x4d7920 | compared | (a); (b) |
| 22 | dialogue_topic_list::draw | 0x4d7930 | trace-only (as 17) | (a); (b) |
| 23 | dialogue_topic_box_reset | 0x4d7ab0 | compared | (a); (b) |
| 24 | dialogue_topic_box_add_kind3 | 0x4d7ac0 | compared | (a); (b) |
| 25 | dialogue_screen_open | 0x4d7ae0 | trace-only (screen 13) | (a); (b) |
| 26 | dialogue_screen_close | 0x4d7b00 | trace-only (screen 0) | (a); (b) |
| 27 | dialogue_show_line | 0x4d7b10 | compared | (a); (b) |
| 28 | dialogue_load_bitmaps | 0x408d80 | trace-only (bm_load, progress) | (a); (b) |
| 29 | dialogue_init | 0x408f90 | compared | (a); (b) |
| 30 | dialogue_leave | 0x408fe0 | dry | (a); (b) |
| 31 | dialogue_frame | 0x409000 | dry | (a); (b) |
| 32 | dialogue_draw | 0x409650 | trace-only (draws; also adds the "more" / "end" entry, sets the entries' states and the built flag: mixed, the drawing decides) | (a); (b) |
| 33 | dialogue_mouse_in_panel | 0x409980 | compared | (a); (b) |
| 34 | conversation_speaker::init | 0x4feb50 | compared | (a) level loads; (b) |
| 35 | conversation_speaker::find_topic | 0x4feb80 | compared | (a); (b) |
| 36 | conversation_speaker::refresh_topic_flags | 0x4febe0 | compared (every topic's flag word) | (a); (b) |
| 37 | conversation_topic::init | 0x4fec10 | compared | (a); (b) |
| 38 | conversation_speaker::add_topic | 0x4fec50 | compared | (a); (b) |
| 39 | conversation_topic::add_line | folded | compared | (a); (b) |
| 40-50 | conversation_topic::push_add_topic .. push_set_hail_topic (11) | 0x4fec80-0x4fed20 | compared | (a) level loads, except push_clear_important (b) only; (b) |
| 51 | conversation::parse_cflags | 0x4fed30 | dry (TextFile::Close on a bad name) | (a); (b) |
| 52 | dialogue_accept_line_kind | inline in 0x4fee50 | compared | (a); (b) |
| 53 | dialogue_accept_ref_kind | inline in 0x4fee50 | compared | (a); (b) |
| 54 | dialogue_action::init | 0x500990 | compared | (a); (b) |
| 55 | conversation_line::init | 0x5009c0 | compared | (a); (b) |
| 56 | conversation_line::append_action | 0x5009f0 | compared | (a); (b) |

Left in C++ (5), with the reason: `conversation::parse_table` 0x4fee50 (a TextFile and three NoRlsAllocPool locals with
destructors, an EH frame under /GX), the constructors `dialogue_box_base::dialogue_box_base` 0x4d70f0,
`dialogue_box::dialogue_box` 0x4d66a0, `dialogue_topic_list::dialogue_topic_list` 0x4d6730 and the destructor
`dialogue_box_base::~dialogue_box_base` 0x4d7130; and the units' static initialisers (colours, the two text slots, the
boxes' atexit helpers).

Counts: 57 ported (49 compared, 3 of them dry; 8 trace-only), 5 left in C++, 0 not ported. Coverage: (a) means reached by
the reach survey's scenarios on the C++ build (reach-r6.md, reach-update.md) and compared plain against `--rust` in the
acceptance runs (Observed identical, see "Acceptance in the game"); every function also (b): a caught mutant in the difftest (59 of 59).
(b) only: `free_label`, `push_clear_important`. (c): none.

**Counters.** Each Rust function counts in its inner body, so the calls the Rust makes to its own functions count
(the first version counted only the exported entries, and about 15 functions whose callers are all Rust would have
reported NOT CALLED under `--rust`; fixed in 3efcbd92 before any game run). The two events follow the functions.

### Traps

- **The flag offsets (D28441).** A view struct written for the 32-bit layout (`conversation_node`) silently reads other
  bytes in the 64-bit build; the existing layout asserts of round 5 covered the typed records, not the view.
- **PTR32 fields** are 4 bytes in the 64-bit build: a Rust mirror with a pointer there would shift every later field
  (`talker` happens to stay at 0x20 by alignment, which hides it).
- **Virtual calls from Rust** go through the object's vtable (`*(this as *const *const usize)`, slot index as declared;
  the Itanium ABI of llvm-mingw, `this` first).
- **Static data the Rust must read** (`static const` tables) needs external linkage under the module's define.
- **The difftest's own traps:** the boxes' constructors call the stand-ins during the static initialisers (the log
  pointer was NULL), and a negative `x % n` indexed before the pool; both in the test, not in the port.

### Planted faults (acceptance)

- `--define DIALOGUE_PLANT_STATE` with `--rust`: the Rust's `set_rect` stores `lines + 1` (both boxes; the glue sets
  `rs_dialogue_plant = 1` on the first frame). Seen by the screen 13 state hash (`X13 <i> rect`) once the lead applies the
  screen trace change below; before that by the draw hash (the clip height, the "more" decision).
- `--define DIALOGUE_PLANT_DRAW` with `--rust`: the Rust's `dialogue_line::draw` draws each spoken segment 1 px right.
  State unchanged; the draw hash only.
Build them with `--out` folders of their own (`build/dlg-pstate`, `build/dlg-pdraw`) so the normal builds stay cached.

## The screen state hash (request to the lead)

`modern/screen_trace.cpp` is not this module's: the exact `case 13:` for `st_screen_hash` / `st_screen_dump` is in
`R8\lead\requests.md` (2026-12-17 07:03): `dialogue_mode`, the built flag, `dialogue_selected_topic`, the title, the two
buttons, both boxes' rect, scroll bits, target, height, first and count, the live lines' top / height / kind / text (as a
string) and the live entries' top / height / state / topic text. Keys S13, B13, X13, E13.

## Check results

Observed 2026-12-17 on this branch:
- `cargo test --release` (dialogue's two tests): passed.
- Difftest `node tools/rust-dialogue-difftest.mjs`: 285,000 cases (5,000 per function), 0 differences (07:52).
- `--mutate all` (28,500 cases each): **59 of 59 caught** (one per function, plus two more in dialogue_frame's arrow branch;
  the step-rounding mutants of the two box drawers caught 11 and 7 times in 500 calls; dialogue_frame's three 15, 2, 4).
  The first run (07:34) missed `first_visible_line` and `line_fits` (`>` / `>=` boundaries the random states never hit);
  the test now puts lines exactly at the page edges (the font height answers 16 half the time).
- Links (x64 experimental): `--rust` and `--rust-check` (from 3efcbd92), settled (`--define SETTLE_UNINIT`), the two
  plant exes (`--out build/dlg-pstate`, `build/dlg-pdraw`): unresolved 0, multiply defined 0, `.addr` written each.
- Strict sweep of the three units after the rename windows: 55 matched, 0 lost.
- Plain x64 experimental (08:28) and VC6 `--config fixed` (08:33): unresolved 0, multiply defined 0.

## Acceptance in the game (Observed, the game agent, 2026-12-17 08:17-08:25; `R8\game\results\dialogue-*.txt`)

Exes from this branch (3efcbd92): settled (plain + `SETTLE_UNINIT`), `--rust`, `--rust-check`, the two plants.
[Debug] ScreenTrace + ScreenTraceDraws (format 2, without the screen 13 extension: the lead had not applied it),
GrTrace, the state trace.

| Scenario | `--rust` vs settled | `--rust-check` vs settled |
|---|---|---|
| writer-dialogue-azha (player path: click on the NPC, paging by clicks; reaches scroll_next_page) | identical (2,400 frames: state trace, screen trace, GrTrace) | identical except GrTrace frame 1 (the load screen, timing); no `differs` line |
| ui_screens-menus | identical (1,800) | as above |
| conversation-apothecary | identical (3,000) | as above |
| conversation-merden | identical (3,600) | as above |
| writer-ls-eleh | identical (11,700) | as above |
| writer-ls-lpalaceint-v2 (the quest line: alloc_label) | state and screen trace identical; GrTrace not repeatable on one exe (settled against settled differs from frame 644) | screen trace differs only at frame 600 (the loading screen of a level change); no `differs` |

Planted faults on writer-dialogue-azha against `--rust`: **DIALOGUE_PLANT_STATE caught** (draw hash from frame 795 in
1,606 frames, the state/mouse part in 457, GrTrace at 795, the state trace from 1157); **DIALOGUE_PLANT_DRAW caught**
(draw hash only, from frame 795; the state trace identical). The screen 13 state extension is not yet in these exes,
so its own planted-fault proof is still owed after the lead applies `R8\dialogue\st\screen13.diff`.

Coverage from the runs' NOT CALLED lines: every function ran in Rust in some run except `free_label` and
`push_clear_important` (class (b) only, as expected). Class (a): 55 of 57; (b) only: 2; (c): none.

## What the lead must run

- `node tools/rust-dialogue-difftest.mjs` and `--mutate all` (build lock).
- Build plain and the settled reference (`--define SETTLE_UNINIT`) **from this branch** (D28440, D28441 change plain).
- Apply the screen 13 change to `modern/screen_trace.cpp` (`R8\lead\requests.md`).
- Acceptance on the writer's `writer-dialogue-*` (player path), `ui_screens-menus`, `conversation-apothecary` and
  `conversation-merden`: screen trace (state and draws), `GrTrace` and the state trace, settled against `--rust`;
  `--rust-check` with no `rust dialogue: ... differs` line; the two planted faults caught.
- At the merge: renumber D28440 and D28441 into DECISIONS.md (texts above).
